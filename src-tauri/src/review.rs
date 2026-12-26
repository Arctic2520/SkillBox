//! Prepare -> inspect -> commit. The frontend only receives opaque item indices.
//! Prepared archives are owned by a TempDir. Never execute files during inspection.
use super::*;
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicU64, Ordering as Order};
use std::time::{Duration, Instant};

struct Pending {
    _tmp: tempfile::TempDir,
    created: Instant,
    serial: u64,
    items: Vec<Entry>,
}
struct Entry {
    src: PathBuf,
    id: String,
    hash: String,
    source: String,
    blocked: bool,
    review: bool,
}
static STAGING: Mutex<Option<Pending>> = Mutex::new(None);
static NEXT: AtomicU64 = AtomicU64::new(1);

fn sensitive(file: &str) -> bool {
    let s = file
        .rsplit(['\\', '/'])
        .next()
        .unwrap_or(file)
        .to_ascii_lowercase();
    matches!(
        s.as_str(),
        ".npmrc"
            | ".pypirc"
            | ".netrc"
            | "credentials.json"
            | "auth.json"
            | "id_rsa"
            | "id_ed25519"
            | "secrets.json"
            | "cookies.txt"
    ) || s == ".env"
        || (s.starts_with(".env.") && !s.ends_with(".example"))
        || [".p12", ".pfx", ".key", ".pem", ".kdbx"]
            .iter()
            .any(|x| s.ends_with(x))
}
fn executable(file: &str) -> bool {
    let s = file.to_ascii_lowercase();
    let ext = s.rsplit('.').next().unwrap_or_default();
    matches!(
        ext,
        "js" | "ts"
            | "cjs"
            | "mjs"
            | "ps1"
            | "psm1"
            | "sh"
            | "bat"
            | "cmd"
            | "py"
            | "pyw"
            | "lua"
            | "vbs"
            | "rb"
            | "pl"
            | "msi"
            | "exe"
            | "dll"
            | "so"
            | "com"
            | "hta"
            | "scr"
            | "lnk"
            | "jar"
            | "wasm"
            | "reg"
            | "pyd"
    ) || matches!(
        s.as_str(),
        "package.json" | "setup.cfg" | "pyproject.toml" | "requirements.txt" | "makefile"
    ) || s.replace('\\', "/").starts_with("scripts/")
}
pub(super) fn is_attention(file: &str) -> bool {
    sensitive(file)
        || executable(file)
        || !matches!(
            file.to_ascii_lowercase().rsplit('.').next(),
            Some("md" | "txt" | "png" | "jpg" | "jpeg" | "webp" | "gif" | "csv" | "rst")
        )
}
fn notices(root: &Path, names: &[String]) -> Vec<String> {
    let mut alerts = BTreeSet::new();
    let mut scripts = 0;
    let mut size = 0;
    for name in names {
        if sensitive(name) {
            alerts.insert("包含可能存放凭据的配置，已阻止本次安装或更新".to_string());
            continue;
        }
        if executable(name) {
            scripts += 1
        }
        let p = root.join(name);
        let Ok(m) = p.metadata() else { continue };
        if !executable(name) && !name.to_lowercase().ends_with(".md") {
            continue;
        }
        if m.len() > 1024 * 1024 || size + m.len() > 8 * 1024 * 1024 {
            alerts.insert("部分文件超过文本检查上限".into());
            continue;
        }
        size += m.len();
        let Ok(raw) = fs::read_to_string(&p) else {
            alerts.insert("包含非文本程序，无法检查其内容".into());
            continue;
        };
        let lower = raw.to_lowercase();
        for (label, patterns) in [
            (
                "网络请求",
                &[
                    "requests.get(",
                    "requests.post(",
                    "fetch(",
                    "curl ",
                    "invoke-webrequest",
                    "urlopen(",
                    "httpx.",
                ][..],
            ),
            (
                "启动其他进程",
                &[
                    "subprocess.",
                    "os.system(",
                    "child_process",
                    "start-process ",
                    "invoke-expression ",
                ][..],
            ),
            (
                "读取环境或密钥",
                &[
                    "os.environ",
                    "process.env",
                    "getenv(",
                    "$env:",
                    "/.ssh/",
                    "\\.ssh\\",
                ][..],
            ),
            (
                "删除或覆盖文件",
                &[
                    "remove-item ",
                    "shutil.rmtree",
                    "os.remove(",
                    "rm -rf ",
                    "unlink(",
                ][..],
            ),
        ] {
            if patterns.iter().any(|x| lower.contains(x)) && alerts.len() < 20 {
                alerts.insert(format!("{label} · {name}"));
            }
        }
    }
    let mut signals: Vec<_> = alerts.into_iter().collect();
    if scripts > 0 {
        signals.insert(0, format!("{scripts} 个脚本、程序或依赖文件"))
    }
    signals
}
fn skill_paths(root: &Path) -> Result<Vec<PathBuf>> {
    ensure!(root.is_dir() && !link(root), "请选择普通目录或 ZIP 文件");
    if root.join("SKILL.md").is_file() {
        return Ok(vec![root.to_owned()]);
    }
    let mut items = vec![];
    for (index, result) in WalkDir::new(root)
        .max_depth(12)
        .into_iter()
        .filter_entry(|e| {
            e.depth() == 0
                || (!link(e.path())
                    && !matches!(
                        e.file_name().to_str(),
                        Some(".git" | "node_modules" | ".venv" | "__MACOSX" | "target")
                    ))
        })
        .enumerate()
    {
        ensure!(index < 50000, "目录范围过大，请选择更具体的技能子目录");
        let e = result?;
        if e.file_type().is_file()
            && e.file_name()
                .to_string_lossy()
                .eq_ignore_ascii_case("SKILL.md")
        {
            let p = e.path().parent().unwrap();
            if !items.iter().any(|x: &PathBuf| p.starts_with(x)) {
                items.push(p.to_owned())
            }
            ensure!(items.len() <= 500, "一次最多检查 500 项，请缩小范围")
        }
    }
    items.sort_by_key(|p| p.components().count());
    let mut out = Vec::new();
    for p in items {
        if !out.iter().any(|x: &PathBuf| p.starts_with(x)) {
            out.push(p)
        }
    }
    out.sort();
    ensure!(!out.is_empty(), "没有找到包含 SKILL.md 的技能，请核对目录");
    Ok(out)
}
fn derived_source(url: &str, root: &Path, p: &Path) -> String {
    if url.is_empty() || p == root {
        return url.into();
    }
    let Ok(relative) = p.strip_prefix(root) else {
        return String::new();
    };
    if relative.iter().any(|x| !segment(&x.to_string_lossy())) {
        return String::new();
    }
    let path = relative.to_string_lossy().replace('\\', "/");
    let url = url.trim_end_matches('/');
    if url.contains("/tree/") {
        format!("{url}/{path}")
    } else {
        format!("{url}/tree/HEAD/{path}")
    }
}
fn inspect(p: &Path, platform: &str, source: String) -> Result<(Entry, Value)> {
    let m = manifest(p)?;
    ensure!(
        !p.join(".git").exists(),
        "本地仓库请使用 GitHub 链接，或选择不含 .git 的子目录"
    );
    let f = p.join("SKILL.md");
    ensure!(f.metadata()?.len() <= 4194304, "SKILL.md 超过 4 MiB");
    let raw = fs::read_to_string(f)?;
    let (n, desc) = front(&raw)?;
    ensure!(safe(&n), "技能名无法用于 Windows 目录");
    let id = format!("{platform}/{n}");
    let (dest, _) = find(&id)?;
    let mut names: Vec<_> = m.keys().cloned().collect();
    names.sort_by_key(|n| (!n.eq_ignore_ascii_case("SKILL.md"), !is_attention(n)));
    let size: u64 = names
        .iter()
        .filter_map(|n| p.join(n).metadata().ok())
        .map(|m| m.len())
        .sum();
    let mut alerts = notices(p, &names);
    if names
        .iter()
        .any(|n| is_attention(n) && !executable(n) && !sensitive(n))
    {
        alerts.push("含配置或其他格式文件，请检查内容".into())
    }
    if names.len() > 60 {
        alerts.push("文件较多，仅列出前 60 项，安装前请检查完整来源".into())
    }
    if source.is_empty() {
        alerts.extend(
            inventory::lint(&n, &desc, &leaf(p))
                .iter()
                .map(|x| x.to_string()),
        )
    }
    let block = if dest.exists() {
        "已存在，不会覆盖"
    } else if names.iter().any(|s| sensitive(s)) {
        "包含疑似私密配置"
    } else {
        ""
    };
    let hash = digest(&m);
    let v = json!({"id":id,"title":n,"desc":desc.chars().take(260).collect::<String>(),"files":m.len(),"size":size,"alerts":alerts,"block":block,"source":source,"paths":names.iter().take(60).collect::<Vec<_>>(),"hash":hash});
    Ok((
        Entry {
            src: p.into(),
            id,
            source,
            hash,
            blocked: !block.is_empty(),
            review: !alerts.is_empty(),
        },
        v,
    ))
}
pub fn prepare(a: &Value) -> Result<Value> {
    let kind = text(&a["kind"]);
    let platform = text(&a["platform"]);
    ensure!(
        roots().iter().any(|(name, _)| *name == platform),
        "请选择安装目标"
    );
    let tmp = tempfile::tempdir()?;
    let url = if kind == "github" {
        text(&a["url"]).trim()
    } else {
        ""
    };
    let root = if kind == "github" {
        fetch(url, tmp.path())?
    } else {
        let path = if kind == "drop" {
            let p = PathBuf::from(text(&a["path"]));
            ensure!(
                p.is_absolute() && p.is_dir()
                    || p.is_absolute()
                        && p.extension().is_some_and(|s| s.eq_ignore_ascii_case("zip")),
                "请拖入技能文件夹或 ZIP"
            );
            p
        } else {
            let pick = rfd::FileDialog::new();
            let selected = match kind {
                "folder" => pick.pick_folder(),
                "zip" => pick.add_filter("ZIP", &["zip"]).pick_file(),
                _ => bail!("不支持的来源"),
            };
            let Some(p) = selected else {
                return Ok(Value::Null);
            };
            p
        };
        ensure!(!link(&path), "不支持文件链接");
        if path.is_dir() {
            path
        } else {
            unpack(&path, tmp.path(), "")?;
            ensure!(
                !tmp.path().join("skillbox.json").exists(),
                "这是备份文件，请使用设置里的恢复备份"
            );
            tmp.path().to_owned()
        }
    };
    let mut entries: Vec<Entry> = vec![];
    let mut rows = vec![];
    let mut all = 0u64;
    for p in skill_paths(&root)? {
        let source = derived_source(url, &root, &p);
        let (mut item, mut row) = match inspect(&p, platform, source) {
            Ok(d) => d,
            Err(e) => (
                Entry {
                    src: p.clone(),
                    id: String::new(),
                    hash: String::new(),
                    source: String::new(),
                    blocked: true,
                    review: false,
                },
                json!({"title":leaf(&p),"block":e.to_string(),"alerts":[],"paths":[],"files":0,"size":0}),
            ),
        };
        all += row["size"].as_u64().unwrap_or_default();
        ensure!(all <= MAX, "候选文件合计超过 512 MiB，请缩小范围");
        if !item.id.is_empty() && entries.iter().any(|x| x.id.eq_ignore_ascii_case(&item.id)) {
            row["block"] = json!("此来源含同名技能，请分别选择子目录");
            item.blocked = true;
            for (i, other) in entries.iter_mut().enumerate() {
                if other.id.eq_ignore_ascii_case(&item.id) {
                    other.blocked = true;
                    let existing: &mut Value = &mut rows[i];
                    existing["block"] = row["block"].clone();
                }
            }
        }
        rows.push(row);
        entries.push(item);
    }
    let serial = NEXT.fetch_add(1, Order::Relaxed);
    *STAGING.lock().map_err(|_| anyhow::anyhow!("预览不可用"))? = Some(Pending {
        _tmp: tmp,
        created: Instant::now(),
        serial,
        items: entries,
    });
    Ok(json!({"serial":serial,"platform":platform,"rows":rows}))
}
pub fn discard(serial: u64) {
    if let Ok(mut g) = STAGING.lock() {
        if g.as_ref().is_some_and(|p| p.serial == serial) {
            *g = None;
        }
    }
}
pub fn commit(db: &Connection, a: &Value) -> Result<Value> {
    let mut guard = STAGING.lock().map_err(|_| anyhow::anyhow!("预览不可用"))?;
    let pending = guard.as_ref().context("预览已关闭，请重新选择")?;
    ensure!(
        a["serial"] == pending.serial && pending.created.elapsed() < Duration::from_secs(1800),
        "预览已过期，请重新选择"
    );
    let selection = a["indices"].as_array().context("请选择技能")?;
    let mut indices = BTreeSet::new();
    for n in selection {
        let index = n.as_u64().context("选择无效")? as usize;
        let e = pending.items.get(index).context("选择已变化")?;
        ensure!(
            !e.blocked && indices.insert(index),
            "包含不可安装或重复的技能"
        );
        ensure!(!e.review || a["reviewed"] == true, "请先核对脚本和相关提示");
        ensure!(
            !find(&e.id)?.0.exists() && digest(&manifest(&e.src)?) == e.hash,
            "{} 在预览后发生变化，请重新检查",
            e.id
        );
    }
    ensure!(!indices.is_empty(), "请至少选择一个技能");
    let mut installed = vec![];
    let mut errors = vec![];
    for index in indices {
        let e = &pending.items[index];
        let task = (|| -> Result<()> {
            let source = if e.source.is_empty() {
                json!({})
            } else {
                json!({"url":e.source,"base":e.hash,"status":"最新","checked":now()})
            };
            let txn = db.unchecked_transaction()?;
            put(&txn, &format!("source:{}", e.id), &source)?;
            install_checked(&e.id, &e.src, false, Some(&e.hash))?;
            txn.commit()?;
            Ok(())
        })();
        match task {
            Ok(_) => installed.push(e.id.clone()),
            Err(err) => errors.push(format!("{} · {err}", e.id)),
        }
    }
    *guard = None;
    Ok(json!({"installed":installed,"errors":errors}))
}
pub(super) fn report(
    left: &Path,
    right: &Path,
    old: &BTreeMap<String, String>,
    new: &BTreeMap<String, String>,
) -> Value {
    let mut details = vec![];
    let mut flagged = false;
    let mut blocked = false;
    let mut content_budget = 2 * 1024 * 1024;
    let mut paths = vec![];
    for path in old.keys().chain(new.keys()).collect::<BTreeSet<_>>() {
        if new.get(path) == old.get(path) {
            continue;
        }
        let risky = is_attention(path);
        flagged |= risky;
        let secret = sensitive(path);
        blocked |= secret;
        let mut preview = |root: &Path, exists: bool| -> Option<String> {
            if !exists {
                return Some(String::new());
            }
            if secret || path.eq_ignore_ascii_case("SKILL.md") {
                return None;
            }
            let f = root.join(path);
            let bytes = f.metadata().ok()?.len();
            if bytes > 131072 || bytes > content_budget {
                return None;
            }
            let raw = fs::read_to_string(f).ok()?;
            if raw.contains('\0') {
                return None;
            }
            content_budget -= bytes;
            Some(raw)
        };
        let a = preview(left, old.contains_key(path));
        let b = preview(right, new.contains_key(path));
        let kind = if !old.contains_key(path) {
            "新增"
        } else if !new.contains_key(path) {
            "删除"
        } else {
            "修改"
        };
        details.push(json!({"path":path,"kind":kind,"attention":risky,"old":a,"new":b,"before":old.get(path),"after":new.get(path)}));
        if new.contains_key(path) {
            paths.push(path.to_owned())
        }
    }
    let alerts = notices(right, &paths);
    let review = flagged || !alerts.is_empty();
    json!({"details":details,"review":review,"blocked":blocked,"alerts":alerts})
}

pub fn preview_file(a: &Value) -> Result<Value> {
    let guard = STAGING.lock().map_err(|_| anyhow::anyhow!("预览不可用"))?;
    let pending = guard.as_ref().context("预览已关闭")?;
    ensure!(
        a["serial"] == pending.serial && pending.created.elapsed() < Duration::from_secs(1800),
        "请重新选择来源"
    );
    let e = pending
        .items
        .get(a["index"].as_u64().context("选择无效")? as usize)
        .context("预览不存在")?;
    let name = text(&a["file"]);
    ensure!(!sensitive(name) && !e.hash.is_empty(), "此文件不支持预览");
    let map = manifest(&e.src)?;
    ensure!(
        map.contains_key(name) && digest(&map) == e.hash,
        "文件已变化，请重新选择"
    );
    let p = e.src.join(name);
    ensure!(
        p.metadata()?.len() <= 256 * 1024 && !link(&p),
        "仅预览 256 KiB 内的文本文件"
    );
    let raw = fs::read_to_string(p).context("无法预览二进制文件")?;
    ensure!(
        !raw.contains('\0') && hash(raw.as_bytes()) == map[name],
        "文件变化或包含二进制数据"
    );
    Ok(json!(raw))
}
#[test]
fn review_preview_install() -> Result<()> {
    let t = tempfile::tempdir()?;
    TESTDIR.with(|d| *d.borrow_mut() = Some(t.path().join("destination")));
    let db = db(&home())?;
    let src = t.path().join("src");
    for (folder, n) in [
        ("demo", "demo"),
        ("notes", "notes"),
        ("private", "private"),
        ("a", "repeat"),
        ("b", "repeat"),
    ] {
        let path = src.join(folder);
        fs::create_dir_all(&path)?;
        fs::write(
            path.join("SKILL.md"),
            format!("---\nname: {n}\ndescription: A sample that checks a short text.\n---\ntext"),
        )?;
    }
    fs::write(src.join("private/.env"), "EXAMPLE=private")?;
    fs::write(src.join("demo/run.py"), "print('demo')")?;
    let a = json!({"kind":"drop","path":src,"platform":"Codex"});
    let p = prepare(&a)?;
    let rows = p["rows"].as_array().unwrap();
    let idx = |name: &str| rows.iter().position(|x| x["title"] == name).unwrap();
    assert_eq!(rows.len(), 5);
    assert_eq!(rows.iter().filter(|x| x["block"] != "").count(), 3);
    assert!(!find("Codex/demo")?.0.exists());
    let mut req = json!({"serial":p["serial"],"indices":[idx("demo"),idx("notes")]});
    assert!(commit(&db, &req).is_err());
    let read = json!({"serial":p["serial"],"file":"run.py","index":idx("demo")});
    assert_eq!(preview_file(&read)?, "print('demo')");
    assert!(preview_file(
        &json!({"serial":p["serial"],"file":"../private/.env","index":idx("demo")})
    )
    .is_err());
    assert!(
        preview_file(&json!({"serial":p["serial"],"file":".env","index":idx("private")})).is_err()
    );
    req["reviewed"] = json!(true);
    fs::write(src.join("notes/changed"), "new")?;
    assert!(commit(&db, &req).is_err());
    assert!(!find("Codex/demo")?.0.exists());
    fs::remove_file(src.join("notes/changed"))?;
    let result = commit(&db, &req)?;
    assert_eq!(result["installed"].as_array().unwrap().len(), 2);
    assert!(commit(&db, &req).is_err());
    let p = prepare(&a)?;
    assert_eq!(p["rows"][idx("demo")]["block"], "已存在，不会覆盖");
    discard(p["serial"].as_u64().unwrap());
    let z = t.path().join("sample.zip");
    let mut zip = ZipWriter::new(fs::File::create(&z)?);
    zip.start_file(
        "skills/.curated/example/SKILL.md",
        SimpleFileOptions::default(),
    )?;
    zip.write_all(b"---\nname: example\ndescription: A sample example.\n---\n")?;
    zip.finish()?;
    let q = prepare(&json!({"kind":"drop","path":z,"platform":"Agents"}))?;
    assert_eq!(q["rows"][0]["id"], "Agents/example");
    discard(q["serial"].as_u64().unwrap());
    assert!(commit(&db, &json!({"serial":q["serial"],"indices":[0]})).is_err());
    assert!(derived_source(
        "https://github.com/org/repo",
        &src,
        &src.join(".curated/notes")
    )
    .ends_with("/tree/HEAD/.curated/notes"));
    Ok(())
}
