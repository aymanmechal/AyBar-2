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
        if old.read && s.read { if let Some(x) = fresh(&old.live, &s.live, &self.a.cfg.twitch).first() { self.a.notice = Some((format!("{} est en direct", x.name), if x.game.is_empty() { "Twitch".into() } else { x.game.clone() }, self.a.clock + 15.)); } }
        let page = s.status == Status::Code && old.status != Status::Code;
        self.a.twitch = s;
        if page { self.twitch_act(Act::TwitchPage); }
    }
    pub(super) fn streaming(&mut self, on: bool) { self.a.streaming = on; self.stream_look(); }
    /// Montre ou cache toutes les fenêtres d'AyBar à l'image du direct.
    pub(super) fn stream_look(&mut self) {
        let on = self.a.streaming && self.a.cfg.stream;
        unseen(on, self.bars.iter().map(|b| b.v.h).chain(self.pop.iter().map(|p| p.v.h)).chain(self.tip.iter().map(|t| t.v.h)));
        if self.a.streaming { crate::sys::log(if on { "direct : AyBar caché à l'image" } else { "direct : AyBar visible" }); }
    }
}
