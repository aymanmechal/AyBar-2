//! Séries suivies, vocal des amis, mode soirée, bilan de la semaine.
use super::*;
use crate::sys::{ai::unix, discord, worker};

impl Core {
    /// Annonce qui n'est pas urgente : pas pendant la soirée, et jamais par-dessus une autre.
    fn tell(&mut self, title: String, sub: String) -> bool {
        if self.a.notice.is_some() || self.a.cfg.calm() || self.a.cfg.evening.on && self.a.cfg.evening.quiet { return false; }
        self.a.notice = Some((title, sub, self.a.clock + 15.));
        self.dirty();
        true
    }
    // ---------- séries ----------
    pub(super) fn series_second(&mut self, now: Instant) {
        if !self.a.cfg.uses("series") || self.a.cfg.series.is_empty() { return; }
        if self.fun.series_at <= now { self.series_soon(); }
        let t = self.a.unix;
        let Some((id, ep, name, what)) = self.a.cfg.series.iter().find_map(|s| s.out(t).filter(|e| e.id != s.told).map(|e| (s.id, e.id, s.name.clone(), format!("{} est sorti", e.label())))) else { return };
        if !self.tell(name, what) { return; }
        if let Some(s) = self.a.cfg.series.iter_mut().find(|s| s.id == id) { s.told = ep; }
        crate::core::series::sort(&mut self.a.cfg.series, t);
        self.save();
    }
    fn series_soon(&mut self) {
        self.fun.series_at = Instant::now() + Duration::from_secs(6 * 3600);
        let had = |id: i64| self.a.crests.contains_key(&crate::sys::series::poster(id));
        worker::series(&self.work, self.a.cfg.series.iter().map(|s| (s.id, !had(s.id))).collect());
    }
    pub(super) fn series_got(&mut self, l: Vec<(crate::core::series::Show, Vec<crate::core::series::Ep>)>) {
        // pas d'Internet : nouvel essai plus tôt
        if l.is_empty() { self.fun.series_at = Instant::now() + Duration::from_secs(300); return; }
        for (n, all) in l { self.a.episodes.insert(n.id, all); if let Some(s) = self.a.cfg.series.iter_mut().find(|s| s.id == n.id) { s.renew(n); } }
        crate::core::series::sort(&mut self.a.cfg.series, unix());
        self.save();
    }
    pub(super) fn series_find(&mut self) { let q = self.a.serie.text.trim().to_string(); if q.len() > 1 { (self.a.series, self.a.serie_busy) = (None, true); worker::series_find(&self.work, q); } }
    // ---------- vocal ----------
    pub(super) fn room_start(&self) { if let Some(k) = &self.a.cfg.room { let _ = self.work.voice.send(discord::Ask::Follow(k.id.clone())); } }
    /// Retient le salon où on est, et dit quand il se remplit sans nous.
    pub(super) fn room_seen(&mut self) {
        if let Some(k) = self.a.voice.room.clone().filter(|k| self.a.cfg.room.as_ref() != Some(k)) { self.a.cfg.room = Some(k); self.save(); }
        let v = &self.a.voice;
        let new = discord::gather(&mut self.fun.gathered, v.channel.is_some(), v.there.as_deref());
        if !new || !self.a.cfg.room_bell || !self.a.cfg.uses("discord") { return; }
        let l = v.there.as_deref().unwrap_or(&[]);
        let s = format!("{} {} en vocal", discord::names(l), if l.len() > 1 { "sont" } else { "est" });
        let k = self.a.cfg.room.as_ref().map(|k| k.name.clone()).unwrap_or_default();
        self.a.notice = None;
        self.tell(s, k);
    }
    // ---------- soirée ----------
    fn evening_go(&mut self, on: bool) {
        let e = &mut self.a.cfg.evening;
        e.on = on;
        let (screens, quiet, sound, level) = (e.screens, e.quiet, e.sound, e.level);
        if on {
            if sound { self.a.cfg.evening.vol = Some(self.a.audio.vol); self.a.audio.vol = level; let _ = self.work.ask.send(Ask::Volume(false, level)); }
            if quiet { worker::hush(&self.work); }
        } else {
            if let Some(v) = self.a.cfg.evening.vol.take() { self.a.audio.vol = v; let _ = self.work.ask.send(Ask::Volume(false, v)); }
            if let Some(p) = self.a.cfg.evening.profile.take() { worker::unhush(p); }
        }
        if screens { self.dim_others(on); }
        crate::sys::log(if on { "soirée : lancée" } else { "soirée : finie" });
        self.save();
    }
    pub(super) fn hushed(&mut self, p: Option<String>) {
        match p {
            Some(p) if self.a.cfg.evening.on => { self.a.cfg.evening.profile = Some(p); self.save(); }
            Some(p) if self.a.cfg.live.is_some() => { if let Some(l) = &mut self.a.cfg.live { l.profile = Some(p); } self.save(); }
            Some(p) if self.a.cfg.profile().is_some_and(|x| x.quiet) => { self.a.cfg.hushed.get_or_insert(p); self.save(); }
            // finie avant la réponse de Windows
            Some(p) => worker::unhush(p),
            None => crate::sys::log("soirée : Windows a refusé de couper les notifications"),
        }
    }
    /// En quittant, et au lancement après un arrêt brutal : le PC retrouve son état.
    pub(super) fn evening_end(&mut self) {
        let e = &mut self.a.cfg.evening;
        if !e.on { return; }
        e.on = false;
        let (vol, profile) = (e.vol.take(), e.profile.take());
        if let Some(v) = vol { if let Some(s) = crate::sys::audio::Sound::new() { s.set(false, v); } }
        if let Some(p) = profile { crate::sys::quiet::back(&p); }
        config::later(&config::dir().join("reglages.json"), &self.a.cfg);
    }
    // ---------- bilan ----------
    /// L'image du bilan, deux fois plus grande que dans le panneau pour rester nette.
    fn week_copy(&mut self) {
        let w = self.a.usage.week(self.a.monday(), self.a.cfg.day_end);
        let (iw, h) = (400., crate::panels::card_h(&w));
        let Ok(mut c) = Canvas::new(&self.g, iw + 32., h + 64., 2.) else { return };
        let mut m = Mem::default();
        c.begin();
        let mut u = Ui::new(&mut c, self.a.theme(), &mut m, None, false, 0., Fx::Off);
        let (t, all) = (u.t, r(0., 0., iw + 32., h + 64.));
        u.c.rect(all, 0., t.bg);
        crate::panels::card(&mut u, &self.a, r(16., 16., iw, h), &w);
        u.c.text("AyBar", r(16., h + 24., iw, 28.), Font::Title, 17., t.accent_ink, Al::M);
        c.end();
        self.a.copied = shell::copy_image(c.pw as u32, c.ph as u32, c.pixels());
    }
    pub(super) fn evening_act(&mut self, act: Act) {
        match act {
            Act::SeriesAdd(i) => {
                let Some(s) = self.a.series.take().and_then(|l| l.into_iter().nth(i)) else { return };
                self.a.serie.clear();
                self.a.focus = None;
                // les dates arrivent avec la lecture complète : elle dit ce qui était déjà sorti
                worker::series_follow(&self.work, s.id);
            }
            Act::SeriesOpen(id) => self.a.serie_open = (self.a.serie_open != Some(id)).then_some(id),
            Act::SeriesTry(t) => { self.a.serie.clear(); self.a.serie.insert(&t); self.series_find(); }
            Act::SeriesStep(id, by) => { let t = self.a.unix; if let (Some(s), Some(l)) = (self.a.cfg.series.iter_mut().find(|s| s.id == id), self.a.episodes.get(&id)) { s.step(l, by, t); } self.save(); }
            Act::SeriesDel(id) => { self.a.cfg.series.retain(|s| s.id != id); self.save(); }
            Act::SeriesSeen(id) => { let t = self.a.unix; if let Some(s) = self.a.cfg.series.iter_mut().find(|s| s.id == id) { if let Some(e) = s.out(t).map(|e| e.id) { (s.seen, s.told) = (e, e); } } crate::core::series::sort(&mut self.a.cfg.series, t); self.save(); }
            Act::RoomBell => { self.a.cfg.room_bell = !self.a.cfg.room_bell; self.save(); }
            Act::Evening(k) => {
                let e = &mut self.a.cfg.evening;
                match k {
                    "go" => { let on = !e.on; self.evening_go(on); return; }
                    "screens" => { e.screens = !e.screens; let (on, s) = (e.on, e.screens); if on { self.dim_others(s); } }
                    "quiet" => { e.quiet = !e.quiet; if e.on { if e.quiet { worker::hush(&self.work); } else if let Some(p) = e.profile.take() { worker::unhush(p); } } }
                    _ => { e.sound = !e.sound; if e.on { let v = if e.sound { e.vol = Some(self.a.audio.vol); Some(e.level) } else { e.vol.take() }; if let Some(v) = v { self.a.audio.vol = v; let _ = self.work.ask.send(Ask::Volume(false, v)); } } }
                }
                self.save();
            }
            Act::WeekGo(n) => { self.a.week = (self.a.week + n).clamp(-12, 0); self.a.copied = false; }
            Act::WeekCopy => self.week_copy(),
            _ => {}
        }
    }
    pub(super) fn series_followed(&mut self, s: crate::core::series::Show, l: Vec<crate::core::series::Ep>) {
        if self.a.cfg.series.iter().any(|x| x.id == s.id) { return; }
        self.a.episodes.insert(s.id, l);
        self.a.cfg.series.push(s.follow(unix()));
        crate::core::series::sort(&mut self.a.cfg.series, unix());
        self.save();
    }
}
/// Séries relues quand ; le rassemblement en cours est déjà annoncé.
pub struct Fun { series_at: Instant, gathered: bool }
impl Fun { pub fn new() -> Fun { Fun { series_at: Instant::now(), gathered: false } } }
