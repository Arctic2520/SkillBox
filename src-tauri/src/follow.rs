//! Remember only the identity of the last foreground supported window.
//! The event hook never touches text, the clipboard or keystrokes.
use super::*;
use std::sync::atomic::AtomicU64;
use windows_sys::Win32::{
    Foundation::{CloseHandle, HWND, RECT},
    Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED},
    System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION,
    },
    UI::{
        Accessibility::{SetWinEventHook, HWINEVENTHOOK},
        WindowsAndMessaging::*,
    },
};
static NOTIFY: std::sync::OnceLock<AppHandle> = std::sync::OnceLock::new();
static LAST: AtomicU64 = AtomicU64::new(0);
static REV: AtomicU64 = AtomicU64::new(0);
static LAUNCH: AtomicU64 = AtomicU64::new(0);
static ORIGIN: AtomicU64 = AtomicU64::new(0);
pub const COPY_ONLY: u64 = u64::MAX;
pub fn identify(path: &str) -> Option<&'static str> {
    let lower = path.to_lowercase();
    if (lower.contains("\\windowsapps\\openai.codex_")
        && (lower.ends_with("\\app\\chatgpt.exe") || lower.ends_with("\\app\\codex.exe")))
        || lower.ends_with("\\codex\\codex.exe")
    {
        Some("Codex")
    } else if lower.ends_with("\\antigravity\\antigravity.exe") {
        Some("Antigravity")
    } else if lower.ends_with("\\deepseek harness\\deepseek harness.exe") {
        Some("DeepSeek")
    } else {
        None
    }
}
pub fn host(key: u64) -> Option<&'static str> {
    info(handle(key))
        .filter(|(id, _)| *id == key)
        .map(|(_, host)| host)
}
pub fn identity(w: HWND) -> Option<u64> {
    info(w).map(|v| v.0)
}
/// HWND values are 32-bit even for 64-bit Windows processes. Include PID for reuse.
fn info(w: HWND) -> Option<(u64, &'static str)> {
    unsafe {
        if w.is_null()
            || IsWindowVisible(w) == 0
            || IsIconic(w) != 0
            || !GetWindow(w, GW_OWNER).is_null()
        {
            return None;
        }
        let mut cls = [0u16; 64];
        let n = GetClassNameW(w, cls.as_mut_ptr(), 64);
        if n <= 0 || !String::from_utf16_lossy(&cls[..n as usize]).starts_with("Chrome_WidgetWin_")
        {
            return None;
        }
        let mut pid = 0;
        GetWindowThreadProcessId(w, &mut pid);
        let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if p.is_null() {
            return None;
        }
        let mut path = [0u16; 4096];
        let mut len = path.len() as u32;
        let ok = QueryFullProcessImageNameW(p, 0, path.as_mut_ptr(), &mut len);
        CloseHandle(p);
        if ok == 0 {
            return None;
        }
        let product = identify(&String::from_utf16_lossy(&path[..len as usize]))?;
        let mut cloaked = 0u32;
        let _ = DwmGetWindowAttribute(
            w,
            DWMWA_CLOAKED as u32,
            (&mut cloaked as *mut u32).cast(),
            4,
        );
        (cloaked == 0).then_some((
            (u64::from(pid) << 32) | u64::from(w as usize as u32),
            product,
        ))
    }
}
pub fn handle(key: u64) -> HWND {
    key as u32 as usize as HWND
}
pub fn valid(key: u64) -> bool {
    key != 0 && key != COPY_ONLY && identity(handle(key)) == Some(key)
}
fn remember(w: HWND) {
    if let Some(key) = identity(w) {
        LAST.store(key, Ordering::SeqCst);
        REV.fetch_add(1, Ordering::SeqCst);
        if DOCKED.load(Ordering::SeqCst) {
            if let Some(app) = NOTIFY.get() {
                let _ = app.emit_to("quick", "following", ());
            }
        }
    }
}
unsafe extern "system" fn activated(
    _: HWINEVENTHOOK,
    _: u32,
    w: HWND,
    _: i32,
    _: i32,
    _: u32,
    _: u32,
) {
    remember(w)
}
pub fn start(app: &AppHandle) {
    let _ = NOTIFY.set(app.clone());
    unsafe {
        remember(GetForegroundWindow());
        // Registered on Tauri's message-loop thread for the lifetime of the process.
        SetWinEventHook(
            EVENT_SYSTEM_FOREGROUND,
            EVENT_SYSTEM_FOREGROUND,
            std::ptr::null_mut(),
            Some(activated),
            0,
            0,
            WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
        );
    }
}
unsafe extern "system" fn collect(w: HWND, l: isize) -> i32 {
    if let Some(id) = identity(w) {
        (*(l as *mut Vec<u64>)).push(id);
    }
    1
}
pub fn windows() -> Vec<u64> {
    let mut out = Vec::<u64>::new();
    unsafe {
        EnumWindows(Some(collect), (&mut out as *mut Vec<u64>) as isize);
    }
    out
}
pub fn last() -> u64 {
    LAST.load(Ordering::SeqCst)
}
pub fn open(origin: u64) {
    ORIGIN.store(origin, Ordering::SeqCst);
    LAUNCH.fetch_add(1, Ordering::SeqCst);
}
pub fn origin(quick: bool) -> u64 {
    if quick {
        ORIGIN.load(Ordering::SeqCst)
    } else {
        0
    }
}
static WATCHER: std::sync::OnceLock<std::thread::Thread> = std::sync::OnceLock::new();

/// Shared by the pinned panel and Codex wallpaper. COM stays on one worker.
pub fn watching() -> bool {
    DOCKED.load(Ordering::SeqCst) || wall::enabled()
}
pub fn wake_watcher() {
    let worker = WATCHER.get_or_init(|| {
        std::thread::spawn(|| loop {
            if !watching() {
                std::thread::park();
                continue;
            }
            if conversation::watch_document().is_err() {
                std::thread::sleep(Duration::from_secs(2));
            }
        })
        .thread()
        .clone()
    });
    worker.unpark();
}

pub fn changed(key: u64, rev: &str) {
    let w = handle(key);
    if DOCKED.load(Ordering::SeqCst)
        && revision(true) == rev
        && unsafe { GetForegroundWindow() } == w
    {
        remember(w);
    }
}

pub fn dock(on: bool) {
    FREE.store(false, Ordering::SeqCst);
    MINI.store(false, Ordering::SeqCst);
    let previous = origin(true);
    if on && valid(previous) {
        LAST.store(previous, Ordering::SeqCst);
    }
    open(if on { 0 } else { last() });
    DOCKED.store(on, Ordering::SeqCst);
    if on {
        wake_watcher();
    }
}
pub fn revision(quick: bool) -> String {
    if quick && DOCKED.load(Ordering::SeqCst) {
        format!(
            "d{}/{}",
            LAUNCH.load(Ordering::SeqCst),
            REV.load(Ordering::SeqCst)
        )
    } else if quick {
        format!("q{}", LAUNCH.load(Ordering::SeqCst))
    } else {
        format!("m{}", REV.load(Ordering::SeqCst))
    }
}
// A closed, minimized or changed target is not permission to use a different one.
pub fn select(keys: &[u64], pinned: u64, last: u64, visible: usize) -> Option<u64> {
    if pinned != 0 {
        return keys.contains(&pinned).then_some(pinned);
    }
    if last != 0 {
        return keys.contains(&last).then_some(last);
    }
    match keys {
        [key] if visible == 1 => Some(*key),
        _ => None,
    }
}
pub static FREE: AtomicBool = AtomicBool::new(false);
pub static MINI: AtomicBool = AtomicBool::new(false);
fn dimensions() -> (f64, f64) {
    if MINI.load(Ordering::SeqCst) {
        (212., 56.)
    } else {
        (352., 404.)
    }
}
fn place(anchor: [i32; 4], work: [i32; 4], size: [i32; 2], gap: i32) -> (i32, i32) {
    let [l, t, r, b] = anchor;
    let [x, y, right, bottom] = work;
    let [w, h] = size;
    let maxx = (right - w - gap).max(x + gap);
    let maxy = (bottom - h - gap).max(y + gap);
    let (px, py) = if r + gap <= maxx {
        (r + gap, b - h)
    } else if l - w - gap >= x + gap {
        (l - w - gap, b - h)
    } else if t - gap - h >= y + gap || bottom - b < t - y {
        (r - w, t - gap - h)
    } else {
        (r - w, b + gap * 3)
    };
    (px.clamp(x + gap, maxx), py.clamp(y + gap, maxy))
}
pub fn align(rect: [i32; 4]) -> Result<()> {
    if !DOCKED.load(Ordering::SeqCst) || FREE.load(Ordering::SeqCst) {
        return Ok(());
    }
    let Some(win) = NOTIFY.get().and_then(|a| a.get_webview_window("quick")) else {
        return Ok(());
    };
    let [l, t, r, b] = rect;
    if r <= l || b <= t {
        return Ok(());
    }
    let Some(m) = win.monitor_from_point(((l + r) / 2).into(), ((t + b) / 2).into())? else {
        return Ok(());
    };
    let a = m.work_area();
    let px = |n: f64| (n * m.scale_factor()).round() as i32;
    let (cw, ch) = dimensions();
    let (width, height) = (px(cw), px(ch));
    let (x, y) = place(
        rect,
        [
            a.position.x,
            a.position.y,
            a.position.x + a.size.width as i32,
            a.position.y + a.size.height as i32,
        ],
        [width, height],
        px(16.),
    );
    unsafe {
        let h = win.hwnd()?.0;
        let mut old = RECT::default();
        GetWindowRect(h, &mut old);
        if (
            old.left,
            old.top,
            old.right - old.left,
            old.bottom - old.top,
        ) != (x, y, width, height)
            && DOCKED.load(Ordering::SeqCst)
            && !FREE.load(Ordering::SeqCst)
        {
            SetWindowPos(
                h,
                std::ptr::null_mut(),
                x,
                y,
                width,
                height,
                SWP_NOACTIVATE | SWP_NOZORDER | SWP_NOOWNERZORDER,
            );
        }
    }
    Ok(())
}
#[test]
fn dock_bounds() {
    assert_eq!(
        place([420, 700, 930, 750], [0, 0, 1440, 850], [352, 404], 16),
        (946, 346)
    );
    assert_eq!(
        place([-990, 800, -180, 860], [-1440, 0, 0, 1150], [352, 404], 16),
        (-1358, 456)
    );
    assert_eq!(
        place([60, 660, 960, 698], [0, 0, 1024, 720], [352, 404], 16),
        (608, 240)
    );
}
pub fn position(w: &tauri::WebviewWindow, key: u64) -> Result<()> {
    let docked = DOCKED.load(Ordering::SeqCst);
    let (cw, ch) = if docked {
        dimensions()
    } else {
        (QUICK_WIDTH, QUICK_HEIGHT)
    };
    w.set_size(tauri::LogicalSize::new(cw, ch))?;
    if !valid(key) {
        w.center()?;
        return Ok(());
    }
    let mut r = RECT::default();
    ensure!(
        unsafe { GetWindowRect(handle(key), &mut r) } != 0,
        "窗口位置不可用"
    );
    let x = (r.left + r.right) / 2;
    let y = (r.top + r.bottom) / 2;
    let Some(mon) = w.monitor_from_point(x.into(), y.into())? else {
        w.center()?;
        return Ok(());
    };
    let bounds = mon.work_area();
    let scale = mon.scale_factor();
    let width = (cw * scale).round() as i32;
    let height = (ch * scale).round() as i32;
    let x = if docked {
        bounds.position.x + bounds.size.width as i32 - width / 2 - (20. * scale) as i32
    } else {
        x
    };
    let within = |mid: i32, size: i32, start: i32, span: u32| {
        (mid - size / 2).clamp(start, start + (span as i32 - size).max(0))
    };
    w.set_position(tauri::PhysicalPosition::new(
        within(x, width, bounds.position.x, bounds.size.width),
        within(y, height, bounds.position.y, bounds.size.height),
    ))?;
    Ok(())
}
#[test]
fn focus_and_multitasking() {
    assert_eq!(select(&[2, 1], 0, 1, 2), Some(1));
    assert_eq!(select(&[2, 1], 2, 1, 2), Some(2));
    assert_eq!(select(&[2, 1], 0, 0, 2), None);
    assert_eq!(select(&[2], 0, 0, 2), None);
    assert_eq!(select(&[2], 0, 0, 1), Some(2));
    assert_eq!(select(&[2], 0, 1, 1), None);
    assert_eq!(select(&[2], 1, 2, 1), None);
    assert_eq!(select(&[2], COPY_ONLY, 2, 1), None);
    assert!(
        identify(r"C:\Program Files\WindowsApps\OpenAI.Codex_1.0_x64__xxx\app\ChatGPT.exe")
            .is_some()
    );
    assert!(identify(r"C:\ChatGPT.exe").is_none());
    assert_eq!(
        identify(r"C:\Programs\Antigravity\Antigravity.exe"),
        Some("Antigravity")
    );
    assert_eq!(
        identify(r"D:\Programs\DeepSeek Harness\DeepSeek Harness.exe"),
        Some("DeepSeek")
    );
    assert_eq!(identify(r"C:\Other\Antigravity.exe"), None);
}
