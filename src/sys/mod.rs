//! Appels à Windows. Rien ici ne connaît l'interface.
pub mod ai;
pub mod apps;
pub mod audio;
pub mod backup;
pub mod badge;
pub mod big;
pub mod bt;
pub mod cal;
pub mod chime;
pub mod claude;
pub mod clip;
pub mod devices;
pub mod discord;
pub mod display;
pub mod everything;
pub mod files;
pub mod foot;
pub mod transit;
pub mod glow;
pub mod http;
pub mod install;
pub mod keys;
pub mod light;
pub mod lueur;
pub mod media;
pub mod net;
pub mod notes;
pub mod ocr;
pub mod places;
pub mod recent;
pub mod secret;
pub mod setup;
pub mod shelf;
pub mod paper;
pub mod lag;
pub mod power;
pub mod got;
pub mod shell;
pub mod sort;
pub mod speed;
pub mod spotify;
pub mod stats;
pub mod tidy;
pub mod tray;
pub mod obs;
pub mod quiet;
pub mod series;
pub mod twitch;
pub mod wall;
pub mod weather;
pub mod windows;
pub mod worker;

pub fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }
pub fn text(w: &[u16]) -> String { String::from_utf16_lossy(&w[..w.iter().position(|c| *c == 0).unwrap_or(w.len())]) }
/// Journal : `%APPDATA%\AyBar 2\aybar.log`, repris à zéro au-delà de 1 Mo.
pub fn log(s: &str) {
    use std::io::Write;
    let p = crate::core::config::dir().join("aybar.log");
    if std::fs::metadata(&p).is_ok_and(|m| m.len() > 1 << 20) { let _ = std::fs::remove_file(&p); }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(p) {
        let n = shell::now();
        let _ = writeln!(f, "{:04}-{:02}-{:02} {}:{:02} {s}", n.day.y, n.day.m, n.day.d, n.hm(), n.sec);
    }
}
