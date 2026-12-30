//! Pendant qu'on joue : vocal en tout petit, clips d'OBS, réglages par jeu, heure d'arrêt. Et le rapport « Ça bug ».
use super::*;
use crate::core::config::{Before, Game};
use crate::sys::{ai::unix, worker};

#[derive(Default)]
pub struct Play { /// Prochaine lecture d'OBS ; jeu lancé dont les clips sont à vérifier.
    obs_at: Option<Instant>, /// Lectures de suite où OBS est bloqué : une seule peut être sa fermeture normale.
    stuck: u8, check: Option<Instant>, /// Vocal épinglé par un jeu, pas par la personne.
    pub(super) mini: bool, /// Le rappel d'arrêt a été montré pour cette partie.
    told: bool }

impl Core {
    // ---------- vocal en tout petit ----------
    /// Remplace le panneau Discord par sa version minuscule, ou l'inverse, sans changer de fenêtre.
    fn mini(&mut self, on: bool) {
        let Some(p) = &mut self.pop else { return };
        let was = p.height;
        (p.p, p.tab) = (if on { Panel::Voice } else { Panel::Discord }, None);
        (p.v.c, p.v.m, p.v.dirty) = (None, Mem::default(), true);
        p.stuck = true;
        // le bas du panneau ne bouge pas
        let h = if on { 60. } else { 400. };
        p.at.1 += ((was - h) * p.v.scale) as i32;
        self.play.mini = false;
        self.stream_look();
        self.stuck_save();
        self.rewatch();
    }
    // ---------- clips ----------
    pub(super) fn play_second(&mut self, now: Instant) {
        if self.a.cfg.uses("obs") {
            if self.play.obs_at.is_none_or(|t| t <= now) { self.play.obs_at = Some(now + Duration::from_secs(10)); worker::obs(&self.work); }
            if self.play.check.is_some_and(|t| t <= now) {
                self.play.check = None;
                if self.a.cfg.obs_alert && self.a.obs.read && !self.a.obs.live { self.say("Tes clips ne tournent pas", "Clique sur Clips pour les relancer"); }
            }
        }
        self.stop_step();
    }
    fn say(&mut self, t: &str, s: &str) { self.a.notice = Some((t.into(), s.into(), self.a.clock + 12.)); self.dirty(); }
    pub(super) fn obs_got(&mut self, s: crate::core::obs::State) {
        let old = std::mem::replace(&mut self.a.obs, s);
        let s = &self.a.obs;
        self.play.stuck = if s.stuck() { self.play.stuck.saturating_add(1) } else { 0 };
        if self.a.cfg.obs_alert && self.play.stuck == 2 { self.say("OBS est bloqué", "Tes clips ne tournent plus : clique sur Clips"); }
        let s = &self.a.obs;
        // fermé exprès : la personne le sait déjà
        if self.a.cfg.obs_alert && old.live && !s.live && !s.closed { let on = s.on; self.say("Tes clips sont arrêtés", if on { "Le tampon d'OBS ne tourne plus" } else { "OBS s'est arrêté tout seul" }); }
        if self.a.obs != old { self.dirty(); }
    }
    pub(super) fn obs_saved(&mut self, p: Option<String>) {
        self.a.obs_busy = false;
        self.play.obs_at = None;
        match p { Some(p) => { let n = p.rsplit(['/', '\\']).next().unwrap_or(&p).to_string(); self.a.obs.last = Some(p); self.say("Clip sauvé", &n); } None => self.say("OBS n'a pas sauvé le clip", "Vérifie le raccourci dans OBS") }
    }
    // ---------- réglages par jeu ----------
    /// Un jeu prend l'écran : il est retenu, et ses réglages sont mis.
    pub(super) fn rules_on(&mut self, h: isize) {
        self.play.told = false;
        self.play.check = Some(Instant::now() + Duration::from_secs(6));
        let exe = wins::exe_of(wins::pid(h));
        if exe.is_empty() { return; }
        let k = apps::key_of(&exe);
        let at = self.a.cfg.games.iter().position(|g| g.key == k);
        // le dernier joué en premier
        let g = match at { Some(i) => self.a.cfg.games.remove(i), None => Game { name: crate::sys::stats::nice(&exe), key: k, ..Default::default() } };
        self.a.cfg.games.insert(0, g.clone());
        self.a.cfg.games.truncate(30);
        let mut b = Before::default();
        if let Some(v) = g.vol { b.vol = Some(self.a.audio.vol); self.a.audio.vol = v; let _ = self.work.ask.send(Ask::Volume(false, v)); }
        if let Some((id, _)) = &g.out {
            // la sortie choisie est peut-être débranchée
            if self.a.audio.outs.iter().any(|o| o.0 == *id && !o.2) { b.out = self.a.audio.outs.iter().find(|o| o.2).map(|o| o.0.clone()); let _ = self.work.ask.send(Ask::Device(id.clone())); }
        }
        if b != Before::default() && self.a.cfg.before.is_none() { self.a.cfg.before = Some(b); }
        if g.mini && self.a.cfg.uses("discord") && !self.pop.iter().chain(&self.parked).any(|p| p.p == Panel::Voice) { self.mini_beside(); }
        self.save();
    }
    fn mini_beside(&mut self) {
        let game = wins::front_screen();
        let Some(s) = self.a.screens.iter().find(|s| s.mon != game) else { return };
        // en bas à droite de l'autre écran, au-dessus de la barre
        let at = (s.at.0 + s.size.0 - 420, s.at.1 + s.size.1 - 180);
        self.play.mini = self.park_new(Panel::Voice, at);
        self.stream_look();
        self.rewatch();
    }
    pub(super) fn rules_off(&mut self) {
        self.play.check = None;
        if std::mem::take(&mut self.play.mini) { self.parked.retain(|p| p.p != Panel::Voice); if self.pop.as_ref().is_some_and(|p| p.p == Panel::Voice) { self.pop = None; } self.rewatch(); }
        let Some(b) = self.a.cfg.before.take() else { return };
        if let Some(o) = b.out { let _ = self.work.ask.send(Ask::Device(o)); }
        if let Some(v) = b.vol { self.a.audio.vol = v; let _ = self.work.ask.send(Ask::Volume(false, v)); }
        self.save();
    }
    /// En quittant, et au lancement après un arrêt brutal : tout de suite, sans passer par le fil du son.
    pub(super) fn rules_end(&mut self) {
        let Some(b) = self.a.cfg.before.take() else { return };
        if let Some(s) = crate::sys::audio::Sound::new() {
            if let Some(o) = b.out { s.choose(&o); }
            if let Some(v) = b.vol { s.set(false, v); }
        }
        config::write(&config::dir().join("reglages.json"), &self.a.cfg);
    }
    fn game_set(&mut self, k: &str, what: &str) {
        let (vol, outs) = (self.a.audio.vol, self.a.audio.outs.clone());
        let Some(g) = self.a.cfg.games.iter_mut().find(|g| g.key == k) else { return };
        match what {
            "vol" => g.vol = if g.vol.is_some() { None } else { Some(vol) },
            "mini" => g.mini = !g.mini,
            // la suivante de la liste, puis « pas touchée »
            _ => { let i = g.out.as_ref().map_or(0, |o| outs.iter().position(|x| x.0 == o.0).map_or(outs.len(), |i| i + 1)); g.out = outs.get(i).map(|o| (o.0.clone(), o.1.clone())); }
        }
        self.save();
    }
    // ---------- « encore une et j'arrête » ----------
    fn stop_step(&mut self) {
        let (t, now) = (self.a.cfg.stop_at, self.a.unix);
        if t == 0 || now < t { return; }
        // oublié depuis longtemps : la soirée est finie
        if now - t > 4 * 3600 { self.a.cfg.stop_at = 0; self.save(); return; }
        // jamais au milieu d'une partie
        if self.play.told || self.desk.in_front() || self.pop.is_some() || self.bars.is_empty() { return; }
        self.play.told = true;
        let hm = |m: u32| format!("{}:{:02}", m / 60, m % 60);
        let it = |icon, label: String, act| Item { icon, label, act, danger: false };
        let l = vec![it(' ', format!("Tu voulais arrêter à {}", hm(shell::local(t).1)), Act::None), it(ic::MOON_STARS, "J'arrête là".into(), Act::StopIn(0)), it(ic::GAME_CONTROLLER, "Encore une, puis j'arrête".into(), Act::StopLater)];
        let b = &self.bars[0];
        let x = (b.screen.left + b.screen.right) / 2;
        self.show(Panel::Menu(l), x, 0);
        crate::sys::chime::play(self.a.cfg.chime * 0.5);
    }
    // ---------- rapport ----------
    fn report(&self) -> String {
        let a = &self.a;
        let env = |k: &str| std::env::var(k).unwrap_or_default();
        let log = std::fs::read(config::dir().join("aybar.log")).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
        let mut l: Vec<String> = log.lines().filter_map(|l| crate::core::report::clean(l, &env("USERPROFILE"), &env("USERNAME"))).collect();
        l.drain(..l.len().saturating_sub(45));
        let screens = a.screens.iter().map(|s| format!("{} × {}{}", s.size.0, s.size.1, if s.main { " (principal)" } else { "" })).collect::<Vec<_>>().join(", ");
        let yes = |b: bool| if b { "oui" } else { "non" };
        format!("AyBar {} · Windows {}\r\nCe qui s'est passé : {}\r\nÉcrans : {} · échelle {:.0} %\r\nRemplace la barre : {} · installé : {} · taille {} · en haut : {}\r\nTuiles : {}\r\nDiscord : {:?} · Twitch : {:?} · clips : {} · Internet : {}\r\n\r\nJournal\r\n{}",
            env!("CARGO_PKG_VERSION"), shell::build(), if a.bug.text.trim().is_empty() { "(pas dit)" } else { a.bug.text.trim() }, screens, self.bars.first().map_or(1., |b| b.v.scale) * 100., yes(a.cfg.replace), yes(a.installed), a.cfg.size, yes(a.cfg.top), a.cfg.tiles.join(" "), a.voice.status, a.twitch.status, yes(a.obs.live), yes(a.net.on), l.join("\r\n"))
    }
    pub(super) fn play_act(&mut self, act: Act) {
        match act {
            Act::Mini(on) => self.mini(on),
            Act::ObsSave => if !self.a.obs_busy {
                if self.a.obs.live && !self.a.obs.keys.is_empty() { self.a.obs_busy = true; worker::obs_save(&self.work, self.a.obs.keys.clone()); }
            },
            Act::ObsStart => { worker::obs_start(&self.work, self.a.obs.profile.clone()); self.a.notice = Some(("OBS démarre".into(), "Tes clips suivent dans un instant".into(), self.a.clock + 8.)); self.play.obs_at = Some(Instant::now() + Duration::from_secs(6)); }
            Act::StopIn(m) => { self.a.cfg.stop_at = if m == 0 { 0 } else { unix() + m * 60 }; self.play.told = false; self.save(); if self.in_menu() { self.close(); } }
            Act::StopLater => { self.play.told = true; self.close(); }
            Act::GameOpen(k) => self.a.game_open = (self.a.game_open.as_ref() != Some(&k)).then_some(k),
            Act::GameSet(k, w) => self.game_set(&k, w),
            Act::Sky(i) => self.a.sky = i,
            Act::IdeaCopy => { shell::copy(&format!("Idée pour AyBar ({})\r\n{}", env!("CARGO_PKG_VERSION"), self.a.idea.text.trim())); self.a.copied = true; }
            Act::Report => { shell::copy(&self.report()); self.a.copied = true; }
            _ => {}
        }
    }
}
