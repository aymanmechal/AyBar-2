//! Lueur : proposé une seule fois à qui a du matériel à LED, installé seulement sur un clic.
use super::*;
use crate::sys::{lueur::{self, Cmd}, worker};

impl Core {
    /// Une fois par minute. Jamais pendant un jeu, ni quand personne n'est devant le PC.
    pub(super) fn offer_glow(&mut self) {
        if self.a.cfg.glow_asked || self.a.clock < 90. || self.a.clock as u32 % 60 != 40 || self.pop.is_some() || self.a.relaying || self.desk.in_front() || crate::sys::devices::idle() > 60 { return; }
        if lueur::exe().is_none() { worker::glow_look(&self.work); }
    }
    pub(super) fn glow_seen(&mut self, brand: Option<&'static str>, rival: Option<&'static str>) {
        self.a.glow_rival = rival;
        if let (Some(b), false) = (brand, self.a.cfg.glow_asked) {
            self.a.cfg.glow_asked = true;
            // son panneau est déjà ouvert : rien à annoncer
            if self.pop.is_none() { self.a.glow = Some((b, self.a.clock + 90.)); }
            self.save();
        }
    }
    pub(super) fn glow_got(&mut self, r: std::result::Result<(), &'static str>) {
        self.a.glow_busy = false;
        match r {
            Ok(()) => {
                (self.a.cfg.glow_simple, self.a.glow_new, self.a.lueur.installed) = (true, true, true);
                // sa tuile, à côté du son
                let t = &mut self.a.cfg.tiles;
                if !t.iter().any(|t| t == "lueur") { let i = t.iter().position(|t| t == "sound").unwrap_or(t.len()); t.insert(i, "lueur".into()); }
                self.save();
            }
            Err(e) => { crate::sys::log(&format!("Lueur : {e}")); self.a.notice = Some(("Lueur pas installé".into(), e.into(), self.a.clock + 10.)); }
        }
    }
    /// Première réponse de Lueur : une couleur fixe, pas l'écran filmé.
    pub(super) fn glow_first(&mut self) {
        if self.a.glow_new && self.a.lueur.up { self.a.glow_new = false; let _ = self.work.lueur.send(Some(Cmd::Mode("static"))); }
    }
    pub(super) fn glow_act(&mut self, a: Act) {
        match a {
            Act::GlowGet => if !self.a.glow_busy { self.a.glow_busy = true; worker::glow_get(&self.work); },
            Act::GlowNo => self.a.glow = None,
            _ => { self.a.cfg.glow_simple = false; self.save(); self.more(Act::LueurOpen, 0, 0); }
        }
    }
}
