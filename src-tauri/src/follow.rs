//! Remember only the identity of the last foreground Codex window.
//! The event hook never touches text, the clipboard or keystrokes.
use super::*;
use std::sync::atomic::AtomicU64;
use windows_sys::Win32::{
    Foundation::{CloseHandle, HWND, RECT},
    Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED},
    System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION,
    },
    UI::{
        Accessibility::{SetWinEventHook, HWINEVENTHOOK},
        WindowsAndMessaging::*,
    },
};
static NOTIFY: std::sync::OnceLock<AppHandle> = std::sync::OnceLock::new();
static LAST: AtomicU64 = AtomicU64::new(0);
static REV: AtomicU64 = AtomicU64::new(0);
static LAUNCH: AtomicU64 = AtomicU64::new(0);
static ORIGIN: AtomicU64 = AtomicU64::new(0);
pub const COPY_ONLY: u64 = u64::MAX;
pub fn recognized_app(path: &str) -> bool {
    let lower = path.to_lowercase();
    (lower.contains("\\windowsapps\\openai.codex_")
        && (lower.ends_with("\\app\\chatgpt.exe") || lower.ends_with("\\app\\codex.exe")))
        || lower.ends_with("\\codex\\codex.exe")
}
/// HWND values are 32-bit even for 64-bit Windows processes. Include PID for reuse.
pub fn identity(w: HWND) -> Option<u64> {
    unsafe {
        if w.is_null()
            || IsWindowVisible(w) == 0
            || IsIconic(w) != 0
            || !GetWindow(w, GW_OWNER).is_null()
        {
            return None;
        }
        let mut cls = [0u16; 64];
        let n = GetClassNameW(w, cls.as_mut_ptr(), 64);
        if n <= 0 || !String::from_utf16_lossy(&cls[..n as usize]).starts_with("Chrome_WidgetWin_")
        {
            return None;
        }
        let mut pid = 0;
        GetWindowThreadProcessId(w, &mut pid);
        let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if p.is_null() {
            return None;
        }
        let mut path = [0u16; 4096];
        let mut len = path.len() as u32;
        let ok = QueryFullProcessImageNameW(p, 0, path.as_mut_ptr(), &mut len);
        CloseHandle(p);
        if ok == 0 || !recognized_app(&String::from_utf16_lossy(&path[..len as usize])) {
            return None;
        }
        let mut cloaked = 0u32;
        let _ = DwmGetWindowAttribute(
            w,
            DWMWA_CLOAKED as u32,
            (&mut cloaked as *mut u32).cast(),
            4,
        );
        (cloaked == 0).then_some((u64::from(pid) << 32) | u64::from(w as usize as u32))
    }
}
pub fn handle(key: u64) -> HWND {
    key as u32 as usize as HWND
}
pub fn valid(key: u64) -> bool {
    key != 0 && key != COPY_ONLY && identity(handle(key)) == Some(key)
}
fn remember(w: HWND) {
    if let Some(key) = identity(w) {
        LAST.store(key, Ordering::SeqCst);
        REV.fetch_add(1, Ordering::SeqCst);
        if DOCKED.load(Ordering::SeqCst) {
            if let Some(app) = NOTIFY.get() {
                let _ = app.emit_to("quick", "following", ());
            }
        }
    }
}
unsafe extern "system" fn activated(
    _: HWINEVENTHOOK,
    _: u32,
    w: HWND,
    _: i32,
    _: i32,
    _: u32,
    _: u32,
) {
    remember(w)
}
pub fn start(app: &AppHandle) {
    let _ = NOTIFY.set(app.clone());
    unsafe {
        remember(GetForegroundWindow());
        // Registered on Tauri's message-loop thread for the lifetime of the process.
        SetWinEventHook(
            EVENT_SYSTEM_FOREGROUND,
            EVENT_SYSTEM_FOREGROUND,
            std::ptr::null_mut(),
            Some(activated),
            0,
            0,
            WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
        );
    }
}
unsafe extern "system" fn collect(w: HWND, l: isize) -> i32 {
    if let Some(id) = identity(w) {
        (*(l as *mut Vec<u64>)).push(id);
    }
    1
}
pub fn windows() -> Vec<u64> {
    let mut out = Vec::<u64>::new();
    unsafe {
        EnumWindows(Some(collect), (&mut out as *mut Vec<u64>) as isize);
    }
    out
}
pub fn last() -> u64 {
    LAST.load(Ordering::SeqCst)
}
pub fn open(origin: u64) {
    ORIGIN.store(origin, Ordering::SeqCst);
    LAUNCH.fetch_add(1, Ordering::SeqCst);
}
pub fn origin(quick: bool) -> u64 {
    if quick {
        ORIGIN.load(Ordering::SeqCst)
    } else {
        0
    }
}
pub fn dock(on: bool) {
    let previous = origin(true);
    if on && valid(previous) {
        LAST.store(previous, Ordering::SeqCst);
    }
    open(if on { 0 } else { last() });
    DOCKED.store(on, Ordering::SeqCst);
}
pub fn revision(quick: bool) -> String {
    if quick && DOCKED.load(Ordering::SeqCst) {
        format!(
            "d{}/{}",
            LAUNCH.load(Ordering::SeqCst),
            REV.load(Ordering::SeqCst)
        )
    } else if quick {
        format!("q{}", LAUNCH.load(Ordering::SeqCst))
    } else {
        format!("m{}", REV.load(Ordering::SeqCst))
    }
}
// A closed, minimized or changed target is not permission to use a different one.
pub fn select(keys: &[u64], pinned: u64, last: u64, visible: usize) -> Option<u64> {
    if pinned != 0 {
        return keys.contains(&pinned).then_some(pinned);
    }
    if last != 0 {
        return keys.contains(&last).then_some(last);
    }
    match keys {
        [key] if visible == 1 => Some(*key),
        _ => None,
    }
}
pub fn position(w: &tauri::WebviewWindow, key: u64) -> Result<()> {
    let docked = DOCKED.load(Ordering::SeqCst);
    let (cw, ch) = if docked {
        (410., 552.)
    } else {
        (QUICK_WIDTH, QUICK_HEIGHT)
    };
    w.set_size(tauri::LogicalSize::new(cw, ch))?;
    if !valid(key) {
        w.center()?;
        return Ok(());
    }
    let mut r = RECT::default();
    ensure!(
        unsafe { GetWindowRect(handle(key), &mut r) } != 0,
        "窗口位置不可用"
    );
    let x = (r.left + r.right) / 2;
    let y = (r.top + r.bottom) / 2;
    let Some(mon) = w.monitor_from_point(x.into(), y.into())? else {
        w.center()?;
        return Ok(());
    };
    let bounds = mon.work_area();
    let scale = mon.scale_factor();
    let width = (cw * scale).round() as i32;
    let height = (ch * scale).round() as i32;
    let x = if docked {
        bounds.position.x + bounds.size.width as i32 - width / 2 - (20. * scale) as i32
    } else {
        x
    };
    let within = |mid: i32, size: i32, start: i32, span: u32| {
        (mid - size / 2).clamp(start, start + (span as i32 - size).max(0))
    };
    w.set_position(tauri::PhysicalPosition::new(
        within(x, width, bounds.position.x, bounds.size.width),
        within(y, height, bounds.position.y, bounds.size.height),
    ))?;
    Ok(())
}
#[test]
fn focus_and_multitasking() {
    assert_eq!(select(&[2, 1], 0, 1, 2), Some(1));
    assert_eq!(select(&[2, 1], 2, 1, 2), Some(2));
    assert_eq!(select(&[2, 1], 0, 0, 2), None);
    assert_eq!(select(&[2], 0, 0, 2), None);
    assert_eq!(select(&[2], 0, 0, 1), Some(2));
    assert_eq!(select(&[2], 0, 1, 1), None);
    assert_eq!(select(&[2], 1, 2, 1), None);
    assert_eq!(select(&[2], COPY_ONLY, 2, 1), None);
    assert!(recognized_app(
        r"C:\Program Files\WindowsApps\OpenAI.Codex_1.0_x64__xxx\app\ChatGPT.exe"
    ));
    assert!(!recognized_app(r"C:\ChatGPT.exe"));
}
