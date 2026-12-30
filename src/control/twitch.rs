//! Twitch, et ce qui change pendant un direct.
use super::*;
use crate::core::twitch::{fresh, sort};
use crate::sys::twitch::{Ask as Tw, State, Status};

impl Core {
    pub(super) fn twitch_act(&mut self, act: Act) {
        let ask = |a| { let _ = self.work.twitch.send(a); };
        match act {
            Act::TwitchLogin => ask(Tw::Login),
            Act::TwitchLogout => ask(Tw::Logout),
            Act::TwitchPage => { apps::run(&self.a.twitch.page, false); }
            // une cloche seule, choisie avant les priorités, ne doit pas en changer la liste
            Act::TwitchBell(id) => { if self.a.cfg.twitch_top.is_none() { self.a.cfg.twitch_top = Some(self.a.cfg.twitch.clone()); } let l = &mut self.a.cfg.twitch; if l.contains(&id) { l.retain(|x| *x != id); } else { l.push(id); } self.save(); }
            Act::TwitchTop(id) => {
                let c = &mut self.a.cfg;
                let mut l = c.top_channels().to_vec();
                // prioritaire : prévenu aussi, sauf si on éteint sa cloche
                if l.contains(&id) { l.retain(|x| *x != id); c.twitch.retain(|x| *x != id); } else { if !c.twitch.contains(&id) { c.twitch.push(id.clone()); } l.push(id); }
                c.twitch_top = Some(l);
                sort(&mut self.a.twitch.live, self.a.cfg.top_channels());
                self.a.channel.clear();
                ask(Tw::Read(self.a.cfg.top_channels().to_vec()));
                self.save();
            }
            _ => {}
        }
    }
    /// La chaîne qu'on tient prend la place `i` : la première en direct est celle de la barre.
    pub(super) fn channel_to(&mut self, i: usize) {
        let mut l = self.a.cfg.top_channels().to_vec();
        let Some(from) = l.iter().position(|x| Some(x) == self.a.channel_drag.as_ref()).filter(|f| *f != i && i < l.len()) else { return };
        let x = l.remove(from);
        l.insert(i, x);
        self.a.cfg.twitch_top = Some(l);
        sort(&mut self.a.twitch.live, self.a.cfg.top_channels());
        self.dirty();
    }
    pub(super) fn twitch(&mut self, mut s: State) {
        sort(&mut s.live, self.a.cfg.top_channels());
        let old = &self.a.twitch;
        // la première liste dit ce qui est déjà commencé : rien à annoncer
        if old.read && s.read && !self.a.cfg.calm() && !(self.a.cfg.evening.on && self.a.cfg.evening.quiet) { if let Some(x) = fresh(&old.live, &s.live, &self.a.cfg.bells()).first() { self.a.notice = Some((format!("{} est en direct", x.name), if x.game.is_empty() { "Twitch".into() } else { x.game.clone() }, self.a.clock + 15.)); } }
        let page = s.status == Status::Code && old.status != Status::Code;
        self.a.twitch = s;
        if page { self.twitch_act(Act::TwitchPage); }
    }
    pub(super) fn streaming(&mut self, on: bool) {
        self.a.streaming = on;
        crate::sys::log(if !on { "direct : fini" } else if self.a.cfg.stream { "direct : infos perso cachées" } else { "direct : rien de caché" });
        self.stream_look();
        self.dirty();
    }
    /// À l'image du direct : la barre, sans texte perso, et les panneaux qui ne disent rien de toi.
    pub(super) fn stream_look(&mut self) {
        let on = self.a.discreet();
        unseen(on);
        for b in &self.bars { hide(b.v.h, false); }
        for p in self.pop.iter().chain(&self.parked) { hide(p.v.h, on && !open_to_all(&p.p)); }
        if let Some(t) = &self.tip { hide(t.v.h, on); }
    }
}
/// Panneaux que des spectateurs peuvent voir. Un nouveau panneau est perso tant qu'il n'est pas ici.
fn open_to_all(p: &Panel) -> bool { matches!(p, Panel::Folder(_) | Panel::Media | Panel::Foot | Panel::Twitch | Panel::Monitor | Panel::Lueur | Panel::Sound | Panel::Screens) }
