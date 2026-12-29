//! Panneaux épinglés : ils restent ouverts, au-dessus du reste, là où on les a mis.
use super::*;

fn mouse() -> (i32, i32) { let mut p = POINT::default(); unsafe { let _ = GetCursorPos(&mut p); } (p.x, p.y) }
impl Core {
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
    pub(super) fn carry_from(&mut self) { if let Some(p) = &self.pop { self.carry = Some((mouse(), p.at)); } }
    pub(super) fn carry_on(&mut self) {
        let (Some(((mx, my), (x, y))), Some(p)) = (self.carry, &mut self.pop) else { return };
        let m = mouse();
        p.at = (x + m.0 - mx, y + m.1 - my);
        p.v.dirty = true;
    }
    /// Retient les panneaux épinglés : ils reviennent au prochain lancement.
    pub(super) fn stuck_save(&mut self) {
        self.a.cfg.stuck = self.pop.iter().filter(|p| p.stuck).chain(&self.parked).filter_map(|p| Some((crate::app::tile_of(&p.p)?.to_string(), p.at.0, p.at.1))).collect();
        self.save();
    }
    pub(super) fn stuck_back(&mut self) {
        for (t, x, y) in self.a.cfg.stuck.clone() {
            let Some(p) = panel_of(&t).filter(|_| self.a.cfg.uses(&t) && !self.bars.is_empty()) else { continue };
            let Some(h) = create(w!("AyBar2"), WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST) else { continue };
            self.opened(&p);
            self.desk_opened(&p);
            self.parked.push(Pop { v: View::new(h, self.bars[0].v.scale), p, x, bar: 0, height: 320., closing: false, since: Instant::now(), tab: None, stuck: true, at: (x, y) });
            unsafe { let _ = ShowWindow(h, SW_SHOWNOACTIVATE); }
        }
        self.a.focus = None;
        self.stream_look();
        self.rewatch();
    }
}
