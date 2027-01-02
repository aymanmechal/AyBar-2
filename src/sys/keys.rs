//! Touche Windows : seule, elle ouvre Démarrer d'AyBar ; avec un chiffre, l'app de ce rang ; avec P, l'affichage. Le reste va à Windows.
use std::cell::Cell;
use std::sync::{atomic::{AtomicBool, AtomicU32, Ordering::SeqCst}, OnceLock};
use windows::Win32::Foundation::*;
use windows::Win32::System::{LibraryLoader::GetModuleHandleW, Threading::*};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Key { Start, /// Rang (0 à 8) ; vrai : nouvelle fenêtre.
    App(usize, bool), Tray, Clock, /// Win+P : choisir l'affichage ; encore P : le suivant ; Win relâchée ensuite : c'est choisi.
    Show, ShowGo }
#[derive(Clone, Copy, Default)]
struct Held { win: bool, ctrl: bool, alt: bool, shift: bool }
#[derive(Clone, Copy, Default)]
struct Seen { /// Win est enfoncée et rien d'autre n'a été touché.
    alone: bool, /// P appuyée depuis que Win est enfoncée.
    show: bool, /// Touche gardée par AyBar jusqu'à son relâchement.
    eaten: u32 }
#[derive(Clone, Copy, Debug, PartialEq)]
enum Do { Pass, Eat, /// Action d'AyBar ; vrai : la touche ne va pas à Windows.
    Run(Key, bool) }
impl Seen {
    fn step(&mut self, vk: u32, down: bool, h: Held) -> Do {
        if vk == self.eaten && vk != 0 { if !down { self.eaten = 0; } return Do::Eat; }
        if vk == VK_LWIN.0 as u32 || vk == VK_RWIN.0 as u32 {
            if down { if !h.win { self.alone = !(h.ctrl || h.alt || h.shift); self.show = false; } return Do::Pass; }
            if std::mem::take(&mut self.show) { return Do::Run(Key::ShowGo, false); }
            return if std::mem::take(&mut self.alone) { Do::Run(Key::Start, false) } else { Do::Pass };
        }
        if !down { return Do::Pass; }
        self.alone = false;
        if !h.win || h.ctrl { return Do::Pass; }
        let k = match (vk, h.alt, h.shift) {
            (0x31..=0x39, false, new) => Key::App(vk as usize - 0x31, new),
            (0x53 | 0x51, false, false) => Key::Start, // S, Q : recherche de Windows
            (0x42, false, false) => Key::Tray,
            (0x50, false, false) => { self.show = true; Key::Show }
            (0x44, true, false) => Key::Clock,
            _ => return Do::Pass,
        };
        self.eaten = vk;
        Do::Run(k, true)
    }
}
/// Marque des touches envoyées par AyBar.
const MINE: usize = 0xA7BA;
static OUT: OnceLock<Box<dyn Fn(Key) + Send + Sync>> = OnceLock::new();
static THREAD: AtomicU32 = AtomicU32::new(0);
static ON: AtomicBool = AtomicBool::new(false);
thread_local!(static SEEN: Cell<Seen> = const { Cell::new(Seen { alone: false, show: false, eaten: 0 }) });

/// Touche non attribuée : après elle, Windows n'ouvre pas son menu au relâchement de Win.
fn mask() {
    let k = |f| INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VIRTUAL_KEY(0xE8), dwFlags: f, dwExtraInfo: MINE, ..Default::default() } } };
    unsafe { SendInput(&[k(Default::default()), k(KEYEVENTF_KEYUP)], size_of::<INPUT>() as i32); }
}
unsafe extern "system" fn hook(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    if code >= 0 {
        let k = &*(l.0 as *const KBDLLHOOKSTRUCT);
        if k.dwExtraInfo != MINE {
            // état réel : après Win+L, le relâchement se fait sur l'écran verrouillé, sans passer ici
            let on = |v: VIRTUAL_KEY| GetAsyncKeyState(v.0 as i32) < 0;
            let h = Held { win: on(VK_LWIN) || on(VK_RWIN), ctrl: on(VK_CONTROL), alt: on(VK_MENU), shift: on(VK_SHIFT) };
            let mut s = SEEN.get();
            let d = s.step(k.vkCode, matches!(w.0 as u32, WM_KEYDOWN | WM_SYSKEYDOWN), h);
            SEEN.set(s);
            match d {
                Do::Pass => {}
                Do::Eat => return LRESULT(1),
                Do::Run(k, eat) => {
                    mask();
                    if let Some(o) = OUT.get() { o(k); }
                    if eat { return LRESULT(1); }
                }
            }
        }
    }
    CallNextHookEx(None, code, w, l)
}
/// Nom d'une touche sur ce clavier : « ² », « F9 », « 4 ».
pub fn label(k: u16) -> String {
    match k {
        0x70..=0x87 => format!("F{}", k - 0x6f), 0x60..=0x69 => format!("Pavé {}", k - 0x60), 0x20 => "Espace".into(), 9 => "Tab".into(), 13 => "Entrée".into(), 0x2d => "Inser".into(), 0x2e => "Suppr".into(), 0x24 => "Début".into(), 0x23 => "Fin".into(), 0x21 => "Page haut".into(), 0x22 => "Page bas".into(), 0x2c => "Impr écran".into(), 0x13 => "Pause".into(),
        // le bit du haut dit seulement que la touche pose un accent
        _ => char::from_u32(unsafe { MapVirtualKeyW(k as u32, MAPVK_VK_TO_CHAR) } & 0x7fff_ffff).filter(|c| !c.is_control()).map_or(format!("touche {k}"), |c| c.to_uppercase().collect()),
    }
}
/// Écoute ou n'écoute plus. Pendant un jeu, le crochet est retiré : aucune frappe ne passe par AyBar.
pub fn listen(on: bool) {
    if ON.swap(on, SeqCst) != on { unsafe { let _ = PostThreadMessageW(THREAD.load(SeqCst), WM_APP, WPARAM(0), LPARAM(0)); } }
}
pub fn start(out: impl Fn(Key) + Send + Sync + 'static) {
    if OUT.set(Box::new(out)).is_err() { return; }
    let _ = std::thread::Builder::new().stack_size(128 << 10).spawn(|| unsafe {
        let mut m = MSG::default();
        let _ = PeekMessageW(&mut m, None, 0, 0, PM_NOREMOVE); // crée la file de messages
        THREAD.store(GetCurrentThreadId(), SeqCst);
        let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_HIGHEST); // toutes les frappes passent par ici
        let set = |old: Option<HHOOK>| {
            if let Some(h) = old { let _ = UnhookWindowsHookEx(h); }
            ON.load(SeqCst).then(|| SetWindowsHookExW(WH_KEYBOARD_LL, Some(hook), GetModuleHandleW(None).ok().map(|h| h.into()), 0).ok()).flatten()
        };
        let mut h = set(None);
        SetTimer(None, 0, 600_000, None); // Windows retire sans prévenir un crochet qu'il juge trop lent
        while GetMessageW(&mut m, None, 0, 0).0 > 0 { if matches!(m.message, WM_APP | WM_TIMER) { h = set(h.take()); } }
    });
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn touche_windows() {
        const W: u32 = 0x5B;
        let (no, win) = (Held::default(), Held { win: true, ..Default::default() });
        let mut s = Seen::default();
        assert_eq!((s.step(W, true, no), s.step(W, true, win), s.step(W, false, win)), (Do::Pass, Do::Pass, Do::Run(Key::Start, false)), "seule");
        assert_eq!((s.step(W, true, no), s.step(0x45, true, win), s.step(0x45, false, win), s.step(W, false, win)), (Do::Pass, Do::Pass, Do::Pass, Do::Pass), "Win+E reste à Windows");
        s.step(W, true, no);
        assert_eq!((s.step(0x32, true, win), s.step(0x32, true, win), s.step(0x32, false, win), s.step(W, false, win)), (Do::Run(Key::App(1, false), true), Do::Eat, Do::Eat, Do::Pass), "Win+2, une seule fois");
        s.step(W, true, no);
        assert_eq!(s.step(0x53, true, Held { shift: true, ..win }), Do::Pass, "Win+Maj+S : capture de Windows");
        assert_eq!(s.step(0x44, true, Held { alt: true, ..win }), Do::Run(Key::Clock, true));
        s = Seen::default();
        s.step(W, true, no);
        assert_eq!((s.step(0x50, true, win), s.step(0x50, true, win), s.step(0x50, false, win), s.step(0x50, true, win), s.step(0x50, false, win), s.step(W, false, win)), (Do::Run(Key::Show, true), Do::Eat, Do::Eat, Do::Run(Key::Show, true), Do::Eat, Do::Run(Key::ShowGo, false)), "Win+P deux fois, puis relâchée");
        s.step(W, true, no);
        assert_eq!(s.step(W, false, win), Do::Run(Key::Start, false), "le Win+P d'avant est oublié");
        s = Seen::default();
        s.step(W, true, Held { ctrl: true, ..no });
        assert_eq!(s.step(W, false, Held { ctrl: true, ..win }), Do::Pass);
        assert_eq!(s.step(0x31, true, no), Do::Pass, "un chiffre seul");
    }
}
