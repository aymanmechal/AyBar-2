//! Grand rangement : lire les noms des dossiers et des fichiers en vrac. Rien n'est ouvert ni déplacé.
use super::tidy::{closed, known, newest, Places, APART};
use crate::core::{sort::*, tidy::kind};
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};
use windows::Win32::UI::Shell::*;

const DEEP: usize = 3;
/// Au-delà, c'est un jeu ou un programme, pas un dossier de rangement.
const MANY: usize = 1500;

struct Look<'a> { used: &'a [String], loose: Vec<PathBuf>, seen: Vec<Seen> }
impl Look<'_> {
    /// `bulk` : dossier fourre-tout, ses fichiers sont à ranger.
    fn dir(&mut self, d: &Path, deep: usize, bulk: bool, skip: &[PathBuf]) {
        if deep > 0 && closed(d) { return; }
        let l: Vec<_> = std::fs::read_dir(d).into_iter().flatten().flatten().filter_map(|f| Some((f.metadata().ok()?, f))).filter(|(m, _)| m.file_attributes() & APART == 0).collect();
        let names = || l.iter().filter(|x| !x.0.is_dir()).map(|x| x.1.file_name().to_string_lossy().to_string());
        // des programmes à côté : ses fichiers en ont besoin
        if deep > 0 && !bulk && (l.len() > MANY || names().any(|n| { let n = n.to_lowercase(); n.ends_with(".dll") || n.ends_with(".exe") })) { return; }
        if bulk {
            let fresh = SystemTime::now() - Duration::from_secs(300);
            for (m, f) in &l {
                let p = f.path();
                if !m.is_dir() && newest(m) < fresh && kind(&f.file_name().to_string_lossy()).is_some() && !self.used.contains(&p.to_string_lossy().to_lowercase()) { self.loose.push(p); }
            }
        } else { self.seen.push(Seen { path: d.into(), files: names().collect() }); }
        if deep < DEEP && (!bulk || deep == 0) { for (m, f) in &l { let p = f.path(); if m.is_dir() && !skip.contains(&p) { self.dir(&p, deep + 1, false, skip); } } }
    }
}
pub fn look(keep: &[String]) -> Option<Plan> {
    let p = Places::here()?;
    let roots = Roots { docs: known(&FOLDERID_Documents)?, images: known(&FOLDERID_Pictures)?, videos: known(&FOLDERID_Videos)?, music: known(&FOLDERID_Music)? };
    let mut used = super::tidy::used(&p);
    used.extend_from_slice(keep);
    let mut l = Look { used: &used, loose: vec![], seen: vec![] };
    let music = Some(p.to.music.clone()).filter(|d| *d != roots.music && d.file_name().is_some_and(|n| n.to_string_lossy().contains("trier")));
    // fourre-tout de « Ranger », puis le reste
    let piles: Vec<PathBuf> = [p.to.todo.join("Documents"), p.to.todo.join("Archives"), p.to.todo.join("Autres"), p.to.images.clone(), p.to.videos.clone()].into_iter().chain(music).collect();
    let skip: Vec<PathBuf> = piles.iter().cloned().chain([p.to.todo.clone(), p.to.shots.clone()]).collect();
    for r in [&roots.docs, &roots.images, &roots.videos, &roots.music] { l.dir(r, 0, true, &skip); }
    for d in piles.iter().filter(|d| d.is_dir()) { l.dir(d, 1, true, &skip); }
    let Look { mut loose, seen, .. } = l;
    loose.sort();
    loose.dedup();
    Some(plan(roots, loose, &seen))
}
