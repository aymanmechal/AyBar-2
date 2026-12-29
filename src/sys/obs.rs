//! OBS : lit son journal et son profil, appuie sur le raccourci de la personne, relance avec le tampon de relecture.
use super::{setup, shell, stats};
use crate::core::obs::{journal, profile, State};
use std::path::PathBuf;
use std::time::Duration;
use windows::Win32::System::Registry::HKEY_LOCAL_MACHINE;

/// `AYBAR_OBS` remplace son dossier pendant les essais.
fn dir() -> PathBuf { std::env::var_os("AYBAR_OBS").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join("obs-studio")) }
pub fn read() -> State {
    let d = dir();
    let mut o = State { read: true, on: stats::names().iter().any(|n| ["obs64.exe", "obs32.exe"].contains(&n.to_lowercase().as_str())), ..Default::default() };
    // le dernier par le nom, qui est une date : Windows ne met pas toujours à jour l'heure d'un fichier encore ouvert
    let newest = std::fs::read_dir(d.join("logs")).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "txt")).max();
    if let Some(b) = newest.and_then(|p| std::fs::read(p).ok()) { journal(&String::from_utf8_lossy(&b), &mut o); }
    if !o.on { o.live = false; }
    // le profil choisi dans OBS d'abord, puis le premier qui garde une relecture
    let ini = |n: &str| std::fs::read_to_string(d.join(n)).unwrap_or_default();
    let cur = [ini("user.ini"), ini("global.ini")].iter().find_map(|s| s.lines().find_map(|l| l.strip_prefix("ProfileDir=").map(String::from)));
    let all = std::fs::read_dir(d.join("basic").join("profiles")).into_iter().flatten().flatten().map(|e| e.file_name().to_string_lossy().to_string());
    for n in cur.into_iter().chain(all) {
        let Ok(s) = std::fs::read_to_string(d.join("basic").join("profiles").join(&n).join("basic.ini")) else { continue };
        if profile(&s, &mut o) { o.profile = s.lines().find_map(|l| l.trim_start_matches('\u{feff}').strip_prefix("Name=")).unwrap_or(&n).into(); break; }
    }
    o
}
/// Appuie sur le raccourci, puis attend qu'OBS confirme. `None` : rien n'est venu.
pub fn save(keys: &[u16]) -> Option<String> {
    let old = read().last;
    // OBS regarde le clavier toutes les 25 ms : un appui trop court lui échappe
    shell::keys_held(keys, Duration::from_millis(120));
    (0..12).find_map(|_| { std::thread::sleep(Duration::from_millis(500)); read().last.filter(|l| Some(l) != old.as_ref()) })
}
pub fn exe() -> Option<PathBuf> {
    let d = setup::text(HKEY_LOCAL_MACHINE, "SOFTWARE\\OBS Studio", "").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(std::env::var_os("ProgramFiles").unwrap_or_default()).join("obs-studio"));
    Some(d.join("bin").join("64bit").join("obs64.exe")).filter(|p| p.exists())
}
/// Lance OBS réduit, tampon de relecture en marche. Un OBS bloqué est arrêté d'abord, avec sa marque de plantage : sinon il
/// ouvre une question que personne ne voit.
pub fn start(profile: &str) -> bool {
    if read().stuck() {
        for p in stats::pids(&["obs64.exe", "obs32.exe"]) { super::windows::kill(p); }
        std::thread::sleep(Duration::from_millis(1500));
        for e in std::fs::read_dir(dir().join(".sentinel")).into_iter().flatten().flatten() { if e.file_name().to_string_lossy().starts_with("run_") { let _ = std::fs::remove_file(e.path()); } }
        super::log("OBS : bloqué, arrêté puis relancé");
    }
    let Some(e) = exe() else { return false };
    let mut c = std::process::Command::new(&e);
    c.current_dir(e.parent().unwrap()).args(["--startreplaybuffer", "--minimize-to-tray"]);
    if !profile.is_empty() { c.args(["--profile", profile]); }
    c.spawn().is_ok()
}
