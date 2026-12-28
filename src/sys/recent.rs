//! Fichiers récents de Windows, rangés par app : celle qui les ouvre par défaut. Les dossiers vont à l'Explorateur.
use super::{apps, text, wide};
use std::{collections::HashMap, path::Path};
use windows::core::*;
use windows::Win32::UI::Shell::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Recent { pub name: String, pub path: String, /// Programme, sans son dossier.
    pub app: String }

pub fn file(p: &str) -> String { p.rsplit('\\').next().unwrap_or(p).to_lowercase() }
fn opener(ext: &str) -> String {
    let (e, mut b, mut n) = (wide(ext), [0u16; 1024], 1024);
    unsafe { let _ = AssocQueryStringW(ASSOCF_NONE, ASSOCSTR_EXECUTABLE, PCWSTR(e.as_ptr()), None, Some(PWSTR(b.as_mut_ptr())), &mut n); }
    file(&text(&b))
}
/// Lent (un raccourci par fichier) : hors du fil de l'interface.
pub fn list() -> Vec<Recent> {
    let d = Path::new(&std::env::var_os("APPDATA").unwrap_or_default()).join("Microsoft\\Windows\\Recent");
    let mut l: Vec<_> = std::fs::read_dir(d).into_iter().flatten().flatten().filter(|e| e.path().extension().is_some_and(|x| x.eq_ignore_ascii_case("lnk"))).filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path()))).collect();
    l.sort_by_key(|x| std::cmp::Reverse(x.0));
    let (mut by, mut o): (HashMap<String, String>, Vec<Recent>) = Default::default();
    for (_, p) in l.into_iter().take(150) {
        let Some(t) = apps::target(&p.to_string_lossy()) else { continue };
        // disques du PC seulement : un partage réseau absent bloquerait
        if t.as_bytes().get(1) != Some(&b':') || o.iter().any(|r| r.path.eq_ignore_ascii_case(&t)) { continue; }
        let q = Path::new(&t);
        let Ok(m) = std::fs::metadata(q) else { continue };
        let app = if m.is_dir() { "explorer.exe".into() } else { let Some(x) = q.extension() else { continue }; by.entry(x.to_string_lossy().to_lowercase()).or_insert_with_key(|x| opener(&format!(".{x}"))).clone() };
        o.push(Recent { name: q.file_name().map_or(t.clone(), |n| n.to_string_lossy().into()), path: t.clone(), app });
    }
    o
}
/// Navigateur : option qui ouvre une fenêtre privée.
pub fn private(app: &str) -> Option<&'static str> {
    Some(match app { "chrome.exe" | "brave.exe" | "vivaldi.exe" => "--incognito", "msedge.exe" => "--inprivate", "opera.exe" => "--private", "firefox.exe" => "-private-window", _ => return None })
}
