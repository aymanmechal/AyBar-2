//! Profils de barre : passer de l'un à l'autre, et ce qui change avec.
use super::*;
use crate::core::profile::{Profile, BASES, HOME, MODELS};
use crate::sys::{ai::unix, worker};
use windows::Win32::UI::Input::KeyboardAndMouse::{RegisterHotKey, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT};

impl Core {
    /// Au lancement : un profil qui coupe les notifications les coupe encore.
    pub(super) fn profile_start(&mut self) {
        if self.a.cfg.profile().is_some_and(|p| p.quiet) && self.a.cfg.hushed.is_none() { worker::hush(&self.work); }
        self.profile_key();
    }
    /// En quittant AyBar, Windows retrouve ses notifications ; le profil, lui, reste choisi.
    pub(super) fn profile_end(&mut self) {
        let Some(p) = self.a.cfg.hushed.take() else { return };
        crate::sys::quiet::back(&p);
        config::later(&config::dir().join("reglages.json"), &self.a.cfg);
    }
    /// Ctrl+Alt+Maj+P : le profil suivant. Pris seulement quand il y en a.
    fn profile_key(&self) { if !self.a.cfg.profiles.is_empty() { unsafe { let _ = RegisterHotKey(Some(self.hub), 5, MOD_CONTROL | MOD_ALT | MOD_SHIFT | MOD_NOREPEAT, b'P' as u32); } } }
    pub(super) fn profile_next(&mut self) {
        let l = &self.a.cfg.profiles;
        if l.is_empty() { return; }
        let i = l.iter().position(|p| p.id == self.a.cfg.profile).map_or(0, |i| (i + 1) % l.len());
        let (id, name) = (l[i].id.clone(), l[i].name.clone());
        self.wear(&id);
        // au clavier, rien d'autre ne dit lequel vient d'arriver
        self.announce(crate::panels::deck_icon(&self.a.cfg.profiles[i].icon), &name, "Profil de barre", 3., Act::Open(Panel::Profile(id)));
    }
    pub(super) fn wear(&mut self, id: &str) {
        let old = self.a.cfg.profile().cloned().unwrap_or_default();
        if !self.a.cfg.wear(id) { return; }
        let new = self.a.cfg.profile().cloned().unwrap_or_default();
        // « Annuler » rendrait les tuiles de l'autre profil
        self.a.undo = None;
        self.quiet_to(old.quiet, new.quiet);
        if new.focus && !self.a.timer.set() { let tab = self.a.clock_tab; self.act(Act::Focus25, 0, 0); self.a.clock_tab = tab; }
        self.worn();
    }
    fn quiet_to(&mut self, was: bool, on: bool) {
        if on && !was { worker::hush(&self.work); }
        if was && !on { if let Some(p) = self.a.cfg.hushed.take() { worker::unhush(p); } }
    }
    /// La barre vient de changer d'un coup.
    fn worn(&mut self) { self.a.rebuild(); self.rewatch(); self.save(); self.dirty(); }
    pub(super) fn profile_act(&mut self, act: Act, from: i32, bar: usize) {
        let edit = |c: &mut Core, id: &str, f: &dyn Fn(&mut Profile)| { if let Some(p) = c.a.cfg.profiles.iter_mut().find(|p| p.id == id) { f(p); } };
        match act {
            Act::Profile(id) => { self.wear(&id); if self.in_menu() { self.close(); } }
            Act::Base(i) => {
                let (Some(b), has) = (BASES.get(i), self.a.pc()) else { return };
                // l'accueil se revoit plus tard : la barre d'avant se retrouve
                if self.a.installed { self.a.keep("Barre changée", 20., true); }
                self.a.cfg.base(b, has);
                self.worn();
            }
            Act::ProfileNew(_) | Act::ProfileBase(_) => {
                if self.a.cfg.profiles.len() >= crate::core::profile::MAX { return; }
                let id = format!("p{}", unix());
                let new = match act {
                    Act::ProfileBase(i) => BASES.get(i).map(|b| b.profile(self.a.pc())),
                    Act::ProfileNew(Some(i)) => MODELS.get(i).map(|m| m.profile(&self.a.cfg.pins)),
                    _ => None,
                };
                self.a.cfg.add_profile(id.clone(), new);
                self.profile_key();
                self.wear(&id);
                self.save();
                self.open(Panel::Profile(id), from, bar);
                self.a.focus = Some(Field::ProfileName);
                self.a.profile_name.all();
            }
            Act::ProfileDel(id) => {
                if self.a.cfg.profile == id { self.wear(HOME); }
                self.a.cfg.drop_profile(&id);
                for b in &mut self.a.cfg.deck { if let Some(m) = b.mood.as_mut().filter(|m| m.bar == id) { m.bar.clear(); } }
                self.save();
                self.act(Act::Tab(1), from, bar);
            }
            Act::ProfileSet(id, k) => {
                let was = self.a.cfg.profiles.iter().find(|p| p.id == id).is_some_and(|p| p.quiet);
                edit(self, &id, &|p| match k { "quiet" => p.quiet = !p.quiet, "calm" => p.calm = !p.calm, _ => p.focus = !p.focus });
                if k == "quiet" && self.a.cfg.profile == id { self.quiet_to(was, !was); }
                self.worn();
            }
            Act::ProfileIcon(id, i) => { edit(self, &id, &|p| p.icon = crate::panels::DECK_ICONS[i].0.into()); self.worn(); }
            Act::ProfileColor(id, c) => { edit(self, &id, &|p| p.color = c.clone()); self.worn(); }
            Act::ProfileHide(id, k) => { edit(self, &id, &|p| if p.hide.contains(&k) { p.hide.retain(|x| *x != k); } else { p.hide.push(k.clone()); }); self.worn(); }
            _ => {}
        }
    }
    pub(super) fn profile_typed(&mut self) {
        let Some(Panel::Profile(id)) = self.pop.as_ref().map(|p| p.p.clone()) else { return };
        let n: String = self.a.profile_name.text.trim().chars().take(24).collect();
        if n.is_empty() { return; }
        if let Some(p) = self.a.cfg.profiles.iter_mut().find(|p| p.id == id) { p.name = n; }
        self.save();
    }
}
