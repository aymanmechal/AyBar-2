//! Raccourcis : un bouton enchaîne des étapes (app, lien, touches, texte, commande, son, action d'AyBar).
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Step { #[serde(rename = "type")] pub kind: String, #[serde(default)] pub value: String, /// Attente après l'étape, en millisecondes.
    #[serde(default)] pub wait: u64 }
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Button { pub id: String, pub label: String, pub icon: String, pub color: String, pub steps: Vec<Step>, /// Espace de travail : ces fenêtres, chacune à sa place. Vide : un raccourci à étapes.
    #[serde(skip_serializing_if = "Vec::is_empty")] pub wins: Vec<super::places::Place>, /// Espace : ce qui change autour des apps.
    #[serde(skip_serializing_if = "Option::is_none")] pub mood: Option<Mood> }
impl Button { pub fn space(&self) -> bool { self.mood.is_some() || !self.wins.is_empty() } }
/// Ambiance d'un espace. Tout revient comme avant quand on le quitte.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Mood { /// Autres écrans : 0 inchangés, 1 sombres, 2 noirs.
    pub veil: u8, /// Lueur : vide (inchangée), un de ses profils, ou « off ».
    pub glow: String, /// Panneaux épinglés : tuile et place.
    pub panels: Vec<(String, i32, i32)>, pub quiet: bool, /// Une app après l'autre : la fenêtre d'avant est là.
    pub chain: bool }
impl Mood { pub fn changes(&self) -> bool { self.veil > 0 || self.quiet || !self.glow.is_empty() || !self.panels.is_empty() } }
/// Espace en cours, et de quoi rendre le PC comme il était.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Live { pub id: String, /// Lueur avant : mode et profil.
    pub glow: Option<(String, String)>, /// Panneaux épinglés par l'espace.
    pub panels: Vec<String>, /// Notifications avant.
    pub profile: Option<String> }

pub const KINDS: [(&str, &str, &str); 7] = [
    ("app", "App", "Chemin d'une app, d'un fichier ou d'un dossier"), ("url", "Lien", "https://…"), ("keys", "Touches", "Ctrl+Maj+M"), ("text", "Texte", "Texte à taper"),
    ("cmd", "Commande", "Commande Windows, sans fenêtre"), ("media", "Musique", "play, next, prev, volUp, volDown ou mute"), ("aybar", "AyBar", "mic, sound, desktop, awake, autohide, ranger ou nettoyer"),
];
const NAMED: [(&str, u16); 44] = [
    ("ctrl", 0x11), ("control", 0x11), ("maj", 0x10), ("shift", 0x10), ("alt", 0x12), ("altgr", 0xa5), ("win", 0x5b), ("super", 0x5b), ("espace", 0x20), ("space", 0x20), ("entrée", 0x0d), ("entree", 0x0d), ("enter", 0x0d), ("tab", 9),
    ("échap", 0x1b), ("echap", 0x1b), ("esc", 0x1b), ("escape", 0x1b), ("retour", 8), ("backspace", 8), ("suppr", 0x2e), ("delete", 0x2e), ("inser", 0x2d), ("insert", 0x2d), ("début", 0x24), ("home", 0x24), ("fin", 0x23), ("end", 0x23),
    ("pgpréc", 0x21), ("pageup", 0x21), ("pgsuiv", 0x22), ("pagedown", 0x22), ("gauche", 0x25), ("left", 0x25), ("haut", 0x26), ("up", 0x26), ("droite", 0x27), ("right", 0x27), ("bas", 0x28), ("down", 0x28),
    ("impr", 0x2c), ("imprécran", 0x2c), ("printscreen", 0x2c), ("pause", 0x13),
];
/// « Ctrl+Maj+M » → codes de touches, ou le nom de la touche inconnue.
pub fn keys(s: &str) -> Result<Vec<u16>, String> {
    let l: Vec<&str> = s.split('+').map(str::trim).filter(|p| !p.is_empty()).collect();
    if l.is_empty() { return Err(String::new()); }
    l.into_iter().map(|p| {
        let k = p.to_lowercase();
        let b = k.as_bytes();
        if let Some(n) = NAMED.iter().find(|n| n.0 == k) { return Ok(n.1); }
        if b.len() == 1 && b[0].is_ascii_alphanumeric() { return Ok(b[0].to_ascii_uppercase() as u16); }
        if let Some(n) = k.strip_prefix('f').and_then(|n| n.parse::<u16>().ok()).filter(|n| (1..=24).contains(n)) { return Ok(0x6f + n); }
        if let Some(n) = k.strip_prefix("pavnum").and_then(|n| n.parse::<u16>().ok()).filter(|n| *n < 10) { return Ok(0x60 + n); }
        Err(p.into())
    }).collect()
}
pub fn media(v: &str) -> Option<u16> { Some(match v { "play" => 0xb3, "next" => 0xb0, "prev" => 0xb1, "volUp" => 0xaf, "volDown" => 0xae, "mute" => 0xad, _ => return None }) }
/// Ce qui empêcherait une étape de marcher, dit simplement.
pub fn problem(s: &Step) -> Option<String> {
    let v = s.value.trim();
    if v.is_empty() { return Some("Étape vide".into()); }
    match s.kind.as_str() {
        "url" => { let ok = v.split_once(':').is_some_and(|(p, _)| p.len() > 1 && p.bytes().all(|b| b.is_ascii_alphanumeric() || b"+.-".contains(&b)) && !["file", "javascript"].contains(&p.to_lowercase().as_str())); (!ok).then(|| "Adresse invalide".into()) }
        "keys" => keys(v).err().map(|k| format!("Touche inconnue : {k}")),
        "media" => media(v).is_none().then(|| "Action inconnue".into()),
        "aybar" => (!["mic", "sound", "desktop", "awake", "autohide", "ranger", "nettoyer", "menage", "texte"].contains(&v)).then(|| "Pas encore dans AyBar 2".into()),
        _ => None,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn touches() {
        assert_eq!(keys("Ctrl+Maj+M"), Ok(vec![0x11, 0x10, 0x4d]));
        assert_eq!(keys("F12"), Ok(vec![0x7b]));
        assert_eq!(keys("Ctrl+Truc"), Err("Truc".into()));
        assert!(keys("").is_err());
    }
    #[test]
    fn etapes() {
        let p = |k: &str, v: &str| problem(&Step { kind: k.into(), value: v.into(), wait: 0 }).is_some();
        assert!(!p("url", "https://a.fr") && !p("url", "spotify:track:1") && p("url", "file:///c:/x") && p("url", "bonjour") && p("app", " ") && !p("app", "C:\\x.vbs"));
    }
}
