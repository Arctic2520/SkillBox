use super::*;
use std::os::windows::fs::MetadataExt;
use std::time::SystemTime;
pub fn now() -> i64 {
    chrono::Local::now().timestamp_millis()
}
#[cfg(test)]
thread_local! {pub static TESTDIR: std::cell::RefCell<Option<PathBuf>>=const{std::cell::RefCell::new(None)};}
pub fn home() -> PathBuf {
    #[cfg(test)]
    if let Some(dir) = TESTDIR.with(|d| d.borrow().clone()) {
        return dir;
    }
    std::env::var_os("USERPROFILE").unwrap().into()
}
pub fn roots() -> Vec<(&'static str, PathBuf)> {
    [
        ("Codex", ".codex"),
        ("Claude", ".claude"),
        ("Cursor", ".cursor"),
        ("Agents", ".agents"),
        ("Antigravity", ".gemini/config"),
        ("DeepSeek", ".dsh"),
    ]
    .into_iter()
    .map(|(a, b)| (a, home().join(b).join("skills")))
    .collect()
}
pub fn db(base: &Path) -> Result<Connection> {
    fs::create_dir_all(base)?;
    let c = Connection::open(base.join("library.sqlite"))?;
    c.busy_timeout(std::time::Duration::from_secs(6))?;
    c.execute_batch("CREATE TABLE IF NOT EXISTS kv(k TEXT PRIMARY KEY, v TEXT NOT NULL);")?;
    Ok(c)
}
pub fn get(db: &Connection, k: &str) -> Value {
    db.query_row("SELECT v FROM kv WHERE k=?1", [k], |r| {
        r.get::<_, String>(0)
    })
    .ok()
    .and_then(|s| serde_json::from_str(&s).ok())
    .unwrap_or(json!({}))
}
pub fn put(db: &Connection, k: &str, v: &Value) -> Result<()> {
    db.execute(
        "INSERT OR REPLACE INTO kv VALUES (?1,?2)",
        [k, &v.to_string()],
    )?;
    Ok(())
}
pub fn safe(s: &str) -> bool {
    !s.is_empty()
        && s.len() < 180
        && !s.starts_with('.')
        && !s.ends_with(['.', ' '])
        && s.chars().all(|x| x.is_alphanumeric() || "-_. ".contains(x))
        && !reserved(s)
}
pub fn reserved(s: &str) -> bool {
    let root = s
        .split('.')
        .next()
        .unwrap_or_default()
        .trim_end()
        .to_ascii_uppercase();
    matches!(
        root.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) || (root
        .strip_prefix("COM")
        .or_else(|| root.strip_prefix("LPT"))
        .is_some_and(|x| x.chars().count() == 1 && "0123456789¹²³".contains(x)))
}
pub fn link(p: &Path) -> bool {
    fs::symlink_metadata(p).is_ok_and(|m| m.file_attributes() & 0x400 != 0)
}
pub fn text(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}
pub fn front(s: &str) -> Result<(String, String)> {
    let norm = s.trim_start_matches('\u{feff}').replace("\r\n", "\n");
    let body = norm.strip_prefix("---\n").context("缺少 YAML 头部")?;
    let end = body
        .match_indices("\n---")
        .find(|(n, _)| body[*n + 4..].starts_with('\n') || body.len() == *n + 4)
        .context("缺少完整的 YAML 结束标记")?
        .0;
    let yaml = &body[..end];
    let v: Value = serde_yaml::from_str(yaml)?;
    let (n, d) = (text(&v["name"]).trim(), text(&v["description"]).trim());
    ensure!(!n.is_empty() && !d.is_empty(), "缺少 name 或 description");
    Ok((n.to_string(), d.to_string()))
}
pub fn hash(data: &[u8]) -> String {
    format!("{:x}", Sha256::digest(data))
}
pub fn find(id: &str) -> Result<(PathBuf, bool)> {
    let (a, b) = id.split_once('/').context("无效编号")?;
    ensure!(safe(b), "文件夹名称无效");
    let root = roots()
        .into_iter()
        .find(|x| x.0 == a)
        .context("不支持该平台")?
        .1;
    ensure!(
        !link(&root) && !link(root.parent().unwrap()),
        "链接目录只读"
    );
    let path = root.join(b);
    let off = root.with_file_name("skillbox-disabled").join(b);
    ensure!(
        !link(&path) && !link(&off) && !link(off.parent().unwrap()),
        "链接目录只读"
    );
    ensure!(!(path.exists() && off.exists()), "启用和停用目录存在同名项");
    if off.exists() {
        Ok((off, true))
    } else {
        Ok((path, false))
    }
}
pub fn item(id: &str) -> Result<(PathBuf, bool)> {
    let (p, off) = find(id)?;
    let f = p.join("SKILL.md");
    ensure!(f.is_file() && !link(&f), "技能不存在或为链接");
    Ok((p, off))
}
pub fn dirs(p: &Path) -> Vec<PathBuf> {
    fs::read_dir(p)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect()
}
pub fn leaf(p: &Path) -> String {
    p.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}
fn millis(t: std::io::Result<SystemTime>) -> u64 {
    t.ok()
        .and_then(|x| x.duration_since(SystemTime::UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}
pub fn scan(db: &Connection) -> Result<Value> {
    inventory(db, true)
}
pub fn inventory(db: &Connection, full: bool) -> Result<Value> {
    let mut list = vec![];
    let mut skipped = 0usize;
    let rules = inventory::Config::read();
    let mut add = |path: PathBuf, platform: &str, off: bool, ro: bool| {
        let file = path.join("SKILL.md");
        let Ok(m) = file.metadata() else { return };
        if m.len() > 4_194_304 {
            skipped += 1;
            return;
        }
        let Ok(raw) = fs::read_to_string(&file) else {
            skipped += 1;
            return;
        };
        let parsed = front(&raw);
        let err = parsed.is_err();
        let (name, desc) = parsed.unwrap_or((leaf(&path), "无法解析技能头部，请检查 YAML".into()));
        let id = format!("{platform}/{}", leaf(&path));
        let size: u64 = if full {
            WalkDir::new(&path)
                .into_iter()
                .flatten()
                .filter(|e| e.file_type().is_file())
                .filter_map(|e| e.metadata().ok())
                .map(|m| m.len())
                .sum()
        } else {
            m.len()
        };
        let blocked = rules.disabled(&name, &file, platform);
        let display = inventory::display(&path);
        let warnings = if err {
            vec!["SKILL.md 头部无效"]
        } else {
            inventory::lint(&name, &desc, &leaf(&path))
        };
        let meta = get(db, &format!("meta:{id}"));
        let source = get(db, &format!("source:{id}"));
        list.push(json!({"id":id,"name":name,"desc":desc,"raw":if full {raw.as_str()}else{""},"warnings":warnings,"blocked":blocked,"display":display,"path":path,"hash":hash(raw.as_bytes()),"size":size,"off":off,"platform":platform,"ro":ro||item(&id).is_err(),"error":err,"meta":meta,"source":source,"created":millis(path.metadata().and_then(|m|m.created())),"modified":millis(m.modified())}));
    };
    for (agent, rt) in roots() {
        for off in [false, true] {
            for p in dirs(&if off {
                rt.with_file_name("skillbox-disabled")
            } else {
                rt.clone()
            }) {
                if !leaf(&p).starts_with('.') {
                    add(p, agent, off, false)
                }
            }
        }
    }
    for p in dirs(&home().join(".codex/skills/.system")) {
        add(p, "系统", false, true)
    }
    let mut plugins = std::collections::BTreeMap::new();
    for channel in dirs(&home().join(".codex/plugins/cache")) {
        for plugin in dirs(&channel) {
            if leaf(&plugin).starts_with("plugin-backup-") {
                continue;
            }
            for version in dirs(&plugin) {
                let nums: Vec<u64> = leaf(&version)
                    .split('.')
                    .map(|v| v.parse().unwrap_or(0))
                    .collect();
                for p in dirs(&version.join("skills")) {
                    let key = format!("插件·{}/{}", leaf(&plugin), leaf(&p));
                    if plugins.get(&key).is_none_or(|(old, _)| old < &nums) {
                        plugins.insert(key, (nums.clone(), p));
                    }
                }
            }
        }
    }
    for (k, (_, p)) in plugins {
        add(p, k.split('/').next().unwrap(), false, true)
    }
    Ok(
        json!({"list":list,"settings":get(db,"settings"),"skipped":skipped,"configWarning":rules.warning,"bundles":get(db,"bundles")}),
    )
}
