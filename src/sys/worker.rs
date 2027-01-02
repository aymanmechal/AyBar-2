//! Fils de fond. Tout ce qui peut attendre (disque, réseau, son, lecteurs) se passe ici ; l'interface reçoit des `Msg`.
use super::{ai, apps, cal, devices, discord, foot, lueur, transit, twitch, audio::Sound, clip, files, media, net, notes, stats, wall, weather};
use crate::{app::*, core::{config::{City, Claude, Playlist}, pods::Pods, foot::{Follow, Team}}, ui::C};
use crate::core::series::{Ep, Show};
use std::sync::mpsc::*;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::*;
use windows::Win32::System::Com::*;
use windows::Win32::UI::WindowsAndMessaging::*;

type Px = (u32, u32, Vec<u8>);
pub enum Msg {
    /// Everything : installation finie, ou `None` pour un simple lancement.
    Everything(Option<Result<(), &'static str>>), GlowSeen(Option<&'static str>, Option<&'static str>), GlowGot(Result<(), &'static str>),
    /// Messages non lus de Discord, par fenêtre.
    Unread(isize, Option<u8>), /// Qui a écrit, lu dans la fenêtre de Discord.
    Senders(Vec<crate::core::badge::Sender>), Transit(transit::Out), Fault(net::Fault), /// Mesures de « Pourquoi ça rame ? » ; vrai : prises pendant un jeu.
    Lag(crate::core::lag::Sample, bool), Cells(Vec<super::power::Cell>), Got(String), /// Papiers : un seul PDF ou allégés, les fichiers donnés, le résultat.
    Papers(bool, Vec<String>, super::paper::Done), /// Apps coupées pour n'entendre que Discord ; `None` : Discord ne fait pas de son.
    Solo(Option<Vec<String>>),
    /// Nouveau volume de ce qui joue ; `None` : lecteur introuvable, et le changement demandé.
    MediaVol(Option<f32>, f32), MediaMuted(Option<bool>), /// Lancée, refusée (`true`) ou introuvable.
    Launched(crate::core::places::Place, Result<(), bool>), DiscordVol(Option<f32>),
    /// Ménage relu, et ce qui vient d'être fait.
    Tidy(crate::core::tidy::State, String), Big(Vec<crate::core::tidy::Big>), Binned(String, bool), Sort(Option<crate::core::sort::Plan>), Read(Result<String, String>),
    /// Écrans branchés ; et si le changement demandé est passé.
    Displays(crate::core::display::Displays, Option<bool>),
    Light(crate::core::light::State), /// Jeu en plein écran reconnu : sa fenêtre.
    Game(isize),
    Arranged(Vec<crate::core::config::Pin>, crate::core::setup::Has),
    Icon(String, Option<Px>), Index(Vec<(String, String)>),
    Audio(Audio), Media(Option<Media>), Art(Option<Px>), Net(Net), Cpu(f32), Ram(f64, f64), Disks(Vec<(String, f64, f64)>), Procs(Vec<Proc>), Battery(Option<(u8, bool)>),
    City(City), Weather(Weather), Ai(Vec<Account>), Wall(Option<C>), Clips(Option<Vec<(String, clip::Raw)>>), /// Recherche, fichiers trouvés, et si Everything prépare encore sa liste.
    Files(String, Option<Vec<files::File>>, bool), Tray(Vec<(String, String, Option<Px>)>), Badge(isize, Option<Px>),
    Cal(cal::State), Voice(discord::State), Twitch(twitch::State), /// Un logiciel de direct est lancé.
    Streaming(bool), /// Séries relues ; trouvées pour cette recherche ; suivie, avec ses dates. Profil de notifications d'avant la soirée.
    Obs(crate::core::obs::State), ObsSaved(Option<String>), Series(Vec<(Show, Vec<Ep>)>), SeriesFound(String, Vec<Show>), Followed(Show, Vec<Ep>), Trending(Vec<String>), Hushed(Option<String>), Notes(notes::Out), Key(super::keys::Key), Recents(Vec<super::recent::Recent>), Playlist(Playlist), Speed(super::speed::Event), Bt(Vec<super::bt::Device>), Ear([bool; 2]), Chat(super::claude::Event), Login(bool), Backup(super::backup::Event), Update(Result<Option<String>, String>), Gpu(devices::Gpu), Lights(Vec<(isize, f32)>), Pods(Option<Pods>), Lueur(lueur::Lueur), Foot(Vec<Follow>), Crest(String, Option<Px>), Teams(String, Option<Vec<Team>>),
}
/// Demandes au fil « système ».
pub enum Ask { Volume(bool, f32), Mute(bool), AppVol(String, f32), AppMute(String), /// Volume de ce qui joue : lecteur, et de combien.
    MediaTurn(String, f32), /// Coupe ou rend le son de ce qui joue.
    MediaMute(String), DiscordTurn(f32), /// Rien que Discord ; avec une liste : rend le son à ces apps.
    Solo(Option<Vec<String>>), Device(String), Media(i32), Source(String), Seek(f32), Watch(Watch), ClipPut(String), ClipDel(usize), ClipClear }
/// Ce que le panneau ouvert a besoin de lire en plus.
#[derive(Clone, Copy, Default, PartialEq)]
pub struct Watch { pub mix: bool, pub net: bool, pub procs: bool, pub gpu: bool, pub clips: bool, pub calm: bool, /// Cacher les infos perso en direct : le guetter de près.
    pub stream: bool }
pub enum Slow { Weather(Option<City>, String), Ai(Vec<Claude>), Wall }
pub enum Match { Follow(Vec<Team>), Find(String) }

pub struct Work { pub ask: Sender<Ask>, pub icons: Sender<Option<String>>, pub slow: Sender<Slow>, pub files: Sender<String>, pub lueur: Sender<Option<lueur::Cmd>>, pub foot: Sender<Match>, pub cal: Sender<cal::Ask>, pub voice: Sender<discord::Ask>, pub twitch: Sender<twitch::Ask>, pub transit: Sender<transit::Ask>, pub notes: Sender<notes::Ask>, pub light: Sender<devices::Light>, pub rx: Receiver<Msg>, out: Out }

#[derive(Clone)]
struct Out { tx: Sender<Msg>, h: isize }
impl Out { fn send(&self, m: Msg) { if self.tx.send(m).is_ok() { unsafe { let _ = PostMessageW(Some(HWND(self.h as _)), WM_APP, WPARAM(0), LPARAM(0)); } } } }

fn thread(f: impl FnOnce() + Send + 'static) { let _ = std::thread::Builder::new().stack_size(512 << 10).spawn(move || { unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); } f() }); }

/// Icônes cachées et pastilles, une fois la barre de Windows remplacée.
pub fn tray(w: &Work) {
    let o = w.out.clone();
    super::tray::start(Box::new(move |e| {
        // Discord : le nombre de messages, en plus de l'image
        let exe = |h: isize| Some(super::windows::exe_of(super::windows::pid(h))).filter(|p| super::badge::ours(p));
        match &e {
            super::tray::Event::Badge(h, p) => if let Some(x) = exe(*h) { o.send(Msg::Unread(*h, p.as_ref().map(|p| super::badge::count(&x, p)))); },
            super::tray::Event::Note(h, s) => { if exe(*h).is_some_and(|x| !super::badge::known(&x)) { o.send(Msg::Unread(*h, Some(crate::core::badge::from_text(s)))); } return; }
            _ => {}
        }
        o.send(match e {
        super::tray::Event::Icons(l) => Msg::Tray(l.into_iter().map(|i| (i.key.clone(), if i.tip.is_empty() { super::stats::nice(&super::tray::app_of(&i)) } else { i.tip.clone() }, i.px)).collect()),
            super::tray::Event::Badge(h, p) => Msg::Badge(h, p),
            super::tray::Event::Note(..) => return,
        });
    }));
}

/// Qui a écrit : la pastille change un peu avant la liste de Discord, d'où plusieurs lectures.
pub fn senders(w: &Work, h: isize) {
    let o = w.out.clone();
    thread(move || { let mut said = String::new(); for ms in [300, 1200, 3500] {
        std::thread::sleep(Duration::from_millis(ms));
        let l = super::badge::senders(h);
        let n = l.len();
        if n > 0 { o.send(Msg::Senders(l)); }
        let f = if n > 0 { super::badge::faces(h) } else { vec![] };
        // des nombres seulement, jamais un nom
        let s = format!("Discord : {n} non lu(s), {} photo(s)", f.len());
        if s != said { super::log(&s); said = s; }
        for (who, px) in f { o.send(Msg::Crest(format!("dc:{who}"), Some(px))); }
    } });
}
/// Fenêtre cachée derrière une autre : Discord ne la redessine plus, la photo d'un nouveau message n'y est pas encore.
pub fn faces(w: &Work, h: isize) { let o = w.out.clone(); thread(move || for (who, px) in super::badge::faces(h) { o.send(Msg::Crest(format!("dc:{who}"), Some(px))); }); }
pub fn enter(h: isize, who: String) { thread(move || super::badge::enter(h, &who)); }
pub fn net_check(w: &Work) { let o = w.out.clone(); thread(move || o.send(Msg::Fault(net::check()))); }
/// `h` : fenêtre du jeu, ou 0. Une seule mesure à la fois.
pub fn lag(w: &Work, h: isize, wifi: bool, played: bool) {
    let o = w.out.clone();
    thread(move || { let game = if h == 0 { String::new() } else { super::windows::exe_of(super::windows::pid(h)) }; o.send(Msg::Lag(super::lag::sample(ai::unix(), &game, wifi), played)); });
}
pub fn cells(w: &Work) { let o = w.out.clone(); thread(move || o.send(Msg::Cells(super::power::list()))); }
/// Téléchargements qui arrivent, tant qu'AyBar tourne.
pub fn got(w: &Work) { let o = w.out.clone(); thread(move || super::got::watch(|f| o.send(Msg::Got(f)))); }
pub fn papers(w: &Work, join: bool, files: Vec<String>) { let o = w.out.clone(); thread(move || { let r = super::paper::ask(join, &files); super::log(&format!("papiers : {} fichier(s), {}", files.len(), if r.is_ok() { "fait" } else { "pas fait" })); o.send(Msg::Papers(join, files, r)); }); }
pub fn net_again(name: String) { thread(move || net::again(&name)); }
/// Fichiers récents, pour le prochain clic droit.
pub fn recents(w: &Work) { let o = w.out.clone(); thread(move || o.send(Msg::Recents(super::recent::list()))); }
/// Appareils Bluetooth ; avec `link`, relie ou coupe d'abord, puis relit deux fois : la réponse prend quelques secondes.
pub fn bluetooth(w: &Work, link: Option<(String, bool)>) {
    let o = w.out.clone();
    thread(move || {
        let n = if let Some((id, on)) = link { super::bt::link(&id, on); 2 } else { 0 };
        for _ in 0..n { std::thread::sleep(Duration::from_secs(3)); o.send(Msg::Bt(super::bt::list())); }
        if n == 0 { o.send(Msg::Bt(super::bt::list())); }
    });
}
pub fn ears(w: &Work, keep: std::sync::Arc<std::sync::atomic::AtomicBool>) { let o = w.out.clone(); devices::ears(keep, move |e| o.send(Msg::Ear(e))); }
/// Une question du petit chat : compte, texte, discussion à reprendre.
pub fn chat(w: &Work, who: std::path::PathBuf, model: String, text: String, id: String) { let o = w.out.clone(); thread(move || super::claude::ask(&who, &model, &text, &id, |e| o.send(Msg::Chat(e)))); }
pub fn login(w: &Work, who: std::path::PathBuf) { let o = w.out.clone(); thread(move || { let ok = super::claude::login(&who); o.send(Msg::Login(ok)); }); }
/// Relance la session de ces comptes, puis relit les limites.
pub fn wake(w: &Work, who: Vec<std::path::PathBuf>, all: Vec<Claude>) { let o = w.out.clone(); thread(move || { for d in &who { let ok = super::claude::wake(d); super::log(if ok { "Claude : session relancée" } else { "Claude : session pas relancée" }); } o.send(Msg::Ai(ai::load(&all, true))); }); }
/// Les fenêtres de fichiers de Windows bloquent leur fil.
pub fn backup(w: &Work, d: super::backup::Do) { let o = w.out.clone(); let _ = std::thread::Builder::new().spawn(move || { unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); } if let Some(e) = super::backup::run(d) { o.send(Msg::Backup(e)); } }); }
/// Copie du jour des réglages, tâches, réveils et notes.
pub fn copies(d: crate::core::time::Day) { thread(move || crate::core::config::keep_copies(&crate::core::config::dir(), &format!("{:04}-{:02}-{:02}", d.y, d.m, d.d))); }
/// Cherche une nouvelle version et la met en place.
pub fn update(w: &Work) { let o = w.out.clone(); thread(move || o.send(Msg::Update(super::install::update()))); }
/// Installe Everything, ou le lance.
pub fn everything(w: &Work, install: bool) { let o = w.out.clone(); thread(move || { let r = if install { Some(super::everything::install()) } else { super::everything::start(); std::thread::sleep(Duration::from_secs(3)); None }; o.send(Msg::Everything(r)); }); }
/// Cherche du matériel à LED, puis un logiciel de marque déjà lancé.
pub fn glow_look(w: &Work) { let o = w.out.clone(); thread(move || o.send(Msg::GlowSeen(super::glow::found(), super::glow::rival()))); }
pub fn glow_get(w: &Work) { let o = w.out.clone(); thread(move || o.send(Msg::GlowGot(super::glow::install()))); }
/// Met des fenêtres à leur place. Hors du fil de l'interface : une app bloquée ne bloque pas la barre.
pub fn place(l: Vec<(isize, crate::core::places::Place, bool)>) { thread(move || for (h, p, new) in l { super::places::apply(h, &p, new); }); }
/// Alléger ce PC : fait un changement s'il y en a un, puis relit tout.
pub fn light(w: &Work, f: impl FnOnce() + Send + 'static) { let o = w.out.clone(); thread(move || { f(); o.send(Msg::Light(super::light::read())); }); }
pub fn sort(w: &Work, keep: Vec<String>) { let o = w.out.clone(); thread(move || o.send(Msg::Sort(Some(super::sort::look(&keep).unwrap_or_default())))); }
pub fn big(w: &Work, keep: Vec<String>) { let o = w.out.clone(); thread(move || o.send(Msg::Big(super::big::list(&keep)))); }
pub fn bin(w: &Work, p: String) { let o = w.out.clone(); thread(move || { let ok = super::big::bin(&p); o.send(Msg::Binned(p, ok)); }); }
/// Une seule zone à la fois.
pub fn read(w: &Work) {
    static ON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if ON.swap(true, std::sync::atomic::Ordering::SeqCst) { return; }
    let o = w.out.clone();
    thread(move || { let r = super::ocr::pick(); ON.store(false, std::sync::atomic::Ordering::SeqCst); if let Some(r) = r { o.send(Msg::Read(r)); } });
}
/// Ménage : fait ce qui est demandé, puis relit tout.
pub fn tidy(w: &Work, keep: Vec<String>, f: impl FnOnce(&[String]) -> String + Send + 'static) { let o = w.out.clone(); thread(move || { let s = f(&keep); if !s.is_empty() { super::log(&format!("ménage : {s}")); } o.send(Msg::Tidy(super::tidy::read(&keep), s)); }); }
/// Fenêtre en plein écran : si c'est un jeu, les apps de fond connues passent après lui (`slow`).
pub fn game(w: &Work, h: isize, slow: bool) { let o = w.out.clone(); thread(move || if super::setup::game(&super::windows::exe_of(super::windows::pid(h))) { if !slow { o.send(Msg::Game(h)); return; } let n = super::light::slow(); super::log(&format!("jeu en plein écran : {n} programme(s) de fond en mode économe")); o.send(Msg::Game(h)); }); }
pub fn rest() { thread(super::light::rest); }
/// Range les apps du PC pour la barre toute prête.
pub fn arrange(w: &Work) { let o = w.out.clone(); thread(move || { let (l, has) = super::setup::ready(); o.send(Msg::Arranged(l, has)); }); }
/// Relit ces séries, et l'affiche de celles qui n'en ont pas encore.
pub fn series(w: &Work, l: Vec<(i64, bool)>) {
    let o = w.out.clone();
    thread(move || {
        let mut got = vec![];
        for (id, art) in l {
            let Some(s) = super::series::read(id) else { continue };
            if art { o.send(Msg::Crest(super::series::poster(id), super::series::image(&s.0.image))); }
            got.push(s);
            // TVmaze accepte vingt demandes en dix secondes
            std::thread::sleep(Duration::from_millis(600));
        }
        o.send(Msg::Series(got));
    });
}
/// La liste d'abord, les affiches ensuite.
pub fn series_find(w: &Work, q: String) {
    let o = w.out.clone();
    thread(move || { let l = super::series::search(&q); o.send(Msg::SeriesFound(q, l.clone())); for s in l { o.send(Msg::Crest(super::series::poster(s.id), super::series::image(&s.image))); } });
}
pub fn series_follow(w: &Work, id: i64) { let o = w.out.clone(); thread(move || if let Some((s, l)) = super::series::read(id) { o.send(Msg::Crest(super::series::poster(id), super::series::image(&s.image))); o.send(Msg::Followed(s, l)); }); }
pub fn trending(w: &Work) { let o = w.out.clone(); thread(move || o.send(Msg::Trending(super::series::trending()))); }
pub fn obs(w: &Work) { let o = w.out.clone(); thread(move || o.send(Msg::Obs(super::obs::read()))); }
pub fn obs_save(w: &Work, keys: Vec<u16>) { let o = w.out.clone(); thread(move || o.send(Msg::ObsSaved(super::obs::save(&keys)))); }
pub fn obs_start(w: &Work, profile: String) { let o = w.out.clone(); thread(move || { if !super::obs::start(&profile) { super::log("OBS : introuvable"); } std::thread::sleep(Duration::from_secs(6)); o.send(Msg::Obs(super::obs::read())); }); }
/// Notifications de Windows : coupées, puis rendues.
/// App d'un espace : Windows peut demander l'accord de la personne, l'interface n'attend pas.
pub fn launch(w: &Work, p: crate::core::places::Place, owner: isize) { let o = w.out.clone(); thread(move || { let r = super::apps::launch(&p.path, p.low, owner); o.send(Msg::Launched(p, r)); }); }
pub fn hush(w: &Work) { let o = w.out.clone(); thread(move || o.send(Msg::Hushed(super::quiet::hush()))); }
pub fn unhush(p: String) { thread(move || super::quiet::back(&p)); }
/// Test de débit.
pub fn speed(w: &Work) { let o = w.out.clone(); thread(move || super::speed::run(|e| o.send(Msg::Speed(e)))); }
/// « Mettre au clair » : Claude met parfois trente secondes, les notes continuent de s'enregistrer.
pub fn clarify(w: &Work, p: std::path::PathBuf, t: String, who: std::path::PathBuf) { let o = w.out.clone(); thread(move || { let r = notes::clarify(&t, &who); o.send(Msg::Notes(notes::Out::Clear(p, t, r))); }); }
pub fn display(w: &Work, a: super::display::Do) { let o = w.out.clone(); thread(move || { let (l, ok) = super::display::run(a); o.send(Msg::Displays(l, ok)); }); }
pub fn play(p: Playlist) { thread(move || super::spotify::play(&p)); }
pub fn pin_playlist(w: &Work, uri: String) { let o = w.out.clone(); thread(move || o.send(Msg::Playlist(super::spotify::named(uri)))); }
/// Touche Windows, tant qu'AyBar remplace la barre.
pub fn keys(w: &Work) { let o = w.out.clone(); super::keys::start(move |k| o.send(Msg::Key(k))); }

/// Batterie des AirPods : réponse quelques secondes plus tard.
pub fn pods(w: &Work) { let o = w.out.clone(); devices::pods(move |p| o.send(Msg::Pods(p))); }

/// `h` : fenêtre réveillée à chaque message.
pub fn start(h: isize) -> Work {
    let (tx, rx) = channel();
    let out = Out { tx, h };
    let (ask, ask_rx) = channel();
    let (icons, icons_rx) = channel::<Option<String>>();
    let (slow, slow_rx) = channel();
    let (files_tx, files_rx) = channel::<String>();
    let o = out.clone();
    thread(move || system(ask_rx, o));
    let o = out.clone();
    thread(move || { for p in icons_rx { match p { Some(p) => { let i = apps::pixels(&p, 64); o.send(Msg::Icon(p, i)); } None => o.send(Msg::Index(apps::installed())) } } });
    let o = out.clone();
    thread(move || {
        for s in slow_rx {
            match s {
                Slow::Weather(c, name) => { let c = c.filter(|c| c.lat != 0. || c.lon != 0.).or_else(|| { let c = weather::find(&name)?; o.send(Msg::City(c.clone())); Some(c) }); if let Some(w) = c.and_then(|c| weather::load(&c)) { o.send(Msg::Weather(w)); } }
                Slow::Ai(l) => o.send(Msg::Ai(ai::load(&l, true))),
                Slow::Wall => o.send(Msg::Wall(wall::color())),
            }
        }
    });
    let o = out.clone();
    thread(move || {
        while let Ok(mut q) = files_rx.recv() {
            while let Ok(n) = files_rx.recv_timeout(Duration::from_millis(60)) { q = n; } // seulement la dernière frappe
            loop {
                let l = files::search(&q, 30);
                let wait = l.is_some() && !files::ready();
                o.send(Msg::Files(q.clone(), l, wait));
                if !wait { break; }
                // il prépare sa liste : la même recherche est refaite jusqu'à ce qu'il réponde
                match files_rx.recv_timeout(Duration::from_millis(700)) { Ok(n) => q = n, Err(RecvTimeoutError::Timeout) => {} Err(_) => return }
            }
        }
    });
    let (lueur_tx, lueur_rx) = channel::<Option<lueur::Cmd>>();
    let o = out.clone();
    thread(move || {
        while let Ok(c) = lueur_rx.recv() {
            let mut l = vec![c];
            l.extend(lueur_rx.try_iter());
            // curseur et couleurs : seule la dernière valeur compte
            for i in 0..l.len() { if let Some(c) = &l[i] { let same = |x: &Option<lueur::Cmd>| x.as_ref().is_some_and(|x| std::mem::discriminant(x) == std::mem::discriminant(c)); if !matches!(c, lueur::Cmd::Bright(_) | lueur::Cmd::Color(_)) || !l[i + 1..].iter().any(same) { lueur::send(c); } } }
            o.send(Msg::Lueur(lueur::load()));
        }
    });
    let (cal_tx, cal_rx) = channel();
    let o = out.clone();
    thread(move || { let mut c = cal::Cals::new(); for a in cal_rx { c.ask(a); o.send(Msg::Cal(c.s.clone())); } });
    let (voice, voice_rx) = channel();
    let o = out.clone();
    thread(move || discord::run(voice_rx, move |m| o.send(match m { discord::Out::State(s) => Msg::Voice(s), discord::Out::Face(k, p) => Msg::Crest(k, p) })));
    let (twitch_tx, twitch_rx) = channel();
    let o = out.clone();
    thread(move || twitch::run(crate::core::ids::ids().1, twitch_rx, move |m| o.send(match m { twitch::Out::State(s) => Msg::Twitch(s), twitch::Out::Face(k, p) => Msg::Crest(k, p) })));
    let (transit_tx, transit_rx) = channel();
    let o = out.clone();
    thread(move || transit::run(transit_rx, move |m| o.send(Msg::Transit(m))));
    let (notes_tx, notes_rx) = channel();
    let o = out.clone();
    thread(move || notes::run(notes_rx, move |m| o.send(Msg::Notes(m))));
    let (light, light_rx) = channel();
    let o = out.clone();
    thread(move || devices::lights(light_rx, move |l| o.send(Msg::Lights(l))));
    let (foot_tx, foot_rx) = channel();
    let o = out.clone();
    thread(move || {
        let mut f = foot::Foot::default();
        for m in foot_rx {
            match m {
                Match::Find(q) => { let l = foot::search(&q); o.send(Msg::Teams(q, l)); }
                Match::Follow(t) => {
                    let l = f.read(&t);
                    for (id, px) in f.logos.drain() { o.send(Msg::Crest(id, px)); }
                    o.send(Msg::Foot(l));
                }
            }
        }
    });
    Work { ask, icons, slow, files: files_tx, lueur: lueur_tx, foot: foot_tx, cal: cal_tx, voice, twitch: twitch_tx, transit: transit_tx, notes: notes_tx, light, rx, out }
}

/// N'envoie une valeur que si elle a changé.
fn diff<T: PartialEq + Clone>(old: &mut Option<T>, v: T) -> Option<T> { if old.as_ref() == Some(&v) { None } else { *old = Some(v.clone()); Some(v) } }

fn system(rx: Receiver<Ask>, o: Out) {
    let snd = Sound::new();
    let mut player = media::Player::new();
    let (mut net_m, mut st) = (net::Meter::default(), stats::Meter::default());
    let mut w = Watch::default();
    let (mut la, mut lm, mut ln, mut lb) = (None, None, None, None);
    let mut ids: Vec<String> = vec![];
    let mut n = 0u32;
    let mut gpu: Option<devices::GpuMeter> = None;
    let mut next = Instant::now();
    let (mut live, mut live_at) = (Some(false), Instant::now());
    loop {
        let wait = next.saturating_duration_since(Instant::now());
        match rx.recv_timeout(wait) {
            Ok(a) => {
                match a {
                    Ask::Volume(m, v) => { if let Some(s) = &snd { s.set(m, v); } }
                    Ask::Mute(m) => { if let Some(s) = &snd { s.mute(m); } }
                    Ask::AppVol(p, v) => { if let Some(s) = &snd { s.app(&p, Some(v)); } }
                    Ask::MediaTurn(p, d) => { if let Some(s) = &snd { o.send(Msg::MediaVol(s.turn(&p, d), d)); } }
                    Ask::DiscordTurn(d) => { if let Some(s) = &snd { o.send(Msg::DiscordVol(s.turn("Discord", d))); } }
                    Ask::MediaMute(p) => { if let Some(s) = &snd { o.send(Msg::MediaMuted(s.hush(&p))); } }
                    Ask::Solo(l) => { if let Some(s) = &snd { let r = match l { Some(l) => { s.unsolo(&l); Some(vec![]) } None => s.solo() }; o.send(Msg::Solo(r)); } }
                    Ask::AppMute(p) => { if let Some(s) = &snd { s.app(&p, None); } }
                    Ask::Device(i) => { if let Some(s) = &snd { s.choose(&i); } }
                    Ask::Media(d) => { if let Some(p) = &player { p.act(d); } next = Instant::now() + Duration::from_millis(120); }
                    Ask::Source(id) => { if let Some(p) = &mut player { p.follow(id); } next = Instant::now() + Duration::from_millis(60); }
                    Ask::Seek(s) => { if let Some(p) = &player { p.seek(s); } next = Instant::now() + Duration::from_millis(250); }
                    Ask::Watch(x) => { if x.stream && !w.stream { live_at = Instant::now(); }
                        if x.clips && !w.clips { ids = clips(&o); } w = x; n = 0; next = Instant::now(); }
                    Ask::ClipPut(i) => { if let Some(i) = i.parse::<usize>().ok().and_then(|i| ids.get(i)) { clip::restore(i); } }
                    Ask::ClipDel(i) => { if let Some(i) = ids.get(i) { clip::delete(i); } ids = clips(&o); }
                    Ask::ClipClear => { clip::clear(); ids = clips(&o); }
                }
                if let (false, Some(s)) = (w.calm, &snd) { if let Some(a) = diff(&mut la, s.read(w.mix)) { o.send(Msg::Audio(a)); } }
                continue;
            }
            Err(RecvTimeoutError::Disconnected) => return,
            Err(RecvTimeoutError::Timeout) => {}
        }
        next = Instant::now() + Duration::from_millis(1000);
        // même barre cachée : un direct commence souvent par un jeu
        if live_at <= Instant::now() { live_at = Instant::now() + Duration::from_secs(if w.stream { 5 } else { 30 }); if let Some(x) = diff(&mut live, stats::names().iter().any(|n| crate::core::light::streams(n))) { o.send(Msg::Streaming(x)); } }
        if w.calm { continue; } // barre cachée (jeu en plein écran) : rien à lire
        if let Some(s) = &snd { if let Some(a) = diff(&mut la, s.read(w.mix)) { o.send(Msg::Audio(a)); } }
        if let Some(p) = &mut player {
            let (m, art) = p.read();
            if let Some(a) = art { o.send(Msg::Art(a.map(|x| (x.0, x.1, x.2)))); }
            if let Some(m) = diff(&mut lm, m) { o.send(Msg::Media(m)); }
        } else if n % 30 == 5 { player = media::Player::new(); }
        // la barre se redessine à chaque changement : une seconde sur deux suffit, sauf panneau ouvert
        if w.procs || n % 2 == 0 {
            o.send(Msg::Cpu(st.cpu()));
            let (u, t) = stats::ram();
            o.send(Msg::Ram(u, t));
        }
        if w.net || n % 5 == 0 { if let Some(x) = diff(&mut ln, net_m.read()) { o.send(Msg::Net(x)); } }
        if n % 10 == 0 { if let Some(b) = diff(&mut lb, stats::battery()) { o.send(Msg::Battery(b)); } }
        if n % 30 == 0 { o.send(Msg::Disks(stats::disks())); }
        if w.procs && n % 2 == 0 { o.send(Msg::Procs(st.procs())); }
        // carte graphique : seulement si un panneau ou la barre la montre
        if !(w.procs || w.gpu) { gpu = None; } else if n % 2 == 0 { if let Some(g) = &gpu { o.send(Msg::Gpu(g.read())); } else if n % 30 == 0 { gpu = devices::GpuMeter::new(); } }
        n += 1;
    }
}
fn clips(o: &Out) -> Vec<String> {
    if !clip::enabled() { o.send(Msg::Clips(None)); return vec![]; }
    let l = clip::list();
    let ids = l.iter().map(|x| x.0.clone()).collect();
    o.send(Msg::Clips(Some(l)));
    ids
}
