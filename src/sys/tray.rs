//! Icônes cachées et pastilles des apps, reprises d'AyBar 1. Windows envoie les icônes à la fenêtre « Shell_TrayWnd » la plus
//! haute : on en crée une, invisible, qui note les icônes et retransmet tout à la vraie barre, toujours à jour.
//! Actif seulement quand AyBar remplace la barre de Windows.
use super::windows::{exe_of, hw};
use std::sync::{Mutex, OnceLock};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::System::{DataExchange::COPYDATASTRUCT, LibraryLoader::GetModuleHandleW};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

pub type Px = (u32, u32, Vec<u8>);
#[derive(Clone)]
pub struct Icon { pub key: String, hwnd: isize, uid: u32, cb: u32, ver: u32, pid: u32, pub tip: String, pub px: Option<Px>, hidden: bool }
#[derive(Default)]
struct State { icons: Vec<Icon>, dirty: bool, mine: isize, tick: u32, /// Demandes en cours à la vraie barre.
    aside: u32, /// Quarts de seconde avant de redemander leurs icônes aux apps.
    again: u32 }
fn st() -> std::sync::MutexGuard<'static, State> { static S: OnceLock<Mutex<State>> = OnceLock::new(); S.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner()) }
type Send = Box<dyn Fn(Event) + std::marker::Send + Sync>;
static OUT: OnceLock<Send> = OnceLock::new();
pub enum Event { Icons(Vec<Icon>), Badge(isize, Option<Px>), /// Description de la pastille.
    Note(isize, String) }
#[link(name = "shlwapi", kind = "raw-dylib")]
unsafe extern "system" { #[link_ordinal(8)] fn SHLockShared(h: isize, pid: u32) -> *const u16; #[link_ordinal(9)] fn SHUnlockShared(p: *const u16) -> BOOL; }
/// Texte que l'app partage le temps du message.
unsafe fn shared(h: isize) -> String {
    let p = SHLockShared(h, std::process::id());
    if p.is_null() { return String::new(); }
    let s: Vec<u16> = (0..260).map(|i| p.add(i).read_unaligned()).take_while(|c| *c != 0).collect();
    let _ = SHUnlockShared(p);
    String::from_utf16_lossy(&s)
}

fn real() -> Option<HWND> {
    let mine = st().mine;
    let mut h = HWND::default();
    while let Ok(n) = unsafe { FindWindowExW(None, Some(h), w!("Shell_TrayWnd"), None) } { if n.0 as isize != mine { return Some(n); } h = n; }
    None
}
fn relay(h: HWND, m: u32, w: WPARAM, l: LPARAM, ms: u32) -> LRESULT { let mut r = 0; unsafe { SendMessageTimeoutW(h, m, w, l, SMTO_ABORTIFHUNG, ms, Some(&mut r)); } LRESULT(r as isize) }

/// Données d'un Shell_NotifyIcon : signature, message, puis la structure de l'app (poignées sur 32 bits).
fn notify(b: &[u8]) {
    let n = |i: usize| b.get(i..i + 4).map(|x| u32::from_le_bytes(x.try_into().unwrap())).unwrap_or(0);
    if b.len() < 32 || n(0) != 0x3475_3423 { return; }
    let (msg, d) = (n(4), 8);
    let (hwnd, uid, flags) = (n(d + 4) as i32 as isize, n(d + 8), n(d + 12));
    let guid = if flags & 0x20 != 0 && b.len() >= d + 952 { b[d + 936..d + 952].iter().map(|x| format!("{x:02x}")).collect() } else { String::new() };
    let key = if guid.is_empty() { format!("{hwnd}:{uid}") } else { guid };
    let img = (flags & 2 != 0 && n(d + 20) != 0).then(|| super::apps::hicon(n(d + 20) as i32 as isize)).flatten();
    let mut s = st();
    if msg == 2 { let c = s.icons.len(); s.icons.retain(|i| i.key != key); s.dirty |= c != s.icons.len(); return; }
    let i = match s.icons.iter().position(|i| i.key == key) {
        Some(i) => i,
        None => {
            if msg > 1 { return; }
            let mut pid = 0;
            unsafe { GetWindowThreadProcessId(hw(hwnd), Some(&mut pid)); }
            s.icons.push(Icon { key, hwnd, uid, cb: 0, ver: 0, pid, tip: String::new(), px: None, hidden: false });
            s.icons.len() - 1
        }
    };
    s.dirty = true;
    let t = &mut s.icons[i];
    (t.hwnd, t.uid) = (hwnd, uid);
    if msg == 4 { t.ver = n(d + 800); return; }
    if flags & 1 != 0 { t.cb = n(d + 16); }
    if img.is_some() { t.px = img; }
    if flags & 4 != 0 { let w: Vec<u16> = b[d + 24..].chunks_exact(2).take(128).map(|c| u16::from_le_bytes([c[0], c[1]])).collect(); t.tip = super::text(&w); }
    if flags & 8 != 0 && n(d + 284) & 1 != 0 { t.hidden = n(d + 280) & 1 != 0; }
    if msg == 0 && b.len() >= d + 804 { let v = n(d + 800); if (3..=4).contains(&v) { t.ver = v; } }
}
unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        WM_COPYDATA => {
            let c = &*(l.0 as *const COPYDATASTRUCT);
            if c.dwData == 1 && !c.lpData.is_null() { notify(std::slice::from_raw_parts(c.lpData as *const u8, c.cbData as usize)); }
            let r = real().map(|t| relay(t, m, w, l, 3000));
            if c.dwData == 1 { LRESULT(1) } else { r.unwrap_or_default() } // place réservée, position d'icône… : la vraie réponse
        }
        WM_TIMER => {
            let mut s = st();
            s.tick += 1;
            let t = s.tick;
            if t % 4 == 0 { let n = s.icons.len(); s.icons.retain(|i| IsWindow(Some(hw(i.hwnd))).as_bool()); s.dirty |= n != s.icons.len(); }
            let ask = s.again == 1;
            s.again = s.again.saturating_sub(1);
            let list = std::mem::take(&mut s.dirty).then(|| s.icons.iter().filter(|i| !i.hidden && i.px.is_some()).cloned().collect::<Vec<_>>());
            drop(s);
            // sans le verrou : nos propres fenêtres reçoivent aussi ce message, et s'en servent
            if ask { call(); }
            if let (Some(l), Some(o)) = (list, OUT.get()) { o(Event::Icons(l)); }
            if t % 5 == 0 && st().aside == 0 { // rester devant celle d'Explorer
                let mut r = RECT::default();
                if let Some(t) = real() { let _ = GetWindowRect(t, &mut r); }
                let _ = SetWindowPos(h, Some(HWND_TOPMOST), r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOACTIVATE | SWP_NOOWNERZORDER);
            }
            LRESULT(0)
        }
        0x0400..0xC000 => real().map(|t| relay(t, m, w, l, 1000)).unwrap_or_default(),
        _ => DefWindowProcW(h, m, w, l),
    }
}
/// Reçoit les pastilles (ITaskbarList3::SetOverlayIcon) et relaie tout à la vraie barre.
unsafe extern "system" fn band(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if m < 0x0400 { return DefWindowProcW(h, m, w, l); }
    if m == 0x044F { if let Some(o) = OUT.get() { o(Event::Badge(w.0 as isize, if l.0 != 0 { super::apps::hicon(l.0) } else { None })); } }
    if m == 0x0455 && l.0 != 0 { if let Some(o) = OUT.get() { o(Event::Note(w.0 as isize, shared(l.0))); } }
    real().map(|t| GetPropW(t, w!("TaskbandHWND"))).filter(|b| !b.is_invalid()).map(|b| relay(HWND(b.0), m, w, l, 1000)).unwrap_or_default()
}
/// Nos propres appels, pour ne pas les prendre pour un redémarrage de l'Explorateur.
pub const OURS: usize = 0xA1BA;
/// Les apps redonnent leurs icônes en recevant ce message.
fn call() { unsafe { let _ = SendNotifyMessageW(HWND_BROADCAST, RegisterWindowMessageW(w!("TaskbarCreated")), WPARAM(OURS), LPARAM(0)); } }
pub fn start(out: Send) {
    if OUT.set(out).is_err() { return; }
    let _ = std::thread::Builder::new().stack_size(256 << 10).spawn(|| unsafe {
        let Ok(i) = GetModuleHandleW(None) else { return };
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(proc), hInstance: i.into(), lpszClassName: w!("Shell_TrayWnd"), ..Default::default() });
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(band), hInstance: i.into(), lpszClassName: w!("AyBar2Pastilles"), ..Default::default() });
        let new = |c, ex| CreateWindowExW(ex, c, None, WS_POPUP, 0, 0, 0, 0, None, None, Some(i.into()), None);
        let (Ok(b), Ok(t)) = (new(w!("AyBar2Pastilles"), WS_EX_TOOLWINDOW), new(w!("Shell_TrayWnd"), WS_EX_TOPMOST | WS_EX_TOOLWINDOW)) else { return };
        st().mine = t.0 as isize;
        let _ = SetPropW(t, w!("TaskbandHWND"), Some(HANDLE(b.0))); // sans elle, les pastilles échouent pour toutes les apps
        let _ = SetWindowPos(t, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE);
        SetTimer(Some(t), 1, 250, None);
        call();
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).0 > 0 { DispatchMessageW(&m); }
    });
}
/// Parle à la vraie barre de Windows. Il cherche la première fenêtre « Shell_TrayWnd » : sans cela il trouve la nôtre, et une
/// place demandée au bord de l'écran se perd selon laquelle des deux est devant.
pub fn aside<T>(f: impl FnOnce() -> T) -> T {
    let mine = { let mut s = st(); s.aside += 1; s.mine };
    let put = |at| if mine != 0 { unsafe { let _ = SetWindowPos(hw(mine), Some(at), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER); } };
    put(HWND_BOTTOM);
    let r = f();
    put(HWND_TOPMOST);
    let mut s = st();
    s.aside -= 1;
    // une app qui a donné son icône à cet instant l'a donnée à l'autre : toutes la redonnent un peu après
    if mine != 0 { s.again = 8; }
    r
}
/// Clic sur une icône. Renvoie le programme qui va répondre.
#[derive(Clone, Copy, PartialEq)]
pub enum Button { Left, Right, Middle }
pub fn click(key: &str, b: Button) -> Option<u32> {
    let t = st().icons.iter().find(|i| i.key == key).cloned()?;
    let h = hw(t.hwnd);
    unsafe {
        let mut p = POINT::default();
        let _ = GetCursorPos(&mut p);
        // l'app doit pouvoir passer devant, sinon son menu ne se referme plus
        keybd_event(VK_MENU.0 as u8, 0, Default::default(), 0);
        keybd_event(VK_MENU.0 as u8, 0, KEYEVENTF_KEYUP, 0);
        let _ = AllowSetForegroundWindow(t.pid);
        let _ = SetForegroundWindow(h);
        let l = |a: u32, b: u32| ((b & 0xffff) << 16 | a & 0xffff) as i32 as isize;
        let send = |e: u32| { let _ = if t.ver >= 4 { PostMessageW(Some(h), t.cb, WPARAM(l(p.x as u32, p.y as u32) as usize), LPARAM(l(e, t.uid))) } else { PostMessageW(Some(h), t.cb, WPARAM(t.uid as usize), LPARAM(e as isize)) }; };
        if b == Button::Middle { send(WM_MBUTTONDOWN); send(WM_MBUTTONUP); } else if b == Button::Right { send(WM_RBUTTONDOWN); send(WM_RBUTTONUP); if t.ver >= 4 { send(WM_CONTEXTMENU); } } else { send(WM_LBUTTONDOWN); send(WM_LBUTTONUP); if t.ver >= 4 { send(0x0400); } }
    }
    Some(t.pid)
}
/// Menus affichés en ce moment : ceux de Windows, ou la petite fenêtre que `pid` a mise devant (menus faits maison).
pub fn menus(pid: u32) -> Vec<RECT> {
    let mut l = vec![];
    let rect = |h: HWND| { let mut r = RECT::default(); unsafe { let _ = GetWindowRect(h, &mut r); } r };
    let mut h = HWND::default();
    while let Ok(n) = unsafe { FindWindowExW(None, Some(h), w!("#32768"), None) } { h = n; if unsafe { IsWindowVisible(h) }.as_bool() { l.push(rect(h)); } }
    let f = unsafe { GetForegroundWindow() };
    if l.is_empty() && owner(f) == pid && unsafe { IsWindowVisible(f) }.as_bool() { let r = rect(f); let (w, h) = (r.right - r.left, r.bottom - r.top); if w > 20 && h > 20 && w < 600 && h < 900 { l.push(r); } }
    l
}
fn owner(h: HWND) -> u32 { super::windows::pid(h.0 as isize) }
pub fn app_of(i: &Icon) -> String { exe_of(i.pid) }
