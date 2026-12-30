//! Espaces : les apps lancées et rangées, l'ambiance autour, et tout revient quand on quitte.
use super::*;
use crate::core::{deck::{Button, Live, Mood}, places::Place};
use crate::sys::{ai::unix, lueur, places, stats, worker};
use std::collections::VecDeque;

/// Lancement d'un espace en cours.
#[derive(Default)]
pub struct Stage { /// Fenêtres attendues : place, jusqu'à quand.
    wait: Vec<(Place, Instant)>, /// Déjà ouvertes avant, ou déjà placées.
    had: Vec<isize>, /// Une app après l'autre : celles qui restent, celle qu'on attend et jusqu'à quand.
    queue: VecDeque<Place>, gate: Option<(String, Instant)>, chain: bool, lost: Vec<String>, /// Lueur démarre : ce qu'il faudra lui demander.
    glow: Option<String> }
const MODES: [&str; 3] = ["ambilight", "static", "off"];
const PROFILES: [&str; 3] = ["leger", "equilibre", "cine"];
fn known(l: &[&'static str], s: &str) -> Option<&'static str> { l.iter().find(|x| **x == s).copied() }
fn fits(p: &Place, w: &Win) -> bool { p.fits(&w.app, &w.title) || (p.title.is_empty() && !p.path.is_empty() && w.key == apps::key_of(&p.path)) }
/// App ajoutée sans place : elle s'ouvre où elle veut.
fn fresh(name: &str, path: &str) -> Place {
    let k = apps::key_of(path);
    // app du Store : son programme porte presque toujours le nom qui suit le « ! »
    let app = match k.rsplit_once('!') { Some((_, n)) => format!("{n}.exe"), None => crate::core::places::file(&k) };
    // lanceur : la fenêtre appartient à un autre programme
    let app = if app == "ealauncher.exe" { "eadesktop.exe".into() } else { app };
    Place { app, name: name.into(), path: path.into(), ..Default::default() }
}
fn after(s: u64) -> Instant { Instant::now() + Duration::from_secs(s) }

impl Core {
    /// Fenêtres ouvertes, avec de quoi les relancer. Les réduites viennent après, et le restent.
    fn windows_now(&self) -> Vec<Place> {
        let mut l: Vec<Place> = self.a.wins.iter().filter_map(|w| {
            let mut p = places::read(w, &self.a.named(&w.key, &stats::nice(&w.exe)))?;
            if let Some(Slot::App { path, name, .. }) = self.a.slots.iter().find(|s| matches!(s, Slot::App { key, .. } if *key == w.key)) { (p.path, p.name) = (path.clone(), name.clone()); }
            p.low = w.min;
            Some(p)
        }).collect();
        l.sort_by_key(|p| p.low);
        l.truncate(12);
        l
    }
    /// Ambiance du moment, pour un nouvel espace : seulement ce qui sort de l'ordinaire.
    fn mood_now(&self) -> Mood {
        Mood { veil: self.a.screens.iter().filter(|s| !s.main).map(|s| s.veil).max().unwrap_or(0), glow: if self.a.lueur.lit() && self.a.lueur.mode == "ambilight" && self.a.lueur.profile == "cine" { "cine".into() } else { String::new() },
            panels: self.a.cfg.stuck.iter().filter(|s| crate::panels::PINS.iter().any(|p| p.0 == s.0)).cloned().collect(), quiet: false, chain: true, bar: String::new() }
    }
    pub(super) fn space_act(&mut self, act: Act, from: i32, bar: usize) {
        if matches!(act, Act::SpaceNew | Act::SpaceFrom(_)) {
            let (id, n) = (format!("r{}", unix()), self.a.cfg.deck.len());
            let model = if let Act::SpaceFrom(i) = act { crate::core::deck::MODELS.get(i) } else { None };
            let b = match model {
                Some(m) => Button { label: m.name.into(), icon: m.icon.into(), color: m.color.into(), wins: m.found(&self.a.index).into_iter().map(|(n, p, low)| Place { low, ..fresh(n, p) }).collect(), ..Default::default() },
                None => Button { label: "Mon espace".into(), icon: "ecran".into(), color: hex(FOLDERS[(n * 7) % FOLDERS.len()].0).to_hex(), wins: self.windows_now(), ..Default::default() },
            };
            self.a.cfg.deck.push(Button { id: id.clone(), mood: Some(model.map_or_else(|| self.mood_now(), |_| Mood { chain: true, ..Default::default() })), ..b });
            // panneaux posés un par un, chacun à la suite du précédent
            if let Some(m) = model.map(|m| m.mood()) {
                for i in 0..m.panels.len() {
                    let at = self.pin_at(&id);
                    if let Some(x) = self.button(&id).and_then(|b| b.mood.as_mut()) { x.panels.push((m.panels[i].0.clone(), at.0, at.1)); }
                }
                if let Some(x) = self.button(&id).and_then(|b| b.mood.as_mut()) { *x = Mood { panels: std::mem::take(&mut x.panels), ..m }; }
            }
            self.save();
            self.open(Panel::DeckEdit(id), from, bar);
            self.a.focus = Some(Field::DeckName);
            self.a.deck_name.all();
            return;
        }
        if let Act::SpaceTab(i) = act { (self.a.space_tab, self.a.focus) = (i, None); return; }
        let Some(Panel::DeckEdit(id)) = self.pop.as_ref().map(|p| p.p.clone()) else { return };
        let now = if act == Act::SpaceAgain { self.windows_now() } else { vec![] };
        let live = self.a.cfg.live.as_ref().is_some_and(|l| l.id == id);
        let found = if let Act::SpaceAdd(i) = act { self.a.space_found.get(i).cloned() } else { None };
        let at = self.pin_at(&id);
        let Some(b) = self.a.cfg.deck.iter_mut().find(|b| b.id == id) else { return };
        let mut m = b.mood.clone().unwrap_or_default();
        match act {
            Act::SpaceDel(i) if i < b.wins.len() => { b.wins.remove(i); }
            Act::SpaceUp(i) if i > 0 && i < b.wins.len() => b.wins.swap(i, i - 1),
            Act::SpaceLow(i) => if let Some(p) = b.wins.get_mut(i) { p.low = !p.low; },
            Act::SpaceAgain if !now.is_empty() => b.wins = now,
            Act::SpaceAdd(_) => {
                let Some((name, path)) = found else { return };
                b.wins.push(fresh(&name, &path));
                self.a.deck_value.clear();
                self.a.space_found.clear();
            }
            Act::SpaceBar(ref b) => m.bar = b.clone(),
            Act::SpaceVeil(v) => m.veil = v,
            Act::SpaceGlow(g) => m.glow = g.into(),
            Act::SpaceQuiet => m.quiet = !m.quiet,
            Act::SpaceChain => m.chain = !m.chain,
            Act::SpacePin(t) => if m.panels.iter().any(|p| p.0 == t) { m.panels.retain(|p| p.0 != t); } else { m.panels.push((t.into(), at.0, at.1)); },
            _ => return,
        }
        b.mood = Some(m.clone());
        // espace en cours : le réglage se voit tout de suite
        if live {
            match act {
                Act::SpaceBar(_) => { if let Some(b) = self.a.cfg.live.as_mut().map(|l| std::mem::take(&mut l.bar)).filter(|b| !b.is_empty()) { self.wear(&b); } self.bar_to(&m.bar); }
                Act::SpaceVeil(v) => self.dim_to(v),
                Act::SpaceGlow("") => self.glow_back(),
                Act::SpaceGlow(g) => self.glow_to(g),
                Act::SpaceQuiet if m.quiet => worker::hush(&self.work),
                Act::SpaceQuiet => if let Some(p) = self.a.cfg.live.as_mut().and_then(|l| l.profile.take()) { worker::unhush(p); },
                Act::SpacePin(t) => if m.panels.iter().any(|p| p.0 == t) { self.pins_on(&m); } else { self.pins_off(&[t.to_string()]); },
                _ => {}
            }
        }
        self.save();
    }
    /// Où poser le prochain panneau d'un espace : à la suite des autres, en haut de l'écran d'à côté.
    fn pin_at(&self, id: &str) -> (i32, i32) {
        let Some(s) = self.a.screens.iter().find(|s| !s.main).or(self.a.screens.first()) else { return (60, 60) };
        let k = self.bars.first().map_or(1., |b| b.v.scale);
        let l = self.a.cfg.deck.iter().find(|b| b.id == id).and_then(|b| b.mood.as_ref()).map(|m| m.panels.clone()).unwrap_or_default();
        let x: f32 = l.iter().filter_map(|p| panel_of(&p.0)).map(|p| (crate::panels::width(&p, &self.a) + 12.) * k).sum();
        (s.at.0 + 16 + (x as i32).min((s.size.0 - 420).max(0)), s.at.1 + 16)
    }
    /// Ce qui est tapé pour ajouter une app.
    pub(super) fn space_typed(&mut self) {
        let q = self.a.deck_value.text.trim().to_lowercase();
        self.a.space_found.clear();
        if q.is_empty() { return; }
        let mut l: Vec<(u32, &(String, String))> = self.a.index.iter().map(|x| (score(&x.0, &q), x)).filter(|x| x.0 > 0).collect();
        l.sort_by_key(|x| std::cmp::Reverse(x.0));
        self.a.space_found = l.into_iter().take(3).map(|x| x.1.clone()).collect();
    }
    // ---------- lancement ----------
    /// Lance ce qui manque, remet le reste en place, et installe l'ambiance. Déjà en cours : on le quitte.
    pub(super) fn space(&mut self, b: &Button) {
        if self.a.cfg.live.as_ref().is_some_and(|l| l.id == b.id) { self.space_quit(); return; }
        self.space_quit();
        let m = b.mood.clone().unwrap_or_default();
        self.stage = Stage { had: self.a.wins.iter().map(|w| w.hwnd).collect(), chain: m.chain, ..Default::default() };
        if m.changes() { self.mood_on(&b.id, &m); }
        let runs: Vec<String> = if b.wins.iter().any(|p| p.low) { stats::names().iter().map(|n| n.to_lowercase()).collect() } else { vec![] };
        let (mut used, mut here, mut todo) = (vec![], vec![], vec![]);
        for p in &b.wins {
            if let Some(w) = self.a.wins.iter().find(|w| !used.contains(&w.hwnd) && fits(p, w)) { used.push(w.hwnd); here.push((w.hwnd, p.clone(), false)); }
            // déjà en arrière-plan, sans fenêtre : c'est ce qu'on voulait
            else if !(p.low && runs.contains(&p.app)) { todo.push(p.clone()); }
        }
        worker::place(here);
        let sub = match todo.len() { 0 if b.wins.is_empty() => String::new(), 0 => "Tout est déjà ouvert".into(), 1 => "1 app à lancer".into(), n if m.chain => format!("{n} apps, l'une après l'autre"), n => format!("{n} apps à lancer") };
        self.a.notice = Some((name(b), sub, self.a.clock + 5.));
        crate::sys::log(&format!("espace : lancé, {} app(s) à ouvrir", todo.len()));
        if m.chain { self.stage.queue = todo.into(); self.space_next(); } else { for p in todo { self.start_app(p); } }
        self.save();
    }
    fn start_app(&mut self, p: Place) {
        // la demande d'autorisation de Windows ne passe devant que si AyBar y est
        let h = self.bars.first().map_or(0, |b| b.v.h.0 as isize);
        if h != 0 { wins::show(h); }
        worker::launch(&self.work, p, h);
    }
    fn space_next(&mut self) {
        while self.stage.gate.is_none() {
            let Some(p) = self.stage.queue.pop_front() else {
                if std::mem::take(&mut self.stage.chain) && self.stage.lost.is_empty() { self.a.notice = Some(("Tout est prêt".into(), String::new(), self.a.clock + 5.)); self.dirty(); }
                return;
            };
            // ouverte entre-temps par une autre app de l'espace
            if let Some(h) = self.a.wins.iter().find(|w| fits(&p, w)).map(|w| w.hwnd) { self.stage.had.push(h); worker::place(vec![(h, p, false)]); continue; }
            self.stage.gate = Some((p.app.clone(), after(180)));
            self.start_app(p);
        }
    }
    /// Windows a répondu : lancée, refusée ou introuvable.
    pub(super) fn launched(&mut self, p: Place, r: std::result::Result<(), bool>) {
        match r {
            Ok(()) => {
                if let Some(g) = self.stage.gate.as_mut().filter(|g| g.0 == p.app) { g.1 = after(25); }
                self.stage.wait.push((p, after(60)));
            }
            Err(no) => {
                crate::sys::log(&format!("espace : {} {}", p.app, if no { "refusée" } else { "introuvable" }));
                self.a.notice = Some((p.name.clone(), if no { "Pas lancée : tu as refusé" } else { "Introuvable" }.into(), self.a.clock + 8.));
                self.stage.lost.push(p.name);
                self.stage.gate.take_if(|g| g.0 == p.app);
                self.space_next();
            }
        }
        self.dirty();
    }
    pub(super) fn expected(&self, w: &Win) -> bool { self.stage.wait.iter().any(|x| fits(&x.0, w)) }
    /// Fenêtres d'un espace qui viennent d'arriver. Un écran de chargement ne compte pas : `read` ne le voit pas.
    pub(super) fn space_step(&mut self, now: Instant) {
        if self.stage.glow.is_some() && self.a.lueur.up { if let Some(g) = self.stage.glow.take() { self.glow_to(&g); } }
        self.stage.wait.retain(|x| x.1 > now);
        for w in if self.stage.wait.is_empty() { vec![] } else { self.a.wins.clone() } {
            if self.stage.had.contains(&w.hwnd) { continue; }
            let Some(i) = self.stage.wait.iter().position(|x| fits(&x.0, &w) && (x.0.low || places::read(&w, "").is_some())) else { continue };
            let p = self.stage.wait[i].0.clone();
            self.stage.had.push(w.hwnd);
            // réduite : sa vraie fenêtre arrive parfois après un écran d'accueil
            if p.low { self.stage.wait[i].1 = self.stage.wait[i].1.min(now + Duration::from_secs(12)); } else { self.stage.wait.remove(i); }
            for ms in if p.low { &[400, 1800][..] } else { &[150, 900, 2500][..] } { self.placing.push((now + Duration::from_millis(*ms), w.hwnd, p.clone(), false)); }
            if let Some(g) = self.stage.gate.as_mut().filter(|g| g.0 == p.app) { g.1 = now + Duration::from_millis(1500); }
        }
        if self.stage.gate.as_ref().is_some_and(|g| g.1 <= now) { self.stage.gate = None; self.space_next(); }
    }
    // ---------- ambiance ----------
    fn mood_on(&mut self, id: &str, m: &Mood) {
        self.a.cfg.live = Some(Live { id: id.into(), ..Default::default() });
        self.bar_to(&m.bar);
        if m.veil > 0 { self.dim_to(m.veil); }
        if !m.glow.is_empty() { self.glow_to(&m.glow); }
        if m.quiet { worker::hush(&self.work); }
        self.pins_on(m);
    }
    fn bar_to(&mut self, id: &str) {
        let was = self.a.cfg.profile.clone();
        if id.is_empty() || id == was { return; }
        self.wear(id);
        if self.a.cfg.profile == id { if let Some(l) = &mut self.a.cfg.live { l.bar = was; } }
    }
    /// Rend la barre d'avant l'espace. Changée à la main entre-temps, elle reste.
    fn bar_back(&mut self) {
        let Some(was) = self.a.cfg.live.as_mut().map(|l| std::mem::take(&mut l.bar)).filter(|b| !b.is_empty()) else { return };
        let ours = self.a.cfg.live.as_ref().and_then(|l| self.a.cfg.deck.iter().find(|b| b.id == l.id)).and_then(|b| b.mood.as_ref()).map(|m| m.bar.clone());
        if ours.is_none_or(|b| b == self.a.cfg.profile) { self.wear(&was); }
    }
    fn glow_to(&mut self, g: &str) {
        let l = &self.a.lueur;
        if !l.up {
            if l.installed { self.stage.glow = Some(g.into()); if let Some(e) = lueur::exe() { apps::run(&e.to_string_lossy(), false); } }
            return;
        }
        let was = (l.mode.clone(), l.profile.clone());
        if let Some(l) = self.a.cfg.live.as_mut().filter(|l| l.glow.is_none()) { l.glow = Some(was); }
        self.glow_send(if g == "off" { "off" } else { "ambilight" }, g);
    }
    fn glow_send(&mut self, mode: &str, profile: &str) {
        if let Some(m) = known(&MODES, mode) { self.more(Act::Lueur(lueur::Cmd::Mode(m)), 0, 0); }
        if let Some(p) = known(&PROFILES, profile) { self.more(Act::Lueur(lueur::Cmd::Profile(p)), 0, 0); }
    }
    fn glow_back(&mut self) { self.stage.glow = None; if let Some((m, p)) = self.a.cfg.live.as_mut().and_then(|l| l.glow.take()) { self.glow_send(&m, &p); } }
    fn pins_on(&mut self, m: &Mood) {
        for (t, x, y) in &m.panels {
            let Some(p) = panel_of(t).filter(|p| !self.panels().any(|q| q.stuck && q.p == *p)) else { continue };
            if self.pop.as_ref().is_some_and(|q| q.p == p) { self.close(); }
            if self.park_new(p, (*x, *y)) { if let Some(l) = &mut self.a.cfg.live { l.panels.push(t.clone()); } }
        }
        self.pinned();
    }
    fn pins_off(&mut self, l: &[String]) {
        let gone: Vec<Panel> = l.iter().filter_map(|t| panel_of(t)).collect();
        self.parked.retain(|q| !gone.contains(&q.p));
        if let Some(q) = self.pop.as_mut().filter(|q| q.stuck && gone.contains(&q.p)) { q.stuck = false; self.close(); }
        if let Some(k) = &mut self.a.cfg.live { k.panels.retain(|t| !l.contains(t)); }
        self.pinned();
    }
    fn pinned(&mut self) { self.stream_look(); self.rewatch(); self.stuck_save(); self.dirty(); }
    /// Un panneau de l'espace a été déplacé : il reviendra là.
    pub(super) fn space_moved(&mut self) {
        let c = &mut self.a.cfg;
        let Some(m) = c.live.as_ref().and_then(|l| c.deck.iter_mut().find(|b| b.id == l.id)).and_then(|b| b.mood.as_mut()) else { return };
        for p in &mut m.panels { if let Some(s) = c.stuck.iter().find(|s| s.0 == p.0) { (p.1, p.2) = (s.1, s.2); } }
    }
    /// Rend l'écran, les LED, les notifications et les panneaux. Les apps restent ouvertes.
    pub(super) fn space_quit(&mut self) {
        self.stage = Stage::default();
        let Some(l) = self.a.cfg.live.clone() else { return };
        self.glow_back();
        self.bar_back();
        self.pins_off(&l.panels);
        self.a.cfg.live = None;
        let b = self.a.cfg.deck.iter().find(|b| b.id == l.id).cloned().unwrap_or_default();
        if b.mood.as_ref().is_some_and(|m| m.veil > 0) { self.dim_to(0); }
        if let Some(p) = l.profile { worker::unhush(p); }
        self.a.notice = Some((format!("{} : quitté", name(&b)), "Tout est revenu comme avant".into(), self.a.clock + 5.));
        crate::sys::log("espace : quitté");
        self.save();
    }
    /// En quittant AyBar, et au lancement après un arrêt brutal.
    pub(super) fn space_end(&mut self) {
        let Some(l) = self.a.cfg.live.take() else { return };
        if let Some((m, p)) = &l.glow {
            if let Some(m) = known(&MODES, m) { lueur::send(&lueur::Cmd::Mode(m)); }
            if let Some(p) = known(&PROFILES, p) { lueur::send(&lueur::Cmd::Profile(p)); }
        }
        if let Some(p) = &l.profile { crate::sys::quiet::back(p); }
        self.a.cfg.stuck.retain(|s| !l.panels.contains(&s.0));
        if !l.bar.is_empty() { self.a.cfg.wear(&l.bar); }
        config::write(&config::dir().join("reglages.json"), &self.a.cfg);
    }
}
fn name(b: &Button) -> String { if b.label.is_empty() { "Espace".into() } else { b.label.clone() } }
