//! Fenêtres et boucle principale. Les messages de Windows ne font que remplir une file (`Ev`) ; tout est traité ensuite, au même
//! endroit : jamais de traitement au milieu d'un autre.
use crate::app::*;
use crate::control::Core;
use crate::sys::{log, text, windows as wins};
use crate::ui::*;
use crate::{bar, panels};
use std::cell::RefCell;
use std::time::Instant;
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::{Dwm::*, Gdi::*};
use windows::Win32::System::{LibraryLoader::GetModuleHandleW, Threading::*};
use windows::Win32::UI::Accessibility::*;
use windows::Win32::UI::{Controls::WM_MOUSELEAVE, HiDpi::*, Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*};

#[derive(Clone, Debug)]
pub enum Ev {
    Move(isize, f32, f32), Leave(isize), Down(isize), Up(isize, u8, f32, f32), Wheel(isize, f32), Char(char), /// Touche, Ctrl et Maj : lus à la frappe, car ils peuvent être relâchés avant le traitement.
    Key(u16, bool, bool), Blur(isize),
    Wins, Front, Flash(isize), Work, Screens, Theme, Wake, Drop(isize, f32, Vec<String>), TaskbarBack, /// AyBar relancé alors qu'il tourne.
    Again, TaskbarShown, Veil(isize), /// Raccourci pris dans tout Windows.
    Hot(i32), End,
}
// le cœur, seulement pendant la lecture des messages : rien d'autre ne s'en sert alors. Windows s'arrête, et tout est rangé.
thread_local!(static IDLE: std::cell::Cell<*mut Core> = const { std::cell::Cell::new(std::ptr::null_mut()) });
thread_local!(static ENDED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });
thread_local! {
    static Q: RefCell<Vec<Ev>> = const { RefCell::new(vec![]) };
    static SHELL: std::cell::Cell<(u32, u32, u32, isize)> = const { std::cell::Cell::new((0, 0, 0, 0)) };
}
pub fn push(e: Ev) { Q.with_borrow_mut(|q| q.push(e)); }

unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let id = h.0 as isize;
    let xy = || ((l.0 & 0xffff) as i16 as f32, (l.0 >> 16 & 0xffff) as i16 as f32);
    let (hook, bar, again, hub) = SHELL.get();
    match m {
        WM_MOUSEMOVE => {
            let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: h, dwHoverTime: 0 };
            let _ = TrackMouseEvent(&mut t);
            push(Ev::Move(id, xy().0, xy().1));
        }
        WM_MOUSELEAVE => push(Ev::Leave(id)),
        WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => { SetCapture(h); push(Ev::Down(id)); }
        WM_LBUTTONUP => { let _ = ReleaseCapture(); push(Ev::Up(id, 0, xy().0, xy().1)); }
        WM_RBUTTONUP => push(Ev::Up(id, 1, xy().0, xy().1)),
        WM_MBUTTONUP => push(Ev::Up(id, 2, xy().0, xy().1)),
        WM_MOUSEWHEEL => push(Ev::Wheel(id, (w.0 >> 16 & 0xffff) as i16 as f32 / 120.)),
        WM_CHAR => { if let Some(c) = char::from_u32(w.0 as u32) { push(Ev::Char(c)); } return LRESULT(0); }
        WM_KEYDOWN => { let down = |k: VIRTUAL_KEY| GetKeyState(k.0 as i32) < 0; push(Ev::Key(w.0 as u16, down(VK_CONTROL), down(VK_SHIFT))); return LRESULT(0); }
        WM_ACTIVATE if w.0 & 0xffff == 0 => push(Ev::Blur(id)),
        WM_MOUSEACTIVATE => { if WINDOW_EX_STYLE(GetWindowLongW(h, GWL_EXSTYLE) as u32).contains(WS_EX_NOACTIVATE) { return LRESULT(MA_NOACTIVATE as isize); } }
        WM_DROPFILES => {
            let d = HDROP(w.0 as _);
            let n = DragQueryFileW(d, u32::MAX, None);
            let l = (0..n).map(|i| { let mut b = [0u16; 1024]; DragQueryFileW(d, i, Some(&mut b)); text(&b) }).collect();
            let mut p = POINT::default();
            let _ = DragQueryPoint(d, &mut p);
            DragFinish(d);
            push(Ev::Drop(id, p.x as f32, l));
            return LRESULT(0);
        }
        WM_APP => push(Ev::Work),
        WM_HOTKEY => push(Ev::Hot(w.0 as i32)),
        WM_DISPLAYCHANGE | WM_DPICHANGED => push(Ev::Screens),
        WM_SETTINGCHANGE => push(Ev::Theme),
        WM_POWERBROADCAST if w.0 == 7 || w.0 == 18 => push(Ev::Wake),
        WM_QUERYENDSESSION => return LRESULT(1),
        // arrêt annulé : AyBar reste. Vrai arrêt : Windows peut nous tuer dès la réponse, tout est donc rangé avant
        WM_ENDSESSION => { if w.0 != 0 { let c = IDLE.replace(std::ptr::null_mut()); if c.is_null() { push(Ev::End); } else { (*c).end(true); ENDED.set(true); } } return LRESULT(0); }
        WM_CLOSE => { push(Ev::End); return LRESULT(0); }
        WM_ERASEBKGND => return LRESULT(1),
        _ if m == hook && m != 0 => { if w.0 & 0x7fff == 6 { push(Ev::Flash(l.0)); } }
        // envoyé à toutes les fenêtres : une seule répond
        _ if m == again && m != 0 => if id == hub { push(Ev::Again); },
        _ if m == bar && m != 0 => if w.0 != crate::sys::tray::OURS { push(Ev::TaskbarBack); },
        _ => return DefWindowProcW(h, m, w, l),
    }
    LRESULT(0)
}
/// Écran noir du mode cinéma : un clic le rallume.
unsafe extern "system" fn veil_proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        WM_LBUTTONDOWN | WM_RBUTTONDOWN => { push(Ev::Veil(h.0 as isize)); LRESULT(0) }
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        _ => DefWindowProcW(h, m, w, l),
    }
}
/// Voile noir sur un écran. Moins opaque : les clics passent à travers.
pub struct Veil { pub h: HWND, pub mon: isize, pub mode: u8 }
impl Veil {
    pub fn new(mon: isize, at: RECT, mode: u8, dim: f32) -> Option<Veil> {
        let h = create(w!("AyBar2Voile"), WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST | if mode == 1 { WS_EX_TRANSPARENT } else { WINDOW_EX_STYLE(0) })?;
        let v = Veil { h, mon, mode };
        v.dim(dim);
        unsafe { let _ = SetWindowPos(h, Some(HWND_TOPMOST), at.left, at.top, at.right - at.left, at.bottom - at.top, SWP_NOACTIVATE | SWP_SHOWWINDOW); }
        Some(v)
    }
    pub fn dim(&self, k: f32) { unsafe { let _ = SetLayeredWindowAttributes(self.h, COLORREF(0), if self.mode == 2 { 255 } else { (k * 255.) as u8 }, LWA_ALPHA); } }
}
impl Drop for Veil { fn drop(&mut self) { unsafe { let _ = DestroyWindow(self.h); } } }
unsafe extern "system" fn seen(_: HWINEVENTHOOK, e: u32, h: HWND, obj: i32, child: i32, _: u32, _: u32) {
    if obj != 0 || child != 0 { return; }
    if e == EVENT_OBJECT_SHOW && matches!(wins::class(h).as_str(), "Shell_TrayWnd" | "Shell_SecondaryTrayWnd") { push(Ev::TaskbarShown); }
    push(if e == EVENT_SYSTEM_FOREGROUND { Ev::Front } else { Ev::Wins });
}

thread_local!(static UNSEEN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });
/// Pendant un direct, une nouvelle fenêtre naît cachée : `hide` montre ensuite ce qui n'est pas perso.
pub fn unseen(on: bool) { UNSEEN.set(on); }
/// La fenêtre reste à l'écran, mais ni une capture ni un direct ne la voit.
pub fn hide(h: HWND, on: bool) { if let Err(e) = unsafe { SetWindowDisplayAffinity(h, if on { WDA_EXCLUDEFROMCAPTURE } else { WDA_NONE }) } { log(&format!("direct : fenêtre encore visible à l'image ({e})")); } }
pub fn create(class: PCWSTR, ex: WINDOW_EX_STYLE) -> Option<HWND> {
    let h = unsafe { CreateWindowExW(ex, class, w!("AyBar 2"), WS_POPUP, 0, 0, 1, 1, None, None, Some(GetModuleHandleW(None).ok()?.into()), None).ok() }?;
    if UNSEEN.get() { hide(h, true); }
    Some(h)
}
/// Envoie l'image à l'écran, à la position (x, y) en pixels.
pub fn present(h: HWND, c: &Canvas, x: i32, y: i32, ph: i32, alpha: f32) {
    unsafe {
        let b = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, SourceConstantAlpha: (alpha.clamp(0., 1.) * 255.) as u8, AlphaFormat: AC_SRC_ALPHA as u8, ..Default::default() };
        let _ = UpdateLayeredWindow(h, None, Some(&POINT { x, y }), Some(&SIZE { cx: c.pw, cy: ph.min(c.ph) }), Some(c.dc), Some(&POINT::default()), COLORREF(0), Some(&b), ULW_ALPHA);
    }
}

/// Une fenêtre dessinée : barre, panneau ou infobulle.
pub struct View { pub h: HWND, pub c: Option<Canvas>, pub m: Mem, pub mouse: Option<(f32, f32)>, pub down: bool, pub hits: Vec<Hit>, pub dirty: bool, pub busy: bool, pub scale: f32, pub last: Instant }
impl View {
    pub fn new(h: HWND, scale: f32) -> View { View { h, c: None, m: Mem::default(), mouse: None, down: false, hits: vec![], dirty: true, busy: false, scale, last: Instant::now() } }
    pub fn at(&self, p: (f32, f32)) -> Option<&Hit> { self.hits.iter().rev().filter(|h| !matches!(h.act, Act::Scroll(_))).find(|h| h.r.has(p)) }
    fn dt(&mut self) -> f32 { let d = if self.busy { self.last.elapsed().as_secs_f32() } else { 0.008 }; self.last = Instant::now(); d }
}
impl Drop for View { fn drop(&mut self) { unsafe { let _ = DestroyWindow(self.h); } } }

pub struct Bar { pub v: View, pub mon: isize, pub screen: RECT, pub work: RECT, pub full: bool, /// Montrée par-dessus un plein écran.
    pub peek: bool, pub hidden: bool, pub away: bool, /// Place réservée au bord, en pixels (0 : aucune), et essais pour la reprendre.
    pub reserved: i32, pub top: bool, pub tries: u32, pub r: R }
/// Panneau ouvert. `x` : centre de la tuile, en pixels de l'écran.
pub struct Pop { pub v: View, pub p: Panel, pub x: i32, pub bar: usize, pub height: f32, pub closing: bool, pub since: Instant, /// Bouton choisi avec Tab.
    pub tab: Option<usize>, /// Épinglé, et coin de sa fenêtre à l'écran.
    pub stuck: bool, pub at: (i32, i32) }
/// Place la plus proche de `at` où un panneau de cette taille tient sur un écran. `m` : marge de son ombre.
fn inside(at: (i32, i32), (w, h): (i32, i32), m: i32) -> (i32, i32) {
    let mut i = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    unsafe { let _ = GetMonitorInfoW(MonitorFromPoint(POINT { x: at.0 + w / 2, y: at.1 + h / 2 }, MONITOR_DEFAULTTONEAREST), &mut i); }
    let s = i.rcMonitor;
    (at.0.min(s.right - w + m).max(s.left - m), at.1.min(s.bottom - h + m).max(s.top - m))
}
/// Bulle au-dessus d'une tuile : son nom, ou les aperçus des fenêtres d'une app.
pub struct Tip { pub v: View, pub text: String, pub thumbs: Vec<isize>, pub x: i32, /// Bouton d'un panneau : son haut et son bas à l'écran.
    pub y: Option<(i32, i32)>, pub bar: usize }
/// Marge transparente autour des panneaux, pour l'ombre.
pub const M: f32 = 26.;

/// Zone de l'écran laissée aux fenêtres agrandies.
pub fn work_of(mon: isize) -> Option<RECT> {
    let mut i = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    unsafe { GetMonitorInfoW(HMONITOR(mon as _), &mut i) }.as_bool().then_some(i.rcWork)
}
pub fn screens(all: bool) -> Vec<(isize, RECT, RECT, bool, f32)> {
    unsafe extern "system" fn each(m: HMONITOR, _: HDC, _: *mut RECT, l: LPARAM) -> BOOL { (*(l.0 as *mut Vec<HMONITOR>)).push(m); TRUE }
    let mut l: Vec<HMONITOR> = vec![];
    unsafe { let _ = EnumDisplayMonitors(None, None, Some(each), LPARAM(&mut l as *mut _ as isize)); }
    let mut o: Vec<_> = l.into_iter().filter_map(|m| unsafe {
        let mut i = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        if !GetMonitorInfoW(m, &mut i).as_bool() { return None; }
        let (mut dx, mut dy) = (96, 96);
        let _ = GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut dx, &mut dy);
        Some((m.0 as isize, i.rcMonitor, i.rcWork, i.dwFlags & 1 == 1, dx as f32 / 96.))
    }).collect();
    o.sort_by_key(|s| !s.3);
    if !all { o.truncate(1); }
    o
}

/// Essais automatiques (`AYBAR_ZONES=fichier`) : zones cliquables en pixels de l'écran, écrites à l'arrêt.
/// Pendant une animation, un fichier `.bouge` à côté dit qu'elles sont périmées.
fn zones(core: &Core, busy: bool) {
    let Some(f) = std::env::var_os("AYBAR_ZONES") else { return };
    thread_local!(static MOVING: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) });
    let mark = std::path::PathBuf::from(&f).with_extension("bouge");
    if busy { if MOVING.replace(Some(true)) != Some(true) { let _ = std::fs::write(mark, ""); } return; }
    write_zones(core, f);
    if MOVING.replace(Some(false)) != Some(false) { let _ = std::fs::remove_file(mark); }
}
fn write_zones(core: &Core, f: std::ffi::OsString) {
    let mut o = String::new();
    let views = core.bars.iter().map(|b| ("barre", &b.v)).chain(core.pop.iter().map(|p| ("panneau", &p.v))).chain(core.parked.iter().map(|p| ("epingle", &p.v))).chain(core.tip.iter().map(|t| ("bulle", &t.v)));
    for (n, v) in views {
        let mut w = RECT::default();
        unsafe { let _ = GetWindowRect(v.h, &mut w); }
        for h in &v.hits { o += &format!("{n}\t{:?}\t{}\t{}\n", h.act, w.left + (h.r.cx() * v.scale) as i32, w.top + (h.r.cy() * v.scale) as i32); }
    }
    if let Some(t) = core.tip.as_ref().filter(|t| t.thumbs.is_empty()) { o += &format!("bulle\tTexte({})\t0\t0\n", t.text); }
    thread_local!(static LAST: std::cell::RefCell<String> = std::cell::RefCell::default());
    if LAST.with_borrow(|l| *l == o) { return; }
    let t = std::path::PathBuf::from(&f).with_extension("tmp");
    // l'essai lit parfois le fichier à cet instant : raté, on recommence au tour suivant
    if std::fs::write(&t, &o).and_then(|_| std::fs::rename(t, f)).is_ok() { LAST.set(o); }
}

impl Core {
    /// Dessine ce qui a changé. Vrai s'il reste une animation en cours.
    pub fn frame(&mut self) -> bool {
        let mut busy = false;
        let (th, fx) = (self.a.theme(), self.a.fx());
        // on règle la barre de relais : l'autre écran la montre, et son clic droit la règle aussi
        let preview = match self.pop.as_ref().filter(|p| !p.closing).map(|p| &p.p) {
            Some(Panel::Settings) => self.a.tab == 1 && self.a.cfg.all_screens && self.a.screens.len() > 1 && self.a.tile_screen == self.a.screens.len(),
            Some(Panel::Menu(_)) => self.a.preview,
            _ => false,
        };
        if preview != self.a.preview { self.a.preview = preview; for b in &mut self.bars { b.v.dirty = true; } }
        for b in &mut self.bars {
            // écran mis au noir par AyBar : personne ne la voit ; elle se redessine quand il se rallume
            let dark = self.a.screens.iter().any(|s| s.mon == b.mon && s.veil == 2);
            if b.hidden || dark || !(b.v.dirty || b.v.busy) { continue; }
            let s = b.v.scale;
            let (w, h) = ((b.screen.right - b.screen.left) as f32 / s, bar::window_h(&self.a.cfg.size));
            if b.v.c.as_ref().is_none_or(|c| c.scale != s || c.ph != (h * s).ceil() as i32 || c.pw != (w * s).ceil() as i32) { b.v.c = Canvas::new(&self.g, w, h, s).ok(); }
            let dt = b.v.dt();
            let v = &mut b.v;
            let Some(c) = v.c.as_mut() else { continue };
            c.begin();
            let mut u = Ui::new(c, th, &mut v.m, v.mouse, v.down, dt, fx);
            let (tiles, look) = self.a.cfg.look((b.screen.left, b.screen.top), b.full, self.a.relay_seen());
            b.r = bar::draw(&mut u, &self.a, &tiles, look, w, b.full, b.away);
            let (hits, bz) = (std::mem::take(&mut u.hits), u.busy);
            c.end();
            (v.hits, v.busy, v.dirty) = (hits, bz, false);
            // tant que la barre de Windows est là, on se pose juste au-dessus
            let zone = if self.a.cfg.replace { b.screen } else { b.work };
            let y = if self.a.cfg.top { zone.top } else { zone.bottom - c.ph };
            present(v.h, c, b.screen.left, y, c.ph, 1.);
            busy |= bz;
        }
        let mut draw = |p: &mut Pop| -> bool {
            if !(p.v.dirty || p.v.busy || p.closing) { return false; }
            let b = &self.bars[p.bar.min(self.bars.len() - 1)];
            let s = p.v.scale;
            let w = panels::width(&p.p, &self.a);
            // une note devient un dessin : le panneau change de largeur
            let pw = ((w + 2. * M) * s).ceil() as i32;
            if p.v.c.as_ref().is_none_or(|c| c.pw != pw) { p.v.c = Canvas::new(&self.g, w + 2. * M, 1100. + 2. * M, s).ok(); }
            let dt = p.v.dt();
            let v = &mut p.v;
            let Some(c) = v.c.as_mut() else { return true };
            let (mut open, mut bz) = (0., false);
            for turn in 0..3 { // la hauteur dépend du contenu : redessiné si elle a changé
                c.begin();
                let mut u = Ui::new(c, th, &mut v.m, v.mouse.map(|m| (m.0 - M, m.1 - M)), v.down, if turn == 0 { dt } else { 0. }, fx);
                u.seed(1, 0.);
                open = u.spring(1, if p.closing { 0. } else { 1. }, if p.closing { 46. } else { 30. }, if p.closing { 0. } else { 0.18 });
                let old = p.height;
                let mut h = old;
                let t = u.t;
                u.moved((M, M), |u| { u.c.shadow(r(0., 0., w, old), R_WIN, t.shadow, 20., 6.); h = panels::draw(u, &self.a, &p.p, old);
                    if sticks(&p.p) && !p.closing { panels::pin(u, w, p.stuck); }
                    if let Some(k) = p.tab.and_then(|i| u.hits.get(i)).map(|k| k.r) { u.c.stroke(k.pad(-1., -1.), R_CTL, t.accent, 2.); } });
                p.height = h;
                v.hits = std::mem::take(&mut u.hits);
                bz = u.busy;
                c.end();
                if (h - old).abs() < 0.5 { break; }
            }
            (v.busy, v.dirty) = (bz, false);
            let (pw, ph) = (c.pw, ((p.height + 2. * M) * s).ceil() as i32);
            let m = (M * s) as i32;
            let edge = (8. * s) as i32;
            let x = (p.x - pw / 2).clamp(b.work.left + edge - m, (b.work.right - edge - pw + m).max(b.work.left));
            let bar_h = ((bar::height(&self.a.cfg.size) + if b.full { 0. } else { bar::GAP } + 8.) * b.v.scale) as i32;
            let zone = if self.a.cfg.replace { b.screen } else { b.work };
            let slide = ((1. - open) * 14. * s) as i32;
            let y = if self.a.cfg.top { zone.top + bar_h - m - slide } else { zone.bottom - bar_h - ph + m + slide };
            // épinglé : là où on l'a mis, sans jamais sortir de l'écran
            let (x, y) = if p.stuck { inside(p.at, (pw, ph), m) } else { (x, y) };
            // écran débranché : montré ailleurs, sa vraie place est gardée pour son retour
            if !p.stuck { p.at = (x, y); }
            present(v.h, c, x, y, ph, open * 1.4);
            busy |= bz || p.closing;
            // plus haut que l'écran (petit portable) : tout le panneau rétrécit
            let fit = b.v.scale.min((zone.bottom - zone.top - bar_h - edge) as f32 / p.height.max(1.));
            if (fit - s).abs() > 0.01 { (v.scale, v.c, v.dirty) = (fit, None, true); busy = true; }
            p.closing && (open < 0.03 || fx == Fx::Off)
        };
        for p in &mut self.parked { draw(p); }
        let gone = self.pop.as_mut().is_some_and(draw);
        // les images copiées pèsent : relues à la prochaine ouverture
        if gone && self.pop.take().is_some_and(|p| p.p == Panel::Clip) && self.a.clips.is_some() && !self.parked.iter().any(|p| p.p == Panel::Clip) { self.a.clips = Some(vec![]); }
        if let Some(t) = &mut self.tip {
            if t.v.dirty { let b = &self.bars[t.bar.min(self.bars.len() - 1)]; draw_tip(t, b, &self.g, &self.a); }
        }
        busy
    }
}
pub const THUMB: (f32, f32) = (208., 124.);
fn draw_tip(t: &mut Tip, b: &Bar, g: &std::rc::Rc<Gfx>, a: &App) {
    let s = t.v.scale;
    let th = a.theme();
    let n = t.thumbs.len();
    let (w, h) = if n == 0 { (g.measure(&t.text, Font::Strong, 12.5).min(420.).ceil() + 28., 32.) } else { (n as f32 * (THUMB.0 + 10.) + 10., THUMB.1 + 46.) };
    let Ok(mut c) = Canvas::new(g, w, h, s) else { return };
    c.begin();
    let mut hits = vec![];
    {
        let mut u = Ui::new(&mut c, th, &mut t.v.m, t.v.mouse, t.v.down, 0.05, Fx::Off);
        u.c.rect(r(0., 0., w, h), if n == 0 { R_CTL } else { 0. }, if n == 0 { th.ink } else { th.bg });
        if n == 0 { u.c.text(&t.text, r(13., 0., w - 24., h), Font::Strong, 12.5, th.bg, Al::L); }
        for (i, id) in t.thumbs.iter().enumerate() {
            let k = r(10. + i as f32 * (THUMB.0 + 10.), 8., THUMB.0, THUMB.1 + 30.);
            let hot = u.hot(k);
            if hot || *id == a.active { u.c.rect(k.pad(-4., -3.), R_CTL, th.accent_soft.a(if hot { 1. } else { 0.55 })); }
            let title = a.wins.iter().find(|w| w.hwnd == *id).map(|w| w.title.clone()).unwrap_or_default();
            u.text(&title, r(k.x + 4., k.y, k.w - 36., 26.), Font::Strong, 12.5, th.ink);
            u.c.rect(r(k.x, k.y + 28., THUMB.0, THUMB.1), 6., th.sunk);
            u.hit(k, Act::Window(*id));
            u.icon_btn(r(k.right() - 26., k.y, 26., 26.), icons::X, "Fermer la fenêtre", Act::CloseWindow(*id));
        }
        hits.append(&mut u.hits);
    }
    c.end();
    let m = (8. * s) as i32;
    let x = (t.x - c.pw / 2).clamp(b.work.left + m, (b.work.right - c.pw - m).max(b.work.left));
    let zone = if a.cfg.replace { b.screen } else { b.work };
    let off = ((bar::height(&a.cfg.size) + if b.full { 0. } else { bar::GAP } + if n == 0 { 16. } else { 8. }) * s) as i32;
    let y = match t.y {
        // au-dessus du bouton, ou dessous s'il touche le haut de l'écran
        Some((top, bottom)) => { let g = (5. * s) as i32; if top - g - c.ph < zone.top { bottom + g } else { top - g - c.ph } }
        None => if a.cfg.top { zone.top + off } else { zone.bottom - off - c.ph },
    };
    unsafe {
        if n == 0 { present(t.v.h, &c, x, y, c.ph, 1.); let _ = ShowWindow(t.v.h, SW_SHOWNOACTIVATE); }
        else {
            let _ = SetWindowPos(t.v.h, Some(HWND_TOPMOST), x, y, c.pw, c.ph, SWP_NOACTIVATE | SWP_SHOWWINDOW);
            let dc = GetDC(Some(t.v.h));
            let _ = BitBlt(dc, 0, 0, c.pw, c.ph, Some(c.dc), 0, 0, SRCCOPY);
            ReleaseDC(Some(t.v.h), dc);
        }
    }
    (t.v.hits, t.v.dirty) = (hits, false);
    t.v.c = Some(c);
}
/// Fenêtre d'aperçus : miniatures vivantes fournies par Windows.
pub fn thumbs(t: &mut Tip) -> Vec<isize> {
    let s = t.v.scale;
    t.thumbs.iter().enumerate().filter_map(|(i, id)| unsafe {
        let th = DwmRegisterThumbnail(t.v.h, wins::hw(*id)).ok()?;
        let sz = DwmQueryThumbnailSourceSize(th).unwrap_or(SIZE { cx: 16, cy: 9 });
        let k = (THUMB.0 / sz.cx.max(1) as f32).min(THUMB.1 / sz.cy.max(1) as f32);
        let (w, h) = (sz.cx as f32 * k, sz.cy as f32 * k);
        let (x, y) = (10. + i as f32 * (THUMB.0 + 10.) + (THUMB.0 - w) / 2., 36. + (THUMB.1 - h) / 2.);
        let p = DWM_THUMBNAIL_PROPERTIES { dwFlags: DWM_TNP_RECTDESTINATION | DWM_TNP_VISIBLE | DWM_TNP_SOURCECLIENTAREAONLY, fVisible: TRUE, fSourceClientAreaOnly: FALSE, rcDestination: RECT { left: (x * s) as i32, top: (y * s) as i32, right: ((x + w) * s) as i32, bottom: ((y + h) * s) as i32 }, ..Default::default() };
        DwmUpdateThumbnailProperties(th, &p).ok()?;
        Some(th)
    }).collect()
}

const AGAIN: PCWSTR = w!("AyBar2.deja.la");
pub fn run(try_only: bool) -> Result<()> {
    unsafe {
        // une seule barre à la fois
        let one = CreateMutexW(None, false, w!("AyBar2.une.seule"))?;
        if GetLastError() == ERROR_ALREADY_EXISTS { let _ = CloseHandle(one); let _ = PostMessageW(Some(HWND_BROADCAST), RegisterWindowMessageW(AGAIN), WPARAM(0), LPARAM(0)); return Ok(()); }
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let _ = windows::Win32::System::Ole::OleInitialize(None);
        let i = GetModuleHandleW(None)?;
        for (n, st) in [(w!("AyBar2"), CS_DBLCLKS), (w!("AyBar2Apercu"), CS_DROPSHADOW)] {
            RegisterClassW(&WNDCLASSW { style: st, lpfnWndProc: Some(proc), hInstance: i.into(), lpszClassName: n, hCursor: LoadCursorW(None, IDC_ARROW)?, ..Default::default() });
        }
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(veil_proc), hInstance: i.into(), lpszClassName: w!("AyBar2Voile"), hbrBackground: HBRUSH(GetStockObject(BLACK_BRUSH).0), ..Default::default() });
        let hub = create(w!("AyBar2"), WS_EX_TOOLWINDOW).ok_or(Error::empty())?; // jamais montrée : reçoit les messages de Windows
        let _ = RegisterShellHookWindow(hub);
        SHELL.set((RegisterWindowMessageW(w!("SHELLHOOK")), RegisterWindowMessageW(w!("TaskbarCreated")), RegisterWindowMessageW(AGAIN), hub.0 as isize));
        for (a, b) in [(EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND), (EVENT_SYSTEM_MINIMIZESTART, EVENT_SYSTEM_MINIMIZEEND), (EVENT_SYSTEM_MOVESIZEEND, EVENT_SYSTEM_MOVESIZEEND), (EVENT_OBJECT_DESTROY, EVENT_OBJECT_HIDE), (EVENT_OBJECT_NAMECHANGE, EVENT_OBJECT_NAMECHANGE), (EVENT_OBJECT_CLOAKED, EVENT_OBJECT_UNCLOAKED)] {
            SetWinEventHook(a, b, None, Some(seen), 0, 0, WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS);
        }
        let door = crate::sys::install::door()?;
        let _ = ResetEvent(door);
        if crate::sys::install::begin() { return Ok(()); }
        let mut core = Core::new(hub, try_only)?;
        let timer = CreateWaitableTimerExW(None, None, CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, TIMER_ALL_ACCESS.0)?;
        log(&format!("AyBar {} lancé, {} écran(s)", env!("CARGO_PKG_VERSION"), core.bars.len()));
        let mut m = MSG::default();
        loop {
            let busy = core.frame();
            zones(&core, busy);
            let wait = if busy { 8 } else { core.sleep() };
            let due = -(wait as i64 * 10_000).max(1);
            let _ = SetWaitableTimer(timer, &due, 0, None, None, false);
            MsgWaitForMultipleObjectsEx(Some(&[timer, door]), INFINITE, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
            if WaitForSingleObject(door, 0) == WAIT_OBJECT_0 { core.end(false); return Ok(()); }
            IDLE.set(&mut core);
            while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() { let _ = TranslateMessage(&m); DispatchMessageW(&m); }
            IDLE.set(std::ptr::null_mut());
            if ENDED.get() { return Ok(()); }
            for e in Q.with_borrow_mut(std::mem::take) { if !core.event(e) { core.end(false); return Ok(()); } }
            core.tick();
        }
    }
}
