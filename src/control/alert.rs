//! Ce qu'AyBar surveille pour toi, sans tuile à lui : jeu qui rame, batteries, téléchargements, trajet habituel, pluie, jours à compter. Et les papiers.
use super::*;
use crate::core::{lag::{causes, Kind, Sample}, transit::{snag, Snag}};
use crate::sys::{paper, power::Cell, worker};

pub struct Alert { lag_at: Instant, power_at: Instant, /// Batteries faibles déjà dites ; déjà sonnées pendant un jeu.
    low: Vec<String>, beeped: Vec<String>, rain_at: i64, /// Souci de trajet déjà dit.
    trip: Vec<String> }
impl Alert { pub fn new() -> Alert { let n = Instant::now(); Alert { lag_at: n, power_at: n + Duration::from_secs(20), low: vec![], beeped: vec![], rain_at: 0, trip: vec![] } } }

impl Core {
    /// Annonce dans la barre ; un clic mène à `act`.
    pub(super) fn announce(&mut self, icon: char, title: &str, sub: &str, secs: f32, act: Act) {
        self.a.notice = Some((title.into(), sub.into(), self.a.clock + secs));
        self.a.notice_to = Some((title.into(), icon, act));
        self.dirty();
    }
    /// Barre cachée partout : une annonce ne serait vue de personne.
    fn unseen(&self) -> bool { self.bars.iter().all(|b| b.hidden) }
    /// Chaque seconde, même barre cachée.
    pub(super) fn alert_second(&mut self, now: Instant) {
        if self.playing() && self.alert.lag_at <= now {
            self.alert.lag_at = now + Duration::from_secs(60);
            worker::lag(&self.work, self.game_window(), self.a.net.wifi, true);
        }
        if self.alert.power_at <= now { self.alert.power_at = now + Duration::from_secs(300); worker::cells(&self.work); }
        if self.a.now.sec == 0 { let a = &mut self.a; let c = a.clock; a.got.retain(|g| c - g.1 < 3600.); self.recount(); }
        self.trip_second();
    }
    // ---------- pourquoi ça rame ----------
    /// Une partie commence. Quittée un instant puis reprise, elle garde ses mesures.
    pub(super) fn lag_reset(&mut self) { if self.a.lag.played.last().is_some_and(|s| self.a.unix - s.at > 600) { self.a.lag.played.clear(); } self.alert.lag_at = Instant::now() + Duration::from_secs(40); }
    pub(super) fn lagged(&mut self, mut s: Sample, played: bool) {
        s.screen = self.a.displays.list.iter().find_map(|d| Some((d.hz, d.faster()?)));
        let l = &mut self.a.lag;
        if played { l.played.push(s); if l.played.len() > 20 { l.played.remove(0); } return; }
        crate::sys::log(&format!("ça rame : {:?}", causes(std::slice::from_ref(&s)).iter().map(|c| c.kind).collect::<Vec<_>>()));
        (l.busy, l.res) = (false, Some((causes(&[s]), false)));
    }
    /// Ce qui a gêné la partie, pour le résumé d'après.
    pub(super) fn lag_said(&self) -> Option<String> { if self.a.lag.played.len() < 3 { return None; } causes(&self.a.lag.played).into_iter().find(|c| !matches!(c.kind, Kind::Card | Kind::Screen)).map(|c| c.title) }
    fn lag_go(&mut self, again: bool) {
        let now = self.a.unix;
        let l = &mut self.a.lag;
        l.open = true;
        // revenu du jeu pour regarder : ce qui compte, c'est pendant la partie
        let n = l.played.len();
        if !again && n >= 2 && now - l.played[n - 1].at < 600 { l.res = Some((causes(&l.played[n.saturating_sub(8)..]), true)); return; }
        if l.busy { return; }
        (l.busy, l.res) = (true, None);
        worker::lag(&self.work, 0, self.a.net.wifi, false);
    }
    // ---------- batteries ----------
    pub(super) fn powered(&mut self, l: Vec<Cell>) {
        self.alert.low.retain(|n| l.iter().any(|c| c.name == *n && (c.low() || c.level < 30)));
        let low = l.iter().find(|c| c.low() && !self.alert.low.contains(&c.name)).cloned();
        self.a.cells = l;
        let Some(c) = low else { return };
        if self.unseen() {
            // en plein jeu, un son bref ; l'annonce attend le retour de la barre
            if !self.alert.beeped.contains(&c.name) { crate::sys::chime::play(self.a.cfg.chime * 0.6); self.alert.beeped.push(c.name); }
            self.alert.power_at = self.alert.power_at.min(Instant::now() + Duration::from_secs(30));
            return;
        }
        self.alert.beeped.retain(|n| *n != c.name);
        self.alert.low.push(c.name.clone());
        self.announce(if c.pad { ic::GAME_CONTROLLER } else { ic::BATTERY_LOW }, &c.name, &format!("Batterie {}", c.said()), 20., Act::Open(Panel::Bluetooth));
    }
    // ---------- téléchargements et papiers ----------
    pub(super) fn arrived(&mut self, f: String) {
        if !self.a.cfg.got { return; }
        let c = self.a.clock;
        self.a.got.retain(|g| g.0 != f);
        self.a.got.push((f, c));
        if self.a.got.len() > 3 { self.a.got.remove(0); }
    }
    pub(super) fn papers(&mut self, join: bool, files: Vec<String>, r: paper::Done) {
        self.a.paper = false;
        let size = crate::app::size;
        let l = match r { Ok(l) => l, Err(e) => { self.announce(ic::FILE_PDF, if join { "PDF pas créé" } else { "Rien à alléger" }, &e, 10., Act::Open(Panel::Shelf)); return; } };
        let s = &mut self.a.cfg.shelf;
        if join { s.retain(|x| !files.contains(x)); s.insert(0, l[0].to.clone()); } else { for m in &l { if let Some(x) = s.iter_mut().find(|x| **x == m.from) { *x = m.to.clone(); } } }
        self.save();
        let (was, now) = l.iter().fold((0, 0), |s, m| (s.0 + m.was, s.1 + m.now));
        let sub = if join { format!("{} page{} · {}", l[0].pages, if l[0].pages > 1 { "s" } else { "" }, size(now as f64)) } else { format!("{} au lieu de {}", size(now as f64), size(was as f64)) };
        self.announce(ic::FILE_PDF, if join { "Ton PDF est prêt" } else { "C'est allégé" }, &sub, 10., Act::Open(Panel::Shelf));
    }
    // ---------- trajet habituel ----------
    /// Heure Unix du départ d'aujourd'hui, s'il est dans moins de trois quarts d'heure.
    fn leaving(&self, l: &crate::core::transit::Line) -> Option<i64> {
        let n = self.a.now;
        let m = l.leave.filter(|_| l.days >> n.day.weekday() & 1 == 1)?;
        let left = m as i64 - n.min as i64;
        (0..=45).contains(&left).then(|| self.a.unix - n.sec as i64 + left * 60)
    }
    pub(super) fn trip_near(&self) -> bool { self.a.cfg.transit.iter().any(|l| self.leaving(l).is_some()) }
    fn trip_second(&mut self) {
        if self.unseen() || crate::sys::devices::idle() > 60 || self.a.unix - self.a.transit.at > 240 { return; }
        let day = self.a.now.day.num();
        let found = self.a.cfg.transit.iter().find_map(|l| {
            let (at, s) = snag(l, self.a.line_passes(l), self.leaving(l)?)?;
            // un retard qui grandit se redit, pas une minute de plus
            let id = format!("{}{day}{at}{}", l.key(), match s { Snag::Off(_) => -1, Snag::Late(m) => m / 10 });
            (!self.alert.trip.contains(&id)).then(|| (id, l.short.clone(), at, s))
        });
        let Some((id, name, at, s)) = found else { return };
        self.alert.trip.push(id);
        let at = transit::hm(at);
        let (t, sub) = match s {
            Snag::Off(n) => (format!("{name} de {at} supprimé"), n.map_or("Pas de suivant annoncé".into(), |n| format!("Le suivant : {}", transit::hm(n)))),
            Snag::Late(m) => (format!("{name} de {at} en retard"), format!("{m} min de plus : tu peux partir plus tard")),
        };
        self.announce(ic::TRAIN, &t, &sub, 60., Act::Open(Panel::Transit));
    }
    // ---------- pluie, jours à compter ----------
    pub(super) fn rain(&mut self) {
        let a = &self.a;
        let Some(m) = a.weather.as_ref().and_then(|w| w.rain_in()).filter(|_| a.cfg.rain && a.unix - self.alert.rain_at > 3 * 3600) else { return };
        if self.unseen() || crate::sys::devices::idle() > 300 { return; }
        self.alert.rain_at = self.a.unix;
        self.announce(ic::CLOUD_RAIN, &format!("Pluie dans {m} min"), "Si tu sors, couvre-toi", 20., Act::Open(Panel::Weather));
    }
    /// Un événement déplacé garde son compte ; un jour passé s'en va.
    pub(super) fn recount(&mut self) {
        let a = &mut self.a;
        let today = a.now.day.num();
        let was = a.cfg.counts.clone();
        for (k, v) in &mut a.cfg.counts { if let Some(e) = a.cal.events.iter().filter(|e| e.key() == k && e.day.num() >= today).min_by_key(|e| e.day.num()) { *v = (e.title.clone(), e.day); } }
        a.cfg.counts.retain(|_, v| v.1.num() >= today);
        if a.cfg.counts != was { self.save(); self.dirty(); }
    }
    pub(super) fn alert_act(&mut self, act: Act, from: i32, bar: usize) {
        match act {
            Act::Lag => { if self.pop.as_ref().is_none_or(|p| p.p != Panel::Monitor) { self.open(Panel::Monitor, from, bar); } self.lag_go(false); }
            Act::LagAgain => self.lag_go(true),
            Act::LagBack => self.a.lag.open = false,
            Act::NoticeGo => { self.a.notice = None; if let Some((_, _, a)) = self.a.notice_to.take() { self.act(a, from, bar); } }
            Act::ShelfUp(i) => { if i > 0 && i < self.a.cfg.shelf.len() { self.a.cfg.shelf.swap(i, i - 1); self.save(); } self.open(Panel::Shelf, from, bar); }
            Act::GotItem(i) => { let Some((f, _)) = self.a.got.get(i).cloned() else { return }; self.close(); if !apps::run(&f, false) { self.a.notice = Some(("Fichier introuvable".into(), "Il a été déplacé ou supprimé".into(), self.a.clock + 6.)); } }
            Act::GotKeep(i) => if i < self.a.got.len() { let (f, _) = self.a.got.remove(i); self.shelve(f); },
            Act::Paper(join) => {
                let l: Vec<String> = self.a.cfg.shelf.iter().filter(|f| paper::kind(f).is_some()).cloned().collect();
                if self.a.paper || l.is_empty() { return; }
                self.a.paper = true;
                worker::papers(&self.work, join, l);
            }
            Act::TripOpen(i) => {
                let Some(l) = self.a.cfg.transit.get_mut(i) else { return };
                if l.leave.is_none() { (l.leave, l.days) = (Some(480), 0b11111); }
                self.a.trip = (self.a.trip != Some(i)).then_some(i);
                self.save();
            }
            Act::TripTime(i, d) => { if let Some(l) = self.a.cfg.transit.get_mut(i) { l.leave = Some((l.leave.unwrap_or(480) as i32 + d).rem_euclid(1440) as u32); } self.save(); }
            Act::TripDay(i, d) => { if let Some(l) = self.a.cfg.transit.get_mut(i) { l.days ^= 1 << d; } self.save(); }
            Act::TripOff(i) => { if let Some(l) = self.a.cfg.transit.get_mut(i) { (l.leave, l.days) = (None, 0); } self.a.trip = None; self.save(); }
            Act::PlanCount => { self.a.plan_count = !self.a.plan_count; self.a.focus = Some(Field::Plan); }
            _ => {}
        }
    }
}
