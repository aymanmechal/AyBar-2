//! Où s'ouvre chaque app : écran, place et taille.
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Place {
    /// Nom du programme, en minuscules : il reste le même quand l'app change de dossier en se mettant à jour.
    pub app: String, pub name: String, /// Programme complet, pour l'icône.
    pub path: String,
    /// Coin de son écran, puis place dans cet écran, en pixels.
    pub screen: (i32, i32), pub at: (i32, i32), pub size: (i32, i32),
    pub max: bool, /// Mesures de Windows, avec le bord invisible de certaines fenêtres ; sinon, ce qu'on voit.
    pub raw: bool,
    /// Seulement les fenêtres dont le titre contient ce texte : un site installé par Chrome n'est pas Chrome.
    pub title: String, /// Dans un espace : réduite dès qu'elle est ouverte.
    #[serde(skip_serializing_if = "std::ops::Not::not")] pub low: bool,
}
pub fn file(exe: &str) -> String { exe.rsplit('\\').next().unwrap_or("").to_lowercase() }
/// Fin du titre d'un navigateur (« Google Chrome ») ; vide pour les autres apps.
pub fn suffix(app: &str, title: &str) -> String { if ["chrome.exe", "msedge.exe", "brave.exe", "vivaldi.exe", "opera.exe"].contains(&app) { title.rsplit_once(" - ").map_or(String::new(), |t| t.1.into()) } else { String::new() } }
impl Place {
    /// `app` : nom du programme, en minuscules.
    pub fn fits(&self, app: &str, title: &str) -> bool { self.app == app && (self.title.is_empty() || title.contains(&self.title)) }
}
/// Règles de l'ancien script Fenetres (fenetres.ini). `screens` : coin et taille de chaque écran.
pub fn from_ini(s: &str, screens: &[((i32, i32), (i32, i32))]) -> Vec<Place> {
    let mut o: Vec<Place> = vec![];
    for l in s.lines().map(|l| l.trim().trim_start_matches('\u{feff}')) {
        if let Some(n) = l.strip_prefix('[').and_then(|l| l.strip_suffix(']')) { let n = n.trim(); o.push(Place { app: n.to_lowercase(), raw: true, name: n.trim_end_matches(".exe").trim_end_matches(".EXE").into(), ..Default::default() }); continue; }
        let (Some(p), Some((k, v))) = (o.last_mut(), l.split_once('=')) else { continue };
        match (k.trim(), v.trim()) {
            ("position", v) => {
                let n: Vec<i32> = v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
                if let [x, y, w, h] = n[..] {
                    let mid = (x + w / 2, y + h / 2);
                    if let Some((c, _)) = screens.iter().find(|(c, s)| (c.0..c.0 + s.0).contains(&mid.0) && (c.1..c.1 + s.1).contains(&mid.1)) { (p.screen, p.at, p.size) = (*c, (x - c.0, y - c.1), (w, h)); }
                }
            }
            ("titre", v) => p.title = v.into(),
            ("agrandie", v) => p.max = v == "1",
            _ => {}
        }
    }
    o.retain(|p| p.size.0 > 0);
    o
}
/// Bords attirés par ceux de l'écran et par son milieu, à `near` pixels. `grow` : la taille change, pas la place.
pub fn snap(at: (i32, i32), size: (i32, i32), screen: (i32, i32), near: i32, grow: bool) -> ((i32, i32), (i32, i32)) {
    let one = |a: i32, s: i32, full: i32| {
        let marks = [0, full / 2, full];
        let pull = |v: i32| marks.iter().find(|m| (v - **m).abs() < near).copied();
        if grow { return (a, pull(a + s).unwrap_or(a + s).min(full) - a); }
        let a = pull(a).or_else(|| pull(a + s).map(|m| m - s)).unwrap_or(a);
        (a.clamp(0, (full - s).max(0)), s.min(full))
    };
    let (x, w) = one(at.0, size.0, screen.0);
    let (y, h) = one(at.1, size.1, screen.1);
    ((x, y), (w.max(300), h.max(200)))
}

#[cfg(test)]
mod tests {
    use super::*;
    const TWO: [((i32, i32), (i32, i32)); 2] = [((0, 0), (1920, 1080)), ((-1920, 0), (1920, 1080))];
    #[test]
    fn old_script() {
        let l = from_ini("\u{feff}; aide [x]\r\n[chrome.exe]\r\nposition =-1064, 49, 1030, 923\r\ntitre =Google Chrome\r\nagrandie=0\r\n[Explorer.EXE]\nposition=26,26,1863,983\nagrandie=1\n[vide.exe]\n", &TWO);
        assert_eq!(l.len(), 2);
        assert_eq!((l[0].screen, l[0].at, l[0].size, l[0].title.as_str(), l[0].max), ((-1920, 0), (856, 49), (1030, 923), "Google Chrome", false));
        assert_eq!((l[1].app.as_str(), l[1].name.as_str(), l[1].screen, l[1].max), ("explorer.exe", "Explorer", (0, 0), true));
        // un seul écran : les apps de l'autre sont laissées
        assert_eq!(from_ini("[a.exe]\nposition=-1000,0,900,900\n", &TWO[..1]).len(), 0);
    }
    #[test]
    fn a_web_app_is_not_chrome() {
        let p = Place { app: "chrome.exe".into(), title: suffix("chrome.exe", "Actu - Google Chrome"), ..Default::default() };
        assert!(p.fits(&file("C:\\x\\Chrome.exe"), "Mail - Google Chrome") && !p.fits("chrome.exe", "TikTok") && !p.fits("code.exe", "a - Google Chrome"));
        assert_eq!(suffix("discord.exe", "a - b"), "");
    }
    #[test]
    fn edges() {
        assert_eq!(snap((12, 5), (900, 1000), (1920, 1080), 20, false), ((0, 0), (900, 1000)));
        assert_eq!(snap((1010, 30), (900, 1000), (1920, 1080), 20, false), ((1020, 30), (900, 1000)));
        assert_eq!(snap((0, 0), (950, 1070), (1920, 1080), 20, true), ((0, 0), (960, 1080)));
        assert_eq!(snap((-500, 2000), (900, 900), (1920, 1080), 20, false).0, (0, 180));
    }
}
