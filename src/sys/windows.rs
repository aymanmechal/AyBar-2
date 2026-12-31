//! Fenêtres ouvertes : la même liste qu'Alt+Tab.
use super::{apps::norm, text};
use crate::app::Win;
use std::{cell::RefCell, collections::HashMap};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::{Dwm::*, Gdi::*};
use windows::Win32::Storage::EnhancedStorage::PKEY_AppUserModel_ID;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Shell::PropertiesSystem::*;
use windows::Win32::UI::WindowsAndMessaging::*;

pub fn hw(h: isize) -> HWND { HWND(h as _) }
pub fn class(h: HWND) -> String { let mut b = [0u16; 128]; let n = unsafe { GetClassNameW(h, &mut b) }; String::from_utf16_lossy(&b[..n.max(0) as usize]) }
pub fn exe_of(pid: u32) -> String {
    unsafe {
        let Ok(p) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else { return String::new() };
        let mut b = [0u16; 1024];
        let mut n = b.len() as u32;
        let ok = QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, PWSTR(b.as_mut_ptr()), &mut n).is_ok();
        let _ = CloseHandle(p);
        if ok { String::from_utf16_lossy(&b[..n as usize]) } else { String::new() }
    }
}
fn aumid(h: HWND) -> String {
    unsafe { SHGetPropertyStoreForWindow::<IPropertyStore>(h).and_then(|s| s.GetValue(&PKEY_AppUserModel_ID)).map(|v| v.to_string()).unwrap_or_default() }
}
/// Vraie fenêtre d'un navigateur : sa pastille est la photo du profil. Celle d'un site installé (WhatsApp, Instagram…) compte les messages.
pub fn profile(h: isize) -> bool {
    let exe = exe_of(pid(h)).to_lowercase();
    let web = matches!(exe.rsplit('\\').next().unwrap_or(""), "chrome.exe" | "msedge.exe" | "brave.exe" | "vivaldi.exe" | "opera.exe" | "chromium.exe");
    web && { let a = aumid(hw(h)).to_lowercase(); !a.contains("_crx_") && !a.contains('!') }
}
/// Identifiant d'une app du Store dont la fenêtre ne le dit pas (Terminal).
fn package(pid: u32) -> String {
    unsafe {
        let Ok(p) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else { return String::new() };
        let mut b = [0u16; 256];
        let mut n = 256;
        let r = windows::Win32::Storage::Packaging::Appx::GetApplicationUserModelId(p, &mut n, Some(PWSTR(b.as_mut_ptr())));
        let _ = CloseHandle(p);
        if r.is_ok() { text(&b) } else { String::new() }
    }
}
/// Fenêtre que Windows garde ouverte sans la montrer.
unsafe fn cloaked(h: HWND) -> bool { let mut c = 0u32; let _ = DwmGetWindowAttribute(h, DWMWA_CLOAKED, &mut c as *mut _ as _, 4); c != 0 }
unsafe fn real(h: HWND) -> bool {
    if !IsWindowVisible(h).as_bool() { return false; }
    let ex = WINDOW_EX_STYLE(GetWindowLongW(h, GWL_EXSTYLE) as u32);
    let app = ex.contains(WS_EX_APPWINDOW);
    if !app && (ex.contains(WS_EX_TOOLWINDOW) || ex.contains(WS_EX_NOACTIVATE) || GetWindow(h, GW_OWNER).is_ok_and(|o| !o.is_invalid())) { return false; }
    !cloaked(h) && GetWindowTextLengthW(h) > 0 && !matches!(class(h).as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd" | "Windows.UI.Core.CoreWindow")
}
pub fn list() -> Vec<Win> {
    thread_local!(static ID: RefCell<HashMap<isize, (String, String, String)>> = RefCell::default());
    unsafe extern "system" fn each(h: HWND, l: LPARAM) -> BOOL { if real(h) { (*(l.0 as *mut Vec<HWND>)).push(h); } TRUE }
    let mut hs: Vec<HWND> = vec![];
    unsafe { let _ = EnumWindows(Some(each), LPARAM(&mut hs as *mut _ as isize)); }
    ID.with_borrow_mut(|c| c.retain(|h, _| hs.iter().any(|x| x.0 as isize == *h)));
    let mut o: Vec<Win> = hs.into_iter().filter_map(|h| unsafe {
        let mut b = [0u16; 300];
        GetWindowTextW(h, &mut b);
        let id = h.0 as isize;
        let (key, exe, app) = ID.with_borrow_mut(|c| c.entry(id).or_insert_with(|| {
            let mut pid = 0;
            GetWindowThreadProcessId(h, Some(&mut pid));
            let exe = exe_of(pid);
            let low = exe.to_lowercase();
            let app = low.rsplit('\\').next().unwrap_or("").to_string();
            // app du Store : son identifiant ; sinon son programme
            if low.ends_with("applicationframehost.exe") || low.contains("\\windowsapps\\") || low.contains("\\systemapps\\") || low.contains("immersivecontrolpanel") {
                let a = Some(aumid(h)).filter(|a| a.contains('!')).unwrap_or_else(|| package(pid));
                if a.contains('!') { return (a.to_lowercase(), format!("shell:AppsFolder\\{a}"), if app == "applicationframehost.exe" { a.to_lowercase() } else { app }); }
            }
            (norm(&exe), exe, app)
        }).clone());
        if exe.is_empty() { return None; }
        Some(Win { hwnd: id, key, exe, app, title: text(&b), min: IsIconic(h).as_bool(), screen: MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST).0 as isize })
    }).collect();
    o.sort_by_key(|w| w.hwnd); // ordre stable : celui de Windows change à chaque clic
    o
}
pub fn front() -> isize {
    unsafe { let h = GetForegroundWindow(); let r = GetAncestor(h, GA_ROOTOWNER); if r.is_invalid() { h.0 as isize } else { r.0 as isize } }
}
pub fn show(h: isize) {
    unsafe {
        let h = hw(h);
        if IsIconic(h).as_bool() { let _ = ShowWindowAsync(h, SW_RESTORE); }
        if !SetForegroundWindow(h).as_bool() {
            // Windows refuse parfois : une touche neutre rend à AyBar le droit de changer la fenêtre active
            keybd_event(0xE8, 0, KEYEVENTF_KEYUP, 0);
            let _ = SetForegroundWindow(h);
        }
    }
}
pub fn minimize(h: isize) { unsafe { let _ = ShowWindowAsync(hw(h), SW_MINIMIZE); } }
pub fn close(h: isize) { unsafe { let _ = PostMessageW(Some(hw(h)), WM_SYSCOMMAND, WPARAM(SC_CLOSE as usize), LPARAM(0)); } }
pub fn kill(pid: u32) { unsafe { if let Ok(p) = OpenProcess(PROCESS_TERMINATE, false, pid) { let _ = TerminateProcess(p, 1); let _ = CloseHandle(p); } } }
pub fn pid(h: isize) -> u32 { let mut p = 0; unsafe { GetWindowThreadProcessId(hw(h), Some(&mut p)); } p }

/// Ce qui se passe sur l'écran `m` : une fenêtre agrandie (la barre s'étend), ou en plein écran (la barre se range).
pub fn cover(m: isize, wins: &[Win]) -> (bool, bool) {
    unsafe {
        let mut mi = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        let _ = GetMonitorInfoW(HMONITOR(m as _), &mut mi);
        let max = wins.iter().any(|w| w.screen == m && !w.min && IsZoomed(hw(w.hwnd)).as_bool());
        (max, fills(GetForegroundWindow().0 as isize) == Some(m))
    }
}
/// Remet `h` devant si une fenêtre ordinaire la recouvre : pendant un jeu sans bord, Windows fait passer la barre derrière tout,
/// sans lui retirer son style « toujours devant ».
pub fn lift(h: HWND) {
    unsafe {
        let mut up = h;
        while let Ok(w) = GetWindow(up, GW_HWNDPREV) {
            up = w;
            if IsWindowVisible(w).as_bool() && !cloaked(w) && WINDOW_EX_STYLE(GetWindowLongW(w, GWL_EXSTYLE) as u32) & WS_EX_TOPMOST != WS_EX_TOPMOST {
                let _ = SetWindowPos(h, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
                return;
            }
        }
    }
}
/// Écran de la fenêtre au premier plan.
pub fn front_screen() -> isize { unsafe { MonitorFromWindow(GetForegroundWindow(), MONITOR_DEFAULTTONEAREST).0 as isize } }
/// Écran que la fenêtre `h` remplit en entier (film, jeu).
pub fn fills(h: isize) -> Option<isize> {
    unsafe {
        let f = hw(h);
        if f.is_invalid() || !IsWindowVisible(f).as_bool() || IsIconic(f).as_bool() || cloaked(f) { return None; }
        let m = MonitorFromWindow(f, MONITOR_DEFAULTTONEAREST);
        let mut mi = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        let _ = GetMonitorInfoW(m, &mut mi);
        let mut r = RECT::default();
        let full = GetWindowRect(f, &mut r).is_ok()
            // à deux pixels près : Chrome rétrécit un peu sa fenêtre quand on clique ailleurs
            && r.left <= mi.rcMonitor.left + 2 && r.top <= mi.rcMonitor.top + 2 && r.right >= mi.rcMonitor.right - 2 && r.bottom >= mi.rcMonitor.bottom - 2
            && !matches!(class(f).as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd" | "XamlExplorerHostIslandWindow" | "MultitaskingViewFrame" | "ForegroundStaging" | "Windows.UI.Core.CoreWindow" | "AyBar2" | "AyBar2Zone")
            && WINDOW_STYLE(GetWindowLongW(f, GWL_STYLE) as u32) & WS_CAPTION != WS_CAPTION;
        full.then_some(m.0 as isize)
    }
}
