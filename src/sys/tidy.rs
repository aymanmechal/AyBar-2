//! Ménage sur le disque. Ranger : déplacer, sans jamais écraser ni effacer, avec un journal pour tout annuler.
//! Nettoyer : seulement une liste fermée de dossiers que les apps recréent. Hors du fil de l'interface.
use super::{apps, stats};
use crate::core::tidy::*;
use std::os::windows::{ffi::OsStrExt, fs::{MetadataExt, OpenOptionsExt}};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};
use windows::core::*;
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::UI::Shell::*;

/// Fichier caché, de Windows, lien vers ailleurs, ou resté dans le nuage : on n'y touche pas.
pub const APART: u32 = 0x2 | 0x4 | 0x400 | 0x1000 | 0x40000 | 0x400000;
const LINK: u32 = 0x400;

pub struct Places { pub downloads: PathBuf, pub desktop: PathBuf, pub to: Dirs }
pub fn known(id: &GUID) -> Option<PathBuf> {
    unsafe { let p = SHGetKnownFolderPath(id, KF_FLAG_DONT_VERIFY, None).ok()?; let s = p.to_string().ok(); windows::Win32::System::Com::CoTaskMemFree(Some(p.0 as _)); s.map(PathBuf::from) }
}
/// Dossier déjà là sous un de ces noms, sinon le dernier.
fn pick(d: &Path, names: &[&str]) -> PathBuf {
    let have: Vec<String> = std::fs::read_dir(d).into_iter().flatten().flatten().filter(|f| f.file_type().is_ok_and(|t| t.is_dir())).map(|f| f.file_name().to_string_lossy().into()).collect();
    d.join(names.iter().find_map(|n| have.iter().find(|h| same(h, n)).cloned()).unwrap_or(names[names.len() - 1].into()))
}
impl Places {
    pub fn new(downloads: PathBuf, desktop: PathBuf, docs: &Path, pictures: &Path, videos: &Path, music: &Path, shots: Option<PathBuf>) -> Places {
        Places { downloads, desktop, to: Dirs { todo: pick(docs, &["À trier"]), images: pick(pictures, &["Divers", "À trier"]), videos: pick(videos, &["À trier"]), music: pick(music, &["Musique", "À trier"]), shots: shots.unwrap_or_else(|| pictures.join("Screenshots")) } }
    }
    pub fn here() -> Option<Places> { Some(Places::new(known(&FOLDERID_Downloads)?, known(&FOLDERID_Desktop)?, &known(&FOLDERID_Documents)?, &known(&FOLDERID_Pictures)?, &known(&FOLDERID_Videos)?, &known(&FOLDERID_Music)?, known(&FOLDERID_Screenshots))) }
}
/// Programmes qui tournent, et ce que visent les raccourcis du bureau et du menu Démarrer : les déplacer les casserait.
pub fn used(p: &Places) -> Vec<String> {
    let mut l: Vec<String> = stats::all().into_iter().map(|x| x.1).collect();
    let menu = PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join("Microsoft\\Windows\\Start Menu\\Programs");
    let mut dirs = vec![(p.desktop.clone(), 0), (menu, 3)];
    while let Some((d, deep)) = dirs.pop() {
        for f in std::fs::read_dir(d).into_iter().flatten().flatten() {
            let q = f.path();
            if q.is_dir() { if deep > 0 { dirs.push((q, deep - 1)); } } else if q.extension().is_some_and(|e| e.eq_ignore_ascii_case("lnk")) { l.extend(apps::target(&q.to_string_lossy()).map(|t| t.to_lowercase())); }
        }
    }
    l
}
/// Ce qui est à ranger : genre et chemin.
pub fn scan(p: &Places, used: &[String]) -> Vec<(&'static str, PathBuf)> {
    let fresh = SystemTime::now() - Duration::from_secs(300);
    let mut o = vec![];
    for (from, dir) in [&p.downloads, &p.desktop, &p.to.shots].into_iter().enumerate() {
        for f in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let (Ok(m), name) = (f.metadata(), f.file_name().to_string_lossy().to_string()) else { continue };
            if m.file_attributes() & APART != 0 || newest(&m) > fresh { continue; }
            let k = if m.is_dir() { (from == 0).then_some("dossiers") } else { kind(&name).filter(|k| from != 2 || *k == "captures") };
            let Some(k) = k else { continue };
            let low = f.path().to_string_lossy().to_lowercase();
            if used.iter().any(|u| *u == low || (m.is_dir() && u.starts_with(&format!("{low}\\")))) { continue; }
            // les dossiers d'arrivée peuvent être ici
            if [&p.to.todo, &p.to.images, &p.to.videos, &p.to.music, &p.to.shots].iter().any(|d| d.starts_with(f.path())) { continue; }
            o.push((k, f.path()));
        }
    }
    o
}
pub fn newest(m: &std::fs::Metadata) -> SystemTime { let t = |x: std::io::Result<SystemTime>| x.unwrap_or(SystemTime::now()); t(m.modified()).max(t(m.created())) }
fn w(p: &Path) -> Vec<u16> { p.as_os_str().encode_wide().chain([0]).collect() }
/// Déplace sans jamais remplacer : Windows refuse si le nom est pris.
fn shift(a: &Path, b: &Path) -> bool {
    // ouvert ailleurs : on le laisse
    if a.is_file() && std::fs::OpenOptions::new().read(true).share_mode(0).open(a).is_err() { return false; }
    let (a, b) = (w(a), w(b));
    unsafe { MoveFileExW(PCWSTR(a.as_ptr()), PCWSTR(b.as_ptr()), MOVEFILE_COPY_ALLOWED | MOVEFILE_WRITE_THROUGH) }.is_ok()
}
fn lines(log: &Path) -> Vec<(PathBuf, PathBuf)> { std::fs::read_to_string(log).unwrap_or_default().lines().filter_map(|l| serde_json::from_str(l).ok()).collect() }
/// Fichiers du dernier rangement encore à leur nouvelle place.
pub fn last(log: &Path) -> usize { lines(log).iter().filter(|(a, b)| !a.as_os_str().is_empty() && b.exists()).count() }
/// Range chaque fichier dans son dossier. Chaque déplacement est noté avant d'être fait. Rend le nombre de fichiers rangés, et de ceux laissés.
pub fn carry(l: Vec<(PathBuf, PathBuf)>, log: &Path) -> (usize, usize) {
    use std::io::Write;
    if l.is_empty() { return (0, 0); }
    if let Some(d) = log.parent() { let _ = std::fs::create_dir_all(d); }
    let Ok(mut f) = std::fs::File::create(log) else { return (0, l.len()) };
    let mut note = |a: &Path, b: &Path| serde_json::to_string(&(a, b)).is_ok_and(|s| writeln!(f, "{s}").and_then(|_| f.sync_data()).is_ok());
    let (mut n, mut left) = (0, 0);
    for (from, dir) in l {
        let name = from.file_name().unwrap_or_default().to_string_lossy().to_string();
        let mut new: Vec<&Path> = dir.ancestors().take_while(|d| !d.exists()).collect();
        while let Some(d) = new.pop() { if !note(Path::new(""), d) || std::fs::create_dir(d).is_err() { break; } }
        let to = free(&dir, &name, |p| p.exists());
        if dir.is_dir() && note(&from, &to) && shift(&from, &to) { n += 1; } else { left += 1; }
    }
    (n, left)
}
pub fn go(p: &Places, l: Vec<(&'static str, PathBuf)>, log: &Path) -> (usize, usize) {
    carry(l.into_iter().map(|(k, f)| { let d = dest(k, &f.file_name().unwrap_or_default().to_string_lossy(), &p.to); (f, d) }).collect(), log)
}
/// Grand rangement : le plan validé.
pub fn arrange(l: Vec<(PathBuf, PathBuf)>) -> (usize, usize) { carry(l, &log()) }
/// Dossier de code : un fichier sorti de là le casserait.
pub fn closed(d: &Path) -> bool { [".git", "package.json", "Cargo.toml"].iter().any(|n| d.join(n).exists()) }
/// Remet tout où c'était, puis retire les dossiers créés s'ils sont vides.
pub fn undo(log: &Path) -> (usize, usize) {
    let (mut n, mut left) = (0, 0);
    let mut keep = vec![];
    for (a, b) in lines(log).into_iter().rev() {
        if a.as_os_str().is_empty() { let _ = std::fs::remove_dir(&b); continue; }
        if !b.exists() { continue; }
        if !a.exists() && shift(&b, &a) { n += 1; } else { left += 1; keep.push((a, b)); }
    }
    if keep.is_empty() { let _ = std::fs::remove_file(log); } else { keep.reverse(); let _ = std::fs::write(log, keep.iter().filter_map(|x| serde_json::to_string(x).ok()).collect::<Vec<_>>().join("\n")); }
    (n, left)
}

// ---------- nettoyer ----------
/// Un dossier de cache, et le programme qui s'en sert.
struct Cache { id: &'static str, name: &'static str, exe: &'static str, dirs: Vec<PathBuf> }
const OLD: Duration = Duration::from_secs(48 * 3600);

fn env(n: &str) -> Option<PathBuf> { std::env::var_os(n).map(PathBuf::from).and_then(|p| p.canonicalize().ok()) }
/// Vrai seulement à l'intérieur des données d'apps du compte, liens suivis, et jamais ces dossiers eux-mêmes.
fn safe(p: &Path) -> bool {
    let Ok(p) = p.canonicalize() else { return false };
    [env("LOCALAPPDATA"), env("APPDATA")].into_iter().flatten().any(|r| p.strip_prefix(&r).is_ok_and(|x| x.components().count() > 0))
}
fn caches() -> Vec<Cache> {
    let (local, roam) = (PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default()), PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()));
    let kids = |d: &Path| std::fs::read_dir(d).into_iter().flatten().flatten().map(|f| f.path()).filter(|p| p.is_dir()).collect::<Vec<_>>();
    let mut o = vec![];
    // ni historique, ni mots de passe, ni onglets, ni données des sites
    for (id, name, exe, at) in [("chrome", "Cache de Chrome", "chrome.exe", "Google\\Chrome\\User Data"), ("edge", "Cache d'Edge", "msedge.exe", "Microsoft\\Edge\\User Data"), ("brave", "Cache de Brave", "brave.exe", "BraveSoftware\\Brave-Browser\\User Data"), ("vivaldi", "Cache de Vivaldi", "vivaldi.exe", "Vivaldi\\User Data")] {
        let root = local.join(at);
        let mut dirs: Vec<PathBuf> = ["ShaderCache", "GrShaderCache"].iter().map(|d| root.join(d)).collect();
        for p in kids(&root) { let n = p.file_name().unwrap_or_default().to_string_lossy().to_string(); if n == "Default" || n.starts_with("Profile ") { dirs.extend(["Cache", "Code Cache", "GPUCache"].iter().map(|d| p.join(d))); } }
        o.push(Cache { id, name, exe, dirs });
    }
    o.push(Cache { id: "firefox", name: "Cache de Firefox", exe: "firefox.exe", dirs: kids(&local.join("Mozilla\\Firefox\\Profiles")).into_iter().map(|p| p.join("cache2")).collect() });
    o.push(Cache { id: "discord", name: "Cache de Discord", exe: "discord.exe", dirs: ["Cache", "Code Cache", "GPUCache"].iter().map(|d| roam.join("discord").join(d)).collect() });
    for c in &mut o { c.dirs.retain(|d| d.is_dir() && safe(d)); }
    o.retain(|c| !c.dirs.is_empty());
    o
}
/// Dossiers dont on n'enlève que ce qui dort depuis deux jours.
fn sleepy(id: &str) -> Vec<PathBuf> {
    let local = PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default());
    let l = match id { "temp" => vec![std::env::temp_dir()], "rapports" => ["CrashDumps", "Microsoft\\Windows\\WER\\ReportArchive", "Microsoft\\Windows\\WER\\ReportQueue"].iter().map(|d| local.join(d)).collect(), _ => vec![] };
    l.into_iter().filter(|d| d.is_dir() && safe(d)).collect()
}
/// Taille et dernière activité ; rien si un lien mène ailleurs ou si quelque chose est illisible.
fn weigh(p: &Path) -> Option<(f64, SystemTime)> {
    let m = std::fs::symlink_metadata(p).ok()?;
    if m.file_attributes() & LINK != 0 { return None; }
    let mut o = (m.len() as f64, newest(&m));
    if m.is_dir() { o.0 = 0.; for f in std::fs::read_dir(p).ok()? { let x = weigh(&f.ok()?.path())?; o = (o.0 + x.0, o.1.max(x.1)); } }
    Some(o)
}
/// Efface un fichier ou un dossier sans suivre aucun lien. Rend ce qui a été libéré.
fn wipe(p: &Path) -> f64 {
    let Ok(m) = std::fs::symlink_metadata(p) else { return 0. };
    if m.file_attributes() & LINK != 0 { return 0.; }
    if !m.is_dir() { return if std::fs::remove_file(p).is_ok() { m.len() as f64 } else { 0. }; }
    let n = std::fs::read_dir(p).into_iter().flatten().flatten().map(|f| wipe(&f.path())).sum();
    let _ = std::fs::remove_dir(p);
    n
}
/// Éléments d'un dossier où rien n'a bougé depuis deux jours, entier ou pas du tout.
fn asleep(d: &Path) -> Vec<(PathBuf, f64)> {
    let limit = SystemTime::now() - OLD;
    std::fs::read_dir(d).into_iter().flatten().flatten().filter_map(|f| { let (n, at) = weigh(&f.path())?; (at < limit).then(|| (f.path(), n)) }).collect()
}
fn clear_old(d: &Path) -> f64 {
    asleep(d).into_iter().enumerate().map(|(i, (p, _))| {
        if !p.is_dir() { return wipe(&p); }
        // un dossier dont un fichier est ouvert refuse d'être renommé : on le laisse entier
        let q = d.join(format!("aybar-menage-{}-{i}", std::process::id()));
        if std::fs::rename(&p, &q).is_ok() { wipe(&q) } else { 0. }
    }).sum()
}
fn bin() -> f64 { let mut i = SHQUERYRBINFO { cbSize: size_of::<SHQUERYRBINFO>() as u32, ..Default::default() }; unsafe { if SHQueryRecycleBinW(None, &mut i).is_ok() { i.i64Size as f64 } else { 0. } } }
fn runs(exe: &str) -> bool { stats::all().iter().any(|p| p.1.rsplit('\\').next() == Some(exe)) }

pub fn junk() -> Vec<Junk> {
    let mut o = vec![];
    for (id, name) in [("temp", "Fichiers temporaires"), ("rapports", "Rapports d'erreur")] { o.push(Junk { id: id.into(), name: name.into(), size: sleepy(id).iter().flat_map(|d| asleep(d)).map(|x| x.1).sum(), open: false }); }
    for c in caches() { o.push(Junk { id: c.id.into(), name: c.name.into(), size: c.dirs.iter().filter_map(|d| weigh(d)).map(|x| x.0).sum(), open: runs(c.exe) }); }
    o.push(Junk { id: BIN.into(), name: "Corbeille".into(), size: bin(), open: false });
    o.retain(|j| j.size > 0.);
    o
}
/// Nettoie ces lignes, et rien d'autre. Rend la place libérée.
pub fn clean(ids: &[String]) -> f64 {
    let on = |id: &str| ids.iter().any(|i| i == id);
    let mut n = 0.;
    for id in ["temp", "rapports"] { if on(id) { n += sleepy(id).iter().map(|d| clear_old(d)).sum::<f64>(); } }
    for c in caches().into_iter().filter(|c| on(c.id)) { for d in &c.dirs { if !runs(c.exe) { n += std::fs::read_dir(d).into_iter().flatten().flatten().map(|f| wipe(&f.path())).sum::<f64>(); } } }
    if on(BIN) { let b = bin(); if unsafe { SHEmptyRecycleBinW(None, None, SHERB_NOCONFIRMATION | SHERB_NOPROGRESSUI | SHERB_NOSOUND) }.is_ok() { n += b; } }
    n
}
fn log() -> PathBuf { crate::core::config::dir().join("rangement.jsonl") }
pub fn read(keep: &[String]) -> State {
    let mut s = State { junk: junk(), last: last(&log()), ..Default::default() };
    if let Some(p) = Places::here() {
        let mut u = used(&p);
        u.extend_from_slice(keep);
        let l = scan(&p, &u);
        s.found = KINDS.iter().map(|k| (k.0.to_string(), l.iter().filter(|x| x.0 == k.0).count())).filter(|x| x.1 > 0).collect();
    }
    s
}
/// Range maintenant, sauf les genres décochés. `keep` : chemins qu'AyBar utilise.
pub fn sort(off: &[String], keep: &[String]) -> (usize, usize) {
    let Some(p) = Places::here() else { return (0, 0) };
    let mut u = used(&p);
    u.extend_from_slice(keep);
    let l = scan(&p, &u).into_iter().filter(|x| !off.iter().any(|o| o == x.0)).collect();
    go(&p, l, &log())
}
pub fn back() -> (usize, usize) { undo(&log()) }

#[cfg(test)]
mod tests {
    use super::*;
    fn room(n: &str) -> PathBuf { let d = std::env::temp_dir().join(format!("aybar-essai-{n}-{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(&d).unwrap(); d }
    fn old(p: &Path, text: &str) {
        use std::os::windows::fs::FileTimesExt;
        std::fs::write(p, text).unwrap();
        let t = SystemTime::now() - Duration::from_secs(5 * 86400);
        std::fs::File::options().write(true).open(p).unwrap().set_times(std::fs::FileTimes::new().set_modified(t).set_created(t)).unwrap();
    }
    #[test]
    fn ranger_puis_annuler() {
        let d = room("ranger");
        for x in ["dl", "bureau\\Projets", "docs\\00 - À trier\\Documents", "img\\Divers", "vid", "mus", "img\\Screenshots"] { std::fs::create_dir_all(d.join(x)).unwrap(); }
        let p = Places::new(d.join("dl"), d.join("bureau"), &d.join("docs"), &d.join("img"), &d.join("vid"), &d.join("mus"), None);
        for (f, t) in [("dl\\devis.pdf", "neuf"), ("dl\\outil.exe", "x"), ("dl\\lance.exe", "x"), ("dl\\film.mp4", "x"), ("bureau\\photo.png", "x"), ("bureau\\Jeu.lnk", "x"), ("img\\Screenshots\\Capture d'écran 2026-12-20 1.png", "x"), ("docs\\00 - À trier\\Documents\\devis.pdf", "ancien")] { old(&d.join(f), t); }
        std::fs::write(d.join("dl\\tout-juste.pdf"), "x").unwrap();
        let open = std::fs::File::open(d.join("dl\\film.mp4")).unwrap();
        let used = vec![d.join("dl\\lance.exe").to_string_lossy().to_lowercase()];
        let l = scan(&p, &used);
        assert_eq!(l.len(), 5, "{l:?}");
        let log = d.join("j.jsonl");
        assert_eq!(go(&p, l, &log), (4, 1));
        drop(open);
        let read = |f: &str| std::fs::read_to_string(d.join(f)).unwrap_or_default();
        // rien d'écrasé, et ce qui sert ou vient d'arriver n'a pas bougé
        assert_eq!((read("docs\\00 - À trier\\Documents\\devis.pdf"), read("docs\\00 - À trier\\Documents\\devis (2).pdf")), ("ancien".into(), "neuf".into()));
        for f in ["dl\\lance.exe", "dl\\film.mp4", "dl\\tout-juste.pdf", "bureau\\Jeu.lnk", "bureau\\Projets", "img\\Divers\\photo.png", "img\\Screenshots\\2026\\12 - Décembre\\Capture d'écran 2026-12-20 1.png"] { assert!(d.join(f).exists(), "{f}"); }
        assert_eq!((last(&log), undo(&log)), (4, (4, 0)));
        assert_eq!((read("dl\\devis.pdf"), read("docs\\00 - À trier\\Documents\\devis.pdf")), ("neuf".into(), "ancien".into()));
        assert!(!d.join("img\\Screenshots\\2026").exists() && !d.join("docs\\00 - À trier\\Installeurs").exists() && d.join("img\\Divers").exists() && !log.exists());
        std::fs::remove_dir_all(d).unwrap();
    }
    #[test]
    fn nettoyer_sans_suivre_les_liens() {
        let d = room("nettoyer");
        let (temp, perso) = (d.join("temp"), d.join("perso"));
        for x in [temp.join("vieux"), temp.join("melange"), temp.join("piege"), perso.clone()] { std::fs::create_dir_all(x).unwrap(); }
        old(&perso.join("photo.png"), "à moi");
        for f in ["seul.log", "vieux\\a.txt", "melange\\a.txt"] { old(&temp.join(f), "12345"); }
        std::fs::write(temp.join("melange\\b.txt"), "x").unwrap();
        assert!(std::process::Command::new("cmd").args(["/c", "mklink", "/J"]).arg(temp.join("piege\\lien")).arg(&perso).output().unwrap().status.success());
        // les dossiers viennent d'être créés : rien n'y dort encore
        assert_eq!(asleep(&temp).len(), 1);
        assert_eq!(clear_old(&temp), 5.);
        assert!(!temp.join("seul.log").exists() && temp.join("vieux\\a.txt").exists());
        // même en effaçant tout, un lien n'est ni suivi ni touché
        assert_eq!((wipe(&temp.join("piege")), weigh(&temp.join("piege"))), (0., None));
        assert!(perso.join("photo.png").exists());
        let local = PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap());
        assert!(!safe(&local) && !safe(Path::new("C:\\Windows")) && !safe(&local.join("..")));
        std::fs::remove_dir(temp.join("piege\\lien")).unwrap();
        std::fs::remove_dir_all(d).unwrap();
    }
}
