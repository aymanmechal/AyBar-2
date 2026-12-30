#![cfg_attr(not(test), windows_subsystem = "windows")]
//! AyBar 2 : la barre des tâches d'Ayman, en natif.
mod app;
mod bar;
mod control;
mod core;
mod panels;
mod probe;
mod snapshot;
mod sys;
mod ui;
mod win;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if let Some(i) = args.iter().position(|a| a == "--lire") { let s = probe::run(); let _ = std::fs::write(args.get(i + 1).cloned().unwrap_or("lire.txt".into()), s); return; }
    if let Some(i) = args.iter().position(|a| a == "--garde") {
        if let (Some(p), Some(s)) = (args.get(i + 1).and_then(|s| s.parse().ok()), args.get(i + 2).and_then(|s| s.parse().ok())) { sys::shell::guard_main(p, s); }
        return;
    }
    if args.get(1).is_some_and(|a| a == "--papiers") { sys::paper::main(args.get(2).is_some_and(|a| a == "un"), args.into_iter().skip(3).collect()); return; }
    if let Some(i) = args.iter().position(|a| a == "--captures") {
        let dir = args.get(i + 1).cloned().unwrap_or("captures".into());
        if let Err(e) = snapshot::run(std::path::Path::new(&dir), args.iter().any(|a| a == "--vrai")) { eprintln!("{e}"); std::process::exit(1); }
        return;
    }
    if args.iter().any(|a| a == "--desinstaller") { sys::install::uninstall(args.iter().any(|a| a == "--sans-question")); return; }
    if args.iter().any(|a| a == "--installer") { if let Err(e) = sys::install::place_quietly() { eprintln!("{e}"); std::process::exit(1); } return; }
    if let Some(p) = args.iter().position(|a| a == "--apres").and_then(|i| args.get(i + 1)?.parse().ok()) { sys::install::wait(p); }
    std::panic::set_hook(Box::new(|p| sys::log(&format!("ERREUR {p}"))));
    if let Err(e) = win::run(args.iter().any(|a| a == "--essai")) { sys::log(&format!("ERREUR {e}")); }
}
