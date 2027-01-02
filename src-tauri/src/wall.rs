//! No globally topmost windows. Foreground-only, separate lifetimes for panel and decoration.
use super::*;
use std::sync::atomic::AtomicU64;
use windows_sys::Win32::{
    Foundation::{HWND, POINT, RECT},
    Graphics::Gdi::ClientToScreen,
    UI::WindowsAndMessaging::*,
};
static SCENE: Mutex<Value> = Mutex::new(Value::Null);
static PLAYER: Mutex<Option<engine::Player>> = Mutex::new(None);
static MSG: Mutex<String> = Mutex::new(String::new());
static GEOMETRY: Mutex<(u64, [i32; 4])> = Mutex::new((0, [0; 4]));
static ENABLED: AtomicBool = AtomicBool::new(false);
static EPOCH: AtomicU64 = AtomicU64::new(0);
static CHANGE: Mutex<()> = Mutex::new(());

pub fn rotated(v: &Value) {
    let mut s = SCENE.lock().unwrap();
    if s["mode"] == "immersive" && immersion::running() {
        *s = v.clone()
    }
}
pub fn current() -> Value {
    SCENE.lock().unwrap().clone()
}
pub fn enabled() -> bool {
    ENABLED.load(Ordering::SeqCst)
}
pub fn editor(id: u64, rect: [i32; 4]) {
    *GEOMETRY.lock().unwrap() = (id, rect)
}
pub fn status(s: &str) {
    *MSG.lock().unwrap() = s.into()
}
fn info() -> Value {
    json!({"scene":current(),"enabled":enabled(),"live":immersion::running(),"message":MSG.lock().unwrap().clone()})
}

fn panel_tick(app: &AppHandle) {
    let mut previous = 0usize;
    loop {
        std::thread::sleep(Duration::from_millis(if DOCKED.load(Ordering::SeqCst) {
            100
        } else {
            300
        }));
        if !DOCKED.load(Ordering::SeqCst) {
            previous = 0;
            continue;
        }
        let Some(w) = app.get_webview_window("quick") else {
            continue;
        };
        let Ok(h) = w.hwnd() else { continue };
        unsafe {
            let front = GetForegroundWindow();
            if front == h.0 {
                previous = 0;
                continue;
            }
            let visible = IsWindowVisible(h.0) != 0;
            let permitted = follow::identity(front).is_some();
            if !permitted {
                if visible {
                    hide_panel(h.0)
                }
                previous = 0;
            } else if (!visible || previous != front as usize)
                && DOCKED.load(Ordering::SeqCst)
                && front == GetForegroundWindow()
            {
                SetWindowPos(
                    h.0,
                    HWND_TOP,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW,
                );
                if !DOCKED.load(Ordering::SeqCst) {
                    hide_panel(h.0)
                }
                previous = front as usize;
            }
        }
    }
}
fn layer(app: &AppHandle) -> Result<isize> {
    let w = match app.get_webview_window("wall") {
        Some(w) => w,
        None => tauri::WebviewWindowBuilder::new(
            app,
            "wall",
            tauri::WebviewUrl::App("index.html".into()),
        )
        .title("SkillBox · Codex 壁纸")
        .visible(false)
        .focused(false)
        .focusable(false)
        .inner_size(800., 600.)
        .resizable(false)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .skip_taskbar(true)
        .build()?,
    };
    w.set_ignore_cursor_events(true)?;
    let h = w.hwnd()?.0;
    unsafe {
        let flags = GetWindowLongW(h, GWL_EXSTYLE) as u32;
        SetWindowLongW(
            h,
            GWL_EXSTYLE,
            (flags | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TRANSPARENT | WS_EX_LAYERED)
                as i32,
        );
    }
    Ok(h as isize)
}
fn client(w: HWND) -> Option<[i32; 4]> {
    unsafe {
        let mut r = RECT::default();
        let mut p = POINT::default();
        if GetClientRect(w, &mut r) == 0
            || ClientToScreen(w, &mut p) == 0
            || r.right < 320
            || r.bottom < 220
        {
            return None;
        }
        Some([p.x, p.y, r.right, r.bottom])
    }
}
fn cutoff(key: u64, box_: [i32; 4]) -> i32 {
    let (k, rect) = *GEOMETRY.lock().unwrap();
    let [_, y, _, h] = box_;
    if k == key && rect[1] > y + h / 4 && rect[1] < y + h {
        (rect[1] - y - 24).max(1)
    } else {
        h * 75 / 100
    }
}
pub fn initial_view() -> Value {
    let front = unsafe { GetForegroundWindow() };
    let view = follow::identity(front)
        .filter(|&k| follow::host(k) == Some("Codex"))
        .and_then(|k| client(front).map(|r| cutoff(k, r) as f64 / r[3] as f64));
    json!({"scene":current(),"visible":view.is_some() && enabled(),"limit":view.unwrap_or(0.75)})
}
fn draw(app: &AppHandle) {
    let mut last = None;
    let mut rev = 0;
    loop {
        std::thread::sleep(Duration::from_millis(if enabled() { 90 } else { 350 }));
        if !enabled() {
            last = None;
            continue;
        }
        let version = EPOCH.load(Ordering::SeqCst);
        if version != rev {
            last = None;
            rev = version
        }
        let front = unsafe { GetForegroundWindow() };
        let target = follow::identity(front)
            .filter(|&k| follow::host(k) == Some("Codex"))
            .and_then(|k| client(front).map(|r| (k, r)));
        let mut player = PLAYER.lock().unwrap();
        let we = player.is_some();
        let hwnd = if let Some(p) = player.as_mut() {
            if !p.locate() {
                if p.started.elapsed() > Duration::from_secs(18) {
                    status("未找到引擎播放窗口，请打开 Wallpaper Engine 后重新应用");
                    ENABLED.store(false, Ordering::SeqCst);
                    *player = None;
                }
                continue;
            }
            p.hwnd as HWND
        } else {
            // Resolving HWND or sending an event may wait for the UI thread.
            // Exit on that thread must be able to take PLAYER immediately.
            drop(player);
            let Some(h) = app.get_webview_window("wall").and_then(|v| v.hwnd().ok()) else {
                continue;
            };
            h.0
        };
        if !enabled() || EPOCH.load(Ordering::SeqCst) != version {
            continue;
        }
        if let Some((key, r)) = target {
            let [x, y, width, height] = r;
            let limit = cutoff(key, r);
            let next = (key, r, limit, hwnd as isize);
            if last == Some(next) && unsafe { IsWindowVisible(hwnd) } != 0 {
                continue;
            }
            if unsafe { GetForegroundWindow() } != front {
                continue;
            }
            if we {
                let opacity = current()["opacity"].as_u64().unwrap_or(50);
                if unsafe {
                    SetLayeredWindowAttributes(
                        hwnd,
                        0,
                        (opacity * 42 / 100).clamp(3, 42) as u8,
                        LWA_ALPHA,
                    )
                } == 0
                {
                    continue;
                }
            } else {
                let _ = app.emit_to(
                    "wall",
                    "wall-view",
                    json!({"visible":true,"limit":limit as f64/height as f64}),
                );
            }
            unsafe {
                // Place just above the target, below any overlapping panels or menus.
                let mut anchor = GetWindow(front, GW_HWNDPREV);
                if anchor == hwnd {
                    anchor = GetWindow(hwnd, GW_HWNDPREV)
                }
                if !anchor.is_null()
                    && GetWindowLongW(anchor, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST != 0
                {
                    anchor = HWND_TOP
                }
                SetWindowPos(
                    hwnd,
                    anchor,
                    x,
                    y,
                    width,
                    if we { limit } else { height },
                    SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_SHOWWINDOW | SWP_ASYNCWINDOWPOS,
                );
            }
            last = Some(next);
            status(if we {
                "引擎场景已连接"
            } else {
                "标准模式已就绪"
            });
        } else {
            if unsafe { IsWindowVisible(hwnd) } != 0 {
                unsafe {
                    ShowWindowAsync(hwnd, SW_HIDE);
                }
                if !we {
                    let _ = app.emit_to("wall", "wall-view", json!({"visible":false}));
                }
            }
            last = None;
        }
    }
}
pub fn shutdown() {
    ENABLED.store(false, Ordering::SeqCst);
    EPOCH.fetch_add(1, Ordering::SeqCst);
    immersion::stop();
    let player = PLAYER.lock().unwrap().take();
    drop(player);
}
fn hide(app: &AppHandle) {
    shutdown();
    if let Some(w) = app.get_webview_window("wall") {
        if let Ok(h) = w.hwnd() {
            hide_panel(h.0)
        }
        let _ = w.emit("wall-view", json!({"visible":false}));
    }
    *SCENE.lock().unwrap() = Value::Null;
    let _ = app.emit_to("wall", "wall-scene", Value::Null);
}
fn standard(app: &AppHandle, base: &Path, v: &Value) -> Result<()> {
    let key = text(&v["key"]);
    let we = key.starts_with("we-");
    let p = if we {
        Some(engine::Player::launch(key)?)
    } else {
        studio::read_asset(base, key)?;
        layer(app)?;
        None
    };
    hide(app);
    *PLAYER.lock().unwrap() = p;
    *SCENE.lock().unwrap() = v.clone();
    if !we {
        let _ = app.emit_to("wall", "wall-scene", v);
    }
    status(if we {
        "等待引擎播放窗口"
    } else {
        "已应用，切回 Codex 查看"
    });
    EPOCH.fetch_add(1, Ordering::SeqCst);
    ENABLED.store(true, Ordering::SeqCst);
    follow::wake_watcher();
    Ok(())
}
fn settings(v: &Value) -> Result<Value> {
    let mut scene = studio::config(v)?;
    for (key, default) in [("glass", 80), ("chat", 20), ("code", 84)] {
        scene[key] = json!(v[key].as_u64().unwrap_or(default).min(100))
    }
    scene["fps"] = json!(v["fps"].as_u64().unwrap_or(12).clamp(5, 24));
    scene["power"] = json!(v["power"] != false);
    let interval = v["minutes"].as_u64().unwrap_or(0);
    if matches!(interval, 5 | 15 | 30 | 60) && text(&scene["key"]).starts_with("we-") {
        let mut list = vec![text(&scene["key"]).to_string()];
        for key in v["playlist"]
            .as_array()
            .into_iter()
            .flatten()
            .take(48)
            .map(text)
        {
            if key.starts_with("we-")
                && key.len() == 67
                && key[3..].bytes().all(|b| b.is_ascii_hexdigit())
                && !list.iter().any(|s| s == key)
            {
                list.push(key.into())
            }
        }
        ensure!(list.len() > 1, "请再收藏一款引擎壁纸或关闭轮播");
        scene["minutes"] = json!(interval);
        scene["playlist"] = json!(list);
    }
    Ok(scene)
}
pub fn next_scene(scene: &Value, items: &[Value]) -> Option<Value> {
    let list = scene["playlist"].as_array()?;
    let i = list.iter().position(|v| v == &scene["key"])?;
    let key = list
        .iter()
        .cycle()
        .skip(i + 1)
        .take(list.len() - 1)
        .find(|k| items.iter().any(|it| &it["key"] == *k))?;
    let mut new = scene.clone();
    new["key"] = key.clone();
    Some(new)
}
pub fn rotation(scene: &Value, elapsed: Duration) -> Option<Value> {
    let min = scene["minutes"].as_u64()?;
    if min == 0 || elapsed.as_secs() < min.checked_mul(60)? {
        return None;
    }
    let lib = engine::library(false, true).ok()?;
    next_scene(scene, lib["rows"].as_array()?)
}
fn rotate(app: AppHandle, base: PathBuf) {
    let mut epoch = 0;
    let mut since = std::time::Instant::now();
    loop {
        std::thread::sleep(Duration::from_secs(12));
        if !enabled() {
            continue;
        }
        let Ok(_guard) = CHANGE.try_lock() else {
            continue;
        };
        let version = EPOCH.load(Ordering::SeqCst);
        if version != epoch {
            epoch = version;
            since = std::time::Instant::now()
        }
        if follow::identity(unsafe { GetForegroundWindow() }).and_then(follow::host)
            != Some("Codex")
        {
            continue;
        }
        let old = current();
        if let Some(next) = rotation(&old, since.elapsed()) {
            since = std::time::Instant::now();
            if standard(&app, &base, &next).is_ok() {
                if let Ok(c) = db(&base) {
                    let _ = put(&c, "scene:Codex", &next);
                }
            } else {
                status("下一款壁纸不可用，已保留当前画面")
            }
        }
    }
}
pub fn command(app: &AppHandle, op: &str, a: &Value) -> Result<Value> {
    if op == "cx_info" {
        return Ok(info());
    }
    if op == "cx_library" {
        return engine::library(a["refresh"] == true, a["sync"] == true);
    }
    if op == "cx_workshop" {
        let shell = PathBuf::from(std::env::var_os("SystemRoot").context("Windows 不可用")?)
            .join("explorer.exe");
        let mut child = std::process::Command::new(shell)
            .arg("https://steamcommunity.com/app/431960/workshop/")
            .spawn()?;
        std::thread::spawn(move || {
            let _ = child.wait();
        });
        return Ok(Value::Null);
    }
    let _change = CHANGE
        .try_lock()
        .map_err(|_| anyhow::anyhow!("壁纸正在切换"))?;
    let base = app.path().app_local_data_dir()?;
    let c = db(&base)?;
    let mut scene = settings(&a["value"])?;
    match op {
        "cx_stop" => {
            hide(app);
            status("已恢复官方外观");
            scene = Value::Null;
        }
        "cx_standard" => {
            scene["mode"] = json!("standard");
            standard(app, &base, &scene)?;
        }
        "cx_immersive" => {
            ensure!(a["consent"] == true, "请先确认分层启动");
            let key = text(&scene["key"]);
            let asset = if key.starts_with("we-") {
                engine::immersive_asset(key)?
            } else {
                studio::read_asset(&base, key)?
            };
            ensure!(!immersion::running(), "请先断开当前连接");
            scene["mode"] = json!("immersive");
            let exe = immersion::verify()?;
            hide(app);
            immersion::launch(exe, scene.clone(), asset)?;
            *SCENE.lock().unwrap() = scene.clone();
        }
        _ => bail!("未知的壁纸操作"),
    }
    // Only standard mode may resume at login. Never start a debugging session automatically.
    put(
        &c,
        "scene:Codex",
        &if op == "cx_standard" {
            scene
        } else {
            Value::Null
        },
    )?;
    Ok(info())
}
pub fn start(app: &AppHandle) -> Result<()> {
    let a = app.clone();
    std::thread::spawn(move || panel_tick(&a));
    let a = app.clone();
    std::thread::spawn(move || draw(&a));
    let base = app.path().app_local_data_dir()?;
    let rotator = app.clone();
    let path = base.clone();
    std::thread::spawn(move || rotate(rotator, path));
    let s = get(&db(&base)?, "scene:Codex");
    if s["mode"] == "standard" {
        let app = app.clone();
        std::thread::spawn(move || {
            if let Ok(_g) = CHANGE.try_lock() {
                let Ok(c) = db(&base) else {
                    status("无法读取本机配置");
                    return;
                };
                if get(&c, "scene:Codex") == s {
                    if let Err(e) = standard(&app, &base, &s) {
                        status(&format!("恢复失败，请重新选择素材。{e}"))
                    }
                }
            }
        });
    }
    Ok(())
}
#[test]
fn protect_editor() {
    editor(9, [100, 620, 500, 670]);
    assert_eq!(cutoff(9, [0, 0, 1200, 800]), 596);
    assert_eq!(cutoff(7, [0, 0, 1200, 800]), 600);
}
#[test]
fn bounded_scene_controls_and_rotation() {
    let a = format!("we-{}", hash(b"a"));
    let b = format!("we-{}", hash(b"b"));
    let c = format!("we-{}", hash(b"c"));
    let conf =
        settings(&json!({"key":a,"fps":99,"minutes":5,"playlist":[b,"bad",a,b,c],"glass":200}))
            .unwrap();
    assert_eq!(conf["fps"], 24);
    assert_eq!(conf["glass"], 100);
    assert_eq!(conf["playlist"], json!([a, b, c]));
    assert!(rotation(&conf, Duration::from_secs(299)).is_none());
    let available = [json!({"key":a}), json!({"key":c})];
    let second = next_scene(&conf, &available).unwrap();
    assert_eq!(second["key"], c);
    assert_eq!(next_scene(&second, &available).unwrap()["key"], a);
    assert!(next_scene(&conf, &available[..1]).is_none());
    assert!(settings(&json!({"key":a,"minutes":5,"playlist":["../payload"]})).is_err());
}
