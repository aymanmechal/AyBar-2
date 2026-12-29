//! Minuteur, chronomètre, Focus, et le choix d'un réveil.
use super::*;
use crate::core::alarm::Repeat;
use crate::core::config::Run;
use crate::sys::ai::unix;

impl Core {
    /// Compte à rebours qui part maintenant.
    fn count_down(&mut self, secs: u32, focus: u32) {
        self.a.timer = Timer { total: secs, left: secs as f32, on: true, up: false, focus };
        self.timer_end = Some(Instant::now() + Duration::from_secs(secs as u64));
        self.a.clock_tab = if focus > 0 { 2 } else { 0 };
    }
    /// Temps exact du chronomètre, entre deux secondes.
    fn exact(&self) -> f32 { self.timer_end.filter(|_| self.a.timer.up).map_or(self.a.timer.left, |e| e.elapsed().as_secs_f32()) }
    /// Noté dans les réglages : un redémarrage d'AyBar ne fait pas perdre le compte.
    fn keep_timer(&mut self) {
        let t = &self.a.timer;
        self.a.cfg.run = t.set().then(|| Run { total: t.total, left: t.left, up: t.up, on: t.on, focus: t.focus, at: unix() });
        self.save();
    }
    pub(super) fn timer_back(&mut self) {
        let Some(r) = self.a.cfg.run.clone() else { return };
        let gone = if r.on { (unix() - r.at).max(0) as f32 } else { 0. };
        let left = if r.up { r.left + gone } else { r.left - gone };
        // fini pendant qu'AyBar était fermé : signalé seulement si ça vient d'arriver
        if left <= 0. { self.a.cfg.run = None; if left > -600. && r.focus == 0 { self.ring("Minuteur terminé".into()); } return; }
        self.a.timer = Timer { total: r.total, left, on: r.on, up: r.up, focus: r.focus };
        let d = Duration::from_secs_f32(left);
        self.timer_end = if !r.on { None } else if r.up { Instant::now().checked_sub(d) } else { Some(Instant::now() + d) };
        self.timer_open();
    }
    /// L'onglet de ce qui tourne.
    pub(super) fn timer_open(&mut self) {
        let t = &self.a.timer;
        if t.set() { self.a.clock_tab = if t.up { 1 } else if t.focus > 0 { 2 } else { 0 }; }
        self.a.form.edit = None;
    }
    /// Focus : la phase suivante part toute seule, avec un seul carillon.
    pub(super) fn next_focus(&mut self) {
        let n = self.a.timer.focus + 1;
        let [work, rest, long] = self.a.cfg.focus;
        let (min, name) = if n % 2 == 1 { (work, "Au travail") } else if n % 8 == 0 { (long, "Longue pause") } else { (rest, "Pause") };
        if n % 2 == 0 { let d = self.a.now.day.long(); let f = &mut self.a.cfg.focus_done; *f = (d.clone(), if f.0 == d { f.1 + 1 } else { 1 }); }
        self.count_down(min * 60, n);
        self.keep_timer();
        crate::sys::chime::play(self.a.cfg.chime);
        self.a.notice = Some((format!("{name}, {min} min"), format!("Focus, tour {}", n.div_ceil(2)), self.a.clock + 10.));
        self.dirty();
    }
    pub(super) fn turn(&mut self, d: Dial, n: i32) {
        // les cinq minutes tombent sur un multiple de cinq
        let to = |v: u32, lo: i32, hi: i32| { let v = v as i32; (if n.abs() == 5 { if n > 0 { v.div_euclid(5) * 5 + 5 } else { (v - 1).div_euclid(5) * 5 } } else { v + n }).clamp(lo, hi) as u32 };
        let f = &mut self.a.form;
        match d {
            Dial::Minutes => self.a.cfg.minutes = to(self.a.cfg.minutes, 1, 1440),
            Dial::Work => self.a.cfg.focus[0] = to(self.a.cfg.focus[0], 5, 120),
            Dial::Rest => self.a.cfg.focus[1] = to(self.a.cfg.focus[1], 1, 60),
            Dial::Long => self.a.cfg.focus[2] = to(self.a.cfg.focus[2], 1, 90),
            Dial::Hour => f.min = (f.min as i32 + n * 60).rem_euclid(1440) as u32,
            Dial::Minute => { let m = f.min as i32 % 60; let v = if n.abs() == 5 { if n > 0 { m.div_euclid(5) * 5 + 5 } else { (m - 1).div_euclid(5) * 5 } } else { m + n }; f.min = f.min / 60 * 60 + v.rem_euclid(60) as u32; }
        }
        if !matches!(d, Dial::Hour | Dial::Minute) { self.save(); }
    }
    pub(super) fn timer_act(&mut self, a: Act) {
        match a {
            Act::ClockTab(i) => { self.a.clock_tab = i; self.a.focus = None; return; }
            Act::Dial(_) => return,
            Act::Step(d, n) => { self.turn(d, n); return; }
            Act::Timer(m) => { self.a.cfg.minutes = m; self.count_down(m * 60, 0); }
            Act::Focus25 => { self.a.laps.clear(); self.count_down(self.a.cfg.focus[0] * 60, 1); }
            Act::FocusSkip => { self.next_focus(); return; }
            Act::Chrono => { self.a.timer = Timer { on: true, up: true, ..Default::default() }; self.timer_end = Some(Instant::now()); self.a.clock_tab = 1; self.a.laps.clear(); }
            Act::Lap => { let s = self.exact(); self.a.laps.push(s); return; }
            Act::TimerAdd(m) => {
                let t = &mut self.a.timer;
                t.left += m as f32 * 60.;
                t.total = t.total.max(t.left.ceil() as u32);
                if let Some(e) = &mut self.timer_end { *e += Duration::from_secs(m as u64 * 60); }
            }
            Act::TimerToggle => {
                self.a.timer.left = self.exact();
                let t = &mut self.a.timer;
                t.on = !t.on;
                let d = Duration::from_secs_f32(t.left);
                self.timer_end = if t.on { if t.up { Instant::now().checked_sub(d) } else { Some(Instant::now() + d) } } else { None };
            }
            Act::TimerStop => { self.a.timer = Default::default(); self.timer_end = None; self.a.laps.clear(); }
            Act::AlarmRepeat(i) => { self.a.form.repeat = [Repeat::Once, Repeat::Daily, Repeat::Week][i.min(2)]; return; }
            Act::AlarmEdit(i) => { if let Some(x) = self.a.alarms.get(i) { self.a.form = Form { min: x.min, repeat: x.repeat, edit: Some(i) }; } return; }
            Act::AlarmCancel => { self.a.form.edit = None; return; }
            Act::AlarmSave => { self.save_form(); return; }
            _ => return,
        }
        self.keep_timer();
    }
}
