//! Comptes Claude, petit chat et sauvegarde.
use super::*;
use crate::sys::{backup, claude, worker};
use std::path::PathBuf;

impl Core {
    pub(super) fn main_account(&self) -> PathBuf { self.a.cfg.claude.iter().find(|c| !c.hidden).map(|c| c.dir.clone()).unwrap_or_else(claude::home) }
    fn accounts_changed(&mut self) {
        let l = &self.a.cfg.claude;
        self.a.accounts.retain(|a| l.iter().any(|c| c.dir == a.dir && !c.hidden));
        self.a.accounts.sort_by_key(|a| l.iter().position(|c| c.dir == a.dir));
        self.ai_at = Instant::now();
        self.save();
    }
    pub(super) fn ai(&mut self, act: Act, from: i32, bar: usize) {
        match act {
            Act::Ai(d) => { if self.a.chat_with != d { self.a.chat_id.clear(); self.a.chat.clear(); self.a.chat_with = d; } self.open(Panel::Chat, from, bar); }
            Act::AiFirst(d) => { self.a.cfg.claude.sort_by_key(|c| c.dir != d); self.accounts_changed(); self.open(Panel::Ai, from, bar); }
            Act::AiHide(d) => { if let Some(c) = self.a.cfg.claude.iter_mut().find(|c| c.dir == d) { c.hidden = true; } self.accounts_changed(); self.open(Panel::Ai, from, bar); }
            Act::AiName(d) => {
                let i = self.a.cfg.claude.iter().position(|c| c.dir == d).unwrap_or(0);
                let own = if i == 0 { "Claude".into() } else { format!("Compte {}", i + 1) };
                self.a.rename.set(&self.a.accounts.iter().find(|a| a.dir == d).map_or(own.clone(), |a| a.name.clone()));
                self.a.rename.all();
                self.open(Panel::Name(format!("ia:{}", d.display()), own), from, bar);
                self.a.focus = Some(Field::Name);
            }
            Act::ChatModel(i) => { self.a.cfg.chat_model = claude::MODELS[i].1.into(); self.save(); }
            Act::AiShow => { for c in &mut self.a.cfg.claude { c.hidden = false; } self.accounts_changed(); self.open(Panel::Ai, from, bar); }
            Act::AiLogin(d) => { self.a.ai_login = Some(d.clone()); worker::login(&self.work, d); }
            Act::AiAdd => {
                let base = config::dir().join("claude");
                if let Some(d) = (2..).map(|i| base.join(format!("compte-{i}"))).find(|d| !d.exists() && !self.a.cfg.claude.iter().any(|c| c.dir == *d)) { self.a.ai_login = Some(d.clone()); worker::login(&self.work, d); }
            }
            Act::ChatStop => { claude::stop(); self.a.chat_busy = false; }
            Act::ChatNew => { if self.a.chat_busy { claude::stop(); } (self.a.chat_busy, self.a.focus) = (false, Some(Field::Chat)); self.a.chat.clear(); self.a.chat_id.clear(); self.a.chat_error.clear(); }
            Act::ChatCopy(i) => { if let Some(m) = self.a.chat.get(i) { shell::copy(&m.1); self.a.notice = Some(("Réponse copiée".into(), String::new(), self.a.clock + 3.)); } }
            Act::Export | Act::Import | Act::ShareBar => {
                // la sauvegarde contient aussi le dernier changement
                self.save_now();
                self.a.saved = None;
                worker::backup(&self.work, match act { Act::Export => backup::Do::Save, Act::Import => backup::Do::Load, _ => backup::Do::Share(self.a.screens.iter().find(|s| !s.main).map(|s| s.at)) });
            }
            Act::Install => { (self.a.cfg.login, self.save_at) = (true, Some(Instant::now())); self.save_now(); match crate::sys::install::install() { Ok(_) => self.quit = true, Err(e) => self.a.update = e } }
            Act::Update => { self.a.update = "Recherche…".into(); worker::update(&self.work); }
            Act::Relaunch => self.quit = crate::sys::install::restart(),
            _ => {}
        }
    }
    pub(super) fn updated(&mut self, r: std::result::Result<Option<String>, String>) {
        match r {
            Ok(Some(v)) => { self.a.update = format!("Version {v} prête"); self.a.notice = Some((self.a.update.clone(), "Au prochain démarrage d'AyBar".into(), self.a.clock + 10.)); self.a.ready = Some(v); }
            Ok(None) => self.a.update = "À jour".into(),
            Err(e) => { self.update_at = Instant::now() + Duration::from_secs(600); crate::sys::log(&format!("mise à jour : {e}")); self.a.update = e; }
        }
        self.dirty();
    }
    /// Cherche une version toutes les 4 heures ; l'installe quand personne n'est devant le PC.
    pub(super) fn upkeep(&mut self, now: Instant) {
        if !self.a.installed { return; }
        // `AYBAR_MAJ` : l'essai n'attend pas deux minutes
        if !self.settled && self.a.clock > if std::env::var_os("AYBAR_MAJ").is_some() { 20. } else { 120. } { self.settled = true; crate::sys::install::settled(); }
        if self.a.ready.is_none() { if now >= self.update_at { self.update_at = now + Duration::from_secs(4 * 3600); worker::update(&self.work); } return; }
        let calm = self.pop.is_none() && self.a.ring.is_none() && !self.a.timer.set() && !self.a.chat_busy && !self.more.stay && !self.bars.iter().any(|b| b.hidden);
        if calm && crate::sys::devices::idle() > 600 && crate::sys::install::restart() { self.quit = true; push(Ev::Work); }
    }
    pub(super) fn logged(&mut self, ok: bool) {
        let Some(d) = self.a.ai_login.take() else { return };
        if ok && !self.a.cfg.claude.iter().any(|c| c.dir == d) { self.a.cfg.claude.push(config::Claude { dir: d, ..Default::default() }); }
        if ok { self.accounts_changed(); } else { self.a.notice = Some(("Connexion pas terminée".into(), "Claude".into(), self.a.clock + 8.)); }
    }
    pub(super) fn chat_send(&mut self) {
        let t = self.a.chat_text.text.trim().to_string();
        if t.is_empty() || self.a.chat_busy { return; }
        if self.a.chat_with.as_os_str().is_empty() { self.a.chat_with = self.main_account(); }
        self.a.chat.push((true, t.clone()));
        self.a.chat_text.clear();
        self.a.chat_error.clear();
        self.a.chat_busy = true;
        worker::chat(&self.work, self.a.chat_with.clone(), self.a.cfg.chat_model.clone(), t, self.a.chat_id.clone());
    }
    pub(super) fn chat(&mut self, e: claude::Event) {
        // réponse arrêtée à la main : la suite est ignorée
        if !self.a.chat_busy { return; }
        match e {
            claude::Event::Session(s) => self.a.chat_id = s,
            claude::Event::Text(t) => match self.a.chat.last_mut() { Some((false, s)) => s.push_str(&t), _ => self.a.chat.push((false, t)) },
            claude::Event::End(e) => { self.a.chat_busy = false; self.a.chat_error = e.unwrap_or_default(); self.ai_at = Instant::now() + Duration::from_secs(5); }
        }
        if let Some(p) = &mut self.pop { p.v.dirty = true; }
    }
    pub(super) fn backup(&mut self, e: backup::Event) {
        match e {
            backup::Event::Saved(p) => self.a.saved = Some(format!("Enregistré : {}", p.rsplit('\\').next().unwrap_or(&p))),
            backup::Event::Bad(e) => self.a.saved = Some(e),
            backup::Event::Look(l, pins) => {
                let a = &mut self.a;
                a.undo = Some(Removed { what: "Barre changée", until: a.clock + 30., pins: a.cfg.pins.clone(), bars: (a.cfg.tiles.clone(), a.cfg.second.clone(), a.cfg.bars.clone()), deck: a.cfg.deck.clone(), teams: a.cfg.teams.clone(), feeds: a.cfg.feeds.clone(), todos: a.todos.clone(), alarms: a.alarms.clone(), postit: a.postit.text.clone(), all: Some(Box::new(a.cfg.clone())) });
                crate::core::share::wear(&mut a.cfg, *l, pins);
                self.screens();
                self.pins_changed();
                self.a.saved = Some("Barre reprise. « Annuler » est dans la barre".into());
            }
            backup::Event::Read(c, rest) => {
                // ce qui touche à Windows reste comme ici : un clic de trop ne doit pas remplacer la barre
                let keep = (self.a.cfg.replace, self.a.cfg.login, self.a.cfg.plan.take());
                self.a.cfg = *c;
                (self.a.cfg.replace, self.a.cfg.login, self.a.cfg.plan) = keep;
                for (n, v) in rest {
                    match n {
                        "taches.json" => if let Ok(l) = serde_json::from_value(v) { self.a.todos = l; },
                        "agenda.json" => if let Ok(l) = serde_json::from_value::<Vec<_>>(v) { crate::sys::cal::keep(&l); self.cal_soon(300); },
                        "pense-bete.json" => if let Some(s) = v.as_str() { self.a.postit.set(s); self.save_postit(); },
                        "temps.json" => if let Ok(u) = serde_json::from_value(v) { self.a.usage = u; self.usage_changed(); },
                        _ => if let Ok(l) = serde_json::from_value(v) { self.a.alarms = l; },
                    }
                }
                config::write(&more::alarms_file(), &self.a.alarms);
                (self.ai_at, self.wx_at, self.wall_at) = (Instant::now(), Instant::now(), Instant::now());
                self.a.rebuild();
                self.screens();
                self.save();
                self.a.saved = Some("Sauvegarde reprise".into());
            }
        }
        self.dirty();
    }
}
