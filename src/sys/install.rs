//! Installation sans droits d'administrateur, et mises à jour depuis les versions publiées sur GitHub.
use super::{http, wide};
use serde_json::Value;
use std::path::{Path, PathBuf};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::System::{Com::*, Registry::*, Threading::*};
use windows::Win32::UI::{Shell::*, WindowsAndMessaging::*};

const VERSION: &str = env!("CARGO_PKG_VERSION");
const KEY: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\AyBar 2");
fn env(k: &str) -> PathBuf { PathBuf::from(std::env::var_os(k).unwrap_or_default()) }
fn dir() -> PathBuf { env("LOCALAPPDATA").join("Programs").join("AyBar 2") }
fn exe() -> PathBuf { dir().join("AyBar 2.exe") }
fn shortcut() -> PathBuf { env("APPDATA").join("Microsoft\\Windows\\Start Menu\\Programs\\AyBar 2.lnk") }
pub fn installed() -> bool { std::env::current_exe().is_ok_and(|e| e.to_string_lossy().eq_ignore_ascii_case(&exe().to_string_lossy())) }

fn set(name: PCWSTR, v: &str) { let v = wide(v); unsafe { let _ = RegSetKeyValueW(HKEY_CURRENT_USER, KEY, name, REG_SZ.0, Some(v.as_ptr() as _), v.len() as u32 * 2); } }
/// Fiche dans « Applications installées ».
fn register() {
    let e = exe().to_string_lossy().to_string();
    for (n, v) in [(w!("DisplayName"), "AyBar 2".into()), (w!("DisplayVersion"), VERSION.into()), (w!("Publisher"), "Ayman Mechal".into()), (w!("DisplayIcon"), e.clone()), (w!("InstallLocation"), dir().to_string_lossy().to_string()), (w!("UninstallString"), format!("\"{e}\" --desinstaller")), (w!("QuietUninstallString"), format!("\"{e}\" --desinstaller --sans-question"))] { set(n, &v); }
}
fn link() -> Result<()> {
    unsafe {
        let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        l.SetPath(&HSTRING::from(exe().as_path()))?;
        l.SetDescription(w!("La barre des tâches AyBar"))?;
        l.cast::<IPersistFile>()?.Save(&HSTRING::from(shortcut().as_path()), true)
    }
}
/// Copie AyBar à sa place et le lance ; celui-ci doit ensuite se fermer.
pub fn install() -> std::result::Result<(), String> { place()?; super::shell::set_login_as(Some(&exe())); after(&exe()) }
fn place() -> std::result::Result<(), String> {
    let me = std::env::current_exe().map_err(|e| e.to_string())?;
    std::fs::create_dir_all(dir()).and_then(|_| std::fs::copy(me, exe())).map_err(|e| format!("Installation impossible ({e})."))?;
    let _ = std::fs::remove_file(trial());
    register();
    let _ = link();
    Ok(())
}
/// `--installer`, lancé par AyBar 1 : seulement les fichiers. AyBar 1 se ferme ensuite, et `--passage` prend sa place.
pub fn place_quietly() -> std::result::Result<(), String> {
    unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); }
    close_running();
    // le gardien de l'ancien AyBar 2 garde le fichier un instant
    for _ in 0..20 { if place().is_ok() { return Ok(()); } std::thread::sleep(std::time::Duration::from_millis(500)); }
    place()
}
/// Lance `e` dès que ce processus est terminé.
fn after(e: &Path) -> std::result::Result<(), String> { std::process::Command::new(e).args(["--apres", &std::process::id().to_string()]).current_dir(dir()).spawn().map(|_| ()).map_err(|e| e.to_string()) }
pub fn restart() -> bool { after(&exe()).is_ok() }
pub fn wait(pid: u32) { unsafe { if let Ok(p) = OpenProcess(PROCESS_SYNCHRONIZE, false, pid) { WaitForSingleObject(p, 30_000); let _ = CloseHandle(p); } } }

/// Signal « ferme-toi », pour la désinstallation.
pub fn door() -> Result<HANDLE> { unsafe { CreateEventW(None, true, false, w!("AyBar2.ferme.toi")) } }
/// Demande à AyBar 2 de se fermer ; la barre rend sa place à Windows avant de partir.
fn close_running() {
    unsafe {
        let door = door();
        if let Ok(e) = door { let _ = SetEvent(e); }
        for _ in 0..80 { match OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, false, w!("AyBar2.une.seule")) { Ok(m) => { let _ = CloseHandle(m); std::thread::sleep(std::time::Duration::from_millis(100)); } Err(_) => break } }
        if let Ok(e) = door { let _ = CloseHandle(e); }
    }
}
pub fn uninstall(quiet: bool) {
    unsafe {
        if !quiet && MessageBoxW(None, w!("Désinstaller AyBar 2 ?\n\nLa barre de Windows et les apps du démarrage reviennent comme avant. Tes connexions (iCloud, Discord, Twitch) sont effacées.\n\nRestent sur ce PC : tes réglages, tes notes et tes tâches, et Everything s'il est installé. Il se désinstalle au même endroit."), w!("AyBar 2"), MB_YESNO | MB_ICONQUESTION) != IDYES { return; }
        close_running();
        // pas rendus par AyBar lui-même : il était fermé, ou arrêté net
        let c = crate::core::config::read::<crate::core::config::Config>(&crate::core::config::dir().join("reglages.json")).unwrap_or_default();
        if let Some(s) = c.taskbar { super::shell::show_taskbar(s); }
        for i in &c.cut { super::light::set(i, true); }
        for n in ["icloud", "discord", "twitch"] { super::secret::forget(n); }
        super::shell::set_login(false);
        let _ = std::fs::remove_file(shortcut());
        let _ = RegDeleteTreeW(HKEY_CURRENT_USER, KEY);
    }
    // un programme ne peut pas effacer son propre fichier : une commande invisible le fait juste après
    super::shell::command(&format!("ping -n 3 127.0.0.1 >nul & rmdir /s /q \"{}\"", dir().display()));
}

/// Comparable : 2.0.0-alpha.5 < 2.0.0-alpha.10 < 2.0.0-beta.1 < 2.0.0.
fn rank(v: &str) -> Option<(u32, u32, u32, u8, u32)> {
    let (n, pre) = v.trim_start_matches('v').split_once('-').map_or((v.trim_start_matches('v'), None), |x| (x.0, Some(x.1)));
    let mut p = n.split('.').map(|x| x.parse::<u32>().ok());
    let (a, b, c) = (p.next()??, p.next()??, p.next()??);
    let (k, i) = match pre { None => (9, 0), Some(s) => { let (w, i) = s.split_once('.')?; (["alpha", "beta", "rc"].iter().position(|x| *x == w)? as u8, i.parse().ok()?) } };
    Some((a, b, c, k, i))
}
/// Version plus récente que `now` : numéro, adresse, empreinte.
fn newest(l: &Value, now: &str, refused: &str) -> Option<(String, String, String)> {
    l.as_array()?.iter().filter(|r| r["draft"] != true && r["tag_name"].as_str().is_none_or(|v| v.trim_start_matches('v') != refused)).filter_map(|r| {
        let v = r["tag_name"].as_str()?;
        let a = r["assets"].as_array()?.iter().find(|a| a["name"] == "AyBar-2.exe")?;
        Some((rank(v)?, (v.trim_start_matches('v').to_string(), a["browser_download_url"].as_str()?.to_string(), a["digest"].as_str()?.strip_prefix("sha256:")?.to_lowercase())))
    }).max_by_key(|x| x.0).filter(|x| rank(now).is_some_and(|n| x.0 > n)).map(|x| x.1)
}
pub fn sha256(b: &[u8]) -> String {
    super::secret::hash(b).map(|o| o.iter().map(|x| format!("{x:02x}")).collect()).unwrap_or_default()
}
/// Renomme, en insistant cinq secondes : un antivirus lit souvent un programme qui vient d'arriver.
fn moved(from: &std::path::Path, to: &std::path::Path) -> std::io::Result<()> {
    for _ in 0..10 { if std::fs::rename(from, to).is_ok() { return Ok(()); } std::thread::sleep(std::time::Duration::from_millis(500)); }
    std::fs::rename(from, to)
}
/// Cherche une version, la vérifie et la met en place. Elle sert au prochain démarrage. `Ok(None)` : déjà à jour.
pub fn update() -> std::result::Result<Option<String>, String> {
    let from = std::env::var("AYBAR_MAJ").ok().filter(|u| u.starts_with("http://127.0.0.1:")).unwrap_or("https://api.github.com/repos/aymanmechal/AyBar-2/releases?per_page=10".into());
    let get = |u: &str| http::url("GET", u, "", None).filter(|r| r.0 == 200).map(|r| r.1);
    let l: Value = get(&from).and_then(|b| serde_json::from_slice(&b).ok()).ok_or("Versions introuvables pour l'instant.")?;
    let Some((v, url, sum)) = newest(&l, VERSION, std::fs::read_to_string(refused()).unwrap_or_default().trim()) else { return Ok(None) };
    let b = get(&url).ok_or("Téléchargement interrompu.")?;
    if sha256(&b) != sum { return Err("Fichier téléchargé abîmé : il est ignoré.".into()); }
    // un programme lancé peut être renommé, pas remplacé
    let (new, old) = (dir().join("nouveau.exe"), dir().join("ancien.exe"));
    let swap = || -> std::io::Result<()> {
        std::fs::write(&new, &b)?;
        let _ = std::fs::remove_file(&old);
        moved(&exe(), &old)?;
        moved(&new, &exe()).inspect_err(|_| { let _ = std::fs::rename(&old, exe()); })
    };
    swap().map_err(|e| format!("Mise à jour impossible ({e})."))?;
    let _ = std::fs::write(trial(), format!("{v} 0"));
    Ok(Some(v))
}
/// Nouvelle version à l'essai : son numéro et combien de fois elle a démarré. L'ancienne reste à côté jusqu'à `settled`.
fn trial() -> PathBuf { dir().join("essai.txt") }
/// Version qui n'a pas tenu : elle n'est plus reprise.
fn refused() -> PathBuf { dir().join("refusee.txt") }
fn on_trial() -> Option<(String, u32)> { let s = std::fs::read_to_string(trial()).ok()?; let (v, n) = s.trim().split_once(' ')?; Some((v.into(), n.parse().ok()?)) }
/// Arrêt brutal d'une version à l'essai : elle a droit à un autre départ, puis l'ancienne revient.
pub fn retry() { if installed() && on_trial().is_some() { let _ = after(&exe()); } }
/// Au démarrage. Vrai : la version à l'essai s'est arrêtée deux fois, l'ancienne reprend sa place ; celle-ci doit se fermer.
pub fn begin() -> bool {
    if !installed() { return false; }
    register();
    let (old, bad) = (dir().join("ancien.exe"), dir().join("ratee.exe"));
    let Some((v, n)) = on_trial() else { clear(); return false };
    if n < 2 || !old.exists() { let _ = std::fs::write(trial(), format!("{v} {}", n + 1)); return false; }
    let _ = std::fs::remove_file(&bad);
    if moved(&exe(), &bad).is_err() { return false; }
    if moved(&old, &exe()).is_err() { let _ = moved(&bad, &exe()); return false; }
    let _ = std::fs::write(refused(), &v);
    let _ = std::fs::remove_file(trial());
    super::log(&format!("la version {v} ne tient pas : retour à la précédente"));
    after(&exe()).is_ok()
}
/// La version tient depuis deux minutes : l'ancienne s'en va.
pub fn settled() { if installed() && on_trial().is_some() { let _ = std::fs::remove_file(trial()); clear(); } }
/// Efface les anciens fichiers dès que Windows les lâche.
fn clear() {
    std::thread::spawn(|| for _ in 0..120 {
        if ["ancien.exe", "ratee.exe"].map(|n| dir().join(n)).iter().all(|f| !f.exists() || std::fs::remove_file(f).is_ok()) { return; }
        std::thread::sleep(std::time::Duration::from_secs(1));
    });
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn versions() {
        let l = ["2.0.0-alpha.5", "2.0.0-alpha.10", "2.0.0-beta.1", "2.0.0", "2.0.1"].map(|v| rank(v).unwrap());
        assert!(l.windows(2).all(|w| w[0] < w[1]) && rank("2.0").is_none() && rank("n'importe").is_none());
        let r = |v: &str, d: Value| json!({ "tag_name": v, "draft": false, "assets": [{ "name": "AyBar-2.exe", "browser_download_url": v, "digest": d }] });
        let l = json!([r("v2.0.0-alpha.6", json!("sha256:AB")), r("v2.0.0-alpha.12", json!("sha256:CD")), r("v3.0.0", json!(null))]);
        assert_eq!(newest(&l, "2.0.0-alpha.5", ""), Some(("2.0.0-alpha.12".into(), "v2.0.0-alpha.12".into(), "cd".into())), "sans empreinte : ignorée");
        assert_eq!(newest(&l, "2.0.0-alpha.5", "2.0.0-alpha.12").map(|x| x.0).as_deref(), Some("2.0.0-alpha.6"), "version refusée : passée");
        assert_eq!(newest(&l, "2.0.0", ""), None);
        assert_eq!(sha256(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    }
}
