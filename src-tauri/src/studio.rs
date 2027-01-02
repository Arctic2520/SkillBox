//! Local, opt-in visual integrations. Only generated assets and user-picked media are exposed.
use super::*;
use std::{io::Write, os::windows::process::CommandExt, process::Command};
const LIMIT: u64 = 128 * 1024 * 1024;
const RUN: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
const STREAMS: [(&str, &[u8]); 3] = [
    (
        "tidal",
        include_bytes!("../../integrations/themes/tidal.svg"),
    ),
    ("dawn", include_bytes!("../../integrations/themes/dawn.svg")),
    ("pine", include_bytes!("../../integrations/themes/pine.svg")),
];
const PLUGIN: [(&str, &[u8]); 4] = [
    (
        "package.json",
        include_bytes!("../../integrations/dsh-skillbox/package.json"),
    ),
    (
        "cordis.patch.yml",
        include_bytes!("../../integrations/dsh-skillbox/cordis.patch.yml"),
    ),
    (
        "index.js",
        include_bytes!("../../integrations/dsh-skillbox/index.js"),
    ),
    (
        "client.js",
        include_bytes!("../../integrations/dsh-skillbox/client.js"),
    ),
];
fn startup(set: Option<bool>) -> Result<bool> {
    let exe = std::env::current_exe()?;
    let arg = format!("\"{}\" --tray", exe.display());
    let reg = |args: &[&str]| {
        Command::new(
            PathBuf::from(std::env::var_os("SystemRoot").context("Windows 目录不可用")?)
                .join("System32/reg.exe"),
        )
        .args(args)
        .creation_flags(0x08000000)
        .output()
        .map_err(anyhow::Error::from)
    };
    let read = || -> Result<bool> {
        let o = reg(&["query", RUN, "/v", "SkillBox"])?;
        Ok(o.status.success() && String::from_utf8_lossy(&o.stdout).contains("--tray"))
    };
    if let Some(on) = set {
        if on {
            ensure!(
                reg(&["add", RUN, "/v", "SkillBox", "/t", "REG_SZ", "/d", &arg, "/f"])?
                    .status
                    .success(),
                "无法设置登录启动"
            );
        } else if read()? {
            ensure!(
                reg(&["delete", RUN, "/v", "SkillBox", "/f"])?
                    .status
                    .success(),
                "无法取消登录启动"
            );
        }
        ensure!(read()? == on, "登录启动未生效，请检查 Windows 启动应用设置");
    }
    read()
}
fn ensure_dir(p: &Path) -> Result<()> {
    for dir in p.ancestors().take_while(|d| *d != home()) {
        ensure!(!link(dir), "目标路径包含链接，停止写入");
    }
    fs::create_dir_all(p)?;
    Ok(())
}
fn atomic(path: &Path, data: &[u8]) -> Result<()> {
    let dir = path.parent().context("无目录")?;
    ensure_dir(dir)?;
    ensure!(!link(path), "拒绝写入链接");
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    tmp.write_all(data)?;
    tmp.as_file().sync_all()?;
    tmp.persist(path)?;
    Ok(())
}
fn write_json(path: &Path, v: &Value) -> Result<()> {
    atomic(path, &serde_json::to_vec_pretty(v)?)
}
pub fn detect(data: &[u8]) -> Result<&'static str> {
    ensure!(
        data.len() >= 16 && data.len() as u64 <= LIMIT,
        "文件为空或超过 128 MB"
    );
    if data.starts_with(b"\x89PNG\r\n\x1a\n") {
        Ok("png")
    } else if data.starts_with(b"\xff\xd8\xff") {
        Ok("jpg")
    } else if data.starts_with(b"GIF89a") || data.starts_with(b"GIF87a") {
        Ok("gif")
    } else if data.starts_with(b"RIFF") && &data[8..12] == b"WEBP" {
        Ok("webp")
    } else if &data[4..8] == b"ftyp"
        && [b"isom", b"iso2", b"mp42", b"mp41", b"avc1", b"M4V "]
            .iter()
            .any(|tag| tag.as_slice() == &data[8..12])
    {
        Ok("mp4")
    } else if data.starts_with(b"\x1a\x45\xdf\xa3")
        && data[..data.len().min(128)].windows(4).any(|x| x == b"webm")
    {
        Ok("webm")
    } else {
        bail!("请选择 PNG、JPG、WebP、GIF、MP4 或 WebM 文件")
    }
}
fn library(base: &Path) -> PathBuf {
    base.join("wallpapers")
}
pub fn read_asset(base: &Path, key: &str) -> Result<(Vec<u8>, String)> {
    if let Some((_, bytes)) = STREAMS.iter().find(|(name, _)| *name == key) {
        return Ok((bytes.to_vec(), "svg".into()));
    }
    let (id, ext) = key.split_once('.').context("请先选一份壁纸")?;
    ensure!(
        id.len() == 64
            && id.chars().all(|v| v.is_ascii_hexdigit())
            && ["png", "jpg", "webp", "gif", "mp4", "webm"].contains(&ext),
        "素材标识错误"
    );
    let p = library(base).join(key);
    ensure!(!link(&p) && p.metadata()?.len() <= LIMIT, "素材不可用");
    let bytes = fs::read(p)?;
    ensure!(
        detect(&bytes)? == ext && hash(&bytes) == id,
        "素材已变化，请重新导入"
    );
    Ok((bytes, ext.into()))
}
#[tauri::command]
pub async fn media(
    app: AppHandle,
    window: tauri::WebviewWindow,
    key: String,
) -> std::result::Result<tauri::ipc::Response, String> {
    if window.label() != "main" && !(window.label() == "wall" && wall::current()["key"] == key) {
        return Err("无权读取媒体".into());
    }
    tauri::async_runtime::spawn_blocking(move || -> Result<_> {
        if key.starts_with("we-") {
            return Ok(tauri::ipc::Response::new(engine::preview(&key)?));
        }
        let (data, _) = read_asset(&app.path().app_local_data_dir()?, &key)?;
        Ok(tauri::ipc::Response::new(data))
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())
}
fn agdir() -> PathBuf {
    home().join(".gemini/config/plugins/skillbox-scenes")
}
fn dshdir() -> PathBuf {
    home().join(".dsh/profiles/desktop")
}
fn wall_dir() -> PathBuf {
    home().join(".dsh/skillbox-wall")
}
fn ag_theme(bytes: &[u8], ext: &str, opacity: u64) -> Result<()> {
    ensure!(
        matches!(ext, "svg" | "webp" | "png" | "jpg"),
        "该客户端支持内置动画、静态图和 WebP，请更换素材"
    );
    let p = agdir();
    let marker = p.join(".skillbox-owner");
    ensure!(
        !p.exists() || fs::read_to_string(&marker).ok().as_deref() == Some("v2"),
        "已存在其他同名主题，未覆盖"
    );
    atomic(&marker, b"v2")?;
    let file = format!("assets/scene-{}.{}", hash(bytes), ext);
    atomic(&p.join(&file), bytes)?;
    let art = json!({"src":file,"rendering":"auto","opacity":opacity as f64/100.});
    let seeds = json!({"background":"#101724","foreground":"#E5EDF8","primary":"#91B9FC","primaryForeground":"#102444","sidebar":"#131E30","card":"#182339","border":"#A5BDEF33","cardBorder":"#AAC5E537","homeGlow":"#7F92FF28","success":"#4FC58E","warning":"#F3C087","error":"#F494A1","sidebarStrong":"#101825","cardStrong":"#20304B","borderStrong":"#ACC4EB42","cardBorderStrong":"#B1CAFF50"});
    write_json(
        &p.join("themes/skillbox-night.json"),
        &json!({"id":"skillbox-night","label":"SkillBox · 夜航","mode":"dark","seeds":seeds,"wallpapers":{"home":art,"chat":art}}),
    )?;
    write_json(
        &p.join("plugin.json"),
        &json!({"name":"skillbox-scenes","version":"2.0.0","displayName":"SkillBox Scenes","description":"Local background for Home and Chat","author":{"name":"Arctic2520"}}),
    )
}
fn dsh_plugin(enabled: bool) -> Result<()> {
    let dir = dshdir();
    let manifest = dir.join("package.json");
    ensure!(
        !link(&manifest) && manifest.is_file(),
        "未找到 DeepSeek 桌面配置，请先运行桌面版"
    );
    let raw = fs::read(&manifest)?;
    let mut pkg: Value = serde_json::from_slice(&raw)?;
    let row = "dsh-skillbox";
    let target = dir.join("node_modules").join(row);
    let marker = target.join(".skillbox-owner");
    ensure!(
        !target.exists() || fs::read_to_string(&marker).ok().as_deref() == Some("v2"),
        "存在其他同名插件，未覆盖"
    );
    let bundles = pkg["dsh"]["profile"]["bundles"]
        .as_array_mut()
        .context("桌面配置格式不兼容")?;
    let was = bundles.iter().any(|x| x == row);
    if !was && !enabled {
        return Ok(());
    }
    ensure!(!was || marker.exists(), "同名插件不属于 SkillBox");
    let backup = wall_dir()
        .join("backups")
        .join(format!("profile-{}.json", now()));
    atomic(&backup, &raw)?;
    if enabled {
        atomic(&marker, b"v2")?;
        for (file, bytes) in PLUGIN {
            atomic(&target.join(file), bytes)?;
        }
        if !was {
            bundles.push(json!(row));
        }
    } else {
        bundles.retain(|x| x != row)
    }
    ensure!(fs::read(&manifest)? == raw, "配置已变化，已取消");
    if was != enabled {
        write_json(&manifest, &pkg)?;
    }
    Ok(())
}
pub fn config(v: &Value) -> Result<Value> {
    let k = text(&v["key"]);
    let opacity = v["opacity"].as_u64().unwrap_or(58).clamp(5, 95);
    let blur = v["blur"].as_u64().unwrap_or(0).min(24);
    ensure!(k.len() < 80, "素材名称过长");
    Ok(json!({"key":k,"opacity":opacity,"blur":blur,"motion":v["motion"]!=false}))
}
fn apply(base: &Path, c: &Connection, target: &str, v: &Value) -> Result<()> {
    ensure!(
        matches!(target, "SkillBox" | "Antigravity" | "DeepSeek"),
        "当前目标无法直接更换背景"
    );
    let mut state = config(v)?;
    let key = text(&state["key"]);
    if key.is_empty() {
        if target == "DeepSeek" {
            write_json(&wall_dir().join("state.json"), &json!({"key":""}))?;
        }
        if target == "Antigravity" {
            let p = agdir();
            if p.exists() {
                ensure!(
                    !link(&p) && fs::read_to_string(p.join(".skillbox-owner"))? == "v2",
                    "非本工具主题"
                );
                let retired = home().join(".gemini/config/skillbox-backups");
                ensure_dir(&retired)?;
                fs::rename(p, retired.join(format!("scenes-{}", now())))?;
            }
        }
    } else {
        let (mut bytes, ext) = read_asset(base, key)?;
        if ext == "svg" && state["motion"] == false {
            let svg = String::from_utf8(bytes)?;
            bytes = svg
                .replace("</style>", "*{animation:none!important}</style>")
                .into_bytes();
        }
        if target == "Antigravity" {
            ag_theme(&bytes, &ext, state["opacity"].as_u64().unwrap())?;
        }
        if target == "DeepSeek" {
            let key = format!("{}.{}", hash(&bytes), ext);
            atomic(&wall_dir().join(&key), &bytes)?;
            let mut active = state.clone();
            active["key"] = json!(key);
            write_json(&wall_dir().join("state.json"), &active)?;
        }
    }
    state["updated"] = json!(now());
    put(c, &format!("scene:{target}"), &state)
}
fn panel(base: &Path, c: &Connection) -> Result<Value> {
    let mut items = Vec::new();
    if let Ok(files) = fs::read_dir(library(base)) {
        for f in files.flatten() {
            let key = leaf(&f.path());
            let meta = get(c, &format!("asset:{key}"));
            if meta.is_string() {
                items.push(json!({"key":key,"label":meta}));
            }
        }
    }
    let dsh = fs::read(dshdir().join("package.json"))
        .ok()
        .and_then(|v| serde_json::from_slice::<Value>(&v).ok());
    let enabled = dsh
        .as_ref()
        .and_then(|v| v["dsh"]["profile"]["bundles"].as_array())
        .is_some_and(|v| v.iter().any(|x| x == "dsh-skillbox"))
        && dshdir()
            .join("node_modules/dsh-skillbox/client.js")
            .is_file();
    let live = wall_dir()
        .join("active")
        .metadata()
        .and_then(|m| m.modified())
        .ok()
        .and_then(|d| d.elapsed().ok())
        .is_some_and(|d| d.as_secs() < 22);
    Ok(
        json!({"items":items,"SkillBox":get(c,"scene:SkillBox"),"Antigravity":get(c,"scene:Antigravity"),"DeepSeek":get(c,"scene:DeepSeek"),"ag":agdir().join("plugin.json").is_file(),"dsh":enabled,"online":live,"startup":startup(None).unwrap_or(false)}),
    )
}
pub fn command(app: &AppHandle, op: &str, a: &Value) -> Result<Value> {
    let base = app.path().app_local_data_dir()?;
    let c = db(&base)?;
    if op == "studio_active" {
        return Ok(get(&c, "scene:SkillBox"));
    }
    if op == "studio_open" {
        let url = match text(&a["target"]) {
            "Codex" => "https://github.com/CCDawn/Codex-Dynamic-Skin/blob/main/windows/README.md",
            "Antigravity" => "https://antigravity.google/docs/themes/",
            "DeepSeek" => "https://github.com/deepseek-ai/deepseek-harness",
            _ => bail!("无效链接"),
        };
        Command::new(
            PathBuf::from(std::env::var_os("SystemRoot").context("Windows 目录不可用")?)
                .join("explorer.exe"),
        )
        .arg(url)
        .spawn()?;
        return Ok(json!(true));
    }
    let _lock = WRITE
        .try_lock()
        .map_err(|_| anyhow::anyhow!("正在写入，请稍后再试"))?;
    match op {
        "studio_read" => {}
        "studio_startup" => {
            startup(Some(a["value"] == true))?;
        }
        "studio_import" => {
            let Some(p) = rfd::FileDialog::new()
                .add_filter(
                    "图片与视频",
                    &["jpg", "jpeg", "png", "webp", "gif", "mp4", "webm"],
                )
                .pick_file()
            else {
                return Ok(Value::Null);
            };
            ensure!(
                p.is_file() && !link(&p) && p.metadata()?.len() <= LIMIT,
                "仅支持 128 MB 内的本地媒体"
            );
            let data = fs::read(&p)?;
            let ext = detect(&data)?;
            let key = format!("{}.{}", hash(&data), ext);
            atomic(&library(&base).join(&key), &data)?;
            put(&c, &format!("asset:{key}"), &json!(leaf(&p)))?;
            let mut value = panel(&base, &c)?;
            value["imported"] = json!(key);
            return Ok(value);
        }
        "studio_plugin" => {
            dsh_plugin(a["value"] == true)?;
        }
        "studio_apply" => {
            apply(&base, &c, text(&a["target"]), &a["value"])?;
        }
        _ => bail!("无效操作"),
    }
    panel(&base, &c)
}
#[test]
fn bounds_and_formats() {
    assert!(detect(b"anything").is_err());
    assert!(detect(b"<svg onload='x'></svg>").is_err());
    assert_eq!(detect(b"\x89PNG\r\n\x1a\n........").unwrap(), "png");
    let v = config(&json!({"blur":500,"opacity":0,"unknown":true})).unwrap();
    assert_eq!(v["blur"], 24);
    assert_eq!(v["opacity"], 5);
    assert!(v.get("unknown").is_none());
    let tmp = tempfile::tempdir().unwrap();
    assert!(read_asset(tmp.path(), "../a.png").is_err());
    assert!(read_asset(tmp.path(), "tidal").is_ok());
}
#[test]
fn install_and_restore() {
    let tmp = tempfile::tempdir().unwrap();
    TESTDIR.with(|d| *d.borrow_mut() = Some(tmp.path().to_owned()));
    let c = db(tmp.path()).unwrap();
    let m = dshdir().join("package.json");
    let seed = json!({"dsh":{"profile":{"bundles":["user"]}},"custom":1});
    write_json(&m, &seed).unwrap();
    dsh_plugin(true).unwrap();
    dsh_plugin(true).unwrap();
    dsh_plugin(false).unwrap();
    assert_eq!(
        serde_json::from_slice::<Value>(&fs::read(m).unwrap()).unwrap(),
        seed
    );
    apply(tmp.path(), &c, "Antigravity", &json!({"key":"tidal"})).unwrap();
    assert!(agdir().join("plugin.json").is_file());
    apply(tmp.path(), &c, "Antigravity", &json!({})).unwrap();
    assert!(!agdir().exists());
    apply(tmp.path(), &c, "DeepSeek", &json!({"key":"dawn"})).unwrap();
    assert!(wall_dir().join("state.json").is_file());
    TESTDIR.with(|d| *d.borrow_mut() = None);
}
