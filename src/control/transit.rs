//! Transports suivis, et ce qui bloque Internet.
use super::*;
use crate::core::transit::{next, wait, State, WALKS};
use crate::sys::{net::Fault, transit::{Ask, Out}, worker};

pub fn hm(at: i64) -> String { let m = crate::sys::shell::local(at).1; format!("{:02}:{:02}", m / 60, m % 60) }

impl Core {
    fn ride(&self, a: Ask) { let _ = self.work.transit.send(a); }
    /// Peu de demandes : une par minute quand la tuile sert, bien moins quand personne ne regarde ou que le prochain est loin.
    pub(super) fn transit_second(&mut self, now: Instant) {
        self.net_second(now);
        let open = self.panels().any(|p| p.p == Panel::Transit);
        // bientôt l'heure de partir : lu même sans la tuile
        let trip = self.trip_near();
        if self.a.cfg.transit.is_empty() || !(open || trip || self.has("transit")) || self.more.transit_at > now { return; }
        let far = self.a.next_pass().is_some_and(|(_, p)| p.at - self.a.unix > 1800);
        let s = if open { 30 } else if trip && crate::sys::devices::idle() <= 300 { 120 } else if crate::sys::devices::idle() > 300 || self.desk.in_front() { 600 } else if far { 240 } else { 60 };
        self.more.transit_at = now + Duration::from_secs(s);
        self.ride(Ask::Read(self.a.cfg.transit.clone()));
    }
    pub(super) fn transit_find(&mut self) {
        let q = self.a.stop.text.trim().to_string();
        if q.chars().count() < 2 { return; }
        let t = &mut self.a.transit;
        (t.stops, t.busy, t.error) = (None, true, false);
        self.ride(Ask::Find(q));
    }
    pub(super) fn transit_open(&mut self) { self.a.trip = None; self.a.stop.clear(); self.a.transit = State { passes: std::mem::take(&mut self.a.transit.passes), at: self.a.transit.at, ..Default::default() }; self.more.transit_at = Instant::now(); }
    pub(super) fn transit_act(&mut self, act: Act) {
        let c = &mut self.a.cfg.transit;
        match act {
            Act::TransitStop(i) => {
                let t = &mut self.a.transit;
                let Some(s) = t.stops.as_ref().and_then(|l| l.get(i)).cloned() else { return };
                (t.stop, t.lines, t.busy, t.error) = (Some(s.clone()), None, true, false);
                self.a.focus = None;
                self.ride(Ask::Lines(s));
                return;
            }
            Act::TransitBack => { self.transit_open(); return; }
            Act::TransitPick(i) => {
                let Some(l) = self.a.transit.lines.as_ref().and_then(|l| l.get(i)).cloned() else { return };
                if c.iter().any(|x| x.key() == l.key()) { c.retain(|x| x.key() != l.key()); } else if c.len() < 4 { c.push(l); }
            }
            Act::TransitDel(i) if i < c.len() => { c.remove(i); self.a.trip = None; }
            Act::TransitUp(i) if i > 0 && i < c.len() => { let l = c.remove(i); c.insert(0, l); self.a.trip = None; }
            Act::TransitWalk(i) => if let Some(l) = c.get_mut(i) { l.walk = WALKS[(WALKS.iter().position(|w| *w == l.walk).unwrap_or(0) + 1) % WALKS.len()]; },
            _ => return,
        }
        self.more.transit_at = Instant::now();
        self.save();
    }
    pub(super) fn transit(&mut self, o: Out) {
        let now = self.a.unix;
        let t = &mut self.a.transit;
        match o {
            Out::Stops(l) => (t.busy, t.error, t.stops) = (false, l.is_none(), l),
            Out::Lines(id, l) => if t.stop.as_ref().is_some_and(|s| s.id == id) { (t.busy, t.error, t.lines) = (false, l.is_none(), l); },
            Out::Passes(l) => {
                if !l.is_empty() { t.at = now; }
                for (k, p) in l { t.passes.retain(|x| x.0 != k); t.passes.push((k, p)); }
                t.passes.retain(|x| self.a.cfg.transit.iter().any(|l| l.key() == x.0));
            }
        }
    }
    /// Ce que la barre en montre : elle ne se redessine que si ça change.
    pub(super) fn transit_sig(&self) -> String {
        let a = &self.a;
        a.cfg.transit.iter().find_map(|l| { let p = next(l, a.line_passes(l), a.unix)?; Some(format!("{}{}{}", l.short, wait(p.at, a.unix, hm), (p.at - a.unix) / 60)) }).unwrap_or_default() + if a.cut_off() { "coupé" } else { "" }
    }
    // ---------- Internet ----------
    fn net_second(&mut self, now: Instant) {
        let a = &mut self.a;
        if !a.net.on || a.net.web {
            if a.cut > 0 && a.net.web {
                let s = a.unix - a.cut;
                if a.fault.is_some_and(|f| f != Fault::Fine) && s >= 20 { a.notice = Some(("Internet est revenu".into(), format!("Coupé {}", if s < 60 { format!("{s} s") } else { crate::core::usage::dur(s as u32) }), a.clock + 6.)); }
                (a.cut, a.fault) = (0, None);
                self.dirty();
            }
            return;
        }
        if a.cut == 0 { a.cut = a.unix; self.more.net_at = now + Duration::from_secs(3); }
        if self.more.net_at <= now { self.more.net_at = now + Duration::from_secs(20); worker::net_check(&self.work); }
    }
    pub(super) fn fault(&mut self, f: Fault) {
        let a = &mut self.a;
        if a.cut == 0 { return; }
        if f != Fault::Fine && a.fault.is_none_or(|o| o == Fault::Fine) {
            let (t, s) = crate::panels::trouble(f, a.net.gate, a.net.wifi);
            a.notice = Some((t.into(), s.into(), a.clock + 8.));
            crate::sys::log(&format!("réseau : sans Internet ({f:?})"));
        }
        a.fault = Some(f);
    }
}
