//! Le bureau : barre de Windows, place réservée, thème, démarrage, alimentation, touches.
use super::{wide, windows::{class, exe_of}};
use crate::core::time::{Day, Now};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::System::{Power::*, Registry::*, SystemInformation::GetLocalTime, Threading::*, Time};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

pub fn now() -> Now {
    let t = unsafe { GetLocalTime() };
    Now { day: Day { y: t.wYear as i32, m: t.wMonth as u32, d: t.wDay as u32 }, min: t.wHour as u32 * 60 + t.wMinute as u32, sec: t.wSecond as u32 }
}

/// Secondes Unix → jour et minute d'ici (heure d'été de la date comprise).
pub fn local(unix: i64) -> (Day, u32) {
    let n = (unix + 11_644_473_600) as u64 * 10_000_000;
    let (mut u, mut l) = (SYSTEMTIME::default(), SYSTEMTIME::default());
    unsafe { let _ = Time::FileTimeToSystemTime(&FILETIME { dwLowDateTime: n as u32, dwHighDateTime: (n >> 32) as u32 }, &mut u); let _ = Time::SystemTimeToTzSpecificLocalTime(None, &u, &mut l); }
    (Day { y: l.wYear as i32, m: l.wMonth as u32, d: l.wDay as u32 }, l.wHour as u32 * 60 + l.wMinute as u32)
}

/// Barres d'Explorer (la principale d'abord). D'autres programmes créent des fenêtres du même nom : on vérifie.
fn bars() -> Vec<HWND> {
    let mut o = vec![];
    for c in [w!("Shell_TrayWnd"), w!("Shell_SecondaryTrayWnd")] {
        let mut h = HWND::default();
        while let Ok(n) = unsafe { FindWindowExW(None, Some(h), c, None) } {
            h = n;
            let mut pid = 0;
            unsafe { GetWindowThreadProcessId(h, Some(&mut pid)); }
            if exe_of(pid).to_lowercase().ends_with("\\explorer.exe") { o.push(h); }
        }
    }
    o
}
fn data(h: HWND) -> APPBARDATA { APPBARDATA { cbSize: size_of::<APPBARDATA>() as u32, hWnd: h, ..Default::default() } }
/// 1 : masquage automatique, 0 : toujours visible.
pub fn taskbar_state() -> u32 { ask(ABM_GETSTATE, &mut data(HWND::default())) as u32 }
fn ask(m: u32, d: &mut APPBARDATA) -> usize { super::tray::aside(|| unsafe { SHAppBarMessage(m, d) }) }
fn set_state(v: u32) { if let Some(h) = bars().first() { let mut d = data(*h); d.lParam = LPARAM(v as isize); ask(ABM_SETSTATE, &mut d); } }
/// Cache la barre de Windows. En masquage automatique, elle ne garde pas de place en bas de l'écran.
pub fn hide_taskbar() { set_state(ABS_AUTOHIDE); hide_again(); }
/// Explorer la remontre parfois (notification, redémarrage).
pub fn hide_again() { for h in bars() { glass(h, true); unsafe { if IsWindowVisible(h).as_bool() { let _ = ShowWindow(h, SW_HIDE); } } } }
pub fn show_taskbar(state: u32) { for h in bars() { glass(h, false); unsafe { let _ = ShowWindow(h, SW_SHOWNA); } } set_state(state); }
/// Transparente en plus d'être cachée : Explorer la remontre un instant à chaque changement de place, et elle clignotait.
fn glass(h: HWND, on: bool) {
    unsafe {
        let ex = GetWindowLongW(h, GWL_EXSTYLE);
        if (ex & WS_EX_LAYERED.0 as i32 != 0) == on { return; }
        if on { SetWindowLongW(h, GWL_EXSTYLE, ex | WS_EX_LAYERED.0 as i32); let _ = SetLayeredWindowAttributes(h, COLORREF(0), 0, LWA_ALPHA); }
        else { let _ = SetLayeredWindowAttributes(h, COLORREF(0), 255, LWA_ALPHA); SetWindowLongW(h, GWL_EXSTYLE, ex & !(WS_EX_LAYERED.0 as i32)); }
    }
}
/// Second processus minuscule : si AyBar s'arrête sans prévenir, il rend la barre de Windows.
pub fn guard(state: u32) {
    if let Ok(e) = std::env::current_exe() { let _ = std::process::Command::new(e).args(["--garde", &std::process::id().to_string(), &state.to_string()]).spawn(); }
}
pub fn guard_main(pid: u32, state: u32) {
    let mut code = 0;
    unsafe { if let Ok(p) = OpenProcess(PROCESS_SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION, false, pid) { WaitForSingleObject(p, INFINITE); let _ = GetExitCodeProcess(p, &mut code); let _ = CloseHandle(p); } }
    show_taskbar(state);
    if code != 0 { super::install::retry(); }
}

/// Réserve une bande de l'écran : les fenêtres agrandies s'arrêtent au bord de la barre. Se redemande telle quelle :
/// passer par `release` d'abord fait recalculer Windows deux fois, et la place se perd.
pub fn reserve(h: isize, screen: RECT, top: bool, px: i32) {
    let mut d = data(super::windows::hw(h));
    d.uEdge = if top { ABE_TOP } else { ABE_BOTTOM };
    d.rc = if top { RECT { bottom: screen.top + px, ..screen } } else { RECT { top: screen.bottom - px, ..screen } };
    super::tray::aside(|| unsafe { SHAppBarMessage(ABM_NEW, &mut d); SHAppBarMessage(ABM_SETPOS, &mut d); });
}
pub fn release(h: isize) { ask(ABM_REMOVE, &mut data(super::windows::hw(h))); }

const PERSO: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize");
/// Mode du système (barre des tâches), celui que suit « Auto ».
pub fn dark() -> bool {
    let (mut v, mut n) = (1u32, 4u32);
    unsafe { let _ = RegGetValueW(HKEY_CURRENT_USER, PERSO, w!("SystemUsesLightTheme"), RRF_RT_REG_DWORD, None, Some(&mut v as *mut _ as _), Some(&mut n)); }
    v == 0
}
pub fn set_dark(on: bool) {
    let v = (!on as u32).to_le_bytes();
    unsafe {
        for k in [w!("AppsUseLightTheme"), w!("SystemUsesLightTheme")] { let _ = RegSetKeyValueW(HKEY_CURRENT_USER, PERSO, k, REG_DWORD.0, Some(v.as_ptr() as _), 4); }
        let s = wide("ImmersiveColorSet");
        SendMessageTimeoutW(HWND_BROADCAST, WM_SETTINGCHANGE, WPARAM(0), LPARAM(s.as_ptr() as isize), SMTO_ABORTIFHUNG, 200, None);
    }
}
const RUN: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
pub fn set_login(on: bool) { set_login_as(std::env::current_exe().ok().filter(|_| on).as_deref()) }
/// Programme lancé avec Windows ; `None` : aucun.
pub fn set_login_as(e: Option<&std::path::Path>) {
    unsafe {
        if let Some(e) = e {
            let e = wide(&format!("\"{}\"", e.display()));
            let _ = RegSetKeyValueW(HKEY_CURRENT_USER, RUN, w!("AyBar 2"), REG_SZ.0, Some(e.as_ptr() as _), e.len() as u32 * 2);
        } else { let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, w!("AyBar 2")); }
    }
}
/// Appuie sur des touches ensemble, puis les relâche.
pub fn keys(k: &[u16]) {
    let ev = |v: u16, up: bool| INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VIRTUAL_KEY(v), dwFlags: if up { KEYEVENTF_KEYUP } else { Default::default() }, ..Default::default() } } };
    let l: Vec<INPUT> = k.iter().map(|v| ev(*v, false)).chain(k.iter().rev().map(|v| ev(*v, true))).collect();
    unsafe { SendInput(&l, size_of::<INPUT>() as i32); }
}
/// Les mêmes touches, tenues un instant.
pub fn keys_held(k: &[u16], t: std::time::Duration) {
    let ev = |v: u16, up: bool| INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VIRTUAL_KEY(v), dwFlags: if up { KEYEVENTF_KEYUP } else { Default::default() }, ..Default::default() } } };
    let send = |l: Vec<INPUT>| unsafe { SendInput(&l, size_of::<INPUT>() as i32); };
    send(k.iter().map(|v| ev(*v, false)).collect());
    std::thread::sleep(t);
    send(k.iter().rev().map(|v| ev(*v, true)).collect());
}
/// Tape un texte dans la fenêtre active.
pub fn type_text(s: &str) {
    let ev = |u: u16, up: bool| INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wScan: u, dwFlags: KEYEVENTF_UNICODE | if up { KEYEVENTF_KEYUP } else { Default::default() }, ..Default::default() } } };
    let l: Vec<INPUT> = s.encode_utf16().flat_map(|u| [ev(u, false), ev(u, true)]).collect();
    unsafe { SendInput(&l, size_of::<INPUT>() as i32); }
}
/// Commande Windows, sans fenêtre de console.
pub fn command(c: &str) -> bool {
    use std::os::windows::process::CommandExt;
    std::process::Command::new("cmd").raw_arg(format!("/d /s /c \"{c}\"")).creation_flags(0x0800_0000).spawn().is_ok()
}
/// Empêche l'écran et le PC de se mettre en veille ; `pc` : le PC seulement, l'écran peut s'éteindre.
pub fn awake(on: bool, pc: bool) { unsafe { SetThreadExecutionState(if on { ES_CONTINUOUS | ES_DISPLAY_REQUIRED | ES_SYSTEM_REQUIRED } else if pc { ES_CONTINUOUS | ES_SYSTEM_REQUIRED } else { ES_CONTINUOUS }); } }
/// Minuterie qui sort le PC de veille, si les réglages d'alimentation de Windows l'acceptent.
pub struct Waker(windows::Win32::Foundation::HANDLE);
impl Waker {
    /// `at` : secondes Unix.
    pub fn set(at: i64) -> Option<Waker> {
        unsafe {
            let w = Waker(CreateWaitableTimerW(None, true, None).ok()?);
            let due = (at + 11_644_473_600) * 10_000_000;
            SetWaitableTimer(w.0, &due, 0, None, None, true).ok()?;
            Some(w)
        }
    }
}
impl Drop for Waker { fn drop(&mut self) { unsafe { let _ = CancelWaitableTimer(self.0); let _ = windows::Win32::Foundation::CloseHandle(self.0); } } }
pub fn lock() { unsafe { let _ = windows::Win32::System::Shutdown::LockWorkStation(); } }
pub fn sleep() { unsafe { let _ = SetSuspendState(false, false, false); } }
/// Passe par `shutdown.exe` : pas de droit spécial à demander, et les apps peuvent retenir l'arrêt pour enregistrer.
pub fn power(restart: bool) {
    use std::os::windows::process::CommandExt;
    let _ = std::process::Command::new("shutdown.exe").args([if restart { "/r" } else { "/s" }, "/t", "0"]).creation_flags(0x0800_0000).spawn();
}
/// Barre d'un autre AyBar (version 1) déjà lancée.
pub fn v1_running() -> bool {
    unsafe extern "system" fn each(h: HWND, l: LPARAM) -> BOOL {
        if class(h) == "Chrome_WidgetWin_1" && IsWindowVisible(h).as_bool() { let mut p = 0; GetWindowThreadProcessId(h, Some(&mut p)); if exe_of(p).to_lowercase().ends_with("\\aybar.exe") { *(l.0 as *mut bool) = true; } }
        TRUE
    }
    let mut on = false;
    unsafe { let _ = EnumWindows(Some(each), LPARAM(&mut on as *mut _ as isize)); }
    on
}
/// Version de Windows, pour un rapport : « 26100 ».
pub fn build() -> String { super::setup::text(HKEY_LOCAL_MACHINE, "SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion", "CurrentBuild").unwrap_or("?".into()) }
/// Met un texte dans le presse-papiers.
pub fn copy(s: &str) {
    use windows::Win32::System::{DataExchange::*, Memory::*};
    let w = wide(s);
    unsafe {
        if OpenClipboard(None).is_err() { return; }
        let _ = EmptyClipboard();
        if let Ok(g) = GlobalAlloc(GMEM_MOVEABLE, w.len() * 2) {
            let p = GlobalLock(g) as *mut u16;
            if !p.is_null() { std::ptr::copy_nonoverlapping(w.as_ptr(), p, w.len()); let _ = GlobalUnlock(g); let _ = SetClipboardData(13, Some(HANDLE(g.0))); }
        }
        let _ = CloseClipboard();
    }
}
/// Met une image dans le presse-papiers. `px` : BGRA, du haut vers le bas, sans transparence.
pub fn copy_image(w: u32, h: u32, px: &[u8]) -> bool {
    use windows::Win32::Graphics::Gdi::BITMAPINFOHEADER;
    use windows::Win32::System::{DataExchange::*, Memory::*};
    let head = BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w as i32, biHeight: h as i32, biPlanes: 1, biBitCount: 32, biSizeImage: w * h * 4, ..Default::default() };
    let (n, line) = (size_of::<BITMAPINFOHEADER>(), w as usize * 4);
    unsafe {
        if px.len() < line * h as usize || OpenClipboard(None).is_err() { return false; }
        let _ = EmptyClipboard();
        let ok = GlobalAlloc(GMEM_MOVEABLE, n + line * h as usize).is_ok_and(|g| {
            let p = GlobalLock(g) as *mut u8;
            if p.is_null() { return false; }
            std::ptr::copy_nonoverlapping(&head as *const _ as *const u8, p, n);
            // ce format commence par la ligne du bas
            for y in 0..h as usize { std::ptr::copy_nonoverlapping(px[(h as usize - 1 - y) * line..].as_ptr(), p.add(n + y * line), line); }
            let _ = GlobalUnlock(g);
            SetClipboardData(8, Some(HANDLE(g.0))).is_ok()
        });
        let _ = CloseClipboard();
        ok
    }
}
pub fn paste() -> String {
    use windows::Win32::System::{DataExchange::*, Memory::*};
    unsafe {
        if OpenClipboard(None).is_err() { return String::new(); }
        let s = GetClipboardData(13).ok().map(|h| { let g = HGLOBAL(h.0); let p = GlobalLock(g) as *const u16; let s = if p.is_null() { String::new() } else { PCWSTR(p).to_string().unwrap_or_default() }; let _ = GlobalUnlock(g); s }).unwrap_or_default();
        let _ = CloseClipboard();
        s
    }
}
