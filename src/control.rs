//! Le chef d'orchestre : reçoit les événements et les messages des fils de fond, exécute les actions.
use crate::app::*;
use crate::core::{calc, config::{self, Folder, Pin, PinApp, TILES}, quick::{every, quick}, search::score};
use crate::sys::{apps, clip::Raw, keys::Key, recent, shell, windows as wins, worker::*};
use crate::ui::{hsl, icons as ic, *};
use crate::win::*;
use crate::bar;
use std::rc::Rc;
use std::time::{Duration, Instant};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

mod ai;
mod alert;
mod desk;
mod discord;
mod folder;
mod glow;
mod more;
mod places;
mod play;
mod profile;
mod tidy;
mod timer;
mod transit;
pub use transit::hm;
mod evening;
mod stick;
mod space;
mod twitch;

struct Hover { bar: usize, act: Act, tip: String, x: i32, y: Option<(i32, i32)>, at: Instant }
pub struct Core {
    pub a: App, pub g: Rc<Gfx>, pub bars: Vec<Bar>, pub pop: Option<Pop>, /// Panneaux épinglés dont on ne se sert pas en ce moment. Un clic dessus en fait `pop`.
    pub parked: Vec<Pop>, pub tip: Option<Tip>,
    work: Work, hub: HWND, t0: Instant, next: Instant, wins_at: Option<Instant>, screens_at: Option<Instant>, sig: String, watch: Watch,
    /// Souris au bord d'un plein écran : prochain regard, position, regards sans bouger.
    edge: Option<(Instant, i32, i32, u8)>, /// Dernier mouvement de la souris sur une barre.
    moved_at: Instant, hover: Option<Hover>, tip_out: Option<Instant>, press: Option<(isize, Act, f32)>, press_y: f32, grab: Option<(Sl, R)>, /// Sélection en cours dans une note.
    text: Option<R>, /// Feuille de dessin, pendant un trait.
    brush: Option<R>, left: Option<Instant>,
    timer_end: Option<Instant>, ringing: Instant, ring_at: Option<Instant>, save_at: Option<Instant>, ai_at: Instant, wx_at: Instant, wall_at: Instant, wall_seen: Option<std::time::SystemTime>, update_at: Instant,
    taskbar: Option<u32>, try_only: bool, files: Vec<Found>, quit: bool, more: more::More, desk: desk::Desk, /// Fenêtres à mettre en place, et quand ; raccourcis pris ; carte : zone, départ, place d'avant, taille ou déplacement.
    placing: Vec<(Instant, isize, crate::core::places::Place, bool)>, extra: tidy::Extra, stage: space::Stage, fun: evening::Fun, play: play::Play, alert: alert::Alert, /// Panneau épinglé qu'on déplace : souris et place au départ.
    carry: Option<((i32, i32), (i32, i32))>, /// Menu d'une icône cachée : le panneau l'attend, ouvert.
    stay: Option<stick::Stay>, /// Clic molette : le panneau reste ouvert ; cette action ne le ferme pas.
    linger: bool, keep: bool, /// Dernier défilement d'une liste à la molette.
    rolled: Instant, hot: bool, map: Option<(R, (f32, f32), crate::core::places::Place, bool)>, every_at: Instant, every_once: bool, /// La version a tenu assez longtemps.
    settled: bool,
}
/// Réglages et panneaux qu'on trouve depuis Démarrer : nom, autres mots, où ça mène.
const PLACES: [(&str, &str, Act); 36] = [
    ("Transports", "bus métro tram train horaires arrêt", Act::Open(Panel::Transit)), ("Raccourcis", "boutons deck actions", Act::Open(Panel::Deck)), ("Lueur", "ruban led lumière ambiance", Act::Open(Panel::Lueur)), ("Foot", "match score ligue équipe", Act::Open(Panel::Foot)),
    ("Limites d'IA", "claude codex quota", Act::Open(Panel::Ai)), ("Minuteur et réveil", "chrono alarme compte à rebours", Act::Open(Panel::Timer)), ("Tâches", "todo rappel à faire", Act::Open(Panel::Todos)), ("Pense-bête", "notes idée écrire", Act::Open(Panel::Notes)), ("Ressources du PC", "processeur mémoire disque cpu ram gpu", Act::Open(Panel::Monitor)),
    ("Dupliquer ou étendre les écrans", "projeter télé second écran affichage win p principal", Act::Open(Panel::Show)),
    ("Couleur et thème d'AyBar", "sombre clair accent taille effets résumé matin", Act::Tab(0)), ("Cacher mes infos perso en direct", "obs stream live twitch privé", Act::Tab(0)), ("Tuiles de la barre", "widgets écran", Act::Tab(1)), ("Comportement de la barre", "démarrage mise à jour sauvegarde ville", Act::Tab(2)),
    ("Pastilles de Discord", "notifications messages", Act::Open(Panel::DiscordSet)), ("Où s'ouvrent les apps", "fenêtres place écran", Act::Open(Panel::Places)), ("Alléger ce PC", "démarrage lent jeu", Act::Open(Panel::Lighten)),
    ("Ménage", "ranger nettoyer corbeille", Act::Open(Panel::Tidy)), ("Luminosité des écrans", "cinéma", Act::Open(Panel::Screens)), ("Bluetooth", "casque manette", Act::Open(Panel::Bluetooth)),
    ("Calendriers", "icloud agenda google", Act::Open(Panel::Calendars)), ("Twitch", "direct live stream chaînes", Act::Open(Panel::Twitch)), ("Séries et animes", "épisode sortie", Act::Open(Panel::Series)), ("Mode soirée", "film notifications cinéma ne pas déranger", Act::Open(Panel::Evening)), ("Signaler un problème", "bug ça bug rapport aide erreur", Act::Open(Panel::Bug)), ("Pourquoi ça rame ?", "lent lag saccade ping chauffe", Act::Lag), ("Réunir ou alléger des PDF", "photo scan papiers étagère téléchargement compresser fusionner", Act::Open(Panel::Shelf)), ("Batterie de la manette", "souris casque bluetooth", Act::Open(Panel::Bluetooth)), ("Nouveau profil de barre", "mode étude travail jeu tuiles", Act::Open(Panel::Profiles)), ("Proposer une idée", "suggestion ajout amélioration avis demande", Act::Open(Panel::Idea)), ("Météo", "pluie vent température prévisions uv temps", Act::Open(Panel::Weather)), ("Clips OBS", "sauver relecture replay enregistrer", Act::Open(Panel::Obs)), ("Réglages par jeu", "arrêter de jouer heure son sortie", Act::Open(Panel::Games)), ("Bilan de la semaine", "temps écran wrapped", Act::Open(Panel::Week)), ("Presse-papiers", "copier coller historique", Act::Open(Panel::Clip)), ("Nouveautés d'AyBar", "version", Act::Open(Panel::News)),
];
fn todos_file() -> std::path::PathBuf { config::dir().join("taches.json") }

/// Tuile de la barre sous ce clic.
fn tile_of(act: &Act) -> Option<&'static str> {
    Some(match act {
        Act::Media(_) => "media", Act::TimerToggle => "timer", Act::Todo(_) => "todos", Act::Voice(_) => "discord", Act::ObsSave => "obs",
        Act::Open(p) => return crate::app::tile_of(p),
        _ => return None,
    })
}
impl Core {
    pub fn new(hub: HWND, try_only: bool) -> Result<Core> {
        let mut a = App::new(config::load());
        // AyBar 1 vient de laisser sa place : la barre et le démarrage suivent, puis l'accueil s'ouvre
        let has = |x: &str| std::env::args().any(|a| a == x);
        if has("--passage") {
            (a.cfg.replace, a.cfg.login, a.cfg.fresh) = (has("--remplacer"), has("--demarrage"), true);
            shell::set_login(a.cfg.login);
            config::later(&config::dir().join("reglages.json"), &a.cfg);
        }
        a.todos = config::recover(&todos_file()).unwrap_or_else(|| {
            crate::core::v1::stored("todos").map(|v| crate::core::v1::todos(&v)).unwrap_or_default().into_iter().enumerate().map(|(i, (text, due, min))| Todo { id: i as u64 + 1, text, due, min, done: false, rung: false, on: None, prio: 0, every: String::new() }).collect()
        });
        // textes épinglés d'AyBar 1
        if a.cfg.clips.is_none() {
            let l = if a.cfg.from_v1 { crate::core::v1::stored("snippets") } else { None };
            a.cfg.clips = Some(l.as_ref().and_then(|v| v.as_array()).into_iter().flatten().filter_map(|x| x.as_str().or(x["text"].as_str()).filter(|s| !s.trim().is_empty()).map(String::from)).collect());
        }
        a.postit.set(&config::recover::<String>(&more::postit_file()).unwrap_or_default());
        a.alarms = config::recover(&more::alarms_file()).unwrap_or_else(|| crate::core::v1::stored("reveils").map(|v| crate::core::alarm::from_v1(&v)).unwrap_or_default());
        a.speeds = config::read(&more::speeds_file()).or_else(|| crate::core::v1::stored("speedtests").and_then(|v| serde_json::from_value(v).ok())).unwrap_or_default();
        a.speeds.sort_by_key(|s| s.at);
        a.cfg.names = std::mem::take(&mut a.cfg.names).into_iter().map(|(k, n)| (apps::norm(&k), n)).collect();
        a.dark_win = shell::dark();
        a.now = shell::now();
        (a.month, a.day) = (a.now.day, a.now.day);
        a.v1 = shell::v1_running();
        a.installed = crate::sys::install::installed();
        a.wins = wins::list();
        a.active = wins::front();
        a.rebuild();
        let now = Instant::now();
        let mut c = Core {
            a, g: Gfx::new()?, bars: vec![], pop: None, parked: vec![], carry: None, stay: None, linger: false, keep: false, rolled: now, tip: None, work: start(hub.0 as isize), hub, t0: now, next: now, wins_at: None, screens_at: None, sig: String::new(), watch: Default::default(),
            edge: None, moved_at: now, hover: None, tip_out: None, press: None, press_y: 0., grab: None, text: None, brush: None, left: None, timer_end: None, ringing: now, ring_at: None, save_at: None, ai_at: now, wx_at: now, wall_at: now, wall_seen: None, update_at: now + Duration::from_secs(if std::env::var_os("AYBAR_MAJ").is_some() { 4 } else { 60 }), taskbar: None, try_only, files: vec![], quit: false, more: more::More::new(), desk: desk::Desk::new(), placing: vec![], extra: Default::default(), stage: Default::default(), fun: evening::Fun::new(), play: Default::default(), alert: alert::Alert::new(), hot: false, map: None, every_at: now + Duration::from_secs(if crate::sys::everything::service() { 5 } else { 45 }), every_once: false, settled: false,
        };
        if !todos_file().exists() { c.save(); }
        if !more::alarms_file().exists() { config::later(&more::alarms_file(), &c.a.alarms); }
        let _ = c.work.icons.send(None);
        // tout premier lancement, sans AyBar 1 : la barre se remplit toute seule
        if c.a.cfg.fresh && !c.a.cfg.from_v1 && c.a.cfg.pins.is_empty() { c.a.arranging = true; crate::sys::worker::arrange(&c.work); }
        crate::sys::worker::copies(c.a.now.day);
        crate::sys::worker::got(&c.work);
        c.taskbar();
        c.desk_start();
        c.solo_end();
        c.evening_end();
        c.space_end();
        c.rules_end();
        c.room_start();
        c.timer_back();
        c.place_keys();
        c.text_key();
        c.profile_start();
        c.rewatch();
        c.screens();
        c.display(crate::sys::display::Do::Read);
        c.stuck_back();
        Ok(c)
    }
    /// Cache ou rend la barre de Windows selon le réglage.
    fn taskbar(&mut self) {
        let want = self.a.cfg.replace && !self.try_only && !self.a.v1;
        if want && self.taskbar.is_none() {
            let s = self.a.cfg.taskbar.unwrap_or_else(shell::taskbar_state);
            self.a.cfg.taskbar = Some(s);
            self.save();
            shell::guard(s);
            shell::hide_taskbar();
            self.taskbar = Some(s);
            tray(&self.work);
            keys(&self.work);
        } else if !want { if let Some(s) = self.taskbar.take() { shell::show_taskbar(s); self.a.cfg.taskbar = None; self.save(); } }
        if !want { self.a.cfg.replace = self.a.cfg.replace && (self.a.v1 || self.try_only); }
    }
    fn screens(&mut self) {
        let l = screens(self.a.cfg.all_screens);
        // mêmes écrans : les barres sont gardées, avec leur place
        if l.len() == self.bars.len() && l.iter().zip(&self.bars).all(|(s, b)| (s.0, s.1, s.4) == (b.mon, b.screen, b.v.scale)) { self.refit(); return; }
        for b in &self.bars { if b.reserved > 0 { shell::release(b.v.h.0 as isize); } }
        self.bars.clear();
        self.tip = None;
        for (mon, screen, work, _, scale) in l {
            let Some(h) = create(w!("AyBar2"), WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST | WS_EX_ACCEPTFILES) else { continue };
            let mut b = Bar { v: View::new(h, scale), mon, screen, work, full: false, peek: false, hidden: false, away: false, reserved: 0, top: self.a.cfg.top, tries: 0, r: R::default() };
            if self.taskbar.is_some() && !self.a.cfg.autohide {
                let px = (bar::height(&self.a.cfg.size) + if self.a.cfg.stretch { 0. } else { bar::GAP }) * scale;
                shell::reserve(h.0 as isize, screen, self.a.cfg.top, px as i32);
                b.reserved = px as i32;
            }
            unsafe { let _ = ShowWindow(h, SW_SHOWNOACTIVATE); }
            self.bars.push(b);
        }
        self.stream_look();
        self.desk_screens();
        self.cover();
    }
    /// Réglage changé (taille, position, largeur) : chaque barre garde sa fenêtre, et ne redemande sa place que si elle change.
    fn refit(&mut self) {
        let keep = self.taskbar.is_some() && !self.a.cfg.autohide;
        let (h, top) = (bar::height(&self.a.cfg.size) + if self.a.cfg.stretch { 0. } else { bar::GAP }, self.a.cfg.top);
        for b in &mut self.bars {
            let px = if keep { (h * b.v.scale) as i32 } else { 0 };
            if px == 0 && b.reserved > 0 { shell::release(b.v.h.0 as isize); }
            if px > 0 && (px != b.reserved || top != b.top) { shell::reserve(b.v.h.0 as isize, b.screen, top, px); }
            (b.reserved, b.top, b.tries, b.v.c) = (px, top, 0, None);
            if let Some(w) = work_of(b.mon) { b.work = w; }
        }
        self.tip = None;
        self.desk_screens();
        self.cover();
        self.dirty();
    }
    /// Windows recalcule la place des fenêtres quand il range sa barre, et oublie parfois la nôtre : on la redemande.
    fn keep_room(&mut self) {
        let top = self.a.cfg.top;
        for b in self.bars.iter_mut().filter(|b| b.reserved > 0) {
            let Some(w) = work_of(b.mon) else { continue };
            let room = if top { w.top - b.screen.top } else { b.screen.bottom - w.bottom };
            if room >= b.reserved { b.tries = 0; continue; }
            // de plus en plus espacé : redemander chaque seconde peut empêcher Windows de finir
            b.tries = b.tries.saturating_add(1);
            if !b.tries.is_power_of_two() && b.tries % 30 != 0 { continue; }
            if b.tries <= 32 { crate::sys::log(&format!("place perdue sur l'écran {},{} : redemandée", b.screen.left, b.screen.top)); }
            shell::reserve(b.v.h.0 as isize, b.screen, top, b.reserved);
        }
    }
    /// Le panneau ouvert et ceux qui sont épinglés.
    fn panels(&mut self) -> impl Iterator<Item = &mut Pop> { self.pop.iter_mut().chain(self.parked.iter_mut()) }
    fn dirty(&mut self) { for b in &mut self.bars { b.v.dirty = true; } for p in self.panels() { p.v.dirty = true; } }
    fn cover(&mut self) {
        let in_pop = self.pop.is_some();
        let film = self.desk.beside();
        for b in &mut self.bars {
            let (max, full) = wins::cover(b.mon, &self.a.wins);
            let max = max && self.a.cfg.stretch;
            if max != b.full { b.full = max; b.v.dirty = true; }
            let hide = (full || film == Some(b.mon)) && !b.peek;
            if hide != b.hidden && !in_pop {
                b.hidden = hide;
                b.v.dirty = true;
                unsafe { let _ = ShowWindow(b.v.h, if hide { SW_HIDE } else { SW_SHOWNOACTIVATE }); }
            }
            if !b.hidden { wins::lift(b.v.h); }
        }
        self.rewatch();
    }
    /// Pendant un jeu en plein écran, la touche Windows reste à Windows.
    fn listen(&self) { crate::sys::keys::listen(self.taskbar.is_some() && self.a.cfg.winkey && !self.desk.in_front()); }
    fn win_key(&mut self, k: Key) {
        // l'écran où est la souris
        let mut m = POINT::default();
        unsafe { let _ = GetCursorPos(&mut m); }
        let i = self.bars.iter().position(|b| m.x >= b.screen.left && m.x < b.screen.right && m.y >= b.screen.top && m.y < b.screen.bottom).unwrap_or(0);
        let act = match k {
            Key::Show => { self.show_key(i); return; } Key::ShowGo => { self.show_go(); return; }
            Key::Start => Act::Open(Panel::Start), Key::Tray => Act::Open(Panel::System), Key::Clock => Act::Open(Panel::Agenda),
            Key::App(n, new) => match self.a.slots.get(n) {
                Some(Slot::App { key, .. }) => { let key = key.clone(); self.close(); if new { self.launch(&key) } else { self.app(&key) } return; }
                Some(Slot::Folder(f)) => Act::Open(Panel::Folder(f.id.clone())),
                None => return,
            },
        };
        let Act::Open(p) = &act else { return };
        if self.pop.as_ref().is_some_and(|q| q.p == *p && q.bar == i && !q.closing) { self.close(); return; }
        let Some(b) = self.bars.get_mut(i) else { return };
        (b.away, b.v.dirty) = (false, true);
        // tuile retirée de la barre : au début
        let x = b.v.hits.iter().find(|h| h.act == act).map_or(0., |h| h.r.cx());
        let x = b.screen.left + (x * b.v.scale) as i32;
        self.left = Some(Instant::now());
        self.open(p.clone(), x, i);
    }
    /// Barre cachée par un film ou un jeu : la souris immobile au bord de l'écran la fait revenir.
    fn peek(&mut self, now: Instant) {
        if !self.bars.iter().any(|b| b.hidden || b.peek) { self.edge = None; return; }
        let was = self.edge.unwrap_or((now, 0, 0, 0));
        if was.0 > now { return; }
        let mut m = POINT::default();
        unsafe { let _ = GetCursorPos(&mut m); }
        let still = if (m.x, m.y) == (was.1, was.2) { was.3 + 1 } else { 0 };
        self.edge = Some((now + Duration::from_millis(350), m.x, m.y, still));
        let (top, open) = (self.a.cfg.top, self.pop.is_some() || self.a.ring.is_some());
        let mut changed = false;
        for b in &mut self.bars {
            let s = b.screen;
            let from = if top { m.y - s.top } else { s.bottom - 1 - m.y };
            let on = m.x >= s.left && m.x < s.right && (0..s.bottom - s.top).contains(&from);
            let want = if b.peek { open || (on && from as f32 <= (bar::height(&self.a.cfg.size) + 24.) * b.v.scale) } else { b.hidden && (self.a.ring.is_some() || (on && from == 0 && still >= 2)) };
            if want != b.peek { b.peek = want; changed = true; }
        }
        if changed { self.cover(); }
    }
    fn rewatch(&mut self) {
        let on = |l: &[Panel]| self.pop.iter().filter(|p| !p.closing).chain(&self.parked).any(|p| l.contains(&p.p));
        let w = Watch { mix: on(&[Panel::Sound, Panel::Discord, Panel::Media]), net: on(&[Panel::System, Panel::Net]), procs: on(&[Panel::Monitor]), gpu: self.a.cfg.gpu(), clips: on(&[Panel::Clip]), calm: self.parked.is_empty() && !self.bars.is_empty() && self.bars.iter().all(|b| b.hidden), stream: self.a.cfg.stream };
        if w != self.watch { self.watch = w; let _ = self.work.ask.send(Ask::Watch(w)); }
    }
    fn save(&mut self) { self.save_at = Some(Instant::now() + Duration::from_millis(400)); }
    fn save_now(&mut self) { if self.save_at.take().is_some() { config::later(&config::dir().join("reglages.json"), &self.a.cfg); config::later(&todos_file(), &self.a.todos); } }

    /// Millisecondes avant la prochaine chose à faire.
    pub fn sleep(&self) -> u64 {
        let mut t = self.next;
        for x in [self.wins_at, self.screens_at, self.save_at, self.tip_out, self.ring_at, self.more_at(), self.placing.iter().map(|p| p.0).min(), self.edge.map(|e| e.0)].into_iter().flatten() { t = t.min(x); }
        if self.stay.is_some() { t = t.min(Instant::now() + Duration::from_millis(60)); }
        if let Some(h) = self.hover.as_ref().filter(|_| self.tip.is_none()) { t = t.min(h.at + Duration::from_millis(420)); }
        t.saturating_duration_since(Instant::now()).as_millis() as u64 + 1
    }
    pub fn tick(&mut self) {
        let now = Instant::now();
        self.a.clock = self.t0.elapsed().as_secs_f32();
        let due = |t: &mut Option<Instant>| if t.is_some_and(|x| x <= now) { *t = None; true } else { false };
        while let Ok(m) = self.work.rx.try_recv() { self.msg(m); }
        self.part();
        for p in self.a.want.take() { self.a.icons.insert(p.clone(), None); let _ = self.work.icons.send(Some(p)); }
        if due(&mut self.screens_at) {
            // Windows prévient aussi quand sa barre est rangée : le panneau ouvert reste si les écrans sont les mêmes
            let same = |c: &Self| c.bars.iter().map(|b| (b.screen, b.v.scale)).collect::<Vec<_>>();
            let was = same(self);
            self.screens();
            self.display(crate::sys::display::Do::Read);
            if same(self) != was { self.park(); self.pop = None; }
        }
        if due(&mut self.wins_at) {
            let l = wins::list();
            if l != self.a.wins { let was = std::mem::replace(&mut self.a.wins, l); self.a.rebuild(); self.dirty(); self.after_wins(); self.place_new(&was); self.space_step(now); }
            self.cover();
        }
        if self.save_at.is_some_and(|t| t <= now) { self.save_now(); }
        if due(&mut self.tip_out) { self.tip = None; self.hover = None; }
        if due(&mut self.ring_at) && self.a.ring.is_some() { crate::sys::chime::play(self.a.cfg.chime); self.ring_at = Some(now + Duration::from_secs(if self.ringing.elapsed().as_secs() < 600 { 5 } else { 120 })); }
        self.step(now);
        self.place_due(now);
        self.stay_step();
        self.save_note(now);
        self.show_tip(now);
        self.peek(now);
        if self.next <= now { self.second(now); }
    }
    fn second(&mut self, now: Instant) {
        self.next = now + Duration::from_millis(1000 - (unsafe { windows::Win32::System::SystemInformation::GetLocalTime() }.wMilliseconds as u64).min(990));
        let was = self.a.now;
        // la barre est dessinée : l'accueil s'ouvre au milieu
        if std::mem::take(&mut self.a.cfg.fresh) { if let Some(b) = self.bars.first() { let x = (b.screen.left + b.screen.right) / 2; self.open(Panel::Welcome, x, 0); } }
        if std::mem::take(&mut self.a.cfg.greet) {
            self.save();
            if let Some(b) = self.bars.first() { let x = (b.screen.left + b.screen.right) / 2; self.open(Panel::Welcome, x, 0); self.a.tour = true; }
            self.a.notice = Some(("AyBar est installé".into(), "Il se lance avec Windows".into(), self.a.clock + 15.));
        }
        self.desk_second(now);
        self.a.now = shell::now();
        if was.day != self.a.now.day { crate::sys::worker::copies(self.a.now.day); }
        if was.day != self.a.now.day && self.a.day == was.day { self.a.day = self.a.now.day; self.a.month = self.a.now.day; }
        if let Some(e) = self.timer_end {
            let l = if self.a.timer.up { now.saturating_duration_since(e) } else { e.saturating_duration_since(now) }.as_secs_f32();
            self.a.timer.left = l;
            if l <= 0. && self.a.timer.focus > 0 { self.next_focus(); }
            else if l <= 0. && !self.a.timer.up { self.timer_end = None; self.a.timer = Default::default(); self.a.cfg.run = None; self.save(); self.ring("Minuteur terminé".into()); }
        }
        if [self.a.dc_vol.1, self.a.voice_turn.1].iter().any(|t| *t > 0. && *t <= self.a.clock) { (self.a.dc_vol.1, self.a.voice_turn.1) = (-1., -1.); self.dirty(); }
        // la souris ne bouge plus : ce qui attendait peut se montrer
        if self.a.still.is_some() && self.moved_at.elapsed() > Duration::from_millis(1500) { self.a.still = None; self.dirty(); }
        // jamais sous la souris : la barre se resserre, et le bouton visé file à côté
        if self.a.notice.as_ref().is_some_and(|n| n.2 <= self.a.clock) && self.bars.iter().all(|b| b.v.mouse.is_none()) { self.a.notice = None; }
        let n = self.a.now;
        if let Some(t) = self.a.todos.iter_mut().find(|t| !t.done && !t.rung && t.due == Some(n.day) && t.min.is_some_and(|m| m <= n.min && n.min < m + 5)) { t.rung = true; let s = t.text.clone(); self.ring(s); self.save(); }
        if let Some(m) = &mut self.a.media { if m.playing && m.dur > 0. { m.pos = (m.pos + 1.).min(m.dur); } }
        self.reminders();
        self.alarms(now);
        self.faces();
        self.upkeep(now);
        self.keep_everything(now);
        self.offer_glow();
        self.space_step(now);
        self.recap_step(now);
        self.alert_second(now);
        self.morning();
        self.tidy_alone();
        if self.parked.is_empty() && self.bars.iter().all(|b| b.hidden) { self.cover(); return; }
        for b in self.bars.iter().filter(|b| !b.hidden) { wins::lift(b.v.h); }
        if self.taskbar.is_some() { shell::hide_again(); self.keep_room(); }
        if self.ai_at <= now { self.ai_at = now + Duration::from_secs(300); let _ = self.work.slow.send(Slow::Ai(self.a.cfg.claude.clone())); }
        if self.wx_at <= now { self.wx_at = now + Duration::from_secs(if self.a.cfg.rain { 600 } else { 1200 }); let _ = self.work.slow.send(Slow::Weather(self.a.cfg.city.clone(), self.a.cfg.city.as_ref().map(|c| c.name.clone()).unwrap_or_default())); }
        if self.wall_at <= now && self.a.cfg.accent == "fond" {
            self.wall_at = now + Duration::from_secs(30);
            let t = std::fs::metadata(crate::sys::wall::file()).and_then(|m| m.modified()).ok();
            if t.is_some() && t != self.wall_seen { self.wall_seen = t; let _ = self.work.slow.send(Slow::Wall); }
        }
        if self.a.recents.is_empty() && self.a.clock as u32 % 60 == 20 { recents(&self.work); }
        self.more_second(now);
        let c = self.a.clock;
        let wins = &self.a.wins;
        self.a.hop.retain(|k, (at, n)| c - *at < 5. && wins.iter().filter(|w| w.key == *k).count() <= *n);
        if self.a.cfg.autohide {
            let hide = self.pop.is_none() && self.left.is_none_or(|t| t.elapsed() > Duration::from_millis(500));
            for b in &mut self.bars { let on = hide && b.v.mouse.is_none(); if on != b.away { b.away = on; b.v.dirty = true; } }
        } else { for b in &mut self.bars { if b.away { b.away = false; b.v.dirty = true; } } }
        // la barre n'est redessinée que si quelque chose de visible a changé
        let a = &self.a;
        let pc = |v: f32| (v * 50.) as i32;
        let s = format!("{}|{}|{}|{}|{:?}|{:?}|{}|{:?}|{:?}|{:?}|{}", if a.cfg.seconds { format!("{}{}", a.now.hm(), a.now.sec) } else { a.now.hm() }, pc(a.stats.cpu), pc(a.stats.ram), pc(a.audio.vol) + if a.cfg.gpu() { a.stats.gpu.as_ref().map_or(0, |g| 1000 * (1 + pc(g.load))) } else { 0 } + 100_000 * a.stats.disks.len() as i32, (a.banner().map(|b| (b, a.clock < a.vol_until)), a.clock < a.media_vol.1), a.battery, a.timer.shown(), a.media.as_ref().map(|m| (m.title.clone(), m.playing, if m.dur > 0. { (m.pos / m.dur * 100.) as i32 } else { 0 })), a.soon().map(|n| n.1), a.ring, a.net.on) + &a.foot.iter().filter_map(|f| f.main(a.unix)).map(|m| format!("{:?}{}{}", m.score, m.clock, (m.start - a.unix) / 60)).collect::<String>() + &self.transit_sig() + &format!("{:?}{:?}", a.countdown(), a.arrived());
        if s != self.sig { self.sig = s; for b in &mut self.bars { b.v.dirty = true; } }
        for p in self.panels() { if matches!(p.p, Panel::Media | Panel::Timer | Panel::Monitor | Panel::System | Panel::Net | Panel::Time | Panel::Transit) { p.v.dirty = true; } }
    }
    fn ring(&mut self, s: String) { self.bell(crate::core::alarm::Bell { text: s, topic: String::new(), wake: None }); }

    fn msg(&mut self, m: Msg) {
        let a = &mut self.a;
        let img = |x: Option<(u32, u32, Vec<u8>)>| x.map(|(w, h, p)| Img::new(w, h, p));
        match m {
            Msg::Recents(l) => a.recents = l,
            Msg::Displays(l, ok) => self.displayed(l, ok),
            Msg::Speed(e) => self.speed(e),
            Msg::Chat(e) => self.chat(e),
            Msg::Login(ok) => self.logged(ok),
            Msg::Backup(e) => self.backup(e),
            Msg::Update(r) => self.updated(r),
            Msg::Everything(r) => { self.got_everything(r); return; }
            Msg::Unread(h, n) => self.unread(h, n),
            Msg::Senders(l) => if a.unread().is_some_and(|n| n > 0) { a.senders = l; },
            Msg::Solo(r) => self.solo(r),
            Msg::MediaVol(v, d) => {
                // lecteur absent du mélangeur : le volume général
                let v = v.unwrap_or_else(|| { let n = (a.audio.vol + d).clamp(0., 1.); a.audio.vol = n; let _ = self.work.ask.send(Ask::Volume(false, n)); n });
                a.media_vol = (v, a.clock + 2.);
                if d > 0. { a.media_cut = false; }
            }
            Msg::DiscordVol(v) => if let Some(v) = v { a.dc_vol = (v, a.clock + 2.); },
            Msg::MediaMuted(on) => match on { Some(on) => a.media_cut = on, None => { let on = !a.audio.mute; a.audio.mute = on; let _ = self.work.ask.send(Ask::Mute(false)); } },
            Msg::Light(s) => a.light = Some(s),
            Msg::Tidy(s, said) => self.tidied(s, said),
            Msg::Big(l) => a.big = Some(l),
            Msg::Sort(p) => a.sort = p,
            Msg::Binned(p, ok) => self.binned(p, ok),
            Msg::Read(r) => self.got_text(r),
            Msg::Game(h) => self.gaming(h),
            Msg::Bt(l) => { (a.bts, a.bt_busy) = (Some(l), None); }
            Msg::Ear(e) => { let on = a.media.as_ref().is_some_and(|m| m.playing); if self.more.ears.step(e, on).is_some() { self.act(Act::Media(0), 0, 0); } else { return; } }
            Msg::Key(k) => self.win_key(k),
            Msg::Icon(p, i) => { a.icons.insert(p, img(i)); }
            Msg::Arranged(pins, has) => {
                a.arranging = false;
                if let Some(u) = &mut a.undo { u.until = a.clock + 20.; }
                if pins.is_empty() { return; }
                a.cfg.pins = pins;
                // barre refaite à la demande : les tuiles choisies à l'accueil restent
                use crate::core::setup::{group, tiles, want, ASKED};
                let keep: Vec<&str> = ASKED.into_iter().filter(|t| a.undo.is_some() && a.cfg.uses(t)).collect();
                let off: Vec<&str> = ["jeux", "travail"].into_iter().filter(|g| a.undo.is_some() && !group(g).iter().any(|t| a.cfg.uses(t))).collect();
                tiles(&mut a.cfg, has, &keep);
                for t in off.into_iter().flat_map(group) { want(&mut a.cfg, t, false, has.screens > 1); }
                self.pins_changed();
                return;
            }
            Msg::Index(l) => { a.index = l; a.rebuild(); }
            Msg::Audio(x) => { if !a.audio.name.is_empty() && a.audio.name == x.name && (a.audio.vol != x.vol || a.audio.mute != x.mute) { a.vol_until = a.clock + 2.2; self.next = self.next.min(Instant::now() + Duration::from_millis(5)); }
                if self.grab.is_none() { a.audio = x; } }
            Msg::Media(x) => if !matches!(self.grab, Some((Sl::Seek, _))) { if x.as_ref().map(|m| &m.app) != a.media.as_ref().map(|m| &m.app) { a.media_cut = false; }
                // la position avance toute seule : la barre se redessine quand son trait bouge vraiment (`sig`)
                let same = match (&a.media, &x) { (Some(o), Some(n)) => Media { pos: n.pos, ..o.clone() } == *n, _ => false };
                a.media = x;
                if same { for p in self.panels().filter(|p| p.p == Panel::Media) { p.v.dirty = true; } return; } },
            Msg::Art(x) => { a.tint = x.as_ref().and_then(|x| crate::sys::wall::dominant(&x.2)); a.art = img(x); }
            // le débit ne se voit que dans un panneau, relu chaque seconde
            Msg::Net(x) => { let same = Net { down: x.down, up: x.up, ..a.net.clone() } == x; a.net = x; if same { return; } }
            Msg::Cpu(x) => { a.stats.cpu = x; let h = &mut a.stats.cpu_hist; h.push(x); if h.len() > 90 { h.remove(0); } return; }
            Msg::Ram(u, t) => { (a.stats.ram_used, a.stats.ram_total, a.stats.ram) = (u, t, (u / t.max(1.)) as f32); let r = a.stats.ram; let h = &mut a.stats.ram_hist; h.push(r); if h.len() > 90 { h.remove(0); } return; }
            Msg::Disks(x) => { a.stats.disks = x; return; }
            Msg::Gpu(g) => { a.stats.gpu = Some(g); return; }
            Msg::Lights(l) => { for s in &mut a.screens { if let Some(x) = l.iter().find(|x| x.0 == s.mon) { s.light = Some(x.1); } } }
            Msg::Pods(p) => { if p.is_some() { a.pods = p; } }
            Msg::Procs(x) => a.stats.procs = x,
            Msg::Battery(x) => a.battery = x,
            Msg::City(c) => { a.cfg.city = Some(c); self.save(); }
            Msg::Weather(w) => { a.weather = Some(w); self.rain(); }
            Msg::Ai(l) => { a.accounts = l; self.limits(); }
            Msg::Playlist(p) => { a.cfg.playlists.retain(|x| x.uri != p.uri); a.cfg.playlists.push(p); self.save(); }
            Msg::Wall(c) => a.wall = c,
            Msg::Clips(l) => a.clips = l.map(|l| l.into_iter().map(|(_, r)| match r { Raw::Text(s) => Clip::Text(s), Raw::Image(w, h, p) => Clip::Image(Img::new(w, h, p)) }).collect()),
            Msg::Tray(l) => { a.tray = l.into_iter().filter_map(|(k, t, p)| Some((k, t, img(p)?))).collect(); for p in self.panels().filter(|p| p.p == Panel::System) { p.v.dirty = true; } return; }
            Msg::Badge(h, p) => { match img(p).filter(|_| !wins::profile(h)) { Some(i) => { a.badges.insert(h, i); } None => { a.badges.remove(&h); } } }
            Msg::Lueur(l) => { let v = a.lueur.bright; let held = matches!(self.grab, Some((Sl::Glow, _))); if a.lueur == l { return; } a.lueur = l; if held { a.lueur.bright = v; } self.glow_first(); }
            Msg::GlowSeen(b, r) => self.glow_seen(b, r),
            Msg::GlowGot(r) => self.glow_got(r),
            Msg::Cal(s) => { if s.error.is_empty() && a.cal.user != s.user { a.user.clear(); } a.pass.clear(); a.cal_busy = false; a.cal = s; self.cal_back(); self.recount(); }
            Msg::Voice(s) => {
                // quelqu'un parle : seul le panneau le montre, la barre n'est pas redessinée
                let same = a.voice.status == s.status && a.voice.channel == s.channel && a.voice.mute == s.mute && a.voice.deaf == s.deaf && a.voice.members.len() == s.members.len() && a.voice.there == s.there && a.voice.inbox == s.inbox && a.voice.asking == s.asking && a.voice.notes == s.notes;
                a.voice = s;
                if !same { self.room_seen(); }
                if same { for p in self.panels().filter(|p| matches!(p.p, Panel::Discord | Panel::Voice)) { p.v.dirty = true; } return; }
            }
            Msg::Notes(m) => self.noted(m),
            Msg::Foot(l) => self.foot(l),
            Msg::Transit(o) => self.transit(o),
            Msg::Lag(s, played) => self.lagged(s, played),
            Msg::Cells(l) => self.powered(l),
            Msg::Got(f) => self.arrived(f),
            Msg::Papers(join, l, r) => self.papers(join, l, r),
            Msg::Fault(f) => self.fault(f),
            Msg::Twitch(s) => self.twitch(s),
            Msg::Streaming(on) => self.streaming(on),
            Msg::Series(l) => self.series_got(l),
            Msg::SeriesFound(q, l) => { if q == a.serie.text.trim() { a.series = Some(l); a.serie_busy = false; } }
            Msg::Obs(s) => self.obs_got(s),
            Msg::ObsSaved(p) => self.obs_saved(p),
            Msg::Followed(s, l) => self.series_followed(s, l),
            Msg::Trending(l) => a.trending = l,
            Msg::Hushed(p) => self.hushed(p),
            Msg::Launched(p, r) => self.launched(p, r),
            Msg::Crest(id, p) => { if let Some(i) = img(p) { a.crests.insert(id, i); } }
            Msg::Teams(q, l) => { if q == a.team.text.trim() { a.teams = Some(l.unwrap_or_default()); } }
            Msg::Files(q, l, wait) => {
                if q != a.search.text.trim() { return; }
                (a.no_everything, a.indexing) = (l.is_none(), wait);
                self.files = l.unwrap_or_default().into_iter().map(|f| Found::File { name: f.name, dir: f.dir, folder: f.folder }).collect();
                self.find(false);
            }
        }
        self.dirty();
    }
    /// Fenêtres à montrer au survol d'une app ou d'un dossier de la barre, autant que l'écran en contient.
    fn seen_from(&self, act: &Act, bar: usize) -> Vec<isize> {
        let ks = match act {
            Act::App(k) => vec![k.clone()],
            Act::Open(Panel::Folder(id)) => self.a.slots.iter().find_map(|s| match s { Slot::Folder(f) if f.id == *id => Some(App::keys_in(f)), _ => None }).unwrap_or_default(),
            _ => return vec![],
        };
        let b = &self.bars[bar.min(self.bars.len() - 1)];
        let room = ((b.screen.right - b.screen.left) as f32 / b.v.scale - 26.) / (THUMB.0 + 10.);
        ks.iter().flat_map(|k| self.a.wins_of(k)).map(|w| w.hwnd).take((room as usize).clamp(1, 7)).collect()
    }
    fn after_wins(&mut self) {
        // app survolée : l'aperçu suit ses fenêtres (lancée, fermée)
        let Some(h) = self.hover.as_ref().filter(|h| h.y.is_none() && matches!(h.act, Act::App(_) | Act::Open(Panel::Folder(_)))) else { return };
        let l = self.seen_from(&h.act, h.bar);
        if self.tip.as_ref().is_some_and(|t| l != t.thumbs) { self.tip = None; }
    }

    // ---------- événements ----------
    fn view(&mut self, h: isize) -> Option<&mut View> {
        if let Some(p) = self.pop.iter_mut().chain(self.parked.iter_mut()).find(|p| p.v.h.0 as isize == h) { return Some(&mut p.v); }
        if let Some(t) = &mut self.tip { if t.v.h.0 as isize == h { return Some(&mut t.v); } }
        self.bars.iter_mut().map(|b| &mut b.v).find(|v| v.h.0 as isize == h)
    }
    /// Faux : AyBar doit se fermer.
    pub fn event(&mut self, e: Ev) -> bool {
        let soon = |ms| Some(Instant::now() + Duration::from_millis(ms));
        match e {
            Ev::End => return false,
            Ev::Wins => { if self.wins_at.is_none() { self.wins_at = soon(70); } }
            Ev::Front => {
                let f = wins::front();
                if self.a.wins.iter().any(|w| w.hwnd == f) { self.a.recent.retain(|h| *h != f); self.a.recent.push(f); }
                self.a.active = f;
                self.discord_seen();
                let k = self.a.wins.iter().find(|w| w.hwnd == f).map(|w| w.key.clone());
                self.a.flash.retain(|x| Some(x) != k.as_ref());
                self.dirty();
                self.wins_at = soon(30);
            }
            Ev::Flash(h) => { if let Some(k) = self.a.wins.iter().find(|w| w.hwnd == h && w.hwnd != self.a.active).map(|w| w.key.clone()) { if !self.a.flash.contains(&k) { self.a.flash.push(k); self.dirty(); } } }
            Ev::Screens | Ev::Wake => self.screens_at = soon(700),
            Ev::Theme => { let d = shell::dark(); if d != self.a.dark_win { self.a.dark_win = d; self.dirty(); } self.wall_at = Instant::now(); }
            // le fichier a été rouvert : il est déjà là
            Ev::Again => if let Some(b) = self.bars.first() { let x = (b.screen.left + b.screen.right) / 2; self.open(if self.a.installed { Panel::Settings } else { Panel::Welcome }, x, 0); },
            Ev::TaskbarBack => { if self.taskbar.is_some() { shell::hide_taskbar(); self.screens_at = soon(1500); } }
            Ev::TaskbarShown => { if self.taskbar.is_some() { shell::hide_again(); } }
            Ev::Veil(h) => self.unveil(h),
            Ev::Work => {}
            Ev::Blur(h) if self.linger && self.pop.as_ref().is_some_and(|p| !p.stuck && p.v.h.0 as isize == h) => {}
            Ev::Blur(h) if self.stay.is_some() && self.pop.as_ref().is_some_and(|p| p.v.h.0 as isize == h) => {}
            Ev::Blur(h) if self.pop.as_ref().is_some_and(|p| p.stuck && p.v.h.0 as isize == h) => self.park(),
            Ev::Blur(h) => { if self.pop.as_ref().is_some_and(|p| p.p != Panel::Welcome && p.v.h.0 as isize == h && p.since.elapsed() > Duration::from_millis(120)) { self.close(); } }
            Ev::Move(h, x, y) => self.moved(h, x, y),
            Ev::Leave(h) => {
                self.left_open(h);
                if let Some(v) = self.view(h) { v.mouse = None; v.dirty = true; }
                self.left = Some(Instant::now());
                // Windows le dit parfois à tort, quand sa barre passe un instant : la souris est toujours là
                let mut m = POINT::default();
                unsafe { let _ = GetCursorPos(&mut m); }
                let on = self.bars.iter().any(|b| b.v.h.0 as isize == h && b.r.has(((m.x - b.screen.left) as f32 / b.v.scale, (m.y - if b.top { b.screen.top } else { b.screen.bottom - (bar::window_h(&self.a.cfg.size) * b.v.scale) as i32 }) as f32 / b.v.scale)));
                if !on { self.a.still = None; }
                // la souris est déjà sur l'autre (barre ou panneau) : sa bulle reste
                let bar = self.bars.iter().any(|b| b.v.h.0 as isize == h);
                if self.hover.as_ref().is_some_and(|x| x.y.is_some() == bar) { return true; }
                self.tip_out = soon(180);
                if self.tip.is_none() { self.hover = None; }
            }
            Ev::Down(h) => {
                self.unpark(h);
                let Some(v) = self.view(h) else { return true };
                v.down = true;
                v.dirty = true;
                let Some(m) = v.mouse else { return true };
                let Some((act, r)) = v.at(m).map(|x| (x.act.clone(), x.r)) else { return true };
                self.press = Some((h, act.clone(), m.0));
                self.press_y = m.1;
                self.lift(h, &act, m);
                if act == Act::Carry { self.carry_from(); return true; }
                if act == Act::PlaceMap { self.map_down(m, r); return true; }
                if let Act::TileRow(i) = act { self.a.tile_drag = Some(i); }
                if let Act::TwitchRow(i) = act { self.a.channel_drag = self.a.cfg.top_channels().get(i).cloned(); self.dirty(); return true; }
                if let Act::Focus(f @ (Field::Note | Field::Postit | Field::Idea)) = act { self.a.focus = Some(f); self.note_point(r, m, unsafe { GetKeyState(VK_SHIFT.0 as i32) } < 0); self.text = Some(r); return true; }
                if act == Act::Canvas { self.a.focus = None; self.pen_down(r, m); return true; }
                if let Act::Slide(s) = act { self.grab = Some((s, r)); self.slide(m.0); }
                if self.bars.iter().any(|b| b.v.h.0 as isize == h) { self.tip = None; }
                if self.pop.as_ref().is_some_and(|p| p.v.h.0 as isize == h) { (self.tip, self.hover) = (None, None); }
            }
            Ev::Up(h, b, x, y) => self.up(h, b, x, y),
            Ev::Hot(i) => self.place_key(i),
            Ev::Wheel(h, d) => self.wheel(h, d),
            Ev::Char(c) => self.char(c),
            Ev::Key(k, ctrl, shift) => self.key(k, ctrl, shift),
            Ev::Drop(h, x, l) => self.drop_files(h, x, l),
        }
        !self.quit
    }
    fn moved(&mut self, h: isize, x: f32, y: f32) {
        let Some(v) = self.view(h) else { return };
        let p = (x / v.scale, y / v.scale);
        v.mouse = Some(p);
        v.dirty = true;
        let hit = v.at(p).map(|x| (x.act.clone(), x.tip.clone(), x.r));
        let down = v.down;
        if self.carry.is_some() { self.carry_on(); return; }
        if self.grab.is_some() { self.slide(p.0); return; }
        if let Some(r) = self.text { self.note_point(r, p, true); return; }
        if self.brush.is_some() { self.pen_go(p); return; }
        if down && self.a.lift.is_some() { self.lifting(p); return; }
        if down && self.map.is_some() { self.map_move(p); return; }
        if down && self.a.channel_drag.is_some() { if let Some((Act::TwitchRow(i), ..)) = hit { self.channel_to(i); } return; }
        if down && self.a.tile_drag.is_some() { self.tile_drag(p); return; }
        if let Some((_, act @ (Act::ShelfItem(_) | Act::GotItem(_) | Act::ShelfAll), x)) = self.press.clone().filter(|_| down) { if (p.0 - x).abs() + (p.1 - self.press_y).abs() > 8. { self.shelf_out(h, &act); } return; }
        let Some(i) = self.bars.iter().position(|b| b.v.h.0 as isize == h) else {
            if self.pop.as_ref().is_some_and(|p| p.v.h.0 as isize == h && !p.closing) { self.panel_hover(h, hit.filter(|_| !down)); } else { self.tip_out = None; }
            return;
        };
        if self.a.still.is_none() { self.a.still = Some(self.a.banner()); }
        self.moved_at = Instant::now();
        if self.bars[i].away { self.bars[i].away = false; }
        if down {
            if let Some((_, act, x0)) = &self.press {
                let id = match act { Act::App(k) => k.clone(), Act::Open(Panel::Folder(f)) => f.clone(), _ => return };
                if self.a.drag.is_some() || (p.0 - x0).abs() > 6. { self.over(i, &id, p); self.a.drag = Some((id, p.0)); self.hover = None; }
            }
            return;
        }
        let b = &self.bars[i];
        match hit {
            Some((act, tip, r)) if !tip.is_empty() => {
                self.tip_out = None;
                if self.hover.as_ref().is_none_or(|h| h.act != act || h.bar != i) {
                    let open = self.tip.is_some();
                    self.hover = Some(Hover { bar: i, act, tip, x: b.screen.left + (r.cx() * b.v.scale) as i32, y: None, at: Instant::now() - Duration::from_millis(if open { 400 } else { 0 }) });
                    self.tip = None;
                }
            }
            _ => { self.hover = None; if self.tip.is_some() { self.tip_out = Some(Instant::now() + Duration::from_millis(180)); } }
        }
    }
    /// Bouton survolé dans un panneau : dit ce qu'il fait.
    fn panel_hover(&mut self, h: isize, hit: Option<(Act, String, R)>) {
        let Some((act, tip, b)) = hit.filter(|x| !x.1.is_empty()) else { self.hover = None; if self.tip.is_some() { self.tip_out = Some(Instant::now() + Duration::from_millis(120)); } return };
        self.tip_out = None;
        if self.hover.as_ref().is_some_and(|x| x.act == act && x.tip == tip) { return; }
        let Some(p) = &self.pop else { return };
        let (s, bar, open) = (p.v.scale, p.bar, self.tip.is_some());
        let mut w = RECT::default();
        unsafe { let _ = GetWindowRect(HWND(h as _), &mut w); }
        self.hover = Some(Hover { bar, act, tip, x: w.left + (b.cx() * s) as i32, y: Some((w.top + (b.y * s) as i32, w.top + (b.bottom() * s) as i32)), at: Instant::now() - Duration::from_millis(if open { 380 } else { 0 }) });
        self.tip = None;
    }
    fn show_tip(&mut self, now: Instant) {
        if self.tip.is_some() || self.a.drag.is_some() || self.a.lift.as_ref().is_some_and(|l| l.on) { return; }
        // un panneau est ouvert : seulement pour ses boutons
        if self.pop.is_some() && self.hover.as_ref().is_none_or(|h| h.y.is_none()) { self.hover = None; return; }
        let Some(h) = self.hover.as_ref().filter(|h| h.at + Duration::from_millis(420) <= now) else { return };
        let th = if h.y.is_none() { self.seen_from(&h.act, h.bar) } else { vec![] };
        let (cl, ex) = if th.is_empty() { (w!("AyBar2"), WS_EX_LAYERED | WS_EX_TRANSPARENT) } else { (w!("AyBar2Apercu"), WINDOW_EX_STYLE(0)) };
        let Some(w) = create(cl, ex | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST) else { return };
        if !th.is_empty() { unsafe { use windows::Win32::Graphics::Dwm::*; let r = DWMWCP_ROUND; let _ = DwmSetWindowAttribute(w, DWMWA_WINDOW_CORNER_PREFERENCE, &r as *const _ as _, 4); } }
        let mut t = Tip { v: View::new(w, self.bars[h.bar].v.scale), text: h.tip.clone(), thumbs: th, x: h.x, y: h.y, bar: h.bar };
        thumbs(&mut t);
        self.tip = Some(t);
    }
    fn up(&mut self, h: isize, b: u8, x: f32, y: f32) {
        self.unpark(h);
        self.a.still = None;
        let Some(v) = self.view(h) else { return };
        let p = (x / v.scale, y / v.scale);
        (v.down, v.dirty) = (false, true);
        let hit = v.at(p).map(|x| x.act.clone());
        let press = self.press.take();
        if self.carry.take().is_some() { self.stuck_save(); return; }
        if self.text.take().is_some() { return; }
        if self.brush.take().is_some() { self.pen_up(); return; }
        if self.landed() { return; }
        if self.a.channel_drag.is_some() {
            // PC occupé : le dernier mouvement n'est pas toujours arrivé, l'endroit où on lâche compte aussi
            if let Some(Act::TwitchRow(i)) = hit { self.channel_to(i); }
            self.a.channel_drag = None;
            self.save();
            self.dirty();
            return;
        }
        if self.a.tile_drag.take().is_some() { return; }
        if self.map_up() { return; }
        if let Some((s, _)) = self.grab.take() {
            if let (Sl::Seek, Some(m)) = (s, &self.a.media) { let _ = self.work.ask.send(Ask::Seek(m.pos)); } else { self.save(); }
            match s { Sl::Chime => crate::sys::chime::play(self.a.cfg.chime), Sl::Dawn => self.save_alarms(), _ => {} }
            return;
        }
        if let Some((id, _)) = self.a.drag.take() { let on = self.a.drag_on.take().filter(|d| self.a.clock - d.1 >= DWELL).map(|d| d.0); self.dropped(h, &id, p, on); return; }
        let Some(act) = hit else { return };
        let on = self.bars.iter().position(|b| b.v.h.0 as isize == h);
        let sx = on.map(|i| self.bars[i].screen.left + x as i32).or(self.pop.as_ref().map(|p| p.x)).unwrap_or(0);
        let bar = on.or(self.pop.as_ref().map(|p| p.bar)).or(self.tip.as_ref().map(|t| t.bar)).unwrap_or(0);
        match b {
            1 if matches!(act, Act::Tray(_)) => { if let Act::Tray(k) = act { self.tray_menu(&k); } }
            1 => { recents(&self.work); if let Some(m) = self.menu(&act, on) { self.open(Panel::Menu(m), sx, bar); } }
            2 => match act { Act::Open(Panel::Sound) => self.act(Act::Mute, sx, bar), Act::Open(Panel::Discord) => self.act(Act::Solo, sx, bar), Act::App(k) => self.launch(&k), Act::Window(w) => wins::close(w), Act::Tray(k) => { let _ = crate::sys::tray::click(&k, crate::sys::tray::Button::Middle); }
                Act::Open(Panel::Media) | Act::Media(_) if on.is_some() => match &self.a.media { Some(m) => { let _ = self.work.ask.send(Ask::MediaMute(m.app.clone())); } None => self.act(Act::Mute, sx, bar) },
                act if on.is_none() => self.open_more(act, sx, bar), _ => {} },
            _ => {
                if press.is_none_or(|q| q.0 != h || q.1 != act) { return; }
                if let Some(t) = tile_of(&act).filter(|_| on.is_some()) { self.a.cfg.used.insert(t.into(), crate::sys::ai::unix()); self.save(); }
                // panneau d'une tuile : centré sur elle ; un second clic le ferme, sur le même écran
                if let (Act::Open(p), Some(i)) = (&act, on) {
                    if self.pop.as_ref().is_some_and(|q| q.p == *p && q.bar == i && !q.closing) { self.close(); return; }
                    let c = self.bars[i].v.at(self.bars[i].v.mouse.unwrap_or_default()).map(|h| h.r.cx()).unwrap_or(0.);
                    let cx = self.bars[i].screen.left + (c * self.bars[i].v.scale) as i32;
                    self.open(p.clone(), cx, i);
                    // rien ne glisse sous la souris juste après : un second clic au même endroit referme
                    self.a.still = Some(self.a.banner());
                    self.moved_at = Instant::now() + Duration::from_millis(2500);
                    return;
                }
                // app d'un dossier déjà ouverte : sa fenêtre, comme depuis la barre ; Maj en ouvre une nouvelle
                if let (Act::Run(p), Some(Pop { p: Panel::Folder(_), .. })) = (&act, &self.pop) {
                    let k = apps::key_of(p);
                    if !self.a.wins_of(&k).is_empty() && unsafe { GetKeyState(VK_SHIFT.0 as i32) } >= 0 { self.close(); self.app(&k); return; }
                }
                self.act(act, sx, bar);
            }
        }
    }
    fn wheel(&mut self, h: isize, d: f32) {
        if self.hover.as_ref().is_some_and(|h| h.y.is_some()) { (self.tip, self.hover) = (None, None); }
        // une liste qu'on fait défiler ne change pas un volume au passage
        let rolling = self.rolled.elapsed() < Duration::from_millis(350);
        let Some(v) = self.view(h) else { return };
        let Some(m) = v.mouse else { return };
        let on = v.hits.iter().rev().find_map(|x| match x.act { Act::Slide(s) if x.r.pad(-4., -6.).has(m) => Some(s), _ => None }).filter(|_| !rolling);
        let list = v.hits.iter().rev().find_map(|x| match x.act { Act::Scroll(id) if x.r.has(m) => Some(id), _ => None }).filter(|id| v.m.scroll.get(id).is_some_and(|s| s.1 > 1.));
        // rien à faire défiler : toute la ligne règle son curseur, pas seulement le trait
        let row = v.hits.iter().rev().find_map(|x| match x.act { Act::Slide(s) if x.r.pad(0., -14.).has((x.r.cx(), m.1)) => Some(s), _ => None });
        if on.is_none() { if let Some(id) = list {
            let s = v.m.scroll.entry(id).or_default();
            s.0 = (s.0 - d * 96.).clamp(0., s.1);
            v.dirty = true;
            self.rolled = Instant::now();
            return;
        } }
        let under = v.at(m).map(|x| x.act.clone());
        let mini = self.pop.iter().chain(&self.parked).any(|p| p.v.h.0 as isize == h && p.p == Panel::Voice).then(|| ((m.0 - M - 14.) / crate::panels::FACE_STEP).floor() as usize);
        match under {
            Some(Act::Open(Panel::Media) | Act::Media(_)) if self.a.media.is_some() => { let p = self.a.media.as_ref().map(|m| m.app.clone()).unwrap_or_default(); let _ = self.work.ask.send(Ask::MediaTurn(p, d.signum() * 0.04)); }
            Some(Act::Dial(k)) => self.turn(k, d.signum() as i32),
            Some(Act::Open(Panel::Sound | Panel::System)) => self.notch(Sl::Volume, d.signum()),
            Some(Act::Open(Panel::Discord)) if self.bars.iter().any(|b| b.v.h.0 as isize == h) => { let _ = self.work.ask.send(Ask::DiscordTurn(d.signum() * 0.04)); }
            Some(Act::App(k)) => { let l: Vec<isize> = self.a.wins_of(&k).iter().map(|w| w.hwnd).collect(); if l.len() > 1 { let i = l.iter().position(|w| *w == self.a.active).unwrap_or(0) as i32; wins::show(l[(i - d.signum() as i32).rem_euclid(l.len() as i32) as usize]); } }
            // vocal en tout petit : le volume de la personne sous la souris
            Some(Act::Carry) if mini.is_some_and(|i| self.a.voice.members.get(i).is_some_and(|m| !m.me)) => { let i = mini.unwrap_or(0); self.notch(Sl::Voice(i), d.signum()); self.a.voice_turn = (i, self.a.clock + 1.5); }
            _ => if let Some(s) = on.or(row) { self.notch(s, d.signum()); }
        }
        self.dirty();
    }
    /// Un cran de molette sur un curseur : 2 %, ou cinq secondes de musique.
    fn notch(&mut self, s: Sl, d: f32) {
        let a = &self.a;
        let shade = |v: f32| (v - 0.1) / 0.85;
        let step = match s { Sl::Seek => 5. / a.media.as_ref().map_or(1., |m| m.dur.max(1.)), _ => 0.02 };
        let now = match s {
            Sl::Volume => Some(a.audio.vol), Sl::Mic => Some(a.audio.mic), Sl::Mixer(i) => a.audio.mix.get(i).map(|m| m.vol), Sl::Voice(i) => a.voice.members.get(i).map(|m| m.volume / 200.),
            Sl::Glow => Some(a.lueur.bright), Sl::Dim => Some(shade(a.cfg.dim)), Sl::Shade(i) => a.screens.get(i).map(|s| shade(a.cfg.dim_at(s.at))), Sl::Light(i) => a.screens.get(i).and_then(|s| s.light),
            Sl::Chime => Some(a.cfg.chime), Sl::Dawn => a.form.edit.and_then(|i| a.alarms.get(i)).map(|x| x.high as f32 / 100.), Sl::Evening => Some(a.cfg.evening.level), Sl::Game(i) => a.cfg.games.get(i).and_then(|g| g.vol),
            Sl::Seek => a.media.as_ref().filter(|m| m.dur > 0.).map(|m| m.pos / m.dur), Sl::Hue | Sl::Ink => None,
        };
        let Some(v) = now else { return };
        self.level(s, (v + d * step).clamp(0., 1.));
        match s {
            Sl::Volume => self.a.vol_until = self.a.clock + 2.,
            Sl::Seek => if let Some(m) = &self.a.media { let _ = self.work.ask.send(Ask::Seek(m.pos)); },
            Sl::Dawn => self.save_alarms(),
            Sl::Dim | Sl::Shade(_) | Sl::Chime | Sl::Evening | Sl::Game(_) => self.save(),
            _ => {}
        }
    }
    fn slide(&mut self, x: f32) {
        let Some((s, r)) = self.grab else { return };
        self.level(s, ((x - r.x - 8.) / (r.w - 16.)).clamp(0., 1.));
    }
    /// Met un curseur à `f`, de 0 à 1.
    fn level(&mut self, s: Sl, f: f32) {
        let ask = &self.work.ask;
        match s {
            Sl::Game(i) => if let Some(g) = self.a.cfg.games.get_mut(i) { g.vol = Some(f); },
            Sl::Evening => { self.a.cfg.evening.level = f; if self.a.cfg.evening.on { self.a.audio.vol = f; let _ = ask.send(Ask::Volume(false, f)); } }
            Sl::Volume => { self.a.audio.vol = f; self.a.audio.mute = false; let _ = ask.send(Ask::Volume(false, f)); }
            Sl::Mic => { self.a.audio.mic = f; let _ = ask.send(Ask::Volume(true, f)); }
            Sl::Mixer(i) => { if let Some(m) = self.a.audio.mix.get_mut(i) { m.vol = f; let _ = ask.send(Ask::AppVol(m.path.clone(), f)); } }
            Sl::Glow => { self.a.lueur.bright = f; let _ = self.work.lueur.send(Some(crate::sys::lueur::Cmd::Bright(f))); }
            Sl::Voice(i) => { if let Some(m) = self.a.voice.members.get_mut(i) { m.volume = f * 200.; let _ = self.work.voice.send(crate::sys::discord::Ask::Volume(m.id.clone(), m.volume)); } }
            Sl::Dim => { self.a.cfg.dim = 0.1 + 0.85 * f; self.a.cfg.dims.clear(); self.redim(); }
            Sl::Chime => self.a.cfg.chime = f,
            Sl::Dawn => if let Some(a) = self.a.form.edit.and_then(|i| self.a.alarms.get_mut(i)) { a.high = (f * 100.).round().max(5.) as u32; a.low = a.low.min(a.high); },
            Sl::Shade(i) => if let Some(s) = self.a.screens.get(i) { self.a.cfg.set_dim(s.at, 0.1 + 0.85 * f); self.redim(); },
            Sl::Light(i) => { if let Some(s) = self.a.screens.get_mut(i) { s.light = Some(f); let _ = self.work.light.send(crate::sys::devices::Light::Set(s.mon, f)); } }
            Sl::Seek => if let Some(m) = &mut self.a.media { m.pos = f * m.dur; },
            Sl::Ink => { let c = hsl(f, 0.78, 0.52); self.ink(u32::from_str_radix(&c.to_hex()[1..], 16).unwrap_or(0)); }
            Sl::Hue => { if let Some(id) = self.a.hue.clone() { if let Some(p) = self.a.cfg.folder(&id) { p.color = hsl(f, 0.78, 0.62).to_hex(); } self.a.rebuild(); } }
        }
        self.dirty();
    }

    // ---------- panneaux ----------
    pub fn open(&mut self, p: Panel, x: i32, bar: usize) {
        let bar = bar.min(self.bars.len().saturating_sub(1));
        if self.bars.is_empty() { return; }
        // déjà épinglé : on y va, sans en ouvrir un second
        if let Some(h) = self.parked.iter().find(|q| q.p == p).map(|q| q.v.h) { self.unpark(h.0 as isize); unsafe { let _ = SetForegroundWindow(h); } return; }
        self.tip = None;
        self.hover = None;
        self.a.focus = None;
        self.a.editing = false;
        match &p {
            Panel::Start => { self.a.search.clear(); self.a.found.clear(); self.files.clear(); self.a.focus = Some(Field::Search); }
            Panel::Agenda => self.plan_open(),
            Panel::Settings | Panel::Welcome => { self.a.tour = false; self.a.v1 = shell::v1_running(); self.a.city.clear(); }
            Panel::News => (self.a.news, self.a.old_news) = (Some(0), false),
            Panel::Ai => { let _ = self.work.slow.send(Slow::Ai(self.a.cfg.claude.clone())); }
            Panel::Chat => self.a.focus = Some(Field::Chat),
            Panel::Places => { self.a.place_sel = None; self.a.script = crate::sys::places::script(); }
            Panel::Timer => self.timer_open(),
            Panel::Todos => { self.a.todo_pick = None; if self.a.todo_edit.take().is_some() { self.a.todo.clear(); } self.a.focus = Some(Field::Todo); }
            Panel::Postit => { self.a.note_info = ""; self.a.note_error.clear(); self.a.postit.end(true, false); self.a.focus = Some(Field::Postit); }
            _ => {}
        }
        self.opened(&p);
        self.desk_opened(&p);
        // changement de panneau : même fenêtre, même place, sans clignoter
        if let Some(q) = &mut self.pop { if !q.closing && q.bar == bar && !matches!(p, Panel::Menu(_)) && !matches!(q.p, Panel::Menu(_)) && q.x == x { q.p = p; q.tab = None; q.v.c = None; q.v.m = Mem::default(); q.v.dirty = true; self.stream_look(); self.rewatch(); return; } }
        self.park();
        let Some(h) = create(w!("AyBar2"), WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST) else { return };
        self.a.pop_at = self.look_at(&self.bars[bar]);
        self.pop = Some(Pop { v: View::new(h, self.bars[bar].v.scale), p, x, bar, height: 320., closing: false, since: Instant::now(), tab: None, stuck: false, at: (0, 0) });
        self.stream_look();
        unsafe { let _ = ShowWindow(h, SW_SHOWNOACTIVATE); if !SetForegroundWindow(h).as_bool() { wins::show(h.0 as isize); } let _ = SetFocus(Some(h)); }
        self.rewatch();
        self.dirty();
    }
    /// Panneau qui s'ouvre tout seul : il ne prend ni le clavier ni la place de la fenêtre active.
    fn show(&mut self, p: Panel, x: i32, bar: usize) {
        self.park();
        let Some(h) = create(w!("AyBar2"), WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE) else { return };
        self.pop = Some(Pop { v: View::new(h, self.bars[bar].v.scale), p, x, bar, height: 160., closing: false, since: Instant::now(), tab: None, stuck: false, at: (0, 0) });
        unsafe { let _ = ShowWindow(h, SW_SHOWNOACTIVATE); }
        self.rewatch();
        self.dirty();
    }
    pub fn close(&mut self) {
        if self.keep { return; }
        self.linger = false;
        self.stay = None;
        if self.hover.as_ref().is_some_and(|h| h.y.is_some()) { (self.tip, self.hover) = (None, None); }
        self.more_closed();
        if let Some(p) = self.pop.as_mut().filter(|p| !p.stuck) { p.closing = true; p.v.dirty = true; p.v.hits.clear(); }
        (self.a.focus, self.a.hue, self.a.lift, self.a.editing) = (None, None, None, false);
        self.rewatch();
        self.dirty();
    }
    fn menu(&self, act: &Act, on: Option<usize>) -> Option<Vec<Item>> {
        let it = |icon, label: &str, act| Item { icon, label: label.into(), act, danger: false };
        let bad = |icon, label: &str, act| Item { icon, label: label.into(), act, danger: true };
        let line = || it(' ', "", Act::None);
        match act {
            Act::App(k) => {
                let Some(Slot::App { path, name, pinned, .. }) = self.a.slots.iter().find(|s| matches!(s, Slot::App { key, .. } if key == k)) else { return None };
                let n = self.a.wins_of(k).len();
                let mut l = vec![it(' ', name, Act::None), it(ic::PLUS, if n > 0 { "Nouvelle fenêtre" } else { "Ouvrir" }, Act::Run(path.clone())), it(ic::SHIELD, "Ouvrir en administrateur", Act::RunAdmin(path.clone()))];
                if !path.starts_with("shell:") { l.push(it(ic::FOLDER_OPEN, "Montrer dans son dossier", Act::Reveal(path.clone()))); }
                l.push(it(ic::PENCIL_SIMPLE, "Renommer", Act::NameApp(k.clone(), self.own_name(k, name))));
                if n > 0 { l.push(it(ic::LAYOUT, "Toujours l'ouvrir ici", Act::PlaceKeep(k.clone()))); }
                l.push(it(ic::DESKTOP, "Où s'ouvrent les apps", Act::Open(Panel::Places)));
                self.recent_items(&mut l, k, path);
                l.push(line());
                l.push(if *pinned { it(ic::PUSH_PIN_SLASH, "Retirer de la barre", Act::Unpin(k.clone())) } else { it(ic::PUSH_PIN, "Garder dans la barre", Act::Pin(path.clone(), name.clone())) });
                self.folders(&mut l, path);
                if n > 0 { l.push(line()); l.push(it(ic::X, if n > 1 { "Fermer toutes les fenêtres" } else { "Fermer" }, Act::CloseApp(k.clone()))); l.push(bad(ic::POWER, "Forcer l'arrêt…", Act::KillAsk(k.clone()))); }
                Some(l)
            }
            Act::Run(p) => {
                let name = self.a.index.iter().find(|x| x.1 == *p).map(|x| x.0.clone()).or_else(|| self.pin_name(p)).unwrap_or("App".into());
                let k = apps::key_of(p);
                let known = self.a.slots.iter().any(|s| matches!(s, Slot::App { key, pinned: true, .. } if *key == k)) || self.a.cfg.pins.iter().any(|x| matches!(x, Pin::Folder(f) if App::keys_in(f).contains(&k)));
                let mut l = vec![it(' ', &self.a.named(&k, &name), Act::None), it(ic::ARROW_SQUARE_OUT, "Ouvrir", Act::Run(p.clone())), it(ic::SHIELD, "Ouvrir en administrateur", Act::RunAdmin(p.clone()))];
                if known { l.push(it(ic::PENCIL_SIMPLE, "Renommer", Act::NameApp(k.clone(), self.own_name(&k, &name)))); }
                self.recent_items(&mut l, &k, p);
                if !self.a.wins_of(&k).is_empty() { l.push(it(ic::X, "Fermer", Act::CloseApp(k.clone()))); }
                l.push(line());
                l.push(if known { it(ic::PUSH_PIN_SLASH, "Retirer de la barre", Act::Unpin(k)) } else { it(ic::PUSH_PIN, "Garder dans la barre", Act::Pin(p.clone(), name)) });
                self.folders(&mut l, p);
                Some(l)
            }
            Act::Open(Panel::Folder(id)) => {
                let mut c = self.a.cfg.clone();
                let f = c.folder(id)?;
                Some(vec![it(' ', &f.name, Act::None), it(ic::FOLDER_OPEN, "Ouvrir", Act::Open(Panel::Folder(id.clone()))), it(ic::PENCIL_SIMPLE, "Nom et couleur", Act::Rename(id.clone())), line(), bad(ic::TRASH, "Défaire le dossier", Act::DeleteFolder(id.clone()))])
            }
            Act::Playlist(i) => Some(vec![bad(ic::TRASH, "Retirer", Act::PlaylistDel(*i))]),
            Act::Ai(d) => {
                let first = self.a.cfg.claude.iter().find(|c| !c.hidden).is_some_and(|c| c.dir == *d);
                let mut l = vec![it(' ', self.a.accounts.iter().find(|a| a.dir == *d).map_or("Claude", |a| &a.name), Act::None), it(ic::CHAT_CIRCLE, "Discuter", act.clone())];
                if !first { l.push(it(ic::STAR, "Mettre en premier", Act::AiFirst(d.clone()))); }
                l.push(it(ic::PENCIL_SIMPLE, "Renommer", Act::AiName(d.clone())));
                l.push(it(ic::EYE_SLASH, "Ne plus afficher", Act::AiHide(d.clone())));
                if self.a.cfg.claude.iter().any(|c| c.hidden) { l.push(it(ic::EYE, "Réafficher les comptes masqués", Act::AiShow)); }
                Some(l)
            }
            Act::CalEdit(Some(e)) => {
                let mut l = vec![it(' ', &e.title, Act::None), it(ic::PENCIL_SIMPLE, "Modifier, répéter, rappeler", act.clone())];
                if e.repeats { l.push(bad(ic::TRASH, "Supprimer ce jour", Act::CalSkip(e.href.clone(), e.day))); }
                l.push(bad(ic::TRASH, if e.repeats { "Supprimer toute la série" } else { "Supprimer" }, Act::CalDelete(e.href.clone())));
                Some(l)
            }
            Act::TodoEdit(id) => {
                let t = self.a.todos.iter().find(|t| t.id == *id)?;
                let p = |n: u8, l: &str| it(if t.prio == n { ic::CHECK } else { ' ' }, l, Act::TodoPrio(*id, n));
                Some(vec![it(' ', &t.text, Act::None), it(ic::PENCIL_SIMPLE, "Modifier", act.clone()), line(), p(0, "Normale"), p(1, "Importante"), p(2, "Urgente"), line(), bad(ic::TRASH, "Supprimer", Act::TodoDel(*id))])
            }
            Act::Alarm(i) | Act::AlarmEdit(i) => {
                let a = self.a.alarms.get(*i)?;
                let tick = |on: bool| if on { ic::CHECK } else { ' ' };
                Some(vec![it(' ', &format!("Réveil de {:02}:{:02}", a.min / 60, a.min % 60), Act::None), it(tick(a.sure), "Confirmer que je suis levé", Act::AlarmSure(*i)), it(tick(a.wake), "Sortir le PC de veille", Act::AlarmWake(*i)), bad(ic::TRASH, "Supprimer", Act::AlarmDel(*i))])
            }
            Act::ShelfItem(i) => { let f = self.a.cfg.shelf.get(*i)?; Some(vec![it(' ', f.rsplit('\\').next().unwrap_or(f), Act::None), it(ic::ARROW_SQUARE_OUT, "Ouvrir", act.clone()), it(ic::FOLDER_OPEN, "Montrer dans son dossier", Act::Reveal(f.clone())), if *i > 0 { it(ic::CARET_UP, "Monter d'un cran", Act::ShelfUp(*i)) } else { line() }, it(ic::X, "Retirer de l'étagère", Act::ShelfDel(*i))]) }
            Act::GotItem(i) => { let (f, _) = self.a.got.get(*i)?; Some(vec![it(' ', f.rsplit('\\').next().unwrap_or(f), Act::None), it(ic::ARROW_SQUARE_OUT, "Ouvrir", act.clone()), it(ic::FOLDER_OPEN, "Montrer dans son dossier", Act::Reveal(f.clone())), it(ic::PAPERCLIP, "Garder sur l'étagère", Act::GotKeep(*i))]) }
            Act::Deck(id) => Some(vec![it(ic::PENCIL_SIMPLE, "Modifier", Act::Open(Panel::DeckEdit(id.clone()))), {
                let at = self.pop.as_ref().map(|p| p.bar).or(on).and_then(|i| self.bars.get(i)).map(|b| self.look_at(b)).unwrap_or_default();
                if self.a.cfg.decks_at(at).iter().any(|b| b.id == *id) { it(ic::PUSH_PIN_SLASH, "Retirer de la barre", Act::DeckBar(id.clone())) } else { it(ic::PUSH_PIN, "Mettre sur la barre", Act::DeckBar(id.clone())) }
            }, bad(ic::TRASH, "Supprimer", Act::DeckDel(id.clone()))]),
            _ if on.is_some() => {
                let mut l = vec![];
                if let (Some(id), Some(b)) = (tile_of(act), on.and_then(|i| self.bars.get(i))) {
                    let at = self.look_at(b);
                    l.push(it(' ', TILES.iter().find(|t| t.0 == id).map_or("", |t| t.1), Act::None));
                    if config::GRAND.contains(&id) { let n = self.a.cfg.size_at(at, id); for (i, s) in if id == "ai" { ["Petite : le logo", "Moyenne : la plus utilisée", "Grande : session et semaine"] } else { ["Petite : l'icône", "Moyenne : le temps", "Grande : lancer et arrêter d'ici"] }.into_iter().enumerate() { l.push(it(if n == i { ic::CHECK } else { ' ' }, s, Act::TileSize(id.into(), i))); } l.push(line()); }
                    else if config::SIZED.contains(&id) { l.push(if self.a.cfg.small_at(at).iter().any(|t| t == id) { it(ic::ARROWS_OUT, "Afficher en grand", Act::Small(id.into())) } else { it(ic::ARROWS_IN, "Icône seule", Act::Small(id.into())) }); }
                    let now = config::blocks(self.a.cfg.tiles_at(at)).iter().position(|b| b.iter().any(|t| t == id));
                    for (i, (icon, name)) in [(ic::ARROW_LEFT, "Mettre à gauche"), (ic::COLUMNS, "Mettre au milieu"), (ic::ARROW_RIGHT, "Mettre à droite")].into_iter().enumerate() { if now != Some(i) { l.push(it(icon, name, Act::Side(id.into(), i))); } }
                    l.push(line());
                    if id == "monitor" { let on = self.a.cfg.gauges_at(at); for (g, name, _) in self.a.gauge_list() { l.push(it(if on.contains(&g) { ic::CHECK } else { ' ' }, &name, Act::Gauge(g))); } l.push(line()); }
                    if id == "discord" { self.discord_menu(&mut l); }
                    if id == "obs" { l.push(it(ic::FILM_STRIP, "Mes clips", Act::Open(Panel::Obs))); if let Some(p) = &self.a.obs.last { l.push(it(ic::FOLDER_OPEN, "Voir le dernier clip", Act::Reveal(p.replace('/', "\\")))); } l.push(line()); }
                    if id == "tidy" { l.extend([it(ic::SPARKLE, "Ranger et nettoyer", Act::TidyAll), it(ic::FOLDER_SIMPLE, "Ranger maintenant", Act::TidyGo), it(ic::BROOM, "Nettoyer maintenant", Act::TidyClean), line()]); }
                }
                // d'abord les profils : c'est le plus court chemin pour changer de barre
                for p in &self.a.cfg.profiles { l.push(it(if p.id == self.a.cfg.profile { ic::CHECK } else { crate::panels::deck_icon(&p.icon) }, &p.name, Act::Profile(p.id.clone()))); }
                l.push(it(if self.a.cfg.profiles.is_empty() { ic::LAYOUT } else { ic::PLUS }, if self.a.cfg.profiles.is_empty() { "Créer un profil de barre" } else { "Nouveau profil" }, Act::Open(Panel::Profiles)));
                l.push(line());
                l.extend([it(ic::GEAR_SIX, "Réglages", Act::Open(Panel::Settings)), it(ic::SQUARES_FOUR, "Choisir les tuiles", Act::Tab(1)), it(ic::CHART_BAR, "Gestionnaire des tâches", Act::Run("taskmgr.exe".into())), it(ic::STACK, "Vue des tâches", Act::TaskView), it(ic::DESKTOP, "Afficher le bureau", Act::Desktop), it(ic::LAYOUT, "Où s'ouvrent les apps", Act::Open(Panel::Places)), it(ic::CHAT_TEXT, "Ça bug ?", Act::Open(Panel::Bug)), it(ic::LIGHTBULB, "Une idée ?", Act::Open(Panel::Idea)), line(), it(ic::X, "Quitter AyBar", Act::Quit)]);
                Some(l)
            }
            _ => None,
        }
    }
    fn folders(&self, l: &mut Vec<Item>, path: &str) {
        for p in &self.a.cfg.pins { if let Pin::Folder(f) = p { if !App::keys_in(f).contains(&apps::key_of(path)) { l.push(Item { icon: ic::FOLDER_SIMPLE, label: format!("Ranger dans {}", f.name), act: Act::MoveTo(path.into(), Some(f.id.clone())), danger: false }); } } }
        l.push(Item { icon: ic::FOLDER_OPEN, label: "Créer un dossier avec".into(), act: Act::NewFolder(path.into()), danger: false });
    }
    /// Nom de l'app avant qu'on la renomme.
    fn own_name(&self, key: &str, shown: &str) -> String {
        let mut l = vec![];
        bar::flat(&self.a.cfg.pins, &mut l);
        l.into_iter().find(|x| apps::key_of(&x.path) == key).map(|x| x.name).unwrap_or_else(|| if self.a.cfg.names.contains_key(key) { crate::sys::stats::nice(key) } else { shown.into() })
    }
    /// Navigation privée et derniers fichiers ouverts avec cette app.
    fn recent_items(&self, l: &mut Vec<Item>, key: &str, path: &str) {
        let app = recent::file(key);
        if let Some(o) = recent::private(&app) { l.push(Item { icon: ic::EYE_SLASH, label: "Fenêtre privée".into(), act: Act::RunArgs(path.into(), o.into()), danger: false }); }
        let r: Vec<_> = self.a.recents.iter().filter(|r| !r.app.is_empty() && r.app == app).take(6).collect();
        if r.is_empty() { return; }
        l.push(Item { icon: ' ', label: String::new(), act: Act::None, danger: false });
        for x in r { l.push(Item { icon: if app == "explorer.exe" { ic::FOLDER_SIMPLE } else { ic::FILE }, label: x.name.clone(), act: Act::Run(x.path.clone()), danger: false }); }
    }
    fn pin_name(&self, path: &str) -> Option<String> { let mut l = vec![]; bar::flat(&self.a.cfg.pins, &mut l); l.into_iter().find(|x| x.path == path).map(|x| x.name) }

    // ---------- épingles ----------
    /// Retire une épingle (par clé d'app ou identifiant de dossier), où qu'elle soit.
    fn take(l: &mut Vec<Pin>, id: &str) -> Option<Pin> {
        if let Some(i) = l.iter().position(|p| match p { Pin::App(a) => apps::key_of(&a.path) == id, Pin::Folder(f) => f.id == id }) { return Some(l.remove(i)); }
        l.iter_mut().find_map(|p| if let Pin::Folder(f) = p { Core::take(&mut f.apps, id) } else { None })
    }
    fn pins_changed(&mut self) { self.a.rebuild(); self.save(); self.dirty(); }
    /// App glissée au milieu d'une autre : on retient depuis quand.
    fn over(&mut self, i: usize, id: &str, p: (f32, f32)) {
        let app = |k: &str| self.a.slots.iter().any(|s| matches!(s, Slot::App { key, .. } if key == k));
        let on = self.bars[i].v.hits.iter().find_map(|x| match &x.act { Act::App(k) if k != id && x.r.pad(x.r.w * 0.24, 0.).has(p) => Some(k.clone()), _ => None }).filter(|_| app(id));
        if on.as_deref() != self.a.drag_on.as_ref().map(|d| d.0.as_str()) { self.a.drag_on = on.map(|k| (k, self.a.clock)); }
    }
    fn dropped(&mut self, h: isize, id: &str, p: (f32, f32), on: Option<String>) {
        let Some(b) = self.bars.iter().find(|b| b.v.h.0 as isize == h) else { return };
        let slot = self.a.slots.iter().find(|s| match s { Slot::App { key, .. } => key == id, Slot::Folder(f) => f.id == id }).cloned();
        // lâchée loin au-dessus de la barre : retirée
        let far = if self.a.cfg.top { p.1 > b.r.bottom() + 60. } else { p.1 < b.r.y - 60. };
        if far { if let Some(Slot::App { pinned: true, .. }) = slot { Core::take(&mut self.a.cfg.pins, id); } self.pins_changed(); return; }
        let cells: Vec<(String, bool, R)> = b.v.hits.iter().filter_map(|x| match &x.act { Act::App(k) => Some((k.clone(), false, x.r)), Act::Open(Panel::Folder(f)) => Some((f.clone(), true, x.r)), _ => None }).collect();
        let pin = Core::take(&mut self.a.cfg.pins, id).or(match slot { Some(Slot::App { path, name, .. }) => Some(Pin::App(PinApp { path, name })), _ => None });
        let Some(pin) = pin else { return };
        if let (Some((t, true, r)), Pin::App(_)) = (cells.iter().find(|c| c.2.pad(c.2.w * 0.2, -20.).has(p) && c.0 != id), &pin) {
            let _ = r;
            if let Some(f) = self.a.cfg.folder(t) { f.apps.push(pin); self.pins_changed(); return; }
        }
        // deux apps ensemble : un nouveau dossier, prêt à être nommé
        if let (Some(path), Pin::App(_)) = (on.and_then(|k| self.a.slots.iter().find_map(|s| match s { Slot::App { key, path, .. } if *key == k => Some(path.clone()), _ => None })), &pin) {
            let (i, x) = self.bars.iter().position(|b| b.v.h.0 as isize == h).map(|i| (i, self.bars[i].screen.left + (p.0 * self.bars[i].v.scale) as i32)).unwrap_or_default();
            self.new_folder(&path, Some(pin), x, i);
            return;
        }
        // place : devant la première épingle dont le centre est à droite de la souris
        let at = cells.iter().filter(|c| c.0 != id && c.2.cx() > p.0).find_map(|c| self.a.cfg.pins.iter().position(|q| match q { Pin::App(a) => apps::key_of(&a.path) == c.0, Pin::Folder(f) => f.id == c.0 })).unwrap_or(self.a.cfg.pins.len());
        self.a.cfg.pins.insert(at, pin);
        self.pins_changed();
    }
    fn drop_files(&mut self, h: isize, x: f32, l: Vec<String>) {
        let Some(b) = self.bars.iter().find(|b| b.v.h.0 as isize == h) else { return };
        let p = (x / b.v.scale, b.r.cy());
        let shelf = b.v.at(p).is_some_and(|x| x.act == Act::Open(Panel::Shelf));
        let on = b.v.at(p).and_then(|x| if let Act::App(k) = &x.act { Some(k.clone()) } else { None });
        let path = on.and_then(|k| self.a.slots.iter().find_map(|s| match s { Slot::App { key, path, .. } if *key == k => Some(path.clone()), _ => None }));
        for f in l {
            let low = f.to_lowercase();
            if !shelf && (low.ends_with(".exe") || low.ends_with(".lnk")) {
                let name = std::path::Path::new(&f).file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
                Core::take(&mut self.a.cfg.pins, &apps::key_of(&f));
                self.a.cfg.pins.push(Pin::App(PinApp { path: f, name }));
                self.pins_changed();
            } else if let Some(p) = &path { apps::open_with(p, &f); } else { self.shelve(f); }
        }
    }
    fn launch(&mut self, key: &str) {
        let Some(Slot::App { path, .. }) = self.a.slots.iter().find(|s| matches!(s, Slot::App { key: k, .. } if k == key)).cloned() else { return };
        let n = self.a.wins_of(key).len();
        if apps::run(&path, false) { self.a.hop.insert(key.into(), (self.a.clock, n)); self.dirty(); }
    }
    fn app(&mut self, key: &str) {
        let l: Vec<(isize, bool)> = self.a.wins_of(key).iter().map(|w| (w.hwnd, w.min)).collect();
        if l.is_empty() { self.launch(key); return; }
        if unsafe { GetKeyState(VK_SHIFT.0 as i32) } < 0 { self.launch(key); return; }
        // Ctrl : la fenêtre suivante
        if unsafe { GetKeyState(VK_CONTROL.0 as i32) } < 0 { let i = l.iter().position(|w| w.0 == self.a.active).map_or(0, |i| (i + 1) % l.len()); wins::show(l[i].0); return; }
        if l.iter().any(|w| w.0 == self.a.active && !w.1) { for w in l { wins::minimize(w.0); } return; }
        let last = self.a.recent.iter().rev().find(|h| l.iter().any(|w| w.0 == **h)).copied().unwrap_or(l[0].0);
        wins::show(last);
    }

    // ---------- clavier ----------
    fn edit(&mut self) -> Option<&mut Edit> { match self.a.focus? { Field::Serie => Some(&mut self.a.serie), Field::Bug => Some(&mut self.a.bug), Field::Idea => Some(&mut self.a.idea), Field::ProfileName => Some(&mut self.a.profile_name), Field::Stop => Some(&mut self.a.stop), Field::Channel => Some(&mut self.a.channel), Field::Search => Some(&mut self.a.search), Field::Chat => Some(&mut self.a.chat_text), Field::Todo => Some(&mut self.a.todo), Field::City => Some(&mut self.a.city), Field::Name => Some(&mut self.a.rename), Field::SortName => Some(&mut self.a.sort_name), Field::Team => Some(&mut self.a.team), Field::DeckName => Some(&mut self.a.deck_name), Field::DeckValue => Some(&mut self.a.deck_value), Field::Plan => Some(&mut self.a.plan), Field::User => Some(&mut self.a.user), Field::Pass => Some(&mut self.a.pass), Field::Feed => Some(&mut self.a.feed), Field::ClientId => Some(&mut self.a.client), Field::ClientSecret => Some(&mut self.a.client_secret), Field::Note => Some(&mut self.a.note_text), Field::Postit => Some(&mut self.a.postit), Field::Time => Some(&mut self.a.when), Field::NoteTitle => Some(&mut self.a.note_title) } }
    fn typed(&mut self) { if self.a.focus == Some(Field::Search) { self.a.sel = 0; self.find(true); }
        if matches!(self.a.focus, Some(Field::DeckName | Field::DeckValue)) { self.deck_typed(); }
        if self.a.focus == Some(Field::ProfileName) { self.profile_typed(); }
        if self.a.focus == Some(Field::Note) { self.note_typed(); }
        if self.a.focus == Some(Field::Postit) { self.save_postit(); }
        if self.a.focus == Some(Field::Idea) { self.a.copied = false; }
        self.dirty(); }
    fn char(&mut self, c: char) {
        if c.is_control() || self.pop.as_ref().is_none_or(|p| p.closing) { return; }
        if let Some(p) = &mut self.pop { p.tab = None; }
        if self.a.focus.is_none() && self.pop.as_ref().is_some_and(|p| p.p == Panel::Timer) { self.a.focus = Some(Field::Time); if matches!(self.a.clock_tab, 1 | 2) { self.a.clock_tab = 0; } }
        if let Some(e) = self.edit() { e.insert(&c.to_string()); self.typed(); }
    }
    fn key(&mut self, k: u16, ctrl: bool, shift: bool) {
        if self.pop.as_ref().is_none_or(|p| p.closing) { return; }
        let n = if self.a.focus == Some(Field::Search) { self.a.found.len() } else { 0 };
        if VIRTUAL_KEY(k) == VK_TAB { self.tab(!shift); return; }
        if self.show_press(VIRTUAL_KEY(k)) { return; }
        match VIRTUAL_KEY(k) {
            VK_RETURN if self.pop.as_ref().is_some_and(|p| p.tab.is_some()) => { self.tab_go(); return; }
            VK_ESCAPE => { if matches!(self.a.focus, Some(Field::Name | Field::City)) { (self.a.focus, self.a.editing) = (None, false); self.dirty(); } else if self.a.focus == Some(Field::Search) && !self.a.search.text.is_empty() { self.a.search.clear(); self.typed(); } else { self.close(); } return; }
            VK_DOWN if n > 0 => { self.a.sel = (self.a.sel + 1) % n; self.follow(); self.dirty(); return; }
            VK_UP if n > 0 => { self.a.sel = (self.a.sel + n - 1) % n; self.follow(); self.dirty(); return; }
            VK_RETURN => { self.enter(); return; }
            VK_UP | VK_DOWN | VK_HOME | VK_END | VK_PRIOR | VK_NEXT if matches!(self.a.focus, Some(Field::Note | Field::Postit | Field::Idea)) => { self.note_go(VIRTUAL_KEY(k), ctrl, shift); return; }
            _ => {}
        }
        if self.a.focus.is_none() && self.pen_key(VIRTUAL_KEY(k), ctrl, shift) { return; }
        let secret = matches!(self.a.focus, Some(Field::Pass | Field::ClientSecret));
        let Some(e) = self.edit() else { return };
        match VIRTUAL_KEY(k) {
            VK_LEFT | VK_RIGHT | VK_HOME | VK_END => { match VIRTUAL_KEY(k) { VK_LEFT => e.go(-1, ctrl, shift), VK_RIGHT => e.go(1, ctrl, shift), VK_HOME => e.end(false, shift), _ => e.end(true, shift) } self.dirty(); return; }
            VK_BACK => e.back(ctrl), VK_DELETE => e.del(ctrl),
            VK_A if ctrl => { e.all(); self.dirty(); return; }
            VK_Z if ctrl && !shift => e.undo(),
            VK_Y | VK_Z if ctrl => e.redo(),
            VK_C | VK_X if ctrl && secret => return,
            VK_C if ctrl => { shell::copy(&e.selected()); return; }
            VK_X if ctrl => { shell::copy(&e.selected()); e.insert(""); }
            VK_V if ctrl => { let s = shell::paste(); e.insert(&s); }
            _ => return,
        }
        self.typed();
    }
    fn follow(&mut self) { let i = self.a.sel as f32; if let Some(p) = &mut self.pop { let s = p.v.m.scroll.entry(key("found", 0)).or_default(); s.0 = s.0.clamp((i * 46. - 374.).max(0.), i * 46.); } }
    /// Bouton suivant ou précédent du panneau, au clavier.
    fn tab(&mut self, next: bool) {
        let Some(p) = &mut self.pop else { return };
        // ce qui se règle en glissant reste à la souris
        let l: Vec<usize> = p.v.hits.iter().enumerate().filter(|(_, h)| !matches!(h.act, Act::None | Act::Scroll(_) | Act::Slide(_) | Act::Canvas | Act::PlaceMap | Act::TileRow(_) | Act::TileHead(_))).map(|x| x.0).collect();
        if l.is_empty() { return; }
        let at = p.tab.and_then(|t| l.iter().position(|i| *i == t));
        p.tab = Some(l[match (at, next) { (None, true) => 0, (None, false) => l.len() - 1, (Some(i), true) => (i + 1) % l.len(), (Some(i), false) => (i + l.len() - 1) % l.len() }]);
        p.v.dirty = true;
    }
    fn tab_go(&mut self) {
        let Some((a, x, bar)) = self.pop.as_ref().and_then(|p| Some((p.v.hits.get(p.tab?)?.act.clone(), p.x, p.bar))) else { return };
        if let (Act::Focus(_), Some(p)) = (&a, &mut self.pop) { p.tab = None; }
        self.act(a, x, bar);
        self.dirty();
    }
    fn enter(&mut self) {
        let (x, b) = self.pop.as_ref().map(|p| (p.x, p.bar)).unwrap_or_default();
        match self.a.focus {
            Some(Field::Search) => self.act(Act::Result(self.a.sel), x, b),
            Some(Field::Todo) => if self.add_alarm(&self.a.todo.text.clone()) { self.a.todo.clear(); } else { let q = every(&self.a.todo.text, self.a.now); if !crate::core::quick::prio(&q.0.text).0.is_empty() { match self.a.todo_edit.take() { Some(id) => self.change(id, q), None => self.add(q) } self.a.todo.clear(); } }
            Some(Field::City) => { let s = self.a.city.text.trim().to_string(); if !s.is_empty() { self.a.cfg.city = Some(config::City { name: s, lat: 0., lon: 0. }); self.a.city.clear(); self.a.weather = None; self.wx_at = Instant::now(); self.save(); } self.a.focus = None; }
            Some(Field::Name) => {
                let s = self.a.rename.text.trim().to_string();
                if let (Some(Pop { p: Panel::Folder(id), .. }), false) = (&self.pop, s.is_empty()) { if let Some(f) = self.a.cfg.folder(id) { f.name = s; } self.pins_changed(); }
                (self.a.focus, self.a.hue, self.a.editing) = (None, None, false);
                if let Some(Pop { p: Panel::Name(k, own), .. }) = &self.pop {
                    let s = self.a.rename.text.trim().to_string();
                    if let Some(d) = k.strip_prefix("ia:").map(std::path::PathBuf::from) {
                        let n = if s == *own { String::new() } else { s.clone() };
                        if let Some(a) = self.a.accounts.iter_mut().find(|a| a.dir == d) { a.name = if n.is_empty() { own.clone() } else { n.clone() }; }
                        if let Some(c) = self.a.cfg.claude.iter_mut().find(|c| c.dir == d) { c.name = n; }
                    } else if s.is_empty() || s == *own { self.a.cfg.names.remove(k); } else { self.a.cfg.names.insert(k.clone(), s); }
                    self.pins_changed();
                    self.close();
                }
            }
            Some(Field::Serie) => self.series_find(),
            Some(Field::Bug) => self.play_act(Act::Report),
            Some(Field::Idea) => { self.a.idea.insert("\n"); self.typed(); }
            Some(Field::Channel) => { let id = crate::core::twitch::find(&self.a.twitch.all, &self.a.channel.text).first().map(|c| c.id.clone()); if let Some(id) = id { let (x, b) = self.pop.as_ref().map(|p| (p.x, p.bar)).unwrap_or_default(); self.act(Act::TwitchTop(id), x, b); } }
            Some(Field::Stop) => self.transit_find(),
            Some(Field::Team) => { let q = self.a.team.text.trim().to_string(); if q.len() > 1 { self.a.teams = None; let _ = self.work.foot.send(Match::Find(q)); } }
            Some(Field::User) => self.a.focus = Some(Field::Pass),
            Some(Field::Postit) => { self.a.postit.insert("\n"); self.typed(); }
            Some(Field::Time) => {
                use crate::core::alarm::{typed, Typed};
                let s = self.a.when.text.clone();
                match typed(&s, self.a.now) { Some(Typed::Timer(m)) => self.act(Act::Timer(m), x, b), Some(Typed::Alarm(_)) => { self.add_alarm(&s); self.a.clock_tab = 3; } None => { if s.is_empty() && self.a.clock_tab == 0 && !self.a.timer.set() { self.act(Act::Timer(self.a.cfg.minutes), x, b); } return; } }
                self.a.when.clear();
            }
            Some(Field::Note) => { self.a.note_text.insert("\n"); self.typed(); }
            Some(Field::NoteTitle) => { self.rename_note(); self.a.focus = Some(Field::Note); }
            Some(Field::ClientId) => self.a.focus = Some(Field::ClientSecret),
            Some(Field::ClientSecret) => self.act(Act::DiscordLogin, x, b),
            Some(Field::Chat) => self.chat_send(),
            Some(Field::Pass) => self.act(Act::CalLogin, x, b),
            Some(f @ (Field::Plan | Field::Feed)) => self.planned(f),
            Some(Field::DeckName) => self.a.focus = Some(Field::DeckValue),
            Some(Field::ProfileName) => self.a.focus = None,
            Some(Field::DeckValue) if !self.a.space_found.is_empty() => self.act(Act::SpaceAdd(0), x, b),
            Some(Field::DeckValue) => self.a.focus = None,
            Some(Field::SortName) => self.sort_named(),
            None => {}
        }
        self.dirty();
    }
    /// Tâche modifiée. Effacée entre-temps : elle est recréée.
    fn change(&mut self, id: u64, (q, every): (crate::core::quick::Quick, String)) {
        let Some(t) = self.a.todos.iter_mut().find(|t| t.id == id) else { self.add((q, every)); return };
        let (text, prio) = crate::core::quick::prio(&q.text);
        (t.due, t.text, t.min, t.prio, t.rung) = (crate::core::quick::kept(t.due, q.due), text, q.min, prio, false);
        if !every.is_empty() { t.every = every; }
        self.save();
    }
    fn add(&mut self, (mut q, every): (crate::core::quick::Quick, String)) {
        let (text, prio) = crate::core::quick::prio(&q.text);
        q.text = text;
        let id = self.a.todos.iter().map(|t| t.id).max().unwrap_or(0) + 1;
        self.a.todos.push(Todo { id, text: q.text, due: q.due, min: q.min, done: false, rung: false, on: None, prio, every });
        self.save();
    }
    /// Une tâche qui se répète, une fois faite, laisse la suivante.
    fn again(&mut self, id: u64) {
        let today = self.a.now.day;
        let Some(t) = self.a.todos.iter_mut().find(|t| t.id == id && t.done && !t.every.is_empty()) else { return };
        let (rule, due) = (std::mem::take(&mut t.every), t.due.unwrap_or(today));
        if let Some(d) = crate::core::ical::next(&rule, due, due.max(today.add(-1))) { let q = crate::core::quick::Quick { text: t.text.clone(), due: Some(d), min: t.min }; self.add((q, rule)); }
    }
    fn find(&mut self, ask: bool) {
        let q = self.a.search.text.trim().to_string();
        if q.is_empty() { self.a.found.clear(); self.files.clear(); return; }
        if ask { self.files.clear(); if q.chars().count() > 1 { let _ = self.work.files.send(q.clone()); } }
        let mut o = vec![];
        if let Some(v) = calc::answer(&q) { o.push(Found::Calc(v)); }
        let low = q.to_lowercase();
        if let Some(m) = ["minuteur ", "timer "].iter().find_map(|p| low.strip_prefix(p)).and_then(|m| m.trim_end_matches("min").trim().parse::<u32>().ok()).filter(|m| (1..=600).contains(m)) { o.push(Found::Timer(m)); }
        if q.chars().count() > 3 && "chronomètre".starts_with(&low.replace("metre", "mètre")) { o.push(Found::Chrono); }
        let mut pins = vec![];
        bar::flat(&self.a.cfg.pins, &mut pins);
        let mut l: Vec<(u32, String, String)> = pins.into_iter().map(|p| (p.name, p.path)).chain(self.a.index.iter().cloned()).map(|(n, p)| (score(&n, &q), n, p)).filter(|x| x.0 > 0).collect();
        l.sort_by_key(|x| std::cmp::Reverse(x.0));
        let mut seen = vec![];
        for (_, name, path) in l { let k = name.to_lowercase(); if seen.contains(&k) { continue; } seen.push(k); o.push(Found::App { name, path }); if seen.len() == 6 { break; } }
        // ce qui est dans AyBar : réglages, tâches, notes
        let mut l: Vec<(u32, Found)> = PLACES.iter().map(|(n, words, a)| (score(n, &q).max(score(words, &q)), Found::Place(n.to_string(), a.clone()))).collect();
        l.extend(self.a.cfg.profiles.iter().filter(|p| p.id != self.a.cfg.profile).map(|p| (score(&p.name, &q).max(score("profil barre mode", &q)), Found::Place(format!("Passer à {}", p.name), Act::Profile(p.id.clone())))));
        l.extend(self.a.open_todos().into_iter().map(|t| (score(&t.text, &q), Found::Task(t.text.clone(), t.when(self.a.now.day)))));
        l.extend(self.a.notes.iter().map(|n| (score(&n.title, &q), Found::Note(n.path.clone(), n.title.clone()))));
        l.retain(|x| x.0 > 0 && q.chars().count() > 2);
        l.sort_by_key(|x| std::cmp::Reverse(x.0));
        o.extend(l.into_iter().take(4).map(|x| x.1));
        o.extend(self.files.iter().take(14).cloned());
        if quick(&q, self.a.now).due.is_some() { o.push(Found::Todo(q.clone())); }
        // une vraie question passe devant tes fichiers ; sinon, Gemini puis le web viennent à la fin
        let asked = q.contains('?') || q.split_whitespace().count() > 3;
        if asked && o.iter().all(|f| matches!(f, Found::File { .. })) { o.insert(0, Found::Ask(q.clone())); o.push(Found::Web(q)); } else {
            // une adresse n'est pas une question
            let site = q.contains('.') && !q.contains(' ');
            let l = [Found::Ask(q.clone()), Found::Web(q)];
            if site { o.extend(l.into_iter().rev()); } else { o.extend(l); }
        }
        self.a.found = o;
    }

    // ---------- actions ----------
    pub fn act(&mut self, act: Act, x: i32, bar: usize) {
        let ask = |s: &Core, a| { let _ = s.work.ask.send(a); };
        let gone = match &act { Act::Unpin(_) => "App retirée", Act::Arrange => "Barre refaite", Act::DeleteFolder(_) => "Dossier supprimé", Act::TodoDel(_) => "Tâche supprimée", Act::TodoSweep => "Tâches effacées", Act::AlarmDel(_) => "Réveil supprimé", Act::FeedDel(_) => "Calendrier retiré", Act::TeamDel(_) => "Équipe retirée", Act::DeckDel(_) => "Raccourci supprimé", Act::PostitClear => "Pense-bête effacé", _ => "" };
        if !gone.is_empty() { self.a.keep(gone, 8., false); }
        match act {
            Act::None | Act::Scroll(_) | Act::Slide(_) => {}
            Act::Close => self.close(),
            Act::Stick => self.stick(),
            Act::Open(p) => { let from = self.pop.as_ref().map(|p| p.x).unwrap_or(x); self.open(p, from, bar) }
            Act::App(k) => { self.close(); self.app(&k); }
            Act::Run(p) => { self.close(); let k = apps::key_of(&p); let n = self.a.wins_of(&k).len(); if apps::run(&p, false) { self.a.hop.insert(k, (self.a.clock, n)); } }
            Act::RunArgs(p, o) => { self.close(); apps::run_args(&p, &o); }
            Act::RunAdmin(p) => { self.close(); apps::run(&p, true); }
            Act::Reveal(p) => { self.close(); apps::reveal(&p); }
            Act::OpenUrl(u) => { self.close(); apps::run(&u, false); }
            Act::Focus(Field::Note | Field::Postit | Field::Idea) => {} // posé dès l'appui, au bon endroit
            Act::Focus(f) => { self.a.focus = Some(f); if let Some(e) = self.edit() { e.end(true, false); } }
            Act::Pin(path, name) => { self.a.cfg.pins.push(Pin::App(PinApp { path, name })); self.pins_changed(); self.close(); }
            Act::Unpin(k) => { Core::take(&mut self.a.cfg.pins, &k); self.pins_changed(); self.close(); }
            Act::MoveTo(path, f) => {
                let name = self.name_of(&path);
                let p = Core::take(&mut self.a.cfg.pins, &apps::key_of(&path)).unwrap_or(Pin::App(PinApp { path, name }));
                match f.and_then(|f| self.a.cfg.folder(&f)) { Some(f) => f.apps.push(p), None => self.a.cfg.pins.push(p) }
                self.pins_changed();
                self.close();
            }
            Act::NewFolder(path) => self.new_folder(&path, None, x, bar),
            Act::Rename(id) => {
                let n = self.a.cfg.folder(&id).map(|f| f.name.clone()).unwrap_or_default();
                if self.pop.as_ref().is_none_or(|p| p.p != Panel::Folder(id.clone())) { let from = self.pop.as_ref().map(|p| p.x).unwrap_or(x); self.open(Panel::Folder(id), from, bar); }
                self.a.rename.set(&n);
                self.a.rename.all();
                self.a.focus = Some(Field::Name);
                self.a.editing = true;
            }
            Act::FolderDone => { self.a.focus = Some(Field::Name); self.enter(); }
            Act::Everything => self.get_everything(),
            Act::NameApp(k, own) => {
                if self.pop.as_ref().is_some_and(|p| matches!(p.p, Panel::Name(..))) { self.enter(); return; }
                let from = self.pop.as_ref().map(|p| p.x).unwrap_or(x);
                self.a.rename.set(&self.a.named(&k, &own));
                self.a.rename.all();
                self.open(Panel::Name(k, own), from, bar);
                self.a.focus = Some(Field::Name);
            }
            Act::NameReset => { if let Some(Pop { p: Panel::Name(k, _), .. }) = &self.pop { self.a.cfg.names.remove(k); } self.pins_changed(); self.close(); }
            Act::Color(id, c) => { if let Some(f) = self.a.cfg.folder(&id) { f.color = c; } self.a.hue = None; self.pins_changed(); }
            Act::Hue(id) => { self.a.hue = if self.a.hue.is_some() { None } else { Some(id) }; }
            Act::DeleteFolder(id) => self.drop_folder(&id),
            Act::CloseApp(k) => { for w in self.a.wins_of(&k) { wins::close(w.hwnd); } self.close(); }
            Act::KillApp(k) => { for w in self.a.wins_of(&k) { wins::kill(wins::pid(w.hwnd)); } self.close(); }
            Act::ArrangeAsk => {
                let l = vec![Item { icon: ' ', label: "Remplace tes apps et tes tuiles".into(), act: Act::None, danger: false }, Item { icon: ic::SPARKLE, label: "Refaire ma barre".into(), act: Act::Arrange, danger: false }, Item { icon: ic::X, label: "Garder la mienne".into(), act: Act::Close, danger: false }];
                let from = self.pop.as_ref().map(|p| p.x).unwrap_or(x);
                self.open(Panel::Menu(l), from, bar);
            }
            Act::Arrange => { self.close(); self.a.arranging = true; crate::sys::worker::arrange(&self.work); }
            Act::KillAsk(k) => {
                let l = vec![Item { icon: ' ', label: "Ce qui n'est pas enregistré sera perdu".into(), act: Act::None, danger: false }, Item { icon: ic::POWER, label: "Forcer l'arrêt".into(), act: Act::KillApp(k), danger: true }];
                let from = self.pop.as_ref().map(|p| p.x).unwrap_or(x);
                self.open(Panel::Menu(l), from, bar);
            }
            Act::Window(h) => { self.tip = None; self.hover = None; wins::show(h); }
            Act::CloseWindow(h) => wins::close(h),
            Act::Result(i) => {
                let Some(f) = self.a.found.get(i).cloned() else { return };
                self.close();
                match f {
                    Found::App { path, .. } => self.act(Act::Run(path), x, bar),
                    Found::File { name, dir, .. } => { apps::run(&format!("{}\\{name}", dir.trim_end_matches('\\')), false); }
                    Found::Calc(v) => shell::copy(&v.replace('\u{202f}', "")),
                    Found::Timer(m) => self.act(Act::Timer(m), x, bar),
                    Found::Chrono => self.act(Act::Chrono, x, bar),
                    Found::Todo(s) => if !self.add_alarm(&s) { self.add(every(&s, self.a.now)); }
                    Found::Note(p, _) => { self.open(Panel::Notes, x, bar); self.act(Act::NoteOpen(p), x, bar); }
                    Found::Task(..) => self.open(Panel::Todos, x, bar),
                    Found::Place(_, a) => self.act(a, x, bar),
                    Found::Ask(q) => { apps::run(&format!("https://www.google.com/search?udm=50&q={}", crate::sys::http::enc(&q)), false); }
                    Found::Web(q) => { apps::run(&format!("https://www.google.com/search?q={}", crate::sys::http::enc(&q)), false); }
                }
            }
            Act::Tour(on) => self.a.tour = on,
            Act::Want(id) => {
                let l = crate::core::setup::group(&id);
                let (on, several) = (!l.iter().any(|t| self.a.cfg.uses(t)), self.a.screens.len() > 1);
                for t in l { crate::core::setup::want(&mut self.a.cfg, t, on, several); }
                self.save();
            }
            Act::News(i) => self.a.news = (self.a.news != Some(i)).then_some(i),
            Act::OldNews => { self.a.old_news = !self.a.old_news; self.a.news = None; }
            Act::Tab(i) => { self.a.tab = i; if self.pop.as_ref().is_none_or(|p| p.p != Panel::Settings) { let from = self.pop.as_ref().map(|p| p.x).unwrap_or(x); self.open(Panel::Settings, from, bar); } }
            Act::Media(d) => { if d == 0 { if let Some(m) = &mut self.a.media { m.playing = !m.playing; } } ask(self, Ask::Media(d)); }
            Act::MediaFrom(id) => ask(self, Ask::Source(id)),
            Act::MediaShow => {
                let w = self.a.media.as_ref().and_then(|m| self.a.wins.iter().find(|w| crate::app::plays(&m.app, &w.exe) || crate::app::plays(&m.app, &w.app))).map(|w| w.hwnd);
                self.close();
                if let Some(w) = w { wins::show(w); }
            }
            Act::Mute => { self.a.audio.mute = !self.a.audio.mute; ask(self, Ask::Mute(false)); }
            Act::MicMute => { self.a.audio.mic_mute = !self.a.audio.mic_mute; ask(self, Ask::Mute(true)); }
            Act::MixMute(i) => { if let Some(m) = self.a.audio.mix.get_mut(i) { m.mute = !m.mute; let p = m.path.clone(); ask(self, Ask::AppMute(p)); } }
            Act::Timer(_) | Act::Focus25 | Act::FocusSkip | Act::Chrono | Act::Lap | Act::TimerAdd(_) | Act::TimerToggle | Act::TimerStop | Act::ClockTab(_) | Act::Dial(_) | Act::Step(..) | Act::AlarmEdit(_) | Act::AlarmSave | Act::AlarmCancel | Act::AlarmRepeat(_) => self.timer_act(act),
            Act::RingStop => self.stop_ring(),
            Act::Todo(id) => { if let Some(t) = self.a.todos.iter_mut().find(|t| t.id == id) { t.done = !t.done; t.on = t.done.then_some(self.a.now.day); } self.again(id); let n = self.a.todos.len(); if n > 200 { if let Some(i) = self.a.todos.iter().position(|t| t.done && t.on != Some(self.a.now.day)) { self.a.todos.remove(i); } } self.save(); }
            Act::TodoDel(id) => { self.a.todos.retain(|t| t.id != id); self.save(); }
            Act::Month(d) => self.a.month = self.a.month.add_months(d),
            Act::Day(d) if self.pop.as_ref().is_some_and(|p| p.p == Panel::Time) => self.a.use_day = d,
            Act::Day(d) => { self.a.day = d; self.a.month = d; }
            Act::Clip(i) => { ask(self, Ask::ClipPut(i.to_string())); self.close(); }
            Act::ClipClear => ask(self, Ask::ClipClear),
            Act::Kill(pid) => {
                // deux temps : un clic de trop ne ferme rien
                if let Some(p) = self.a.stats.procs.iter().find(|p| p.pid == pid).cloned() {
                    let k = apps::norm(&p.path);
                    let mut l = vec![Item { icon: ' ', label: format!("Fermer {} ?", p.name), act: Act::None, danger: false }];
                    if !self.a.wins_of(&k).is_empty() { l.push(Item { icon: ic::X, label: "Fermer normalement".into(), act: Act::CloseApp(k.clone()), danger: false }); l.push(Item { icon: ic::POWER, label: "Forcer l'arrêt".into(), act: Act::KillApp(k), danger: true }); }
                    else { l.push(Item { icon: ic::CHART_BAR, label: "Ouvrir le Gestionnaire des tâches".into(), act: Act::Run("taskmgr.exe".into()), danger: false }); }
                    let from = self.pop.as_ref().map(|p| p.x).unwrap_or(x);
                    self.open(Panel::Menu(l), from, bar);
                }
            }
            Act::Set(k, v) => self.set(k, v),
            Act::Gauge(id) => { if let Some(at) = self.edit_at(bar) { self.a.cfg.flip_gauge(at, &id); } self.rewatch(); self.save(); }
            Act::PlaceKeep(_) | Act::PlaceForget(_) | Act::PlaceSel(_) | Act::PlaceTo(_) | Act::PlaceAll | Act::PlaceMap | Act::PlaceImport => self.place_act(act),
            Act::Side(id, to) => {
                if let Some(at) = self.edit_at(bar) {
                    let l = self.a.cfg.edit_tiles((at != (0, 0)).then_some(at));
                    // du côté d'où elle vient : à droite, juste avant le son
                    let from = config::blocks(l).iter().position(|b| b.contains(&id)).unwrap_or(1);
                    config::place(l, &id, to, if from < to { 0 } else { usize::MAX });
                }
                self.save();
                self.close();
            }
            Act::Relay(on) => { self.a.cfg.relay = Some(on); self.save(); }
            Act::DeckBar(id) => {
                if let Some(at) = self.edit_at(bar) {
                    self.a.cfg.flip_deck(at, &id);
                    // sans sa tuile, un raccourci ne se verrait pas
                    let t = self.a.cfg.edit_tiles((at != (0, 0)).then_some(at));
                    if !t.iter().any(|t| t == "deck") { let i = t.iter().position(|t| t == "apps").map_or(t.len(), |i| i + 1); t.insert(i, "deck".into()); }
                }
                self.save();
                self.close();
            }
            Act::Small(id) => { if let Some(at) = self.edit_at(bar) { self.a.cfg.flip_small(at, &id); } self.save(); self.close(); }
            Act::TileSize(t, n) => { if let Some(at) = self.edit_at(bar) { self.a.cfg.set_size(at, &t, n); } self.save(); self.close(); }
            Act::SmallAt(i) => {
                let at = self.tile_edit().unwrap_or_default();
                let id = TILES[i].0;
                if config::GRAND.contains(&id) { let n = self.a.cfg.size_at(at, id); self.a.cfg.set_size(at, id, (n + 1) % 3); } else { self.a.cfg.flip_small(at, TILES[i].0); }
                self.save();
            }
            Act::Tile(i) => { let id = TILES[i].0; let at = self.tile_edit(); let l = self.a.cfg.edit_tiles(at); if l.iter().any(|t| t == id) { l.retain(|t| t != id); } else { config::place(l, id, config::block_of(id), usize::MAX); } self.save(); }
            Act::TileScreen(i) => self.a.tile_screen = i,
            Act::TileSame => { if let Some(at) = self.tile_at() { if at == config::RELAY { self.a.cfg.reset_relay(); } else { self.a.cfg.follow_main(at); } self.save(); } }
            Act::TileMove(i, d) => { let at = self.tile_edit(); config::nudge(self.a.cfg.edit_tiles(at), TILES[i].0, d); self.save(); }
            Act::Desktop => { self.close(); shell::keys(&[VK_LWIN.0, VK_D.0]); }
            Act::TaskView => { self.close(); shell::keys(&[VK_LWIN.0, VK_TAB.0]); }
            Act::Notifs => { self.close(); shell::keys(&[VK_LWIN.0, if shell::build().parse::<u32>().is_ok_and(|b| b < 22000) { VK_A } else { VK_N }.0]); }
            Act::ThemeWin => { let d = !self.a.dark(); shell::set_dark(d); self.a.dark_win = d; if self.a.cfg.mode != "auto" { self.a.cfg.mode = "auto".into(); self.save(); } }
            Act::Tray(k) => { self.close(); let _ = crate::sys::tray::click(&k, crate::sys::tray::Button::Left); }
            Act::Awake => { (self.a.awake, self.a.awake_until) = (!self.a.awake, 0); shell::awake(self.a.awake, self.more.stay); }
            Act::AwakeFor(m) => { (self.a.awake, self.a.awake_until) = (m > 0, if m == 0 || m == u32::MAX { 0 } else { crate::sys::ai::unix() + m as i64 * 60 }); shell::awake(self.a.awake, self.more.stay); self.close(); }
            Act::AwakeAsk => {
                let it = |icon, label: &str, m| Item { icon, label: label.into(), act: Act::AwakeFor(m), danger: false };
                let mut l = vec![Item { icon: ' ', label: "Garder l'écran allumé".into(), act: Act::None, danger: false }, it(ic::TIMER, "30 minutes", 30), it(ic::TIMER, "1 heure", 60), it(ic::TIMER, "2 heures", 120), it(ic::COFFEE, "Sans limite", u32::MAX)];
                if self.a.awake { l.push(it(ic::MOON, "Revenir à la veille normale", 0)); }
                let from = self.pop.as_ref().map(|p| p.x).unwrap_or(x);
                self.open(Panel::Menu(l), from, bar);
            }
            Act::TodoEdit(id) => {
                let Some(t) = self.a.todos.iter().find(|t| t.id == id).cloned() else { return };
                if self.pop.as_ref().is_none_or(|p| p.p != Panel::Todos) { let from = self.pop.as_ref().map(|p| p.x).unwrap_or(x); self.open(Panel::Todos, from, bar); }
                let day = t.due.map(|d| format!(" {}/{:02}", d.d, d.m)).unwrap_or_default();
                let hour = t.min.map(|m| format!(" {}h{:02}", m / 60, m % 60)).unwrap_or_default();
                self.a.todo.set(&format!("{}{day}{hour}{}", t.text, ["", " !", " !!"][t.prio.min(2) as usize]));
                (self.a.todo_edit, self.a.focus) = (Some(id), Some(Field::Todo));
            }
            Act::TodoPrio(id, n) => { if let Some(t) = self.a.todos.iter_mut().find(|t| t.id == id) { t.prio = n; } self.save();
                // depuis le menu du clic droit : retour à la liste
                if self.pop.as_ref().is_none_or(|p| p.p != Panel::Todos) { let from = self.pop.as_ref().map(|p| p.x).unwrap_or(x); self.open(Panel::Todos, from, bar); }
                self.a.todo_pick = None;
            }
            Act::TodoPick(id) => self.a.todo_pick = if self.a.todo_pick == Some(id) { None } else { Some(id) },
            Act::TodoMark => { let s = crate::core::quick::mark(&self.a.todo.text); self.a.todo.set(&s); self.a.focus = Some(Field::Todo); }
            Act::TodoSweep => { self.a.todos.retain(|t| !t.done); self.save(); }
            Act::ClipPin(i) => { if let Some(Clip::Text(s)) = self.a.clips.as_ref().and_then(|l| l.get(i)) { let l = self.a.cfg.clips.get_or_insert_default(); if !l.contains(s) { l.insert(0, s.clone()); l.truncate(30); } } self.save(); }
            Act::ClipUnpin(i) => { if let Some(l) = self.a.cfg.clips.as_mut().filter(|l| i < l.len()) { l.remove(i); } self.save(); }
            Act::ClipKept(i) => { if let Some(s) = self.a.cfg.clips.as_ref().and_then(|l| l.get(i)) { shell::copy(s); } self.close(); }
            Act::ClipDel(i) => { if let Some(l) = self.a.clips.as_mut().filter(|l| i < l.len()) { l.remove(i); } ask(self, Ask::ClipDel(i)); }
            Act::Lock => { self.close(); shell::lock(); }
            Act::Sleep => { self.close(); shell::sleep(); }
            Act::Restart | Act::Shutdown => {
                let on = act == Act::Restart;
                let l = vec![Item { icon: ' ', label: if on { "Redémarrer le PC ?" } else { "Éteindre le PC ?" }.into(), act: Act::None, danger: false }, Item { icon: if on { ic::ARROW_CLOCKWISE } else { ic::POWER }, label: if on { "Redémarrer maintenant" } else { "Éteindre maintenant" }.into(), act: Act::Set("power", on.to_string()), danger: true }, Item { icon: ic::X, label: "Annuler".into(), act: Act::Close, danger: false }];
                let from = self.pop.as_ref().map(|p| p.x).unwrap_or(x);
                self.open(Panel::Menu(l), from, bar);
            }
            Act::Quit => self.quit = true,
            _ => self.more(act, x, bar),
        }
        self.dirty();
    }
    fn name_of(&self, path: &str) -> String {
        self.pin_name(path).or_else(|| self.a.slots.iter().find_map(|s| match s { Slot::App { path: p, name, .. } if p == path => Some(name.clone()), _ => None })).or_else(|| self.a.index.iter().find(|x| x.1 == path).map(|x| x.0.clone())).unwrap_or("App".into())
    }
    /// Écran dont on règle les tuiles ; aucun pour le principal.
    fn tile_at(&self) -> Option<(i32, i32)> {
        if self.a.tile_screen == self.a.screens.len() && self.a.screens.len() > 1 && self.a.cfg.all_screens { return Some(config::RELAY); }
        self.a.screens.get(self.a.tile_screen).filter(|s| !s.main && self.a.cfg.all_screens)
            .map(|s| s.at)
    }
    /// Pareil, avant un changement : la barre de relais devient la tienne.
    fn tile_edit(&mut self) -> Option<(i32, i32)> {
        let at = self.tile_at();
        if at == Some(config::RELAY) { let s = self.a.screens.iter().find(|s| !s.main).map_or((0, 0), |s| s.at); self.a.cfg.own_relay(s); }
        at
    }
    /// Barre dont suivre les choix sur cet écran, en ce moment.
    fn look_at(&self, b: &Bar) -> (i32, i32) { self.a.cfg.look((b.screen.left, b.screen.top), false, self.a.relay_seen()).1 }
    fn edit_at(&mut self, bar: usize) -> Option<(i32, i32)> {
        let b = self.bars.get(bar)?;
        let at = (b.screen.left, b.screen.top);
        if !(self.a.relay_seen() && at != (0, 0) && self.a.cfg.relay != Some(false)) { return Some(at); }
        self.a.cfg.own_relay(at);
        Some(config::RELAY)
    }
    fn set(&mut self, k: &str, v: String) {
        let on = v == "oui";
        let c = &mut self.a.cfg;
        let mut again = false;
        match k {
            "mode" => c.mode = v, "accent" => { c.accent = v; self.wall_at = Instant::now(); self.next = Instant::now(); } "fx" => c.fx = v,
            "size" => { c.size = v; again = true; } "top" => { c.top = on; again = true; } "stretch" => { c.stretch = on; again = true; } "screens" => { c.all_screens = on; again = true; } "autohide" => { c.autohide = on; again = true; }
            "winkey" => c.winkey = on, "seconds" => c.seconds = on, "ring_leds" => c.ring_leds = on, "everything" => { c.everything = on; if on { (c.everything_asked, self.every_at) = (false, Instant::now()); } } "game" => { c.game = on; if !on { self.calm(); } } "recap" => c.recap = on, "got" => { c.got = on; if !on { self.a.got.clear(); } } "rain" => { c.rain = on; self.wx_at = Instant::now(); } "morning" => c.morning = on, "obs_alert" => c.obs_alert = on, "stream" => { c.stream = on; self.stream_look(); self.save(); return; } "pods_pause" => c.pods_pause = on, "ai_solo" => c.ai_solo = on, "ai_chain" => c.ai_chain = on, "no_spoil" => { c.no_spoil = on; self.a.score.clear(); } "ai_alert" => c.ai_alert = if on { 80 } else { 0 },
            "login" => { c.login = on; shell::set_login(on); }
            "replace" => { if on && self.a.v1 { return; } c.replace = on; self.taskbar(); again = true; }
            "cinema" => c.cinema = on, "film" => { c.film = v; }
            "power" => { shell::power(v == "true"); return; }
            _ => {}
        }
        if again { let (p, x, b) = match &self.pop { Some(p) => (Some(p.p.clone()), p.x, p.bar), None => (None, 0, 0) }; self.screens(); if let Some(q) = &mut self.pop { q.v.scale = self.bars[b.min(self.bars.len() - 1)].v.scale; q.v.dirty = true; } let _ = (p, x); }
        self.save();
    }
    /// Range tout : la barre de Windows revient, l'espace est rendu, les réglages sont écrits.
    /// `off` : Windows s'arrête.
    pub fn end(&mut self, off: bool) {
        self.save_now();
        self.end_note();
        self.evening_end();
        self.space_end();
        self.profile_end();
        self.rules_end();
        self.desk_end();
        self.solo_end();
        self.end_dawn();
        for b in &self.bars { if b.reserved > 0 { shell::release(b.v.h.0 as isize); } }
        if let Some(s) = self.taskbar.take() { shell::show_taskbar(s);
            // à l'arrêt, sa barre est peut-être déjà partie : l'état d'avant reste noté pour le prochain lancement
            if !off { self.a.cfg.taskbar = None; config::later(&config::dir().join("reglages.json"), &self.a.cfg); } }
        config::flush();
        // écran choisi jamais confirmé : on ne redémarre pas dans le noir
        if self.unsure() { crate::sys::display::run(crate::sys::display::Do::Back); }
        self.bars.clear();
        unsafe { let _ = DestroyWindow(self.hub); }
        crate::sys::log("AyBar fermé");
    }
}
