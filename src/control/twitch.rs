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
            Act::TwitchBell(id) => { let l = &mut self.a.cfg.twitch; if l.contains(&id) { l.retain(|x| *x != id); } else { l.push(id); } sort(&mut self.a.twitch.live, &self.a.cfg.twitch); self.save(); }
            _ => {}
        }
    }
    pub(super) fn twitch(&mut self, mut s: State) {
        sort(&mut s.live, &self.a.cfg.twitch);
        let old = &self.a.twitch;
        // la première liste dit ce qui est déjà commencé : rien à annoncer
        if old.read && s.read && !(self.a.cfg.evening.on && self.a.cfg.evening.quiet) { if let Some(x) = fresh(&old.live, &s.live, &self.a.cfg.twitch).first() { self.a.notice = Some((format!("{} est en direct", x.name), if x.game.is_empty() { "Twitch".into() } else { x.game.clone() }, self.a.clock + 15.)); } }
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
