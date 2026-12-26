//! Local statistics. The cache contains aggregates, never messages, commands or project paths.
//! Row: [name, ISO timestamp, explicit, hashed session, hashed turn, platform, evidence].
use super::*;
use regex::Regex;
use std::{
    collections::{BTreeMap, BTreeSet},
    io::{BufRead, BufReader},
    sync::LazyLock,
};

static TOKEN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:^|[^\p{L}\p{N}_\\])\$([\p{L}\p{N}_:.\-]+)").unwrap());
static TAG: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)<skill>\s*<name>([^<>]+)</name>").unwrap());
static READ: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)(?:^|[\s"'(;|{])(?:get-content|cat|type|gc|head|more|sed\s+-n|read_file)\s+|(?:readfile(?:sync)?|read_text|read_to_string|open)\s*\("#).unwrap()
});
const MAX_LINE: usize = 4 * 1024 * 1024;
#[derive(Default)]
struct Turn {
    id: String,
    human: String,
    // A completed command takes priority over a request. Failed reads do not count.
    observed: BTreeMap<String, u8>,
}
impl Turn {
    fn add(&mut self, name: &str, signal: u8) {
        let slot = self.observed.entry(name.to_string()).or_default();
        *slot = (*slot).max(signal)
    }
    fn mentions(&mut self, s: &str, names: &BTreeSet<String>) {
        let s = s.to_lowercase();
        for c in TAG.captures_iter(&s) {
            if names.contains(c[1].trim()) {
                self.add(c[1].trim(), 4)
            }
        }
        if s.trim_start().starts_with('<') {
            return;
        }
        for block in s.split("```").step_by(2) {
            for c in TOKEN.captures_iter(block) {
                let n = c[1].trim_end_matches('.');
                if names.contains(n) {
                    self.add(n, 4)
                } else if let Some((_, short)) = n.rsplit_once(':') {
                    if names.contains(short) {
                        self.add(short, 4)
                    }
                }
            }
        }
    }
    fn read(&mut self, cmd: &str, names: &BTreeSet<String>, signal: u8, force: bool) {
        if cmd.len() > 100_000 {
            return;
        }
        let s = cmd
            .to_lowercase()
            .replace('\\', "/")
            .replace("//", "/")
            .replace("//", "/");
        if !s.contains("skill.md") || (!force && !READ.is_match(&s)) {
            return;
        }
        for name in names {
            if s.contains(&format!("/{name}/skill.md")) {
                self.add(name, signal)
            }
        }
    }
}
fn content(v: &Value) -> String {
    if let Some(s) = v.as_str() {
        return s.to_string();
    }
    v.as_array()
        .into_iter()
        .flatten()
        .filter(|x| matches!(text(&x["type"]), "text" | "input_text"))
        .map(|x| text(&x["text"]))
        .collect::<Vec<_>>()
        .join("\n")
}
fn readable(s: &str) -> bool {
    let s = s.trim();
    !s.is_empty()
        && !s.starts_with('<')
        && !s.starts_with("# AGENTS.md instructions")
        && !s.starts_with("# Instructions for ")
}
fn key(s: &str) -> String {
    hash(s.as_bytes())[..24].to_owned()
}
/// Avoid an unbounded allocation on sessions containing large inline images.
fn next_line<R: BufRead>(file: &mut R, buf: &mut Vec<u8>) -> std::io::Result<bool> {
    buf.clear();
    loop {
        let bytes = file.fill_buf()?;
        if bytes.is_empty() {
            return Ok(!buf.is_empty());
        }
        let len = bytes
            .iter()
            .position(|b| *b == b'\n')
            .map_or(bytes.len(), |n| n + 1);
        let end = bytes[len - 1] == b'\n';
        if buf.len() + len > MAX_LINE {
            file.consume(len);
            if !end {
                file.skip_until(b'\n')?;
            }
            buf.clear();
            return Ok(true);
        }
        buf.extend_from_slice(&bytes[..len]);
        file.consume(len);
        if end {
            return Ok(true);
        }
    }
}
fn parse(
    p: &Path,
    names: &BTreeSet<String>,
    target: &str,
    platform: &str,
    session: &str,
) -> Result<(Vec<Value>, Vec<Value>)> {
    let mut file = BufReader::with_capacity(131072, fs::File::open(p)?);
    let mut hits = vec![];
    let mut notes = vec![];
    let mut state = Turn::default();
    let mut last_target = false;
    let mut ts = String::new();
    let mut index = 0;
    let mut buf = vec![];
    let finish =
        |t: &mut Turn, ts: &str, hits: &mut Vec<Value>, notes: &mut Vec<Value>, last: &mut bool| {
            if !target.is_empty() && *last && readable(&t.human) {
                notes.push(json!([ts, t.human.chars().take(400).collect::<String>()]));
            }
            if !t.human.is_empty() || !t.observed.is_empty() {
                *last = t.observed.get(target).is_some_and(|n| *n != 2)
            }
            if !t.observed.is_empty() {
                let turn = key(&format!("{session}/{}", t.id));
                for (n, s) in &t.observed {
                    if *s == 2 {
                        continue;
                    }
                    let evidence = match *s {
                        4 => "mention",
                        5 => "tool",
                        3 => "read",
                        _ => "request",
                    };
                    hits.push(json!([n, ts, *s == 4, session, turn, platform, evidence]));
                }
            }
            *t = Turn::default();
        };
    while next_line(&mut file, &mut buf)? {
        let Ok(line) = std::str::from_utf8(&buf) else {
            continue;
        };
        if platform == "Codex"
            && ![
                "task_started",
                "user_message",
                "UserMessage",
                "SKILL.md",
                "skill.md",
                "<skill>",
                "\"role\":\"user\"",
                "\"role\": \"user\"",
            ]
            .iter()
            .any(|x| line.contains(x))
        {
            continue;
        }
        let Ok(v) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        let stamp = text(&v["timestamp"]);
        let a = &v["payload"];
        let kind = text(&a["type"]);
        let item = &a["item"];
        let is_claude = platform == "Claude";
        let mut human = if is_claude && v["type"] == "user" {
            content(&v["message"]["content"])
        } else if kind == "user_message" {
            text(&a["message"]).to_owned()
        } else if kind == "item_completed" && item["type"] == "UserMessage" {
            content(&item["content"])
        } else if kind == "message" && a["role"] == "user" {
            content(&a["content"])
        } else {
            String::new()
        };
        if human.len() > 100_000 {
            human.clear()
        }
        let human_valid = readable(&human);
        if kind == "task_started"
            || (human_valid
                && (is_claude || state.id.starts_with("msg:") || state.id.is_empty())
                && !state.human.is_empty()
                && state.human.trim() != human.trim())
        {
            finish(&mut state, &ts, &mut hits, &mut notes, &mut last_target);
            index += 1;
            state.id = if !text(&a["turn_id"]).is_empty() {
                text(&a["turn_id"]).into()
            } else {
                format!("msg:{index}")
            };
            ts = stamp.into();
        }
        if ts.is_empty() {
            ts = stamp.into()
        }
        if !human.is_empty() {
            if human_valid || human.trim_start().starts_with("<skill>") {
                state.mentions(&human, names);
            }
            if human_valid {
                state.human = human
            }
            continue;
        }
        if is_claude {
            if v["type"] == "assistant" {
                for part in v["message"]["content"].as_array().into_iter().flatten() {
                    if part["type"] != "tool_use" {
                        continue;
                    }
                    let arg = &part["input"];
                    match text(&part["name"]) {
                        "Skill" => {
                            let name = text(&arg["skill"]).to_lowercase();
                            let n = name.rsplit(':').next().unwrap_or_default();
                            if names.contains(n) {
                                state.add(n, 5)
                            }
                        }
                        "Read" => state.read(text(&arg["file_path"]), names, 1, true),
                        _ => {}
                    }
                }
            }
            continue;
        }
        match kind {
            "item_completed" if item["type"] == "CommandExecution" => {
                let cmd = if item["command"].is_array() {
                    item["command"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(text)
                        .collect::<Vec<_>>()
                        .join(" ")
                } else {
                    text(&item["command"]).into()
                };
                let success = item["status"] == "completed"
                    && (item["exit_code"] == 0 || item["exit_code"].is_null());
                state.read(&cmd, names, if success { 3 } else { 2 }, false)
            }
            "function_call" | "custom_tool_call"
                if matches!(
                    text(&a["name"]),
                    "exec" | "exec_command" | "shell" | "shell_command" | "read_file"
                ) =>
            {
                let raw = if kind == "function_call" {
                    text(&a["arguments"])
                } else {
                    text(&a["input"])
                };
                let args = serde_json::from_str::<Value>(raw).unwrap_or_default();
                let cmd = args["cmd"]
                    .as_str()
                    .or(args["command"].as_str())
                    .unwrap_or(raw);
                state.read(cmd, names, 1, a["name"] == "read_file")
            }
            _ => {}
        }
    }
    finish(&mut state, &ts, &mut hits, &mut notes, &mut last_target);
    Ok((hits, notes))
}
pub fn clear(db: &Connection) -> Result<()> {
    db.execute(
        "DELETE FROM kv WHERE k LIKE 'usage3:%' OR k LIKE 'usage4:%' OR k='usageSummary'",
        [],
    )?;
    Ok(())
}
pub fn history(db: &Connection, target: &str, agent: &str) -> Result<Value> {
    let prefs = get(db, "settings");
    if prefs["history"] == false {
        return Ok(json!({"events":[],"notes":[],"files":0,"paused":true}));
    }
    let list = inventory(db, false)?;
    let mut events = vec![];
    let mut notes = vec![];
    let mut files = 0;
    let mut failures = 0;
    let mut cached_files = 0;
    let mut seen = BTreeSet::new();
    for (platform, folders) in [
        ("Codex", vec![".codex/sessions", ".codex/archived_sessions"]),
        ("Claude", vec![".claude/projects"]),
    ] {
        if platform == "Claude" && prefs["claudeStats"] != true {
            continue;
        }
        if !target.is_empty() && platform != agent {
            continue;
        }
        let names: BTreeSet<_> = list["list"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|x| {
                if platform == "Claude" {
                    x["platform"] == "Claude"
                } else {
                    !matches!(text(&x["platform"]), "Claude" | "Cursor")
                }
            })
            .map(|x| text(&x["name"]).to_lowercase())
            .collect();
        if names.is_empty() {
            continue;
        }
        let sig = hash(serde_json::to_string(&names)?.as_bytes());
        for dir in folders {
            let root = home().join(dir);
            if !root.exists() {
                continue;
            }
            for result in WalkDir::new(root) {
                let Ok(e) = result else {
                    failures += 1;
                    continue;
                };
                if !e.file_type().is_file() || e.path().extension().is_none_or(|s| s != "jsonl") {
                    continue;
                }
                let session = key(&format!("{platform}:{}", leaf(e.path())));
                if !seen.insert(session.clone()) {
                    continue;
                }
                let cache_key = format!("usage4:{platform}:{session}");
                let Ok(m) = e.metadata() else {
                    failures += 1;
                    continue;
                };
                let stamp = json!([
                    sig,
                    m.len(),
                    m.modified()
                        .ok()
                        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                        .map(|d| d.as_millis() as u64)
                ]);
                let cached = get(db, &cache_key);
                if cached["stamp"] == stamp {
                    if let Some(rows) = cached["events"].as_array() {
                        if target.is_empty() {
                            events.extend(rows.iter().cloned());
                            files += 1;
                            cached_files += 1;
                            continue;
                        }
                        if rows.iter().all(|e| e[0] != target) {
                            continue;
                        }
                    }
                }
                let Ok((h, n)) = parse(e.path(), &names, target, platform, &session) else {
                    failures += 1;
                    continue;
                };
                files += 1;
                if target.is_empty() {
                    put(db, &cache_key, &json!({"stamp":stamp,"events":h}))?;
                    events.extend(h)
                } else {
                    notes.extend(n)
                }
            }
        }
    }
    notes.sort_by(|a, b| text(&b[0]).cmp(text(&a[0])));
    notes.truncate(12);
    events.sort_by(|a, b| text(&b[1]).cmp(text(&a[1])));
    let mut dedup = BTreeSet::new();
    events.retain(|e| dedup.insert(format!("{}:{}", text(&e[4]), text(&e[0]))));
    if target.is_empty() {
        let mut summary = json!({});
        for e in &events {
            let k = format!("{}:{}", text(&e[5]), text(&e[0]));
            if !summary[&k].is_array() {
                summary[&k] = json!([0, e[1]])
            }
            summary[&k][0] = json!(summary[&k][0].as_u64().unwrap_or(0) + 1);
        }
        put(db, "usageSummary", &summary)?;
    }
    Ok(
        json!({"events":events,"notes":notes,"files":files,"cached":cached_files,"failures":failures}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture(s: &str, platform: &str) -> (Vec<Value>, Vec<Value>) {
        let t = tempfile::NamedTempFile::new().unwrap();
        fs::write(t.path(), s).unwrap();
        parse(
            t.path(),
            &BTreeSet::from(["alpha".into(), "beta".into()]),
            "alpha",
            platform,
            "demo",
        )
        .unwrap()
    }
    #[test]
    fn dedup() {
        let (h, n) = fixture(
            r#"{"timestamp":"1","payload":{"type":"user_message","message":"$alpha"}}
{"timestamp":"2","payload":{"type":"custom_tool_call","name":"exec","input":"Get-Content x/alpha/SKILL.md"}}
{"timestamp":"3","payload":{"type":"user_message","message":"保留小标题"}}
{"timestamp":"4","payload":{"type":"function_call","name":"exec_command","arguments":"cat /alpha/SKILL.md"}}
{"timestamp":"5","payload":{"type":"function_call","name":"exec_command","arguments":"cat /alpha/SKILL.md"}}"#,
            "Codex",
        );
        assert_eq!(h.len(), 2);
        assert_eq!(n.len(), 1);
        assert_eq!(h[0][2], true);
    }
    #[test]
    fn new_rollouts() {
        let (h, n) = fixture(
            r#"{"timestamp":"1","payload":{"type":"task_started","turn_id":"turn-123"}}
{"timestamp":"2","payload":{"type":"item_completed","item":{"type":"UserMessage","content":[{"type":"text","text":"请用 [$alpha](somewhere)"}]}}}
{"timestamp":"2","payload":{"type":"message","role":"user","content":[{"type":"input_text","text":"[$alpha](somewhere)"}]}}
{"timestamp":"3","payload":{"type":"custom_tool_call","name":"exec","input":"Get-Content C:\\Demo\\alpha\\SKILL.md"}}
{"timestamp":"4","payload":{"type":"item_completed","item":{"type":"CommandExecution","command":"cat /skills/beta/SKILL.md","status":"completed","exit_code":0}}}
{"timestamp":"5","payload":{"type":"task_started","turn_id":"turn-456"}}
{"timestamp":"6","payload":{"type":"message","role":"user","content":[{"type":"input_text","text":"请保留图表"}]}}
{"timestamp":"7","payload":{"type":"message","role":"user","content":[{"type":"input_text","text":"<skill>\n<name>alpha</name>\n</skill>"}]}}
{"timestamp":"8","payload":{"type":"function_call","name":"exec_command","arguments":"cat /skills/beta/SKILL.md"}}
{"timestamp":"9","payload":{"type":"item_completed","item":{"type":"CommandExecution","command":"cat /skills/beta/SKILL.md","status":"failed","exit_code":1}}}"#,
            "Codex",
        );
        assert_eq!(h.len(), 3);
        assert_eq!(h[0][6], "mention");
        assert_eq!(h[1][6], "read");
        assert_eq!(h[0][4], h[1][4]);
        assert_ne!(h[1][4], h[2][4]);
        assert_eq!(n[0][1], "请保留图表")
    }
    #[test]
    fn claude() {
        let (h, _) = fixture(
            r#"{"type":"user","timestamp":"1","message":{"content":"hello"}}
{"type":"assistant","timestamp":"2","message":{"content":[{"type":"tool_use","name":"Skill","input":{"skill":"plugin:alpha"}},{"type":"tool_use","name":"Read","input":{"file_path":"C:\\demo\\beta\\SKILL.md"}}]}}"#,
            "Claude",
        );
        assert_eq!(h.len(), 2);
        assert_eq!(h[0][6], "tool");
        assert_eq!(h[0][2], false);
        assert_eq!(h[1][6], "request");
    }
    #[test]
    fn cache_has_no_message_body() {
        let tmp = tempfile::tempdir().unwrap();
        TESTDIR.with(|x| *x.borrow_mut() = Some(tmp.path().into()));
        let db = db(tmp.path()).unwrap();
        let p = home().join(".codex/skills/alpha");
        let r = home().join(".codex/sessions");
        fs::create_dir_all(&p).unwrap();
        fs::create_dir_all(&r).unwrap();
        fs::write(
            p.join("SKILL.md"),
            "---\nname: alpha\ndescription: sample\n---\n",
        )
        .unwrap();
        fs::write(
            r.join("demo.jsonl"),
            r#"{"payload":{"type":"user_message","message":"$alpha never-copy-this-string"}}"#,
        )
        .unwrap();
        assert_eq!(
            history(&db, "", "").unwrap()["events"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        assert_eq!(history(&db, "", "").unwrap()["cached"], 1);
        let all: String = db
            .query_row("select group_concat(v) from kv", [], |r| r.get(0))
            .unwrap();
        assert!(!all.contains("never-copy-this-string"));
        assert!(!all.contains("demo.jsonl"));
        clear(&db).unwrap();
        assert!(get(&db, "usageSummary")["Codex:alpha"].is_null());
    }
    #[test]
    fn ignores_examples_and_context() {
        let (h, _) = fixture(
            r#"{"timestamp":"1","payload":{"type":"message","role":"user","content":[{"type":"input_text","text":"<environment_context>$alpha</environment_context>"}]}}
{"timestamp":"2","payload":{"type":"message","role":"developer","content":[{"type":"input_text","text":"$alpha"}]}}
{"timestamp":"3","payload":{"type":"function_call","name":"exec_command","arguments":"ls /beta/SKILL.md"}}"#,
            "Codex",
        );
        assert!(h.is_empty())
    }
}
