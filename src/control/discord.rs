//! Discord : pastilles, son, et ce que propose son clic droit.
use super::*;
use crate::sys::{badge::ours, discord};

impl Core {
    fn discord_front(&self) -> bool { self.a.wins.iter().any(|w| w.hwnd == self.a.active && ours(&w.exe)) }
    /// Nouvelle pastille d'une fenêtre de Discord, ou plus aucune.
    pub(super) fn unread(&mut self, h: isize, n: Option<u8>) {
        match n { Some(n) => { self.a.unread.insert(h, n); } None => { self.a.unread.remove(&h); } }
        let live = self.a.unread.values().max().copied();
        self.a.held = if self.discord_front() { live } else { self.a.held.max(live) };
        if n.is_some_and(|n| n > 0) { crate::sys::worker::senders(&self.work, h); }
        self.forget_senders();
    }
    /// Quelqu'un attend une réponse, sans sa photo.
    pub(super) fn faceless(&self) -> bool { self.a.senders.iter().any(|s| !s.folder && self.a.face_of(s).is_none()) }
    pub(super) fn faces(&self) {
        if self.a.now.sec % 15 != 0 || self.playing() || !self.faceless() { return; }
        if let Some((h, _)) = self.a.unread.iter().max_by_key(|x| *x.1) { crate::sys::worker::faces(&self.work, *h); }
    }
    fn forget_senders(&mut self) { if self.a.held.is_none_or(|n| n == 0) { self.a.senders.clear(); } }
    /// Discord ouvert devant : il montre lui-même ses messages, la pastille gardée repart de la sienne.
    pub(super) fn discord_seen(&mut self) {
        self.a.unread.retain(|h, _| unsafe { IsWindow(Some(wins::hw(*h))).as_bool() });
        if self.discord_front() {
            self.a.held = self.a.unread.values().max().copied();
            self.forget_senders();
            if !self.a.voice.inbox.is_empty() { self.a.voice.inbox.clear(); let _ = self.work.voice.send(discord::Ask::Read(String::new())); }
        }
    }
    pub(super) fn solo(&mut self, r: Option<Vec<String>>) {
        let was = !self.a.cfg.solo.is_empty();
        let (t, s) = match &r {
            None => ("Discord ne fait pas de son".into(), "Rejoins un salon, puis réessaie".into()),
            Some(l) if l.is_empty() => { if !was { return; } ("Son des apps remis".into(), String::new()) }
            Some(l) => ("Rien que Discord".into(), if l.len() > 1 { format!("{} apps coupées", l.len()) } else { "1 app coupée".into() }),
        };
        self.a.notice = Some((t, s, self.a.clock + 5.));
        if let Some(l) = r { self.a.cfg.solo = l; self.save(); }
    }
    /// En quittant, et au lancement après un arrêt brutal : personne ne reste muet.
    pub(super) fn solo_end(&mut self) {
        if self.a.cfg.solo.is_empty() { return; }
        if let Some(s) = crate::sys::audio::Sound::new() { s.unsolo(&self.a.cfg.solo); }
        self.a.cfg.solo.clear();
        config::later(&config::dir().join("reglages.json"), &self.a.cfg);
    }
    pub(super) fn discord_act(&mut self, a: Act) {
        match a {
            Act::Dc(k, v) => { self.a.cfg.discord.set(k, v); self.save(); }
            Act::DcSeen => { self.a.held = self.a.unread.values().max().copied(); self.forget_senders(); self.close(); }
            Act::Solo => { let l = Some(self.a.cfg.solo.clone()).filter(|l| !l.is_empty()); let _ = self.work.ask.send(Ask::Solo(l)); }
            _ => {}
        }
    }
    pub(super) fn discord_menu(&self, l: &mut Vec<Item>) {
        let v = &self.a.voice;
        let mut it = |icon, label: &str, act| l.push(Item { icon, label: label.into(), act, danger: false });
        if v.channel.is_some() {
            let off = v.mute || v.deaf;
            it(if off { ic::MICROPHONE } else { ic::MICROPHONE_SLASH }, if off { "Rouvrir ton micro" } else { "Couper ton micro" }, Act::Voice(discord::Ask::Mute(!off)));
            it(if v.deaf { ic::HEADPHONES } else { ic::SPEAKER_SLASH }, if v.deaf { "Réentendre les autres" } else { "Ne plus rien entendre" }, Act::Voice(discord::Ask::Deaf(!v.deaf)));
            it(ic::SIGN_OUT, "Quitter le salon", Act::Voice(discord::Ask::Leave));
        }
        it(ic::ARROW_SQUARE_OUT, "Afficher Discord", Act::DiscordShow);
        if self.a.held.is_some() && self.a.held != self.a.unread.values().max().copied() { it(ic::CHECK, "Effacer la pastille", Act::DcSeen); }
        it(ic::HEADPHONES, if self.a.cfg.solo.is_empty() { "Rien que Discord" } else { "Remettre le son des autres apps" }, Act::Solo);
        it(ic::PALETTE, "Pastilles", Act::Open(Panel::DiscordSet));
        it(' ', "", Act::None);
    }
}
