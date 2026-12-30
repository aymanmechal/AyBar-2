//! Chaque app s'ouvre à sa place : la retenir, l'appliquer aux nouvelles fenêtres, la changer sur la carte des écrans.
use super::*;
use crate::core::places::{file, from_ini, snap, Place};
use crate::sys::{places, worker};
use windows::Win32::UI::Input::KeyboardAndMouse::{RegisterHotKey, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT};

impl Core {
    fn rule(&self, w: &Win) -> Option<usize> { self.a.cfg.places.iter().position(|p| p.fits(&w.app, &w.title)) }
    /// Ctrl+Alt+Maj+F retient, X oublie, R remet tout en place. Pris seulement quand la fonction sert.
    pub(super) fn place_keys(&mut self) {
        if self.a.cfg.places.is_empty() || std::mem::replace(&mut self.hot, true) { return; }
        for (i, k) in b"FXR".iter().enumerate() { unsafe { let _ = RegisterHotKey(Some(self.hub), i as i32 + 1, MOD_CONTROL | MOD_ALT | MOD_SHIFT | MOD_NOREPEAT, *k as u32); } }
    }
    /// Ctrl+Alt+Maj+T : lire un texte à l'écran.
    pub(super) fn text_key(&self) { unsafe { let _ = RegisterHotKey(Some(self.hub), 4, MOD_CONTROL | MOD_ALT | MOD_SHIFT | MOD_NOREPEAT, b'T' as u32); } }
    pub(super) fn place_key(&mut self, i: i32) {
        match i { 5 => self.profile_next(), 4 => self.read_text(), 1 => self.keep_place(wins::front()), 2 => { let f = wins::front(); if let Some(i) = self.a.wins.iter().find(|w| w.hwnd == f).and_then(|w| self.rule(w)) { self.forget_place(i); } } _ => self.all_places() }
    }
    /// Fenêtres apparues depuis la dernière lecture. L'app replace parfois la sienne juste après : deux passages.
    pub(super) fn place_new(&mut self, was: &[Win]) {
        let now = Instant::now();
        let new: Vec<(isize, usize)> = self.a.wins.iter().filter(|w| !was.iter().any(|o| o.hwnd == w.hwnd)).filter_map(|w| Some((w.hwnd, self.rule(w)?))).collect();
        for (h, i) in new {
            if self.a.wins.iter().any(|w| w.hwnd == h && self.expected(w)) { continue; } // un espace de travail s'en occupe
            if self.a.cfg.places[i].path.is_empty() { if let Some(w) = self.a.wins.iter().find(|w| w.hwnd == h) { self.a.cfg.places[i].path = w.exe.clone(); self.save(); } }
            for ms in [200, 900] { self.placing.push((now + Duration::from_millis(ms), h, self.a.cfg.places[i].clone(), true)); }
        }
    }
    pub(super) fn place_due(&mut self, now: Instant) {
        if self.placing.is_empty() { return; }
        let l: Vec<_> = self.placing.extract_if(.., |p| p.0 <= now).map(|p| (p.1, p.2, p.3)).collect();
        if !l.is_empty() { worker::place(l); }
    }
    /// Retient la place actuelle de cette fenêtre pour son app.
    pub(super) fn keep_place(&mut self, h: isize) {
        let Some(w) = self.a.wins.iter().find(|w| w.hwnd == h).cloned() else { return };
        let name = self.a.named(&w.key, &crate::sys::stats::nice(&w.exe));
        let Some(p) = places::read(&w, &name) else { return };
        match self.rule(&w) { Some(i) => self.a.cfg.places[i] = p, None => { self.a.cfg.places.push(p); self.a.cfg.places.sort_by_key(|p| p.name.to_lowercase()); } }
        self.a.place_sel = self.rule(&w);
        self.a.notice = Some((format!("{name} s'ouvrira ici"), "À cette place et à cette taille".into(), self.a.clock + 5.));
        self.place_keys();
        self.save();
        self.dirty();
    }
    fn forget_place(&mut self, i: usize) {
        if i >= self.a.cfg.places.len() { return; }
        let p = self.a.cfg.places.remove(i);
        self.a.place_sel = None;
        self.a.notice = Some((format!("{} : place oubliée", p.name), "Elle s'ouvrira où elle veut".into(), self.a.clock + 5.));
        self.save();
        self.dirty();
    }
    fn all_places(&mut self) {
        let l: Vec<_> = self.a.wins.iter().filter(|w| !w.min).filter_map(|w| Some((w.hwnd, self.a.cfg.places[self.rule(w)?].clone(), false))).collect();
        self.a.notice = Some((match l.len() { 0 => "Aucune fenêtre à ranger".into(), 1 => "1 fenêtre remise en place".into(), n => format!("{n} fenêtres remises en place") }, String::new(), self.a.clock + 4.));
        worker::place(l);
        self.dirty();
    }
    /// La place `i` a changé sur la carte : ses fenêtres ouvertes suivent.
    fn place_moved(&mut self, i: usize) {
        self.save();
        let Some(p) = self.a.cfg.places.get(i).cloned() else { return };
        worker::place(self.a.wins.iter().filter(|w| !w.min && p.fits(&w.app, &w.title)).map(|w| (w.hwnd, p.clone(), false)).collect());
    }
    fn screen_size(&self, at: (i32, i32)) -> Option<(i32, i32)> { self.a.screens.iter().find(|s| s.at.0.abs_diff(at.0) < 9 && s.at.1.abs_diff(at.1) < 9).map(|s| s.size) }
    /// Appui sur la carte : la fenêtre dessous, ou son coin pour l'agrandir.
    pub(super) fn map_down(&mut self, m: (f32, f32), r: R) {
        let k = crate::panels::map_scale(&self.a, r.w);
        let to = |i: usize| crate::panels::map_rect(&self.a, r, k, &self.a.cfg.places[i]);
        let n = self.a.cfg.places.len();
        let Some(i) = self.a.place_sel.into_iter().chain(crate::panels::map_order(&self.a).into_iter().rev()).find(|i| *i < n && to(*i).is_some_and(|b| b.has(m))) else { self.a.place_sel = None; return };
        let b = to(i).unwrap();
        self.a.place_sel = Some(i);
        let p = &self.a.cfg.places[i];
        self.map = Some((r, m, p.clone(), m.0 > b.right() - 12. && m.1 > b.bottom() - 12.));
    }
    pub(super) fn map_move(&mut self, m: (f32, f32)) {
        let (Some((r, from, was, grow)), Some(i)) = (self.map.clone(), self.a.place_sel) else { return };
        let k = crate::panels::map_scale(&self.a, r.w);
        let (dx, dy) = (((m.0 - from.0) / k) as i32, ((m.1 - from.1) / k) as i32);
        if dx.abs() + dy.abs() < 8 { return; }
        let mut p = Place { max: false, raw: false, ..was.clone() };
        if grow { p.size = (was.size.0 + dx, was.size.1 + dy); }
        else {
            // l'écran sous le milieu de la fenêtre
            let (x, y) = (was.screen.0 + was.at.0 + dx, was.screen.1 + was.at.1 + dy);
            let mid = (x + p.size.0 / 2, y + p.size.1 / 2);
            if let Some(s) = self.a.screens.iter().find(|s| (s.at.0..s.at.0 + s.size.0).contains(&mid.0) && (s.at.1..s.at.1 + s.size.1).contains(&mid.1)) { p.screen = s.at; }
            p.at = (x - p.screen.0, y - p.screen.1);
        }
        if let Some(s) = self.screen_size(p.screen) { (p.at, p.size) = snap(p.at, p.size, s, (7. / k) as i32, grow); }
        if let Some(q) = self.a.cfg.places.get_mut(i) { *q = p; }
        self.dirty();
    }
    pub(super) fn map_up(&mut self) -> bool {
        let Some((_, _, was, _)) = self.map.take() else { return false };
        if let Some(i) = self.a.place_sel { if self.a.cfg.places.get(i) != Some(&was) { self.place_moved(i); } }
        true
    }
    pub(super) fn place_act(&mut self, a: Act) {
        match a {
            Act::PlaceKeep(k) => { let h = self.a.recent.iter().rev().find(|h| self.a.wins.iter().any(|w| w.hwnd == **h && w.key == k)).copied().or_else(|| self.a.wins.iter().find(|w| w.key == k).map(|w| w.hwnd)); if let Some(h) = h { self.keep_place(h); }
                if self.pop.as_ref().is_some_and(|p| p.p != Panel::Places) { self.close(); } }
            Act::PlaceForget(i) => self.forget_place(i),
            Act::PlaceSel(i) => self.a.place_sel = if self.a.place_sel == Some(i) { None } else { Some(i) },
            Act::PlaceAll => self.all_places(),
            Act::PlaceTo(z) => {
                let Some(i) = self.a.place_sel else { return };
                let Some(s) = self.a.cfg.places.get(i).and_then(|p| self.screen_size(p.screen)) else { return };
                // la barre garde sa place en bas ou en haut
                let bar = self.bars.iter().find(|b| (b.screen.left, b.screen.top) == self.a.cfg.places[i].screen).map_or((0, 0), |b| (b.work.top - b.screen.top, b.screen.bottom - b.work.bottom));
                let (y, h, w) = (bar.0, s.1 - bar.0 - bar.1, s.0 / 2);
                let p = &mut self.a.cfg.places[i];
                (p.max, p.raw) = (z == 2, false);
                (p.at, p.size) = match z { 0 => ((0, y), (w, h)), 1 => ((w, y), (w, h)), _ => ((s.0 / 10, y + h / 10), (s.0 * 8 / 10, h * 8 / 10)) };
                self.place_moved(i);
            }
            Act::PlaceImport => {
                let Some((ini, link, _)) = self.a.script.take() else { return };
                let screens: Vec<_> = self.a.screens.iter().map(|s| (s.at, s.size)).collect();
                let mut n = 0;
                for mut p in from_ini(&places::text(&ini), &screens) {
                    if self.a.cfg.places.iter().any(|x| x.app == p.app) { continue; }
                    let win = self.a.wins.iter().find(|w| w.app == p.app).map(|w| w.exe.clone());
                    let mut l = vec![];
                    bar::flat(&self.a.cfg.pins, &mut l);
                    p.path = win.or_else(|| l.iter().map(|x| apps::key_of(&x.path)).find(|k| file(k) == p.app)).unwrap_or_default();
                    if !p.path.is_empty() { p.name = crate::sys::stats::nice(&p.path); }
                    self.a.cfg.places.push(p);
                    n += 1;
                }
                self.a.cfg.places.sort_by_key(|p| p.name.to_lowercase());
                // le script s'arrête et ne se relance plus ; il reste sur le disque, et se rend dans « Alléger ce PC »
                let id = format!("dir:{link}");
                if !self.a.cfg.cut.contains(&id) { self.a.cfg.cut.push(id.clone()); }
                crate::sys::light::set(&id, false);
                places::stop_script();
                self.a.notice = Some((format!("{n} places reprises"), "Ton script Fenetres est arrêté".into(), self.a.clock + 8.));
                self.place_keys();
                self.save();
            }
            _ => {}
        }
    }
}
