//! Ménage : où va chaque fichier, et ce qu'on ne touche jamais. Rien n'est lu ni déplacé ici.
use super::time::{cap, MONTHS};
use std::path::{Path, PathBuf};

/// Genre, nom affiché, extensions.
pub const KINDS: [(&str, &str, &str); 9] = [
    ("captures", "Captures d'écran", ""),
    ("images", "Images", "jpg jpeg png gif webp bmp heic avif svg ico jfif tif tiff"),
    ("videos", "Vidéos", "mp4 mkv mov avi webm wmv flv m4v"),
    ("musique", "Musique", "mp3 wav flac m4a ogg aac opus wma"),
    ("documents", "Documents", "pdf doc docx xls xlsx ppt pptx odt ods odp txt csv rtf md epub"),
    ("archives", "Archives", "zip rar 7z tar gz iso img torrent"),
    ("installeurs", "Installeurs", "exe msi msix appx appxbundle msixbundle"),
    ("autres", "Autres fichiers", ""),
    ("dossiers", "Dossiers téléchargés", ""),
];
/// Raccourcis, fichiers de Windows, téléchargements en cours.
const LEAVE: &str = "lnk url ini crdownload part partial tmp opdownload download aria2 !ut";

/// Dossiers d'arrivée.
#[derive(Clone, Debug, Default)]
pub struct Dirs { pub todo: PathBuf, pub images: PathBuf, pub videos: PathBuf, pub music: PathBuf, pub shots: PathBuf }

fn ext(name: &str) -> String { name.rsplit_once('.').map(|x| x.1.to_lowercase()).unwrap_or_default() }
fn has(l: &str, e: &str) -> bool { !e.is_empty() && l.split(' ').any(|x| x == e) }
/// Année et mois d'une capture, lus dans son nom.
pub fn shot(name: &str) -> Option<(i32, u32)> {
    let low = name.to_lowercase();
    if !(low.starts_with("capture d") || low.starts_with("screenshot")) || !has(KINDS[1].2, &ext(name)) { return None; }
    let c: Vec<char> = low.chars().collect();
    c.windows(10).find_map(|w| {
        let n = |a: usize, b: usize| w[a..b].iter().collect::<String>().parse::<u32>().ok().filter(|_| w[a..b].iter().all(char::is_ascii_digit));
        (w[4] == '-' && w[7] == '-').then(|| Some((n(0, 4)?, n(5, 7)?, n(8, 10)?)))?.filter(|d| (1..=12).contains(&d.1) && d.0 > 1990).map(|d| (d.0 as i32, d.1))
    })
}
/// Genre d'un fichier ; rien : il reste où il est.
pub fn kind(name: &str) -> Option<&'static str> {
    let e = ext(name);
    if has(LEAVE, &e) || name.starts_with(['.', '~']) { return None; }
    if shot(name).is_some() { return Some("captures"); }
    Some(KINDS.iter().find(|k| has(k.2, &e)).map_or("autres", |k| k.0))
}
pub fn dest(kind: &str, name: &str, d: &Dirs) -> PathBuf {
    match kind {
        "captures" => match shot(name) { Some((y, m)) => d.shots.join(y.to_string()).join(format!("{m:02} - {}", cap(MONTHS[m as usize - 1]))), None => d.images.clone() },
        "images" => d.images.clone(), "videos" => d.videos.clone(), "musique" => d.music.clone(),
        "documents" => d.todo.join("Documents"), "archives" => d.todo.join("Archives"), "installeurs" => d.todo.join("Installeurs"),
        _ => d.todo.join("Autres"),
    }
}
/// « 00 - À trier » et « À trier » : le même dossier.
pub fn same(have: &str, want: &str) -> bool { have.trim_start_matches(|c: char| c.is_ascii_digit() || " -_.".contains(c)).to_lowercase() == want.to_lowercase() }
/// Nom libre dans ce dossier : « photo (2).png » si « photo.png » y est déjà.
pub fn free(dir: &Path, name: &str, taken: impl Fn(&Path) -> bool) -> PathBuf {
    let p = dir.join(name);
    if !taken(&p) { return p; }
    let (b, e) = match name.rsplit_once('.') { Some((b, e)) if !b.is_empty() => (b, format!(".{e}")), _ => (name, String::new()) };
    (2..).map(|i| dir.join(format!("{b} ({i}){e}"))).find(|p| !taken(p)).unwrap()
}

/// Ce qui peut être nettoyé. `open` : l'app est ouverte, on n'y touche pas.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Junk { pub id: String, pub name: String, pub size: f64, pub open: bool }
/// Gros fichier que rien n'a touché depuis `days` jours.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Big { pub path: String, pub size: f64, pub days: u64 }
/// La corbeille est à part : jamais cochée d'avance.
pub const BIN: &str = "corbeille";
#[derive(Clone, Debug, Default, PartialEq)]
pub struct State { /// Fichiers à ranger, par genre.
    pub found: Vec<(String, usize)>, pub junk: Vec<Junk>, /// Fichiers du dernier rangement, encore annulable.
    pub last: usize }
impl State {
    pub fn count(&self, off: &[String]) -> usize { self.found.iter().filter(|f| !off.contains(&f.0)).map(|f| f.1).sum() }
    /// Lignes à nettoyer, et leur taille.
    pub fn picked(&self, off: &[String], bin: bool) -> (Vec<String>, f64) {
        let l: Vec<_> = self.junk.iter().filter(|j| !j.open && j.size > 0. && if j.id == BIN { bin } else { !off.contains(&j.id) }).collect();
        (l.iter().map(|j| j.id.clone()).collect(), l.iter().map(|j| j.size).sum())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn genres() {
        for (n, k) in [("Capture d'écran 2026-12-25 170705.png", Some("captures")), ("Capture d’écran 2026-12-25 165640.png", Some("captures")), ("Screenshot_2026-02-03.jpg", Some("captures")), ("Capture du chat.png", Some("images")), ("a.PDF", Some("documents")), ("setup.exe", Some("installeurs")),
            ("film.mkv.crdownload", None), ("Jeu.lnk", None), ("desktop.ini", None), ("~$devis.docx", None), (".env", None), ("sans extension", Some("autres")), ("page.html", Some("autres"))] { assert_eq!(kind(n), k, "{n}"); }
        assert_eq!(shot("Screenshot 2026-13-03.png"), None);
    }
    #[test]
    fn arrivees() {
        let d = Dirs { todo: "T".into(), images: "I".into(), shots: "S".into(), ..Default::default() };
        assert_eq!(dest("captures", "Capture d'écran 2026-08-05 1.png", &d), Path::new("S").join("2026").join("08 - Août"));
        assert_eq!(dest("installeurs", "a.exe", &d), Path::new("T").join("Installeurs"));
        assert!(same("00 - À trier", "À trier") && !same("Trier", "À trier"));
        let taken = |p: &Path| ["photo.png", "photo (2).png", "brut"].iter().any(|n| p.ends_with(n));
        assert_eq!((free(Path::new("I"), "photo.png", taken), free(Path::new("I"), "brut", taken)), (Path::new("I").join("photo (3).png"), Path::new("I").join("brut (2)")));
    }
    #[test]
    fn corbeille_a_part() {
        let j = |id: &str, size, open| Junk { id: id.into(), size, open, ..Default::default() };
        let s = State { junk: vec![j("temp", 5., false), j("chrome", 7., true), j(BIN, 9., false)], ..Default::default() };
        assert_eq!((s.picked(&[], false), s.picked(&["temp".into()], true)), ((vec!["temp".into()], 5.), (vec![BIN.into()], 9.)));
    }
}
