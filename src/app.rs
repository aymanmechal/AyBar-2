//! État de la barre et liste des actions. Les panneaux lisent `App` pour se dessiner et renvoient des `Act` ; `control.rs` les exécute.
use crate::core::{config::*, ical::Event, foot::{Follow, Team}, paint::{Paint, Pen, Tool}, pods::Pods, time::*, usage::Usage};
use crate::sys::{notes, cal::State as Cals, devices::Gpu, discord::{Ask as Voice, State as VoiceState}, lueur::{Cmd, Lueur}};
use crate::ui::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;

#[derive(Clone, Debug, PartialEq)]
pub enum Panel { Start, Folder(String), Media, Timer, Todos, Agenda, System, Monitor, Ai, Clip, Lueur, Foot, Transit, Twitch, Series, /// Bilan de la semaine, mode soirée.
    Week, Evening, /// Étendre, dupliquer, un seul écran (Win+P).
    Show, /// Vocal en tout petit, clips, jeux, rapport.
    Voice, Obs, Games, Bug, /// Proposer un ajout.
    Idea, /// Météo complète, depuis l'agenda.
    Weather, /// Profils de barre : en créer un, le régler.
    Profiles, Profile(String), Deck, DeckEdit(String), /// Modèles d'espace.
    Spaces, Calendars, Discord, /// Réglages de Discord.
    DiscordSet, Notes, Lighten, Tidy, Sort, Big, Shelf, /// Où s'ouvrent les apps.
    Places, /// Pense-bête : on écrit, rien à enregistrer.
    Postit, Sound, Net, Bluetooth, Chat, Screens, Time, Settings, News, Welcome, /// Renommer une app : clé et nom d'origine.
    Name(String, String), Menu(Vec<Item>) }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Banner { Ring, Undo, /// Ce qui a sonné pendant la veille : gardé jusqu'au clic.
    Missed, Notice, Glow, Next }
/// Tuile qui ouvre ce panneau.
pub fn tile_of(p: &Panel) -> Option<&'static str> { PANELS.iter().find(|x| x.1 == *p).map(|x| x.0) }
pub fn panel_of(t: &str) -> Option<Panel> { PANELS.iter().find(|x| x.0 == t).map(|x| x.1.clone()) }
/// Panneaux qui peuvent rester ouverts : ceux d'une tuile, sauf Démarrer.
pub fn sticks(p: &Panel) -> bool { tile_of(p).is_some_and(|t| t != "start") }
const PANELS: [(&str, Panel); 23] = [
    ("discord-mini", Panel::Voice), ("obs", Panel::Obs),
    ("media", Panel::Media), ("timer", Panel::Timer), ("todos", Panel::Todos), ("foot", Panel::Foot), ("transit", Panel::Transit), ("twitch", Panel::Twitch), ("series", Panel::Series), ("ai", Panel::Ai), ("monitor", Panel::Monitor), ("discord", Panel::Discord), ("time", Panel::Time),
    ("start", Panel::Start), ("deck", Panel::Deck), ("notes", Panel::Postit), ("clip", Panel::Clip), ("tidy", Panel::Tidy), ("lueur", Panel::Lueur), ("sound", Panel::Sound), ("system", Panel::System), ("clock", Panel::Agenda), ("shelf", Panel::Shelf),
];
/// Ligne de menu : icône, texte, action. `Act::None` : titre.
#[derive(Clone, Debug, PartialEq)]
pub struct Item { pub icon: char, pub label: String, pub act: Act, pub danger: bool }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Sl { Game(usize), Evening, Volume, Mic, Hue, Ink, Seek, Glow, Mixer(usize), Voice(usize), Dim, Light(usize), /// Assombrissement de cet écran.
    Shade(usize), /// Volume du réveil, force de l'aube.
    Chime, Dawn }
impl From<Sl> for usize { fn from(s: Sl) -> usize { match s { Sl::Game(i) => 400 + i, Sl::Evening => 9, Sl::Volume => 0, Sl::Mic => 1, Sl::Hue => 2, Sl::Ink => 5, Sl::Seek => 6, Sl::Glow => 3, Sl::Mixer(i) => 10 + i, Sl::Voice(i) => 100 + i, Sl::Dim => 4, Sl::Chime => 7, Sl::Dawn => 8, Sl::Light(i) => 200 + i, Sl::Shade(i) => 300 + i } } }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Field { Bug, Idea, ProfileName, Stop, Channel, Serie, Search, Todo, City, Name, Team, DeckName, DeckValue, SortName, Plan, User, Pass, Feed, ClientId, ClientSecret, Note, NoteTitle, Chat, Postit, Time }

#[derive(Clone, Debug, Default, PartialEq)]
pub enum Act {
    #[default] None, Close,
    Open(Panel),
    /// App de la barre, par clé.
    App(String),
    Run(String), RunAdmin(String), RunArgs(String, String), Reveal(String), OpenUrl(String),
    Focus(Field), Scroll(u64), Slide(Sl),
    Pin(String, String), Unpin(String), MoveTo(String, Option<String>), NewFolder(String), Color(String, String), Hue(String), DeleteFolder(String), Rename(String), FolderDone, Everything,
    CloseApp(String), KillApp(String), KillAsk(String), Window(isize), CloseWindow(isize),
    Result(usize), Tab(usize), Tour(bool), /// Nouveautés : déplier une version ; `OldNews` : celles d'AyBar 1.
    News(usize), OldNews, /// Barre conseillée : demander, puis refaire.
    ArrangeAsk, Arrange, /// Tuile en icône seule ou en grand, sur la barre du clic ; `SmallAt` : depuis les réglages.
    Small(String), SmallAt(usize), /// Limites d'IA : 0 petite, 1 moyenne, 2 grande.
    TileSize(String, usize), /// Profil : le mettre, en créer un (modèle), le retirer, option, icône, couleur, épingle cachée.
    Profile(String), ProfileNew(Option<usize>), ProfileBase(usize), /// Accueil : cette barre de base.
    Base(usize), ProfileDel(String), ProfileSet(String, &'static str), ProfileIcon(String, usize), ProfileColor(String, String), ProfileHide(String, String), /// Accueil : usage du PC, voulu ou non (`setup::group`).
    Want(String), /// Changer de bloc sur la barre du clic : 0 gauche, 1 milieu, 2 droite. Dans les réglages : ligne à glisser, et titre d'un bloc.
    /// Places des fenêtres : retenir (clé d'app), oublier, choisir, poser (moitiés, agrandie), tout ranger, carte, reprendre l'ancien script.
    PlaceKeep(String), PlaceForget(usize), PlaceSel(usize), PlaceTo(usize), PlaceAll, PlaceMap, PlaceImport,
    /// Ménage : ranger, annuler, nettoyer ; genre ou ligne à garder ; corbeille.
    TidyGo, TidyBack, TidyClean, /// Ranger, puis nettoyer.
    TidyAll, TidyKind(String), TidyLine(String), TidyBin, TidyAuto, /// Gros fichiers : le montrer, demander puis mettre à la corbeille.
    /// Grand rangement : cocher un dossier, le déplier (`None` : sans idée), le renommer, cocher un fichier, choisir où mettre les cochés, appliquer.
    SortOn(usize), SortOpen(Option<usize>), SortName(usize), SortTick(usize), SortTickAll(Option<usize>), SortPick(bool), SortTo(Option<std::path::PathBuf>), SortNew, SortGo,
    BigShow(usize), BigAsk(usize), BigBin(usize), /// Lire un texte à l'écran.
    ReadText, ShareBar, /// Étagère : ouvrir, retirer, tout prendre, vider.
    ShelfItem(usize), ShelfDel(usize), ShelfAll, ShelfClear, /// Monter d'un cran ; téléchargement : ouvrir, garder ; papiers : un seul PDF (vrai) ou alléger.
    ShelfUp(usize), GotItem(usize), GotKeep(usize), Paper(bool),
    /// « Pourquoi ça rame ? » : ouvrir, mesurer à nouveau, revenir. Annonce qui mène quelque part.
    Lag, LagAgain, LagBack, NoticeGo, /// Trajet habituel : déplier, heure de départ, jour, retirer.
    TripOpen(usize), TripTime(usize, i32), TripDay(usize, u8), TripOff(usize), /// Espace de travail : créer avec les fenêtres ouvertes, les reprendre, en retirer une.
    /// Transports : arrêt trouvé, ligne suivie ou non, retour, retirer, temps à pied, mettre en premier. Réseau : relancer le Wi-Fi.
    TransitStop(usize), TransitPick(usize), TransitBack, TransitDel(usize), TransitWalk(usize), TransitUp(usize), WifiAgain,
    SpaceNew, /// Créer à partir d'un modèle.
    SpaceFrom(usize), SpaceAgain, SpaceDel(usize), SpaceUp(usize), /// Réduite dès qu'elle est ouverte, ou à sa place.
    SpaceLow(usize), SpaceAdd(usize), SpaceTab(usize), SpaceBar(String), SpaceVeil(u8), SpaceGlow(&'static str), SpacePin(&'static str), SpaceQuiet, SpaceChain,
    Relay(bool), Side(String, usize), TileRow(usize), TileHead(usize), /// Jauge montrée ou non sur cette barre.
    Gauge(String),
    /// Alléger ce PC : une app du démarrage, toutes les conseillées, tout rendre, transparence, animations.
    Lighten(String, bool), LightenAll, LightenBack, Clear(bool), Moves(bool),
    Media(i32), Mute, MicMute, MixMute(usize),
    Timer(u32), Chrono, TimerToggle, TimerStop, RingStop, Snooze, Alarm(usize), AlarmDawn(usize), AlarmDel(usize), AlarmSure(usize), AlarmWake(usize), Focus25, FocusSkip, TimerAdd(u32), Lap, ClockTab(usize), /// Valeur réglable : à la molette, ou par pas.
    Dial(Dial), Step(Dial, i32), AlarmEdit(usize), AlarmSave, AlarmCancel, AlarmRepeat(usize), Bt(String, bool), Ai(PathBuf), AiFirst(PathBuf), AiHide(PathBuf), AiShow, AiLogin(PathBuf), AiAdd, ChatStop, ChatNew, ChatCopy(usize), Score(String), Export, Import, Install, Update, Relaunch, Restore, NoticeOff, MissedOff, Playlist(usize), PlaylistAdd, SpeedTest, PlaylistDel(usize),
    /// Raccourci posé sur la barre, ou retiré.
    DeckBar(String), /// Action choisie pour l'étape ouverte.
    DeckPick(&'static str), /// Nom d'un compte Claude, modèle du petit chat.
    AiName(PathBuf), ChatModel(usize),
    Todo(u64), TodoDel(u64), TodoEdit(u64), TodoPrio(u64, u8), /// Choix de la priorité ouvert sur une ligne, et priorité de la tâche qu'on écrit.
    TodoPick(u64), TodoMark, TodoSweep, /// Rester éveillé : choisir, puis minutes (0 : veille normale, `u32::MAX` : sans limite).
    AwakeAsk, AwakeFor(u32), /// Presse-papiers : garder ce texte, retirer un gardé, recopier un gardé, effacer un élément.
    ClipPin(usize), ClipUnpin(usize), ClipKept(usize), ClipDel(usize),
    Month(i32), Day(Day),
    Clip(usize), ClipClear, Kill(u32),
    Set(&'static str, String), Tile(usize), TileMove(usize, i32), TileScreen(usize), TileSame, NameApp(String, String), NameReset,
    Lueur(Cmd), LueurOpen,
    /// Affichage : en choisir un, garder, revenir, écran principal, le plus d'images par seconde, écran sans fil.
    Display(&'static str, usize),
    Device(String), Veil(isize, u8), VeilAll, Lang, Boost,
    NoteOpen(PathBuf), NoteNew, PostitKeep, PostitClear, NoteBack, NoteDel(PathBuf), /// Choisir le dossier des notes, ou des dessins (`true`).
    NoteDir(bool), NoteClear, NoteDraw, /// Du texte au dessin, et retour.
    NoteSwap, Canvas, Tool(Tool), Ink(u32), PenSize(usize), Undo(bool), Wipe,
    Voice(Voice), DiscordLogin, DiscordShow, /// Relier avec l'app d'AyBar ; montrer la voie manuelle, ou revenir.
    DiscordJoin, DiscordOwn(bool), /// Conversation dépliée ; ouverte dans Discord.
    DcOpen(String), DcShow(String), /// Ouvrir la conversation de cette personne.
    DcFrom(String), /// Twitch : relier, délier, copier le code et ouvrir la page, prévenir au début de cette chaîne.
    TwitchLogin, TwitchLogout, TwitchPage, TwitchBell(String), /// Chaîne prioritaire, ou plus.
    TwitchTop(String), /// Ligne d'une chaîne prioritaire, à glisser pour changer l'ordre.
    TwitchRow(usize), /// Séries : suivre un résultat, ne plus suivre, épisode vu.
    SeriesAdd(usize), SeriesDel(i64), SeriesSeen(i64), /// Où on en est, d'un épisode en plus ou en moins ; ligne dépliée ; chercher ce titre.
    SeriesStep(i64, i64), SeriesOpen(i64), SeriesTry(String), /// Prévenir quand le salon retenu se remplit.
    RoomBell, /// Épingler le panneau ouvert, ou le rendre normal ; le déplacer par son en-tête.
    Stick, Carry, /// Vocal en tout petit et épinglé, ou en grand.
    Mini(bool), ObsSave, ObsStart, /// Dans combien de minutes on arrête (0 : non) ; encore une partie.
    StopIn(i64), StopLater, GameOpen(String), GameSet(String, &'static str), /// Copier le rapport.
    Report, IdeaCopy, /// Météo : jour choisi.
    Sky(usize), /// Mode soirée : lancer ou finir (« go »), ou changer un réglage.
    Evening(&'static str), /// Bilan : semaine d'avant ou d'après, copier l'image.
    WeekGo(i64), WeekCopy, /// Pastilles : réglage et valeur ; effacer ; rien que Discord.
    Dc(&'static str, String), DcSeen, Solo,
    /// Installer Lueur ; ne plus le proposer ; passer au panneau complet.
    GlowGet, GlowNo, GlowFull,
    /// Événement qu'on écrit : répétition, rappel, en retrait.
    PlanRule(usize), PlanRemind(usize), PlanQuiet, PlanCount, /// Lecteur à suivre ; sa fenêtre devant.
    MediaFrom(String), MediaShow, /// Aube du réveil modifié : durée, couleurs.
    DawnTime(usize), DawnColor(usize),
    CalLogin, CalLogout, CalToggle(String), CalDelete(String), CalSkip(String, Day), CalEdit(Option<Box<Event>>), FeedDel(String),
    TeamAdd(usize), TeamDel(String), TeamRemind(String, u32),
    Deck(String), DeckNew, DeckDel(String), DeckColor(String, String), DeckIcon(String, usize), DeckStep(usize), DeckKind(usize), DeckMore, DeckLess,
    Desktop, TaskView, Tray(String), Awake, Notifs, Lock, Sleep, Restart, Shutdown, Quit, ThemeWin,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Dial { Minutes, Work, Rest, Long, Hour, Minute }
/// Réveil en train d'être choisi ; `edit` : celui qu'on modifie.
#[derive(Clone, Debug)]
pub struct Form { pub min: u32, pub repeat: crate::core::alarm::Repeat, pub edit: Option<usize> }
/// `to` : la place libre. `want` : celle que la souris montre depuis `since`. `into` : posée sur cette app ou ce sous-dossier.
/// `out` : lâchée ici, elle quitte le dossier. `on` : la souris a vraiment bougé.
#[derive(Clone, Debug, Default)]
pub struct Lift { pub folder: String, pub from: usize, pub to: usize, pub want: usize, pub since: f32, pub into: Option<usize>, pub out: bool, pub on: bool, pub start: (f32, f32), pub at: (f32, f32) }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Win { pub hwnd: isize, pub key: String, pub exe: String, /// Nom du programme, même pour une app du Store.
    pub app: String, pub title: String, pub min: bool, pub screen: isize }
#[derive(Clone, Debug, PartialEq)]
pub enum Slot { App { key: String, path: String, name: String, pinned: bool }, Folder(Folder) }

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Todo { pub id: u64, pub text: String, pub due: Option<Day>, pub min: Option<u32>, pub done: bool, #[serde(default)] pub rung: bool, /// Règle de répétition (iCal) ; vide : une seule fois.
    #[serde(default)] pub every: String, /// Jour où elle a été cochée.
    #[serde(default)] pub on: Option<Day>, /// 0 normale, 1 importante, 2 urgente.
    #[serde(default)] pub prio: u8 }
impl Todo {
    /// « Demain 15:00 », « Lun 4 », ou rien.
    pub fn when(&self, today: Day) -> String {
        let h = self.min.map(|m| format!("{:02}:{:02}", m / 60, m % 60)).unwrap_or_default();
        match self.due { Some(d) if d == today && self.min.is_some() => h, Some(d) => format!("{} {h}", d.near(today)).trim().into(), None => String::new() }
    }
}
/// Temps à rester sur une app pour en faire un dossier : passer dessus ne suffit pas.
pub const DWELL: f32 = 0.35;
/// Temps à rester entre deux apps d'un dossier pour qu'elles s'écartent.
pub const PUSH: f32 = 0.25;
/// Ce qu'il y avait avant la dernière suppression, le temps de changer d'avis.
pub struct Removed { pub what: &'static str, pub until: f32, pub pins: Vec<Pin>, pub bars: (Vec<String>, Vec<String>, std::collections::BTreeMap<String, Vec<String>>), pub deck: Vec<crate::core::deck::Button>, pub teams: Vec<Team>, pub feeds: Vec<Feed>, pub todos: Vec<Todo>, pub alarms: Vec<crate::core::alarm::Alarm>, pub postit: String, /// Barre reçue de quelqu'un : tous les réglages d'avant.
    pub all: Option<Box<Config>> }
#[derive(Clone, Default, PartialEq)]
pub struct Media { pub title: String, pub artist: String, pub app: String, pub playing: bool, pub pos: f32, pub dur: f32, pub prev: bool, pub next: bool, /// Ce que le lecteur accepte : avancer, aléatoire, répéter (0 non, 1 liste, 2 morceau).
    pub seek: bool, pub shuffle: Option<bool>, pub repeat: Option<u8>, /// Lecteur suivi, et tous ceux qui sont ouverts : identifiant et nom.
    pub id: String, pub from: Vec<(String, String)> }
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Audio { pub vol: f32, pub mute: bool, pub name: String, pub mic: f32, pub mic_mute: bool, pub mic_name: String, pub mix: Vec<Mix>, /// Sorties et micros : identifiant, nom, choisi.
    pub outs: Vec<(String, String, bool)>, pub mics: Vec<(String, String, bool)> }
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Mix { pub pid: u32, pub name: String, pub path: String, pub vol: f32, pub mute: bool }
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Net { pub on: bool, /// Windows confirme qu'Internet passe ; `gate` : le réseau attend une connexion dans le navigateur.
    pub web: bool, pub gate: bool, pub wifi: bool, pub bars: u8, pub name: String, pub down: f64, pub up: f64 }
/// Écran : `light` = luminosité s'il l'accepte, `veil` = 0 allumé, 1 assombri, 2 noir.
#[derive(Clone, Debug, PartialEq)]
pub struct Screen { pub mon: isize, /// Coin en haut à gauche, en pixels.
    pub at: (i32, i32), pub main: bool, pub size: (i32, i32), pub light: Option<f32>, pub veil: u8 }
#[derive(Clone, Default)]
pub struct Stats { pub cpu: f32, pub ram: f32, pub ram_used: f64, pub ram_total: f64, pub cpu_hist: Vec<f32>, pub ram_hist: Vec<f32>, pub disks: Vec<(String, f64, f64)>, pub procs: Vec<Proc>, pub gpu: Option<Gpu> }
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Proc { pub pid: u32, pub name: String, pub path: String, pub ram: f64, pub cpu: f32 }
pub use crate::core::weather::Weather;
/// `res` : causes, et si elles viennent de la partie en cours ou tout juste finie. `played` : mesures prises pendant le jeu.
#[derive(Default)]
pub struct Lag { pub open: bool, pub busy: bool, pub res: Option<(Vec<crate::core::lag::Cause>, bool)>, pub played: Vec<crate::core::lag::Sample> }
#[derive(Clone, Default, Debug, PartialEq)]
pub struct Account { pub dir: PathBuf, pub name: String, pub plan: String, pub limits: Vec<Limit>, pub error: String }
/// Limite d'IA : libellé, part utilisée (0 à 1), secondes avant la remise à zéro et durée totale de la période.
#[derive(Clone, Default, Debug, PartialEq)]
pub struct Limit { pub label: String, pub used: f32, pub reset: i64, pub span: i64, /// Aucune période en cours : la prochaine commence au premier message.
    pub idle: bool }
impl Limit {
    /// Rythme régulier : part de la période déjà passée, et l'écart en points (au-dessus de zéro : trop vite).
    pub fn pace(&self) -> Option<(f32, i32)> {
        if self.idle || self.reset <= 0 || self.span <= 0 { return None; }
        let at = 1. - (self.reset as f32 / self.span as f32).clamp(0., 1.);
        Some((at, ((self.used - at) * 100.).round() as i32))
    }
}
impl Limit {
    /// Secondes avant d'être à sec, au rythme moyen depuis le début de la période. Rien si ça tient, ou s'il est trop tôt pour le dire.
    pub fn dry(&self) -> Option<i64> {
        if self.idle || self.reset <= 0 || self.used >= 1. { return None; }
        let gone = self.span - self.reset;
        if gone * 10 < self.span || self.used < 0.1 || self.pace()?.1 < 5 { return None; }
        let left = ((1. - self.used) as f64 * gone as f64 / self.used as f64) as i64;
        (left < self.reset).then_some(left)
    }
}
impl Account {
    /// Part encore libre avant la première limite atteinte.
    pub fn free(&self) -> Option<f32> { if !self.error.is_empty() { return None; } self.limits.iter().map(|l| 1. - l.used).reduce(f32::min) }
}
/// Écart au rythme régulier, en clair.
pub fn pace_words(d: i32) -> String { if d >= 5 { format!("+{d} pts, plus vite que prévu") } else if d <= -5 { format!("\u{2212}{} pts, tu as de la marge", -d) } else { "pile dans le rythme".into() } }
#[derive(Clone)]
pub enum Clip { Text(String), Image(Rc<Img>) }

#[derive(Clone, Debug, PartialEq)]
pub enum Found { App { name: String, path: String }, File { name: String, dir: String, folder: bool }, Calc(String), Timer(u32), Chrono, Web(String), Ask(String), Todo(String), /// Note ou dessin ; tâche notée ; réglage ou panneau d'AyBar.
    Note(PathBuf, String), Task(String, String), Place(String, Act) }

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Timer { pub total: u32, pub left: f32, pub on: bool, /// Chronomètre : `left` monte depuis zéro.
    pub up: bool, /// Focus : 25 min de travail, puis 5 de pause, en boucle. Numéro du tour ; pair : pause.
    pub focus: u32 }
impl Timer {
    pub fn set(&self) -> bool { self.up || self.total > 0 }
    /// Secondes affichées.
    pub fn shown(&self) -> u32 { if self.up { self.left as u32 } else { self.left.ceil() as u32 } }
}

pub struct App {
    pub cfg: Config,
    pub dark_win: bool,
    pub wall: Option<C>,
    pub now: Now,
    pub slots: Vec<Slot>,
    pub wins: Vec<Win>,
    pub active: isize,
    pub flash: Vec<String>,
    pub icons: HashMap<String, Option<Rc<Img>>>,
    /// Icônes demandées pendant le dessin, chargées ensuite par le fil de fond.
    pub want: std::cell::RefCell<Vec<String>>,
    pub hop: HashMap<String, (f32, usize)>,
    pub audio: Audio, pub vol_until: f32,     /// Test de débit en cours, son résultat raté, et les derniers réussis.
    pub speed: Option<crate::sys::speed::Step>, pub speed_bad: bool, /// Chiffres du test en cours, par étape.
    pub speed_got: [f64; 3], pub speeds: Vec<crate::sys::speed::Test>,
    pub undo: Option<Removed>, /// AyBar range les apps du PC.
    pub arranging: bool, /// Avis passager : titre, détail, jusqu'à quand.
    pub notice: Option<(String, String, f32)>, /// Message montré quand la souris a commencé à bouger sur la barre : gardé jusqu'au clic.
    pub still: Option<Option<Banner>>,
    pub net: Net, pub battery: Option<(u8, bool)>,
    pub stats: Stats,
    pub media: Option<Media>, pub art: Option<Rc<Img>>, /// Couleur de la pochette.
    pub tint: Option<C>,
    pub weather: Option<Weather>, pub lag: Lag, /// Batterie des manettes et appareils Bluetooth.
    pub cells: Vec<crate::sys::power::Cell>, /// Téléchargés depuis peu : fichier et moment.
    pub got: Vec<(String, f32)>, pub paper: bool, /// Trajet déplié dans Transports.
    pub trip: Option<usize>, /// Où mène l'annonce qui porte ce titre, et son icône.
    pub notice_to: Option<(String, char, Act)>,
    pub accounts: Vec<Account>,
    pub clips: Option<Vec<Clip>>,
    pub todos: Vec<Todo>,
    pub timer: Timer, pub ring: Option<String>,
    pub index: Vec<(String, String)>,
    pub search: Edit, pub found: Vec<Found>, pub sel: usize, pub no_everything: bool, pub indexing: bool,
    pub todo: Edit, pub city: Edit, pub rename: Edit, pub focus: Option<Field>,
    pub month: Day, pub day: Day,
    /// Petit chat : à moi ou à Claude, et le texte. `chat_with` : son compte.
    pub chat: Vec<(bool, String)>, pub chat_busy: bool, pub chat_id: String, pub chat_with: PathBuf, pub chat_text: Edit, pub chat_error: String, /// Compte en cours de connexion dans le navigateur.
    pub ai_login: Option<PathBuf>, /// Match dont on a demandé le score.
    pub score: Vec<String>, pub saved: Option<String>, /// Installé à sa place ; état des mises à jour ; version prête, au prochain démarrage.
    pub installed: bool, pub update: String, pub ready: Option<String>,
    /// Appareils Bluetooth ; `bt_busy` : celui qui change.
    pub light: Option<crate::core::light::State>, /// Coupées depuis le lancement d'AyBar.
    pub cut_now: Vec<String>, /// Ménage : ce qui est à faire ; en cours ; corbeille cochée ; ce qui vient d'être fait.
    pub tidy: Option<crate::core::tidy::State>, pub tidy_busy: bool, pub tidy_bin: bool, pub tidy_said: String, pub sort: Option<crate::core::sort::Plan>, pub sort_open: Option<Option<usize>>, pub sort_edit: Option<usize>, pub sort_name: Edit, pub sort_sel: std::collections::BTreeSet<usize>, pub sort_pick: bool, pub big: Option<Vec<crate::core::tidy::Big>>, pub big_ask: Option<usize>, pub big_out: f64, pub bts: Option<Vec<crate::sys::bt::Device>>, pub bt_busy: Option<String>, /// Le réveil attend « Je suis levé ».
    pub sure: bool,
    /// Événement en cours de modification.
    pub cal_edit: Option<Box<Event>>, /// Répétition, rappel et « en retrait » de l'événement qu'on écrit.
    pub plan_opt: (usize, i32, bool), /// Compter les jours jusqu'à lui.
    pub plan_count: bool, pub alarms: Vec<crate::core::alarm::Alarm>, pub recents: Vec<crate::sys::recent::Recent>, pub tab: usize, /// Accueil : page « Prise en main ».
    pub news: Option<usize>, pub old_news: bool,
    pub tour: bool, /// Écran choisi dans Réglages → Tuiles.
    pub tile_screen: usize,
    /// Secondes depuis le lancement.
    pub clock: f32,
    pub hue: Option<String>,
    /// App qu'on fait glisser : identifiant et position de la souris.
    pub drag: Option<(String, f32)>, /// Case d'un dossier ouvert qui suit la souris.
    pub lift: Option<Lift>, /// Minuteur : onglet, tours du chronomètre (secondes), réveil choisi.
    /// Barre d'où vient le panneau ouvert : position de son écran.
    /// Un jeu ou un film remplit l'écran principal : les autres montrent la barre de relais.
    pub relaying: bool, /// Barre de relais montrée pendant qu'on la règle.
    pub preview: bool, /// Tuile glissée dans la liste des réglages.
    pub tile_drag: Option<usize>, /// Chaîne Twitch qu'on déplace.
    pub channel_drag: Option<String>, /// Place choisie sur la carte ; ancien script trouvé : ses règles, son raccourci, combien d'apps.
    pub place_sel: Option<usize>, pub script: Option<(PathBuf, String, usize)>, pub pop_at: (i32, i32), /// Volume de ce qui joue, réglé à la molette sur sa tuile, et jusqu'à quand le montrer.
    pub media_vol: (f32, f32), /// Son de ce qui joue coupé d'ici.
    pub media_cut: bool, /// Volume de Discord, réglé à la molette, montré jusqu'à ; personne réglée dans le petit vocal.
    pub dc_vol: (f32, f32), pub voice_turn: (usize, f32), /// App glissée au-dessus d'une autre : laquelle, et depuis quand.
    pub drag_on: Option<(String, f32)>, /// Tâche en cours de modification.
    pub todo_pick: Option<u64>, pub todo_edit: Option<u64>, /// Fin de « Rester éveillé », en secondes Unix ; 0 : sans limite.
    pub awake_until: i64, pub clock_tab: usize, pub laps: Vec<f32>, pub form: Form, /// Dossier ouvert en modification : nom et couleur.
    pub editing: bool, /// Everything s'installe ou se lance.
    pub every_busy: bool,
    /// Dernières fenêtres actives, la plus récente à la fin.
    pub recent: Vec<isize>,
    /// AyBar 1 tourne : on ne touche pas à la barre de Windows.
    pub v1: bool,
    /// Icônes cachées : clé, texte, image.
    pub tray: Vec<(String, String, Rc<Img>)>,
    /// Pastille posée par une app sur son icône (messages non lus), par fenêtre.
    pub badges: HashMap<isize, Rc<Img>>, /// Non-lus de Discord par fenêtre, et le plus fort depuis qu'il a été ouvert.
    pub unread: HashMap<isize, u8>, pub held: Option<u8>, /// Qui attend une réponse dans Discord.
    pub senders: Vec<crate::core::badge::Sender>, /// Écrans branchés ; affichage visé au clavier ; secondes pour confirmer ; changement en cours.
    pub missed: Option<String>, pub displays: crate::core::display::Displays, pub view: usize, pub view_ask: Option<u8>, pub showing: bool,
    pub awake: bool,
    pub lueur: Lueur, /// Matériel à LED trouvé : sa marque, et jusqu'à quand le dire.
    pub glow: Option<(&'static str, f32)>, /// Lueur s'installe ; logiciel de marque qui le gênerait ; à mettre en couleur fixe dès qu'il répond.
    pub glow_busy: bool, pub glow_rival: Option<&'static str>, pub glow_new: bool,
    pub transit: crate::core::transit::State, pub stop: Edit, /// Pourquoi Internet ne passe pas, et depuis quand.
    pub fault: Option<crate::sys::net::Fault>, pub cut: i64,
    pub foot: Vec<Follow>, pub crests: HashMap<String, Rc<Img>>, pub team: Edit, pub teams: Option<Vec<Team>>,
    pub cal: Cals, pub cal_busy: bool, pub plan: Edit, pub user: Edit, pub pass: Edit, pub feed: Edit,
    pub screens: Vec<Screen>, pub pods: Option<Pods>, /// Langue du clavier, et nombre de langues.
    pub lang: (String, usize), pub usage: Usage, pub use_day: Day,
    pub notes: Vec<notes::Note>, pub note: Option<notes::Open>, pub note_text: Edit, pub postit: Edit, /// Heure tapée dans le panneau du minuteur.
    pub when: Edit, pub note_title: Edit, pub note_error: String, /// Tapé, pas encore écrit.
    /// Dessin ouvert, son image à l'écran et le crayon.
    pub paint: Option<Paint>, pub paint_img: Option<Rc<Img>>, pub pen: Pen,
    pub note_dirty: bool, /// Claude relit la note.
    pub note_busy: bool, pub note_info: &'static str,
    /// Apps AyBar chez Discord et Twitch (`core::ids`) ; voie manuelle de Discord montrée.
    pub ids: (String, String), pub own_app: bool, /// Conversation dépliée dans le panneau Discord.
    pub dc_open: String, pub twitch: crate::sys::twitch::State, /// Série cherchée, réponses ; semaine montrée (0 : en cours), et si son image vient d'être copiée.
    pub obs: crate::core::obs::State, pub obs_busy: bool, /// Jeu déplié dans la liste.
    pub game_open: Option<String>, pub bug: Edit, pub idea: Edit, pub profile_name: Edit, pub sky: usize, pub channel: Edit, pub serie: Edit, pub series: Option<Vec<crate::core::series::Show>>, /// Tous les épisodes de chaque série suivie ; série dépliée ; animes du moment ; recherche en cours.
    pub episodes: HashMap<i64, Vec<crate::core::series::Ep>>, pub serie_open: Option<i64>, pub trending: Vec<String>, pub serie_busy: bool, pub week: i64, pub copied: bool, /// OBS ou un autre logiciel de direct est lancé.
    pub streaming: bool,
    pub voice: VoiceState, pub client: Edit, pub client_secret: Edit,
    pub deck_name: Edit, pub deck_value: Edit, pub step: usize,
    /// Dernier problème d'un raccourci : bouton et raison.
    pub deck_error: Option<(String, String)>, /// Espace qu'on règle : onglet, et apps trouvées pour l'ajout.
    pub space_tab: usize, pub space_found: Vec<(String, String)>,
    /// Secondes Unix.
    pub unix: i64,
}
impl App {
    pub fn new(cfg: Config) -> App {
        App {
            cfg, dark_win: false, wall: None, now: Default::default(), slots: vec![], wins: vec![], active: 0, flash: vec![], icons: Default::default(), want: Default::default(), hop: Default::default(),
            audio: Default::default(), vol_until: -1., speed: None, speed_bad: false, speed_got: [0.; 3], speeds: vec![], undo: None, notice: None, still: None, net: Default::default(), battery: None, stats: Default::default(), media: None, art: None, tint: None, weather: None, accounts: vec![], clips: None,
            todos: vec![], timer: Default::default(), ring: None, index: vec![], search: Default::default(), found: vec![], sel: 0, no_everything: false, indexing: false, todo: Default::default(), city: Default::default(), rename: Default::default(),
            missed: None, displays: Default::default(), view: 0, view_ask: None, showing: false, relaying: false, preview: false, tile_drag: None, channel_drag: None, place_sel: None, script: None, pop_at: (0, 0), media_vol: (0., -1.), media_cut: false, dc_vol: (0., -1.), voice_turn: (0, -1.), glow: None, glow_busy: false, glow_rival: None, glow_new: false, plan_opt: (0, 10, false), plan_count: false, lag: Default::default(), cells: vec![], got: vec![], paper: false, trip: None, notice_to: None, drag_on: None, todo_pick: None, todo_edit: None, awake_until: 0, clock_tab: 0, laps: vec![], form: Form { min: 480, repeat: crate::core::alarm::Repeat::Once, edit: None }, unread: HashMap::new(), held: None, senders: vec![], transit: Default::default(), stop: Default::default(), fault: None, cut: 0, lift: None, editing: false, every_busy: false, light: None, cut_now: vec![], tidy: None, tidy_busy: false, tidy_bin: false, tidy_said: String::new(), sort: None, sort_open: None, sort_edit: None, sort_name: Edit::default(), sort_sel: Default::default(), sort_pick: false, big: None, big_ask: None, big_out: 0., focus: None, month: Default::default(), day: Default::default(), chat: vec![], chat_busy: false, chat_id: String::new(), chat_with: PathBuf::new(), chat_text: Default::default(), chat_error: String::new(), ai_login: None, score: vec![], saved: None, installed: false, update: String::new(), ready: None, bts: None, bt_busy: None, sure: false, cal_edit: None, alarms: vec![], recents: vec![], tab: 0, tour: false, news: None, old_news: false, arranging: false, tile_screen: 0, clock: 0., hue: None, drag: None, recent: vec![], v1: false, tray: vec![], badges: Default::default(), awake: false, lueur: Default::default(), foot: vec![], crests: Default::default(), team: Default::default(), teams: None, cal: Default::default(), cal_busy: false, plan: Default::default(), user: Default::default(), pass: Default::default(), feed: Default::default(), screens: vec![], pods: None, lang: Default::default(), usage: Default::default(), use_day: Default::default(), notes: vec![], note: None, note_text: Edit::lines(), postit: Edit::lines(), when: Default::default(), note_title: Default::default(), note_error: String::new(), paint: None, paint_img: None, pen: Pen { tool: Tool::Brush, color: 0x141414, size: 1 }, note_dirty: false, note_busy: false, note_info: "", ids: crate::core::ids::ids(), own_app: false, dc_open: String::new(), twitch: Default::default(), obs: Default::default(), obs_busy: false, game_open: None, bug: Default::default(), idea: Edit::lines(), profile_name: Default::default(), sky: 0, channel: Default::default(), serie: Default::default(), series: None, episodes: Default::default(), serie_open: None, trending: vec![], serie_busy: false, week: 0, copied: false, streaming: false, voice: Default::default(), client: Default::default(), client_secret: Default::default(), deck_name: Default::default(), deck_value: Default::default(), step: 0, deck_error: None, space_tab: 0, space_found: vec![], unix: 0,
        }
    }
    pub fn dark(&self) -> bool { match self.cfg.mode.as_str() { "clair" => false, "sombre" => true, _ => self.dark_win } }
    pub fn theme(&self) -> Theme { theme(self.dark(), &self.cfg.accent, self.wall) }
    pub fn fx(&self) -> Fx { match self.cfg.fx.as_str() { "calme" => Fx::Calm, "aucun" => Fx::Off, _ => Fx::Full } }
    pub fn icon(&self, path: &str) -> Option<Rc<Img>> {
        match self.icons.get(path) { Some(i) => i.clone(), None => { let mut w = self.want.borrow_mut(); if !w.iter().any(|p| p == path) { w.push(path.into()); } None } }
    }
    /// Nom choisi pour une app, sinon le sien.
    pub fn named(&self, key: &str, own: &str) -> String { self.cfg.names.get(key).cloned().unwrap_or_else(|| own.into()) }
    /// Nom lisible d'un programme, app du Microsoft Store comprise : celle-là n'a qu'un identifiant technique.
    pub fn title(&self, path: &str) -> String {
        let Some(id) = path.to_lowercase().strip_prefix("shell:appsfolder\\").map(String::from) else { return self.named(&crate::sys::apps::key_of(path), &crate::sys::stats::nice(path)) };
        let own = self.index.iter().find(|x| x.1.eq_ignore_ascii_case(path)).map(|x| x.0.clone()).unwrap_or_else(|| { let s = id.split(['_', '!']).next().unwrap_or(&id); crate::core::time::cap(s.rsplit('.').next().unwrap_or(s)) });
        self.named(&crate::sys::apps::key_of(path), &own)
    }
    /// Programmes d'un dossier, sous-dossiers compris.
    pub fn keys_in(f: &Folder) -> Vec<String> { let mut l = vec![]; crate::bar::flat(&f.apps, &mut l); l.iter().map(|x| crate::sys::apps::key_of(&x.path)).collect() }
    /// Rangée d'apps : épingles et dossiers, puis apps ouvertes qui ne sont rangées nulle part.
    pub fn rebuild(&mut self) {
        let shown = |p: &&Pin| !self.cfg.hidden(&match p { Pin::App(x) => crate::sys::apps::key_of(&x.path), Pin::Folder(f) => f.id.clone() });
        let mut o: Vec<Slot> = self.cfg.pins.iter().filter(shown).map(|p| match p {
            Pin::App(x) => { let key = crate::sys::apps::key_of(&x.path); Slot::App { name: self.named(&key, &x.name), key, path: x.path.clone(), pinned: true } }
            Pin::Folder(f) => Slot::Folder(f.clone()),
        }).collect();
        // même programme sous deux chemins (raccourci et exécutable, dossier de version) : relié par son nom de fichier
        let file = |k: &str| k.rsplit('\\').next().unwrap_or(k).to_string();
        let mut known: Vec<String> = o.iter().flat_map(|s| match s { Slot::App { key, .. } => vec![key.clone()], Slot::Folder(f) => App::keys_in(f) }).collect();
        for w in &mut self.wins { if !known.contains(&w.key) { if let Some(k) = known.iter().find(|k| k.ends_with(".exe") && file(k) == file(&w.key)) { w.key = k.clone(); } } }
        // ordre d'arrivée gardé pour les apps non épinglées
        let old: Vec<String> = self.slots.iter().filter_map(|s| if let Slot::App { key, pinned: false, .. } = s { Some(key.clone()) } else { None }).collect();
        let mut free: Vec<&Win> = self.wins.iter().filter(|w| !known.contains(&w.key)).collect();
        free.sort_by_key(|w| old.iter().position(|k| *k == w.key).unwrap_or(usize::MAX));
        for w in free {
            if known.contains(&w.key) { continue; }
            known.push(w.key.clone());
            let name = self.index.iter().find(|x| x.1.eq_ignore_ascii_case(&w.exe)).map(|x| x.0.clone()).unwrap_or_else(|| if w.exe.starts_with("shell:") { w.title.clone() } else { crate::sys::stats::nice(&w.exe) });
            o.push(Slot::App { key: w.key.clone(), path: w.exe.clone(), name: self.named(&w.key, &name), pinned: false });
        }
        self.slots = o;
    }
    /// Fenêtre de Discord, si elle est ouverte.
    pub fn discord(&self) -> Option<&Win> { self.wins.iter().find(|w| w.exe.to_lowercase().rsplit('\\').next().is_some_and(|f| f.starts_with("discord"))) }
    /// Messages non lus à montrer : ce que dit Discord, ou ce qu'il a dit de plus fort depuis que tu l'as ouvert.
    pub fn unread(&self) -> Option<u8> {
        let live = self.unread.values().max().copied();
        let title = || self.discord().and_then(|w| crate::core::badge::from_title(&w.title));
        self.cfg.discord.shown(if self.cfg.discord.keep { self.held.max(live) } else { live }.or_else(title))
    }
    /// Ce qui joue, dans le mélangeur : son volume à lui.
    pub fn media_mix(&self) -> Option<usize> { let m = self.media.as_ref()?; self.audio.mix.iter().position(|x| plays(&m.app, &x.path)) }
    /// Discord dans le mélangeur, s'il fait du son.
    pub fn discord_mix(&self) -> Option<usize> { self.audio.mix.iter().position(|m| crate::sys::badge::ours(&m.path)) }
    /// Jauges possibles sur ce PC : identifiant, nom, valeur (0 à 1).
    pub fn gauge_list(&self) -> Vec<(String, String, f32)> {
        let s = &self.stats;
        let mut l = vec![("cpu".to_string(), "Processeur".to_string(), s.cpu), ("ram".into(), "Mémoire".into(), s.ram), ("gpu".into(), "Carte graphique".into(), s.gpu.as_ref().map_or(0., |g| g.load))];
        l.extend(s.disks.iter().take(4).map(|(n, free, total)| (n.clone(), format!("Disque {n}"), 1. - (free / total.max(1.)) as f32)));
        l
    }
    pub fn relay_seen(&self) -> bool { self.relaying || self.preview }
    pub fn wins_of(&self, key: &str) -> Vec<&Win> { self.wins.iter().filter(|w| w.key == key).collect() }
    pub fn late(&self, t: &Todo) -> bool { !t.done && t.due.is_some_and(|d| d < self.now.day || (d == self.now.day && t.min.is_some_and(|m| m < self.now.min))) }
    pub fn open_todos(&self) -> Vec<&Todo> {
        let mut l: Vec<&Todo> = self.todos.iter().filter(|t| !t.done).collect();
        // une urgente sans date passe avant ce qui est prévu plus tard
        l.sort_by_key(|t| { let due = t.due.or((t.prio > 1).then_some(self.now.day)); (due.is_none(), due, std::cmp::Reverse(t.prio), t.min.unwrap_or(1440), t.id) });
        l
    }
    /// Du monde dans le salon retenu, alors qu'on n'est dans aucun.
    pub fn waiting(&self) -> &[crate::sys::discord::Member] { if self.voice.channel.is_some() { &[] } else { self.voice.there.as_deref().unwrap_or(&[]) } }
    /// Lundi de la semaine montrée par le bilan.
    pub fn monday(&self) -> Day { let d = crate::core::usage::today(self.now.day, self.now.min, self.cfg.day_end); d.add(7 * self.week - d.weekday() as i64) }
    /// Séries qui méritent d'être vues dans la barre : épisode sorti et pas vu, ou qui sort dans les six heures.
    pub fn serie_now(&self) -> Vec<(&crate::core::series::Show, &crate::core::series::Ep)> { self.cfg.series.iter().filter_map(|s| Some((s, s.fresh(self.unix).or_else(|| s.coming(self.unix).filter(|e| e.at - self.unix < 6 * 3600))?))).collect() }
    /// Mes chaînes en direct, dans l'ordre choisi. Les autres ne se montrent jamais dans la barre.
    pub fn my_live(&self) -> &[crate::core::twitch::Live] { let (l, top) = (&self.twitch.live, self.cfg.top_channels()); &l[..l.iter().take_while(|x| top.contains(&x.id)).count()] }
    /// Un direct est en cours, et ce qui est perso ne doit pas y passer.
    /// Windows dit « sans Internet », et l'essai d'AyBar le confirme.
    pub fn cut_off(&self) -> bool { self.net.on && !self.net.web && self.fault != Some(crate::sys::net::Fault::Fine) && self.fault.is_some() || self.net.on && self.net.gate }
    pub fn line_passes(&self, l: &crate::core::transit::Line) -> &[crate::core::transit::Pass] { let k = l.key(); self.transit.passes.iter().find(|p| p.0 == k).map_or(&[], |p| &p.1) }
    /// Première ligne suivie qui a un passage à venir : celle de la barre.
    pub fn next_pass(&self) -> Option<(&crate::core::transit::Line, &crate::core::transit::Pass)> { self.cfg.transit.iter().find_map(|l| Some((l, crate::core::transit::next(l, self.line_passes(l), self.unix)?))) }
    pub fn discreet(&self) -> bool { self.streaming && self.cfg.stream }
    /// Ce que ce PC a, pour une barre de base.
    pub fn pc(&self) -> crate::core::setup::Has {
        let mut l = vec![];
        crate::bar::flat(&self.cfg.pins, &mut l);
        let discord = l.iter().map(|x| &x.name).chain(self.index.iter().map(|x| &x.0)).any(|n| n.eq_ignore_ascii_case("discord"));
        crate::core::setup::Has { discord, ai: self.accounts.iter().any(|x| x.error.is_empty()), lueur: self.lueur.up || self.lueur.installed, screens: self.screens.len() }
    }
    /// Tout ce qu'« Annuler » rend. `all` : les réglages entiers aussi.
    pub fn keep(&mut self, what: &'static str, secs: f32, all: bool) {
        let c = &self.cfg;
        self.undo = Some(Removed { what, until: self.clock + secs, pins: c.pins.clone(), bars: (c.tiles.clone(), c.second.clone(), c.bars.clone()), deck: c.deck.clone(), teams: c.teams.clone(), feeds: c.feeds.clone(), todos: self.todos.clone(), alarms: self.alarms.clone(), postit: self.postit.text.clone(), all: all.then(|| Box::new(c.clone())) });
    }
    /// Message qui prend la place d'une tuile, le temps qu'il faut : le plus important.
    pub fn banner(&self) -> Option<Banner> {
        if self.ring.is_some() { return Some(Banner::Ring); }
        if self.undo.as_ref().is_some_and(|u| self.clock < u.until) { return Some(Banner::Undo); }
        // une annonce ne reste que quelques secondes ; ce qui a été manqué attend un clic
        if self.notice.is_some() { return Some(Banner::Notice); }
        if self.missed.is_some() { return Some(Banner::Missed); }
        if self.glow.is_some_and(|g| self.clock < g.1) { return Some(Banner::Glow); }
        self.soon().map(|_| Banner::Next)
    }
    fn has(&self, b: Banner) -> bool { match b { Banner::Ring => self.ring.is_some(), Banner::Undo => self.undo.is_some(), Banner::Notice => self.notice.is_some(), Banner::Missed => self.missed.is_some(), Banner::Glow => self.glow.is_some(), Banner::Next => self.soon().is_some() } }
    /// Événement de l'agenda dans moins de 30 minutes, ou qui vient de commencer.
    pub fn soon(&self) -> Option<(&str, i64)> {
        self.cal.events.iter().filter(|e| e.day == self.now.day && !self.cfg.event(e.key()).1).filter_map(|e| Some((e.title.as_str(), e.min? as i64 - self.now.min as i64))).filter(|x| (-5..=30).contains(&x.1)).min_by_key(|x| x.1)
    }
    /// Photo de qui écrit : celle prise dans Discord, sinon celle du vocal ou d'un message reçu, au même nom.
    pub fn face_of(&self, s: &crate::core::badge::Sender) -> Option<&Rc<Img>> {
        let v = &self.voice;
        let known = || v.members.iter().chain(v.there.iter().flatten()).find(|m| m.name == s.who).map(|m| &m.face).or_else(|| v.inbox.iter().find(|n| n.who == s.who).map(|n| &n.face)).and_then(|f| self.crests.get(f));
        self.crests.get(&format!("dc:{}", s.who)).or_else(|| if s.server { None } else { known() })
    }
    /// Photo d'un message reçu : la sienne, sinon celle prise dans Discord, qui porte déjà une pastille.
    pub fn note_face(&self, n: &crate::sys::discord::Note) -> Option<(&Rc<Img>, bool)> {
        self.crests.get(&n.face).map(|i| (i, false)).or_else(|| self.crests.get(&format!("dc:{}", n.who)).filter(|_| n.place.is_empty()).map(|i| (i, true)))
    }
    /// Prochain jour compté : titre, et jours restants.
    pub fn countdown(&self) -> Option<(&str, i64)> { self.cfg.counts.values().map(|(t, d)| (t.as_str(), d.num() - self.now.day.num())).filter(|x| x.1 >= 0).min_by_key(|x| x.1) }
    /// Un téléchargement vient d'arriver : la tuile se montre trois minutes.
    pub fn arrived(&self) -> Option<&str> { self.got.iter().rev().find(|g| self.clock - g.1 < 180.).map(|g| g.0.as_str()) }
    /// Tuile qui montre le message : la sonnerie sur le minuteur, le reste sur les tâches. Aucune des trois : une tuile de passage.
    pub fn host(&self, tiles: &[String]) -> Option<(Banner, &'static str)> {
        // la souris va cliquer : une annonce qui arrive attend, sinon le bouton visé glisse à côté
        let b = match self.still { Some(old) => old.filter(|b| self.has(*b)), None => self.banner() }?;
        let l = if b == Banner::Ring { ["timer", "todos", "media"] } else { ["todos", "timer", "media"] };
        Some((b, l.into_iter().find(|x| tiles.iter().any(|t| t == x)).unwrap_or("now")))
    }
    /// Prochain réveil des douze heures à venir.
    pub fn wake(&self) -> Option<&crate::core::alarm::Alarm> { self.alarms.iter().filter_map(|x| Some((x.left(self.now)?, x))).filter(|x| x.0 <= 720).min_by_key(|x| x.0).map(|x| x.1) }
    /// Tâches cochées aujourd'hui.
    pub fn done_today(&self) -> Vec<&Todo> { self.todos.iter().filter(|t| t.done && t.on == Some(self.now.day)).collect() }
    /// « vers 16:40 », « jeudi vers 14 h » : dans `s` secondes.
    pub fn around(&self, s: i64) -> String {
        let m = self.now.min as i64 + s / 60;
        let (d, m) = (self.now.day.add(m.div_euclid(1440)), m.rem_euclid(1440));
        if d == self.now.day { format!("vers {:02}:{:02}", m / 60, m % 60) } else { format!("{} vers {} h", d.near(self.now.day), m / 60) }
    }
    /// Compte à prendre quand un autre arrive au bout : le plus libre, s'il lui reste vraiment de la marge.
    pub fn spare(&self) -> Option<(&Account, f32)> {
        let l: Vec<(&Account, f32)> = self.accounts.iter().filter_map(|x| Some((x, x.free()?))).collect();
        let short = self.accounts.iter().any(|x| x.error.is_empty() && x.limits.iter().any(|m| m.used >= 0.9 || m.dry().is_some()));
        let best = l.into_iter().max_by(|a, b| a.1.total_cmp(&b.1))?;
        (short && best.1 >= 0.25 && best.0.limits.iter().all(|m| m.dry().is_none())).then_some(best)
    }
    /// Comptes montrés dans la barre.
    pub fn bar_accounts(&self) -> &[Account] { if self.cfg.ai_solo { &self.accounts[..self.accounts.len().min(1)] } else { &self.accounts } }
    /// Score caché tant qu'on ne l'a pas demandé.
    pub fn secret(&self, m: &crate::core::foot::Match) -> bool { self.cfg.no_spoil && m.score.is_some() && !self.score.contains(&m.id) }
}
/// Le lecteur `app` (nom donné à Windows) est ce programme.
pub fn plays(app: &str, path: &str) -> bool {
    let flat = |s: &str| s.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect::<String>();
    let (a, f) = (flat(app), flat(path.rsplit('\\').next().unwrap_or("").trim_end_matches(".exe")));
    // Firefox se présente avec un code
    if a == "308046b0af4a39cb" { return f == "firefox"; }
    a.len() > 2 && f.len() > 2 && (a.contains(&f) || f.contains(&a))
}
#[cfg(test)]
mod tests {
    #[test]
    fn a_sec() {
        let l = |used, reset| super::Limit { used, reset, span: 100, ..Default::default() };
        // 60 % en 40 s : le reste part en 26 s, avant la remise à zéro
        assert_eq!([l(0.6, 60), l(0.3, 60), l(0.3, 95), l(1., 60), l(0.05, 80)].map(|x| x.dry()), [Some(26), None, None, None, None]);
        let mut a = super::App::new(Default::default());
        a.now = crate::core::time::Now { day: crate::core::time::Day { y: 2026, m: 12, d: 29 }, min: 23 * 60, sec: 0 };
        assert_eq!((a.around(1800), a.around(3 * 3600)), ("vers 23:30".into(), "demain vers 2 h".into()));
        let who = |n: &str, used| super::Account { name: n.into(), limits: vec![l(used, 60)], ..Default::default() };
        a.accounts = vec![who("A", 0.6), who("B", 0.2)];
        assert_eq!(a.spare().map(|x| x.0.name.as_str()), Some("B"));
        a.accounts[0].limits[0].used = 0.3;
        assert!(a.spare().is_none(), "personne n'est au bout");
    }
    #[test]
    fn rythme() {
        let l = |used, reset| super::Limit { used, reset, span: 100, ..Default::default() };
        assert_eq!((l(0.6, 50).pace(), l(0.2, 40).pace().map(|p| p.1), l(0.2, 0).pace()), (Some((0.5, 10)), Some(-40), None));
        assert_eq!([10, 0, -8].map(super::pace_words), ["+10 pts, plus vite que prévu", "pile dans le rythme", "\u{2212}8 pts, tu as de la marge"]);
    }
    #[test]
    fn player_and_its_program() {
        for (a, p, ok) in [("Spotify", "C:\\WindowsApps\\x\\Spotify.exe", true), ("Chrome", "C:\\a\\chrome.exe", true), ("MSEdge", "C:\\a\\msedge.exe", true), ("308046B0AF4A39CB", "C:\\a\\firefox.exe", true), ("Spotify", "C:\\a\\chrome.exe", false), ("", "C:\\a\\chrome.exe", false)] { assert_eq!(super::plays(a, p), ok, "{a}"); }
    }
}
pub fn clock(s: u32) -> String { if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) } }
pub fn size(b: f64) -> String {
    let (v, u) = if b >= 1e12 { (b / 1e12, "To") } else if b >= 1e9 { (b / 1e9, "Go") } else if b >= 1e6 { (b / 1e6, "Mo") } else { (b / 1e3, "Ko") };
    if v < 10. { format!("{v:.1} {u}").replace('.', ",") } else { format!("{v:.0} {u}") }
}
pub fn wx_icon(code: u32, day: bool) -> char {
    use icons::*;
    match code { 0 | 1 => if day { SUN } else { MOON }, 2 => if day { CLOUD_SUN } else { CLOUD_MOON }, 3 => CLOUD, 45 | 48 => CLOUD_FOG, 71..=77 | 85 | 86 => CLOUD_SNOW, 95.. => CLOUD_LIGHTNING, _ => CLOUD_RAIN }
}
/// Couleurs de l'icône météo, de gauche à droite.
pub fn wx_tint(code: u32, day: bool) -> Vec<C> {
    let (sun, moon, cloud, rain, snow) = (hex(0xF7B733), hex(0xA9B4EE), hex(0xC3CFDA), hex(0x7DB4F0), hex(0xCBE6F7));
    match code { 0 | 1 => vec![if day { sun } else { moon }], 2 => vec![if day { sun } else { moon }, cloud, cloud], 71..=77 | 85 | 86 => vec![snow], 95.. => vec![cloud, sun], 3 | 45 | 48 => vec![cloud], _ => vec![rain] }
}
pub fn wx_label(code: u32) -> &'static str {
    match code { 0 => "Ciel dégagé", 1 => "Plutôt dégagé", 2 => "Éclaircies", 3 => "Couvert", 45 | 48 => "Brouillard", 51..=57 => "Bruine", 61..=67 => "Pluie", 71..=77 => "Neige", 80..=82 => "Averses", 85 | 86 => "Averses de neige", 95.. => "Orage", _ => "" }
}
