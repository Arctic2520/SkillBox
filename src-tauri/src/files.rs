use super::*;
use std::collections::BTreeMap;
use std::io::{Read, Write};
use zip::{write::SimpleFileOptions, ZipArchive, ZipWriter};
#[path = "review.rs"]
pub mod review;
const MAX: u64 = 512 * 1024 * 1024;
fn files(root: &Path) -> Result<Vec<PathBuf>> {
    let mut out = vec![];
    let mut total = 0;
    for e in WalkDir::new(root) {
        let e = e?;
        ensure!(!link(e.path()), "目录内含文件链接，已跳过");
        if e.file_type().is_file() {
            total += e.metadata()?.len();
            ensure!(total <= MAX && out.len() < 18000, "文件过大或过多");
            out.push(e.path().strip_prefix(root)?.to_owned());
        }
    }
    out.sort();
    Ok(out)
}
fn manifest(p: &Path) -> Result<BTreeMap<String, String>> {
    let mut map = BTreeMap::new();
    for f in files(p)? {
        map.insert(
            f.to_string_lossy().to_string(),
            hash(&fs::read(p.join(&f))?),
        );
    }
    Ok(map)
}
fn digest(m: &BTreeMap<String, String>) -> String {
    hash(serde_json::to_string(m).unwrap().as_bytes())
}
fn copy(root: &Path, dst: &Path) -> Result<()> {
    let items = files(root)?;
    fs::create_dir_all(dst)?;
    for f in items {
        let path = dst.join(&f);
        fs::create_dir_all(path.parent().unwrap())?;
        fs::copy(root.join(f), path)?;
    }
    Ok(())
}
fn versions(base: &Path, id: &str) -> PathBuf {
    base.join("versions").join(hash(id.as_bytes()))
}
fn backup(base: &Path, id: &str, p: &Path, why: &str) -> Result<PathBuf> {
    let dir = versions(base, id);
    fs::create_dir_all(&dir)?;
    let temp = tempfile::tempdir_in(&dir)?;
    copy(p, temp.path())?;
    let mut dst = dir.join(format!("{}-{why}", now()));
    for n in 1..=1000 {
        if !dst.exists() {
            break;
        }
        dst = dir.join(format!("{}-{why}-{n}", now()));
    }
    fs::rename(temp.path(), &dst)?;
    Ok(dst)
}
fn replace(
    base: &Path,
    id: &str,
    p: &Path,
    src: &Path,
    why: &str,
    expected: (&str, &str),
) -> Result<()> {
    ensure!(!p.join(".git").exists(), "Git 工作区不能整目录替换");
    let tmp = tempfile::tempdir_in(p.parent().unwrap())?;
    let new = tmp.path().join("new");
    copy(src, &new)?;
    let old = tmp.path().join("old");
    let archive = backup(base, id, p, why)?;
    ensure!(
        manifest(&archive)? == manifest(p)?
            && digest(&manifest(&archive)?) == expected.0
            && digest(&manifest(&new)?) == expected.1,
        "备份期间文件发生变化，请重试"
    );
    fs::rename(p, &old)?;
    if let Err(e) = fs::rename(&new, p) {
        if fs::rename(&old, p).is_err() {
            let rescue = tmp.keep();
            bail!("替换失败，原目录保留于 {}", rescue.display())
        }
        return Err(e.into());
    }
    Ok(())
}
pub fn local(base: &Path, id: &str, op: &str, a: &Value) -> Result<Value> {
    let (p, off) = item(id)?;
    let file = p.join("SKILL.md");
    match op {
        "toggle" => {
            let new = p
                .parent()
                .unwrap()
                .with_file_name(if off { "skills" } else { "skillbox-disabled" })
                .join(leaf(&p));
            ensure!(
                !new.exists() && !link(new.parent().unwrap()),
                "目标已存在或为链接"
            );
            fs::create_dir_all(new.parent().unwrap())?;
            fs::rename(p, new)?;
        }
        "save" => {
            let s = text(&a["raw"]);
            ensure!(s.len() <= 4194304, "文档过大");
            front(s)?;
            ensure!(
                hash(&fs::read(&file)?) == text(&a["hash"]),
                "文件已被外部修改，请刷新后再试"
            );
            backup(
                base,
                id,
                &p,
                if a["evolve"] == true {
                    "进化前"
                } else {
                    "编辑前"
                },
            )?;
            let mut tmp = tempfile::NamedTempFile::new_in(&p)?;
            tmp.write_all(s.as_bytes())?;
            tmp.as_file().sync_all()?;
            ensure!(
                hash(&fs::read(&file)?) == text(&a["hash"]),
                "文件已变化，操作取消"
            );
            tmp.persist(file)?;
        }
        "versions" => {
            let mut v = dirs(&versions(base, id))
                .into_iter()
                .map(|x| leaf(&x))
                .filter(|x| safe(x))
                .collect::<Vec<_>>();
            v.sort_by(|a, b| b.cmp(a));
            return Ok(json!(v));
        }
        "backup" => {
            backup(base, id, &p, "手动快照")?;
        }
        "restore" | "old" => {
            let name = text(&a["version"]);
            ensure!(safe(name), "版本无效");
            let v = versions(base, id).join(name);
            ensure!(
                v.is_dir() && !link(&v) && !link(&v.join("SKILL.md")),
                "历史版本无效"
            );
            let before = manifest(&p)?;
            let after = manifest(&v)?;
            let l = digest(&before);
            let r = digest(&after);
            let s = fs::read_to_string(v.join("SKILL.md"))?;
            front(&s)?;
            if op == "old" {
                let mut report = review::report(&p, &v, &before, &after);
                report["raw"] = json!(s);
                report["local"] = json!(l);
                report["remote"] = json!(r);
                report["docOnly"] = json!(p.join(".git").exists());
                return Ok(report);
            }
            ensure!(
                a["local"] == l && a["remote"] == r,
                "文件已变化，请重新预览"
            );
            if p.join(".git").exists() {
                return local(base, id, "save", &json!({"raw":s,"hash":a["hash"]}));
            }
            replace(base, id, &p, &v, "回退前", (&l, &r))?;
        }
        _ => bail!("未知操作"),
    }
    Ok(json!(true))
}
fn valid_entry(s: &str) -> bool {
    !s.is_empty()
        && !s.contains(['\\', ':', '\0'])
        && s.trim_end_matches('/').split('/').all(|x| {
            !x.is_empty()
                && x != "."
                && x != ".."
                && !x.ends_with([' ', '.'])
                && !reserved(x)
                && !x.contains(['*', '?', '"', '|', '<', '>'])
                && !x.eq_ignore_ascii_case(".git")
                && !x.chars().any(char::is_control)
        })
}
fn unpack(src: &Path, dst: &Path, filter: &str) -> Result<()> {
    ensure!(src.metadata()?.len() <= MAX, "ZIP 超过 512 MiB");
    let mut zip = ZipArchive::new(fs::File::open(src)?)?;
    ensure!(zip.len() <= 40000, "压缩文件条目过多");
    let mut total = 0u64;
    for i in 0..zip.len() {
        let mut f = zip.by_index(i)?;
        if f.is_dir() {
            continue;
        }
        let name = f.name();
        if !filter.is_empty()
            && !name
                .split_once('/')
                .is_some_and(|(_, t)| t.starts_with(filter))
        {
            continue;
        }
        ensure!(
            valid_entry(name) && f.enclosed_name().is_some() && !f.is_symlink(),
            "不安全的 ZIP 项 {name}"
        );
        total = total.checked_add(f.size()).context("文件大小异常")?;
        ensure!(total <= MAX, "解压超过 512 MB");
        let out = dst.join(name);
        fs::create_dir_all(out.parent().unwrap())?;
        let mut file = fs::File::create_new(out)?;
        let size = f.size();
        ensure!(
            std::io::copy(&mut (&mut f).take(size + 1), &mut file)? == size,
            "文件大小异常"
        );
    }
    Ok(())
}
pub fn export(db: &Connection) -> Result<Value> {
    let Some(path) = rfd::FileDialog::new()
        .set_file_name("SkillBox.zip")
        .add_filter("ZIP", &["zip"])
        .save_file()
    else {
        return Ok(Value::Null);
    };
    write_archive(db, &path)
}
fn write_archive(db: &Connection, path: &Path) -> Result<Value> {
    let mut tmp = tempfile::NamedTempFile::new_in(path.parent().unwrap())?;
    let mut z = ZipWriter::new(&mut tmp);
    let mut total = 0;
    let mut entries = 1;
    let opt = SimpleFileOptions::default();
    let mut meta = json!({});
    let mut count = 0;
    for x in scan(db)?["list"].as_array().unwrap() {
        let id = text(&x["id"]);
        meta[id] = x["meta"].clone();
        if x["ro"] == true {
            continue;
        }
        let (p, off) = item(id)?;
        let state = if off { "off" } else { "on" };
        ensure!(!path.starts_with(&p), "请导出到技能目录之外");
        for f in files(&p)? {
            if f.starts_with(".git") {
                continue;
            }
            total += fs::metadata(p.join(&f))?.len();
            entries += 1;
            ensure!(
                total < MAX - 4194304 && entries <= 40000,
                "导出超过可恢复的大小或文件数限制"
            );
            z.start_file(
                format!("{state}/{id}/{}", f.to_string_lossy().replace('\\', "/")),
                opt,
            )?;
            std::io::copy(&mut fs::File::open(p.join(f))?, &mut z)?;
        }
        count += 1;
    }
    z.start_file("skillbox.json", opt)?;
    let info = serde_json::to_vec(
        &json!({"format":1,"meta":meta,"bundles":get(db,"bundles").as_array().cloned().unwrap_or_default(),"settings":{"order":get(db,"settings")["order"]}}),
    )?;
    ensure!(info.len() < 4194304, "资料过大");
    z.write_all(&info)?;
    z.finish()?;
    ensure!(tmp.as_file().metadata()?.len() <= MAX, "文件过大");
    tmp.persist(path)?;
    Ok(json!(count))
}
fn install(id: &str, src: &Path, off: bool) -> Result<PathBuf> {
    install_checked(id, src, off, None)
}
fn install_checked(id: &str, src: &Path, off: bool, expected: Option<&str>) -> Result<PathBuf> {
    let (p, _) = find(id)?;
    ensure!(!p.exists(), "同名技能已存在，未覆盖");
    let p = if off {
        p.parent()
            .unwrap()
            .with_file_name("skillbox-disabled")
            .join(leaf(&p))
    } else {
        p
    };
    ensure!(
        src.join("SKILL.md").metadata()?.len() <= 4194304,
        "文件超过 4 MiB"
    );
    let raw = fs::read_to_string(src.join("SKILL.md"))?;
    front(&raw)?;
    ensure!(!src.join(".git").exists(), "请选用无 .git 的技能子目录");
    fs::create_dir_all(p.parent().unwrap())?;
    let tmp = tempfile::tempdir_in(p.parent().unwrap())?;
    copy(src, tmp.path())?;
    if let Some(d) = expected {
        ensure!(
            digest(&manifest(tmp.path())?) == d,
            "复制时源文件已变化，请重新检查"
        )
    }
    ensure!(!p.exists() && !find(id)?.0.exists(), "同名技能已存在");
    fs::rename(tmp.path(), &p)?;
    Ok(p)
}
pub fn import(db: &Connection, a: &Value) -> Result<Value> {
    let kind = text(&a["kind"]);
    let tmp = tempfile::tempdir()?;
    ensure!(kind == "restore", "请先预览安装内容");
    let path = if !text(&a["path"]).is_empty() {
        PathBuf::from(text(&a["path"]))
    } else {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("ZIP", &["zip"])
            .pick_file()
        else {
            return Ok(Value::Null);
        };
        path
    };
    unpack(&path, tmp.path(), "")?;
    let root = tmp.path();
    ensure!(
        root.join("skillbox.json")
            .metadata()
            .context("请选择 SkillBox 备份")?
            .len()
            <= 4194304,
        "备份资料过大"
    );
    let pack: Value = serde_json::from_slice(
        &fs::read(root.join("skillbox.json")).context("请选择 SkillBox 备份")?,
    )?;
    ensure!(pack["format"] == 1, "版本不匹配");
    if let Some(b) = pack.get("bundles") {
        bundles::validate(b)?;
    }
    let mut msgs = vec![];
    for (_, m) in pack["meta"].as_object().context("备份资料损坏")? {
        ensure!(
            m.is_object()
                && m.as_object()
                    .unwrap()
                    .iter()
                    .all(|(k, x)| match k.as_str() {
                        "pin" | "star" => x.is_boolean(),
                        "icon" | "color" => x.is_u64(),
                        _ => x.is_string(),
                    }),
            "备份资料类型错误"
        );
    }
    for (id, m) in pack["meta"].as_object().context("备份损坏")? {
        if find(id).is_err() {
            if id.starts_with("插件·") || id.starts_with("系统/") {
                put(db, &format!("meta:{id}"), m)?
            }
            continue;
        }
        let off = root.join("off").join(id).is_dir();
        let path = root.join(if off { "off" } else { "on" }).join(id);
        if !path.is_dir() {
            continue;
        }
        match install(id, &path, off) {
            Ok(_) => {
                put(db, &format!("meta:{id}"), m)?;
                msgs.push(format!("已恢复 {id}"))
            }
            Err(e) => msgs.push(format!("{id} · {e}")),
        }
    }
    if let Some(order) = pack["settings"].get("order").filter(|o| o.is_array()) {
        let mut prefs = get(db, "settings");
        prefs["order"] = order.clone();
        put(db, "settings", &prefs)?;
    }
    if let Some(b) = pack.get("bundles") {
        let n = bundles::merge(db, b)?;
        msgs.push(format!("已合并 {n} 个组合，保留现有同名组合"));
    }
    Ok(json!(msgs.join("\n")))
}
fn skill_dir(root: &Path) -> Result<PathBuf> {
    if root.join("SKILL.md").is_file() {
        return Ok(root.to_owned());
    }
    let v: Vec<_> = WalkDir::new(root)
        .max_depth(6)
        .into_iter()
        .flatten()
        .filter(|e| e.file_name() == "SKILL.md")
        .collect();
    ensure!(
        v.len() == 1,
        "需要且只能包含一个 SKILL.md，请指定技能子目录"
    );
    Ok(v[0].path().parent().unwrap().to_owned())
}
fn download(url: &str, dir: &Path) -> Result<PathBuf> {
    skill_dir(&fetch(url, dir)?)
}
fn segment(s: &str) -> bool {
    !s.eq_ignore_ascii_case(".git")
        && !s.starts_with(' ')
        && (safe(s) || s.strip_prefix('.').is_some_and(safe))
}
fn source_allowed(url: &str) -> bool {
    if let Some(s) = url.trim_end_matches('/').strip_prefix("https://skills.sh/") {
        return s.split('/').count() == 3 && s.split('/').all(|x| safe(x) && !x.contains(' '));
    }
    let Some(tail) = url
        .trim_end_matches('/')
        .strip_prefix("https://github.com/")
    else {
        return false;
    };
    let c: Vec<_> = tail.split('/').collect();
    (c.len() == 2 || (c.len() >= 4 && c[2] == "tree"))
        && c.iter().all(|x| segment(x))
        && c[..2].iter().all(|x| safe(x) && !x.contains(' '))
}
fn fetch(url: &str, dir: &Path) -> Result<PathBuf> {
    ensure!(
        source_allowed(url),
        "请使用公开 GitHub 仓库、tree 子目录或 skills.sh 地址，不要包含凭据、查询或片段"
    );
    #[cfg(test)]
    if url == "https://github.com/fixture/demo" {
        return Ok(home().join("remote"));
    }
    let mut wanted = None;
    let github;
    let url = if let Some(s) = url.trim_end_matches('/').strip_prefix("https://skills.sh/") {
        let seg: Vec<_> = s.split('/').collect();
        ensure!(
            seg.len() == 3 && seg.iter().all(|x| safe(x)),
            "请粘贴 https://skills.sh/作者/仓库/技能名"
        );
        wanted = Some(seg[2]);
        github = format!("https://github.com/{}/{}", seg[0], seg[1]);
        &github
    } else {
        url
    };
    let tail = url
        .trim_end_matches('/')
        .strip_prefix("https://github.com/")
        .context("请使用 https://github.com/作者/仓库 或 /tree/分支/目录")?;
    let c: Vec<_> = tail.split('/').collect();
    ensure!(
        (c.len() == 2 || (c.len() >= 4 && c[2] == "tree"))
            && c.iter().all(|x| segment(x))
            && c[..2].iter().all(|x| safe(x) && !x.contains(' ')),
        "GitHub 地址格式错误"
    );
    let branch = c.get(3).copied().unwrap_or("HEAD");
    let folder = if c.len() > 4 {
        format!("{}/", c[4..].join("/"))
    } else {
        String::new()
    };
    let api = format!(
        "https://codeload.github.com/{}/{}/zip/{}",
        c[0],
        c[1].trim_end_matches(".git"),
        branch
    );
    let mut resp = reqwest::blocking::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(std::time::Duration::from_secs(75))
        .user_agent("SkillBox/1")
        .build()?
        .get(api)
        .send()?
        .error_for_status()?;
    let z = dir.join("in.zip");
    let mut file = fs::File::create_new(&z)?;
    ensure!(
        std::io::copy(&mut (&mut resp).take(MAX + 1), &mut file)? <= MAX,
        "下载超过限制"
    );
    drop(file);
    let raw = dir.join("unpack");
    unpack(&z, &raw, &folder)?;
    let root = dirs(&raw)
        .into_iter()
        .next()
        .context("未找到子目录，请检查分支和路径")?
        .join(folder);
    if let Some(name) = wanted {
        let found: Vec<_> = WalkDir::new(&root)
            .max_depth(9)
            .into_iter()
            .flatten()
            .filter(|e| e.file_name() == "SKILL.md")
            .filter(|e| {
                fs::read_to_string(e.path())
                    .ok()
                    .and_then(|v| front(&v).ok())
                    .is_some_and(|(n, _)| n == name)
            })
            .map(|e| e.path().parent().unwrap().to_owned())
            .collect();
        ensure!(
            found.len() == 1,
            "仓库中未找到唯一同名技能，请改用 GitHub 子目录地址"
        );
        return Ok(found[0].clone());
    }
    Ok(root)
}
pub fn update(base: &Path, db: &Connection, id: &str, op: &str, a: &Value) -> Result<Value> {
    let result = update_one(base, db, id, op, a);
    if result.is_err() && matches!(op, "auto" | "apply" | "check") {
        let k = format!("source:{id}");
        let mut info = get(db, &k);
        if info["locked"] != true && !text(&info["url"]).is_empty() {
            info["status"] = json!("检查失败");
            info["checked"] = json!(now());
            put(db, &k, &info)?;
        }
    }
    result
}
fn update_one(base: &Path, db: &Connection, id: &str, op: &str, a: &Value) -> Result<Value> {
    let (p, _) = item(id)?;
    let k = format!("source:{id}");
    let mut src = get(db, &k);
    if op == "bind" {
        let url = text(&a["url"]).trim();
        if !url.is_empty() {
            ensure!(
                source_allowed(url),
                "请使用不含凭据、查询或片段的 GitHub 或 skills.sh HTTPS 地址"
            )
        }
        if text(&src["url"]) != url {
            src = json!({"url":url})
        }
        src["locked"] = json!(a["locked"] == true);
        put(db, &k, &src)?;
        return Ok(src);
    }
    ensure!(src["locked"] != true, "版本已锁定");
    let tmp = tempfile::tempdir()?;
    let remote = download(text(&src["url"]), tmp.path())?;
    ensure!(
        remote.join("SKILL.md").metadata()?.len() <= 4194304
            && p.join("SKILL.md").metadata()?.len() <= 4194304,
        "文档过大"
    );
    let incoming = fs::read_to_string(remote.join("SKILL.md"))?;
    let current = fs::read_to_string(p.join("SKILL.md"))?;
    ensure!(
        front(&incoming)?.0 == front(&current)?.0,
        "远程技能名称不匹配，已拦截"
    );
    let local = manifest(&p)?;
    let next = manifest(&remote)?;
    let l = digest(&local);
    let r = digest(&next);
    let mut changes = vec![];
    for f in local.keys() {
        if !next.contains_key(f) {
            changes.push(format!("− {f}"))
        }
    }
    for (f, h) in &next {
        if !local.contains_key(f) {
            changes.push(format!("+ {f}"))
        } else if local.get(f) != Some(h) {
            changes.push(format!("~ {f}"))
        }
    }
    let mut report = review::report(&p, &remote, &local, &next);
    let mut status = if l == r {
        "最新"
    } else if report["blocked"] == true {
        "已拦截"
    } else if src["base"] == l && report["review"] == true {
        "需审查"
    } else if src["base"] == l {
        "可更新"
    } else if src["base"].is_null() {
        "需核对"
    } else {
        "本地已改"
    };
    if op == "apply" {
        ensure!(a["local"] == l && a["remote"] == r, "内容变化，请重新预览");
        ensure!(report["blocked"] != true, "包含疑似私密配置，已拦截");
        ensure!(
            report["review"] != true || a["reviewed"] == true,
            "请核对脚本及其他目录变更"
        );
    }
    if l == r {
        src["base"] = json!(l)
    }
    if (op == "apply" || (op == "auto" && status == "可更新")) && l != r {
        ensure!(digest(&manifest(&p)?) == l, "本地内容已变化");
        replace(base, id, &p, &remote, "更新前", (&l, &r))?;
        src["base"] = json!(r);
        status = "已更新"
    }
    src["status"] = json!(status);
    src["checked"] = json!(now());
    put(db, &k, &src)?;
    report["status"] = json!(status);
    report["changes"] = json!(changes);
    report["raw"] = json!(incoming);
    report["remote"] = json!(r);
    report["local"] = json!(l);
    Ok(report)
}
#[test]
fn guards() {
    assert!(!valid_entry("../no"));
    assert!(!valid_entry("ok/../../b"));
    assert!(!valid_entry("C:/abs"));
    assert!(!valid_entry("xx\\..\\ok"));
    assert!(!valid_entry("ok/a:b"));
    assert!(valid_entry("docs/中文.md"));
    assert!(!source_allowed(
        "https://github.com/owner/repo?code=example"
    ));
    assert!(source_allowed(
        "https://github.com/owner/repo/tree/HEAD/skills/.curated/demo"
    ));
    assert!(!source_allowed(
        "https://github.com/owner/repo/tree/main/../demo"
    ));
    assert!(find("Codex/../test").is_err());
}
#[test]
fn rollback() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let p = dir.path().join("target");
    let n = dir.path().join("src");
    fs::create_dir(&p)?;
    fs::create_dir(&n)?;
    fs::write(p.join("SKILL.md"), "before")?;
    fs::write(n.join("SKILL.md"), "after")?;
    fs::write(n.join("extra"), "1")?;
    replace(
        dir.path(),
        "A",
        &p,
        &n,
        "更新前",
        (&digest(&manifest(&p)?), &digest(&manifest(&n)?)),
    )?;
    assert!(p.join("extra").is_file());
    let v = dirs(&versions(dir.path(), "A")).remove(0);
    replace(
        dir.path(),
        "A",
        &p,
        &v,
        "回退前",
        (&digest(&manifest(&p)?), &digest(&manifest(&v)?)),
    )?;
    assert_eq!(fs::read_to_string(p.join("SKILL.md"))?, "before");
    assert!(!p.join("extra").exists());
    Ok(())
}
#[test]
fn lifecycle() -> Result<()> {
    let root = tempfile::tempdir()?;
    TESTDIR.with(|x| *x.borrow_mut() = Some(root.path().to_owned()));
    let base = root.path().join("data");
    let db = db(&base)?;
    let url = "https://github.com/fixture/demo";
    let remote = root.path().join("remote");
    fs::create_dir(&remote)?;
    let id = "Codex/demo";
    let raw = "---\nname: demo\ndescription: Test\n---\nStart\n";
    fs::write(remote.join("SKILL.md"), raw)?;
    install(id, &remote, false)?;
    update(&base, &db, id, "bind", &json!({"url":url}))?;
    let (p, off) = item(id)?;
    assert!(!off);
    assert!(p.starts_with(root.path()));
    assert_eq!(
        update(&base, &db, id, "check", &json!({}))?["status"],
        "最新"
    );
    fs::write(remote.join("SKILL.md"), format!("{raw}remote"))?;
    assert_eq!(
        update(&base, &db, id, "auto", &json!({}))?["status"],
        "已更新"
    );
    let doc = p.join("SKILL.md");
    let v = fs::read_to_string(&doc)?;
    assert!(v.ends_with("remote"));
    local(
        &base,
        id,
        "save",
        &json!({"raw":format!("{raw}mine"),"hash":hash(v.as_bytes()),"evolve":true}),
    )?;
    assert_eq!(
        update(&base, &db, id, "auto", &json!({}))?["status"],
        "本地已改"
    );
    assert!(fs::read_to_string(&doc)?.ends_with("mine"));
    let changes = update(&base, &db, id, "check", &json!({}))?;
    fs::write(remote.join("extra.txt"), "test")?;
    assert!(update(&base, &db, id, "apply", &changes).is_err());
    let changes = update(&base, &db, id, "check", &json!({}))?;
    update(&base, &db, id, "apply", &changes)?;
    assert!(p.join("extra.txt").exists());
    local(&base, id, "toggle", &json!({}))?;
    assert!(item(id)?.1);
    local(&base, id, "toggle", &json!({}))?;
    assert!(!item(id)?.1);
    update(&base, &db, id, "bind", &json!({"url":url,"locked":true}))?;
    assert!(update(&base, &db, id, "auto", &json!({})).is_err());
    Ok(())
}
#[test]
#[ignore]
fn github_probe() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let p = download(
        "https://github.com/anthropics/skills/tree/main/skills/pdf",
        tmp.path(),
    )?;
    assert_eq!(front(&fs::read_to_string(p.join("SKILL.md"))?)?.0, "pdf");
    Ok(())
}
#[test]
fn archive_roundtrip() -> Result<()> {
    let d = tempfile::tempdir()?;
    TESTDIR.with(|x| *x.borrow_mut() = Some(d.path().join("one")));
    let db1 = db(&home())?;
    let src = d.path().join("src");
    fs::create_dir(&src)?;
    fs::write(
        src.join("SKILL.md"),
        "---\nname: demo\ndescription: Example\n---\n",
    )?;
    fs::write(src.join("中文.txt"), "内容")?;
    install("Claude/demo", &src, true)?;
    put(&db1, "meta:Claude/demo", &json!({"title":"示例"}))?;
    let b = json!([{"id":"first","title":"例子","task":"示例","ids":["Codex/demo"]}]);
    put(&db1, "bundles", &b)?;
    let zip = d.path().join("backup.zip");
    write_archive(&db1, &zip)?;
    TESTDIR.with(|x| *x.borrow_mut() = Some(d.path().join("two")));
    let db2 = db(&home())?;
    import(&db2, &json!({"kind":"restore","path":zip}))?;
    assert_eq!(get(&db2, "bundles"), b);
    let (path, off) = item("Claude/demo")?;
    assert!(off);
    assert_eq!(fs::read_to_string(path.join("中文.txt"))?, "内容");
    assert_eq!(get(&db2, "meta:Claude/demo")["title"], "示例");
    Ok(())
}

#[test]
fn review_and_restore_preconditions() -> Result<()> {
    let root = tempfile::tempdir()?;
    TESTDIR.with(|x| *x.borrow_mut() = Some(root.path().to_owned()));
    let base = root.path().join("data");
    let db = db(&base)?;
    let id = "Codex/demo";
    let remote = root.path().join("remote");
    fs::create_dir(&remote)?;
    fs::write(
        remote.join("SKILL.md"),
        "---\nname: demo\ndescription: Example fixture.\n---\nexample",
    )?;
    let p = install(id, &remote, false)?;
    update(
        &base,
        &db,
        id,
        "bind",
        &json!({"url":"https://github.com/fixture/demo"}),
    )?;
    update(&base, &db, id, "check", &Value::Null)?;
    fs::write(remote.join("go.py"), "print('example')")?;
    let mut plan = update(&base, &db, id, "auto", &Value::Null)?;
    assert_eq!(plan["status"], "需审查");
    assert_eq!(plan["details"][0]["new"], "print('example')");
    assert!(!p.join("go.py").exists());
    assert!(update(&base, &db, id, "apply", &plan).is_err());
    plan["reviewed"] = json!(true);
    update(&base, &db, id, "apply", &plan)?;
    let version = local(&base, id, "versions", &Value::Null)?[0].clone();
    let mut old = local(&base, id, "old", &json!({"version":version}))?;
    assert_eq!(old["details"][0]["kind"], "删除");
    old["version"] = version;
    fs::write(p.join("go.py"), "edited")?;
    assert!(local(&base, id, "restore", &old).is_err());
    fs::write(p.join("go.py"), "print('example')")?;
    local(&base, id, "restore", &old)?;
    assert!(!p.join("go.py").exists());
    fs::write(remote.join(".env"), "private")?;
    let status = update(&base, &db, id, "auto", &Value::Null)?;
    assert_eq!(status["status"], "已拦截");
    assert!(!status.to_string().contains("private"));
    assert!(update(&base, &db, id, "apply", &status).is_err());
    assert!(!valid_entry("aux.txt"));
    assert!(!valid_entry("path/Lpt9.json"));
    Ok(())
}

pub fn compare(db: &Connection, id: &str, other: &str) -> Result<Value> {
    let scanned = inventory(db, false)?;
    let list = scanned["list"].as_array().context("技能库不可用")?;
    let row = |k: &str| {
        list.iter()
            .find(|v| v["id"] == k)
            .context("该目录已变化，请刷新")
    };
    let (first, second) = (row(id)?, row(other)?);
    ensure!(
        id != other
            && (first["hash"] == second["hash"]
                || text(&first["name"]).to_lowercase() == text(&second["name"]).to_lowercase()),
        "请选择同名或原文相同的两项"
    );
    let left = Path::new(text(&first["path"]));
    let right = Path::new(text(&second["path"]));
    let (a, b) = (manifest(left)?, manifest(right)?);
    let mut result = review::report(left, right, &a, &b);
    result["oldRaw"] = json!(fs::read_to_string(left.join("SKILL.md"))?);
    result["raw"] = json!(fs::read_to_string(right.join("SKILL.md"))?);
    result["same"] = json!(a == b);
    Ok(result)
}
#[test]
fn compare_directories() -> Result<()> {
    let root = tempfile::tempdir()?;
    TESTDIR.with(|x| *x.borrow_mut() = Some(root.path().to_owned()));
    let db = db(&root.path().join("data"))?;
    let left = root.path().join(".codex/skills/demo");
    fs::create_dir_all(&left)?;
    fs::write(
        left.join("SKILL.md"),
        "---\nname: demo\ndescription: Test\n---\n",
    )?;
    let right = install("Agents/demo", &left, false)?;
    assert_eq!(compare(&db, "Codex/demo", "Agents/demo")?["same"], true);
    fs::write(right.join("note.txt"), "extra")?;
    let change = compare(&db, "Codex/demo", "Agents/demo")?;
    assert_eq!(change["details"][0]["path"], "note.txt");
    assert_eq!(change["same"], false);
    assert!(compare(&db, "Codex/demo", "Agents/no").is_err());
    assert!(!left.join("note.txt").exists());
    Ok(())
}
