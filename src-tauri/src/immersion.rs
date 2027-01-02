//! A private pipe to a newly launched, verified Codex only. No network transport,
//! attachment to running applications, arbitrary script IPC, or chat data queries.
use super::*;
use base64::{engine::general_purpose::STANDARD, Engine};
use std::{
    io::{BufRead, BufReader, Write},
    os::windows::io::{AsRawHandle, FromRawHandle},
    sync::{atomic::AtomicU64, mpsc},
    time::Instant,
};
use windows_sys::Win32::{
    Foundation::*,
    System::{Pipes::CreatePipe, Threading::*},
};
static SESSION: AtomicU64 = AtomicU64::new(0);
static LIVE: AtomicBool = AtomicBool::new(false);
pub fn running() -> bool {
    LIVE.load(Ordering::SeqCst)
}
pub fn stop() {
    SESSION.fetch_add(1, Ordering::SeqCst);
    LIVE.store(false, Ordering::SeqCst);
}
fn package() -> Result<PathBuf> {
    let path = engine::system_ps(
        r#"[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false);$ErrorActionPreference='Stop'
$p=Get-AppxPackage -Name OpenAI.Codex|Where-Object {$_.PackageFamilyName -eq 'OpenAI.Codex_2p2nqsd0c76g0'}|Select-Object -First 1
if(!$p){exit 2}
foreach($f in 'ChatGPT.exe','Codex.exe'){$exe=Join-Path $p.InstallLocation "app\$f";if(Test-Path -LiteralPath $exe){$auth=Get-AuthenticodeSignature -LiteralPath $exe;if($auth.Status -eq 'Valid' -and $auth.SignerCertificate.Subject -match 'OpenAI'){Write-Output $exe;exit 0}}}
exit 2"#,
    )?;
    let exe = PathBuf::from(path);
    ensure!(
        exe.is_absolute()
            && exe.is_file()
            && follow::identify(&exe.to_string_lossy()) == Some("Codex"),
        "请使用受支持的 Microsoft Store 版本"
    );
    Ok(exe)
}
pub fn verify() -> Result<PathBuf> {
    let message = "请保存工作并从托盘退出 Codex，再点分层启动。不会关闭你现有的对话。";
    ensure!(
        !follow::windows()
            .iter()
            .any(|&k| follow::host(k) == Some("Codex")),
        "{message}"
    );
    let exe = package()?;
    let state = engine::system_ps(
        r#"if(Get-Process -Name ChatGPT,Codex -ErrorAction SilentlyContinue | Where-Object {$_.Path -match '\\OpenAI\.Codex_[^\\]+\\app\\(ChatGPT|Codex)\.exe$'}){Write-Output busy}else{Write-Output ok}"#,
    )?;
    ensure!(state == "ok", "{message}");
    Ok(exe)
}
fn pair() -> Result<(fs::File, fs::File)> {
    unsafe {
        let (mut r, mut w) = (std::ptr::null_mut(), std::ptr::null_mut());
        ensure!(
            CreatePipe(&mut r, &mut w, std::ptr::null(), 65536) != 0,
            "无法创建匿名管道"
        );
        Ok((fs::File::from_raw_handle(r), fs::File::from_raw_handle(w)))
    }
}
fn inherit(f: &fs::File) -> Result<fs::File> {
    unsafe {
        let mut handle = std::ptr::null_mut();
        let me = GetCurrentProcess();
        ensure!(
            DuplicateHandle(
                me,
                f.as_raw_handle(),
                me,
                &mut handle,
                0,
                1,
                DUPLICATE_SAME_ACCESS
            ) != 0,
            "无法绑定调试管道"
        );
        Ok(fs::File::from_raw_handle(handle))
    }
}
struct Pipe {
    output: fs::File,
    inbox: mpsc::Receiver<Value>,
    count: u64,
}
impl Pipe {
    fn start(exe: &Path, extra: &str) -> Result<Self> {
        let (child_in, out) = pair()?;
        let (input, child_out) = pair()?;
        let (r, w) = (inherit(&child_in)?, inherit(&child_out)?);
        let handles = [r.as_raw_handle(), w.as_raw_handle()];
        let cmd = format!(
            "\"{}\" --remote-debugging-pipe --remote-debugging-io-pipes={},{} {}",
            exe.display(),
            handles[0] as usize,
            handles[1] as usize,
            extra
        );
        let wide = |s: &str| s.encode_utf16().chain(Some(0)).collect::<Vec<_>>();
        let mut line = wide(&cmd);
        unsafe {
            let mut size = 0;
            let null = std::ptr::null_mut();
            InitializeProcThreadAttributeList(null, 1, 0, &mut size);
            ensure!(size > 0, "进程属性不可用");
            let mut storage = vec![0usize; size.div_ceil(size_of::<usize>())];
            let attrs = storage.as_mut_ptr().cast();
            ensure!(
                InitializeProcThreadAttributeList(attrs, 1, 0, &mut size) != 0,
                "无法配置句柄"
            );
            let mut info = STARTUPINFOEXW::default();
            info.StartupInfo.cb = size_of::<STARTUPINFOEXW>() as u32;
            info.lpAttributeList = attrs;
            let mut pi = PROCESS_INFORMATION::default();
            let ok = UpdateProcThreadAttribute(
                attrs,
                0,
                PROC_THREAD_ATTRIBUTE_HANDLE_LIST as usize,
                handles.as_ptr().cast(),
                size_of_val(&handles),
                null,
                std::ptr::null(),
            ) != 0
                && CreateProcessW(
                    wide(&exe.to_string_lossy()).as_ptr(),
                    line.as_mut_ptr(),
                    std::ptr::null(),
                    std::ptr::null(),
                    1,
                    EXTENDED_STARTUPINFO_PRESENT,
                    std::ptr::null(),
                    wide(&exe.parent().context("客户端路径不可用")?.to_string_lossy()).as_ptr(),
                    &info.StartupInfo,
                    &mut pi,
                ) != 0;
            DeleteProcThreadAttributeList(attrs);
            ensure!(ok, "无法启动独立的分层会话");
            CloseHandle(pi.hThread);
            CloseHandle(pi.hProcess);
        }
        let (tx, inbox) = mpsc::sync_channel(12);
        std::thread::spawn(move || {
            let mut source = BufReader::new(input);
            let mut buf = Vec::new();
            loop {
                buf.clear();
                if !matches!(source.read_until(0,&mut buf),Ok(n) if n>1&&n<8*1024*1024) {
                    break;
                }
                buf.pop();
                if let Ok(msg) = serde_json::from_slice::<Value>(&buf) {
                    if msg.get("id").is_some() && tx.send(msg).is_err() {
                        break;
                    }
                }
            }
        });
        Ok(Self {
            output: out,
            inbox,
            count: 0,
        })
    }
    fn ask(&mut self, s: &str, method: &str, params: Value) -> Result<Value> {
        self.count += 1;
        let mut req = json!({"id":self.count,"method":method,"params":params});
        if !s.is_empty() {
            req["sessionId"] = json!(s)
        }
        let mut bytes = serde_json::to_vec(&req)?;
        bytes.push(0);
        self.output.write_all(&bytes).context("分层连接已断开")?;
        let end = Instant::now() + Duration::from_secs(if self.count <= 5 { 20 } else { 8 });
        loop {
            let rep = self
                .inbox
                .recv_timeout(end.saturating_duration_since(Instant::now()))
                .context("客户端未响应私有管道")?;
            if rep["id"] == self.count {
                ensure!(rep.get("error").is_none(), "当前版本不支持此分层操作");
                return Ok(rep["result"].clone());
            }
        }
    }
    fn eval(&mut self, s: &str, ctx: u64, expr: &str) -> Result<Value> {
        let v = self.ask(
            s,
            "Runtime.evaluate",
            json!({"contextId":ctx,"expression":expr,"returnByValue":true,"silent":true}),
        )?;
        ensure!(v.get("exceptionDetails").is_none(), "背景元素创建失败");
        Ok(v["result"]["value"].clone())
    }
}
fn eligible(url: &str) -> bool {
    url.starts_with("app://-/") || url.starts_with("codex://-/")
}
struct Background {
    scene: Value,
    data: Vec<u8>,
    mime: String,
}
const SCRIPT: &str = include_str!("immersion.js");
fn connect(pipe: &mut Pipe, session: &str, bg: &Background, epoch: u64) -> Result<Option<u64>> {
    let tree = pipe.ask(session, "Page.getFrameTree", json!({}))?;
    let f = &tree["frameTree"]["frame"];
    if !eligible(text(&f["url"])) {
        return Ok(None);
    }
    let ctx = pipe.ask(
        session,
        "Page.createIsolatedWorld",
        json!({"frameId":f["id"],"worldName":"SkillBox local wallpaper"}),
    )?["executionContextId"]
        .as_u64()
        .context("无法检查页面")?;
    if pipe.eval(session, ctx, SCRIPT)? != true {
        return Ok(None);
    }
    for chunk in bg.data.chunks(192 * 1024) {
        ensure!(SESSION.load(Ordering::SeqCst) == epoch, "已断开");
        pipe.eval(
            session,
            ctx,
            &format!("globalThis.sbWall.add('{}')", STANDARD.encode(chunk)),
        )?;
    }
    let args = json!([
        bg.mime,
        bg.scene["opacity"],
        bg.scene["blur"],
        bg.scene["motion"],
        bg.scene["glass"],
        bg.scene["code"],
        bg.scene["chat"]
    ]);
    let started = pipe.eval(session, ctx, &format!("globalThis.sbWall.show(...{args})"))?;
    ensure!(started == true, "无法显示背景");
    Ok(Some(ctx))
}
fn saving_power() -> bool {
    use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
    let mut power = SYSTEM_POWER_STATUS::default();
    unsafe {
        GetSystemPowerStatus(&mut power).is_ok()
            && power.ACLineStatus == 0
            && (power.SystemStatusFlag == 1 || power.BatteryLifePercent <= 20)
    }
}
fn run(
    pipe: &mut Pipe,
    bg: &Background,
    epoch: u64,
    graphics: &mut Option<capture::Runtime>,
) -> Result<Option<Value>> {
    use std::collections::HashMap;
    let mut active = HashMap::<String, (String, u64)>::new();
    if bg.mime == "engine-scene" && graphics.is_none() {
        *graphics = Some(capture::Runtime::new()?);
    }
    let mut stream = None;
    let live_scene = bg.mime == "engine-scene";
    let delay = Duration::from_millis(1000 / bg.scene["fps"].as_u64().unwrap_or(12).clamp(5, 24));
    let mut last_frame = Instant::now();
    let mut ever = false;
    let start = Instant::now();
    let mut rotate_after = Instant::now();
    let outcome = (|| -> Result<Option<Value>> {
        while SESSION.load(Ordering::SeqCst) == epoch {
            let paused = bg.scene["power"] != false && saving_power();
            if !paused
                && !active.is_empty()
                && bg.scene["minutes"].is_number()
                && follow::identity(unsafe {
                    windows_sys::Win32::UI::WindowsAndMessaging::GetForegroundWindow()
                })
                .and_then(follow::host)
                    == Some("Codex")
            {
                if let Some(next) = wall::rotation(&bg.scene, rotate_after.elapsed()) {
                    return Ok(Some(next));
                }
                if rotate_after.elapsed().as_secs()
                    >= bg.scene["minutes"].as_u64().unwrap_or(60) * 60
                {
                    rotate_after = Instant::now();
                }
            }
            let targets = pipe.ask("", "Target.getTargets", json!({}))?;
            let pages = targets["targetInfos"].as_array().context("无法核对页面")?;
            let ids: Vec<_> = pages
                .iter()
                .filter(|p| p["type"] == "page" && eligible(text(&p["url"])))
                .map(|p| text(&p["targetId"]).to_owned())
                .collect();
            active.retain(|k, _| ids.contains(k));
            for id in ids {
                if let Some((s, ctx)) = active.get(&id) {
                    let state = pipe
                        .eval(s, *ctx, &format!("globalThis.sbWall?.tick({paused})"))
                        .ok();
                    ensure!(state != Some(json!("unsupported")), "无法解码背景");
                    if state == Some(json!(true)) {
                        continue;
                    }
                    let _ = pipe.ask("", "Target.detachFromTarget", json!({"sessionId":s}));
                    active.remove(&id);
                }
                let Ok(attached) = pipe.ask(
                    "",
                    "Target.attachToTarget",
                    json!({"targetId":id,"flatten":true}),
                ) else {
                    continue;
                };
                let s = text(&attached["sessionId"]);
                if let Ok(Some(ctx)) = connect(pipe, s, bg, epoch) {
                    active.insert(id, (s.into(), ctx));
                    ever = true;
                } else {
                    let _ = pipe.ask("", "Target.detachFromTarget", json!({"sessionId":s}));
                }
            }
            if SESSION.load(Ordering::SeqCst) != epoch {
                break;
            }
            if active.is_empty() {
                if !ever && start.elapsed() > Duration::from_secs(90) {
                    bail!("未找到兼容的 Codex 工作区，已停止分层")
                }
                wall::status("管道已连接，等待 Codex 聊天工作区");
                stream = None;
            } else if paused {
                wall::status("低电量，已暂停动态画面")
            } else if live_scene {
                if stream.is_none() {
                    wall::status("正在连接引擎专用窗口");
                    let runtime = graphics.as_ref().context("图形运行库未就绪")?;
                    stream = Some(
                        capture::Stream::open(runtime, text(&bg.scene["key"]), || {
                            SESSION.load(Ordering::SeqCst) == epoch
                        })
                        .context("打开引擎画面失败")?,
                    );
                    last_frame = Instant::now();
                }
                wall::status("沉浸模式 · 场景实时传输");
            } else {
                wall::status("沉浸模式已连接")
            }
            let until = Instant::now() + Duration::from_millis(1400);
            while Instant::now() < until && SESSION.load(Ordering::SeqCst) == epoch {
                let start_frame = Instant::now();
                let mut sending = false;
                if let Some(cap) = stream.as_mut().filter(|_| !paused) {
                    for (session, ctx) in active.values() {
                        if pipe
                            .eval(session, *ctx, "globalThis.sbWall?.wantsFrame()")
                            .ok()
                            != Some(json!(true))
                        {
                            continue;
                        }
                        sending = true;
                        if let Some(bytes) = cap.next()? {
                            last_frame = Instant::now();
                            let _ = pipe.eval(
                                session,
                                *ctx,
                                &format!("globalThis.sbWall?.frame('{}')", STANDARD.encode(bytes)),
                            );
                        } else {
                            ensure!(
                                last_frame.elapsed() < Duration::from_secs(12),
                                "引擎画面已暂停"
                            );
                        }
                        break;
                    }
                }
                if !sending {
                    last_frame = Instant::now()
                }
                let step = if sending {
                    delay
                } else {
                    Duration::from_millis(180)
                };
                std::thread::sleep(step.saturating_sub(start_frame.elapsed()));
            }
        }
        Ok(None)
    })();
    drop(stream);
    for (_, (s, ctx)) in active {
        let _ = pipe.eval(&s, ctx, "globalThis.sbWall?.remove()");
    }
    outcome
}
fn background(scene: Value, asset: (Vec<u8>, String)) -> Result<Background> {
    let (mut data, ext) = asset;
    if ext == "svg" && scene["motion"] == false {
        data = String::from_utf8(data)?
            .replace("</style>", "*{animation:none!important}</style>")
            .into_bytes()
    }
    let mime = match ext.as_str() {
        "engine-scene" => "engine-scene".into(),
        "svg" => "image/svg+xml".into(),
        "jpg" => "image/jpeg".into(),
        "mp4" | "webm" => format!("video/{ext}"),
        _ => format!("image/{ext}"),
    };
    Ok(Background { scene, data, mime })
}
pub fn launch(exe: PathBuf, scene: Value, asset: (Vec<u8>, String)) -> Result<()> {
    let mut bg = background(scene, asset)?;
    let mut pipe = Pipe::start(&exe, "")?;
    let epoch = SESSION.fetch_add(1, Ordering::SeqCst) + 1;
    LIVE.store(true, Ordering::SeqCst);
    wall::status("正在启动独立分层会话");
    std::thread::spawn(move || {
        let result = (|| -> Result<()> {
            // One apartment for the whole playlist, even between different media types.
            let mut graphics = None;
            while let Some(next) = run(&mut pipe, &bg, epoch, &mut graphics)? {
                if SESSION.load(Ordering::SeqCst) != epoch {
                    break;
                }
                let next_asset = engine::immersive_asset(text(&next["key"]))?;
                bg = background(next, next_asset)?;
                if SESSION.load(Ordering::SeqCst) == epoch {
                    wall::rotated(&bg.scene)
                }
            }
            Ok(())
        })();
        if SESSION.load(Ordering::SeqCst) == epoch {
            LIVE.store(false, Ordering::SeqCst);
            wall::status(if result.is_ok() {
                "分层已断开"
            } else if bg.mime == "engine-scene" {
                "场景分层已停止。请确认引擎正在播放、Windows 允许窗口捕获，或改用标准模式"
            } else {
                "未能保持分层连接，已停止。请退出客户端后重试或使用标准模式"
            });
        }
    });
    Ok(())
}
#[test]
fn only_workspace_origins() {
    assert!(eligible("app://-/thread/1"));
    for s in [
        "https://example.org",
        "app://-@example.org/",
        "app://other/",
        "devtools://devtools/",
    ] {
        assert!(!eligible(s))
    }
}

#[cfg(test)]
#[test]
#[ignore = "opens the signed app with a disposable profile; run in an isolated test environment only"]
fn isolated_codex_smoke() -> Result<()> {
    let exe = package()?;
    let d = std::env::var("SKILLBOX_EMPTY_TEST_PROFILE")?;
    ensure!(
        Path::new(&d).is_absolute()
            && !Path::new(&d).exists()
            && !d.contains('"')
            && d.ends_with("EmptyProfile"),
        "use a new test profile"
    );
    ensure!(
        std::env::var("CODEX_HOME")? == format!("{d}-home"),
        "missing test home"
    );
    let mut pipe = Pipe::start(&exe, &format!("--user-data-dir=\"{d}\" --no-first-run"))?;
    let start = Instant::now();
    loop {
        let r = pipe.ask("", "Target.getTargets", json!({}))?;
        let workspaces = r["targetInfos"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|p| p["type"] == "page" && eligible(text(&p["url"])))
            .count();
        if workspaces > 0 {
            println!("anonymous pipe connected, isolated workspace origins: {workspaces}");
            if let Ok(video) = std::env::var("SKILLBOX_ISOLATED_VIDEO") {
                std::thread::sleep(Duration::from_secs(9));
                let p = r["targetInfos"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|p| p["type"] == "page" && eligible(text(&p["url"])))
                    .unwrap();
                let result = isolated_media(&mut pipe, text(&p["targetId"]), &video);
                let _ = pipe.ask("", "Browser.close", json!({}));
                return result;
            }
            break;
        }
        ensure!(
            start.elapsed().as_secs() < 25,
            "No workspace origin in test instance"
        );
        std::thread::sleep(Duration::from_millis(450));
    }
    std::thread::sleep(Duration::from_secs(4));
    Ok(())
}
// Additional opt-in smoke check. Only the child started by isolated_codex_smoke
// can own this anonymous pipe. Decline any page with a real editor.
#[cfg(test)]
fn isolated_media(pipe: &mut Pipe, target: &str, video: &str) -> Result<()> {
    let attached = pipe.ask(
        "",
        "Target.attachToTarget",
        json!({"targetId":target,"flatten":true}),
    )?;
    let session = text(&attached["sessionId"]);
    let tree = pipe.ask(session, "Page.getFrameTree", json!({}))?;
    let frame = &tree["frameTree"]["frame"];
    ensure!(eligible(text(&frame["url"])), "unexpected page");
    let id = pipe.ask(
        session,
        "Page.createIsolatedWorld",
        json!({"frameId":frame["id"],"worldName":"SkillBox fixture"}),
    )?["executionContextId"]
        .as_u64()
        .context("no context")?;
    ensure!(pipe.eval(session,id,r#"(()=>{
      if(!document.body||document.querySelector('.ProseMirror,[contenteditable="true"]'))return false;
      const node=document.createElement('div');node.hidden=true;node.id="sb-empty-test";node.className="thread-scroll-layout";
      const placeholder=document.createElement("div");placeholder.className="ProseMirror";placeholder.contentEditable="true";
      node.append(placeholder);document.body.append(node);return true;
    })()"#)?==true,"test requires an empty signed-out window");
    let library = engine::catalog(true)?;
    let rows = library["rows"].as_array().context("no library")?;
    let stock = rows
        .iter()
        .find(|r| r["group"] == "内置" && r["label"] == "Deep Space")
        .context("missing scene")?;
    let clip = rows
        .iter()
        .find(|r| r["kind"] == "视频" && r["label"] == video)
        .context("missing test video")?;
    let runtime = capture::Runtime::new()?;
    for row in [clip, stock, clip] {
        println!("Testing {}", text(&row["kind"]));
        let key = text(&row["key"]);
        let bg = background(
            json!({"key":key,"opacity":45,"blur":2,"motion":true,"code":70,"glass":75,"chat":15}),
            engine::immersive_asset(key)?,
        )?;
        let ctx =
            connect(pipe, session, &bg, SESSION.load(Ordering::SeqCst))?.context("no fixture")?;
        if row["kind"] == "场景" {
            let mut cap = capture::Stream::open(&runtime, key, || true)?;
            let mut decoded = 0;
            for _ in 0..50 {
                std::thread::sleep(Duration::from_millis(140));
                if let Some(bytes) = cap.next()? {
                    if pipe.eval(
                        session,
                        ctx,
                        &format!("globalThis.sbWall.frame('{}')", STANDARD.encode(bytes)),
                    )? == true
                    {
                        std::thread::sleep(Duration::from_millis(125));
                        if pipe.eval(
                            session,
                            ctx,
                            "document.querySelector('#skillbox-scene-v21')?.width>500",
                        )? == true
                        {
                            decoded += 1
                        }
                    }
                }
                if decoded >= 3 {
                    break;
                }
            }
            println!("Frames painted in disposable app window: {decoded}");
            ensure!(decoded >= 3, "no decoded frames");
        } else {
            let mut loaded = false;
            for _ in 0..25 {
                std::thread::sleep(Duration::from_millis(180));
                loaded = pipe.eval(
                    session,
                    ctx,
                    "document.querySelector('#skillbox-scene-v21')?.videoWidth>0",
                )? == true;
                if loaded {
                    break;
                }
            }
            println!("Video decoded in disposable app window: {loaded}");
            ensure!(loaded, "video unavailable");
        }
        ensure!(
            pipe.eval(session, ctx, "globalThis.sbWall.remove()")? == true,
            "cleanup"
        );
    }
    pipe.eval(
        session,
        id,
        "document.getElementById('sb-empty-test')?.remove()",
    )?;
    Ok(())
}
