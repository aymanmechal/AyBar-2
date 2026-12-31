//! Ce qu'il y a sur ce PC, pour la barre toute prête : apps, jeux, épingles de Windows. Lecture seule, hors du fil de l'interface.
use super::{apps, wide};
use crate::core::config::{self, Pin, PinApp};
use crate::core::setup::{arrange, Found, Has};
use serde_json::Value;
use std::path::{Path, PathBuf};
use windows::core::*;
use windows::Win32::System::Registry::*;

fn env(k: &str) -> PathBuf { PathBuf::from(std::env::var_os(k).unwrap_or_default()) }
fn found(name: String, path: String, game: bool) -> Found { Found { key: apps::key_of(&path), name, path, game } }
pub fn text(root: HKEY, key: &str, name: &str) -> Option<String> {
    let (key, name) = (wide(key), wide(name));
    let mut b = [0u16; 1024];
    let mut n = 2048u32;
    unsafe { RegGetValueW(root, PCWSTR(key.as_ptr()), PCWSTR(name.as_ptr()), RRF_RT_REG_SZ, None, Some(b.as_mut_ptr() as _), Some(&mut n)) }.is_ok().then(|| super::text(&b))
}
/// Navigateur par défaut : un mot de son nom.
fn browser() -> &'static str {
    let id = text(HKEY_CURRENT_USER, "Software\\Microsoft\\Windows\\Shell\\Associations\\UrlAssociations\\https\\UserChoice", "ProgId").unwrap_or_default().to_lowercase();
    [("chrome", "chrome"), ("edge", "edge"), ("firefox", "firefox"), ("brave", "brave"), ("operagx", "opera gx"), ("opera", "opera"), ("vivaldi", "vivaldi"), ("arc", "arc"), ("zen", "zen")].iter().find(|x| id.contains(x.0)).map_or("", |x| x.1)
}
/// Jeux que Windows a reconnus. Sert à classer une app déjà visible sur le PC, jamais à en montrer une autre.
fn played() -> Vec<String> {
    let mut o = vec![];
    unsafe {
        let mut k = HKEY::default();
        if RegOpenKeyExW(HKEY_CURRENT_USER, w!("System\\GameConfigStore\\Children"), None, KEY_READ, &mut k).is_err() { return o; }
        for i in 0.. {
            let mut b = [0u16; 128];
            let mut n = 128;
            if RegEnumKeyExW(k, i, Some(PWSTR(b.as_mut_ptr())), &mut n, None, None, None, None).is_err() { break; }
            if let Some(p) = text(HKEY_CURRENT_USER, &format!("System\\GameConfigStore\\Children\\{}", super::text(&b)), "MatchedExeFullPath") { o.push(apps::norm(&p)); }
        }
        let _ = RegCloseKey(k);
    }
    o
}
const HOMES: [&str; 7] = ["\\steamapps\\common\\", "\\epic games\\", "\\riot games\\", "\\xboxgames\\", "\\gog galaxy\\games\\", "\\ea games\\", "\\ubisoft game launcher\\games\\"];
fn is_game(key: &str, played: &[String]) -> bool { (HOMES.iter().any(|h| key.contains(h)) && !key.contains("launcher\\portal") && !key.contains("riot client")) || played.iter().any(|p| p == key) }
/// Ce programme est un jeu.
pub fn game(path: &str) -> bool { is_game(&apps::norm(path), &played()) }
/// Fichier .url : adresse et programme dont il montre l'icône.
pub fn url_file(p: &str) -> Option<(String, String)> {
    let b = std::fs::read(p).ok()?;
    let s = String::from_utf8_lossy(&b);
    let get = |k: &str| s.lines().find_map(|l| l.trim().strip_prefix(k)).unwrap_or("").to_string();
    Some((get("URL="), get("IconFile=")))
}
/// Raccourcis du bureau : souvent le seul accès à un jeu.
fn desktop(played: &[String]) -> Vec<Found> {
    let dirs = [text(HKEY_CURRENT_USER, "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Shell Folders", "Desktop").map(PathBuf::from).unwrap_or_else(|| env("USERPROFILE").join("Desktop")), env("PUBLIC").join("Desktop"), env("APPDATA").join("Microsoft\\Windows\\Start Menu\\Programs\\Steam")];
    dirs.iter().filter_map(|d| std::fs::read_dir(d).ok()).flatten().flatten().filter_map(|e| {
        let p = e.path();
        let name = p.file_stem()?.to_string_lossy().to_string();
        let path = p.to_string_lossy().to_string();
        match p.extension()?.to_string_lossy().to_lowercase().as_str() {
            "url" => url_file(&path).filter(|u| u.0.starts_with("steam://rungameid/") || u.0.starts_with("com.epicgames.launcher://apps/")).map(|_| found(name, path, true)),
            "lnk" => { let f = found(name, path, true); is_game(&f.key, played).then_some(f) }
            _ => None,
        }
    }).collect()
}
/// Champ « "clé"  "valeur" » d'un fichier de Steam.
fn vdf<'a>(s: &'a str, k: &str) -> impl Iterator<Item = String> + 'a {
    let k = format!("\"{k}\"");
    s.lines().filter_map(move |l| Some(l.trim().strip_prefix(&k)?.trim().trim_matches('"').replace("\\\\", "\\")))
}
/// Programme principal d'un jeu : celui qui porte son nom, sinon le plus gros, hors outils.
fn main_exe(dir: &Path, name: &str) -> Option<PathBuf> {
    let flat = |s: &str| -> String { s.to_lowercase().chars().filter(|c| c.is_ascii_alphanumeric()).collect() };
    let name = flat(name);
    let (mut todo, mut best, mut seen) = (vec![(dir.to_path_buf(), 0)], None, 0);
    while let Some((d, deep)) = todo.pop() {
        for e in std::fs::read_dir(d).ok()?.flatten() {
            seen += 1;
            if seen > 3000 { return best.map(|b: ((bool, u64), PathBuf)| b.1); }
            let (p, n) = (e.path(), e.file_name().to_string_lossy().to_lowercase());
            let Ok(t) = e.file_type() else { continue };
            if t.is_dir() { if deep < 4 && !["redist", "directx", "support", "_commonredist", "easyanticheat", "battleye"].iter().any(|x| n.contains(x)) { todo.push((p, deep + 1)); } }
            else if n.ends_with(".exe") && !["crash", "redist", "setup", "unins", "anticheat", "battleye", "helper", "report"].iter().any(|x| n.contains(x)) {
                let own = flat(n.trim_end_matches(".exe"));
                let z = (own.len() > 3 && name.starts_with(&own), e.metadata().map_or(0, |m| m.len()));
                if best.as_ref().is_none_or(|b| z > b.0) { best = Some((z, p)); }
            }
        }
    }
    best.map(|b| b.1)
}
/// Raccourci à nous vers un jeu : il se lance par son magasin, avec l'icône et les fenêtres de son programme.
fn shortcut(name: &str, url: &str, exe: Option<PathBuf>) -> Option<Found> {
    let d = config::dir().join("jeux");
    std::fs::create_dir_all(&d).ok()?;
    let clean: String = name.chars().filter(|c| !"<>:\"/\\|?*™®".contains(*c)).collect();
    let p = d.join(format!("{}.url", clean.trim()));
    let icon = exe.map(|e| format!("IconFile={}\r\nIconIndex=0\r\n", e.display())).unwrap_or_default();
    std::fs::write(&p, format!("[InternetShortcut]\r\nURL={url}\r\n{icon}")).ok()?;
    Some(found(clean.trim().into(), p.to_string_lossy().into(), true))
}
/// Jeux Steam installés, le dernier joué d'abord.
fn steam() -> Vec<Found> {
    let Some(root) = text(HKEY_CURRENT_USER, "Software\\Valve\\Steam", "SteamPath") else { return vec![] };
    let libs = std::fs::read_to_string(Path::new(&root).join("steamapps\\libraryfolders.vdf")).unwrap_or_default();
    let mut l: Vec<(u64, String, String, PathBuf)> = vec![];
    for lib in vdf(&libs, "path") {
        let d = Path::new(&lib).join("steamapps");
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten().filter(|e| e.file_name().to_string_lossy().starts_with("appmanifest_")) {
            let s = std::fs::read_to_string(e.path()).unwrap_or_default();
            let get = |k: &str| vdf(&s, k).next().unwrap_or_default();
            let (id, name) = (get("appid"), get("name"));
            // jeu désinstallé ou pas encore téléchargé : seule sa fiche existe
            if !d.join("common").join(get("installdir")).is_dir() || id == "228980" || ["Proton", "Steam Linux", "Steamworks", "Wallpaper Engine", "SteamVR"].iter().any(|x| name.starts_with(x)) { continue; }
            l.push((get("LastPlayed").parse().unwrap_or(0), id, name, d.join("common").join(get("installdir"))));
        }
    }
    l.sort_by_key(|x| std::cmp::Reverse(x.0));
    l.into_iter().filter_map(|(_, id, name, dir)| shortcut(&name, &format!("steam://rungameid/{id}"), Some(main_exe(&dir, &name)?))).take(5).collect()
}
/// Jeux Epic installés.
fn epic() -> Vec<Found> {
    std::fs::read_dir(env("PROGRAMDATA").join("Epic\\EpicGamesLauncher\\Data\\Manifests")).into_iter().flatten().flatten().filter_map(|e| {
        let v: Value = config::read(&e.path())?;
        let s = |k: &str| v[k].as_str().unwrap_or("");
        if !v["AppCategories"].as_array()?.iter().any(|c| c == "games") || s("DisplayName").is_empty() { return None; }
        shortcut(s("DisplayName"), &format!("com.epicgames.launcher://apps/{}%3A{}%3A{}?action=launch&silent=true", s("CatalogNamespace"), s("CatalogItemId"), s("AppName")), Some(Path::new(s("InstallLocation")).join(s("LaunchExecutable"))).filter(|p| p.is_file()))
    }).take(6).collect()
}
/// Apps épinglées dans la barre de Windows, avec le raccourci d'origine (clé de leur place dans AyBar 1).
pub fn taskbar() -> Vec<(String, PinApp)> {
    let mut o = vec![];
    let mut l: Vec<PathBuf> = std::fs::read_dir(env("APPDATA").join("Microsoft\\Internet Explorer\\Quick Launch\\User Pinned\\TaskBar")).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("lnk"))).collect();
    l.sort();
    for p in l {
        let (from, name) = (p.to_string_lossy().to_string(), p.file_stem().unwrap_or_default().to_string_lossy().to_string());
        let (exe, args) = apps::link(&from).unwrap_or_default();
        let files = env("WINDIR").join("explorer.exe").to_string_lossy().to_string();
        let app = if (exe.is_empty() && matches!(name.as_str(), "File Explorer" | "Explorateur de fichiers")) || exe.eq_ignore_ascii_case(&files) && args.is_empty() { PinApp { path: files, name: "Explorateur de fichiers".into() } }
            else if args.is_empty() && exe.to_lowercase().ends_with(".exe") && Path::new(&exe).is_file() { PinApp { path: exe, name } }
            else {
                // raccourci avec ses propres options (app web…) : une copie, car Windows efface le sien quand on désépingle
                let d = config::dir().join("epingles");
                let to = d.join(p.file_name().unwrap_or_default());
                if std::fs::create_dir_all(&d).and_then(|_| std::fs::copy(&p, &to)).is_err() { continue; }
                PinApp { path: to.to_string_lossy().into(), name }
            };
        o.push((from.to_lowercase(), app));
    }
    // apps du Store : seulement dans le registre
    let mut b = vec![0u8; 64 << 10];
    let mut n = b.len() as u32;
    if unsafe { RegGetValueW(HKEY_CURRENT_USER, w!("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Taskband"), w!("Favorites"), RRF_RT_REG_BINARY, None, Some(b.as_mut_ptr() as _), Some(&mut n)) }.is_ok() {
        for id in store_ids(&b[..n as usize]) { let p = format!("shell:AppsFolder\\{id}"); if let Some(name) = apps::title(&p) { o.push((p.to_lowercase(), PinApp { path: p, name })); } }
    }
    o
}
/// Identifiants « Éditeur.App_1234567890abc!App » dans des données de Windows.
fn store_ids(b: &[u8]) -> Vec<String> {
    let mut o: Vec<String> = vec![];
    for from in 0..2.min(b.len()) {
        let s: String = char::decode_utf16(b[from..].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]]))).map(|c| c.unwrap_or(' ')).collect();
        for t in s.split(|c: char| !c.is_ascii_alphanumeric() && !"._-!".contains(c)) {
            if t.split_once('!').and_then(|(f, a)| Some((f.rsplit_once('_')?.1.len() == 13, !a.is_empty()))) == Some((true, true)) && !o.iter().any(|x| x == t) { o.push(t.into()); }
        }
    }
    o
}
/// Toutes les apps à ranger.
pub fn scan() -> Vec<Found> {
    let played = played();
    let mut l = steam();
    l.extend(epic());
    l.extend(desktop(&played));
    l.extend(apps::installed().into_iter().map(|(n, p)| { let mut f = found(n, p, false); f.game = is_game(&f.key, &played); f }));
    l
}
pub fn ready() -> (Vec<Pin>, Has) {
    let bar: Vec<Found> = taskbar().into_iter().map(|(_, a)| found(a.name, a.path, false)).collect();
    let l = scan();
    let discord = l.iter().chain(&bar).any(|f| f.name.eq_ignore_ascii_case("discord"));
    let screens = unsafe { windows::Win32::UI::WindowsAndMessaging::GetSystemMetrics(windows::Win32::UI::WindowsAndMessaging::SM_CMONITORS) } as usize;
    (arrange(&l, &bar, browser()), Has { discord, screens, ..Default::default() })
}
#[cfg(test)]
mod tests {
    #[test]
    fn lectures() {
        let s = "\"libraryfolders\"\n{\n\t\"0\"\n\t{\n\t\t\"path\"\t\t\"D:\\\\Jeux\\\\Steam\"\n\t\t\"label\"\t\t\"\"\n";
        assert_eq!(super::vdf(s, "path").collect::<Vec<_>>(), ["D:\\Jeux\\Steam"]);
        let b: Vec<u8> = "\u{1}\u{2}SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify\u{0}x!y".encode_utf16().flat_map(|c| c.to_le_bytes()).collect();
        assert_eq!(super::store_ids(&b), ["SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify"]);
        assert_eq!(super::store_ids(&[&[7u8][..], &b].concat()), ["SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify"]);
        assert!(super::is_game("d:\\steamapps\\common\\peak\\peak.exe", &[]) && !super::is_game("c:\\program files\\epic games\\launcher\\portal\\binaries\\win64\\epicgameslauncher.exe", &[]));
    }
}
