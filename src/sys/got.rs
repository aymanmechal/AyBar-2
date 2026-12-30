//! Téléchargements : le fichier qui vient d'arriver. Windows réveille ce fil quand le dossier change, rien n'est relu sinon.
use super::{tidy::{known, APART}, wide};
use std::os::windows::fs::MetadataExt;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};
use windows::core::*;
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::Threading::{WaitForSingleObject, INFINITE};
use windows::Win32::UI::Shell::FOLDERID_Downloads;

/// Encore en route : le navigateur changera ce nom à la fin.
fn partial(n: &str) -> bool { let n = n.to_lowercase(); [".crdownload", ".part", ".partial", ".tmp", ".download", ".opdownload", ".!ut", ".ini"].iter().any(|e| n.ends_with(e)) || n.starts_with('.') || n.starts_with("~$") }
/// `AYBAR_RECUS` : dossier des essais.
fn dir() -> Option<PathBuf> { std::env::var_os("AYBAR_RECUS").map(PathBuf::from).or_else(|| known(&FOLDERID_Downloads)) }
fn fresh(d: &PathBuf, since: SystemTime) -> Vec<(SystemTime, PathBuf)> {
    let mut l: Vec<_> = std::fs::read_dir(d).into_iter().flatten().flatten().filter_map(|f| {
        let m = f.metadata().ok()?;
        let n = f.file_name().to_string_lossy().to_string();
        // un fichier déplacé ici garde sa vieille date : il n'arrive pas d'Internet
        let at = m.created().ok()?;
        (m.is_file() && m.len() > 0 && m.file_attributes() & APART == 0 && at >= since && !partial(&n) && !d.join(format!("{n}.part")).exists()).then(|| (at, f.path()))
    }).collect();
    l.sort();
    l
}
pub fn watch(out: impl Fn(String)) {
    let Some(d) = dir() else { return };
    unsafe {
        let p = wide(&d.to_string_lossy());
        let Ok(h) = FindFirstChangeNotificationW(PCWSTR(p.as_ptr()), false, FILE_NOTIFY_CHANGE_FILE_NAME | FILE_NOTIFY_CHANGE_SIZE) else { return };
        let start = SystemTime::now();
        let mut seen: Vec<PathBuf> = vec![];
        loop {
            WaitForSingleObject(h, INFINITE);
            if FindNextChangeNotification(h).is_err() { return; }
            // le navigateur écrit, renomme puis ferme : un instant suffit
            std::thread::sleep(Duration::from_millis(900));
            for (_, f) in fresh(&d, start) {
                // encore ouvert en écriture : pas fini
                if seen.contains(&f) || std::fs::OpenOptions::new().append(true).open(&f).is_err() { continue; }
                seen.push(f.clone());
                out(f.to_string_lossy().into());
            }
        }
    }
}
#[cfg(test)]
mod tests {
    #[test]
    fn pas_fini() { assert!(["a.pdf.crdownload", "A.PART", "~$cv.docx", "desktop.ini"].iter().all(|n| super::partial(n)) && !super::partial("cv.pdf")); }
}
