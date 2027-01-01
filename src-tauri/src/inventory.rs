//! Read-only metadata from the documented user-level Codex rules.
//! A cached plugin is never treated as proof of availability in a specific chat.
use super::*;
use std::collections::BTreeMap;
#[derive(Default)]
pub struct Config {
    selectors: Vec<(String, String, bool)>,
    plugins: BTreeMap<String, bool>,
    pub warning: bool,
}
pub fn normal(s: &str) -> String {
    s.replace('/', "\\")
        .trim_start_matches(r"\\?\")
        .to_lowercase()
}
impl Config {
    pub fn read() -> Self {
        let p = home().join(".codex/config.toml");
        if !p.exists() {
            return Self::default();
        }
        let Ok(s) = fs::read_to_string(p) else {
            return Self {
                warning: true,
                ..Default::default()
            };
        };
        Self::parse(&s)
    }
    fn parse(contents: &str) -> Self {
        let mut out = Self::default();
        let Ok(root) = toml::from_str::<toml::Table>(contents.trim_start_matches('\u{feff}'))
        else {
            out.warning = true;
            return out;
        };
        if let Some(items) = root
            .get("skills")
            .and_then(|x| x.get("config"))
            .and_then(|x| x.as_array())
        {
            for item in items {
                let name = item
                    .get("name")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default();
                let path = item
                    .get("path")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default();
                if name.is_empty() == path.is_empty() {
                    continue;
                }
                if let Some(enabled) = item.get("enabled").and_then(|x| x.as_bool()) {
                    out.selectors.push((name.into(), normal(path), enabled))
                }
            }
        }
        if let Some(items) = root.get("plugins").and_then(|x| x.as_table()) {
            for (key, ent) in items {
                if let Some(on) = ent.get("enabled").and_then(|x| x.as_bool()) {
                    out.plugins.insert(key.clone(), on);
                }
            }
        }
        out
    }
    pub fn disabled(&self, name: &str, file: &Path, platform: &str) -> bool {
        if matches!(platform, "Claude" | "Cursor" | "Antigravity" | "DeepSeek") {
            return false;
        }
        if platform.starts_with("插件·") {
            if let Some(channel) = file.ancestors().nth(5) {
                let key = format!("{}@{}", platform.trim_start_matches("插件·"), leaf(channel));
                if self.plugins.get(&key) == Some(&false) {
                    return true;
                }
            }
        }
        let path = normal(&file.to_string_lossy());
        self.selectors
            .iter()
            .rev()
            .find(|(n, p, _)| (!n.is_empty() && n == name) || (!p.is_empty() && *p == path))
            .is_some_and(|x| !x.2)
    }
}
pub fn display(path: &Path) -> Value {
    let file = path.join("agents/openai.yaml");
    if link(&file)
        || link(&path.join("agents"))
        || !file.metadata().is_ok_and(|m| m.len() < 128 * 1024)
    {
        return Value::Null;
    }
    let Some(raw) = fs::read_to_string(file)
        .ok()
        .and_then(|s| serde_yaml::from_str::<Value>(&s).ok())
    else {
        return Value::Null;
    };
    let meta = &raw["interface"];
    json!({"title":text(&meta["display_name"]).chars().take(120).collect::<String>(),
 "desc":text(&meta["short_description"]).chars().take(480).collect::<String>()})
}
pub fn lint(name: &str, description: &str, folder: &str) -> Vec<&'static str> {
    let mut flags = vec![];
    if name != folder {
        flags.push("名称与目录名不同")
    }
    if name.is_empty()
        || name.chars().count() > 64
        || name.contains("--")
        || name.starts_with('-')
        || name.ends_with('-')
        || !name
            .chars()
            .all(|x| x == '-' || (x.is_alphanumeric() && !x.is_uppercase()))
    {
        flags.push("名称不符合通用命名规范")
    }
    if description.chars().count() > 1024 {
        flags.push("简介超过 1024 个字符")
    }
    flags
}
#[test]
fn config_order() {
    let cfg = Config::parse(
        r#"
[[skills.config]]
name="a"
enabled=false
[[skills.config]]
path='C:\Demo\SKILL.md'
enabled=true
[plugins."foo@market"]
enabled=false
"#,
    );
    assert!(!cfg.warning);
    assert!(!cfg.disabled("a", Path::new("c:/demo/SKILL.md"), "Codex"));
    assert!(cfg.disabled("a", Path::new("c:/other/SKILL.md"), "Agents"));
    assert!(!cfg.disabled("a", Path::new("c:/other/SKILL.md"), "Claude"));
    assert!(cfg.disabled(
        "b",
        Path::new("cache/market/foo/v1/skills/b/SKILL.md"),
        "插件·foo"
    ));
    assert!(Config::parse("not toml: ===").warning);
    assert!(lint("two--parts", "normal", "wrong").len() == 2);
}
