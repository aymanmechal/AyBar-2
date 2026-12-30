//! Ménage, étagère, espaces de travail, et résumé en quittant un jeu.
use super::*;
use crate::core::{deck::Button, places::Place, time::Now};
use crate::sys::{ai::unix, places, shelf, tidy, worker};

/// Partie en cours : ce qu'il en était au début.
struct Away { at: Instant, now: Now, unix: i64, unread: Option<u8>, sessions: Vec<(String, i64)> }
#[derive(Default)]
pub struct Extra { /// Fenêtres d'un espace attendues : place, jusqu'à quand.
    wait: Vec<(Place, Instant)>, /// Déjà ouvertes au lancement de l'espace, ou déjà placées.
    had: Vec<isize>, away: Option<Away>, recap: Option<(Instant, Away)>, /// Panneau ouvert tout seul : quand il se ferme.
    until: Option<Instant>, /// Rangement parti tout seul, et ce qu'il faut en dire au retour.
    alone: bool, told: Option<String> }

/// Durée d'une partie à partir de laquelle un résumé a un sens.
fn long_game() -> u64 { std::env::var("AYBAR_PARTIE").ok().and_then(|s| s.parse().ok()).unwrap_or(600) }

impl Core {
    // ---------- ménage ----------
    /// Fichiers dont AyBar se sert : les déplacer casserait la barre.
    fn kept(&self) -> Vec<String> {
        let c = &self.a.cfg;
        let mut l = vec![];
        bar::flat(&c.pins, &mut l);
        l.into_iter().map(|p| p.path).chain(c.deck.iter().flat_map(|b| b.steps.iter().map(|s| s.value.clone()))).chain(c.shelf.iter().cloned()).chain(c.places.iter().map(|p| p.path.clone()))
            .chain([c.notes_dir(), c.draw_dir()].map(|p| p.to_string_lossy().into())).map(|p| p.to_lowercase()).collect()
    }
    pub(super) fn tidy_look(&mut self) { (self.a.tidy_bin, self.a.tidy_said) = (false, String::new()); worker::tidy(&self.work, self.kept(), |_| String::new()); }
    pub(super) fn tidied(&mut self, s: crate::core::tidy::State, said: String) {
        self.a.tidy = Some(s);
        if said.is_empty() { return; }
        (self.a.tidy_busy, self.a.tidy_bin) = (false, false);
        if std::mem::take(&mut self.extra.alone) { if said.contains("rangé") && !said.starts_with("Tout") { self.extra.told = Some(said); } return; }
        if self.pop.as_ref().is_none_or(|p| p.p != Panel::Tidy) { self.a.notice = Some((said.clone(), "Détails dans Ménage".into(), self.a.clock + 8.)); }
        self.a.tidy_said = said;
    }
    pub(super) fn tidy_act(&mut self, act: Act) {
        let flip = |l: &mut Vec<String>, id: String| if l.contains(&id) { l.retain(|x| *x != id); } else { l.push(id); };
        match act {
            Act::TidyKind(id) => { flip(&mut self.a.cfg.tidy_off, id); self.save(); return; }
            Act::TidyLine(id) => { flip(&mut self.a.cfg.clean_off, id); self.save(); return; }
            Act::TidyBin => { self.a.tidy_bin = !self.a.tidy_bin; return; }
            _ => {}
        }
        if std::mem::replace(&mut self.a.tidy_busy, true) { return; }
        self.a.tidy_said.clear();
        let some = |n: usize, w: &str| if n > 1 { format!("{n} fichiers {w}s") } else { format!("1 fichier {w}") };
        let keep = self.kept();
        match act {
            Act::TidyGo => {
                let off = self.a.cfg.tidy_off.clone();
                worker::tidy(&self.work, keep, move |k| match tidy::sort(&off, k) { (0, 0) => "Tout était déjà rangé".into(), (n, 0) => some(n, "rangé"), (0, k) => format!("{} : ouvert ailleurs", some(k, "laissé")), (n, k) => format!("{}, {k} laissé{} : ouvert ailleurs", some(n, "rangé"), if k > 1 { "s" } else { "" }) });
            }
            Act::TidyBack => worker::tidy(&self.work, keep, move |_| match tidy::back() { (0, 0) => "Rien à remettre".into(), (n, 0) => format!("{} en place", some(n, "remis").replace("remiss", "remis")), (n, k) => format!("{n} remis en place, {k} pas pu") }),
            _ => {
                // hors du panneau, la corbeille n'est jamais vidée
                let ids = self.pop.as_ref().filter(|p| p.p == Panel::Tidy).and(self.a.tidy.as_ref()).map(|s| s.picked(&self.a.cfg.clean_off, self.a.tidy_bin).0);
                let off = self.a.cfg.clean_off.clone();
                let sort = (act == Act::TidyAll).then(|| self.a.cfg.tidy_off.clone());
                worker::tidy(&self.work, keep, move |k| {
                    let moved = sort.map(|off| tidy::sort(&off, k).0);
                    let ids = ids.unwrap_or_else(|| crate::core::tidy::State { junk: tidy::junk(), ..Default::default() }.picked(&off, false).0);
                    let n = tidy::clean(&ids);
                    match (moved, n < 1e5) {
                        (None | Some(0), true) => if moved.is_some() { "Tout était déjà propre" } else { "Rien à nettoyer" }.into(),
                        (None | Some(0), false) => format!("{} libérés", size(n)),
                        (Some(m), true) => some(m, "rangé"),
                        (Some(m), false) => format!("{}, {} libérés", some(m, "rangé"), size(n)),
                    }
                });
            }
        }
        if self.pop.as_ref().is_some_and(|p| matches!(p.p, Panel::Menu(_))) { self.close(); }
    }
    /// Une fois par semaine, quand personne n'est devant le PC. Le résultat attend le retour.
    pub(super) fn tidy_alone(&mut self) {
        if self.extra.told.is_none() && !self.a.cfg.tidy_auto { return; }
        let idle = crate::sys::devices::idle();
        if idle < 3 { if let Some(s) = self.extra.told.take() { self.a.notice = Some((s, "Annulable dans Ménage".into(), self.a.clock + 12.)); self.dirty(); } return; }
        static WAIT: std::sync::LazyLock<u32> = std::sync::LazyLock::new(|| std::env::var("AYBAR_SEUL").ok().and_then(|s| s.parse().ok()).unwrap_or(900));
        if !self.a.cfg.tidy_auto || idle < *WAIT || unix() - self.a.cfg.tidy_at < 7 * 86400 || self.a.tidy_busy || self.pop.is_some() || self.extra.away.is_some() { return; }
        self.a.cfg.tidy_at = unix();
        self.extra.alone = true;
        self.tidy_act(Act::TidyGo);
        self.save();
    }
    // ---------- grand rangement ----------
    pub(super) fn sort_look(&mut self) {
        let a = &mut self.a;
        (a.sort, a.sort_open, a.sort_edit, a.sort_pick) = (None, None, None, false);
        a.sort_sel.clear();
        worker::sort(&self.work, self.kept());
    }
    /// Nom tapé pour un dossier à créer.
    pub(super) fn sort_named(&mut self) {
        let a = &mut self.a;
        if let (Some(d), Some(p)) = (a.sort_edit.take(), &mut a.sort) { p.rename(d, &a.sort_name.text); a.sort_open = None; }
        a.focus = None;
    }
    pub(super) fn sort_act(&mut self, act: Act, from: i32, bar: usize) {
        if self.a.sort_edit.is_some() && !matches!(act, Act::SortName(_)) { self.sort_named(); }
        let a = &mut self.a;
        let Some(p) = &mut a.sort else { return };
        match act {
            Act::SortOn(d) => if let Some(d) = p.dirs.get_mut(d) { d.on = !d.on; },
            Act::SortOpen(d) => a.sort_open = if a.sort_open == Some(d) { None } else { Some(d) },
            Act::SortName(d) => if let Some(x) = p.dirs.get(d).filter(|x| x.new) {
                a.sort_name.set(&x.path.file_name().unwrap_or_default().to_string_lossy());
                a.sort_name.all();
                (a.sort_edit, a.focus) = (Some(d), Some(Field::SortName));
            },
            Act::SortTick(i) => if !a.sort_sel.remove(&i) { a.sort_sel.insert(i); },
            Act::SortTickAll(d) => { let l = p.of(d); if l.iter().all(|i| a.sort_sel.contains(i)) { for i in l { a.sort_sel.remove(&i); } } else { a.sort_sel.extend(l); } }
            Act::SortPick(on) => a.sort_pick = on && !a.sort_sel.is_empty(),
            Act::SortTo(d) => { for i in std::mem::take(&mut a.sort_sel) { p.put(i, d.clone()); } a.sort_pick = false; }
            Act::SortNew => {
                let l: Vec<usize> = std::mem::take(&mut a.sort_sel).into_iter().collect();
                a.sort_pick = false;
                let Some(d) = l.first().and_then(|i| p.fresh(*i)) else { return };
                let to = p.dirs[d].path.clone();
                for i in &l[1..] { p.put(*i, Some(to.clone())); }
                self.sort_act(Act::SortName(d), from, bar);
            }
            Act::SortGo => {
                let l = p.moves();
                if l.is_empty() || std::mem::replace(&mut a.tidy_busy, true) { return; }
                let keep = self.kept();
                self.open(Panel::Tidy, from, bar);
                worker::tidy(&self.work, keep, move |_| match tidy::arrange(l) { (n, 0) => format!("{n} fichier{} rangé{}", if n > 1 { "s" } else { "" }, if n > 1 { "s" } else { "" }), (n, k) => format!("{n} rangés, {k} laissés : ouverts ailleurs") });
            }
            _ => {}
        }
    }
    // ---------- gros fichiers ----------
    pub(super) fn big_look(&mut self) { (self.a.big, self.a.big_ask, self.a.big_out) = (None, None, 0.); worker::big(&self.work, self.kept()); }
    pub(super) fn big_act(&mut self, act: Act) {
        let path = |s: &Self, i: usize| s.a.big.as_ref().and_then(|l| l.get(i)).map(|b| b.path.clone());
        match act {
            Act::TidyAuto => { self.a.cfg.tidy_auto = !self.a.cfg.tidy_auto; self.save(); }
            Act::BigShow(i) => if let Some(p) = path(self, i) { apps::reveal(&p); },
            Act::BigAsk(i) => self.a.big_ask = if self.a.big_ask == Some(i) { None } else { Some(i) },
            Act::BigBin(i) if self.a.big_ask == Some(i) => { self.a.big_ask = None; if let Some(p) = path(self, i) { worker::bin(&self.work, p); } }
            _ => {}
        }
    }
    pub(super) fn binned(&mut self, p: String, ok: bool) {
        if !ok { self.a.notice = Some(("Fichier laissé à sa place".into(), p.rsplit('\\').next().unwrap_or("").into(), self.a.clock + 6.)); return; }
        self.a.big_ask = None;
        if let Some(l) = &mut self.a.big { if let Some(i) = l.iter().position(|b| b.path == p) { self.a.big_out += l.remove(i).size; } }
    }
    // ---------- texte à l'écran ----------
    pub(super) fn read_text(&mut self) { self.close(); worker::read(&self.work); }
    pub(super) fn got_text(&mut self, r: std::result::Result<String, String>) {
        self.a.notice = Some(match r { Ok(s) => { shell::copy(&s); ("Texte copié".into(), s.split_whitespace().take(8).collect::<Vec<_>>().join(" "), self.a.clock + 6.) } Err(e) => ("Texte à l'écran".into(), e, self.a.clock + 6.) });
    }
    // ---------- étagère ----------
    pub(super) fn shelve(&mut self, f: String) { let l = &mut self.a.cfg.shelf; l.retain(|x| *x != f); l.push(f); if l.len() > 30 { l.remove(0); } self.save(); }
    /// Une ligne tirée hors de l'étagère. Windows garde la main jusqu'au lâcher.
    pub(super) fn shelf_out(&mut self, h: isize, act: &Act) {
        let l = match act { Act::ShelfItem(i) => self.a.cfg.shelf.get(*i).cloned().into_iter().collect(), _ => self.a.cfg.shelf.clone() };
        (self.press, self.tip, self.hover) = (None, None, None);
        if let Some(v) = self.view(h) { (v.down, v.mouse, v.dirty) = (false, None, true); }
        unsafe { let _ = ReleaseCapture(); }
        if shelf::drag(h, &l) { self.close(); }
    }
    pub(super) fn shelf_act(&mut self, act: Act) {
        match act {
            Act::ShelfItem(i) => { let Some(f) = self.a.cfg.shelf.get(i).cloned() else { return }; self.close(); if !apps::run(&f, false) { self.a.notice = Some(("Fichier introuvable".into(), f.rsplit('\\').next().unwrap_or("").into(), self.a.clock + 6.)); } }
            Act::ShelfDel(i) => { if i < self.a.cfg.shelf.len() { self.a.cfg.shelf.remove(i); } self.save(); if self.a.cfg.shelf.is_empty() || self.pop.as_ref().is_some_and(|p| matches!(p.p, Panel::Menu(_))) { self.close(); } }
            Act::ShelfClear => { self.a.cfg.shelf.clear(); self.save(); self.close(); }
            _ => {}
        }
    }
    // ---------- espaces ----------
    /// Fenêtres ouvertes et visibles, avec de quoi les relancer.
    fn windows_now(&self) -> Vec<Place> {
        self.a.wins.iter().filter(|w| !w.min).filter_map(|w| {
            let mut p = places::read(w, &self.a.named(&w.key, &crate::sys::stats::nice(&w.exe)))?;
            if let Some(Slot::App { path, name, .. }) = self.a.slots.iter().find(|s| matches!(s, Slot::App { key, .. } if *key == w.key)) { (p.path, p.name) = (path.clone(), name.clone()); }
            Some(p)
        }).take(12).collect()
    }
    pub(super) fn space_act(&mut self, act: Act, from: i32, bar: usize) {
        if act == Act::SpaceNew {
            let wins = self.windows_now();
            if wins.is_empty() { self.a.notice = Some(("Aucune fenêtre ouverte".into(), "Ouvre tes apps, puis recommence".into(), self.a.clock + 6.)); return; }
            let (id, n) = (format!("r{}", unix()), self.a.cfg.deck.len());
            self.a.cfg.deck.push(Button { id: id.clone(), label: "Mon espace".into(), icon: "ecran".into(), color: hex(FOLDERS[(n * 7) % FOLDERS.len()].0).to_hex(), steps: vec![], wins });
            self.save();
            self.open(Panel::DeckEdit(id), from, bar);
            self.a.focus = Some(Field::DeckName);
            self.a.deck_name.all();
            return;
        }
        let Some(Panel::DeckEdit(id)) = self.pop.as_ref().map(|p| p.p.clone()) else { return };
        let now = if act == Act::SpaceAgain { self.windows_now() } else { vec![] };
        let Some(b) = self.a.cfg.deck.iter_mut().find(|b| b.id == id) else { return };
        match act { Act::SpaceDel(i) if b.wins.len() > 1 && i < b.wins.len() => { b.wins.remove(i); } Act::SpaceAgain if !now.is_empty() => b.wins = now, _ => return }
        self.save();
    }
    /// Remet en place ce qui est ouvert, lance le reste et le place à son arrivée.
    pub(super) fn space(&mut self, b: &Button) {
        let end = Instant::now() + Duration::from_secs(40);
        let (mut used, mut l, mut opened, mut lost) = (vec![], vec![], 0, vec![]);
        self.extra.wait.clear();
        for p in &b.wins {
            if let Some(w) = self.a.wins.iter().find(|w| !used.contains(&w.hwnd) && p.fits(&w.app, &w.title)) { used.push(w.hwnd); l.push((w.hwnd, p.clone(), false)); }
            else if apps::run(&p.path, false) { opened += 1; self.extra.wait.push((p.clone(), end)); } else { lost.push(p.name.clone()); }
        }
        self.extra.had = self.a.wins.iter().map(|w| w.hwnd).collect();
        worker::place(l);
        let sub = if !lost.is_empty() { format!("Introuvable : {}", lost.join(", ")) } else { match opened { 0 => "Fenêtres remises en place".into(), 1 => "1 app lancée".into(), n => format!("{n} apps lancées") } };
        self.a.notice = Some((if b.label.is_empty() { "Espace".into() } else { b.label.clone() }, sub, self.a.clock + 5.));
    }
    pub(super) fn expected(&self, w: &Win) -> bool { self.extra.wait.iter().any(|x| x.0.fits(&w.app, &w.title)) }
    /// Fenêtres d'un espace qui viennent d'arriver. Un écran de chargement ne compte pas : `read` ne le voit pas.
    pub(super) fn space_step(&mut self, now: Instant) {
        self.extra.wait.retain(|x| x.1 > now);
        if self.extra.wait.is_empty() { return; }
        for w in self.a.wins.clone() {
            if self.extra.had.contains(&w.hwnd) || places::read(&w, "").is_none() { continue; }
            let Some(i) = self.extra.wait.iter().position(|x| x.0.fits(&w.app, &w.title)) else { continue };
            let p = self.extra.wait.remove(i).0;
            self.extra.had.push(w.hwnd);
            for ms in [150, 900, 2500] { self.placing.push((now + Duration::from_millis(ms), w.hwnd, p.clone(), false)); }
        }
    }
    // ---------- résumé après un jeu ----------
    pub(super) fn game_on(&mut self) {
        if self.extra.away.is_some() { return; }
        let now = unix();
        let sessions = self.a.accounts.iter().filter_map(|x| x.limits.first().filter(|l| l.label == "Session" && l.used >= 0.3 && l.reset > 0).map(|l| (x.name.clone(), now + l.reset))).collect();
        self.extra.away = Some(Away { at: Instant::now(), now: self.a.now, unix: now, unread: self.a.unread(), sessions });
    }
    pub(super) fn game_off(&mut self) {
        let Some(w) = self.extra.away.take() else { return };
        if !self.a.cfg.recap || w.at.elapsed().as_secs() < long_game() { return; }
        // le score a pu changer : il est relu avant le résumé
        self.score_soon();
        self.extra.recap = Some((Instant::now() + Duration::from_secs(8), w));
    }
    pub(super) fn recap_step(&mut self, now: Instant) {
        if let Some(t) = self.extra.until {
            match &mut self.pop { Some(p) if matches!(p.p, Panel::Menu(_)) && !p.closing => if p.v.mouse.is_some() { self.extra.until = Some(now + Duration::from_secs(4)); } else if t <= now { self.extra.until = None; self.close(); }, _ => self.extra.until = None }
        }
        let Some((_, w)) = self.extra.recap.take_if(|r| r.0 <= now) else { return };
        // reparti dans un jeu, ou un panneau déjà ouvert : pas maintenant
        if self.extra.away.is_some() || self.pop.is_some() { return; }
        let l = self.recap(&w);
        if l.len() < 2 { return; }
        let Some(b) = self.bars.first() else { return };
        let x = b.v.hits.iter().find(|h| h.act == Act::Open(Panel::Todos)).map_or((b.screen.left + b.screen.right) / 2, |h| b.screen.left + (h.r.cx() * b.v.scale) as i32);
        self.show(Panel::Menu(l), x, 0);
        self.extra.until = Some(now + Duration::from_secs(14));
    }
    /// Premier passage de la journée devant le PC : ce qui t'attend. Rien de prévu : rien ne s'ouvre.
    pub(super) fn morning(&mut self) {
        let (n, c) = (self.a.now, &self.a.cfg);
        let today = format!("{:04}-{:02}-{:02}", n.day.y, n.day.m, n.day.d);
        // laisse à l'agenda et aux matchs le temps d'être lus
        if !c.morning || c.morning_at == today || !(5 * 60..14 * 60).contains(&n.min) || self.a.clock < 25. { return; }
        if self.pop.is_some() || self.a.ring.is_some() || self.a.streaming || self.extra.away.is_some() || self.desk.in_front() || self.bars.iter().any(|b| b.hidden) || crate::sys::devices::idle() > 20 { return; }
        let monday = n.day.add(-(n.day.weekday() as i64));
        let week = c.morning_at < format!("{:04}-{:02}-{:02}", monday.y, monday.m, monday.d) && self.a.usage.week(monday.add(-7), c.day_end).total > 3600;
        self.a.cfg.morning_at = today;
        self.save();
        let l = self.day_ahead(week);
        if l.len() < 2 { return; }
        let Some(b) = self.bars.first() else { return };
        let x = b.v.hits.iter().find(|h| h.act == Act::Open(Panel::Agenda)).map_or((b.screen.left + b.screen.right) / 2, |h| b.screen.left + (h.r.cx() * b.v.scale) as i32);
        self.show(Panel::Menu(l), x, 0);
        self.extra.until = Some(Instant::now() + Duration::from_secs(20));
    }
    /// `week` : premier résumé depuis lundi, et la semaine d'avant a été comptée.
    fn day_ahead(&self, week: bool) -> Vec<Item> {
        let a = &self.a;
        let it = |icon, label: String, act| Item { icon, label, act, danger: false };
        let hm = |m: u32| format!("{:02}:{:02}", m / 60, m % 60);
        let mut l = vec![];
        for e in a.cal.events.iter().filter(|e| e.day == a.now.day && e.min.is_none_or(|m| m >= a.now.min)).take(3) { l.push(it(ic::CALENDAR_CHECK, e.min.map_or(e.title.clone(), |m| format!("{} · {}", hm(m), e.title)), Act::Open(Panel::Agenda))); }
        for t in a.open_todos().into_iter().filter(|t| t.due.is_some_and(|d| d <= a.now.day)).take(3) { l.push(it(ic::CHECK_SQUARE, if a.late(t) { format!("{} · en retard", t.text) } else { t.min.map_or(t.text.clone(), |m| format!("{} · {}", hm(m), t.text)) }, Act::Open(Panel::Todos))); }
        for f in &a.foot { if let Some(m) = f.next.iter().find(|m| m.start > a.unix && shell::local(m.start).0 == a.now.day) { l.push(it(ic::SOCCER_BALL, format!("{} · {} – {}", hm(shell::local(m.start).1), f.team.name, m.opp), Act::Open(Panel::Foot))); } }
        for s in &a.cfg.series {
            if let Some(e) = s.fresh(a.unix) { l.push(it(ic::TELEVISION, format!("{} · {} sorti", s.name, e.label()), Act::Open(Panel::Series))); }
            else if let Some(e) = s.coming(a.unix).filter(|e| shell::local(e.at).0 == a.now.day) { l.push(it(ic::TELEVISION, format!("{} · {} · {}", hm(shell::local(e.at).1), s.name, e.label()), Act::Open(Panel::Series))); }
        }
        if week { l.push(it(ic::CHART_BAR, "Ton bilan de la semaine est prêt".into(), Act::Open(Panel::Week))); }
        if l.is_empty() { return l; }
        if let Some(d) = a.weather.as_ref().and_then(|w| w.days.iter().find(|d| d.0 == a.now.day)) { l.push(it(wx_icon(d.3, true), format!("{}, {:.0}° à {:.0}°", wx_label(d.3), d.1.min(d.2), d.1.max(d.2)), Act::Open(Panel::Agenda))); }
        l.insert(0, it(' ', "Aujourd'hui".into(), Act::None));
        l
    }
    fn recap(&self, w: &Away) -> Vec<Item> {
        let a = &self.a;
        let it = |icon, label: String, act| Item { icon, label, act, danger: false };
        let mut l = vec![it(' ', format!("Pendant ta partie · {}", crate::core::usage::dur(w.at.elapsed().as_secs() as u32)), Act::None)];
        // qui a écrit pendant la partie, si Discord le dit
        let mut who: Vec<&str> = vec![];
        for n in a.voice.inbox.iter().rev().filter(|n| n.at >= w.unix) { if !who.contains(&n.who.as_str()) { who.push(&n.who); } }
        if !who.is_empty() { l.push(it(ic::DISCORD_LOGO, format!("{}{} t'{} écrit", who[..who.len().min(2)].join(", "), if who.len() > 2 { format!(" et {} autres", who.len() - 2) } else { String::new() }, if who.len() > 1 { "ont" } else { "a" }), Act::Open(Panel::Discord))); }
        else if let Some(n) = a.unread().filter(|n| *n > 0 && Some(*n) > w.unread) { l.push(it(ic::DISCORD_LOGO, format!("{} message{} pour toi", crate::core::badge::label(n), if n > 1 { "s" } else { "" }), Act::DiscordShow)); }
        let begun = (w.now.day, w.now.min);
        for t in a.open_todos().into_iter().filter(|t| a.late(t) && t.due.zip(t.min).is_some_and(|x| x >= begun)).take(3) { l.push(it(ic::CHECK_SQUARE, format!("{} · {}", t.text, t.when(a.now.day)), Act::Open(Panel::Todos))); }
        for f in &a.foot {
            let Some(m) = f.next.iter().chain(&f.past).find(|m| m.start > w.unix - 7200 && m.start < a.unix && m.score.is_some()) else { continue };
            let s = m.score.filter(|_| !a.secret(m)).map_or("score caché".into(), |s| format!("{} – {}", s.0, s.1));
            l.push(it(ic::SOCCER_BALL, format!("{} · {} : {s}", f.team.name, m.opp), Act::Open(Panel::Foot)));
        }
        for x in a.my_live().iter().filter(|x| x.since > w.unix && a.cfg.twitch.contains(&x.id)).take(3) { l.push(it(ic::TWITCH_LOGO, format!("{} est en direct", x.name), Act::OpenUrl(format!("https://www.twitch.tv/{}", x.login)))); }
        for (n, end) in &w.sessions { if *end <= unix() { l.push(it(ic::CLAUDE_LOGO, format!("{n} : session repartie à zéro"), Act::Open(Panel::Ai))); } }
        if let Some((n, m)) = a.soon() { l.push(it(ic::CALENDAR_CHECK, if m > 0 { format!("{n} dans {m} min") } else { format!("{n}, c'est maintenant") }, Act::Open(Panel::Agenda))); }
        l
    }
}
