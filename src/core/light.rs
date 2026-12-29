//! Alléger ce PC : quelles apps du démarrage proposer de couper, et lesquelles ne jamais toucher.

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Item { pub id: String, pub name: String, /// Programme ou app du Store, pour l'icône.
    pub path: String, pub on: bool, pub advised: bool, /// Mémoire utilisée en ce moment.
    pub ram: f64 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct State { pub items: Vec<Item>, /// Gardées d'office : sécurité, pilotes, anti-triche, Windows.
    pub kept: usize, /// Installées pour tout le PC : seul un administrateur les coupe.
    pub shared: usize, /// Transparence et animations de Windows.
    pub clear: bool, pub moves: bool }
impl State {
    pub fn advised(&self) -> impl Iterator<Item = &Item> { self.items.iter().filter(|i| i.on && i.advised) }
    /// Ce que le prochain démarrage économise : mémoire des apps coupées à l'instant (`cut`). Une app coupée depuis longtemps et ouverte à la main n'y compte pas.
    pub fn saved(&self, cut: &[String]) -> f64 { self.items.iter().filter(|i| !i.on && cut.iter().any(|c| base(c) == base(&i.id))).fold(0., |n, i| n + i.ram) }
}
/// Repère sans la liste des tâches d'une app du Store, qui change selon celles qui sont allumées.
pub fn base(id: &str) -> &str { if id.starts_with("app:") { id.split('\\').next().unwrap_or(id) } else { id } }
/// « EpicGamesLauncher » : « Epic Games Launcher ». Les noms en deux mots collés (OneDrive, WhatsApp) restent.
fn spaced(n: &str) -> String {
    let mut o = String::new();
    let mut low = false;
    for c in n.chars() { if low && c.is_uppercase() { o.push(' '); } low = c.is_lowercase(); o.push(c); }
    if o.matches(' ').count() > 1 || o.ends_with(" Client") || o.ends_with(" Launcher") { o } else { n.into() }
}

const KEEP: [&str; 61] = ["defender", "securityhealth", "antivirus", "antimalware", "avast", "avg", "avira", "bitdefender", "kaspersky", "eset", "norton", "mcafee", "malwarebytes", "sophos", "trend micro", "f-secure", "panda", "webroot", "comodo", "emsisoft", "crowdstrike", "sentinelone",
    "vanguard", "vgtray", "easyanticheat", "easy anti", "battleye", "faceit", "anticheat", "anti-cheat",
    "realtek", "rtkaud", "nvidia", "advanced micro devices", "amd", "radeon", "intel", "synaptics", "elan", "elantech", "alps", "conexant", "dolby", "dts", "waves", "maxxaudio", "nahimic", "touchpad", "bluetooth", "driver", "pilote", "logi", "logitech", "lghub", "razer", "corsair", "steelseries", "wacom", "vpn", "bitwarden", "1password"];
const ADVISED: [&str; 26] = ["steam", "epicgames", "epic games", "eadesktop", "ea desktop", "ubisoft", "gog galaxy", "galaxyclient", "battle.net", "riotclient", "riot client", "spotify", "teams", "skype", "autolaunch", "opera", "ccleaner", "creative cloud", "acrobat", "ituneshelper", "torrent", "overwolf", "wallpaper engine update", "update helper", "updater", "jusched"];
/// Apps de fond qu'un jeu peut faire passer après lui : aucune ne joue de son ni ne parle au jeu.
const ECO: [&str; 24] = ["onedrive.exe", "dropbox.exe", "googledrivefs.exe", "icloudservices.exe", "iclouddrive.exe", "epicgameslauncher.exe", "epicwebhelper.exe", "eadesktop.exe", "ealauncher.exe", "upc.exe", "ubisoftconnect.exe", "galaxyclient.exe", "galaxyclient helper.exe", "creative cloud.exe", "ccxprocess.exe", "coresync.exe", "adobecollabsync.exe", "googleupdate.exe", "updater.exe", "microsoftedgeupdate.exe", "phoneexperiencehost.exe", "widgets.exe", "skype.exe", "jusched.exe"];

/// Logiciels de direct : tant qu'il y en a un, AyBar ne se montre pas à l'image.
pub fn streams(exe: &str) -> bool { ["obs64.exe", "obs32.exe", "streamlabs obs.exe", "streamlabs desktop.exe", "xsplit.core.exe", "prismlivestudio.exe", "meld studio.exe", "twitchstudio.exe"].contains(&exe.to_lowercase().as_str()) }
/// Un mot entier, ou le début d'un mot pour les noms longs.
fn has(text: &str, word: &str) -> bool {
    text.match_indices(word).any(|(i, _)| {
        let before = text[..i].chars().next_back().is_some_and(char::is_alphanumeric);
        let after = text[i + word.len()..].chars().next().is_some_and(char::is_alphanumeric);
        !before && (!after || word.len() > 4)
    })
}
/// À ne jamais proposer. `about` : nom, programme et éditeur.
pub fn keep(about: &str, path: &str, windows: &str) -> bool {
    let t = about.to_lowercase();
    KEEP.iter().any(|w| has(&t, w)) || (!windows.is_empty() && path.to_lowercase().starts_with(&format!("{}\\", windows.to_lowercase())))
}
pub fn advised(about: &str) -> bool { let t = about.to_lowercase(); ADVISED.iter().any(|w| t.contains(w)) }
pub fn eco(path: &str) -> bool { let n = path.rsplit('\\').next().unwrap_or("").to_lowercase(); ECO.contains(&n.as_str()) }
/// État écrit par le Gestionnaire des tâches : premier octet impair, app coupée.
pub fn allowed(b: Option<&[u8]>) -> bool { b.and_then(|b| b.first()).is_none_or(|b| b & 1 == 0) }
/// Programme d'une ligne de commande.
pub fn program(cmd: &str) -> String {
    let c = cmd.trim();
    if let Some(r) = c.strip_prefix('"') { return r.split('"').next().unwrap_or("").into(); }
    match c.to_ascii_lowercase().find(".exe") { Some(i) => c[..i + 4].into(), None => c.split(' ').next().unwrap_or("").into() }
}
/// Nom technique (« electron.app.Truc », « Truc_1A2B… ») : `None`, la description du programme est plus claire.
pub fn title(name: &str) -> Option<String> {
    let n = name.strip_prefix("electron.app.").unwrap_or(name).trim();
    let code = n.contains(['{', '_']) || n.to_lowercase().contains("autolaunch") || (n.contains('.') && !n.contains(' ') && !n.eq_ignore_ascii_case("battle.net"));
    (!code && !n.is_empty()).then(|| if n.contains(' ') { n.into() } else { spaced(n) })
}
const COMMON: [&str; 13] = ["program files", "program files (x86)", "common files", "programdata", "local", "roaming", "programs", "windows", "system32", "syswow64", "desktop", "downloads", "temp"];
/// Dossier propre à l'app : tous ses programmes comptent. `None` : dossier partagé, seul ce programme compte.
pub fn home(path: &str) -> Option<String> {
    let p = path.to_lowercase();
    let d = &p[..p.rfind('\\')?];
    let last = d.rsplit('\\').next()?;
    (d.matches('\\').count() > 1 && !COMMON.contains(&last)).then(|| format!("{d}\\"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn never_touches_what_matters() {
        let w = "C:\\Windows";
        for t in ["SecurityHealth", "Riot Vanguard", "RtkAudUService Realtek HD Audio", "AMD Noise Suppression", "ESET Security", "Logitech G HUB lghub", "Bitwarden", "AVG Antivirus"] { assert!(keep(t, "C:\\x\\a.exe", w), "{t}"); }
        assert!(keep("Truc", "C:\\WINDOWS\\System32\\truc.exe", w));
        for t in ["Steam Valve Corporation", "Discord Discord Inc.", "Spotify", "Relance", "Damden Games"] { assert!(!keep(t, "C:\\x\\a.exe", w), "{t}"); }
    }
    #[test]
    fn nothing_kept_is_advised() {
        for w in KEEP { assert!(!advised(w), "{w}"); }
        assert!(advised("Steam") && advised("MicrosoftEdgeAutoLaunch_1A") && !advised("Discord") && !advised("OneDrive"));
    }
    #[test]
    fn counts_only_what_was_just_cut() {
        let x = |id: &str, on| Item { id: id.into(), on, ram: 100., ..Default::default() };
        let s = State { items: vec![x("run:Steam", false), x("run:Discord", false), x("app:Spotify_1\\a|b", false), x("run:Lueur", true)], ..Default::default() };
        assert_eq!(s.saved(&[]), 0.);
        assert_eq!(s.saved(&["run:Steam".into(), "app:Spotify_1\\a".into(), "run:Lueur".into()]), 200.);
    }
    #[test]
    fn reads_windows_formats() {
        assert!(allowed(None) && allowed(Some(&[2, 0])) && allowed(Some(&[6])) && !allowed(Some(&[3, 0])) && !allowed(Some(&[7])));
        assert_eq!(program("\"C:\\A B\\c.exe\" -silent"), "C:\\A B\\c.exe");
        assert_eq!(program("C:\\A B\\c.exe /x"), "C:\\A B\\c.exe");
        assert_eq!(title("electron.app.Claude").as_deref(), Some("Claude"));
        assert_eq!(title("EpicGamesLauncher").as_deref(), Some("Epic Games Launcher"));
        assert_eq!(title("OneDrive").as_deref(), Some("OneDrive"));
        assert_eq!(title("com.squirrel.Teams.Teams"), None);
        assert_eq!(home("C:\\Program Files (x86)\\Steam\\steam.exe").as_deref(), Some("c:\\program files (x86)\\steam\\"));
        assert_eq!(home("C:\\Users\\a\\AppData\\Local\\x.exe"), None);
        assert!(eco("C:\\x\\OneDrive.exe") && !eco("C:\\x\\Discord.exe"));
    }
}
