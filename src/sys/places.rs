//! Lire et changer la place des fenêtres des autres apps.
use super::windows::{exe_of, hw, pid};
use crate::core::places::*;
use std::path::PathBuf;
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::UI::WindowsAndMessaging::*;

fn rect(h: HWND) -> RECT { let mut r = RECT::default(); unsafe { let _ = GetWindowRect(h, &mut r); } r }
/// Bord invisible : gauche, haut, droite, bas.
fn edge(h: HWND) -> [i32; 4] {
    use windows::Win32::Graphics::Dwm::*;
    let (r, mut v) = (rect(h), RECT::default());
    if unsafe { DwmGetWindowAttribute(h, DWMWA_EXTENDED_FRAME_BOUNDS, &mut v as *mut _ as _, size_of::<RECT>() as u32) }.is_err() { return [0; 4]; }
    [v.left - r.left, v.top - r.top, r.right - v.right, r.bottom - v.bottom].map(|e| if (0..30).contains(&e) { e } else { 0 })
}
/// Vraie fenêtre d'une app : ni outil, ni fenêtre secondaire, ni écran de chargement.
fn real(h: HWND) -> bool {
    unsafe {
        let r = rect(h);
        IsWindowVisible(h).as_bool() && GetWindow(h, GW_OWNER).map_or(true, |o| o.is_invalid()) && GetWindowLongW(h, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW.0 == 0 && (IsIconic(h).as_bool() || (r.right - r.left >= 400 && r.bottom - r.top >= 300))
    }
}
/// Aucune autre fenêtre de cette app : elle vient d'être lancée.
fn alone(h: HWND) -> bool {
    unsafe extern "system" fn each(h: HWND, l: LPARAM) -> BOOL { if real(h) { (*(l.0 as *mut Vec<HWND>)).push(h); } TRUE }
    let mut l: Vec<HWND> = vec![];
    unsafe { let _ = EnumWindows(Some(each), LPARAM(&mut l as *mut _ as isize)); }
    let me = file(&exe_of(pid(h.0 as isize)));
    l.iter().filter(|o| **o != h && file(&exe_of(pid(o.0 as isize))) == me).count() == 0
}
/// Place actuelle de la fenêtre ; agrandie ou réduite, celle qu'elle reprendrait.
pub fn read(win: &crate::app::Win, name: &str) -> Option<Place> {
    let w = hw(win.hwnd);
    if !real(w) { return None; }
    let mut p = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
    unsafe { GetWindowPlacement(w, &mut p).ok()?; }
    let max = unsafe { IsZoomed(w).as_bool() } || p.flags.contains(WPF_RESTORETOMAXIMIZED);
    let screen = crate::win::screens(true);
    let raw = max || unsafe { IsIconic(w).as_bool() };
    let r = if raw { p.rcNormalPosition } else { let (r, e) = (rect(w), edge(w)); RECT { left: r.left + e[0], top: r.top + e[1], right: r.right - e[2], bottom: r.bottom - e[3] } };
    let on = screen.iter().find(|s| s.0 == unsafe { windows::Win32::Graphics::Gdi::MonitorFromWindow(w, windows::Win32::Graphics::Gdi::MONITOR_DEFAULTTONEAREST) }.0 as isize)?;
    Some(Place { title: suffix(&win.app, &win.title), app: win.app.clone(), name: name.into(), path: win.exe.clone(), screen: (on.1.left, on.1.top), at: (r.left - on.1.left, r.top - on.1.top), size: (r.right - r.left, r.bottom - r.top), max, raw, low: false })
}
/// Met la fenêtre à sa place. `new` : seulement si l'app vient d'être lancée. Rien si son écran n'est pas branché.
pub fn apply(h: isize, p: &Place, new: bool) -> bool {
    let w = hw(h);
    if p.low { unsafe { return !IsIconic(w).as_bool() && ShowWindowAsync(w, SW_SHOWMINNOACTIVE).as_bool(); } }
    if p.size.0 <= 0 { return false; }
    if !unsafe { IsWindow(Some(w)).as_bool() } || !real(w) || (new && !alone(w)) || super::windows::fills(h).is_some() { return false; }
    let Some(s) = crate::win::screens(true).into_iter().find(|s| s.1.left.abs_diff(p.screen.0) < 9 && s.1.top.abs_diff(p.screen.1) < 9) else { return false };
    unsafe {
        if IsZoomed(w).as_bool() || IsIconic(w).as_bool() { let _ = ShowWindow(w, SW_RESTORE); }
        let e = if p.raw { [0; 4] } else { edge(w) };
        let ok = SetWindowPos(w, None, s.1.left + p.at.0 - e[0], s.1.top + p.at.1 - e[1], p.size.0 + e[0] + e[2], p.size.1 + e[1] + e[3], SWP_NOZORDER | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS).is_ok();
        if p.max { let _ = ShowWindowAsync(w, SW_MAXIMIZE); }
        ok
    }
}
/// Ancien script Fenetres : ses règles, et son raccourci dans le démarrage de Windows.
pub fn script() -> Option<(PathBuf, String, usize)> {
    let dir = PathBuf::from(std::env::var_os("APPDATA")?).join("Microsoft\\Windows\\Start Menu\\Programs\\Startup");
    std::fs::read_dir(dir).ok()?.flatten().find_map(|f| {
        let (_, args) = super::apps::link(&f.path().to_string_lossy())?;
        let ahk = PathBuf::from(args.trim().trim_matches('"'));
        let ini = ahk.with_file_name("fenetres.ini");
        (ahk.file_name()?.to_string_lossy().eq_ignore_ascii_case("fenetres.ahk") && ini.is_file()).then(|| { let n = text(&ini).lines().filter(|l| l.starts_with('[')).count(); (ini, f.file_name().to_string_lossy().into(), n) })
    })
}
/// Texte d'un .ini, en UTF-16 ou en UTF-8.
pub fn text(p: &std::path::Path) -> String {
    let b = std::fs::read(p).unwrap_or_default();
    if b.starts_with(&[0xFF, 0xFE]) { String::from_utf16_lossy(&b[2..].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect::<Vec<_>>()) } else { String::from_utf8_lossy(&b).into() }
}
/// Ferme le script : AyBar prend sa suite.
pub fn stop_script() {
    unsafe extern "system" fn each(h: HWND, _: LPARAM) -> BOOL {
        let mut b = [0u16; 400];
        GetWindowTextW(h, &mut b);
        if super::windows::class(h) == "AutoHotkey" && super::text(&b).to_lowercase().contains("fenetres.ahk") { let _ = PostMessageW(Some(h), WM_CLOSE, WPARAM(0), LPARAM(0)); }
        TRUE
    }
    unsafe { let _ = EnumWindows(Some(each), LPARAM(0)); }
}
