//! Profils de barre : une barre par moment (cours, jeu, film), et ce qui change avec elle.
use super::config::{place_key, Config, Pin, CUT, RELAY};
use super::setup::Has;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

type Bars = Option<BTreeMap<String, Vec<String>>>;
/// Tout ce qui fait une barre, sur tous les écrans. Le profil en cours est dans `Config` ; les autres attendent ici.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Suit { pub tiles: Vec<String>, second: Vec<String>, bars: BTreeMap<String, Vec<String>>, small: Bars, large: Bars, gauges: Bars, decks: Bars }
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Profile { pub id: String, pub name: String, pub icon: String, pub color: String, pub suit: Suit, /// Notifications de Windows coupées.
    pub quiet: bool, /// Ni pastille Discord, ni annonce de live, de série ou de vocal.
    pub calm: bool, /// Lance un Focus en arrivant.
    pub focus: bool, /// Épingles cachées : clé d'app ou identifiant de dossier.
    pub hide: Vec<String> }
/// Profil de départ, celui d'avant les profils. Il ne se supprime pas.
pub const HOME: &str = "habituel";
/// Icône d'origine de Démarrer. Sans couleur choisie, celle d'accent.
pub const LOGO: &str = "logo";
pub const MAX: usize = 12;

/// Barre de base, faite avec deux écrans : la principale, celle des autres, et celle qui réunit tout (relais, ou écran unique).
/// Au choix à l'accueil et dans « Nouveau profil ». Elles portent le logo et la couleur d'accent.
pub struct Base { pub name: &'static str, pub line: &'static str, main: &'static str, other: &'static str, all: &'static str, /// Limites d'IA en très grand quand tout est sur une barre.
    big: bool }
pub const BASES: [Base; 4] = [
    Base { name: "Complet", line: "Foot et transports", big: true, main: "start apps | media todos foot discord twitch series deck transit | lueur notes sound system clock", other: "start apps | monitor timer time discord deck clip tidy ai | sound system clock",
        all: "start apps | monitor ai media todos foot timer time discord twitch series deck transit tidy clip | lueur notes system sound clock" },
    Base { name: "Foot", line: "Foot, séries et lives", big: false, main: "start apps | media todos foot discord series deck | notes sound system clock", other: "start apps | monitor timer discord twitch clip tidy | sound system clock",
        all: "start apps | monitor media todos foot timer discord twitch series deck clip tidy | notes system sound clock" },
    Base { name: "Lives", line: "Lives et séries", big: false, main: "start apps | media todos discord twitch series deck | notes sound system clock", other: "start apps | monitor timer discord twitch clip tidy ai | sound system clock",
        all: "start apps | monitor media todos timer discord twitch clip tidy ai series deck | notes system sound clock" },
    Base { name: "Trajets", line: "Lives et transports", big: false, main: "start apps | media todos discord twitch series deck transit | notes sound system clock", other: "start apps | monitor timer discord twitch clip tidy ai | sound system clock",
        all: "start apps | monitor media todos timer discord twitch clip tidy ai series deck transit | notes system sound clock" },
];
impl Base {
    /// Sans les tuiles dont l'app n'est pas sur ce PC.
    fn suit(&self, has: Has) -> Suit {
        let on = |s: &str| s.split_whitespace().map(String::from).collect::<Vec<_>>();
        let list = |s: &str| on(s).into_iter().filter(|t| match t.as_str() { "discord" => has.discord, "ai" => has.ai, "lueur" => has.lueur, _ => true }).collect::<Vec<_>>();
        let (relay, two) = (place_key(RELAY), has.screens > 1);
        let map = |main: &str, other: &str, all: &str| Some(BTreeMap::from([(String::new(), on(if two { main } else { all })), ("*".into(), on(other)), (relay.clone(), on(all))]));
        let big = if self.big { "ai" } else { "" };
        Suit { tiles: list(if two { self.main } else { self.all }), second: list(self.other), bars: [(relay.clone(), list(self.all))].into(), small: map("ai todos twitch", "todos monitor twitch", "time timer todos twitch"),
            large: map("", "", big), gauges: map("cpu ram", "cpu ram gpu C:", "cpu ram gpu C:"), decks: None }
    }
    pub fn profile(&self, has: Has) -> Profile { Profile { name: self.name.into(), icon: LOGO.into(), suit: self.suit(has), ..Default::default() } }
}

/// Barre pour un moment. `tiles` : les trois blocs, séparés par « | ».
pub struct Model { pub name: &'static str, pub line: &'static str, pub icon: &'static str, pub color: &'static str, tiles: &'static str, small: &'static str, big: &'static str, gauges: &'static str, quiet: bool, calm: bool, focus: bool, /// Dossiers d'apps à cacher.
    away: &'static [&'static str] }
pub const MODELS: [Model; 8] = [
    Model { name: "Étude", line: "Minuteur en grand, rien pour te distraire", icon: "diplome", color: "#2bb673", tiles: "start apps | timer todos notes | sound system clock", small: "", big: "timer", gauges: "", quiet: true, calm: true, focus: false, away: &["jeux", "medias", "médias"] },
    Model { name: "Travail", line: "Tâches, notes et presse-papiers", icon: "mallette", color: "#14b8a6", tiles: "start apps | todos timer notes clip | sound system clock", small: "", big: "", gauges: "", quiet: false, calm: true, focus: false, away: &["jeux"] },
    Model { name: "Jeu", line: "Vocal, musique et ressources", icon: "manette", color: "#3478f6", tiles: "start apps | media discord monitor | sound system clock", small: "", big: "", gauges: "cpu ram gpu", quiet: false, calm: false, focus: false, away: &[] },
    Model { name: "Soirée", line: "Séries, lives et musique, sans notifications", icon: "popcorn", color: "#e5484d", tiles: "start apps | series twitch media | sound system clock", small: "", big: "", gauges: "", quiet: true, calm: false, focus: false, away: &[] },
    Model { name: "Création", line: "Musique, presse-papiers et raccourcis", icon: "palette", color: "#ec4899", tiles: "start apps | media clip notes deck | sound system clock", small: "", big: "", gauges: "", quiet: false, calm: true, focus: false, away: &["jeux"] },
    Model { name: "Match", line: "Score en direct, vocal et lives", icon: "balle", color: "#84cc16", tiles: "start apps | foot discord twitch | sound system clock", small: "", big: "", gauges: "", quiet: false, calm: false, focus: false, away: &[] },
    Model { name: "Stream", line: "Clips OBS, vocal et ressources", icon: "antenne", color: "#9b5de5", tiles: "start apps | obs discord media monitor | sound system clock", small: "", big: "", gauges: "cpu ram gpu", quiet: false, calm: false, focus: false, away: &[] },
    Model { name: "Léger", line: "Tes apps et l'heure, c'est tout", icon: "plume", color: "#f5a524", tiles: "start apps | | sound clock", small: "", big: "", gauges: "", quiet: false, calm: true, focus: false, away: &[] },
];
impl Model {
    pub fn tiles(&self) -> Vec<String> { self.tiles.split_whitespace().map(String::from).collect() }
    pub fn profile(&self, pins: &[Pin]) -> Profile {
        let one = |s: &str| Some(BTreeMap::from([(String::new(), s.split_whitespace().map(String::from).collect::<Vec<_>>())]));
        Profile { name: self.name.into(), icon: self.icon.into(), color: self.color.into(), quiet: self.quiet, calm: self.calm, focus: self.focus,
            suit: Suit { tiles: self.tiles(), small: one(self.small), large: one(self.big), gauges: (!self.gauges.is_empty()).then(|| one(self.gauges)).flatten(), decks: one(""), ..Default::default() },
            hide: pins.iter().filter_map(|p| if let Pin::Folder(f) = p { self.away.contains(&f.name.to_lowercase().as_str()).then(|| f.id.clone()) } else { None }).collect(), ..Default::default() }
    }
}
impl Suit {
    fn of(c: &Config) -> Suit { Suit { tiles: c.tiles.clone(), second: c.second.clone(), bars: c.bars.clone(), small: c.small.clone(), large: c.large.clone(), gauges: c.gauges.clone(), decks: c.bar_decks.clone() } }
    fn put(self, c: &mut Config) { (c.tiles, c.second, c.bars, c.small, c.large, c.gauges, c.bar_decks) = (self.tiles, self.second, self.bars, self.small, self.large, self.gauges, self.decks); }
}
impl Config {
    pub fn profile(&self) -> Option<&Profile> { self.profiles.iter().find(|p| p.id == self.profile) }
    pub fn calm(&self) -> bool { self.profile().is_some_and(|p| p.calm) }
    /// Épingle cachée par le profil en cours.
    pub fn hidden(&self, id: &str) -> bool { self.profile().is_some_and(|p| p.hide.iter().any(|h| h == id)) }
    /// Passe à ce profil. Celui qu'on quitte garde sa barre telle qu'elle est maintenant.
    pub fn wear(&mut self, id: &str) -> bool {
        if id == self.profile { return false; }
        let Some(s) = self.profiles.iter().find(|p| p.id == id).map(|p| p.suit.clone()) else { return false };
        // une barre vide laisserait la personne sans rien
        if !s.tiles.iter().any(|t| t != CUT) { return false; }
        let now = Suit::of(self);
        if let Some(p) = self.profiles.iter_mut().find(|p| p.id == self.profile) { p.suit = now; }
        s.put(self);
        self.profile = id.into();
        *self = std::mem::take(self).clean();
        true
    }
    /// Nouveau profil, à partir d'un modèle ou de la barre du moment. Le premier met aussi de côté la barre d'avant.
    pub fn add_profile(&mut self, id: String, new: Option<Profile>) {
        if self.profiles.is_empty() { self.profiles.push(Profile { id: HOME.into(), name: "Habituel".into(), icon: LOGO.into(), suit: Suit::of(self), ..Default::default() }); self.profile = HOME.into(); }
        let p = new.unwrap_or_else(|| Profile { name: "Mon profil".into(), icon: "etoile".into(), color: "#9b5de5".into(), suit: Suit::of(self), hide: self.profile().map(|p| p.hide.clone()).unwrap_or_default(), ..Default::default() });
        self.profiles.push(Profile { id, ..p });
    }
    /// Pose une barre de base, sans créer de profil : le choix de l'accueil.
    pub fn base(&mut self, b: &Base, has: Has) { b.suit(has).put(self); self.relay = Some(true); }
    /// C'est encore cette barre, sur tous les écrans.
    pub fn is_base(&self, b: &Base, has: Has) -> bool { let s = b.suit(has); self.tiles == s.tiles && self.second == s.second && self.bars == s.bars }
    /// Retire un profil ; s'il était en cours, `wear` doit avoir été appelé avant. Seul, « Habituel » n'a plus de sens.
    pub fn drop_profile(&mut self, id: &str) {
        if id == HOME || id == self.profile { return; }
        self.profiles.retain(|p| p.id != id);
        if self.profiles.len() == 1 && self.profile == HOME { self.profiles.clear(); self.profile.clear(); }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::config::{Folder, GRAND, TILES};
    #[test]
    fn chacun_garde_sa_barre() {
        let mut c = Config { pins: vec![Pin::Folder(Folder { id: "g".into(), name: "JEUX".into(), color: String::new(), apps: vec![] })], ..Default::default() };
        let first = c.tiles.clone();
        let m = MODELS[0].profile(&c.pins);
        c.add_profile("e".into(), Some(m));
        assert!(c.wear("e") && !c.wear("e") && !c.wear("rien"));
        assert_eq!((c.size_at((0, 0), "timer"), c.uses("twitch"), c.calm(), c.hidden("g")), (2, false, true, true));
        // changée pendant Étude : elle reste à Étude
        c.tiles.retain(|t| t != "notes");
        assert!(c.wear(HOME) && c.tiles == first && !c.calm() && !c.hidden("g"));
        assert!(c.wear("e") && !c.uses("notes"));
        c.drop_profile("e");
        assert_eq!(c.profiles.len(), 2, "jamais celui en cours");
        c.wear(HOME);
        c.drop_profile("e");
        assert!(c.profiles.is_empty() && c.profile().is_none() && c.tiles == first);
    }
    #[test]
    fn barres_de_base() {
        let known = |l: &[String]| l.iter().all(|t| t == CUT || TILES.iter().any(|x| x.0 == t)) && l.iter().filter(|t| *t == CUT).count() == 2;
        let full = Has { discord: true, ai: true, lueur: true, screens: 2 };
        for b in &BASES {
            let mut c = Config::default();
            c.base(b, full);
            assert!(known(&c.tiles) && known(&c.second) && known(&c.relay_tiles((-1920, 0))), "{}", b.name);
            assert_eq!(BASES.iter().filter(|x| c.is_base(x, full)).count(), 1);
            assert_eq!(c.clone().clean().tiles, c.tiles);
            // un seul écran : tout est sur la même barre, sans ce qui n'est pas sur le PC
            c.base(b, Has { screens: 1, ..Default::default() });
            assert!(c.tiles.contains(&"monitor".to_string()) && ["discord", "ai", "lueur"].iter().all(|t| !c.uses(t)));
        }
        let mut c = Config::default();
        c.base(&BASES[0], full);
        assert_eq!((c.size_at((0, 0), "ai"), c.size_at((-1920, 0), "ai"), c.size_at(RELAY, "ai"), c.gauges_at((0, 0)).len(), c.gauges_at((-1920, 0)).len()), (0, 1, 2, 2, 4));
        c.add_profile("t".into(), Some(BASES[3].profile(full)));
        assert!(c.wear("t") && c.uses("transit") && !c.uses("foot") && c.wear(HOME) && c.uses("foot"));
    }
    #[test]
    fn modeles() {
        for m in &MODELS { assert!(m.tiles().iter().all(|t| t == CUT || TILES.iter().any(|x| x.0 == t)) && m.big.split_whitespace().all(|t| GRAND.contains(&t)), "{}", m.name); }
    }
}
