//! User-initiated insertion into a verified local Codex conversation.
//! No session files are written. A recent timestamp is never a routing signal.
use super::*;
use std::thread::sleep;
use windows::Win32::{
    Foundation::HWND as UiHwnd,
    System::{
        Com::{
            CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER,
            COINIT_MULTITHREADED,
        },
        Variant::VARIANT,
    },
    UI::Accessibility::*,
};
use windows_sys::Win32::{
    Foundation::{CloseHandle, HWND},
    System::{
        DataExchange::GetClipboardSequenceNumber,
        Threading::{OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION},
    },
    UI::WindowsAndMessaging::{
        EnumWindows, GetClassNameW, GetWindow, GetWindowThreadProcessId, IsIconic, IsWindowVisible,
        GW_OWNER,
    },
};
static ROUTING: Mutex<()> = Mutex::new(());
fn recognized_app(path: &str) -> bool {
    let lower = path.to_lowercase();
    (lower.contains("\\windowsapps\\openai.codex_")
        && (lower.ends_with("\\app\\chatgpt.exe") || lower.ends_with("\\app\\codex.exe")))
        || lower.ends_with("\\codex\\codex.exe")
}
fn client(w: HWND) -> bool {
    unsafe {
        if w.is_null()
            || IsWindowVisible(w) == 0
            || IsIconic(w) != 0
            || !GetWindow(w, GW_OWNER).is_null()
        {
            return false;
        }
        let mut cls = [0u16; 100];
        let n = GetClassNameW(w, cls.as_mut_ptr(), 100);
        if n <= 0 || !String::from_utf16_lossy(&cls[..n as usize]).starts_with("Chrome_WidgetWin_")
        {
            return false;
        }
        let mut pid = 0;
        GetWindowThreadProcessId(w, &mut pid);
        let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if p.is_null() {
            return false;
        }
        let mut path = [0u16; 4096];
        let mut size = path.len() as u32;
        let ok = QueryFullProcessImageNameW(p, 0, path.as_mut_ptr(), &mut size);
        CloseHandle(p);
        ok != 0 && recognized_app(&String::from_utf16_lossy(&path[..size as usize]))
    }
}
unsafe extern "system" fn collect(w: HWND, l: isize) -> i32 {
    if client(w) {
        (*(l as *mut Vec<isize>)).push(w as isize)
    }
    1
}
fn candidates() -> Vec<isize> {
    let mut handles: Vec<isize> = vec![];
    unsafe {
        EnumWindows(Some(collect), &mut handles as *mut Vec<isize> as isize);
    }
    handles
}
fn choose(list: &[isize], pinned: Option<isize>) -> Result<isize> {
    if let Some(w) = pinned {
        ensure!(list.contains(&w), "原 Codex 窗口已关闭或不可用");
        return Ok(w);
    }
    match list {
        [w] => Ok(*w),
        [] => bail!("请先打开 Codex 对话，并保持窗口未最小化"),
        _ => bail!("有多个窗口，请在目标 Codex 对话里按 Alt + S 选择技能"),
    }
}
fn id_of(data: &str) -> Option<String> {
    let s = data.trim().to_lowercase().replace('\\', "/");
    let path = s.contains("/.codex/sessions/") && s.ends_with(".jsonl");
    if !(path
        || s.starts_with("codex://")
        || s.starts_with("chatgpt://")
        || s.starts_with("https://chatgpt.com/"))
        || s.contains(['\n', '\r'])
    {
        return None;
    }
    let body = if path {
        s.strip_suffix(".jsonl")?
    } else {
        s.split(['?', '#']).next()?.trim_end_matches('/')
    };
    let part = body.get(body.len().checked_sub(36)?..)?;
    if !body[..body.len() - 36].ends_with(if path { '-' } else { '/' }) {
        return None;
    }
    part.bytes()
        .enumerate()
        .all(|(i, b)| {
            if matches!(i, 8 | 13 | 18 | 23) {
                b == b'-'
            } else {
                b.is_ascii_hexdigit()
            }
        })
        .then(|| part.to_string())
}
fn title(id: &str) -> Result<String> {
    // Only read the matching title. Never use the most recent thread as a fallback.
    let folder = home().join(".codex");
    let mut dbs: Vec<_> = fs::read_dir(folder)?
        .flatten()
        .filter_map(|e| {
            let name = leaf(&e.path());
            let version = name
                .strip_prefix("state_")?
                .strip_suffix(".sqlite")?
                .parse::<u32>()
                .ok()?;
            Some((version, e.path()))
        })
        .collect();
    dbs.sort();
    for (_, file) in dbs.into_iter().rev() {
        if let Ok(c) = Connection::open_with_flags(file, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
        {
            let _ = c.busy_timeout(Duration::from_millis(160));
            if let Ok(t) = c.query_row(
                "select title from threads where id=?1 and archived=0",
                [id],
                |r| r.get::<_, String>(0),
            ) {
                return Ok(t.chars().take(50).collect());
            }
        }
    }
    bail!("无法确认本地对话，请切到已保存的 Codex 聊天")
}
fn foreground(w: HWND) -> Result<()> {
    ensure!(
        unsafe { GetForegroundWindow() } == w && client(w),
        "窗口已切换，已中止插入"
    );
    Ok(())
}
fn chord(w: HWND, keys: &[u16]) -> Result<()> {
    foreground(w)?;
    ensure!(!keys.contains(&VK_RETURN), "不能提交消息");
    unsafe {
        for key in [VK_CONTROL, VK_SHIFT, VK_MENU, VK_LWIN, VK_RWIN] {
            ensure!(GetAsyncKeyState(key as i32) >= 0, "请松开修饰键后重试")
        }
        let mut input: Vec<INPUT> = vec![];
        for (i, k) in keys.iter().chain(keys.iter().rev()).enumerate() {
            let mut e: INPUT = std::mem::zeroed();
            e.r#type = INPUT_KEYBOARD;
            e.Anonymous.ki.wVk = *k;
            if i >= keys.len() {
                e.Anonymous.ki.dwFlags = KEYEVENTF_KEYUP
            }
            if *k == VK_END {
                e.Anonymous.ki.dwFlags |= KEYEVENTF_EXTENDEDKEY
            }
            input.push(e);
        }
        ensure!(
            SendInput(
                input.len() as u32,
                input.as_ptr(),
                std::mem::size_of::<INPUT>() as i32
            ) == input.len() as u32,
            "Windows 未接受快捷键"
        )
    }
    Ok(())
}
fn identify(w: HWND) -> Result<(String, Vec<u16>)> {
    for keys in [
        vec![VK_CONTROL, VK_MENU, VK_L],
        vec![VK_CONTROL, VK_MENU, VK_SHIFT, VK_C],
    ] {
        if let Some(id) = read_link(w, &keys)? {
            if title(&id).is_ok() {
                return Ok((id, keys));
            }
        }
    }
    bail!("未识别到当前 Codex 对话，请检查复制聊天链接或对话路径快捷键")
}
fn read_link(w: HWND, keys: &[u16]) -> Result<Option<String>> {
    let seq = unsafe { GetClipboardSequenceNumber() };
    chord(w, keys)?;
    for _ in 0..24 {
        sleep(Duration::from_millis(30));
        foreground(w)?;
        if unsafe { GetClipboardSequenceNumber() } != seq {
            if let Ok(data) = arboard::Clipboard::new()?.get_text() {
                if let Some(id) = id_of(&data) {
                    return Ok(Some(id));
                }
            }
        }
    }
    Ok(None)
}
fn composer_label(label: &str) -> bool {
    let label = label.to_lowercase();
    ![
        "search",
        "find in",
        "terminal",
        "address bar",
        "搜索",
        "查找",
        "终端",
        "地址栏",
        "密码",
        "password",
        "filter",
    ]
    .iter()
    .any(|x| label.contains(x))
        && [
            "prosemirror",
            "composer",
            "prompt-textarea",
            "ask codex",
            "ask a question",
            "describe a task",
            "describe what",
            "send a message",
            "message input",
            "ask a follow-up",
            "ask anything",
            "ask a follow",
            "message codex",
            "message chatgpt",
            "chat input",
            "type a message",
            "向 codex",
            "询问 codex",
            "给 codex",
            "输入消息",
            "发送消息",
            "有任何问题",
            "后续问题",
            "继续提问",
            "询问任何",
            "输入提示",
            "输入你的问题",
            "描述任务",
            "描述一项任务",
            "描述您",
            "描述你",
            "询问后续问题",
            "你想做什么",
            "想做什么",
            "向 chatgpt 发送消息",
            "输入任务",
            "给 chatgpt",
            "向 chatgpt",
            "询问后续",
            "提出后续",
            "有什么可以",
        ]
        .iter()
        .any(|x| label.contains(x))
}
fn editor(ui: &IUIAutomation, w: HWND) -> Result<IUIAutomationElement> {
    unsafe {
        let root = ui.ElementFromHandle(UiHwnd(w))?;
        let cond = ui.CreatePropertyCondition(
            UIA_ControlTypePropertyId,
            &VARIANT::from(UIA_EditControlTypeId.0),
        )?;
        let items = root.FindAll(TreeScope_Descendants, &cond)?;
        let mut candidates = vec![];
        for i in 0..items.Length()?.min(60) {
            let Ok(e) = items.GetElement(i) else { continue };
            if !e.CurrentIsEnabled()?.as_bool()
                || e.CurrentIsPassword()?.as_bool()
                || e.CurrentIsOffscreen()?.as_bool()
                || !e.CurrentIsKeyboardFocusable()?.as_bool()
            {
                continue;
            }
            let label = format!(
                "{} {} {} {}",
                e.CurrentClassName().unwrap_or_default(),
                e.CurrentAutomationId().unwrap_or_default(),
                e.CurrentName().unwrap_or_default(),
                e.CurrentHelpText().unwrap_or_default()
            );
            if !composer_label(&label) {
                continue;
            }
            if e.CurrentHasKeyboardFocus()?.as_bool() {
                return Ok(e);
            }
            candidates.push(e);
        }
        ensure!(
            candidates.len() == 1,
            "无法唯一识别聊天输入框，请点击对话输入框后再试"
        );
        let edit = candidates.remove(0);
        foreground(w)?;
        edit.SetFocus()?;
        sleep(Duration::from_millis(110));
        Ok(edit)
    }
}
fn focused(ui: &IUIAutomation, e: &IUIAutomationElement, w: HWND) -> Result<()> {
    foreground(w)?;
    unsafe {
        ensure!(
            e.CurrentHasKeyboardFocus()?.as_bool()
                && ui.CompareElements(e, &ui.GetFocusedElement()?)?.as_bool(),
            "输入焦点已变化，已停止"
        )
    }
    Ok(())
}
fn read_text(e: &IUIAutomationElement) -> Option<String> {
    unsafe {
        if let Ok(pattern) = e.GetCurrentPatternAs::<IUIAutomationTextPattern>(UIA_TextPatternId) {
            if let Ok(t) = pattern.DocumentRange().and_then(|x| x.GetText(100_000)) {
                return Some(t.to_string());
            }
        }
        e.GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId)
            .ok()?
            .CurrentValue()
            .ok()
            .map(|t| t.to_string())
    }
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
fn same_thread(expected: &str, next: Option<String>) -> Result<()> {
    ensure!(next.as_deref() == Some(expected), "对话已变化或无法复核");
    Ok(())
}
struct Com;
impl Drop for Com {
    fn drop(&mut self) {
        unsafe { CoUninitialize() }
    }
}
fn insert(w: HWND, plan: &bundles::Plan) -> Result<Value> {
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED).ok()?;
    }
    let _guard = Com;
    let ui: IUIAutomation =
        unsafe { CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER)? };
    ensure!(client(w), "Codex 窗口不可用");
    unsafe {
        SetForegroundWindow(w);
    }
    sleep(Duration::from_millis(185));
    foreground(w)?;
    let (id, keys) = identify(w)?;
    let name = title(&id)?;
    let edit = editor(&ui, w)?;
    focused(&ui, &edit, w)?;
    same_thread(&id, read_link(w, &keys)?)?;
    focused(&ui, &edit, w)?;
    let before = read_text(&edit);
    let existing = before
        .as_deref()
        .context("无法读取输入框状态，为保留原草稿已停止")?;
    ensure!(
        existing.encode_utf16().count() < 100_000,
        "草稿过长，无法可靠核对"
    );
    let payload = plan.append(existing);
    if payload.is_empty() {
        let _ = arboard::Clipboard::new().and_then(|mut c| c.set_text(plan.append("")));
        return Ok(json!({"title":name,"status":"exists"}));
    }
    // Collapse any existing selection at the end of the draft.
    chord(w, &[VK_CONTROL, VK_END])?;
    sleep(Duration::from_millis(55));
    focused(&ui, &edit, w)?;
    if let Ok(pattern) =
        unsafe { edit.GetCurrentPatternAs::<IUIAutomationTextPattern>(UIA_TextPatternId) }
    {
        if let Ok(sel) = unsafe { pattern.GetSelection() } {
            for i in 0..unsafe { sel.Length()? } {
                ensure!(
                    unsafe { sel.GetElement(i)?.GetText(1)? }.is_empty(),
                    "有选中的草稿文字，已停止"
                )
            }
        }
    }
    if let Some(original) = before.as_ref() {
        ensure!(
            read_text(&edit).as_ref() == Some(original),
            "草稿正在变化，已停止插入"
        )
    }
    arboard::Clipboard::new()?.set_text(payload.clone())?;
    let seq = unsafe { GetClipboardSequenceNumber() };
    focused(&ui, &edit, w)?;
    ensure!(
        unsafe { GetClipboardSequenceNumber() } == seq
            && arboard::Clipboard::new()?.get_text()? == payload,
        "剪贴板已变化"
    );
    chord(w, &[VK_CONTROL, VK_V])?;
    // Never re-paste if an accessibility provider does not expose the updated text.
    for _ in 0..5 {
        sleep(Duration::from_millis(65));
        if unsafe { GetForegroundWindow() } != w {
            break;
        }
        if let Some(v) = read_text(&edit) {
            if plan.append(&v).is_empty()
                && v != existing
                && (existing.trim().is_empty() || v.contains(existing.trim()))
            {
                return Ok(json!({"title":name,"status":"inserted"}));
            }
        }
    }
    Ok(json!({"title":name,"status":"attempted"}))
}
pub fn is_codex_target(w: isize) -> bool {
    client(w as HWND)
}
pub fn route(
    app: &AppHandle,
    db: &Connection,
    id: &str,
    bundle: &str,
    quick: bool,
) -> Result<Value> {
    let _lock = ROUTING
        .try_lock()
        .map_err(|_| anyhow::anyhow!("请等待上一次插入完成"))?;
    let data = inventory(db, false)?;
    let plan = bundles::resolve(&data, id, bundle)?;
    let cmd = plan.append("");
    let pinned = if quick {
        Some(TARGET.swap(0, Ordering::SeqCst))
    } else {
        None
    };
    let result = (|| -> Result<Value> {
        let w = choose(&candidates(), pinned)?;
        if quick {
            if let Some(win) = app.get_webview_window("quick") {
                win.hide()?
            }
        }
        insert(w as HWND, &plan)
    })();
    let result = match result {
        Ok(v) => v,
        Err(e) => {
            let copied = arboard::Clipboard::new()
                .and_then(|mut c| c.set_text(cmd))
                .is_ok();
            json!({"status":"fallback","reason":e.to_string(),"copied":copied})
        }
    };
    if quick {
        if let Some(win) = app.get_webview_window("quick") {
            let _ = win.hide();
        }
        let _ = app.emit_to("main", "routed", result.clone());
    }
    if result["status"] == "fallback" {
        show(app)
    }
    Ok(result)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn verified_targets() {
        assert!(choose(&[1, 2], None).is_err());
        assert!(choose(&[], None).is_err());
        assert!(choose(&[1], Some(2)).is_err());
        assert_eq!(choose(&[1, 2], Some(2)).unwrap(), 2);
        assert!(recognized_app(
            r"C:\Program Files\WindowsApps\OpenAI.Codex_1.0_x64__xxx\app\ChatGPT.exe"
        ));
        assert!(!recognized_app(r"C:\ChatGPT.exe"));
    }
    #[test]
    fn links() {
        let id = "12345678-1234-abcd-9123-123456789abc";
        for link in [
            format!("codex://threads/{id}"),
            format!("chatgpt://codex/{id}?x=y"),
            format!(r"C:\Users\test\.codex\sessions\2026\rollout-2026-{id}.jsonl"),
        ] {
            assert_eq!(id_of(&link).as_deref(), Some(id))
        }
        assert!(id_of(&format!("https://example.com/{id}")).is_none());
        assert!(id_of("codex://threads/no-id").is_none());
        assert!(same_thread(id, None).is_err());
        assert!(same_thread(id, Some("other".into())).is_err());
        assert!(same_thread(id, Some(id.to_string())).is_ok());
    }
    #[test]
    fn guards() {
        assert!(composer_label("ProseMirror"));
        assert!(composer_label("Ask Codex"));
        assert!(!composer_label("terminal search"));
        assert!(!composer_label("search prompt-textarea"));
        assert_eq!(command("field-notes").unwrap(), "$field-notes ");
        assert!(command("a\nb").is_err());
        assert!(command("test\r").is_err());
    }
}

#[cfg(test)]
#[test]
#[ignore = "read-only diagnostic against local Codex app"]
fn integration_readonly() -> Result<()> {
    // Diagnostics only: never focus a window, send keys, read drafts, or modify clipboard.
    let visible = candidates().len();
    let path = home().join(".codex/state_5.sqlite");
    if !path.is_file() {
        return Ok(());
    }
    let c = Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let mut stmt = c.prepare("select id,rollout_path from threads where archived=0 limit 10")?;
    let mut count = 0;
    for row in stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))? {
        let (id, p) = row?;
        if id_of(&p).as_deref() == Some(id.as_str()) && title(&id).is_ok() {
            count += 1
        }
    }
    println!(
        "visible Codex windows: {visible}, matching local conversation paths in sample: {count}"
    );
    Ok(())
}
