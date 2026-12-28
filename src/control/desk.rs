//! Le PC autour de la barre : écrans et mode cinéma, clavier, performances, temps d'écran.
use super::*;
use crate::core::usage::Usage;
use crate::sys::devices::{self, Light};

/// Film ou jeu en plein écran : fenêtre, son écran, et depuis quand.
struct Film { h: isize, mon: isize, at: Instant }
pub struct Desk { veils: Vec<Veil>, /// Choix fait à la main, par écran.
    hand: Vec<(isize, u8)>, film: Option<Film>, /// Écrans rallumés d'un clic pendant ce film.
    woken: Vec<isize>, count_at: Instant, saved_at: Instant, counted: bool }
impl Desk { pub fn new() -> Desk { Desk { veils: vec![], hand: vec![], film: None, woken: vec![], count_at: Instant::now(), saved_at: Instant::now(), counted: false } }
    /// Une fenêtre en plein écran est au premier plan.
    pub fn in_front(&self) -> bool { self.film.as_ref().is_some_and(|f| f.h == wins::front()) } }
fn usage_file() -> std::path::PathBuf { config::dir().join("temps.json") }

impl Core {
    pub(super) fn desk_screens(&mut self) {
        let old = std::mem::take(&mut self.a.screens);
        self.a.screens = screens(true).into_iter().map(|s| Screen { mon: s.0, at: (s.1.left, s.1.top), main: s.3, size: (s.1.right - s.1.left, s.1.bottom - s.1.top), light: old.iter().find(|o| o.mon == s.0).and_then(|o| o.light), veil: 0 }).collect();
        self.desk.veils.clear();
        self.desk.hand.retain(|h| self.a.screens.iter().any(|s| s.mon == h.0));
        self.veil();
    }
    pub(super) fn desk_start(&mut self) {
        let v1 = std::path::PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join("AyBar").join("screentime.json");
        self.a.usage = config::read(&usage_file()).or_else(|| Some(Usage::from_v1(&config::read(&v1)?, self.a.cfg.day_end))).unwrap_or_default();
        // plan d'alimentation resté sur « Performances élevées » après un arrêt brutal
        if let Some(p) = self.a.cfg.plan.take() { devices::unboost(&p); self.save(); }
    }
    pub(super) fn desk_opened(&mut self, p: &Panel) {
        match p {
            Panel::Screens => { let _ = self.work.light.send(Light::Read(self.a.screens.iter().map(|s| s.mon).collect())); }
            Panel::System => { self.a.lang = devices::keyboard(self.last()); if self.a.audio.name.contains("AirPods") { pods(&self.work); } }
            Panel::Sound => if self.a.audio.name.contains("AirPods") { pods(&self.work); },
            Panel::Time => self.a.use_day = crate::core::usage::today(self.a.now.day, self.a.now.min, self.a.cfg.day_end),
            _ => {}
        }
    }
    /// Dernière fenêtre utilisée : la fenêtre active est peut-être un panneau d'AyBar.
    fn last(&self) -> isize { self.a.recent.iter().rev().find(|h| self.a.wins.iter().any(|w| w.hwnd == **h)).copied().unwrap_or(self.a.active) }
    pub(super) fn desk_second(&mut self, now: Instant) {
        // plein écran : gardé tant que cette fenêtre remplit son écran, même si on clique ailleurs
        if self.desk.film.as_ref().is_some_and(|f| wins::fills(f.h) != Some(f.mon)) { self.desk.film = None; self.desk.woken.clear(); }
        if self.desk.film.is_none() { let h = wins::front(); if let Some(mon) = wins::fills(h) { self.desk.film = Some(Film { h, mon, at: now }); self.desk.woken.clear(); } }
        self.veil();
        self.listen();
        if now >= self.desk.count_at { self.desk.count_at = now + Duration::from_secs(5); self.count(); }
        if self.desk.counted && self.desk.saved_at.elapsed() > Duration::from_secs(60) { self.save_usage(); }
    }
    fn count(&mut self) {
        // plus personne depuis 5 minutes : rien n'est compté, sauf pendant un film ou un jeu
        if devices::idle() > 300 && self.desk.film.is_none() { return; }
        let f = wins::front();
        let exe = self.a.wins.iter().find(|w| w.hwnd == f).map(|w| w.exe.clone()).unwrap_or_default();
        if exe.is_empty() || !self.a.cfg.uses("time") { return; }
        self.a.usage.add(self.a.now.day, self.a.now.min, self.a.cfg.day_end, &exe, 5);
        self.desk.counted = true;
    }
    fn save_usage(&mut self) { if std::mem::take(&mut self.desk.counted) { config::write(&usage_file(), &self.a.usage); } self.desk.saved_at = Instant::now(); }

    /// Met les voiles d'accord avec le choix fait à la main et le film en cours.
    fn veil(&mut self) {
        let auto = if self.a.cfg.film == "noir" { 2 } else { 1 };
        let film = self.desk.film.as_ref().filter(|f| self.a.cfg.cinema && f.at.elapsed() > Duration::from_secs(3)).map(|f| f.mon);
        let mut changed = false;
        for s in &mut self.a.screens {
            let hand = self.desk.hand.iter().find(|h| h.0 == s.mon).map(|h| h.1);
            let want = hand.unwrap_or(match film { Some(m) if m != s.mon && !self.desk.woken.contains(&s.mon) => auto, _ => 0 });
            if want == s.veil && self.desk.veils.iter().any(|v| v.mon == s.mon) == (want > 0) { continue; }
            self.desk.veils.retain(|v| v.mon != s.mon);
            s.veil = want;
            changed = true;
            if want > 0 { if let Some(b) = screens(true).into_iter().find(|b| b.0 == s.mon) { self.desk.veils.extend(Veil::new(s.mon, b.1, want, self.a.cfg.dim)); } }
        }
        if !changed { return; }
        // le panneau reste au-dessus du voile
        if let Some(p) = &self.pop { unsafe { let _ = SetWindowPos(p.v.h, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE); } }
        self.dirty();
    }
    pub(super) fn redim(&mut self) { for v in &self.desk.veils { v.dim(self.a.cfg.dim); } }
    pub(super) fn unveil(&mut self, h: isize) {
        let Some(mon) = self.desk.veils.iter().find(|v| v.h.0 as isize == h).map(|v| v.mon) else { return };
        self.desk.hand.retain(|x| x.0 != mon);
        self.desk.woken.push(mon);
        self.veil();
    }
    pub(super) fn desk(&mut self, a: Act) {
        match a {
            Act::Device(id) => { for l in [&mut self.a.audio.outs, &mut self.a.audio.mics] { if l.iter().any(|d| d.0 == id) { for d in l { d.2 = d.0 == id; } } } let _ = self.work.ask.send(Ask::Device(id)); }
            Act::Veil(mon, mode) => { self.desk.hand.retain(|x| x.0 != mon); if mode > 0 { self.desk.hand.push((mon, mode)); } else { self.desk.woken.push(mon); } self.veil(); }
            Act::VeilAll => {
                let on = self.a.screens.iter().any(|s| s.veil > 0);
                let mode = if self.a.cfg.film == "noir" { 2 } else { 1 };
                self.desk.hand = if on { self.desk.woken = self.a.screens.iter().map(|s| s.mon).collect(); vec![] } else { self.a.screens.iter().filter(|s| !s.main).map(|s| (s.mon, mode)).collect() };
                self.veil();
            }
            Act::Lang => { let h = self.last(); self.a.lang.0 = devices::next_keyboard(h); }
            Act::Boost => {
                match self.a.cfg.plan.take() {
                    Some(p) => devices::unboost(&p),
                    None => { self.a.cfg.plan = devices::boost(); if self.a.cfg.plan.is_none() { crate::sys::log("performances élevées : plan absent de ce PC"); } }
                }
                self.save();
            }
            _ => {}
        }
    }
    pub(super) fn desk_end(&mut self) {
        self.desk.veils.clear();
        self.save_usage();
        if let Some(p) = self.a.cfg.plan.take() { devices::unboost(&p); config::write(&config::dir().join("reglages.json"), &self.a.cfg); }
    }
}
