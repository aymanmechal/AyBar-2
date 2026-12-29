//! Sauvegarde : réglages, tâches, réveils et agenda de ce PC dans un seul fichier. Jamais un mot de passe ni une connexion.
use crate::core::config::{self, Config};
use serde_json::{json, Value};
use windows::core::*;
use windows::Win32::System::Com::*;
use windows::Win32::UI::Shell::{Common::COMDLG_FILTERSPEC, *};

const FILES: [&str; 4] = ["reglages.json", "taches.json", "reveils.json", "agenda.json"];
pub enum Event { Saved(String), /// Réglages, puis les autres fichiers, déjà vérifiés.
    Read(Box<Config>, Vec<(&'static str, Value)>), Bad(String) }

fn ask(save: bool) -> Option<String> {
    unsafe {
        let d: IFileDialog = CoCreateInstance(if save { &FileSaveDialog } else { &FileOpenDialog }, None, CLSCTX_INPROC_SERVER).ok()?;
        d.SetFileTypes(&[COMDLG_FILTERSPEC { pszName: w!("Sauvegarde AyBar"), pszSpec: w!("*.json") }]).ok()?;
        let _ = d.SetDefaultExtension(w!("json"));
        if save { let _ = d.SetFileName(w!("AyBar 2.json")); }
        d.Show(None).ok()?;
        let n = d.GetResult().ok()?.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        let s = n.to_string().ok();
        CoTaskMemFree(Some(n.0 as _));
        s
    }
}
fn pack() -> Value { json!({ "aybar2": env!("CARGO_PKG_VERSION"), "fichiers": FILES.iter().filter_map(|f| Some((f.to_string(), config::read::<Value>(&config::dir().join(f))?))).collect::<serde_json::Map<_, _>>() }) }
/// Vérifie tout avant de toucher au moindre fichier.
fn unpack(v: &Value) -> Option<(Config, Vec<(&'static str, &Value)>)> {
    let f = v["aybar2"].as_str().and(v["fichiers"].as_object())?;
    let c: Config = serde_json::from_value(f.get(FILES[0])?.clone()).ok()?;
    let rest: Vec<_> = FILES[1..].iter().filter_map(|n| Some((*n, f.get(*n)?))).collect();
    rest.iter().all(|x| x.1.is_array()).then_some((c.clean(), rest))
}
pub fn save() -> Option<Event> {
    let p = ask(true)?;
    Some(match serde_json::to_vec_pretty(&pack()).map_err(|e| e.to_string()).and_then(|b| std::fs::write(&p, b).map_err(|e| e.to_string())) { Ok(_) => Event::Saved(p), Err(e) => Event::Bad(format!("Impossible d'enregistrer ({e}).")) })
}
pub fn load() -> Option<Event> {
    let v = config::read::<Value>(std::path::Path::new(&ask(false)?)).unwrap_or_default();
    let Some((c, rest)) = unpack(&v) else { return Some(Event::Bad("Ce fichier n'est pas une sauvegarde d'AyBar 2.".into())) };
    Some(Event::Read(Box::new(c), rest.into_iter().map(|(n, x)| (n, x.clone())).collect()))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn verifie_avant() {
        let ok = json!({ "aybar2": "2", "fichiers": { "reglages.json": { "size": "l" }, "taches.json": [] } });
        let (c, rest) = unpack(&ok).unwrap();
        assert_eq!((c.size.as_str(), rest.len()), ("l", 1));
        assert!(unpack(&json!({ "aybar2": "2", "fichiers": { "reglages.json": {}, "taches.json": 3 } })).is_none());
        assert!(unpack(&json!({ "widgets": [] })).is_none());
    }
}
