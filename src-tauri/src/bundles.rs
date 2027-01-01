//! A bundle is an ordered list of library IDs, never a file path or executable recipe.
use super::*;
use std::collections::BTreeSet;
pub fn validate(data: &Value) -> Result<()> {
    let entries = data.as_array().context("组合格式错误")?;
    ensure!(entries.len() <= 100, "最多保存 100 个组合");
    let mut ids = BTreeSet::new();
    let mut titles = BTreeSet::new();
    for entry in entries {
        let id = text(&entry["id"]);
        let label = text(&entry["title"]).trim();
        let task = text(&entry["task"]);
        ensure!(
            id.len() <= 64
                && !id.is_empty()
                && id.chars().all(|x| x.is_ascii_alphanumeric() || x == '-')
                && ids.insert(id),
            "组合编号无效或重复"
        );
        ensure!(
            !label.is_empty()
                && label.chars().count() <= 60
                && !label.chars().any(char::is_control)
                && titles.insert(label.to_lowercase()),
            "组合名为空、重复或超过 60 字"
        );
        ensure!(
            task.chars().count() <= 280 && !task.chars().any(char::is_control),
            "任务提示限 280 字，不能换行"
        );
        let members = entry["ids"].as_array().context("请选择技能")?;
        ensure!((1..=8).contains(&members.len()), "每个组合包含 1 到 8 项");
        let mut unique = BTreeSet::new();
        for v in members {
            let s = text(v);
            let (agent, folder) = s.split_once('/').context("选项无效")?;
            ensure!(
                matches!(agent, "Codex" | "Agents" | "系统") || agent.starts_with("插件·"),
                "只能组合 Codex 可用的技能"
            );
            ensure!(
                safe(folder) && agent.len() < 180 && unique.insert(s),
                "组合项目重复或目录名无效"
            );
        }
    }
    Ok(())
}
pub fn merge(db: &Connection, v: &Value) -> Result<usize> {
    validate(v)?;
    let mut current = get(db, "bundles").as_array().cloned().unwrap_or_default();
    let before = current.len();
    for x in v.as_array().unwrap() {
        if current.len() >= 100 {
            break;
        }
        if current.iter().any(|e| {
            e["id"] == x["id"]
                || text(&e["title"]).trim().to_lowercase()
                    == text(&x["title"]).trim().to_lowercase()
        }) {
            continue;
        }
        current.push(x.clone());
    }
    let added = current.len() - before;
    put(db, "bundles", &json!(current))?;
    Ok(added)
}
pub struct Plan {
    pub commands: Vec<String>,
    pub task: String,
}
pub fn available(x: &Value) -> bool {
    x["off"] != true
        && x["blocked"] != true
        && x["error"] != true
        && !matches!(text(&x["platform"]), "Claude" | "Cursor")
}
#[cfg(test)]
pub fn resolve(data: &Value, id: &str, bundle: &str) -> Result<Plan> {
    for_host(data, id, bundle, "Codex")
}
fn supported(row: &Value, host: &str) -> bool {
    let source = text(&row["platform"]);
    available(row)
        && (source == "Agents"
            || match host {
                "Codex" => !matches!(source, "DeepSeek" | "Antigravity"),
                "DeepSeek" | "Antigravity" => host == source,
                _ => false,
            })
}
pub fn for_host(data: &Value, id: &str, bundle: &str, host: &str) -> Result<Plan> {
    ensure!(host == "Codex" || bundle.is_empty(), "跨应用请逐项选择技能");
    let (ids, task) = if !bundle.is_empty() {
        let b = data["bundles"]
            .as_array()
            .and_then(|v| v.iter().find(|e| e["id"] == bundle))
            .context("组合已删除，请刷新")?;
        validate(&json!([b]))?;
        (
            b["ids"]
                .as_array()
                .unwrap()
                .iter()
                .map(text)
                .collect::<Vec<_>>(),
            text(&b["task"]).trim().to_owned(),
        )
    } else {
        (vec![id], String::new())
    };
    let list = data["list"].as_array().context("技能库不可用")?;
    let mut commands = vec![];
    for k in ids {
        let x = list
            .iter()
            .find(|x| x["id"] == k)
            .with_context(|| format!("{k} 已移除，请编辑组合或刷新"))?;
        ensure!(
            supported(x, host),
            "{host} 无法直接使用该来源的技能，请切换或安装到共享目录"
        );
        let name = text(&x["name"]);
        ensure!(
            list.iter()
                .filter(|row| supported(row, host)
                    && text(&row["name"]).to_lowercase() == name.to_lowercase())
                .count()
                == 1,
            "有多个可用的同名技能 {name}，请先确认来源。可以手动复制指令。"
        );
        let mut cmd = conversation::command(name)?.trim().to_string();
        if host != "Codex" {
            ensure!(
                ![
                    "help",
                    "new",
                    "clear",
                    "exit",
                    "quit",
                    "reset",
                    "compact",
                    "model",
                    "logout",
                    "login",
                    "settings",
                    "theme",
                    "init",
                    "resume",
                    "undo",
                    "delete",
                    "stop",
                    "plan",
                    "skills",
                    "plugins",
                    "config",
                    "status",
                    "permissions",
                    "cost",
                    "agent",
                    "agents",
                    "share",
                    "export"
                ]
                .contains(&name.to_lowercase().as_str()),
                "名称与应用指令冲突，请手动选择"
            );
            cmd.replace_range(..1, "/");
        }
        commands.push(cmd)
    }
    Ok(Plan { commands, task })
}
impl Plan {
    pub fn append(&self, draft: &str) -> String {
        self.append_with(draft, |_| false)
    }
    pub fn append_with(&self, draft: &str, rich: impl Fn(&str) -> bool) -> String {
        let present: BTreeSet<_> = draft
            .split(|c: char| {
                c.is_whitespace() || "[]()（）【】，。,:;：；、！？!?《》\"‘’“”".contains(c)
            })
            .collect();
        let mut pieces = self
            .commands
            .iter()
            .filter(|s| !present.contains(s.as_str()) && !rich(s))
            .cloned()
            .collect::<Vec<_>>();
        if !self.task.is_empty() && !draft.contains(&self.task) {
            pieces.push(self.task.clone())
        }
        if pieces.is_empty() {
            return String::new();
        }
        let prefix = if !draft.is_empty() && !draft.ends_with(char::is_whitespace) {
            " "
        } else {
            ""
        };
        format!("{}{} ", prefix, pieces.join(" "))
    }
}
#[test]
fn per_app_routing() {
    let data = json!({"list":[{"id":"Codex/x","name":"x","platform":"Codex"},{"id":"DeepSeek/x","name":"x","platform":"DeepSeek"},{"id":"Agents/b","name":"b","platform":"Agents"},{"id":"Agents/help","name":"help","platform":"Agents"}]});
    assert_eq!(
        for_host(&data, "Codex/x", "", "Codex").unwrap().append(""),
        "$x "
    );
    assert_eq!(
        for_host(&data, "DeepSeek/x", "", "DeepSeek")
            .unwrap()
            .append(""),
        "/x "
    );
    assert_eq!(
        for_host(&data, "Agents/b", "", "Antigravity")
            .unwrap()
            .append(""),
        "/b "
    );
    assert!(for_host(&data, "Codex/x", "", "Antigravity").is_err());
    assert!(for_host(&data, "Agents/help", "", "DeepSeek").is_err());
}
#[test]
fn only_missing_commands() {
    let data = json!({"list":[{"id":"Codex/a","name":"a"},{"id":"Codex/b","name":"b"}],"bundles":[{"id":"one","title":"演示","ids":["Codex/b","Codex/a"],"task":"复核单位"}]});
    let p = resolve(&data, "", "one").unwrap();
    assert_eq!(p.append(""), "$b $a 复核单位 ");
    assert_eq!(p.append("$a 请处理"), " $b 复核单位 ");
    assert_eq!(p.append("$b $a 复核单位 "), "");
    assert_eq!(p.append("使用：$b、$a。"), " 复核单位 ");
    assert_eq!(p.append("$ab"), " $b $a 复核单位 ");
    assert_eq!(p.append_with("已有 $a", |s| s == "$b"), " 复核单位 ");
    assert!(resolve(&data, "", "other").is_err());
    let mut broken = data.clone();
    broken["list"][1]["blocked"] = json!(true);
    assert!(resolve(&broken, "", "one").is_err());
    broken["list"][1]["blocked"] = json!(false);
    broken["list"][1]["name"] = json!("a");
    assert!(resolve(&broken, "Codex/a", "").is_err());
}
#[test]
fn untrusted_restore() {
    let row = json!({"id":"a","title":"demo","ids":["Codex/demo"],"task":"a\nb"});
    assert!(validate(&json!([row])).is_err());
    assert!(validate(&json!([{"id":"a","title":"x","ids":["Codex/../file"]}])).is_err());
    let d = tempfile::tempdir().unwrap();
    let db = db(d.path()).unwrap();
    let data = json!([{"id":"demo","title":"模板","ids":["Codex/doc"]}]);
    assert_eq!(merge(&db, &data).unwrap(), 1);
    assert_eq!(merge(&db, &data).unwrap(), 0);
}
