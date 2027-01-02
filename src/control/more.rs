//! Tuiles à part : Lueur, foot, raccourcis.
use super::*;
use crate::core::{alarm::{parse_alarm, Alarm, Bell}, deck, foot::State, paint::{Paint, Tool}};
use std::sync::Arc;
use crate::sys::{ai::unix, cal, discord, lueur, notes};

/// Raccourci en cours : bouton, étape à faire et quand.
pub struct Run { id: String, step: usize, at: Instant }
/// Texte, choix (répétition, rappel, en retrait, compte), événement modifié, numéro de la demande.
struct Draft { text: String, opt: (usize, i32, bool), count: bool, edit: Option<Box<crate::core::ical::Event>>, turn: u32, /// Clé du nouvel événement : refusé, son compte à rebours part avec lui.
    key: String }
pub struct More { run: Option<Run>, glow_at: Instant, foot_at: Instant, cal_at: Instant, twitch_at: Instant, pub(super) transit_at: Instant, pub(super) net_at: Instant, /// Prochain enregistrement de la note ; `busy` : un enregistrement est en cours.
    note_at: Option<Instant>, /// Prochain enregistrement du pense-bête.
    postit_at: Option<Instant>, busy: bool, /// Dessin du jour et note quittés d'un clic, pour y revenir ; bascule qui attend la fin de l'enregistrement.
    art: Option<(crate::core::time::Day, std::path::PathBuf)>, text: Option<std::path::PathBuf>, swap: bool, /// La liste des notes attend aussi cette fin. Dernière minute vue : un trou veut dire que le PC dormait.
    list: bool, seen: Option<crate::core::time::Now>, /// Sonnerie en cours et celles qui attendent.
    pub(super) bells: crate::core::alarm::Bells, /// Événement refusé rendu dans le champ : la prochaine ouverture n'y touche pas.
    draft: bool, /// Événement envoyé, à remettre dans le champ s'il n'est pas passé ; demandes envoyées et réponses reçues.
    plan: Option<Draft>, cals: std::cell::Cell<(u32, u32)>, told: Vec<String>, /// Aube : ce que Lueur montre, et jusqu'à quand la garder après l'arrêt (secondes Unix).
    dawn: Option<(u32, f32)>, hold: i64, /// Réveil qui sonne, et rappel « dans 5 min ».
    awake: Option<Alarm>, later: Vec<(Bell, Instant)>, /// Limites d'IA déjà signalées : compte, limite, heure de remise à zéro.
    warned: Vec<(String, String, i64)>, /// Sessions relancées : compte et heure.
    woke: Vec<(std::path::PathBuf, i64)>, /// PC gardé éveillé pour un réveil ; minuterie qui l'en sort, et son heure.
    pub(super) stay: bool, waker: Option<(i64, shell::Waker)>, pub(super) ears: crate::core::pods::Ears, listen: Option<Arc<std::sync::atomic::AtomicBool>> }
pub(super) fn speeds_file() -> std::path::PathBuf { config::dir().join("debits.json") }
pub(super) fn postit_file() -> std::path::PathBuf { config::dir().join("pense-bete.json") }
pub(super) fn alarms_file() -> std::path::PathBuf { config::dir().join("reveils.json") }
fn shot(p: &Paint) -> Rc<Img> { Img::new(p.w as u32, p.h as u32, p.bgra()) }
impl More { pub fn new() -> More { More { run: None, glow_at: Instant::now(), foot_at: Instant::now(), cal_at: Instant::now(), twitch_at: Instant::now(), transit_at: Instant::now(), net_at: Instant::now(), note_at: None, postit_at: None, busy: false, list: false, seen: None, bells: Default::default(), draft: false, plan: None, cals: Default::default(), art: None, text: None, swap: false, told: vec![], dawn: None, hold: 0, awake: None, later: vec![], warned: vec![], woke: vec![], stay: false, waker: None, ears: Default::default(), listen: None } } }

impl Core {
    pub(super) fn has(&self, t: &str) -> bool { self.a.cfg.uses(t) }
    pub(super) fn more_at(&self) -> Option<Instant> { [self.more.run.as_ref().map(|r| r.at), self.more.note_at.filter(|_| !self.more.busy), self.more.postit_at].into_iter().flatten().min() }
    pub(super) fn more_second(&mut self, now: Instant) {
        // une tuile qui vient d'arriver compte à partir d'aujourd'hui, une tuile retirée est oubliée
        for t in crate::panels::WAITING { if !self.has(t) { self.a.cfg.used.remove(t); } else if !self.a.cfg.used.contains_key(t) { self.a.cfg.used.insert(t.into(), self.a.unix); self.save(); } }
        self.hear();
        self.series_second(now);
        self.transit_second(now);
        self.play_second(now);
        if self.has("lueur") && self.more.glow_at <= now {
            let open = self.pop.iter().chain(&self.parked).any(|p| p.p == Panel::Lueur);
            self.more.glow_at = now + Duration::from_secs(if open { 1 } else if self.a.lueur.lit() { 3 } else if self.a.lueur.up { 6 } else { 30 });
            let _ = self.work.lueur.send(None);
        }
        if self.has("foot") && self.more.foot_at <= now && !self.a.cfg.teams.is_empty() { self.foot_soon(60); }
        if self.has("twitch") && self.more.twitch_at <= now && self.a.twitch.status == crate::sys::twitch::Status::Ready { self.more.twitch_at = now + Duration::from_secs(60); let _ = self.work.twitch.send(crate::sys::twitch::Ask::Read(self.a.cfg.top_channels().to_vec())); }
        if self.more.cal_at <= now && self.has("clock") { self.cal_soon(300); }
    }
    /// Rappels de l'agenda et des matchs : aussi pendant un jeu ou un film en plein écran.
    pub(super) fn reminders(&mut self) {
        self.a.unix = unix();
        // rappel d'un événement : dix minutes avant, sauf choix contraire. Une journée entière compte à partir de 9 h.
        let n = self.a.now;
        let mark = |e: &crate::core::ical::Event| format!("{}|{}|{:?}", e.key(), e.day.num(), e.min);
        let left = |e: &crate::core::ical::Event| (e.day.num() - n.day.num()) * 1440 + e.min.unwrap_or(540) as i64 - n.min as i64;
        let due = self.a.cal.events.iter().find(|e| { let (r, l) = (self.a.cfg.event(e.key()).0 as i64, left(e)); (e.min.is_some() || r >= 1440) && r >= 0 && l <= r && l >= 0 && (l > 0 || r == 0) && !self.a.cfg.reminded.contains(&mark(e)) });
        if let Some((k, s)) = due.map(|e| (mark(e), format!("{} {}", e.title, match (left(e), e.min) { (_, None) => e.day.near(n.day), (0, _) => "maintenant".into(), (l, Some(m)) if e.day != n.day => { let _ = l; format!("{} à {:02}:{:02}", e.day.near(n.day), m / 60, m % 60) } (l, _) if l < 60 => format!("dans {l} min"), (l, _) => format!("dans {} h {:02}", l / 60, l % 60) }))) {
            self.a.cfg.reminded.push(k);
            let l = self.a.cfg.reminded.len();
            if l > 60 { self.a.cfg.reminded.drain(..l - 60); }
            self.ring(s);
            self.save();
        }
        // rappel avant le match
        for f in &self.a.foot {
            let Some(m) = f.next.iter().find(|m| m.state == State::Before && m.timed) else { continue };
            let left = m.start - self.a.unix;
            if f.team.remind > 0 && left > 0 && left <= f.team.remind as i64 * 60 && !self.more.told.contains(&m.id) {
                self.more.told.push(m.id.clone());
                let s = format!("{} – {} dans {} min", f.team.name, m.opp, (left + 59) / 60);
                self.ring(s);
                break;
            }
        }
    }
    /// Écoute les AirPods seulement s'ils servent de sortie et si l'option est cochée.
    fn hear(&mut self) {
        let want = self.a.cfg.pods_pause && self.a.audio.name.contains("AirPods");
        if want == self.more.listen.is_some() { return; }
        if let Some(k) = self.more.listen.take() { k.store(false, std::sync::atomic::Ordering::Relaxed); return; }
        let k = Arc::new(std::sync::atomic::AtomicBool::new(true));
        crate::sys::worker::ears(&self.work, k.clone());
        (self.more.ears, self.more.listen) = (Default::default(), Some(k));
    }
    // ---------- réveils ----------
    pub(super) fn save_alarms(&self) { config::later(&alarms_file(), &self.a.alarms); }
    pub(super) fn alarms(&mut self, now: Instant) {
        while let Some(i) = self.more.later.iter().position(|l| l.1 <= now) { let b = self.more.later.remove(i).0; self.bell(b); }
        let n = self.a.now;
        if let Some(from) = self.more.seen.replace(n) { self.missed(from, n); }
        if let Some(a) = self.a.alarms.iter_mut().find(|a| a.due(n)) {
            a.ring(n.day);
            let wake = Some(a.clone());
            self.bell(Bell { text: format!("Réveil, il est {}", n.hm()), topic: String::new(), wake });
            self.save_alarms();
        }
        // PC en veille : une minuterie de Windows l'en sort une minute avant l'aube, puis il reste éveillé jusqu'à l'arrêt
        let first = self.a.alarms.iter().filter(|a| a.wake).filter_map(|a| Some((a.left(n)? - a.dawn as i64) * 60 - n.sec as i64)).min();
        let at = first.filter(|s| *s > 90).map(|s| (unix() + s - 60) / 30 * 30);
        if at.is_none_or(|t| self.more.waker.as_ref().is_none_or(|w| (w.0 - t).abs() > 60)) { self.more.waker = at.and_then(|t| Some((t, shell::Waker::set(t)?))); }
        let stay = first.is_some_and(|s| s <= 90) || self.more.bells.waking();
        if self.a.awake && self.a.awake_until > 0 && unix() >= self.a.awake_until { (self.a.awake, self.a.awake_until) = (false, 0); shell::awake(false, stay); }
        if stay != self.more.stay { self.more.stay = stay; shell::awake(self.a.awake, stay); }
        // l'aube change doucement : un envoi toutes les cinq secondes suffit
        if n.sec % 5 != 0 { return; }
        let end = self.more.awake.as_ref().filter(|a| a.dawn > 0 && (self.more.bells.waking() || unix() < self.more.hold)).map(|a| a.glow(1.));
        let want = self.a.alarms.iter().filter_map(|a| a.light(n)).next().or(end)
            // une sonnerie sans aube : les LED respirent en corail
            .or((self.a.ring.is_some() && self.a.cfg.ring_leds && self.a.lueur.up).then_some((0xFF6B45, if n.sec % 10 < 5 { 1. } else { 0.3 })));
        if want != self.more.dawn { self.more.dawn = want; let _ = self.work.lueur.send(Some(lueur::Cmd::Dawn(want))); }
    }
    /// « réveil 6h50 en semaine » : ajouté comme réveil, pas comme tâche.
    pub(super) fn add_alarm(&mut self, s: &str) -> bool {
        let Some(a) = parse_alarm(s, self.a.now) else { return false };
        self.a.alarms.push(a);
        self.a.alarms.sort_by_key(|a| a.min);
        self.save_alarms();
        true
    }
    /// Réveil choisi dans le panneau : ajouté, ou modifié sans perdre son aube ni ses options.
    pub(super) fn save_form(&mut self) {
        let f = self.a.form.clone();
        match f.edit.and_then(|i| self.a.alarms.get_mut(i)) { Some(x) => (x.min, x.repeat, x.on, x.rung) = (f.min, f.repeat, true, None), None => self.a.alarms.push(Alarm::new(f.min, f.repeat)) }
        self.a.alarms.sort_by_key(|a| a.min);
        self.a.form.edit = None;
        self.save_alarms();
    }
    /// Rappel et « en retrait » de l'événement écrit, gardés s'ils changent de l'habitude.
    fn keep_event(&mut self, k: &str, title: &str, d: crate::core::time::Day) {
        let (_, r, q) = self.a.plan_opt;
        if (r, q) == (10, false) { self.a.cfg.events.remove(k); } else { self.a.cfg.events.insert(k.into(), (r, q)); }
        if self.a.plan_count { self.a.cfg.counts.insert(k.into(), (title.into(), d)); } else { self.a.cfg.counts.remove(k); }
        self.save();
    }
    /// Ce qui devait sonner pendant que le PC dormait : dit une fois, au retour.
    fn missed(&mut self, from: crate::core::time::Now, to: crate::core::time::Now) {
        use crate::core::alarm::slept;
        let mut l = vec![];
        for a in &mut self.a.alarms { if let Some(d) = a.missed(from, to) { a.ring(d); l.push(format!("réveil de {:02}:{:02}", a.min / 60, a.min % 60)); } }
        if !l.is_empty() { self.save_alarms(); }
        for t in self.a.todos.iter_mut().filter(|t| !t.done && !t.rung) { if let (Some(d), Some(m)) = (t.due, t.min) { if slept(d, m, from, to) { t.rung = true; l.push(t.text.clone()); } } }
        if l.is_empty() { return; }
        self.a.missed = Some(self.a.missed.take().into_iter().chain(l).collect::<Vec<_>>().join(", "));
        self.save();
        self.dirty();
    }
    pub(super) fn stop_ring(&mut self) {
        // premier clic : il demande si tu es levé, et continue de sonner
        if self.more.bells.now.as_ref().and_then(|b| b.wake.as_ref()).is_some_and(|a| a.sure) && !self.a.sure { self.a.sure = true; self.dirty(); return; }
        self.end_ring();
    }
    fn end_ring(&mut self) {
        crate::sys::chime::stop();
        if let Some(a) = self.more.awake.as_ref().filter(|_| self.more.bells.waking()) { self.more.hold = unix() + a.hold as i64 * 60; }
        (self.a.ring, self.ring_at, self.a.sure) = (None, None, false);
        if self.more.bells.next().is_some() { self.belled(); }
    }
    /// Nouvelle sonnerie : le rythme rapide reprend, même si une autre attendait depuis longtemps.
    pub(super) fn bell(&mut self, b: Bell) { self.more.bells.add(b); self.belled(); }
    fn belled(&mut self) {
        let Some(b) = &self.more.bells.now else { return };
        if self.a.ring.as_ref() != Some(&b.text) { self.a.sure = false; }
        self.a.ring = Some(b.text.clone());
        if b.wake.is_some() { self.more.awake = b.wake.clone(); }
        (self.ring_at, self.ringing) = (Some(Instant::now()), Instant::now());
        self.dirty();
    }
    /// Lueur rend l'ambiance si AyBar se ferme pendant l'aube.
    pub(super) fn end_dawn(&self) { if self.more.dawn.is_some() { lueur::send(&lueur::Cmd::Dawn(None)); } }
    /// Prévient une fois par période quand une limite d'IA est presque atteinte.
    pub(super) fn limits(&mut self) {
        self.chain();
        let max = self.a.cfg.ai_alert as f32 / 100.;
        if max == 0. { return; }
        let spare = self.a.spare().map(|(x, f)| format!("{} a encore {:.0} %", x.name, f * 100.));
        for x in &self.a.accounts {
            for l in x.limits.iter().filter(|l| l.used >= max) {
                let end = unix() + l.reset;
                // l'heure annoncée bouge de quelques secondes d'une lecture à l'autre
                if self.more.warned.iter().any(|w| w.0 == x.name && w.1 == l.label && (w.2 - end).abs() < 1800) { continue; }
                self.more.warned.push((x.name.clone(), l.label.clone(), end));
                self.a.notice = Some((format!("{} : {:.0} % utilisés", x.name, l.used * 100.), spare.clone().unwrap_or(l.label.clone()), self.a.clock + 60.));
            }
            // la session ne tiendra pas : dit une fois, quand il reste moins de trois quarts d'heure
            if let Some((l, s)) = x.limits.first().filter(|l| l.label == "Session" && l.used >= 0.5 && l.used < max).and_then(|l| Some((l, l.dry()?))).filter(|x| x.1 < 2700) {
                let end = unix() + l.reset;
                if self.more.warned.iter().any(|w| w.0 == x.name && w.1 == "à sec" && (w.2 - end).abs() < 1800) { continue; }
                self.more.warned.push((x.name.clone(), "à sec".into(), end));
                self.a.notice = Some((format!("{} : session finie {}", x.name, self.a.around(s)), spare.clone().unwrap_or("À ce rythme".into()), self.a.clock + 60.));
            }
        }
        let now = unix();
        self.more.warned.retain(|w| w.2 > now - 1800);
    }
    /// Session de 5 h terminée : un mot à Claude démarre la suivante. Un essai toutes les 20 minutes par compte, au plus.
    pub(super) fn chain(&mut self) {
        if !self.a.cfg.ai_chain { return; }
        let now = unix();
        self.more.woke.retain(|w| now - w.1 < 1200);
        let l: Vec<_> = self.a.accounts.iter().filter(|a| a.error.is_empty() && a.limits.first().is_some_and(|l| l.label == "Session" && l.idle) && !self.more.woke.iter().any(|w| w.0 == a.dir)).map(|a| a.dir.clone()).collect();
        if l.is_empty() { return; }
        self.more.woke.extend(l.iter().map(|d| (d.clone(), now)));
        crate::sys::worker::wake(&self.work, l, self.a.cfg.claude.clone());
    }
    pub(super) fn speed(&mut self, e: crate::sys::speed::Event) {
        use crate::sys::speed::*;
        match e {
            Event::Step(s) => if self.a.speed.is_some() { self.a.speed = Some(s); self.a.speed_got[s.phase as usize] = s.value; },
            // arrêté à la main : `speed` est déjà vide
            Event::Done(t) => {
                self.a.speed_bad = t.is_none() && self.a.speed.is_some();
                self.a.speed = None;
                if let Some(t) = t { self.a.speeds.push(t); let n = self.a.speeds.len().saturating_sub(20); self.a.speeds.drain(..n); config::later(&speeds_file(), &self.a.speeds); }
            }
        }
        for p in self.panels() { p.v.dirty = true; }
    }
    pub(super) fn score_soon(&mut self) { if self.has("foot") && !self.a.cfg.teams.is_empty() { self.foot_soon(60); } }
    fn foot_soon(&mut self, next: u64) { self.more.foot_at = Instant::now() + Duration::from_secs(next); let _ = self.work.foot.send(Match::Follow(self.a.cfg.teams.clone())); }
    pub(super) fn cal_soon(&mut self, next: u64) { self.more.cal_at = Instant::now() + Duration::from_secs(next); self.cal(cal::Ask::Read(self.a.cfg.feeds.clone())); }
    fn cal(&self, a: cal::Ask) { let c = &self.more.cals; c.set((c.get().0 + 1, c.get().1)); let _ = self.work.cal.send(a); }
    /// Réponse de l'agenda. Un événement refusé (pas de connexion) revient dans le champ : rien n'est perdu.
    pub(super) fn cal_back(&mut self) {
        let c = &self.more.cals;
        c.set((c.get().0, c.get().1 + 1));
        let Some(d) = self.more.plan.take_if(|d| d.turn <= c.get().1) else { return };
        if !self.a.cal.refused { return; }
        if !d.key.is_empty() { self.a.cfg.counts.remove(&d.key); self.a.cfg.events.remove(&d.key); self.save(); }
        self.a.notice = Some((if d.edit.is_some() { "Modification pas enregistrée" } else { "Événement pas enregistré" }.into(), self.a.cal.error.clone(), self.a.clock + 15.));
        if self.a.plan.text.trim().is_empty() { self.a.plan.set(&d.text); (self.a.plan_opt, self.a.plan_count, self.a.cal_edit) = (d.opt, d.count, d.edit); self.more.draft = true; }
    }
    /// L'agenda s'ouvre : champ vide, sauf un événement qui n'est pas passé.
    pub(super) fn plan_open(&mut self) {
        if !self.more.draft { if self.a.cal_edit.take().is_some() { self.a.plan.clear(); } (self.a.plan_opt, self.a.plan_count) = ((0, 10, false), false); }
        (self.a.month, self.a.day) = (self.a.now.day, self.a.now.day);
    }
    pub(super) fn in_menu(&self) -> bool { self.pop.as_ref().is_some_and(|p| matches!(p.p, Panel::Menu(_))) }
    /// Entrée dans l'agenda : iCloud si le compte est relié, sinon l'agenda de ce PC. Ou un lien .ics.
    pub(super) fn planned(&mut self, f: Field) {
        if f == Field::Plan {
            use crate::core::ical::{rule_at, RULES};
            let (q, rule) = every(&self.a.plan.text, self.a.now);
            if q.text.is_empty() { return; }
            let mut d = q.due.unwrap_or(self.a.day);
            self.more.plan = Some(Draft { text: self.a.plan.text.clone(), opt: self.a.plan_opt, count: self.a.plan_count, edit: self.a.cal_edit.clone(), turn: self.more.cals.get().0 + 1, key: String::new() });
            self.more.draft = false;
            if let Some(e) = self.a.cal_edit.take() {
                // « 10/12 » relu en fin d'année ne doit pas sauter à l'an prochain
                if e.repeats || (d.m, d.d) == (e.day.m, e.day.d) { d = e.day; }
                self.a.cal_busy = true;
                self.keep_event(e.key(), &q.text, d);
                let rule = if !rule.is_empty() { Some(rule) } else { (self.a.plan_opt.0 != rule_at(&e.rule)).then(|| RULES[self.a.plan_opt.0].into()) };
                self.cal(cal::Ask::Edit(e.href.clone(), q.text, d, q.min, rule));
            } else {
                let id = format!("aybar-{}-{}", unix(), std::process::id());
                self.keep_event(&id, &q.text, d);
                if let Some(p) = &mut self.more.plan { p.key = id.clone(); }
                self.a.cal_busy = true;
                self.cal(cal::Ask::Add(id, q.text, d, q.min, if rule.is_empty() { RULES[self.a.plan_opt.0].into() } else { rule }));
            }
            (self.a.plan_opt, self.a.plan_count) = ((0, 10, false), false);
            (self.a.day, self.a.month) = (d, d);
            self.a.plan.clear();
        } else {
            let u = self.a.feed.text.trim().to_string();
            if crate::sys::http::split(&u).is_none() { self.a.cal.error = "Colle un lien qui commence par https:// ou webcal://".into(); return; }
            let n = self.a.cfg.feeds.len();
            self.a.cfg.feeds.push(config::Feed { url: u, color: hex(FOLDERS[(n * 7 + 7) % FOLDERS.len()].0).to_hex() });
            self.a.feed.clear();
            self.save();
            self.cal_soon(300);
        }
    }
    pub(super) fn opened(&mut self, p: &Panel) {
        match p {
            Panel::Notes => self.all_my_notes(),
            // la recherche y regarde aussi
            Panel::Start => self.note(self.all_notes()),
            // le brouillon reste ; déjà copié, il se remplace en écrivant
            Panel::Idea => { self.a.idea.all(); self.a.copied = false; self.a.focus = Some(Field::Idea); }
            Panel::Weather => self.a.sky = 0,
            Panel::Bug => { self.a.bug.clear(); self.a.copied = false; }
            Panel::Obs => crate::sys::worker::obs(&self.work),
            Panel::Series => { let l = &self.a.cfg.series; self.a.crests.retain(|k, _| !k.starts_with("serie:") || l.iter().any(|s| *k == crate::sys::series::poster(s.id))); self.a.serie.clear(); (self.a.series, self.a.serie_open, self.a.serie_busy) = (None, None, false); if self.a.cfg.series.is_empty() && self.a.trending.is_empty() { crate::sys::worker::trending(&self.work); } }
            // en début de semaine, c'est celle d'avant qu'on veut voir
            Panel::Week => { self.a.week = 0; self.a.week = if self.a.monday().add(2) > crate::core::usage::today(self.a.now.day, self.a.now.min, self.a.cfg.day_end) { -1 } else { 0 }; self.a.copied = false; }
            Panel::Twitch => { self.a.channel.clear(); self.more.twitch_at = Instant::now(); }
            Panel::Discord => {
                self.a.own_app = false;
                // Discord était réduit quand le message est arrivé : nouvel essai
                if self.a.senders.is_empty() || self.faceless() { if let Some((h, _)) = self.a.unread.iter().max_by_key(|x| *x.1) { crate::sys::worker::senders(&self.work, *h); } }
            }
            Panel::Tidy => self.tidy_look(),
            Panel::Big => self.big_look(),
            Panel::Sort => self.sort_look(),
            Panel::Bluetooth => { crate::sys::worker::bluetooth(&self.work, None); crate::sys::worker::cells(&self.work); }
            Panel::Monitor => self.a.lag.open = false,
            Panel::Shelf => self.a.got.retain(|g| std::path::Path::new(&g.0).exists()),
            Panel::Welcome => self.note(self.all_notes()),
            Panel::Lueur => { self.a.glow = None; self.more.glow_at = Instant::now(); if !self.a.lueur.installed { crate::sys::worker::glow_look(&self.work); } }
            Panel::Foot => { self.a.team.clear(); self.a.teams = None; }
            Panel::Transit => self.transit_open(),
            Panel::Profile(id) => { let n = self.a.cfg.profiles.iter().find(|p| p.id == *id).map(|p| p.name.clone()).unwrap_or_default(); self.a.profile_name.set(&n); }
            Panel::DeckEdit(id) => { (self.a.step, self.a.space_tab) = (0, 0); self.a.space_found.clear(); self.load_button(&id.clone()); }
            _ => {}
        }
    }
    pub(super) fn foot(&mut self, l: Vec<crate::core::foot::Follow>) {
        let mut goals = vec![];
        for f in &l {
            let Some(old) = self.a.foot.iter().find(|o| o.team.id == f.team.id) else { continue };
            for m in f.next.iter().filter(|m| f.team.goals && m.state == State::Live) {
                let before = old.next.iter().find(|o| o.id == m.id).and_then(|o| o.score);
                if let (Some(b), Some(s)) = (before, m.score) { if s.0 + s.1 > b.0 + b.1 { let t = format!("But ! {} {}–{} {}", f.team.name, s.0, s.1, m.opp); goals.push((t, m.id.clone())); } }
            }
        }
        for (text, topic) in goals { self.bell(Bell { text, topic, wake: None }); }
        self.a.foot = l;
    }

    // ---------- notes ----------
    fn all_notes(&self) -> notes::Ask { notes::Ask::List(self.a.cfg.notes_dir(), self.a.cfg.draw_dir()) }
    /// Une note en cours d'enregistrement reste à l'écran jusqu'à la réponse : la liste vient après, et un échec ne perd rien.
    fn all_my_notes(&mut self) { self.flush_note(); if self.more.busy && self.a.note.is_some() { self.more.list = true; return; } (self.a.note, self.a.paint, self.a.paint_img, self.a.focus) = (None, None, None, None); self.a.note_error.clear(); self.note(self.all_notes()); }
    /// Note ou dessin ouvert, avec ce qui est à l'écran.
    fn on_screen(&self) -> Option<notes::Open> {
        let mut n = self.a.note.clone()?;
        match (&n.art, &self.a.paint) { (Some(_), Some(p)) => n.art = Some(Arc::new((p.w as u32, p.h as u32, p.bgra()))), _ => n.text = self.a.note_text.text.clone() }
        Some(n)
    }
    /// Dossier des notes introuvable (clé USB retirée) : la note est mise de côté, rien n'est perdu.
    fn note_aside(&mut self) -> bool {
        let Some(name) = self.on_screen().and_then(notes::aside) else { return false };
        (self.a.note_dirty, self.more.note_at, self.more.list) = (false, None, false);
        self.a.notice = Some(("Note mise de côté".into(), name, self.a.clock + 15.));
        true
    }
    fn note(&self, a: notes::Ask) { let _ = self.work.notes.send(a); }
    pub(super) fn note_typed(&mut self) { self.a.note_info = ""; self.a.note_dirty = true; self.more.note_at = Some(Instant::now() + Duration::from_millis(600)); }
    pub(super) fn save_note(&mut self, now: Instant) { if self.more.postit_at.is_some_and(|t| t <= now) { self.flush_postit(); }
        if !self.more.busy && self.more.note_at.is_some_and(|t| t <= now) { self.flush_note(); } }
    /// Un seul enregistrement à la fois : sinon le second prendrait le premier pour une modification venue d'ailleurs.
    fn flush_note(&mut self) {
        if self.more.busy || !self.a.note_dirty { return; }
        let Some(n) = self.on_screen() else { return };
        self.a.note = Some(n.clone());
        (self.a.note_dirty, self.more.note_at, self.more.busy) = (false, None, true);
        self.note(notes::Ask::Save(n));
    }
    pub(super) fn save_postit(&mut self) { self.more.postit_at = Some(Instant::now() + Duration::from_millis(600)); }
    fn flush_postit(&mut self) { if self.more.postit_at.take().is_some() { config::later(&postit_file(), &self.a.postit.text); } }
    pub(super) fn more_closed(&mut self) { self.flush_postit(); if self.brush.take().is_some() { self.pen_up(); } self.flush_note(); }
    pub(super) fn end_note(&mut self) {
        self.flush_postit();
        while self.more.busy { match self.work.rx.recv_timeout(Duration::from_secs(2)) { Ok(Msg::Notes(m)) => self.noted(m), Ok(_) => {} Err(_) => break } }
        // pas encore répondu, ou refusé : écrite ici
        if let (true, Some(n)) = (self.a.note_dirty || self.more.busy, self.on_screen()) { if notes::save(n.clone()).is_err() { notes::aside(n); } }
    }
    pub(super) fn noted(&mut self, m: notes::Out) {
        let a = &mut self.a;
        match m {
            notes::Out::List(l) => a.notes = l,
            notes::Out::Open(o) => {
                if a.note_dirty { return; }
                if a.note.as_ref() != Some(&o) {
                    a.paint = o.art.as_ref().map(|p| Paint::from_bgra(p.0 as usize, p.1 as usize, &p.2));
                    a.paint_img = a.paint.as_ref().map(shot);
                    a.note_text.set(&o.text); a.note_title.set(&o.path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default()); }
                a.focus = o.art.is_none().then_some(Field::Note);
                a.note = Some(o);
                a.note_error.clear();
                if let Some(p) = &mut self.pop { p.v.m = Mem::default(); }
            }
            notes::Out::Saved(was, o) => {
                self.more.busy = false;
                if let Some(n) = a.note.as_mut().filter(|n| n.path == was) { if o.path != was { a.note_title.set(&o.path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default()); } (n.path, n.at) = (o.path, o.at); }
                a.note_error.clear();
                if std::mem::take(&mut self.more.list) { self.all_my_notes(); }
                if std::mem::take(&mut self.more.swap) { self.swap(); }
            }
            notes::Out::Clear(p, was, r) => {
                a.note_busy = false;
                match r {
                    Err(e) => a.note_error = e,
                    // écrite ou changée entre-temps : on n'y touche pas
                    Ok(t) if a.note.as_ref().is_some_and(|n| n.path == p) && a.note_text.text == was => { a.note_text.all(); a.note_text.insert(&t); self.note_typed(); self.a.note_info = "Mis au clair. Ctrl+Z pour revenir"; }
                    // chemin vide : le pense-bête
                    Ok(t) if p.as_os_str().is_empty() && a.postit.text == was => {
                        a.postit.all();
                        a.postit.insert(&t);
                        a.note_info = "Mis au clair. Ctrl+Z pour revenir";
                        if self.pop.as_ref().is_none_or(|p| p.p != Panel::Postit) { a.notice = Some(("Pense-bête mis au clair".into(), String::new(), a.clock + 6.)); }
                        self.save_postit();
                    }
                    Ok(_) => {}
                }
            }
            notes::Out::Kept(t, name) => { if a.postit.text == t { a.postit.clear(); self.save_postit(); } self.a.notice = Some(("Gardé dans tes notes".into(), name, self.a.clock + 6.)); }
            notes::Out::Dir(d, art) => {
                a.notice = Some((if art { "Dessins" } else { "Notes" }.into(), config::short(&d), a.clock + 8.));
                // les dessins suivaient les notes : ils restent où ils sont
                if art { a.cfg.drawings = Some(d); } else { a.cfg.drawings = Some(a.cfg.draw_dir()); a.cfg.notes = Some(d); }
                a.note = None; self.save(); self.note(self.all_notes()); }
            notes::Out::Error(e) => {
                // pas enregistrée : gardée à l'écran, et réessayée
                if self.more.busy && a.note.is_some() { a.note_dirty = true; self.more.note_at = Some(Instant::now() + Duration::from_secs(5)); }
                // on voulait quitter cette note : une copie chez AyBar, et la liste s'ouvre
                if self.more.list && a.note_dirty { self.more.busy = false; if self.note_aside() { self.all_my_notes(); self.a.note_error = e; return; } }
                let a = &mut self.a;
                (self.more.busy, self.more.swap, self.more.list) = (false, false, false); if a.note.as_ref().is_some_and(|n| !n.path.exists()) && !a.note_dirty { a.note = None; let _ = self.work.notes.send(notes::Ask::List(a.cfg.notes_dir(), a.cfg.draw_dir())); } self.a.note_error = e; }
        }
    }
    /// Du pense-bête ou d'une note au dessin du jour, et retour là où on écrivait. Rien n'est perdu en route.
    fn swap(&mut self) {
        let Some((p, x, bar)) = self.pop.as_ref().filter(|p| !p.closing).map(|p| (p.p.clone(), p.x, p.bar)) else { return };
        if self.more.busy { self.more.swap = true; return; }
        let here = self.a.note.as_ref().filter(|_| p == Panel::Notes).map(|n| (n.path.clone(), n.art.is_some()));
        self.flush_note();
        let day = self.a.now.day;
        if let Some((art, true)) = here {
            self.more.art = Some((day, art));
            match self.more.text.clone().filter(|t| t.is_file()) { Some(t) => self.note(notes::Ask::Read(t)), None => { (self.a.note, self.a.paint, self.a.paint_img) = (None, None, None); self.open(Panel::Postit, x, bar); } }
            return;
        }
        if p != Panel::Notes { self.open(Panel::Notes, x, bar); }
        self.more.text = here.map(|h| h.0);
        // le dernier quitté d'un clic, sinon celui du jour déjà sur le disque
        let first = self.a.cfg.draw_dir().join(format!("Dessin du {}.png", day.long()));
        match self.more.art.clone().filter(|a| a.0 == day).map(|a| a.1).into_iter().chain([first]).find(|f| f.is_file()) { Some(f) => self.note(notes::Ask::Read(f)), None => self.new_art() }
    }
    fn new_art(&self) { self.note(notes::Ask::Draw(self.a.cfg.draw_dir(), format!("Dessin du {}", self.a.now.day.long()))); }
    // ---------- dessin ----------
    fn painted(&mut self) { self.a.paint_img = self.a.paint.as_ref().map(shot); self.note_typed(); self.dirty(); }
    /// Une couleur choisie quitte la gomme et la pipette.
    pub(super) fn ink(&mut self, c: u32) { self.a.pen.color = c; if matches!(self.a.pen.tool, Tool::Eraser | Tool::Pick) { self.a.pen.tool = Tool::Brush; } }
    fn on_sheet(&self, r: R, m: (f32, f32)) -> (f32, f32) { let k = self.a.paint.as_ref().map_or(1., |p| p.w as f32 / r.w); ((m.0 - r.x) * k, (m.1 - r.y) * k) }
    pub(super) fn pen_down(&mut self, r: R, m: (f32, f32)) {
        let (at, pen) = (self.on_sheet(r, m), self.a.pen);
        let Some(p) = &mut self.a.paint else { return };
        if pen.tool == Tool::Pick { let c = p.at(at); self.ink(c & 0xFF_FFFF); return; }
        self.brush = Some(r);
        if p.down(pen, at) { self.painted(); }
    }
    pub(super) fn pen_go(&mut self, m: (f32, f32)) {
        let Some(r) = self.brush else { return };
        let (at, even) = (self.on_sheet(r, m), unsafe { GetKeyState(VK_SHIFT.0 as i32) } < 0);
        if let Some(p) = &mut self.a.paint { p.go(at, even); }
        self.painted();
    }
    pub(super) fn pen_up(&mut self) { if self.a.paint.as_mut().is_some_and(Paint::up) { self.painted(); } }
    pub(super) fn pen_key(&mut self, k: VIRTUAL_KEY, ctrl: bool, shift: bool) -> bool {
        if self.a.paint.is_none() || self.pop.as_ref().is_none_or(|p| p.p != Panel::Notes) { return false; }
        let act = match k {
            VK_Z if ctrl => Act::Undo(!shift), VK_Y if ctrl => Act::Undo(false),
            _ if ctrl => return false,
            VK_B => Act::Tool(Tool::Brush), VK_E => Act::Tool(Tool::Eraser), VK_G => Act::Tool(Tool::Fill), VK_I => Act::Tool(Tool::Pick),
            VK_L => Act::Tool(Tool::Line), VK_R => Act::Tool(Tool::Rect), VK_O => Act::Tool(Tool::Ellipse),
            _ => return false,
        };
        self.act(act, 0, 0);
        self.dirty();
        true
    }
    pub(super) fn rename_note(&mut self) {
        let n = notes::clean(&self.a.note_title.text);
        let Some(p) = self.a.note.as_ref().map(|n| n.path.clone()) else { return };
        if n.is_empty() || p.file_stem().is_some_and(|s| s.to_string_lossy() == n) { return; }
        self.flush_note();
        self.note(notes::Ask::Rename(p, n));
    }
    /// Texte en cours : la note ouverte, le pense-bête ou une idée.
    fn sheet(&mut self) -> &mut Edit { match self.a.focus { Some(Field::Postit) => &mut self.a.postit, Some(Field::Idea) => &mut self.a.idea, _ => &mut self.a.note_text } }
    fn long(&mut self, w: f32) -> Option<Long> { let g = self.g.clone(); g.long(&self.sheet().text, NOTE, w) }
    /// Curseur posé sous la souris ; `select` : la sélection s'étend jusque-là.
    pub(super) fn note_point(&mut self, b: R, m: (f32, f32), select: bool) {
        let y = self.pop.as_ref().and_then(|p| p.v.m.scroll.get(&key("area", 0))).map_or(0., |s| s.0);
        let Some(l) = self.long(b.w - 2. * S4) else { return };
        self.sheet().put(l.at(m.0 - b.x - S4, m.1 - b.y - S3 + y), select);
        self.dirty();
    }
    pub(super) fn note_go(&mut self, k: VIRTUAL_KEY, ctrl: bool, shift: bool) {
        let Some(l) = self.long(match self.a.focus { Some(Field::Postit) => crate::panels::width(&Panel::Postit, &self.a) + 8., Some(Field::Idea) => crate::panels::width(&Panel::Idea, &self.a), _ => crate::panels::width(&Panel::Notes, &self.a) } - 2. * crate::panels::P - 2. * S4) else { return };
        let mut n = self.sheet().caret;
        match k {
            VK_UP => n = l.line(n, -1), VK_DOWN => n = l.line(n, 1),
            VK_PRIOR => for _ in 0..15 { n = l.line(n, -1); }, VK_NEXT => for _ in 0..15 { n = l.line(n, 1); },
            VK_HOME => n = if ctrl { 0 } else { l.edge(n, false) }, _ => n = if ctrl { usize::MAX } else { l.edge(n, true) },
        }
        self.sheet().put(n, shift);
        self.dirty();
    }

    // ---------- raccourcis ----------
    pub(super) fn button(&mut self, id: &str) -> Option<&mut deck::Button> { self.a.cfg.deck.iter_mut().find(|b| b.id == id) }
    fn editing(&self) -> Option<String> { match self.pop.as_ref().map(|p| &p.p) { Some(Panel::DeckEdit(id)) => Some(id.clone()), _ => None } }
    fn load_button(&mut self, id: &str) {
        let i = self.a.step;
        let Some(b) = self.button(id).cloned() else { return };
        self.a.deck_name.set(&b.label);
        self.a.deck_value.set(b.steps.get(i).map(|s| s.value.as_str()).unwrap_or(""));
    }
    /// Ce qui est tapé est gardé tout de suite : pas de bouton « Enregistrer ».
    pub(super) fn deck_typed(&mut self) {
        let Some(id) = self.editing() else { return };
        if self.a.focus == Some(Field::DeckValue) && self.button(&id).is_some_and(|b| b.space()) { self.space_typed(); return; }
        let (n, v, i) = (self.a.deck_name.text.clone(), self.a.deck_value.text.clone(), self.a.step);
        if let Some(b) = self.button(&id) { b.label = n; if let Some(s) = b.steps.get_mut(i) { s.value = v; } }
        self.save();
    }
    pub(super) fn step(&mut self, now: Instant) {
        let Some(r) = self.more.run.take_if(|r| r.at <= now) else { return };
        let Some(s) = self.button(&r.id).and_then(|b| b.steps.get(r.step).cloned()) else { return };
        if let Some(e) = deck::problem(&s).or_else(|| self.do_step(&s)) { self.a.deck_error = Some((r.id, e)); self.dirty(); return; }
        self.more.run = Some(Run { step: r.step + 1, at: now + Duration::from_millis(s.wait.min(10_000)), id: r.id });
    }
    fn do_step(&mut self, s: &deck::Step) -> Option<String> {
        let v = s.value.trim();
        let ok = match s.kind.as_str() {
            "app" | "url" => apps::run(v, false),
            "keys" => { shell::keys(&deck::keys(v).unwrap_or_default()); true }
            "text" => { shell::type_text(&s.value); true }
            "cmd" => shell::command(v),
            "media" => { shell::keys(&[deck::media(v)?]); true }
            _ => { match v { "mic" => self.act(Act::MicMute, 0, 0), "sound" => self.act(Act::Mute, 0, 0), "desktop" => self.act(Act::Desktop, 0, 0), "awake" => self.act(Act::Awake, 0, 0), "ranger" => self.tidy_act(Act::TidyGo), "nettoyer" => self.tidy_act(Act::TidyClean), "texte" => self.read_text(), "menage" => self.tidy_act(Act::TidyAll), _ => { let on = if self.a.cfg.autohide { "non" } else { "oui" }; self.set("autohide", on.into()) } } true }
        };
        (!ok).then(|| if s.kind == "app" { "Introuvable : corrige le chemin".into() } else { "Windows a refusé".into() })
    }

    pub(super) fn more(&mut self, act: Act, x: i32, bar: usize) {
        let from = self.pop.as_ref().map(|p| p.x).unwrap_or(x);
        match act {
            Act::NoteOpen(p) => { self.more.text = None; self.note(notes::Ask::Read(p)); }
            Act::NoteSwap => self.swap(),
            Act::NoteNew => self.note(notes::Ask::New(self.a.cfg.notes_dir())),
            Act::NoteBack => self.all_my_notes(),
            Act::NoticeOff => self.a.notice = None,
            Act::MissedOff => self.a.missed = None,
            Act::PostitKeep => self.note(notes::Ask::Keep(self.a.cfg.notes_dir(), self.a.postit.text.clone())),
            Act::PostitClear => { self.a.postit.clear(); self.save_postit(); self.a.focus = Some(Field::Postit); }
            Act::NoteDel(p) => { (self.a.note, self.a.paint, self.a.paint_img) = (None, None, None); self.a.note_dirty = false; self.more.note_at = None; self.a.focus = None; self.note(notes::Ask::Delete(p)); self.note(self.all_notes()); }
            a @ (Act::Ai(_) | Act::AiName(_) | Act::ChatModel(_) | Act::AiFirst(_) | Act::AiHide(_) | Act::AiShow | Act::AiLogin(_) | Act::AiAdd | Act::ChatStop | Act::ChatNew | Act::ChatCopy(_) | Act::Export | Act::Import | Act::ShareBar | Act::Install | Act::Update | Act::Relaunch) => self.ai(a, from, bar),
            Act::Score(id) => self.a.score.push(id),
            Act::Snooze => { if let Some(b) = self.more.bells.now.clone() { self.more.later.push((b, Instant::now() + Duration::from_secs(300))); } self.end_ring(); }
            Act::Alarm(i) => { if let Some(a) = self.a.alarms.get_mut(i) { a.on = !a.on; a.rung = a.passed(self.a.now).then_some(self.a.now.day); } self.save_alarms(); }
            Act::DawnTime(n) => { if let Some(a) = self.a.form.edit.and_then(|i| self.a.alarms.get_mut(i)) { a.dawn = crate::core::alarm::DAWN[n]; } self.save_alarms(); }
            Act::DawnColor(n) => { if let Some(a) = self.a.form.edit.and_then(|i| self.a.alarms.get_mut(i)) { let k = crate::core::alarm::SKIES[n]; (a.from, a.to) = (k.1, k.2); } self.save_alarms(); }
            Act::AlarmDawn(i) => { if let Some(a) = self.a.alarms.get_mut(i) { a.dawn = match a.dawn { 0 => 20, 20 => 40, _ => 0 }; } self.save_alarms(); }
            Act::AlarmSure(i) => { if let Some(a) = self.a.alarms.get_mut(i) { a.sure = !a.sure; } self.save_alarms(); self.close(); }
            Act::AlarmWake(i) => { if let Some(a) = self.a.alarms.get_mut(i) { a.wake = !a.wake; } self.save_alarms(); self.close(); }
            Act::Bt(id, on) => { self.a.bt_busy = Some(id.clone()); crate::sys::worker::bluetooth(&self.work, Some((id, on))); }
            Act::AlarmDel(i) => { self.a.form.edit = None; if i < self.a.alarms.len() { self.a.alarms.remove(i); } self.save_alarms(); }
            Act::Restore => if let Some(mut u) = self.a.undo.take() {
                if let Some(c) = u.all.take() { self.a.cfg = *c; self.screens(); }
                let c = &mut self.a.cfg;
                (c.tiles, c.second, c.bars) = u.bars;
                (c.pins, c.deck, c.teams, c.feeds, self.a.todos, self.a.alarms) = (u.pins, u.deck, u.teams, u.feeds, u.todos, u.alarms);
                if self.a.postit.text.is_empty() && !u.postit.is_empty() { self.a.postit.set(&u.postit); self.save_postit(); }
                self.save_alarms();
                self.pins_changed();
                (self.more.foot_at, self.more.cal_at) = (Instant::now(), Instant::now());
            },
            Act::Playlist(i) => if let Some(p) = self.a.cfg.playlists.get(i).cloned() { self.close(); crate::sys::worker::play(p); },
            Act::PlaylistAdd => match crate::sys::spotify::link(&shell::paste()) {
                Some(u) => crate::sys::worker::pin_playlist(&self.work, u),
                None => self.a.notice = Some(("Aucun lien Spotify copié".into(), "Dans Spotify : Partager, Copier le lien".into(), self.a.clock + 8.)),
            },
            Act::SpeedTest => if self.a.speed.take().is_some() { crate::sys::speed::stop(); } else { (self.a.speed, self.a.speed_bad) = (Some(Default::default()), false); crate::sys::worker::speed(&self.work); },
            Act::PlaylistDel(i) => { if i < self.a.cfg.playlists.len() { self.a.cfg.playlists.remove(i); } self.save(); self.close(); }
            Act::NoteClear if self.pop.as_ref().is_some_and(|p| p.p == Panel::Postit) => {
                let t = self.a.postit.text.clone();
                if self.a.note_busy || t.trim().is_empty() { return; }
                (self.a.note_busy, self.a.note_info) = (true, "");
                self.a.note_error.clear();
                let who = self.main_account();
                crate::sys::worker::clarify(&self.work, std::path::PathBuf::new(), t, who);
            }
            Act::NoteClear => { if let Some(n) = self.a.note.as_ref().filter(|_| !self.a.note_busy && !self.a.note_text.text.trim().is_empty()) { let (p, t, who) = (n.path.clone(), self.a.note_text.text.clone(), self.main_account()); self.a.note_error.clear(); self.a.note_busy = true; self.flush_note(); crate::sys::worker::clarify(&self.work, p, t, who); } }
            Act::NoteDraw => {
                if self.pop.as_ref().is_some_and(|p| p.p != Panel::Notes) { self.open(Panel::Notes, from, bar); }
                self.more.text = None;
                self.new_art(); }
            Act::Tool(t) => self.a.pen.tool = t,
            Act::Ink(c) => self.ink(c),
            Act::PenSize(i) => self.a.pen.size = i,
            Act::Undo(back) => if self.a.paint.as_mut().is_some_and(|p| p.undo(back)) { self.painted(); },
            Act::Wipe => if self.a.paint.as_mut().is_some_and(Paint::wipe) { self.painted(); },
            Act::NoteDir(art) => { let d = if art { self.a.cfg.draw_dir() } else { self.a.cfg.notes_dir() }; self.close(); self.note(notes::Ask::Pick(d, art)); }
            Act::Lighten(..) | Act::LightenAll | Act::LightenBack | Act::Clear(_) | Act::Moves(_) | Act::Device(_) | Act::Display(..) | Act::Veil(..) | Act::VeilAll | Act::Lang | Act::Boost => self.desk(act),
            Act::Dc(..) | Act::DcSeen | Act::Solo => self.discord_act(act),
            Act::DiscordLogin => {
                let (i, s) = (self.a.client.text.trim().to_string(), self.a.client_secret.text.trim().to_string());
                if !discord::valid(&i) || s.is_empty() { self.a.voice.error = if s.is_empty() { "Colle aussi le Client Secret." } else { "Le Client ID est une suite de chiffres : recopie-le." }.into(); return; }
                self.a.client.clear();
                self.a.client_secret.clear();
                self.a.focus = None;
                self.a.voice.status = discord::Status::Connecting;
                let _ = self.work.voice.send(discord::Ask::Login(i, s));
            }
            Act::DiscordJoin => { self.a.voice.status = discord::Status::Connecting; let _ = self.work.voice.send(discord::Ask::Login(self.a.ids.0.clone(), String::new())); }
            Act::DiscordOwn(on) => self.a.own_app = on,
            a @ (Act::Mini(_) | Act::ObsSave | Act::ObsStart | Act::StopIn(_) | Act::StopLater | Act::GameOpen(_) | Act::GameSet(..) | Act::Report | Act::IdeaCopy | Act::Sky(_)) => self.play_act(a),
            a @ (Act::SeriesAdd(_) | Act::SeriesDel(_) | Act::SeriesSeen(_) | Act::SeriesStep(..) | Act::SeriesOpen(_) | Act::SeriesTry(_) | Act::RoomBell | Act::Evening(_) | Act::WeekGo(_) | Act::WeekCopy) => self.evening_act(a),
            a @ (Act::TwitchLogin | Act::TwitchLogout | Act::TwitchPage | Act::TwitchBell(_) | Act::TwitchTop(_)) => self.twitch_act(a),
            Act::DcOpen(c) => self.a.dc_open = if self.a.dc_open == c { String::new() } else { c },
            Act::DcShow(c) => { let _ = self.work.voice.send(discord::Ask::Show(c)); self.act(Act::DiscordShow, x, bar); }
            Act::DcFrom(who) => { if let Some(w) = self.a.discord() { crate::sys::worker::enter(w.hwnd, who); } self.act(Act::DiscordShow, x, bar); }
            Act::DiscordShow => {
                self.close();
                if let Some(w) = self.a.discord() { wins::show(w.hwnd); return; }
                // réduit près de l'heure ou fermé : le relancer ramène sa fenêtre
                let p = self.a.index.iter().find(|x| x.0.eq_ignore_ascii_case("discord")).map(|x| x.1.clone());
                apps::run(p.as_deref().unwrap_or("https://discord.com/app"), false);
            }
            Act::Voice(v) => {
                let s = &mut self.a.voice;
                match &v { // l'écran répond tout de suite, Discord confirme ensuite
                    discord::Ask::Mute(m) => { s.mute = *m; if !m { s.deaf = false; } }
                    discord::Ask::Deaf(d) => s.deaf = *d,
                    discord::Ask::Leave => s.channel = None,
                    // la demande s'affiche dans la fenêtre de Discord : réduite, personne ne la verrait
                    discord::Ask::Notes => { if let Some(w) = self.a.discord() { wins::show(w.hwnd); } else if let Some(p) = self.a.index.iter().find(|x| x.0.eq_ignore_ascii_case("discord")).map(|x| x.1.clone()) { apps::run(&p, false); } }
                    _ => {}
                }
                let _ = self.work.voice.send(v);
            }
            Act::CalLogin => { let (u, p) = (self.a.user.text.trim().to_string(), self.a.pass.text.clone()); if u.is_empty() || p.is_empty() { self.a.cal.error = "Il manque l'identifiant ou le mot de passe.".into(); return; } self.a.cal_busy = true; self.a.focus = None; self.cal(cal::Ask::Login(u, p)); }
            Act::CalLogout => self.cal(cal::Ask::Logout),
            Act::CalToggle(u) => { if let Some(c) = self.a.cal.cals.iter_mut().find(|c| c.url == u) { c.on = !c.on; } self.cal(cal::Ask::Toggle(u)); }
            Act::CalDelete(h) => { if let Some(e) = self.a.cal.events.iter().find(|e| e.href == h) { self.a.cfg.counts.remove(e.key()); self.save(); } self.a.cal.events.retain(|e| e.href != h); self.cal(cal::Ask::Delete(h)); if self.in_menu() { self.close(); } }
            Act::CalSkip(h, d) => { self.a.cal.events.retain(|e| e.href != h || e.day != d); self.cal(cal::Ask::Skip(h, d)); if self.in_menu() { self.close(); } }
            Act::PlanRule(i) => { self.a.plan_opt.0 = i; self.a.focus = Some(Field::Plan); }
            Act::PlanRemind(i) => { self.a.plan_opt.1 = crate::core::ical::REMIND[i]; self.a.focus = Some(Field::Plan); }
            Act::PlanQuiet => { self.a.plan_opt.2 = !self.a.plan_opt.2; self.a.focus = Some(Field::Plan); }
            Act::CalEdit(None) => { self.more.draft = false; self.a.cal_edit = None; (self.a.plan_opt, self.a.plan_count) = ((0, 10, false), false); self.a.plan.clear(); }
            Act::CalEdit(Some(e)) => {
                self.more.draft = false;
                if self.in_menu() { self.open(Panel::Agenda, from, bar); }
                (self.a.day, self.a.month) = (e.day, e.day);
                let at = e.min.map(|m| format!(" {}h{:02}", m / 60, m % 60)).unwrap_or_default();
                self.a.plan.set(&format!("{} {}/{:02}{at}", e.title, e.day.d, e.day.m));
                let (r, q) = self.a.cfg.event(e.key());
                (self.a.plan_opt, self.a.plan_count) = ((crate::core::ical::rule_at(&e.rule), r, q), self.a.cfg.counts.contains_key(e.key()));
                (self.a.cal_edit, self.a.focus) = (Some(e), Some(Field::Plan));
            }
            Act::FeedDel(u) => { self.a.cfg.feeds.retain(|f| f.url != u); self.save(); self.cal_soon(300); }
            Act::Lueur(c) => {
                match &c { // l'écran répond tout de suite, Lueur confirme ensuite
                    lueur::Cmd::Auto(on) => self.a.lueur.auto = *on,
                    lueur::Cmd::Mode(m) => self.a.lueur.mode = m.to_string(),
                    lueur::Cmd::Profile(m) => self.a.lueur.profile = m.to_string(),
                    lueur::Cmd::Device(k, on) => { if let Some(d) = self.a.lueur.devices.iter_mut().find(|d| d.key == *k) { d.on = *on; } }
                    _ => {}
                }
                let _ = self.work.lueur.send(Some(c));
            }
            a @ (Act::TidyGo | Act::TidyAll | Act::TidyBack | Act::TidyClean | Act::TidyKind(_) | Act::TidyLine(_) | Act::TidyBin) => self.tidy_act(a),
            a @ (Act::ShelfItem(_) | Act::ShelfDel(_) | Act::ShelfAll | Act::ShelfClear) => self.shelf_act(a),
            a @ (Act::Profile(_) | Act::ProfileNew(_) | Act::ProfileBase(_) | Act::Base(_) | Act::ProfileDel(_) | Act::ProfileSet(..) | Act::ProfileIcon(..) | Act::ProfileColor(..) | Act::ProfileHide(..)) => self.profile_act(a, from, bar),
            a @ (Act::Lag | Act::LagAgain | Act::LagBack | Act::NoticeGo | Act::ShelfUp(_) | Act::GotItem(_) | Act::GotKeep(_) | Act::Paper(_) | Act::TripOpen(_) | Act::TripTime(..) | Act::TripDay(..) | Act::TripOff(_) | Act::PlanCount) => self.alert_act(a, from, bar),
            a @ (Act::TidyAuto | Act::BigShow(_) | Act::BigAsk(_) | Act::BigBin(_)) => self.big_act(a),
            a @ (Act::SortOn(_) | Act::SortOpen(_) | Act::SortName(_) | Act::SortTick(_) | Act::SortTickAll(_) | Act::SortPick(_) | Act::SortTo(_) | Act::SortNew | Act::SortGo) => self.sort_act(a, from, bar),
            Act::ReadText => self.read_text(),
            a @ (Act::TransitStop(_) | Act::TransitPick(_) | Act::TransitBack | Act::TransitDel(_) | Act::TransitWalk(_) | Act::TransitUp(_)) => self.transit_act(a),
            Act::WifiAgain => { self.a.fault = None; crate::sys::worker::net_again(self.a.net.name.clone()); self.more.net_at = Instant::now() + Duration::from_secs(8); }
            a @ (Act::SpaceNew | Act::SpaceFrom(_) | Act::SpaceAgain | Act::SpaceDel(_) | Act::SpaceUp(_) | Act::SpaceLow(_) | Act::SpaceAdd(_) | Act::SpaceTab(_) | Act::SpaceBar(_) | Act::SpaceVeil(_) | Act::SpaceGlow(_) | Act::SpacePin(_) | Act::SpaceQuiet | Act::SpaceChain) => self.space_act(a, from, bar),
            a @ (Act::GlowGet | Act::GlowNo | Act::GlowFull) => self.glow_act(a),
            Act::LueurOpen => { self.close(); if let Some(e) = lueur::exe() { apps::run(&e.to_string_lossy(), false); } self.more.glow_at = Instant::now() + Duration::from_secs(3); }
            Act::TeamAdd(i) => { if let Some(t) = self.a.teams.take().and_then(|l| l.into_iter().nth(i)) { if !self.a.cfg.teams.iter().any(|x| x.id == t.id) { self.a.cfg.teams.push(t); } } self.a.team.clear(); self.a.focus = None; self.save(); self.foot_soon(60); }
            Act::TeamDel(id) => { self.a.cfg.teams.retain(|t| t.id != id); self.a.foot.retain(|f| f.team.id != id); self.save(); }
            Act::TeamRemind(id, m) => { for t in self.a.cfg.teams.iter_mut().chain(self.a.foot.iter_mut().map(|f| &mut f.team)) { if t.id == id { t.remind = m; } } self.save(); }
            Act::Deck(id) => {
                self.a.deck_error = None;
                if let Some(b) = self.a.cfg.deck.iter().find(|b| b.id == id && b.space()).cloned() { self.close(); self.space(&b); return; }
                // les touches et le texte vont à la fenêtre d'avant : le panneau se ferme d'abord
                self.close();
                self.more.run = Some(Run { id, step: 0, at: Instant::now() + Duration::from_millis(200) });
            }
            Act::DeckNew => {
                let id = format!("r{}", unix());
                let n = self.a.cfg.deck.len();
                self.a.cfg.deck.push(deck::Button { mood: None, id: id.clone(), label: String::new(), icon: "eclair".into(), color: hex(FOLDERS[(n * 7) % FOLDERS.len()].0).to_hex(), steps: vec![deck::Step { kind: "app".into(), ..Default::default() }], wins: vec![] });
                self.save();
                self.open(Panel::DeckEdit(id), from, bar);
                self.a.focus = Some(Field::DeckName);
            }
            Act::DeckDel(id) => { if self.a.cfg.live.as_ref().is_some_and(|l| l.id == id) { self.space_quit(); } self.a.cfg.deck.retain(|b| b.id != id); self.save(); self.open(Panel::Deck, from, bar); }
            Act::DeckColor(id, c) => { if let Some(b) = self.button(&id) { b.color = c; } self.save(); }
            Act::DeckIcon(id, i) => { if let Some(b) = self.button(&id) { b.icon = crate::panels::DECK_ICONS[i].0.into(); } self.save(); }
            Act::DeckStep(i) => { self.a.step = i; if let Some(id) = self.editing() { self.load_button(&id); } }
            Act::DeckKind(k) => { let i = self.a.step; if let Some(s) = self.editing().and_then(|id| self.button(&id)).and_then(|b| b.steps.get_mut(i)) { s.kind = deck::KINDS[k].0.into(); } self.a.focus = Some(Field::DeckValue); self.save(); }
            Act::DeckPick(v) => { let i = self.a.step; if let Some(s) = self.editing().and_then(|id| self.button(&id)).and_then(|b| b.steps.get_mut(i)) { s.value = v.into(); } self.a.deck_value.set(v); self.a.focus = None; self.save(); }
            Act::DeckMore => {
                if let Some(id) = self.editing() { if let Some(b) = self.button(&id) { if b.steps.len() < 6 { if let Some(s) = b.steps.last_mut() { s.wait = s.wait.max(400); } b.steps.push(deck::Step { kind: "app".into(), ..Default::default() }); let n = b.steps.len() - 1; self.a.step = n; } } self.load_button(&id); }
                self.save();
            }
            Act::DeckLess => { let i = self.a.step; if let Some(id) = self.editing() { if let Some(b) = self.button(&id) { if b.steps.len() > 1 { b.steps.remove(i); } } self.a.step = i.saturating_sub(1); self.load_button(&id); } self.save(); }
            _ => {}
        }
    }
}
