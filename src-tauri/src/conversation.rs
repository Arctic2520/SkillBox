//! Draft-only input in the verified, visible desktop composer.
//! No session databases or clipboard are used for routing.
use super::*;
use std::thread::sleep;
use windows::Win32::{
    Foundation::HWND as UiHwnd,
    System::{
        Com::{
            CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER,
            COINIT_MULTITHREADED,
        },
        Ole::{
            SafeArrayDestroy, SafeArrayGetDim, SafeArrayGetElement, SafeArrayGetElemsize,
            SafeArrayGetLBound, SafeArrayGetUBound,
        },
        Variant::VARIANT,
    },
    UI::Accessibility::*,
};
use windows_sys::Win32::Foundation::HWND;
static ROUTING: Mutex<()> = Mutex::new(());
type Element = IUIAutomationElement;
type Ui = IUIAutomation;
struct Com;
impl Drop for Com {
    fn drop(&mut self) {
        unsafe { CoUninitialize() }
    }
}
fn automation() -> Result<(Com, Ui)> {
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED).ok()?;
        let guard = Com;
        Ok((
            guard,
            CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER)?,
        ))
    }
}
fn runtime_id(e: &Element) -> Result<Vec<i32>> {
    unsafe {
        let a = e.GetRuntimeId()?;
        ensure!(!a.is_null(), "输入框没有可用的标识");
        let result = (|| {
            ensure!(
                SafeArrayGetDim(a) == 1 && SafeArrayGetElemsize(a) == 4,
                "无法核对控件"
            );
            let lo = SafeArrayGetLBound(a, 1)?;
            let hi = SafeArrayGetUBound(a, 1)?;
            ensure!((0..64).contains(&hi.saturating_sub(lo)), "无法核对控件");
            let mut ids = Vec::new();
            for i in lo..=hi {
                let mut value = 0i32;
                SafeArrayGetElement(a, &i, (&mut value as *mut i32).cast())?;
                ids.push(value);
            }
            Ok(ids)
        })();
        SafeArrayDestroy(a)?;
        result
    }
}
fn controls(
    ui: &Ui,
    root: &Element,
    kind: UIA_CONTROLTYPE_ID,
) -> Result<IUIAutomationElementArray> {
    unsafe {
        let condition =
            ui.CreatePropertyCondition(UIA_ControlTypePropertyId, &VARIANT::from(kind.0))?;
        Ok(root.FindAll(TreeScope_Descendants, &condition)?)
    }
}
fn composer_label(class: &str, name: &str) -> bool {
    let lower = name.to_lowercase();
    ![
        "search",
        "find in",
        "terminal",
        "address bar",
        "password",
        "filter",
        "搜索",
        "查找",
        "终端",
        "地址栏",
        "密码",
        "筛选",
        "重命名",
        "rename",
        "comment",
        "评论",
    ]
    .iter()
    .any(|v| lower.contains(v))
        && (class
            .split_whitespace()
            .any(|c| c.eq_ignore_ascii_case("ProseMirror") || c == "prompt-textarea")
            || [
                "ask codex",
                "ask a follow",
                "message codex",
                "chat input",
                "和 codex 一起工作",
                "输入消息",
                "询问后续",
                "随心输入",
                "询问 codex",
                "向 codex",
            ]
            .iter()
            .any(|v| lower.contains(v)))
}
fn editor_matches(host: &str, class: &str, label: &str) -> bool {
    let lower = label.trim().to_lowercase();
    match host {
        "Antigravity" => {
            (lower.starts_with("消息输入框")
                || lower.starts_with("message input")
                || lower.starts_with("chat input"))
                && class.contains("cursor-text")
        }
        "DeepSeek" => {
            class.split_whitespace().any(|x| x.ends_with("_input"))
                && [
                    "描述你想要构建的内容",
                    "describe what you want to build",
                    "发消息",
                    "发送消息",
                    "send a message",
                    "message",
                    "type a message",
                ]
                .iter()
                .any(|s| lower.starts_with(s))
        }
        "Codex" => composer_label(class, label),
        _ => false,
    }
}
fn local_page(host: &str, url: &str) -> bool {
    match host {
        "Antigravity" => reqwest::Url::parse(url).is_ok_and(|u| {
            u.scheme() == "http"
                && matches!(u.host_str(), Some("127.0.0.1" | "localhost"))
                && u.port().is_some()
                && u.username().is_empty()
                && u.password().is_none()
        }),
        "DeepSeek" => url.starts_with("dsh-app://app/"),
        "Codex" => {
            url.starts_with("app://")
                || url.starts_with("codex://")
                || url.starts_with("chatgpt://")
        }
        _ => false,
    }
}
fn eligible(edit: &Element, host: &str) -> Result<bool> {
    unsafe {
        if edit.CurrentControlType()?
            != (if host == "Antigravity" {
                UIA_ComboBoxControlTypeId
            } else {
                UIA_EditControlTypeId
            })
            || !edit.CurrentIsEnabled()?.as_bool()
            || edit.CurrentIsPassword()?.as_bool()
            || edit.CurrentIsOffscreen()?.as_bool()
            || !edit.CurrentIsKeyboardFocusable()?.as_bool()
        {
            return Ok(false);
        }
        let label = format!("{} {}", edit.CurrentName()?, edit.CurrentHelpText()?);
        let class = format!(
            "{} {}",
            edit.CurrentClassName()?,
            edit.CurrentAutomationId()?
        );
        if !editor_matches(host, &class, &label) {
            return Ok(false);
        }
        if let Ok(p) = edit.GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId) {
            if p.CurrentIsReadOnly()?.as_bool() {
                return Ok(false);
            }
        }
        Ok(true)
    }
}
// Reject nested web pages even if they also have a ProseMirror.
fn context(ui: &Ui, root: &Element, edit: &Element, host: &str) -> Result<(Element, Vec<i32>)> {
    let mut thread = None;
    let mut doc = None;
    let mut curr = edit.clone();
    unsafe {
        let walk = ui.ControlViewWalker()?;
        for _ in 0..32 {
            curr = walk.GetParentElement(&curr)?;
            if ui.CompareElements(&curr, root)?.as_bool() {
                return Ok((
                    doc.context("无法核对应用页面")?,
                    thread.context("请打开聊天页面")?,
                ));
            }
            let cls = curr.CurrentClassName()?.to_string();
            if curr.CurrentControlType()? == UIA_DocumentControlTypeId {
                ensure!(doc.is_none(), "无法向嵌套页面插入");
                let url = curr
                    .GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId)?
                    .CurrentValue()?
                    .to_string();
                ensure!(local_page(host, &url), "当前页面不受支持");
                doc = Some(curr.clone());
            }
            if thread.is_none()
                && match host {
                    "Antigravity" => {
                        cls.contains("isolate") && cls.contains("flex-col")
                            || cls.contains("theme-standalone")
                    }
                    "DeepSeek" => cls.split_whitespace().any(|x| x.ends_with("_card")),
                    _ => [
                        "thread-scroll-container",
                        "thread-composer",
                        "thread-floating-content",
                        "thread-scroll-layout",
                    ]
                    .iter()
                    .any(|v| cls.contains(v)),
                }
            {
                thread = Some(runtime_id(&curr)?);
            }
        }
    }
    bail!("无法确认输入框所属页面")
}
fn signature(key: u64, doc: &[i32], scope: &[i32], edit: &[i32], title: &str) -> String {
    hash(format!("{key}/{doc:?}/{scope:?}/{edit:?}/{title}").as_bytes())
}
fn display(title: &str) -> String {
    let clean = title.split_whitespace().collect::<Vec<_>>().join(" ");
    if matches!(
        clean.as_str(),
        "" | "ChatGPT" | "Codex" | "New chat" | "新聊天" | "新建聊天"
    ) {
        return "新对话".into();
    }
    let mut s: String = clean
        .chars()
        .filter(|c| !c.is_control() && !matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}'))
        .take(64)
        .collect();
    if clean.chars().count() > 64 {
        s.push('…')
    }
    s
}
struct Snapshot {
    key: u64,
    host: &'static str,
    edit: Element,
    doc: Element,
    title: String,
    stamp: String,
}
fn snapshot(ui: &Ui, key: u64) -> Result<Snapshot> {
    let host = follow::host(key).context("聊天窗口已关闭或最小化")?;
    unsafe {
        let root = ui.ElementFromHandle(UiHwnd(follow::handle(key)))?;
        let edits = controls(
            ui,
            &root,
            if host == "Antigravity" {
                UIA_ComboBoxControlTypeId
            } else {
                UIA_EditControlTypeId
            },
        )?;
        let mut picked = None;
        ensure!(edits.Length()? <= 64, "当前窗口内的输入框过多");
        for i in 0..edits.Length()? {
            let edit = edits.GetElement(i)?;
            if !eligible(&edit, host)? {
                continue;
            }
            let Ok((doc, scope)) = context(ui, &root, &edit, host) else {
                continue;
            };
            ensure!(
                picked.is_none(),
                "当前窗口有多个对话输入框，请先收起侧边对话"
            );
            let name = doc.CurrentName()?.to_string();
            let url = doc
                .GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId)?
                .CurrentValue()?
                .to_string();
            let stamp = signature(
                key,
                &runtime_id(&doc)?,
                &scope,
                &runtime_id(&edit)?,
                &format!("{host}/{name}/{url}"),
            );
            picked = Some(Snapshot {
                key,
                host,
                edit,
                doc,
                title: display(&name),
                stamp,
            });
        }
        picked.context("未找到可用的聊天输入框")
    }
}
// A foreground event alone cannot observe navigation inside an Electron window.
// Check the cached document and composer cheaply. Re-resolve the full identity
// periodically for same-title chats whose old controls remain accessible.
fn still_current(t: &Snapshot) -> bool {
    unsafe {
        t.doc
            .CurrentName()
            .is_ok_and(|n| display(&n.to_string()) == t.title)
            && t.edit.CurrentIsOffscreen().is_ok_and(|v| !v.as_bool())
    }
}
#[derive(Default)]
struct Observed(Option<(u64, Option<String>)>);
impl Observed {
    fn changed(&mut self, key: u64, stamp: Option<String>) -> bool {
        let next = (key, stamp);
        if self.0.as_ref() == Some(&next) {
            return false;
        }
        self.0 = Some(next);
        true
    }
}
fn align(t: &Snapshot) {
    if let Ok(r) = unsafe { t.edit.CurrentBoundingRectangle() } {
        if t.host == "Codex" {
            wall::editor(t.key, [r.left, r.top, r.right, r.bottom]);
        }
        let _ = follow::align([r.left, r.top, r.right, r.bottom]);
    }
}
pub(super) fn watch_document() -> Result<()> {
    let (_com, ui) = automation()?;
    let mut previous = Observed::default();
    let mut cached: Option<Snapshot> = None;
    let mut checked = std::time::Instant::now();
    while follow::watching() {
        std::thread::park_timeout(Duration::from_millis(280));
        if !follow::watching() {
            break;
        }
        let w = unsafe { GetForegroundWindow() };
        let rev = follow::revision(true);
        let Some(key) = follow::identity(w) else {
            cached = None;
            continue;
        };
        if !DOCKED.load(Ordering::SeqCst) && follow::host(key) != Some("Codex") {
            cached = None;
            continue;
        }
        if checked.elapsed() < Duration::from_secs(2)
            && cached
                .as_ref()
                .is_some_and(|t| t.key == key && still_current(t))
        {
            if let Some(t) = &cached {
                align(t);
            }
            continue;
        }
        cached = snapshot(&ui, key).ok();
        checked = std::time::Instant::now();
        if unsafe { GetForegroundWindow() } != w || rev != follow::revision(true) {
            cached = None;
            continue;
        }
        if let Some(t) = &cached {
            align(t);
        }
        let stamp = cached.as_ref().map(|t| t.stamp.clone());
        if previous.changed(key, stamp) || follow::last() != key {
            follow::changed(key, &rev);
        }
        if cached.is_none() {
            std::thread::park_timeout(Duration::from_millis(450));
        }
    }
    Ok(())
}
fn candidate_list(ui: &Ui, pin: u64) -> (usize, Vec<Snapshot>) {
    let keys = follow::windows();
    let visible = keys.len();
    let mut list = keys
        .into_iter()
        .filter(|k| pin == 0 || *k == pin)
        .filter_map(|k| snapshot(ui, k).ok())
        .collect::<Vec<_>>();
    list.sort_by_key(|s| s.key);
    (visible, list)
}
pub fn resolve_key(stamp: &str, rev: &str) -> Result<u64> {
    let (_com, ui) = automation()?;
    let (_, list) = candidate_list(&ui, 0);
    ensure!(rev == follow::revision(false), "请重新选择窗口");
    list.into_iter()
        .find(|t| t.stamp == stamp)
        .map(|t| t.key)
        .context("原对话已变化，请重新选择")
}
pub fn destinations(quick: bool, all: bool) -> Result<Value> {
    let rev = follow::revision(quick);
    let pin = follow::origin(quick);
    if pin == follow::COPY_ONLY {
        return Ok(
            json!({"rev":rev,"items":[],"copyOnly":true,"reason":"请在支持的聊天里按 Alt + S，当前只复制指令"}),
        );
    }
    let (_com, ui) = automation()?;
    let focus = if quick && !all && pin == 0 {
        follow::last()
    } else {
        pin
    };
    let (visible, list) = candidate_list(&ui, focus);
    let keys: Vec<_> = list.iter().map(|s| s.key).collect();
    let chosen = follow::select(&keys, pin, follow::last(), visible);
    let selected = list
        .iter()
        .find(|s| Some(s.key) == chosen)
        .map(|s| s.stamp.clone());
    if quick && DOCKED.load(Ordering::SeqCst) {
        if let Some(t) = list.iter().find(|t| Some(t.key) == chosen) {
            align(t);
        }
    }
    let items: Vec<_> = list
        .iter()
        .enumerate()
        .map(|(n, s)| json!({"stamp":s.stamp,"title":s.title,"host":s.host,"window":hash(&s.key.to_le_bytes()),"slot":n+1}))
        .collect();
    let reason = if chosen.is_some() {
        ""
    } else if pin != 0 {
        "唤起面板的对话已不可用，请回到目标应用重试"
    } else if visible == 0 {
        "请打开 Codex、Antigravity 或 DeepSeek 对话"
    } else if list.is_empty() {
        "未识别到输入框，请打开聊天页面后刷新"
    } else {
        "请先选择对话，或从目标窗口按 Alt + S"
    };
    Ok(
        json!({"rev":rev,"items":items,"selected":selected,"pinned":pin!=0,"free":follow::FREE.load(Ordering::SeqCst),"mini":follow::MINI.load(Ordering::SeqCst),"docked":quick&&DOCKED.load(Ordering::SeqCst),"reason":reason}),
    )
}
pub fn command(name: &str) -> Result<String> {
    ensure!(
        !name.is_empty()
            && name.len() <= 180
            && name
                .chars()
                .all(|c| c.is_alphanumeric() || "_-.:".contains(c)),
        "技能名称含特殊字符，无法自动插入"
    );
    Ok(["$", name, " "].concat())
}
fn foreground(w: HWND) -> Result<()> {
    ensure!(unsafe { GetForegroundWindow() } == w, "窗口已切换，已停止");
    Ok(())
}
fn released() -> bool {
    [
        VK_CONTROL, VK_SHIFT, VK_MENU, VK_LWIN, VK_RWIN, VK_RETURN, VK_TAB, VK_LBUTTON,
    ]
    .iter()
    .all(|&v| unsafe { GetAsyncKeyState(v as i32) >= 0 })
}
fn wait_released(w: HWND) -> Result<()> {
    for _ in 0..35 {
        foreground(w)?;
        if released() {
            return Ok(());
        }
        sleep(Duration::from_millis(16))
    }
    bail!("请松开按键后重试")
}
fn focused(ui: &Ui, target: &Snapshot) -> Result<()> {
    let w = follow::handle(target.key);
    foreground(w)?;
    unsafe {
        ensure!(
            follow::valid(target.key)
                && eligible(&target.edit, target.host)?
                && target.edit.CurrentHasKeyboardFocus()?.as_bool()
                && ui
                    .CompareElements(&target.edit, &ui.GetFocusedElement()?)?
                    .as_bool(),
            "输入焦点已变化，已停止"
        );
    }
    Ok(())
}
fn text_pattern(edit: &Element) -> Result<IUIAutomationTextPattern> {
    Ok(unsafe { edit.GetCurrentPatternAs::<IUIAutomationTextPattern>(UIA_TextPatternId) }?)
}
fn read_text(target: &Snapshot) -> Result<String> {
    // On empty Chromium comboboxes TextPattern can expose the placeholder or an object marker.
    let result = unsafe {
        if target.host == "Codex" {
            text_pattern(&target.edit)?
                .DocumentRange()?
                .GetText(100_000)?
        } else {
            target
                .edit
                .GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId)?
                .CurrentValue()?
        }
    }
    .to_string();
    ensure!(
        result.encode_utf16().count() < 100_000,
        "草稿过长，无法可靠核对"
    );
    Ok(result)
}
fn collapsed(target: &Snapshot) -> Result<()> {
    let edit = &target.edit;
    unsafe {
        let p = text_pattern(edit)?;
        let ranges = p.GetSelection()?;
        ensure!(ranges.Length()? == 1, "无法检查光标位置");
        let sel = ranges.GetElement(0)?;
        ensure!(
            sel.CompareEndpoints(
                TextPatternRangeEndpoint_Start,
                &sel,
                TextPatternRangeEndpoint_End
            )? == 0,
            "草稿仍有选中文字，已停止"
        );
        if target.host != "Codex" && read_text(target)?.is_empty() {
            return Ok(());
        }
        let tail = p.DocumentRange()?;
        tail.MoveEndpointByRange(
            TextPatternRangeEndpoint_Start,
            &sel,
            TextPatternRangeEndpoint_End,
        )?;
        ensure!(
            tail.GetText(16)?
                .to_string()
                .trim_matches(['\r', '\n', '\u{200b}'])
                .is_empty(),
            "光标未到草稿末尾，已停止"
        );
    }
    Ok(())
}
fn same(ui: &Ui, target: &Snapshot) -> Result<()> {
    ensure!(
        snapshot(ui, target.key)?.stamp == target.stamp,
        "对话或输入框已变化，请重新选择"
    );
    focused(ui, target)
}
fn packet(key: u16, unit: u16, flags: u32) -> INPUT {
    let mut input = INPUT {
        r#type: INPUT_KEYBOARD,
        ..Default::default()
    };
    input.Anonymous.ki = KEYBDINPUT {
        wVk: key,
        wScan: unit,
        dwFlags: flags,
        ..Default::default()
    };
    input
}
fn typing(text: &str) -> Result<Vec<INPUT>> {
    ensure!(
        !text.is_empty()
            && text.len() <= 4096
            && !text
                .chars()
                .any(|v| v.is_control() || matches!(v, '\u{2028}' | '\u{2029}')),
        "只允许单行指令"
    );
    Ok(text
        .encode_utf16()
        .flat_map(|u| {
            [
                packet(0, u, KEYEVENTF_UNICODE),
                packet(0, u, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP),
            ]
        })
        .collect())
}
fn send(w: HWND, inputs: &[INPUT]) -> Result<usize> {
    foreground(w)?;
    ensure!(released(), "按键尚未释放，请松开后重试");
    Ok(unsafe {
        SendInput(
            inputs.len() as u32,
            inputs.as_ptr(),
            std::mem::size_of::<INPUT>() as i32,
        )
    } as usize)
}
fn end_of_draft(w: HWND) -> Result<()> {
    let input = [
        packet(VK_CONTROL, 0, 0),
        packet(VK_END, 0, KEYEVENTF_EXTENDEDKEY),
        packet(VK_END, 0, KEYEVENTF_EXTENDEDKEY | KEYEVENTF_KEYUP),
        packet(VK_CONTROL, 0, KEYEVENTF_KEYUP),
    ];
    ensure!(send(w, &input)? == 4, "无法移动光标");
    Ok(())
}
/// Only the highlighted, unambiguous native Skill suggestion may receive Tab.
/// No mouse click, Enter, global paste, or second attempt on an uncertain result.
struct Mention {
    labels: Vec<String>,
    description: String,
}
impl Mention {
    fn from(x: &Value) -> Self {
        let name = text(&x["name"]).to_lowercase();
        let title = text(&x["display"]["title"]).trim().to_lowercase();
        let mut labels = vec![name.clone(), name.replace(['-', '_'], " "), title];
        labels.retain(|v| !v.is_empty());
        labels.sort_by_key(|s| std::cmp::Reverse(s.len()));
        labels.dedup();
        Self {
            labels,
            description: {
                let short = text(&x["display"]["desc"]).trim();
                if short.is_empty() {
                    text(&x["desc"]).trim()
                } else {
                    short
                }
            }
            .to_lowercase(),
        }
    }
    fn agrees(&self, caption: &str) -> bool {
        let lower = caption.to_lowercase();
        self.labels.iter().any(|label| {
            if label == &lower {
                return true;
            }
            let Some(detail) = lower.strip_prefix(label).and_then(|s| s.strip_prefix(' ')) else {
                return false;
            };
            !self.description.is_empty()
                && (detail.starts_with(&self.description)
                    || (detail.chars().count() >= 20 && self.description.starts_with(detail)))
        })
    }
    fn present(&self, draft: &str) -> bool {
        let lower = draft.to_lowercase();
        lower.split('\u{fffc}').skip(1).any(|part| {
            let v = part.trim_start();
            self.labels.iter().any(|n| {
                v.strip_prefix(n).is_some_and(|s| {
                    s.is_empty()
                        || s.starts_with(char::is_whitespace)
                        || s.starts_with(['，', '。', ',', '、', '：'])
                })
            })
        })
    }
}
fn suggestion(ui: &Ui, target: &Snapshot, mention: &Mention) -> Result<bool> {
    unsafe {
        // Cache class names on the provider side to avoid one COM round-trip for
        // each toolbar and sidebar button. Read captions only from suggestion rows.
        let cache = ui.CreateCacheRequest()?;
        cache.AddProperty(UIA_ClassNamePropertyId)?;
        let filter = ui.CreatePropertyCondition(
            UIA_ControlTypePropertyId,
            &VARIANT::from(UIA_ButtonControlTypeId.0),
        )?;
        let items = target
            .doc
            .FindAllBuildCache(TreeScope_Descendants, &filter, &cache)?;
        let mut found = false;
        for i in 0..items.Length()? {
            let e = items.GetElement(i)?;
            let class = e.CachedClassName()?.to_string();
            if !class.contains("suggestion-menu-item") || e.CurrentIsOffscreen()?.as_bool() {
                continue;
            }
            if found
                || !e.CurrentIsEnabled()?.as_bool()
                || !class
                    .split_whitespace()
                    .any(|c| c == "bg-secondary-ghost-hover")
                || !mention.agrees(&e.CurrentName()?.to_string())
            {
                return Ok(false);
            }
            let a = e.CurrentBoundingRectangle()?;
            let b = target.edit.CurrentBoundingRectangle()?;
            if a.right <= b.left
                || a.left >= b.right
                || a.top > b.bottom + 600
                || a.bottom < b.top - 600
            {
                return Ok(false);
            }
            found = true;
        }
        Ok(found)
    }
}
fn visible_text(s: &str) -> &str {
    s.trim_end_matches(['\r', '\n', '\u{200b}'])
}
fn plain_matches(before: &str, payload: &str, after: &str) -> bool {
    let expected = format!("{}{}", visible_text(before), payload);
    visible_text(after).replace('\u{a0}', " ") == expected.replace('\u{a0}', " ")
}
fn recognize(
    ui: &Ui,
    target: &Snapshot,
    mention: &Mention,
    before: &str,
    payload: &str,
) -> Result<&'static str> {
    let w = follow::handle(target.key);
    for millis in [55, 90, 140, 170] {
        sleep(Duration::from_millis(millis));
        focused(ui, target)?;
        let after = read_text(target)?;
        if !plain_matches(before, payload, &after) {
            continue;
        }
        if !suggestion(ui, target, mention)? {
            continue;
        }
        same(ui, target)?;
        collapsed(target)?;
        if !suggestion(ui, target, mention)? || read_text(target)? != after {
            return Ok("attempted");
        }
        collapsed(target)?;
        focused(ui, target)?;
        let tab = [packet(VK_TAB, 0, 0), packet(VK_TAB, 0, KEYEVENTF_KEYUP)];
        if send(w, &tab)? != tab.len() {
            return Ok("attempted");
        }
        for _ in 0..8 {
            sleep(Duration::from_millis(45));
            focused(ui, target)?;
            let now = read_text(target)?;
            if let Some(tail) = now.strip_prefix(visible_text(before).trim_end()) {
                if mention.present(tail) {
                    return Ok("mention");
                }
            }
        }
        return Ok("attempted");
    }
    // A text-only Skill reference remains usable. Add a separating space only
    // after rechecking the exact expected contents and the caret.
    same(ui, target)?;
    collapsed(target)?;
    ensure!(
        plain_matches(before, payload, &read_text(target)?),
        "输入已变化"
    );
    let space = typing(" ")?;
    focused(ui, target)?;
    ensure!(send(w, &space)? == space.len(), "无法追加空格");
    confirmed(ui, target, before, &format!("{payload} "))
}
fn confirmed(ui: &Ui, target: &Snapshot, before: &str, payload: &str) -> Result<&'static str> {
    for _ in 0..10 {
        sleep(Duration::from_millis(42));
        focused(ui, target)?;
        if plain_matches(before, payload, &read_text(target)?) {
            return Ok("inserted");
        }
    }
    Ok("attempted")
}
struct Instructions {
    plan: bundles::Plan,
    mentions: std::collections::BTreeMap<String, Mention>,
    native: bool,
}
impl Instructions {
    fn prepare(data: &Value, plan: bundles::Plan, single: bool) -> Self {
        let mut mentions = std::collections::BTreeMap::new();
        if let Some(list) = data["list"].as_array() {
            for c in &plan.commands {
                if let Some(x) = list.iter().find(|x| {
                    bundles::available(x) && Some(text(&x["name"])) == c.strip_prefix('$')
                }) {
                    mentions.insert(c.clone(), Mention::from(x));
                }
            }
        }
        Self {
            plan,
            mentions,
            native: single && data["settings"]["mention"] != false,
        }
    }
    fn append(&self, draft: &str) -> String {
        self.plan.append_with(draft, |s| {
            self.mentions.get(s).is_some_and(|m| m.present(draft))
        })
    }
}
fn insert(
    ui: &Ui,
    target: &Snapshot,
    caller: HWND,
    instructions: &Instructions,
) -> Result<&'static str> {
    let w = follow::handle(target.key);
    wait_released(caller)?;
    ensure!(follow::valid(target.key), "原对话已关闭或最小化");
    unsafe {
        SetForegroundWindow(w);
    }
    for _ in 0..12 {
        if unsafe { GetForegroundWindow() } == w {
            break;
        }
        sleep(Duration::from_millis(16))
    }
    foreground(w)?;
    ensure!(
        snapshot(ui, target.key)?.stamp == target.stamp,
        "对话已切换，请重新选择"
    );
    unsafe {
        if !target.edit.CurrentHasKeyboardFocus()?.as_bool() {
            foreground(w)?;
            target.edit.SetFocus()?;
        }
    }
    for _ in 0..12 {
        if focused(ui, target).is_ok() {
            break;
        }
        sleep(Duration::from_millis(20))
    }
    focused(ui, target)?;
    let before = read_text(target).context("无法核对草稿，未插入")?;
    let draft = visible_text(&before);
    let native = if instructions.native {
        instructions.mentions.values().next()
    } else {
        None
    };
    let mut payload = instructions.append(draft);
    if payload.is_empty() {
        return Ok("exists");
    }
    if native.is_some() {
        payload.truncate(payload.trim_end().len())
    }
    let inputs = typing(&payload)?;
    focused(ui, target)?;
    end_of_draft(w)?;
    sleep(Duration::from_millis(55));
    same(ui, target)?;
    collapsed(target)?;
    ensure!(read_text(target)? == before, "草稿正在变化，未插入");
    focused(ui, target)?;
    let sent = send(w, &inputs)?;
    ensure!(sent != 0, "Windows 未接受输入，检查程序权限是否一致");
    // From the first typed character onwards, no automatic retries or copied
    // duplicate commands. Even partial input must be checked by the user.
    if sent != inputs.len() {
        return Ok("attempted");
    }
    Ok(match native {
        Some(m) => recognize(ui, target, m, &before, &payload),
        None => confirmed(ui, target, &before, &payload),
    }
    .unwrap_or("attempted"))
}
pub fn route(
    app: &AppHandle,
    win: &tauri::WebviewWindow,
    db: &Connection,
    a: &Value,
) -> Result<Value> {
    let _lock = ROUTING
        .try_lock()
        .map_err(|_| anyhow::anyhow!("请等待上一次插入完成"))?;
    let quick = win.label() == "quick";
    let caller = win.hwnd()?.0;
    foreground(caller)?;
    let id = text(&a["id"]);
    let bundle = text(&a["bundle"]);
    let data = inventory(db, false)?;
    let result = (|| -> Result<Value> {
        let stamp = text(&a["stamp"]);
        ensure!(stamp.len() == 64, "请先确认当前对话");
        let rev = text(&a["rev"]);
        ensure!(follow::revision(quick) == rev, "目标已变化，请重新选择");
        let pin = follow::origin(quick);
        ensure!(pin != follow::COPY_ONLY, "请从聊天窗口唤起快捷面板");
        let (_com, ui) = automation()?;
        let window = text(&a["window"]);
        let candidate = follow::windows()
            .into_iter()
            .find(|k| (pin == 0 || *k == pin) && hash(&k.to_le_bytes()) == window)
            .context("目标窗口已关闭或最小化")?;
        let (_, list) = candidate_list(&ui, candidate);
        let target = list
            .iter()
            .find(|v| v.stamp == stamp)
            .context("原对话已切换或关闭，未插入")?;
        ensure!(follow::revision(quick) == rev, "目标已变化，请重新选择");
        let plan = bundles::for_host(&data, id, bundle, target.host)?;
        ensure!(
            text(&a["command"]) == plan.append(""),
            "指令或目标应用已变化，请刷新后重试"
        );
        let instructions =
            Instructions::prepare(&data, plan, bundle.is_empty() && target.host == "Codex");
        let status = insert(&ui, target, caller, &instructions)?;
        Ok(json!({"status":status,"title":target.title}))
    })()
    .unwrap_or_else(|e| json!({"status":"fallback","reason":e.to_string(),"copied":false}));
    if quick {
        let _ = app.emit_to("main", "routed", result.clone());
        if !DOCKED.load(Ordering::SeqCst)
            && result["status"] != "fallback"
            && follow::revision(true) == text(&a["rev"])
        {
            if let Ok(h) = win.hwnd() {
                hide_panel(h.0)
            }
        }
    }
    Ok(result)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn same_window_navigation_is_edge_triggered() {
        let mut seen = Observed::default();
        assert!(seen.changed(1, Some("a".into())));
        assert!(!seen.changed(1, Some("a".into())));
        assert!(seen.changed(1, Some("b".into())));
        assert!(seen.changed(1, None));
        assert!(!seen.changed(1, None));
        assert!(seen.changed(1, Some("b".into())));
        assert!(seen.changed(2, Some("b".into())));
        assert!(seen.changed(1, Some("a".into())));
    }
    #[test]
    fn targets_are_specific_to_panel_window_and_document() {
        let s = signature(1, &[3], &[6], &[9], "同一标题");
        assert_ne!(s, signature(2, &[3], &[6], &[9], "同一标题"));
        assert_ne!(s, signature(1, &[3], &[4], &[9], "同一标题"));
        assert_ne!(s, signature(1, &[3], &[6], &[10], "同一标题"));
        assert_ne!(s, signature(1, &[3], &[6], &[9], "新对话"));
        assert_eq!(display("ChatGPT"), "新对话");
    }
    #[test]
    fn guards() {
        assert!(local_page("Antigravity", "http://127.0.0.1:9521/c/a"));
        assert!(!local_page("Antigravity", "https://example.org/"));
        assert!(local_page("DeepSeek", "dsh-app://app/"));
        assert!(editor_matches("Antigravity", "cursor-text", "消息输入框"));
        assert!(!editor_matches("DeepSeek", "x_searchInput", "搜索会话名称"));
        assert!(editor_matches("DeepSeek", "x_input", "发消息或创建任务"));
        assert!(editor_matches(
            "DeepSeek",
            "x_input",
            "描述你想要构建的内容, / 调用指令"
        ));
        assert!(composer_label(
            "ProseMirror ProseMirror-focused",
            "和 Codex 一起工作"
        ));
        assert!(composer_label("ProseMirror", "随心输入"));
        assert!(!composer_label("ProseMirror", "搜索与筛选"));
        assert!(!composer_label("prompt-textarea", "terminal search"));
        assert!(!composer_label("input", "Name"));
        assert_eq!(command("field-notes").unwrap(), "$field-notes ");
        for v in ["$broken", "a\nb", "test\r", "a\tb", "x y"] {
            assert!(command(v).is_err())
        }
    }
    #[test]
    fn unicode_only_no_send() {
        for v in ["", "$test\n", "a\rb", "a\tb", "bad\u{2028}line", "\0"] {
            assert!(typing(v).is_err())
        }
        let txt = "$doc 整理📝 ";
        let keys = typing(txt).unwrap();
        assert_eq!(keys.len(), txt.encode_utf16().count() * 2);
        for (pair, unit) in keys.as_chunks::<2>().0.iter().zip(txt.encode_utf16()) {
            for (k, flags) in pair
                .iter()
                .zip([KEYEVENTF_UNICODE, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP])
            {
                let key = unsafe { k.Anonymous.ki };
                assert_eq!(key.wVk, 0);
                assert_eq!(key.wScan, unit);
                assert_eq!(key.dwFlags, flags);
            }
        }
    }
    #[test]
    fn matches_native_chips_and_plain_text() {
        let m = Mention::from(
            &json!({"name":"field-notes","display":{"title":"Field Notes","desc":"Log entries"}}),
        );
        assert!(m.agrees("Field Notes Log entries 内置"));
        assert!(!m.agrees("Field Notes Pro Log entries"));
        assert!(!m.agrees("Other skill"));
        assert!(!m.present("Field Notes 中文"));
        assert!(m.present("abc \u{fffc}\nField Notes 已有"));
        assert!(!m.present("abc \u{fffc}\nField Notes2 已有"));
        assert!(plain_matches("任务", " $pdf ", "任务 $pdf\u{a0}"));
        assert!(!plain_matches("任务", " $pdf ", "$pdf "));
    }
    #[test]
    fn mixed_rich_and_plain_skills() {
        let data =
            json!({"list":[{"name":"pdf"},{"name":"field-notes"}],"settings":{"mention":false}});
        let instructions = Instructions::prepare(
            &data,
            bundles::Plan {
                commands: vec!["$pdf".into(), "$field-notes".into()],
                task: "检查".into(),
            },
            false,
        );
        assert_eq!(
            instructions.append("\u{fffc}\nPDF 已有"),
            " $field-notes 检查 "
        );
        assert_eq!(instructions.append("\u{fffc}\nPDF $field-notes 检查 "), "");
        assert!(!instructions.mentions["$pdf"].agrees("PDF Pro"));
    }
    #[test]
    #[ignore = "read-only local Codex window diagnostic"]
    fn integration_readonly() -> Result<()> {
        let started = std::time::Instant::now();
        let (_com, ui) = automation()?;
        let (visible, list) = candidate_list(&ui, 0);
        println!(
            "visible {visible} ready {} probe {:?}",
            list.len(),
            started.elapsed()
        );
        for key in follow::windows() {
            let check = snapshot(&ui, key);
            if let Err(e) = &check {
                println!("not ready: {e:#}")
            }
            if let Some(old) = list.iter().find(|x| x.key == key) {
                assert_eq!(old.stamp, check?.stamp)
            }
        }
        Ok(())
    }
}
