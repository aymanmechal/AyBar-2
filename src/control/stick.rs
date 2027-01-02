//! Panneaux épinglés : ils restent ouverts, au-dessus du reste, là où on les a mis.
use super::*;

/// Menu d'une icône cachée : son programme, l'heure du clic, et où il est affiché.
pub struct Stay { pid: u32, at: Instant, menus: Vec<RECT> }
fn has(r: &RECT, (x, y): (i32, i32)) -> bool { x >= r.left && x < r.right && y >= r.top && y < r.bottom }
fn mouse() -> (i32, i32) { let mut p = POINT::default(); unsafe { let _ = GetCursorPos(&mut p); } (p.x, p.y) }
/// Ce qu'un clic molette ouvre sans fermer le panneau.
fn opens(a: &Act, found: &[Found]) -> bool {
    match a { Act::Run(_) | Act::RunArgs(..) | Act::OpenUrl(_) | Act::ShelfItem(_) | Act::GotItem(_) => true, Act::Result(i) => matches!(found.get(*i), Some(Found::App { .. } | Found::File { .. })), _ => false }
}
impl Core {
    /// Clic molette dans un panneau : ouvre, et le panneau reste pour en ouvrir d'autres. Il se ferme quand la souris le quitte.
    pub(super) fn open_more(&mut self, act: Act, x: i32, bar: usize) {
        if !opens(&act, &self.a.found) { return; }
        self.linger = self.pop.as_ref().is_some_and(|p| !p.stuck);
        // app déjà ouverte : sa fenêtre, comme au clic normal
        if let Act::Run(p) = &act {
            let l: Vec<isize> = self.a.wins_of(&apps::key_of(p)).iter().map(|w| w.hwnd).collect();
            if !l.is_empty() { wins::show(self.a.recent.iter().rev().find(|h| l.contains(h)).copied().unwrap_or(l[0])); return; }
        }
        self.keep = true;
        self.act(act, x, bar);
        self.keep = false;
    }
    /// La souris quitte un panneau resté ouvert après un clic molette.
    pub(super) fn left_open(&mut self, h: isize) {
        let Some(p) = self.pop.as_ref().filter(|p| p.v.h.0 as isize == h && self.linger) else { return };
        let mut r = RECT::default();
        unsafe { let _ = GetWindowRect(p.v.h, &mut r); }
        let m = (M * p.v.scale) as i32;
        // une fenêtre qui s'ouvre peut faire croire à une sortie
        if has(&RECT { left: r.left + m, top: r.top + m, right: r.right - m, bottom: r.bottom - m }, mouse()) { return; }
        self.linger = false;
        // il a encore le clavier : il se fermera comme les autres, au clic ailleurs
        if wins::front() != h { self.close(); }
    }
    /// Clic droit sur une icône cachée : son menu s'ouvre, et le panneau reste pour en fermer d'autres.
    pub(super) fn tray_menu(&mut self, k: &str) {
        self.stay = Some(Stay { pid: 0, at: Instant::now(), menus: vec![] });
        let pid = crate::sys::tray::click(k, crate::sys::tray::Button::Right);
        match (pid, &mut self.stay) { (Some(p), Some(s)) => s.pid = p, _ => self.stay = None }
    }
    pub(super) fn stay_step(&mut self) {
        let Some(s) = &mut self.stay else { return };
        let l = crate::sys::tray::menus(s.pid);
        if !l.is_empty() { s.menus = l; return; }
        // le menu met parfois un instant à venir
        if s.menus.is_empty() && s.at.elapsed() < Duration::from_millis(1500) { return; }
        let (s, m) = (self.stay.take().unwrap(), mouse());
        let Some(h) = self.pop.as_ref().filter(|p| !p.closing).map(|p| p.v.h) else { return };
        let mut r = RECT::default();
        unsafe { let _ = GetWindowRect(h, &mut r); }
        // un choix dans le menu, ou un retour au panneau : il reste. Un clic ailleurs, ou une fenêtre ouverte par l'app : il se ferme
        let opened = { let f = wins::front(); wins::pid(f) == s.pid && self.a.wins.iter().any(|w| w.hwnd == f) };
        if !opened && (s.menus.is_empty() || s.menus.iter().chain([&r]).any(|r| has(r, m))) { wins::show(h.0 as isize); } else { self.close(); }
    }
    pub(super) fn stick(&mut self) {
        let Some(p) = &mut self.pop else { return };
        p.stuck = !p.stuck && sticks(&p.p);
        p.v.dirty = true;
        self.stuck_save();
    }
    /// On passe à autre chose : le panneau épinglé reste affiché, sans être le panneau ouvert.
    pub(super) fn park(&mut self) {
        let Some(mut p) = self.pop.take_if(|p| p.stuck) else { return };
        self.more_closed();
        (self.a.focus, self.a.editing, self.a.lift, p.tab) = (None, false, None, None);
        p.v.dirty = true;
        self.parked.push(p);
        self.rewatch();
        self.dirty();
    }
    /// Un clic sur un panneau épinglé : il redevient le panneau ouvert, et reçoit le clavier.
    pub(super) fn unpark(&mut self, h: isize) {
        let Some(i) = self.parked.iter().position(|p| p.v.h.0 as isize == h) else { return };
        let q = self.parked.remove(i);
        self.park();
        self.pop = Some(q);
        unsafe { let _ = SetFocus(Some(wins::hw(h))); }
        self.rewatch();
    }
    pub(super) fn carry_from(&mut self) { if let Some(p) = &self.pop { let mut w = RECT::default(); unsafe { let _ = GetWindowRect(p.v.h, &mut w); } self.carry = Some((mouse(), (w.left, w.top))); } }
    pub(super) fn carry_on(&mut self) {
        let (Some(((mx, my), (x, y))), Some(p)) = (self.carry, &mut self.pop) else { return };
        let m = mouse();
        p.at = (x + m.0 - mx, y + m.1 - my);
        p.v.dirty = true;
    }
    /// Retient les panneaux épinglés : ils reviennent au prochain lancement.
    pub(super) fn stuck_save(&mut self) {
        self.a.cfg.stuck = self.pop.iter().filter(|p| p.stuck).chain(&self.parked).filter(|p| p.p != Panel::Voice || !self.play.mini).filter_map(|p| Some((crate::app::tile_of(&p.p)?.to_string(), p.at.0, p.at.1))).collect();
        self.space_moved();
        self.save();
    }
    /// Ouvre un panneau déjà épinglé, sans lui donner le clavier.
    pub(super) fn park_new(&mut self, p: Panel, at: (i32, i32)) -> bool {
        let Some(h) = create(w!("AyBar2"), WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST) else { return false };
        self.opened(&p);
        self.desk_opened(&p);
        self.parked.push(Pop { v: View::new(h, self.bars.first().map_or(1., |b| b.v.scale)), p, x: at.0, bar: 0, height: 60., closing: false, since: Instant::now(), tab: None, stuck: true, at });
        unsafe { let _ = ShowWindow(h, SW_SHOWNOACTIVATE); }
        true
    }
    pub(super) fn stuck_back(&mut self) {
        for (t, x, y) in self.a.cfg.stuck.clone() {
            let Some(p) = panel_of(&t).filter(|_| self.a.cfg.uses(t.trim_end_matches("-mini")) && !self.bars.is_empty()) else { continue };
            self.park_new(p, (x, y));
        }
        self.a.focus = None;
        self.stream_look();
        self.rewatch();
    }
}
