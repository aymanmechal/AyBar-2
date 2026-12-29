//! Gros fichiers oubliés : les trouver, et les mettre à la corbeille un par un. Rien ne part sans un clic.
use super::tidy::{known, newest, APART};
use crate::core::tidy::Big;
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};
use windows::core::*;
use windows::Win32::UI::Shell::*;

pub const MIN: u64 = 100_000_000;
pub const DAYS: u64 = 90;
const MAX: usize = 40;

/// Un dossier de code ou de programme casserait. Un dossier du nuage effacerait le fichier partout, téléphone compris.
const CODE: [&str; 3] = [".git", "package.json", "Cargo.toml"];
const CLOUD: [&str; 8] = ["icloud", "onedrive", "dropbox", "google drive", "mon drive", "my drive", "mega", "pcloud"];
/// Fichier ou dossier que Windows sait lié à un nuage : épinglé, ou à télécharger.
const SYNCED: u32 = 0x1000 | 0x40000 | 0x80000 | 0x100000 | 0x400000;
fn cloud(d: &Path) -> bool { let n = d.file_name().unwrap_or_default().to_string_lossy().to_lowercase(); CLOUD.iter().any(|c| n.strip_prefix(c).is_some_and(|r| !r.starts_with(char::is_alphanumeric))) }
fn walk(d: &Path, deep: usize, limit: SystemTime, keep: &[String], o: &mut Vec<Big>) {
    if cloud(d) { return; }
    let l: Vec<_> = std::fs::read_dir(d).into_iter().flatten().flatten().filter_map(|f| Some((f.metadata().ok()?, f))).collect();
    if l.iter().any(|(m, f)| m.file_attributes() & SYNCED != 0 && !m.is_dir() || deep > 0 && CODE.iter().any(|c| f.file_name() == *c)) { return; }
    for (m, f) in l {
        if m.file_attributes() & (APART | SYNCED) != 0 { continue; }
        let p = f.path();
        if m.is_dir() { if deep < 8 { walk(&p, deep + 1, limit, keep, o); } continue; }
        // la date d'ouverture ne compte pas : un antivirus ou une app de clips les ouvre tous
        let at = newest(&m);
        if m.len() < MIN || at > limit { continue; }
        let s = p.to_string_lossy().to_string();
        if keep.contains(&s.to_lowercase()) { continue; }
        o.push(Big { path: s, size: m.len() as f64, days: at.elapsed().unwrap_or_default().as_secs() / 86400 });
    }
}
pub fn find(roots: &[PathBuf], keep: &[String]) -> Vec<Big> {
    let mut o = vec![];
    for r in roots { walk(r, 0, SystemTime::now() - Duration::from_secs(DAYS * 86400), keep, &mut o); }
    o.sort_by(|a, b| b.size.total_cmp(&a.size).then(a.path.cmp(&b.path)));
    o.dedup_by(|a, b| a.path == b.path);
    o.truncate(MAX);
    o
}
pub fn list(keep: &[String]) -> Vec<Big> {
    let roots: Vec<PathBuf> = [&FOLDERID_Downloads, &FOLDERID_Desktop, &FOLDERID_Documents, &FOLDERID_Videos, &FOLDERID_Pictures, &FOLDERID_Music].into_iter().filter_map(known).collect();
    find(&roots, keep)
}
/// À la corbeille. Trop gros pour elle : Windows demande avant d'effacer pour de bon.
pub fn bin(p: &str) -> bool {
    let from: Vec<u16> = p.encode_utf16().chain([0, 0]).collect();
    let mut s = SHFILEOPSTRUCTW { wFunc: FO_DELETE, pFrom: PCWSTR(from.as_ptr()), fFlags: (FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_WANTNUKEWARNING).0 as u16, ..Default::default() };
    unsafe { SHFileOperationW(&mut s) == 0 && !s.fAnyOperationsAborted.as_bool() && !Path::new(p).exists() }
}

#[cfg(test)]
mod tests {
    #[test]
    fn petits_et_recents_laisses() {
        let d = std::env::temp_dir().join(format!("aybar-essai-gros-{}", std::process::id()));
        for n in ["projet/.git", "iCloud Photos/Photos", "Megane"] { std::fs::create_dir_all(d.join(n)).unwrap(); }
        for (n, len, old) in [("film.mkv", super::MIN + 5, true), ("neuf.iso", super::MIN + 5, false), ("petit.zip", 50, true), ("garde.bin", super::MIN + 5, true), ("projet/data.bin", super::MIN + 5, true), ("iCloud Photos/Photos/IMG_1.MOV", super::MIN + 5, true), ("Megane/notice.mp4", super::MIN + 4, true)] {
            let f = std::fs::File::create(d.join(n)).unwrap();
            f.set_len(len).unwrap();
            if old { use std::os::windows::fs::FileTimesExt; let t = std::time::SystemTime::now() - std::time::Duration::from_secs(200 * 86400); f.set_times(std::fs::FileTimes::new().set_modified(t).set_created(t)).unwrap(); }
        }
        let l = super::find(std::slice::from_ref(&d), &[d.join("garde.bin").to_string_lossy().to_lowercase()]);
        assert_eq!(l.iter().map(|b| (b.path.rsplit('\\').next().unwrap(), b.days)).collect::<Vec<_>>(), [("film.mkv", 200), ("notice.mp4", 200)]);
        std::fs::remove_dir_all(d).unwrap();
    }
}
