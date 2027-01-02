//! Réglages (`%APPDATA%\AyBar 2\reglages.json`) et reprise de ceux d'AyBar 1, qui ne sont que lus.
use super::{deck::Button, foot::Team};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct PinApp { pub path: String, pub name: String }
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Pin { App(PinApp), Folder(Folder) }
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Folder { pub id: String, pub name: String, #[serde(default)] pub color: String, #[serde(default)] pub apps: Vec<Pin> }

/// Tuiles de la barre, dans l'ordre. Les autres fonctions vivent dans un panneau (voir docs/WIDGETS.md).
pub const TILES: [(&str, &str, &str); 23] = [
    ("start", "Démarrer", "Apps, recherche, calculs, fichiers"),
    ("apps", "Apps", "Tes apps, tes dossiers et les fenêtres ouvertes"),
    ("media", "Musique", "Ce qui joue, tes playlists Spotify"),
    ("timer", "Minuteur", "Minuteur, chronomètre, Focus, réveils"),
    ("todos", "Tâches", "La prochaine à cocher, et les rappels"),
    ("foot", "Foot", "Prochain match, score en direct, classement"),
    ("twitch", "Twitch", "Tes chaînes en direct, et une alerte au début"),
    ("transit", "Transports", "Prochains trains, métros et bus, en direct"),
    ("series", "Séries et animes", "Le prochain épisode, et une alerte à sa sortie"),
    ("deck", "Raccourcis", "Tes boutons : apps, liens, touches, commandes"),
    ("notes", "Notes", "Un pense-bête tout de suite, et tes notes"),
    ("ai", "Limites d'IA", "Ce qu'il te reste sur Claude"),
    ("monitor", "Ressources", "Processeur, mémoire, disques, apps gourmandes"),
    ("clip", "Presse-papiers", "Ce que tu as copié, textes et images"),
    ("discord", "Discord", "Ton salon vocal : micro, casque, personnes"),
    ("obs", "Clips OBS", "Sauver un clip, et savoir s'ils tournent"),
    ("lueur", "Lueur", "Tes LED : ambiance, couleur, luminosité"),
    ("time", "Temps d'écran", "Tes apps, heure par heure"),
    ("sound", "Son", "Volume, mélangeur des apps, sortie, micro"),
    ("system", "Réglages rapides", "Réseau, Bluetooth, thème, écrans, icônes cachées"),
    ("clock", "Horloge", "Heure, météo, calendrier"),
    ("tidy", "Ménage", "Ranger tes fichiers, libérer de la place"),
    ("desktop", "Bureau", "Un clic au bord pour voir le bureau"),
];

/// Parmi elles, celles qui ont aussi une très grande taille.
pub const GRAND: [&str; 2] = ["ai", "timer"];

/// Barre des autres écrans pendant qu'un jeu ou un film remplit le principal. Rangée avec les barres par écran, à une place qu'aucun écran n'a.
pub const RELAY: (i32, i32) = (i32::MIN, 0);
pub fn place_key(at: (i32, i32)) -> String { if at == (0, 0) { String::new() } else { format!("{},{}", at.0, at.1) } }
/// Sépare les trois blocs d'une barre dans sa liste de tuiles : gauche, milieu, droite.
pub const CUT: &str = "|";
/// Bloc d'une tuile tant que personne n'a choisi.
pub fn block_of(t: &str) -> usize { match t { "start" | "apps" => 0, "lueur" | "sound" | "system" | "clock" | "tidy" | "desktop" => 2, _ => 1 } }
pub fn blocks(l: &[String]) -> [Vec<String>; 3] {
    let mut b: [Vec<String>; 3] = Default::default();
    let cut = l.iter().any(|t| t == CUT);
    let mut at = 0;
    for t in l { if t == CUT { at = (at + 1).min(2); } else { b[if cut { at } else { block_of(t) }].push(t.clone()); } }
    b
}
fn joined(b: [Vec<String>; 3]) -> Vec<String> { let [mut l, m, r] = b; l.push(CUT.into()); l.extend(m); l.push(CUT.into()); l.extend(r); l }
/// Avance ou recule d'un cran ; au bout d'un bloc, passe dans le suivant.
pub fn nudge(l: &mut Vec<String>, id: &str, d: i32) {
    let mut n = joined(blocks(l));
    if let Some(p) = n.iter().position(|t| t == id) { let q = p as i32 + d; if q >= 0 && (q as usize) < n.len() { n.swap(p, q as usize); } }
    *l = n;
}
/// Pose une tuile dans un bloc, à la place `at` (au bout si elle dépasse).
pub fn place(l: &mut Vec<String>, id: &str, block: usize, at: usize) {
    let mut b = blocks(l);
    for x in &mut b { x.retain(|t| t != id); }
    let at = at.min(b[block].len());
    b[block].insert(at, id.into());
    *l = joined(b);
}

/// Tuiles qui existent en grand et en icône seule.
pub const SIZED: [&str; 11] = ["media", "timer", "todos", "foot", "transit", "twitch", "series", "ai", "monitor", "discord", "time"];

/// Absentes d'une barre neuve : utiles seulement à certains.
pub const OPTIONAL: [&str; 12] = ["obs", "tidy", "clip", "notes", "time", "foot", "transit", "twitch", "series", "deck", "discord", "lueur"];

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Config {
    pub mode: String,   // auto | clair | sombre
    pub accent: String, // theme::ACCENTS
    pub size: String,   // s | m | l
    pub fx: String,     // tous | calme | aucun
    pub top: bool,
    pub stretch: bool,  // pleine largeur avec une fenêtre agrandie
    pub autohide: bool,
    pub all_screens: bool,
    pub replace: bool,  // cache la barre de Windows
    pub login: bool,
    /// La touche Windows ouvre AyBar, quand il remplace la barre.
    pub winkey: bool,
    pub tiles: Vec<String>,
    /// Barre des autres écrans, tant qu'ils n'ont pas la leur. Vide : la même que l'écran principal.
    pub second: Vec<String>,
    /// Écrans qui ont leur propre barre : position (« -1920,0 ») et tuiles.
    pub bars: BTreeMap<String, Vec<String>>,
    /// Tuiles en icône seule, par barre : position de l'écran, ou vide pour le principal. `None` : pas encore repris d'AyBar 1.
    pub small: Option<BTreeMap<String, Vec<String>>>,
    /// Tuiles en très grand (limites d'IA : session et semaine en barres), par barre comme `small`.
    pub large: Option<BTreeMap<String, Vec<String>>>,
    /// Barre de relais en marche. `None` : pas encore reprise d'AyBar 1.
    pub relay: Option<bool>,
    /// Jauges de la tuile Ressources, par barre comme `small` : cpu, ram, gpu, ou un disque (« C: »).
    pub gauges: Option<BTreeMap<String, Vec<String>>>,
    /// Raccourcis posés sur la barre, par barre comme `small`. `None` : pas encore repris d'AyBar 1.
    pub bar_decks: Option<BTreeMap<String, Vec<String>>>,
    /// Modèle du petit chat : haiku, sonnet ou opus.
    pub chat_model: String,
    /// Noms choisis pour les apps, par clé.
    pub names: BTreeMap<String, String>,
    /// Secondes à l'horloge.
    pub seconds: bool,
    pub pins: Vec<Pin>,
    pub city: Option<City>,
    pub teams: Vec<Team>, /// Lignes de transport suivies ; la première est celle de la barre.
    pub transit: Vec<super::transit::Line>,
    pub deck: Vec<Button>,
    /// Liens .ics.
    pub feeds: Vec<Feed>,
    pub notes: Option<PathBuf>, /// Dossier des dessins ; à défaut, celui des notes.
    pub drawings: Option<PathBuf>,
    /// Mode cinéma tout seul pendant un film ou un jeu.
    pub cinema: bool,
    pub film: String,   // noir | assombri
    /// Force de l'assombrissement (0 à 1).
    pub dim: f32, /// Assombrissement choisi écran par écran.
    pub dims: BTreeMap<String, f32>,
    /// Playlists et albums Spotify épinglés.
    pub playlists: Vec<Playlist>,
    /// AirPods : pause quand un écouteur quitte l'oreille.
    pub pods_pause: bool,
    /// Comptes Claude : le premier est le principal.
    pub claude: Vec<Claude>, /// La barre ne montre que le premier.
    pub ai_solo: bool, /// Relance la session de 5 h dès qu'elle est finie.
    pub ai_chain: bool,
    /// Foot : les scores restent cachés jusqu'au clic.
    pub no_spoil: bool,
    /// Prévenir quand une limite d'IA atteint ce pourcentage ; 0 : jamais.
    pub ai_alert: u32,
    /// Heure où la journée se termine, pour le temps d'écran.
    pub day_end: u32,
    /// État de la barre de Windows avant qu'AyBar la cache. Gardé jusqu'à ce qu'elle soit rendue : après une coupure, le sien n'est plus le bon.
    pub taskbar: Option<u32>,
    /// Plan d'alimentation à rendre après « Performances élevées ».
    pub plan: Option<String>,
    /// Pendant un jeu : performances élevées sur secteur, apps de fond connues en mode économe.
    pub game: bool,
    /// Textes gardés en haut du presse-papiers. `None` : pas encore repris d'AyBar 1.
    pub clips: Option<Vec<String>>,
    /// Lueur : déjà proposé ; panneau simple (couleur, luminosité, appareils) quand AyBar l'a installé.
    pub glow_asked: bool,
    pub glow_simple: bool,
    /// Agenda : rappel (minutes avant, -1 : aucun) et « en retrait », pour les événements réglés.
    pub events: BTreeMap<String, (i32, bool)>,
    /// Rappels déjà donnés, pour ne pas les répéter au redémarrage.
    pub reminded: Vec<String>,
    /// Volume du réveil et du minuteur, de 0 à 1.
    pub chime: f32,
    /// Où s'ouvre chaque app.
    pub places: Vec<super::places::Place>,
    /// Pastilles de Discord.
    pub discord: super::badge::Badges, /// Apps coupées par « Rien que Discord », à rendre.
    pub solo: Vec<String>,
    /// Dernière durée choisie, en minutes.
    pub minutes: u32, /// Focus : travail, pause, longue pause.
    pub focus: [u32; 3], /// Tours finis ce jour-là.
    pub focus_done: (String, u32), /// Compte en cours.
    pub run: Option<Run>, /// LED de Lueur pendant une sonnerie.
    pub ring_leds: bool,
    /// Everything installé et gardé lancé, pour chercher dans les fichiers.
    pub everything: bool, /// Son installation a déjà été proposée.
    pub everything_asked: bool,
    /// Apps du démarrage coupées par AyBar, pour tout rendre d'un clic.
    pub cut: Vec<String>,
    /// Étagère : fichiers posés sur la barre. Ils restent à leur place sur le disque.
    /// Profils de barre, celui en cours, et les notifications d'avant s'il les coupe.
    pub profiles: Vec<super::profile::Profile>, pub profile: String, pub hushed: Option<String>,
    pub shelf: Vec<String>, /// Montrer un moment le fichier qui vient d'être téléchargé.
    pub got: bool, /// Prévenir avant la pluie.
    pub rain: bool, /// Événements dont on compte les jours : titre et date.
    pub counts: BTreeMap<String, (String, super::time::Day)>,
    /// Ménage : genres à ne pas ranger, lignes à ne pas nettoyer.
    pub tidy_off: Vec<String>,
    pub clean_off: Vec<String>,
    /// Range tout seul une fois par semaine, et quand il l'a fait.
    pub tidy_auto: bool,
    pub tidy_at: i64,
    /// Résumé en quittant un jeu.
    pub recap: bool,
    /// Résumé du matin, et le jour où il a été montré.
    pub morning: bool,
    pub morning_at: String,
    /// Cache les infos perso à l'image pendant un direct (OBS et autres).
    pub stream: bool,
    /// Twitch : chaînes qui préviennent quand elles commencent.
    pub twitch: Vec<String>,
    /// Chaînes montrées en premier, même hors ligne. `None` : celles à cloche, d'avant ce réglage.
    pub twitch_top: Option<Vec<String>>,
    pub series: Vec<crate::core::series::Show>,
    /// Dernier salon vocal d'un serveur, et prévenir quand quelqu'un y arrive.
    pub room: Option<Room>,
    pub room_bell: bool,
    pub evening: Evening,
    pub games: Vec<Game>,
    pub before: Option<Before>,
    /// « J'arrête à » : heure Unix, 0 : rien de prévu.
    pub stop_at: i64,
    /// Prévenir quand les clips d'OBS s'arrêtent.
    pub obs_alert: bool,
    /// Panneaux épinglés : tuile et place à l'écran.
    pub stuck: Vec<(String, i32, i32)>, /// Espace en cours.
    pub live: Option<super::deck::Live>,
    /// Dernière fois que chaque tuile à ouvrir a servi (secondes Unix). Reste sur ce PC.
    pub used: BTreeMap<String, i64>,
    pub from_v1: bool,
    /// Épingles de la barre de Windows reprises : AyBar 1 les montrait sans les noter dans ses réglages.
    pub bar_pins: bool,
    /// Vient d'être installé : le dire au prochain départ, avec la prise en main.
    pub greet: bool,
    /// Tout premier lancement.
    #[serde(skip)] pub fresh: bool,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Room { pub id: String, pub name: String, pub guild: String }
/// Réglages d'un jeu, mis quand il prend l'écran et rendus à la fin. Rien de choisi : le jeu est juste connu.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Game { pub key: String, pub name: String, pub vol: Option<f32>, /// Sortie audio : identifiant et nom.
    pub out: Option<(String, String)>, /// Vocal Discord en tout petit sur l'autre écran.
    pub mini: bool }
/// Ce qu'il y avait avant le jeu.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Before { pub vol: Option<f32>, pub out: Option<String> }
/// Mode soirée : ce qu'il fait, et ce qu'il faudra rendre.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Evening { pub on: bool, pub screens: bool, pub quiet: bool, pub sound: bool, pub level: f32, /// Volume et profil de notifications d'avant.
    pub vol: Option<f32>, pub profile: Option<String> }
impl Default for Evening { fn default() -> Self { Evening { on: false, screens: true, quiet: true, sound: false, level: 0.5, vol: None, profile: None } } }
/// Minuteur en cours, tel qu'il était à la seconde `at`.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Run { pub total: u32, pub left: f32, pub up: bool, pub on: bool, pub focus: u32, pub at: i64 }
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Claude { pub dir: PathBuf, #[serde(default)] pub name: String, #[serde(default)] pub hidden: bool }
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Playlist { pub name: String, pub uri: String }
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Feed { pub url: String, #[serde(default)] pub color: String }
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct City { pub name: String, pub lat: f64, pub lon: f64 }
impl Default for Config {
    fn default() -> Self {
        Config {
            mode: "auto".into(), accent: "corail".into(), size: "m".into(), fx: "tous".into(), top: false, stretch: true, autohide: false, all_screens: true,
            tidy_auto: false, tidy_at: 0, playlists: vec![], game: true, places: vec![], glow_asked: false, glow_simple: false, events: Default::default(), reminded: vec![], chime: 0.5, clips: None, bar_decks: None, large: None, chat_model: "sonnet".into(), dims: Default::default(), discord: Default::default(), solo: vec![], minutes: 15, focus: [25, 5, 15], focus_done: Default::default(), run: None, ring_leds: true, everything: true, everything_asked: false, cut: vec![], shelf: vec![], profiles: vec![], profile: String::new(), hushed: None, got: true, rain: false, counts: Default::default(), tidy_off: vec!["dossiers".into()], clean_off: vec![], recap: true, morning: true, morning_at: String::new(), stream: false, twitch: vec![], twitch_top: None, series: vec![], room: None, room_bell: true, evening: Default::default(), games: vec![], before: None, stop_at: 0, obs_alert: true, stuck: vec![], live: None, used: Default::default(), pods_pause: false, claude: vec![], ai_solo: false, ai_chain: false, no_spoil: false, ai_alert: 80, replace: false, login: false, winkey: true, small: None, relay: None, gauges: None, bars: Default::default(), names: Default::default(), seconds: false, tiles: TILES.iter().map(|t| t.0.to_string()).filter(|t| !OPTIONAL.contains(&t.as_str())).collect(), second: vec![], bar_pins: false, pins: vec![], city: None, teams: vec![], transit: vec![], deck: vec![], feeds: vec![], notes: None, drawings: None, cinema: false, film: "noir".into(), dim: 0.7, day_end: 0, plan: None, taskbar: None, greet: false, from_v1: false, fresh: false,
        }
    }
}
impl Config {
    /// Chaînes qui préviennent : jamais une chaîne qui n'est pas prioritaire.
    pub fn bells(&self) -> Vec<String> { self.top_channels().iter().filter(|x| self.twitch.contains(x)).cloned().collect() }
    pub fn top_channels(&self) -> &[String] { self.twitch_top.as_ref().unwrap_or(&self.twitch) }
    pub fn clean(mut self) -> Self {
        for l in [&mut self.tiles, &mut self.second].into_iter().chain(self.bars.values_mut()) {
            // jusqu'à l'alpha.5, une seule tuile montrait tour à tour musique, minuteur, tâches et volume
            if let Some(i) = l.iter().position(|t| t == "now") {
                l.splice(i..=i, ["media", "timer", "todos"].map(String::from));
                if let Some(i) = l.iter().position(|t| t == "system") { l.insert(i, "sound".into()); }
            }
            let mut seen = std::collections::HashSet::new();
            let mut cuts = 0;
            l.retain(|t| if t == CUT { cuts += 1; cuts < 3 } else { TILES.iter().any(|x| x.0 == t) && seen.insert(t.clone()) });
        }
        let d = Config::default();
        if !["auto", "clair", "sombre"].contains(&self.mode.as_str()) { self.mode = d.mode; }
        if !["noir", "assombri"].contains(&self.film.as_str()) { self.film = d.film; }
        self.dim = self.dim.clamp(0.1, 0.95);
        if self.claude.is_empty() { self.claude.push(Claude { dir: crate::sys::claude::home(), ..Default::default() }); }
        self.day_end = self.day_end.min(6);
        self.minutes = self.minutes.clamp(1, 1440);
        for m in &mut self.focus { *m = (*m).clamp(1, 120); }
        if !crate::ui::ACCENTS.iter().any(|a| a.0 == self.accent) { self.accent = d.accent; }
        if !["s", "m", "l"].contains(&self.size.as_str()) { self.size = d.size; }
        if !["haiku", "sonnet", "opus"].contains(&self.chat_model.as_str()) { self.chat_model = d.chat_model.clone(); }
        if !["tous", "calme", "aucun"].contains(&self.fx.as_str()) { self.fx = d.fx; }
        self
    }
    /// Clé de la barre propre à l'écran placé en `at`, à quelques pixels près.
    fn own(&self, at: (i32, i32)) -> Option<&String> { near(&self.bars, at) }
    /// Tuiles en icône seule sur cet écran. Un écran sans choix à lui suit le principal.
    pub fn small_at(&self, at: (i32, i32)) -> &[String] {
        on_bar(&self.small, at).map_or(&[], |l| l)
    }
    pub fn flip_small(&mut self, at: (i32, i32), id: &str) { let l = self.small_at(at).to_vec(); flip(&mut self.small, l, at, id); }
    /// Taille d'une tuile de `GRAND` : 0 petite, 1 moyenne, 2 grande. Une barre réglée à part ne suit pas la principale.
    pub fn size_at(&self, at: (i32, i32), id: &str) -> usize { if self.small_at(at).iter().any(|t| t == id) { 0 } else if self.large_at(at).iter().any(|t| t == id) { 2 } else { 1 } }
    fn large_at(&self, at: (i32, i32)) -> &[String] { self.large.as_ref().and_then(|m| match near(m, at) { Some(k) if at != (0, 0) => m.get(k), _ if at == (0, 0) || !self.own_bar(at) => m.get(""), _ => None }).map_or(&[], |l| l) }
    pub fn set_size(&mut self, at: (i32, i32), id: &str, n: usize) {
        if (self.size_at(at, id) == 0) != (n == 0) { self.flip_small(at, id); }
        let mut l = self.large_at(at).to_vec();
        l.retain(|t| t != id);
        if n == 2 { l.push(id.into()); }
        let m = self.large.get_or_insert_default();
        let k = if at == (0, 0) { String::new() } else { near(m, at).cloned().unwrap_or(place_key(at)) };
        m.insert(k, l);
    }
    pub fn gauges_at(&self, at: (i32, i32)) -> Vec<String> { on_bar(&self.gauges, at).cloned().unwrap_or_else(|| vec!["cpu".into(), "ram".into()]) }
    pub fn flip_gauge(&mut self, at: (i32, i32), id: &str) { let l = self.gauges_at(at); flip(&mut self.gauges, l, at, id); }
    /// Raccourcis visibles sur cette barre, dans l'ordre du panneau.
    pub fn decks_at(&self, at: (i32, i32)) -> Vec<&Button> { let l = on_bar(&self.bar_decks, at).map_or(&[][..], |l| l); self.deck.iter().filter(|b| l.contains(&b.id)).collect() }
    pub fn flip_deck(&mut self, at: (i32, i32), id: &str) { let l = on_bar(&self.bar_decks, at).cloned().unwrap_or_default(); flip(&mut self.bar_decks, l, at, id); }
    /// Au moins une barre montre la carte graphique.
    pub fn gpu(&self) -> bool { self.uses("monitor") && self.gauges.iter().flat_map(|m| m.values()).flatten().any(|g| g == "gpu") }
    /// L'écran principal est toujours en (0, 0).
    fn apart(&self, at: (i32, i32)) -> bool { at != (0, 0) && !self.second.is_empty() }
    /// Barre allégée d'office, que personne n'a encore réglée.
    pub fn light_bar(&self, at: (i32, i32)) -> bool { self.own(at).is_none() && self.apart(at) && !self.full_second() }
    /// Depuis l'alpha.17, la barre conseillée des autres écrans est complète : elle garde ses tuiles en pleine largeur.
    fn full_second(&self) -> bool { self.small.as_ref().is_some_and(|m| m.contains_key("*")) }
    pub fn own_bar(&self, at: (i32, i32)) -> bool { self.own(at).is_some() || self.apart(at) }
    /// Barre affichée. En pleine largeur (`full`), la place ne manque plus : un écran à la barre allégée reçoit la complète.
    pub fn shown_at(&self, at: (i32, i32), full: bool) -> &Vec<String> { if full && (self.light_bar(at) || !self.own_bar(at)) { &self.tiles } else { self.tiles_at(at) } }
    pub fn tiles_at(&self, at: (i32, i32)) -> &Vec<String> { self.own(at).map_or(if self.apart(at) { &self.second } else { &self.tiles }, |k| &self.bars[k]) }
    /// Tuiles de la barre de relais pour l'écran `at` : les siennes, sinon celles de cet écran et ce que le principal ne montre plus.
    pub fn relay_tiles(&self, at: (i32, i32)) -> Vec<String> {
        if let Some(k) = self.own(RELAY) { return self.bars[k].clone(); }
        let mut b = blocks(self.tiles_at(at));
        for (g, l) in blocks(&self.tiles).into_iter().enumerate() {
            let new: Vec<String> = l.into_iter().filter(|t| !b.iter().flatten().any(|x| x == t)).collect();
            let i = if g == 2 { 0 } else { b[g].len() };
            b[g].splice(i..i, new);
        }
        joined(b)
    }
    pub fn has_relay(&self) -> bool { self.own(RELAY).is_some() }
    /// Avant un premier changement : la barre de relais part de ce qu'elle montrait.
    pub fn own_relay(&mut self, at: (i32, i32)) {
        if self.has_relay() { return; }
        let big = GRAND.into_iter().filter(|t| self.size_at(at, t) == 2).map(String::from).collect();
        let (t, s, g, d) = (self.relay_tiles(at), self.small_at(at).to_vec(), self.gauges_at(at), on_bar(&self.bar_decks, at).cloned().unwrap_or_default());
        self.bar_decks.get_or_insert_default().insert(place_key(RELAY), d);
        self.bars.insert(place_key(RELAY), t);
        self.small.get_or_insert_default().insert(place_key(RELAY), s);
        self.gauges.get_or_insert_default().insert(place_key(RELAY), g);
        self.large.get_or_insert_default().insert(place_key(RELAY), big);
    }
    pub fn reset_relay(&mut self) { let k = place_key(RELAY); self.bars.remove(&k); for m in [&mut self.small, &mut self.gauges, &mut self.bar_decks, &mut self.large].into_iter().flatten() { m.remove(&k); } }
    /// Tuiles montrées sur l'écran `at`, et la barre dont suivre les tailles et les jauges.
    pub fn look(&self, at: (i32, i32), full: bool, relaying: bool) -> (Vec<String>, (i32, i32)) {
        if relaying && at != (0, 0) && self.relay != Some(false) { (self.relay_tiles(at), if self.has_relay() { RELAY } else { at }) } else { (self.shown_at(at, full).clone(), at) }
    }
    pub fn event(&self, k: &str) -> (i32, bool) { self.events.get(k).copied().unwrap_or((10, false)) }
    pub fn dim_at(&self, at: (i32, i32)) -> f32 { near(&self.dims, at).map_or(self.dim, |k| self.dims[k]).clamp(0.1, 0.95) }
    pub fn set_dim(&mut self, at: (i32, i32), v: f32) { let k = near(&self.dims, at).cloned().unwrap_or(format!("{},{}", at.0, at.1)); self.dims.insert(k, v); }
    /// Tuiles à modifier. Un écran qui suivait la barre principale prend la sienne.
    pub fn edit_tiles(&mut self, at: Option<(i32, i32)>) -> &mut Vec<String> {
        let Some(at) = at else { return &mut self.tiles };
        let k = self.own(at).cloned().unwrap_or(format!("{},{}", at.0, at.1));
        let t = self.tiles_at(at).clone();
        self.bars.entry(k).or_insert(t)
    }
    pub fn follow_main(&mut self, at: (i32, i32)) { if let Some(k) = self.own(at).cloned() { self.bars.remove(&k); } self.second.clear(); for m in [&mut self.small, &mut self.gauges].into_iter().flatten() { m.remove("*"); } }
    /// Tuile présente sur au moins un écran.
    pub fn uses(&self, t: &str) -> bool { self.tiles.iter().chain(&self.second).chain(self.bars.values().flatten()).any(|x| x == t) }
    pub fn notes_dir(&self) -> PathBuf { self.notes.clone().unwrap_or_else(|| {
        let old = PathBuf::from(std::env::var_os("USERPROFILE").unwrap_or_default()).join("Documents").join("Notes");
        // OneDrive déplace « Documents » : les notes vont dans le vrai, sauf s'il y en a déjà dans l'ancien
        if old.is_dir() { return old; }
        crate::sys::tidy::known(&windows::Win32::UI::Shell::FOLDERID_Documents).map_or(old, |d| d.join("Notes"))
    }) }
    pub fn draw_dir(&self) -> PathBuf { self.drawings.clone().unwrap_or_else(|| self.notes_dir()) }
    pub fn folder(&mut self, id: &str) -> Option<&mut Folder> { find(&mut self.pins, id) }
}
/// Dossier sans le début, le même pour tous : « Desktop\\Notes ».
pub fn short(p: &Path) -> String {
    let home = std::env::var_os("USERPROFILE").map(PathBuf::from).unwrap_or_default();
    p.strip_prefix(&home).ok().filter(|s| !s.as_os_str().is_empty()).unwrap_or(p).to_string_lossy().into()
}
/// Choix d'une barre, sinon celui des autres écrans (« * »), sinon celui de la principale.
pub fn on_bar(m: &Option<BTreeMap<String, Vec<String>>>, at: (i32, i32)) -> Option<&Vec<String>> {
    let m = m.as_ref()?;
    if at == (0, 0) { return m.get(""); }
    near(m, at).and_then(|k| m.get(k)).or(m.get("*")).or(m.get(""))
}
/// Ajoute ou retire `id` de la liste `l`, et la garde pour cette barre.
fn flip(m: &mut Option<BTreeMap<String, Vec<String>>>, mut l: Vec<String>, at: (i32, i32), id: &str) {
    if l.iter().any(|t| t == id) { l.retain(|t| t != id); } else { l.push(id.into()); }
    let m = m.get_or_insert_default();
    let k = if at == (0, 0) { String::new() } else { near(m, at).cloned().unwrap_or(place_key(at)) };
    m.insert(k, l);
}
fn near<T>(m: &BTreeMap<String, T>, at: (i32, i32)) -> Option<&String> {
    m.keys().find(|k| k.split_once(',').and_then(|(x, y)| Some((x.parse::<i32>().ok()?, y.parse::<i32>().ok()?))).is_some_and(|p| p.0.abs_diff(at.0) < 9 && p.1.abs_diff(at.1) < 9))
}
pub fn find<'a>(l: &'a mut [Pin], id: &str) -> Option<&'a mut Folder> {
    for p in l {
        if let Pin::Folder(f) = p {
            if f.id == id { return Some(f); }
            if let Some(x) = find(&mut f.apps, id) { return Some(x); }
        }
    }
    None
}

pub fn dir() -> PathBuf { std::env::var_os("AYBAR_DIR").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join("AyBar 2")) }
pub fn read<T: serde::de::DeserializeOwned>(p: &Path) -> Option<T> { serde_json::from_slice(&std::fs::read(p).ok()?).ok() }
/// Fichiers à ne jamais perdre : copiés une fois par jour dans `copies`, sept jours gardés.
pub const KEPT: [&str; 6] = ["reglages.json", "taches.json", "reveils.json", "agenda.json", "pense-bete.json", "temps.json"];
fn copies(dir: &Path) -> Vec<PathBuf> {
    let mut l: Vec<PathBuf> = std::fs::read_dir(dir.join("copies")).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect();
    l.sort();
    l
}
/// `day` : « 2026-12-29 ». Un fichier illisible n'est pas copié.
pub fn keep_copies(dir: &Path, day: &str) {
    let to = dir.join("copies").join(day);
    if to.exists() || std::fs::create_dir_all(&to).is_err() { return; }
    for n in KEPT { if read::<Value>(&dir.join(n)).is_some() { let _ = std::fs::copy(dir.join(n), to.join(n)); } }
    let l = copies(dir);
    for d in &l[..l.len().saturating_sub(7)] { let _ = std::fs::remove_dir_all(d); }
}
/// Comme `read`, mais un fichier illisible est mis de côté, puis repris de la copie la plus récente qui se lit.
pub fn recover<T: serde::de::DeserializeOwned>(p: &Path) -> Option<T> {
    if let Some(v) = read(p) { return Some(v); }
    if !p.exists() { return None; }
    let _ = std::fs::copy(p, p.with_extension("illisible.json"));
    let v = copies(p.parent()?).iter().rev().find_map(|d| read(&d.join(p.file_name()?)));
    crate::sys::log(&format!("{} illisible : {}", p.display(), if v.is_some() { "repris de la dernière copie" } else { "mis de côté" }));
    v
}
/// Écriture en deux temps, et vraiment sur le disque avant de remplacer l'ancien : une coupure ne laisse jamais un fichier vide ou à moitié écrit.
fn put(p: &Path, b: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    if let Some(d) = p.parent() { std::fs::create_dir_all(d)?; }
    let tmp = p.with_extension("tmp");
    let mut f = std::fs::File::create(&tmp)?;
    f.write_all(b)?;
    f.sync_all()?;
    drop(f);
    std::fs::rename(&tmp, p)
}
/// Un antivirus tient parfois le fichier un instant : quelques essais.
fn insist(p: &Path, b: &[u8]) {
    let mut r = put(p, b);
    for ms in [50, 200, 800, 2000] { if r.is_ok() { return; } std::thread::sleep(std::time::Duration::from_millis(ms)); r = put(p, b); }
    if let Err(e) = r { crate::sys::log(&format!("{} pas enregistré : {e}", p.display())); }
}
pub fn write<T: Serialize>(p: &Path, v: &T) { if let Ok(b) = serde_json::to_vec_pretty(v) { insist(p, &b); } }
enum Pen { File(PathBuf, Vec<u8>), Done(std::sync::mpsc::Sender<()>) }
static PEN: std::sync::OnceLock<std::sync::mpsc::Sender<Pen>> = std::sync::OnceLock::new();
/// Depuis l'interface : le disque travaille sur un autre fil, dans l'ordre. `flush` attend la fin.
pub fn later<T: Serialize>(p: &Path, v: &T) {
    let Ok(b) = serde_json::to_vec_pretty(v) else { return };
    let pen = PEN.get_or_init(|| {
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || for x in rx { match x { Pen::File(p, b) => insist(&p, &b), Pen::Done(t) => { let _ = t.send(()); } } });
        tx
    });
    let _ = pen.send(Pen::File(p.into(), b));
}
pub fn flush() {
    let (tx, rx) = std::sync::mpsc::channel();
    if PEN.get().is_some_and(|p| p.send(Pen::Done(tx)).is_ok()) { let _ = rx.recv_timeout(std::time::Duration::from_secs(4)); }
}
pub fn load() -> Config {
    let p = dir().join("reglages.json");
    let v1 = PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join("AyBar").join("config.json");
    if let Some(c) = recover::<Config>(&p) {
        let mut c = c.clean();
        if c.from_v1 && !c.bar_pins { bar_pins(&mut c, None, &read(&v1).unwrap_or_default()); write(&p, &c); }
        if c.from_v1 && c.small.is_none() { c.small = Some(small(&read(&v1).unwrap_or_default())); write(&p, &c); }
        if c.from_v1 && c.gauges.is_none() { c.gauges = Some(gauges(&read(&v1).unwrap_or_default(), &drives())); write(&p, &c); }
        if c.from_v1 && c.bar_decks.is_none() { c.bar_decks = Some(bar_decks(&read(&v1).unwrap_or_default())); write(&p, &c); }
        if c.from_v1 && c.relay.is_none() { relay(&mut c, &read(&v1).unwrap_or_default(), &drives()); write(&p, &c); }
        return c;
    }
    let c = match read::<Value>(&v1) {
        Some(v) => { let mut c = import(&v); relay(&mut c, &v, &drives()); bar_pins(&mut c, Some(&v["pinOrder"]), &v); c }
        // rien à régler : AyBar prend la place de la barre de Windows, qui revient dès qu'il se ferme
        None => Config { replace: true, ..Default::default() },
    };
    let c = Config { fresh: true, ..c };
    write(&p, &c);
    // la note en cours dans AyBar 1 devient un fichier à part ; l'original ne bouge pas
    if let Ok(t) = std::fs::read_to_string(v1.with_file_name("notes.md")) { let f = c.notes_dir().join("Note d'AyBar 1.md"); if !t.trim().is_empty() && !f.exists() { let _ = std::fs::create_dir_all(c.notes_dir()).and_then(|_| std::fs::write(f, t)); } }
    c
}
/// Ajoute les apps de la barre de Windows. `order` : premier passage depuis AyBar 1, tout reprend la place qu'il montrait ; sinon elles vont à la fin.
fn bar_pins(c: &mut Config, order: Option<&Value>, v1: &Value) { join(c, crate::sys::setup::taskbar(), order, v1); c.bar_pins = true; }
fn join(c: &mut Config, bar: Vec<(String, PinApp)>, order: Option<&Value>, v1: &Value) {
    use crate::sys::apps::key_of;
    let low = |v: &Value| -> Vec<String> { v.as_array().into_iter().flatten().filter_map(|x| Some(x.as_str()?.to_lowercase())).collect() };
    let hidden = low(&v1["hiddenPins"]);
    let mut have = vec![];
    crate::bar::flat(&c.pins, &mut have);
    let mut have: Vec<String> = have.iter().map(|a| key_of(&a.path)).collect();
    // (repère d'AyBar 1, rang quand rien n'est choisi : apps de Windows, d'AyBar, dossiers)
    let mut l: Vec<(String, u8, Pin)> = c.pins.drain(..).map(|p| match &p { Pin::App(a) => (a.path.to_lowercase(), 1, p), Pin::Folder(f) => (format!("folder:{}", f.id).to_lowercase(), 2, p) }).collect();
    for (from, app) in bar {
        if hidden.contains(&from) { continue; }
        let k = key_of(&app.path);
        // déjà là : AyBar 1 la montrait à la place de celle de Windows
        if have.contains(&k) {
            if let Some(i) = l.iter().position(|x| order.is_some() && matches!(&x.2, Pin::App(a) if key_of(&a.path) == k)) { let p = l.remove(i).2; l.push((from, 0, p)); }
            continue;
        }
        have.push(k);
        l.push((from, 0, Pin::App(app)));
    }
    if let Some(o) = order { let o = low(o); l.sort_by_key(|x| (o.iter().position(|k| *k == x.0).unwrap_or(o.len()), x.1)); }
    c.pins = l.into_iter().map(|x| x.2).collect();
}
/// Tuile qui remplace un widget d'AyBar 1.
fn tile(w: &str) -> Option<&'static str> {
    let t = match w {
        "search" | "everything" | "calc" | "trash" | "settings" => "start",
        "claude" => "ai",
        "procs" | "storage" | "cpu" | "ram" | "gpu" => "monitor",
        "snippets" | "clipboard" => "clip",
        "screentime" => "time",
        "mic" => "sound",
        "status" | "tray" | "network" | "battery" | "lang" | "cinema" | "airpods" | "brightness" | "awake" => "system",
        "agenda" | "weather" => "clock",
        "discordsolo" => "discord",
        w => w,
    };
    TILES.iter().map(|x| x.0).find(|x| *x == t)
}
/// Tuiles mises en icône seule dans AyBar 1. Ses widgets regroupés ici dans une même tuile ne comptent pas.
fn small(v: &Value) -> BTreeMap<String, Vec<String>> {
    let list = |v: &Value| -> Vec<String> { v.as_array().into_iter().flatten().filter_map(|w| tile(w.as_str()?)).filter(|t| SIZED.contains(t) && *t != "monitor").map(String::from).collect() };
    let mut m: BTreeMap<_, _> = v["widgetsScreens"].as_object().into_iter().flatten().map(|(k, _)| (k.clone(), list(&v["iconWidgetsSecondary"]))).collect();
    m.extend(v["iconWidgetsScreens"].as_object().into_iter().flatten().map(|(k, l)| (k.clone(), list(l))));
    m.insert(String::new(), list(&v["iconWidgets"]));
    m
}
/// AyBar 1 posait les premiers raccourcis sur la barre : combien, par écran.
fn bar_decks(v: &Value) -> BTreeMap<String, Vec<String>> {
    let first = |n: &Value| -> Vec<String> { v["deckButtons"].as_array().into_iter().flatten().take(n.as_u64().unwrap_or(0) as usize).filter_map(|b| b["id"].as_str()).map(String::from).collect() };
    let mut m: BTreeMap<_, _> = v["widgetsScreens"].as_object().into_iter().flatten().map(|(k, _)| (k.clone(), first(&v["deckBarSecondary"]))).collect();
    m.extend(v["deckBarScreens"].as_object().into_iter().flatten().map(|(k, n)| (k.clone(), first(n))));
    m.insert(String::new(), first(&v["deckBar"]));
    m
}
/// Barre « plein écran » d'AyBar 1, avec ses tuiles en icône et ses jauges.
fn relay(c: &mut Config, v: &Value, disks: &[String]) {
    c.relay = Some(true);
    let Some(id) = v["fsBarScreens"].as_object().and_then(|m| m.values().find_map(Value::as_str)) else { return };
    let Some(b) = v["savedBars"].as_array().and_then(|l| l.iter().find(|b| b["id"] == id)) else { return };
    let mut seen = std::collections::HashSet::new();
    let list = |v: &Value| -> Vec<&'static str> { v.as_array().into_iter().flatten().filter_map(|w| tile(w.as_str()?)).collect() };
    let t: Vec<String> = list(&b["widgets"]).into_iter().filter(|t| seen.insert(*t)).map(String::from).collect();
    if t.is_empty() { return; }
    let k = place_key(RELAY);
    c.small.get_or_insert_default().insert(k.clone(), list(&b["iconWidgets"]).into_iter().filter(|t| SIZED.contains(t) && *t != "monitor").map(String::from).collect());
    if let Some(l) = gauges(b, disks).remove("") { c.gauges.get_or_insert_default().insert(k.clone(), l); }
    c.bars.insert(k, t);
}
/// Jauges qu'AyBar 1 montrait sur chaque barre. Son widget Stockage : tous les disques.
fn gauges(v: &Value, disks: &[String]) -> BTreeMap<String, Vec<String>> {
    let list = |v: &Value| -> Vec<String> {
        let has = |w: &str| v.as_array().is_some_and(|l| l.iter().any(|x| x == w));
        let mut l: Vec<String> = ["cpu", "ram", "gpu"].into_iter().filter(|w| has(w)).map(String::from).collect();
        if has("storage") { l.extend(disks.iter().cloned()); }
        if l.is_empty() { l = vec!["cpu".into(), "ram".into()]; }
        l
    };
    let mut m: BTreeMap<_, _> = v["widgetsScreens"].as_object().into_iter().flatten().map(|(k, l)| (k.clone(), list(l))).collect();
    m.insert(String::new(), list(&v["widgets"]));
    m
}
fn drives() -> Vec<String> { crate::sys::stats::disks().into_iter().map(|d| d.0).collect() }
/// Réglages d'AyBar 1 → 2 : apps, dossiers et leur couleur, ordre, mode, accent, taille, ville.
pub fn import(v: &Value) -> Config {
    let s = |k: &str| v[k].as_str().unwrap_or("");
    fn pin(v: &Value) -> Option<Pin> {
        let name = v["name"].as_str().unwrap_or("").to_string();
        if v["type"] == "folder" {
            let apps = v["apps"].as_array().map(|l| l.iter().filter_map(pin).collect()).unwrap_or_default();
            return Some(Pin::Folder(Folder { id: v["id"].as_str()?.into(), name, color: v["color"].as_str().unwrap_or("").into(), apps }));
        }
        Some(Pin::App(PinApp { path: v["path"].as_str()?.into(), name }))
    }
    fn paths(l: &[Pin], o: &mut Vec<String>) { for p in l { match p { Pin::App(a) => o.push(a.path.to_lowercase()), Pin::Folder(f) => paths(&f.apps, o) } } }
    let mut pins: Vec<Pin> = v["pins"].as_array().map(|l| l.iter().filter_map(pin).collect()).unwrap_or_default();
    // une app déjà rangée dans un dossier n'est pas montrée deux fois
    let mut filed = vec![];
    for p in &pins { if let Pin::Folder(f) = p { paths(&f.apps, &mut filed); } }
    pins.retain(|p| !matches!(p, Pin::App(a) if filed.contains(&a.path.to_lowercase())));
    let order: Vec<&str> = v["pinOrder"].as_array().map(|l| l.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
    pins.sort_by_key(|p| { let k = match p { Pin::App(a) => a.path.to_lowercase(), Pin::Folder(f) => format!("folder:{}", f.id) }; order.iter().position(|o| *o == k).unwrap_or(order.len()) });
    let c = &v["city"];
    let old = |v: &Value| -> Vec<String> { v.as_array().into_iter().flatten().filter_map(|w| tile(w.as_str()?)).map(String::from).collect() };
    let main = old(&v["widgets"]);
    let tiles = TILES.iter().map(|t| t.0.to_string()).filter(|t| !OPTIONAL.contains(&t.as_str()) || main.contains(t)).collect();
    let bars = v["widgetsScreens"].as_object().into_iter().flatten().map(|(k, l)| (k.clone(), old(l))).filter(|x| !x.1.is_empty()).collect();
    let names = v["appNames"].as_object().into_iter().flatten().filter_map(|(k, n)| Some((k.strip_prefix("aumid:").unwrap_or(k).to_string(), n.as_str().filter(|n| !n.is_empty())?.to_string()))).collect();
    // un élément illisible est laissé de côté, sans perdre les autres
    fn list<T: serde::de::DeserializeOwned>(v: &Value) -> Vec<T> { v.as_array().into_iter().flatten().filter_map(|x| serde_json::from_value(x.clone()).ok()).collect() }
    Config {
        mode: match s("mode") { "light" => "clair", "dark" => "sombre", _ => "auto" }.into(),
        size: match s("size") { "small" => "s", "large" => "l", _ => "m" }.into(),
        accent: if s("accent") == "wallpaper" { "fond" } else { "corail" }.into(),
        fx: match s("fx") { "calm" => "calme", "off" => "aucun", _ => "tous" }.into(),
        top: s("position") == "top", stretch: v["expandOnMax"] != false, pins, tiles, bars, names, seconds: v["clockSeconds"] == true, teams: list(&v["footTeams"]), deck: list(&v["deckButtons"]), feeds: list(&v["calendars"]), notes: Some(s("notesDir")).filter(|d| !d.is_empty()).map(PathBuf::from), drawings: Some(s("drawDir")).filter(|d| !d.is_empty()).map(PathBuf::from), from_v1: true, fresh: false, small: Some(small(v)), gauges: Some(gauges(v, &drives())),
        playlists: list(&v["spotifyPins"]), pods_pause: v["airpodsPause"] == true, ai_chain: v["claudeChain"] == true, no_spoil: v["footNoSpoil"] == true, claude: claude(v), ai_alert: v["claudeAlert"].as_u64().unwrap_or(80) as u32,
        cinema: v["cinema"] == true, day_end: v["screenDayEnd"].as_u64().unwrap_or(0) as u32,
        city: c["lat"].as_f64().zip(c["lon"].as_f64()).map(|(lat, lon)| City { name: c["name"].as_str().unwrap_or("Ma ville").into(), lat, lon }),
        ..Default::default()
    }.clean()
}
/// Comptes d'AyBar 1 : le principal d'abord, les masqués gardés à part.
fn claude(v: &Value) -> Vec<Claude> {
    let mut dirs = vec![crate::sys::claude::home()];
    for d in v["claudeDirs"].as_array().into_iter().flatten().filter_map(|d| d.as_str()) { let d = PathBuf::from(d); if !dirs.contains(&d) { dirs.push(d); } }
    let same = |d: &Path, v: &Value| v.as_str().is_some_and(|s| Path::new(s) == d);
    dirs.sort_by_key(|d| !same(d, &v["claudeMain"]));
    dirs.into_iter().map(|d| Claude { name: v["claudeNames"][d.to_string_lossy().as_ref()].as_str().unwrap_or("").into(), hidden: v["claudeHidden"].as_array().is_some_and(|l| l.iter().any(|h| same(&d, h))), dir: d }).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn copies_du_jour() {
        let d = std::env::temp_dir().join(format!("aybar-copies-{}", std::process::id()));
        let f = d.join("taches.json");
        for i in 1..=9 { write(&f, &vec![i]); keep_copies(&d, &format!("2026-12-{i:02}")); }
        write(&f, &vec![99]);
        keep_copies(&d, "2026-12-09");
        assert_eq!((copies(&d).len(), recover::<Vec<i32>>(&f)), (7, Some(vec![99])));
        std::fs::write(&f, "[1, 2").unwrap();
        keep_copies(&d, "2026-12-10");
        assert_eq!(recover::<Vec<i32>>(&f), Some(vec![9]), "la copie abîmée du 10 n'existe pas");
        assert!(d.join("taches.illisible.json").exists() && recover::<Vec<i32>>(&d.join("absent.json")).is_none());
        let _ = std::fs::remove_dir_all(&d);
    }
    #[test]
    fn icons_only() {
        let v = serde_json::json!({ "iconWidgets": ["todos", "claude", "storage"], "iconWidgetsSecondary": ["weather", "todos"], "widgetsScreens": { "1920,0": [], "-1920,0": [] }, "iconWidgetsScreens": { "-1920,0": ["screentime", "timer"] } });
        let mut c = Config { small: Some(small(&v)), ..Default::default() };
        assert_eq!((c.small_at((0, 0)), c.small_at((-1920, 1)), c.small_at((1920, 0))), (&["todos".into(), "ai".into()][..], &["time".into(), "timer".into()][..], &["todos".into()][..]));
        assert_eq!(c.small_at((0, 1080)), c.small_at((0, 0)));
        c.flip_small((0, 1080), "todos");
        c.flip_small((0, 0), "media");
        assert_eq!((c.small_at((0, 1080)), c.small_at((0, 0)).len()), (&["ai".into()][..], 3));
    }
    #[test]
    fn one_dim_per_screen() {
        let mut c = Config { dim: 0.7, ..Default::default() };
        c.set_dim((0, 0), 0.4);
        c.set_dim((-1920, 1), 0.9);
        assert_eq!((c.dim_at((0, 0)), c.dim_at((-1920, 0)), c.dim_at((1920, 0)), c.dims.len()), (0.4, 0.9, 0.7, 2));
    }
    #[test]
    fn relay_bar() {
        let l = |s: &str| s.split(' ').map(String::from).collect::<Vec<_>>();
        let at = (-1920, 0);
        let mut c = Config { tiles: l("start apps media todos lueur sound clock"), second: l("start apps monitor sound clock"), ..Default::default() };
        // d'office : celle de l'écran, et ce que le principal ne montre plus
        assert_eq!(c.look(at, false, true).0.join(" "), "start apps | monitor media todos | lueur sound clock");
        assert_eq!((c.look(at, false, false).0.len(), c.look((0, 0), false, true).0.len()), (5, 7));
        c.own_relay(at);
        nudge(c.edit_tiles(Some(RELAY)), "media", -1);
        c.flip_small(RELAY, "todos");
        assert_eq!((c.look(at, false, true).0.join(" ").as_str(), c.look(at, false, true).1), ("start apps | media monitor todos | lueur sound clock", RELAY));
        assert!(c.small_at(RELAY) == ["todos"] && c.small_at(at).is_empty() && c.tiles_at(at).len() == 5);
        c = c.clean();
        assert!(c.has_relay());
        c.reset_relay();
        assert!(!c.has_relay());
        // celle d'AyBar 1
        let v = serde_json::json!({ "fsBarScreens": { "-1920,0": "b" }, "savedBars": [{ "id": "a", "widgets": ["foot"] }, { "id": "b", "widgets": ["start", "gpu", "claude", "media", "todos", "mic"], "iconWidgets": ["todos"] }] });
        relay(&mut c, &v, &[]);
        assert_eq!((c.bars[&place_key(RELAY)].join(" ").as_str(), c.small_at(RELAY), c.gauges_at(RELAY)), ("start monitor ai media todos sound", &["todos".to_string()][..], vec!["gpu".to_string()]));
    }
    #[test]
    fn three_blocks() {
        let l = |s: &str| s.split(' ').map(String::from).collect::<Vec<_>>();
        let mut t = l("start apps media ai lueur sound clock");
        assert_eq!(blocks(&t), [l("start apps"), l("media ai"), l("lueur sound clock")]);
        nudge(&mut t, "media", -1);
        assert_eq!(t.join(" "), "start apps media | ai | lueur sound clock");
        nudge(&mut t, "start", -1);
        nudge(&mut t, "ai", 1);
        assert_eq!(t.join(" "), "start apps media | | ai lueur sound clock");
        place(&mut t, "sound", 1, 9);
        place(&mut t, "clock", 0, 0);
        assert_eq!(t.join(" "), "clock start apps media | sound | ai lueur");
        let c = Config { tiles: l("start | nope media media | | sound"), ..Default::default() }.clean();
        assert_eq!(c.tiles.join(" "), "start | media | sound");
    }
    #[test]
    fn decks_per_bar() {
        let v = serde_json::json!({ "deckButtons": [{ "id": "a" }, { "id": "b" }], "deckBar": 0, "deckBarScreens": { "-1920,0": 1 } });
        let mut c = Config { bar_decks: Some(bar_decks(&v)), deck: ["a", "b"].map(|i| Button { mood: None, id: i.into(), label: String::new(), icon: String::new(), color: String::new(), steps: vec![], wins: vec![] }).to_vec(), ..Default::default() };
        let ids = |c: &Config, at| c.decks_at(at).iter().map(|b| b.id.clone()).collect::<String>();
        assert_eq!((ids(&c, (0, 0)), ids(&c, (-1920, 0))), (String::new(), "a".into()));
        c.flip_deck((-1920, 0), "b");
        c.flip_deck((0, 0), "b");
        assert_eq!((ids(&c, (0, 0)), ids(&c, (-1920, 0))), ("b".into(), "ab".into()));
    }
    #[test]
    fn gauges_per_bar() {
        let v = serde_json::json!({ "widgets": ["start", "claude"], "widgetsScreens": { "-1920,0": ["storage", "gpu", "cpu", "ram"] } });
        let mut c = Config { gauges: Some(gauges(&v, &["C:".into(), "D:".into()])), ..Default::default() };
        assert_eq!((c.gauges_at((0, 0)).join(" "), c.gauges_at((-1920, 0)).join(" ")), ("cpu ram".into(), "cpu ram gpu C: D:".into()));
        assert!(c.gpu());
        c.flip_gauge((-1920, 0), "gpu");
        assert!(!c.gpu() && c.gauges_at((-1920, 0)).len() == 4);
        assert_eq!(Config::default().gauges_at((0, 0)).len(), 2);
    }
    #[test]
    fn same_order_as_v1() {
        let app = |n: &str| Pin::App(PinApp { path: format!("C:\\{n}.exe"), name: n.into() });
        let folder = |n: &str| Pin::Folder(Folder { id: n.into(), name: n.into(), color: String::new(), apps: vec![] });
        let bar = || vec![("w\\edge.lnk".to_string(), PinApp { path: "C:\\edge.exe".into(), name: "edge".into() }), ("w\\b.lnk".to_string(), PinApp { path: "C:\\b.exe".into(), name: "b".into() })];
        let go = |order: Option<Value>| {
            let mut c = Config { pins: vec![folder("d"), app("a"), app("b")], ..Default::default() };
            join(&mut c, bar(), order.as_ref(), &serde_json::json!({}));
            c.pins.iter().map(|p| match p { Pin::App(a) => a.name.clone(), Pin::Folder(f) => f.name.clone() }).collect::<Vec<_>>().join(" ")
        };
        assert_eq!(go(Some(Value::Null)), "edge b a d");
        assert_eq!(go(Some(serde_json::json!(["folder:d", "w\\edge.lnk", "C:\\a.exe"]))), "d edge a b");
        assert_eq!(go(None), "d a b edge");
    }
    #[test]
    fn reprise_v1() {
        let v = serde_json::json!({ "mode": "light", "size": "medium", "expandOnMax": true, "pinOrder": ["folder:b", "folder:a"], "widgets": ["apps", "foot", "lueur"], "clockSeconds": true, "appNames": { "aumid:x.y!app": "WhatsApp" }, "widgetsScreens": { "-1920,0": ["start", "taskview", "apps", "space", "cpu", "ram", "screentime", "status", "clock", "settings"] }, "footTeams": [{ "id": "83", "name": "Barcelona", "remind": 15, "agenda": false }], "deckButtons": [{ "id": "x", "label": "Clip", "icon": "lib:dkRec", "steps": [{ "type": "app", "value": "C:\\a.vbs", "wait": 0 }] }, 3], "pins": [
            { "type": "app", "path": "C:\\X\\Spotify.exe", "name": "Spotify" }, { "type": "app", "path": "C:\\X\\Seule.exe", "name": "Seule" },
            { "type": "folder", "id": "a", "name": "MEDIAS", "color": "#30d158", "apps": [{ "path": "c:\\x\\spotify.exe", "name": "Spotify" }, { "type": "folder", "id": "c", "name": "FC26", "apps": [] }] },
            { "type": "folder", "id": "b", "name": "JEUX", "color": "#bf5af2" }] });
        let mut c = import(&v);
        let names: Vec<&str> = c.pins.iter().map(|p| match p { Pin::App(a) => a.name.as_str(), Pin::Folder(f) => f.name.as_str() }).collect();
        assert_eq!(names, ["JEUX", "MEDIAS", "Seule"]);
        assert_eq!(c.mode, "clair");
        assert_eq!((c.teams[0].remind, c.deck.len(), c.deck[0].steps[0].kind.as_str()), (15, 1, "app"));
        assert!(c.tiles.contains(&"foot".into()) && c.tiles.contains(&"lueur".into()) && !c.tiles.contains(&"deck".into()));
        assert_eq!(c.tiles_at((-1920, -1)), &["start", "apps", "monitor", "time", "system", "clock"]);
        let old: Config = serde_json::from_str(r#"{"tiles":["apps","now","system"]}"#).unwrap();
        assert_eq!(old.clean().tiles, ["apps", "media", "timer", "todos", "sound", "system"]);
        assert!(c.tiles_at((0, 0)).contains(&"foot".into()) && !c.tiles.contains(&"time".into()) && c.uses("time"));
        c.edit_tiles(Some((1920, 0))).retain(|t| t != "foot");
        assert!(c.own_bar((1920, 0)) && !c.tiles_at((1920, 0)).contains(&"foot".into()) && c.tiles.contains(&"foot".into()));
        c.follow_main((1920, 0));
        assert_eq!((c.tiles_at((1920, 0)) == &c.tiles, c.names["x.y!app"].as_str(), c.seconds), (true, "WhatsApp", true));
        assert_eq!(c.folder("c").unwrap().name, "FC26");
        let again: Config = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
        assert_eq!(again, c);
    }
    #[test]
    fn valeurs_inconnues() {
        let c: Config = serde_json::from_str(r#"{"mode":"xx","accent":"vert","tiles":["clock","clock","vieux"]}"#).unwrap();
        let c = c.clean();
        assert_eq!((c.mode.as_str(), c.accent.as_str(), c.tiles.len()), ("auto", "corail", 1));
    }
}
