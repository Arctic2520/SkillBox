//! Only named playback windows created for SkillBox. Never control desktop playback.
use super::*;
use std::{os::windows::process::CommandExt, process::Command, time::Instant};
use windows_sys::Win32::{Foundation::HWND, System::Threading::*, UI::WindowsAndMessaging::*};

pub fn system_ps(script: &str) -> Result<String> {
    let output = Command::new(
        PathBuf::from(std::env::var_os("SystemRoot").context("Windows 不可用")?)
            .join("System32/WindowsPowerShell/v1.0/powershell.exe"),
    )
    .env(
        "PSModulePath",
        PathBuf::from(std::env::var_os("SystemRoot").context("Windows 不可用")?)
            .join("System32/WindowsPowerShell/v1.0/Modules"),
    )
    .args(["-NoProfile", "-NonInteractive", "-Command", script])
    .creation_flags(0x08000000)
    .output()?;
    ensure!(output.status.success(), "未找到已签名的客户端，请检查安装");
    Ok(String::from_utf8(output.stdout)?.trim().to_string())
}

#[derive(Clone)]
pub struct Project {
    pub key: String,
    label: String,
    group: String,
    kind: String,
    dir: PathBuf,
    preview: Option<PathBuf>,
    video: Option<PathBuf>,
    revision: u64,
}
#[derive(Clone, Default)]
struct Library {
    exe: PathBuf,
    items: Vec<Project>,
    skipped: usize,
}
static CATALOG: Mutex<Option<Library>> = Mutex::new(None);
fn local(dir: &Path, name: &str) -> Option<PathBuf> {
    if name.is_empty() || name.contains(['/', '\\', ':']) || name.starts_with('.') {
        return None;
    }
    let p = dir.join(name);
    (p.is_file() && !link(&p)).then_some(p)
}
fn project(dir: PathBuf, group: &str) -> Option<Project> {
    if link(&dir) || !dir.is_dir() {
        return None;
    }
    let manifest = local(&dir, "project.json")?;
    if manifest.metadata().ok()?.len() > 4_194_304 {
        return None;
    }
    let raw = fs::read_to_string(&manifest).ok()?;
    let v: Value = serde_json::from_str(raw.trim_start_matches('\u{feff}')).ok()?;
    let f = text(&v["file"]);
    let kind = text(&v["type"]).to_lowercase();
    let ext = f.rsplit('.').next()?.to_lowercase();
    let genre = match (kind.as_str(), ext.as_str()) {
        ("video" | "", "mp4" | "webm") if local(&dir, f).is_some() => "视频",
        ("scene" | "", "json" | "pkg")
            if !f.contains(['/', '\\', ':'])
                && (local(&dir, f).is_some() || local(&dir, "scene.pkg").is_some()) =>
        {
            "场景"
        }
        _ => return None,
    };
    let mut label: String = text(&v["title"])
        .trim()
        .chars()
        .filter(|c| !c.is_control())
        .take(75)
        .collect();
    if label.is_empty() {
        label = leaf(&dir)
    }
    let preview = local(&dir, text(&v["preview"])).filter(|p| {
        p.extension().and_then(|s| s.to_str()).is_some_and(|ext| {
            matches!(
                ext.to_lowercase().as_str(),
                "jpg" | "jpeg" | "gif" | "webp" | "png"
            )
        })
    });
    let key = format!("we-{}", hash(dir.to_string_lossy().as_bytes()));
    Some(Project {
        key,
        label,
        group: group.into(),
        kind: genre.into(),
        revision: [Some(&manifest), preview.as_ref(), local(&dir, f).as_ref()]
            .into_iter()
            .flatten()
            .filter_map(|p| p.metadata().ok())
            .fold(0u64, |s, m| {
                s.wrapping_mul(31)
                    ^ m.len()
                    ^ m.modified()
                        .ok()
                        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                        .map_or(0, |v| v.as_millis() as u64)
            }),
        video: if genre == "视频" {
            local(&dir, f)
        } else {
            None
        },
        dir,
        preview,
    })
}
fn scan_engine() -> Result<Library> {
    let location = system_ps(
        r#"[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false);$ErrorActionPreference='Stop'
$roots='HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall','HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall','HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall'
foreach($r in $roots){$k=Join-Path $r 'Steam App 431960';if(Test-Path -LiteralPath $k){$dir=(Get-ItemProperty -LiteralPath $k).InstallLocation;$p=Join-Path $dir 'wallpaper64.exe';if(Test-Path -LiteralPath $p){$s=Get-AuthenticodeSignature -LiteralPath $p;if($s.Status -eq 'Valid' -and $s.SignerCertificate.Subject -match 'Skutta Software'){Write-Output $p;exit 0}}}}
exit 2"#,
    )?;
    let exe = PathBuf::from(location);
    ensure!(exe.is_absolute() && exe.is_file(), "未找到壁纸引擎");
    scan_folders(exe)
}
fn scan_folders(exe: PathBuf) -> Result<Library> {
    let root = exe.parent().context("引擎路径无效")?;
    let steam = root
        .parent()
        .and_then(|p| p.parent())
        .context("素材库路径无效")?;
    let mut items = vec![];
    let mut skipped = 0;
    for (folder, group) in [
        (root.join("projects/defaultprojects"), "内置"),
        (steam.join("workshop/content/431960"), "创意工坊"),
        (root.join("projects/myprojects"), "我的项目"),
    ] {
        if link(&folder) {
            continue;
        }
        if let Ok(dir) = fs::read_dir(&folder) {
            for f in dir.flatten().take(3000) {
                if !f.path().is_dir() {
                    continue;
                }
                if let Some(row) = project(f.path(), group) {
                    items.push(row)
                } else {
                    skipped += 1
                }
            }
        }
    }
    items.sort_by_key(|p| p.label.to_lowercase());
    Ok(Library {
        exe,
        items,
        skipped,
    })
}
pub fn catalog(force: bool) -> Result<Value> {
    library(force, false)
}
pub fn library(force: bool, sync: bool) -> Result<Value> {
    let mut cache = CATALOG.lock().unwrap();
    if force || cache.is_none() {
        *cache = Some(scan_engine().context("请安装 Steam 版 Wallpaper Engine，并确认发布者签名")?)
    } else if sync {
        if let Some(checked) = cache.as_ref() {
            *cache = Some(scan_folders(checked.exe.clone())?)
        }
    }
    let lib = cache.as_ref().unwrap();
    let rows:Vec<_>=lib.items.iter().map(|p|json!({"key":p.key,"label":p.label,"group":p.group,"kind":p.kind,"preview":p.preview.is_some(),"rev":p.revision.to_string(),"size":p.video.as_ref().and_then(|v|v.metadata().ok()).map(|m|m.len())})).collect();
    Ok(json!({"rows":rows,"skipped":lib.skipped}))
}
fn find(key: &str) -> Result<(PathBuf, Project)> {
    let cache = CATALOG.lock().unwrap();
    let lib = cache.as_ref().context("请刷新 Wallpaper Engine")?;
    let row = lib
        .items
        .iter()
        .find(|p| p.key == key)
        .context("项目已移除")?;
    Ok((lib.exe.clone(), row.clone()))
}
pub fn immersive_asset(key: &str) -> Result<(Vec<u8>, String)> {
    catalog(true)?;
    let (_, row) = find(key)?;
    let item = project(row.dir.clone(), &row.group).context("素材已移除，请重新选择")?;
    if let Some(path) = item.video {
        use std::io::Read;
        const CAP: u64 = 128 * 1024 * 1024;
        let file = fs::File::open(path)?;
        if file.metadata()?.len() > CAP {
            return Ok((vec![], "engine-scene".into()));
        }
        let mut data = Vec::new();
        file.take(CAP + 1).read_to_end(&mut data)?;
        let ext = studio::detect(&data)?;
        ensure!(matches!(ext, "mp4" | "webm"), "不是受支持的视频");
        return Ok((data, ext.to_string()));
    }
    ensure!(item.kind == "场景", "素材类型不受支持");
    Ok((vec![], "engine-scene".into()))
}
pub fn preview(key: &str) -> Result<Vec<u8>> {
    let (_, p) = find(key)?;
    let img = p.preview.context("无预览")?;
    ensure!(
        !link(&p.dir) && !link(&img) && img.metadata()?.len() <= 6 * 1024 * 1024,
        "无预览"
    );
    let b = fs::read(img)?;
    ensure!(
        b.starts_with(b"\x89PNG")
            || b.starts_with(b"GIF8")
            || b.starts_with(b"\xff\xd8")
            || b.get(8..12) == Some(b"WEBP"),
        "无预览"
    );
    Ok(b)
}
// Tauri can terminate worker threads before Drop runs. Close only our named players.
static PLAYERS: Mutex<Vec<(PathBuf, String)>> = Mutex::new(Vec::new());
static QUITTING: AtomicBool = AtomicBool::new(false);
fn close_named(exe: &Path, name: &str) {
    if let Ok(mut child) = Command::new(exe)
        .current_dir(exe.parent().unwrap())
        .args(["-control", "closeWallpaper", "-location", name])
        .creation_flags(0x08000000)
        .spawn()
    {
        std::thread::spawn(move || {
            let _ = child.wait();
        });
    }
}
pub fn on_exit() {
    QUITTING.store(true, Ordering::SeqCst);
    let remaining = std::mem::take(&mut *PLAYERS.lock().unwrap());
    for (exe, name) in remaining {
        close_named(&exe, &name)
    }
}
pub struct Player {
    exe: PathBuf,
    name: String,
    pub hwnd: isize,
    pub started: Instant,
}
impl Player {
    pub fn launch(key: &str) -> Result<Self> {
        catalog(true)?;
        let (exe, p) = find(key)?;
        ensure!(
            project(p.dir.clone(), &p.group).is_some(),
            "素材已失效，请重新扫描"
        );
        let name = format!("SkillBoxScene-{}-{}", std::process::id(), now());
        let mut players = PLAYERS.lock().unwrap();
        ensure!(!QUITTING.load(Ordering::SeqCst), "正在退出");
        let mut child = Command::new(&exe)
            .current_dir(exe.parent().unwrap())
            .args(["-control", "openWallpaper", "-file"])
            .arg(p.dir.join("project.json"))
            .args([
                "-playInWindow",
                &name,
                "-width",
                "1280",
                "-height",
                "720",
                "-x",
                "-12000",
                "-y",
                "-12000",
                "-borderless",
            ])
            .creation_flags(0x08000000)
            .spawn()?;
        std::thread::spawn(move || {
            let _ = child.wait();
        });
        players.push((exe.clone(), name.clone()));
        Ok(Self {
            exe,
            name,
            hwnd: 0,
            started: Instant::now(),
        })
    }
    pub fn locate(&mut self) -> bool {
        let title: Vec<u16> = self.name.encode_utf16().chain(Some(0)).collect();
        unsafe {
            let h = FindWindowW(std::ptr::null(), title.as_ptr());
            if h.is_null() {
                return false;
            }
            let mut pid = 0;
            GetWindowThreadProcessId(h, &mut pid);
            let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if process.is_null() {
                return false;
            }
            let mut buf = [0u16; 1024];
            let mut n = buf.len() as u32;
            let ok = QueryFullProcessImageNameW(process, 0, buf.as_mut_ptr(), &mut n) != 0;
            windows_sys::Win32::Foundation::CloseHandle(process);
            if !ok
                || !String::from_utf16_lossy(&buf[..n as usize])
                    .eq_ignore_ascii_case(&self.exe.to_string_lossy())
            {
                return false;
            }
            if self.hwnd != h as isize {
                let ex = GetWindowLongW(h, GWL_EXSTYLE) as u32;
                SetWindowLongW(
                    h,
                    GWL_EXSTYLE,
                    ((ex | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TRANSPARENT | WS_EX_LAYERED)
                        & !WS_EX_APPWINDOW) as i32,
                );
                SetWindowPos(
                    h,
                    HWND_NOTOPMOST,
                    -12000,
                    -12000,
                    0,
                    0,
                    SWP_NOACTIVATE | SWP_NOSIZE | SWP_FRAMECHANGED,
                );
                if GetWindowLongW(h, GWL_EXSTYLE) as u32
                    & (WS_EX_TRANSPARENT | WS_EX_LAYERED | WS_EX_NOACTIVATE)
                    != WS_EX_TRANSPARENT | WS_EX_LAYERED | WS_EX_NOACTIVATE
                {
                    return false;
                }
                self.hwnd = h as isize;
            }
            true
        }
    }
}
impl Drop for Player {
    fn drop(&mut self) {
        if self.hwnd != 0 && self.locate() {
            unsafe {
                ShowWindowAsync(self.hwnd as HWND, SW_HIDE);
            }
        }
        let mut players = PLAYERS.lock().unwrap();
        if let Some(i) = players.iter().position(|(_, name)| name == &self.name) {
            players.swap_remove(i);
            close_named(&self.exe, &self.name);
        }
    }
}
#[test]
fn project_filters() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path();
    fs::write(p.join("scene.pkg"), "").unwrap();
    for (kind, f, valid) in [
        ("scene", "scene.json", true),
        ("web", "index.html", false),
        ("application", "app.exe", false),
        ("scene", "../scene.json", false),
    ] {
        fs::write(
            p.join("project.json"),
            json!({"type":kind,"file":f}).to_string(),
        )
        .unwrap();
        assert_eq!(project(p.into(), "Test").is_some(), valid);
    }
}

#[test]
#[ignore = "starts one installed stock wallpaper in a named player"]
fn stock_scene_smoke() -> Result<()> {
    let v = catalog(true)?;
    let rows = v["rows"].as_array().unwrap();
    println!("supported={} skipped={}", rows.len(), v["skipped"]);
    let first = rows
        .iter()
        .find(|p| p["group"] == "内置" && p["kind"] == "场景" && p["preview"] == true)
        .context("no stock scene")?;
    let key = text(&first["key"]);
    ensure!(!preview(key)?.is_empty(), "no preview");
    let mut p = Player::launch(key)?;
    while p.started.elapsed() < Duration::from_secs(25) {
        if p.locate() {
            println!("Verified dedicated playback window");
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(310));
    }
    bail!("no named window")
}
#[test]
fn workshop_download_sync_and_removal() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let exe = tmp.path().join("common/wallpaper_engine/wallpaper64.exe");
    let folder = tmp.path().join("workshop/content/431960/42");
    fs::create_dir_all(&folder)?;
    fs::write(
        folder.join("project.json"),
        json!({"type":"video","file":"sample.mp4","title":"fixture"}).to_string(),
    )?;
    assert!(scan_folders(exe.clone())?.items.is_empty());
    let file = folder.join("sample.mp4");
    fs::write(&file, b"testftypisom00000000")?;
    let first = scan_folders(exe.clone())?.items.remove(0);
    assert_eq!(first.video.as_ref(), Some(&file));
    assert_eq!(first.group, "创意工坊");
    fs::write(&file, b"testftypisom000000000000000")?;
    let second = scan_folders(exe.clone())?.items.remove(0);
    assert_eq!(first.key, second.key);
    assert_ne!(first.revision, second.revision);
    fs::remove_file(file)?;
    assert!(scan_folders(exe)?.items.is_empty());
    Ok(())
}
