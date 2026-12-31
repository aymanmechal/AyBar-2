//! Barre toute prête : range les apps du PC par thème et choisit les tuiles de chaque écran.
use super::config::{place_key, Config, Folder, Pin, PinApp, CUT, RELAY};
use super::search::fold;

/// App trouvée sur le PC. `game` : reconnue comme un jeu par son dossier, son lanceur ou Windows.
#[derive(Clone, Debug)]
pub struct Found { pub name: String, pub path: String, pub key: String, pub game: bool }
/// Ce que le PC a, pour choisir les tuiles.
#[derive(Clone, Copy, Debug, Default)]
pub struct Has { pub discord: bool, pub ai: bool, pub lueur: bool, pub screens: usize }

struct Group { id: &'static str, name: &'static str, color: &'static str, /// Du plus utile au moins utile.
    words: &'static [&'static str], /// Fournies avec Windows : pas de place à elles seules dans la barre.
    basic: &'static [&'static str] }
const GROUPS: [Group; 6] = [
    Group { id: "medias", name: "Médias", color: "#e5484d", words: &["spotify", "deezer", "apple music", "youtube music", "tidal", "amazon music", "soundcloud", "qobuz", "itunes", "vlc media player", "vlc", "netflix", "disney", "prime video", "amazon prime video", "crunchyroll", "twitch", "plex", "emby", "jellyfin", "kodi", "stremio", "apple tv", "mpc hc", "mpc be", "potplayer", "lecteur multimedia", "media player", "films et tv", "movies tv"], basic: &["lecteur multimedia", "media player", "films et tv", "movies tv"] },
    Group { id: "outils", name: "Utilitaires", color: "#f2a93a", words: &["calculatrice", "calculator", "outil capture d ecran", "outil capture", "snipping tool", "photos", "parametres", "settings", "bloc notes", "notepad", "gestionnaire des taches", "task manager", "appareil photo", "camera", "everything", "7 zip file manager", "winrar", "nvidia app", "nvidia geforce experience", "amd software", "msi afterburner", "logitech g hub", "razer synapse", "corsair icue", "steelseries gg", "bitwarden", "keepass", "qbittorrent", "teamviewer", "anydesk", "magnetophone", "enregistreur vocal"], basic: &["calculatrice", "calculator", "outil capture d ecran", "outil capture", "snipping tool", "photos", "parametres", "settings", "bloc notes", "notepad", "gestionnaire des taches", "task manager", "appareil photo", "camera", "everything", "7 zip file manager", "winrar", "nvidia app", "nvidia geforce experience", "amd software", "msi afterburner", "logitech g hub", "razer synapse", "corsair icue", "steelseries gg", "bitwarden", "keepass", "qbittorrent", "teamviewer", "anydesk", "magnetophone", "enregistreur vocal"] },
    Group { id: "code", name: "IA et code", color: "#36b25b", words: &["claude", "chatgpt", "perplexity", "lm studio", "visual studio code", "cursor", "visual studio", "intellij idea", "pycharm", "webstorm", "rider", "android studio", "sublime text", "notepad++", "github desktop", "docker desktop", "postman", "git bash", "unity hub", "unity", "unreal engine", "godot", "filezilla", "putty", "winscp", "windows terminal", "terminal"], basic: &["windows terminal", "terminal"] },
    Group { id: "documents", name: "Documents", color: "#c544c0", words: &["word", "excel", "powerpoint", "microsoft word", "microsoft excel", "microsoft powerpoint", "notion", "obsidian", "onenote", "libreoffice writer", "libreoffice calc", "libreoffice impress", "libreoffice", "wps office", "adobe acrobat", "acrobat reader", "foxit pdf reader", "google drive", "dropbox", "evernote", "anki", "onedrive", "pense betes", "sticky notes"], basic: &["onenote", "onedrive", "pense betes", "sticky notes"] },
    Group { id: "creation", name: "Création", color: "#9b5de5", words: &["adobe photoshop", "photoshop", "adobe illustrator", "adobe premiere pro", "adobe after effects", "adobe lightroom", "adobe lightroom classic", "adobe indesign", "davinci resolve", "capcut", "canva", "figma", "blender", "gimp", "krita", "inkscape", "affinity", "clip studio paint", "obs studio", "audacity", "fl studio", "ableton live", "reaper", "paint net", "cinema 4d", "sketchup", "vegas pro", "paint", "microsoft clipchamp", "clipchamp"], basic: &["paint", "microsoft clipchamp", "clipchamp"] },
    Group { id: "jeux", name: "Jeux", color: "#0a84ff", words: &["steam", "epic games launcher", "riot client", "valorant", "league of legends", "minecraft", "minecraft launcher", "roblox player", "roblox", "fortnite", "battle net", "ea", "ea app", "ubisoft connect", "gog galaxy", "rockstar games launcher", "xbox", "ps remote play", "geforce now", "curseforge", "playnite", "prism launcher", "genshin impact", "hoyoplay", "overwatch", "world of warcraft", "dofus", "faceit"], basic: &["xbox"] },
];
/// Discussions : à portée de clic si elles sont une ou deux, sinon dans le dossier « Réseaux ».
const CHATS: [&str; 17] = ["discord", "whatsapp", "messenger", "telegram", "telegram desktop", "signal", "snapchat", "instagram", "slack", "zoom", "zoom workplace", "teamspeak", "teamspeak 3 client", "viber", "thunderbird", "mozilla thunderbird", "tiktok"];
const BROWSERS: [&str; 12] = ["google chrome", "firefox", "mozilla firefox", "brave", "opera gx", "opera gx browser", "opera", "opera browser", "vivaldi", "arc", "zen browser", "microsoft edge"];
/// Épinglées par Windows lui-même, pas par la personne.
const PRESET: [&str; 7] = ["microsoft store", "copilot", "microsoft copilot", "microsoft 365 copilot", "microsoft edge", "outlook", "dev home"];
/// Raccourcis posés à côté d'une app : aide, réglages, pilotes…
const SIDE: [&str; 27] = ["support", "manual", "manuel", "setup", "installer", "install", "configuration", "config", "help", "aide", "notes", "readme", "documentation", "website", "site", "sdk", "server", "redistributable", "crash", "safe", "reset", "update", "updater", "license", "repair", "benchmark", "editor"];
const MAX: usize = 9;
const MAX_LOOSE: usize = 6;
/// Jeux, avant leurs lanceurs.
const GAMES: usize = 8;

/// « Bloc-notes » → « bloc notes ».
pub fn plain(s: &str) -> String { fold(s).split(|c: char| !c.is_alphanumeric() && c != '+').filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ") }
/// Place dans la liste : nom exact, ou suivi d'une version (« Blender 4.2 », « Adobe Photoshop 2026 »).
fn rank(name: &str, l: &[&str]) -> Option<usize> {
    l.iter().position(|w| name == *w).or_else(|| l.iter().position(|w| name.strip_prefix(w).and_then(|r| r.strip_prefix(' ')).is_some_and(|r| r.split(' ').all(|x| x.chars().next().is_some_and(|c| c.is_ascii_digit()) || matches!(x, "x64" | "64" | "bit" | "bits" | "beta" | "pro" | "studio" | "classic" | "dc" | "personal" | "community" | "launcher")))))
}
fn pin(f: &Found) -> Pin { Pin::App(PinApp { path: f.path.clone(), name: f.name.clone() }) }

/// `bar` : apps que la personne a épinglées dans la barre de Windows. `web` : son navigateur par défaut, en clair.
pub fn arrange(apps: &[Found], bar: &[Found], web: &str) -> Vec<Pin> {
    let mut used: Vec<String> = vec![];
    let mut names: Vec<String> = vec![];
    let mut take = |f: &Found| { let n = plain(&f.name); if used.contains(&f.key) || names.contains(&n) { return false; } used.push(f.key.clone()); names.push(n); true };
    let (mut loose, mut folders) = (vec![], vec![]);
    // un seul navigateur : celui par défaut
    let mut webs: Vec<(usize, &Found)> = apps.iter().filter_map(|f| Some((rank(&plain(&f.name), &BROWSERS)?, f))).collect();
    webs.sort_by_key(|x| x.0);
    let web = webs.iter().find(|x| !web.is_empty() && plain(&x.1.name).contains(web)).or(webs.first()).map(|x| x.1).filter(|f| take(f));
    let files = apps.iter().find(|f| f.key.ends_with("\\explorer.exe")).filter(|f| take(f));
    for g in &GROUPS {
        let mut l: Vec<((bool, usize), &Found)> = apps.iter().filter_map(|f| {
            let n = plain(&f.name);
            // les jeux passent devant leurs lanceurs
            if f.game { return (g.id == "jeux" && !n.split(' ').any(|w| SIDE.contains(&w))).then(|| (rank(&n, g.words).map_or((false, 0), |r| (true, r)), f)); }
            Some(((true, rank(&n, g.words)?), f))
        }).collect();
        l.sort_by_key(|x| x.0);
        // un jeu trouvé deux fois (bureau et Démarrer) ne compte qu'une fois
        let mut seen = std::collections::HashSet::new();
        l.retain(|x| seen.insert(plain(&x.1.name)));
        let mut n = 0;
        l.retain(|x| { n += !x.0.0 as usize; x.0.0 || n <= GAMES });
        let basic = l.iter().all(|x| rank(&plain(&x.1.name), g.basic).is_some());
        // rien d'autre que le lecteur de Windows : le navigateur reste seul, à portée de clic
        if g.id == "medias" && basic { loose.extend(web.map(pin)); continue; }
        // seules des apps fournies avec Windows : un dossier si elles sont plusieurs, sinon rien
        if l.len() < 2 && basic { continue; }
        let mut l: Vec<Pin> = l.into_iter().map(|x| x.1).filter(|f| take(f)).take(if g.id == "jeux" { MAX + 3 } else { MAX }).map(pin).collect();
        if g.id == "medias" { if let Some(w) = web { l.insert(0, pin(w)); } }
        if l.len() > 1 { folders.push(Pin::Folder(Folder { id: format!("auto-{}", g.id), name: g.name.into(), color: g.color.into(), apps: l })); } else { folders.extend(l); }
    }
    loose.extend(files.map(pin));
    // ce que la personne avait elle-même mis à portée de clic, et qui n'est dans aucun dossier
    loose.extend(bar.iter().filter(|f| !PRESET.contains(&plain(&f.name).as_str()) && take(f)).take(MAX_LOOSE).map(pin));
    let mut chats: Vec<(usize, &Found)> = apps.iter().filter_map(|f| Some((rank(&plain(&f.name), &CHATS)?, f))).collect();
    chats.sort_by_key(|x| x.0);
    let chats: Vec<Pin> = chats.into_iter().map(|x| x.1).filter(|f| take(f)).take(MAX).map(pin).collect();
    if chats.len() > 2 { folders.push(Pin::Folder(Folder { id: "auto-reseaux".into(), name: "Réseaux".into(), color: "#1fb5a3".into(), apps: chats })); } else { loose.extend(chats); }
    loose.extend(folders);
    loose
}
/// Les barres conseillées, toutes tuiles comprises. Un seul écran : tout est sur la même.
const ONE: &str = "start apps | monitor ai media todos transit foot twitch series timer time discord obs deck clip | lueur notes system sound clock";
const MAIN: &str = "start apps | media todos transit foot twitch series discord obs deck | lueur notes sound system clock";
const OTHER: &str = "start apps | monitor ai transit twitch series timer time discord obs deck clip | sound system clock";
const BOTH: &str = "start apps | monitor ai media todos transit twitch series timer time discord obs deck clip | lueur notes system sound clock";
/// Proposées à l'accueil : tout le monde n'en veut pas.
pub const ASKED: [&str; 7] = ["obs", "ai", "transit", "foot", "twitch", "series", "lueur"];
/// « Tu fais quoi sur ton PC ? » : chaque réponse montre ou retire ces tuiles.
pub fn group(id: &str) -> &[&str] { match id { "jeux" => &["monitor"], "travail" => &["todos", "notes", "timer", "clip"], "ai" => &["ai"], "foot" => &["foot"], "transit" => &["transit"], "twitch" => &["twitch"], "series" => &["series"], "obs" => &["obs"], "lueur" => &["lueur"], _ => &[] } }
/// `keep` : tuiles de `ASKED` déjà choisies.
pub fn tiles(c: &mut Config, has: Has, keep: &[&str]) {
    let list = |s: &str| s.split(' ').filter(|t| if *t == "discord" { has.discord } else { !ASKED.contains(t) || keep.contains(t) }).map(String::from).collect::<Vec<_>>();
    let on = |l: &[&str]| l.iter().map(|x| x.to_string()).collect::<Vec<_>>();
    let (relay, several) = (place_key(RELAY), has.screens > 1);
    let all = on(&["cpu", "ram", "gpu", "C:"]);
    c.tiles = list(if several { MAIN } else { ONE });
    c.second = list(OTHER);
    c.bars = [(relay.clone(), list(BOTH))].into();
    c.small = Some([(String::new(), on(if several { &["ai", "todos"] } else { &["time", "timer"] })), ("*".into(), on(&["todos"])), (relay.clone(), on(&["time", "timer"]))].into());
    c.gauges = Some([(String::new(), if several { on(&["cpu", "ram"]) } else { all.clone() }), ("*".into(), all.clone()), (relay, all)].into());
    (c.large, c.bar_decks, c.relay, c.seconds) = (None, None, Some(true), true);
}
/// Ajoute ou retire une tuile sur toutes les barres, à sa place conseillée.
pub fn want(c: &mut Config, id: &str, on: bool, several: bool) {
    let main = if several { MAIN } else { ONE };
    let relay = c.bars.get_mut(&place_key(RELAY));
    for (l, order) in [(&mut c.tiles, main), (&mut c.second, OTHER)].into_iter().chain(relay.map(|l| (l, BOTH))) {
        l.retain(|t| t != id);
        let order: Vec<&str> = order.split(' ').collect();
        let Some(at) = order.iter().position(|t| *t == id).filter(|_| on) else { continue };
        // juste après la tuile présente la plus proche, dans le même bloc
        let cuts = |n: usize| order[..=n].iter().filter(|t| **t == CUT).count();
        let after = (0..at).rev().find_map(|j| if order[j] == CUT { l.iter().enumerate().filter(|x| x.1 == CUT).nth(cuts(j) - 1).map(|x| x.0) } else { l.iter().position(|t| t == order[j]) });
        l.insert(after.map_or(0, |i| i + 1), id.into());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn f(name: &str) -> Found { Found { name: name.into(), path: format!("C:\\{name}.exe"), key: format!("c:\\{}.exe", name.to_lowercase()), game: false } }
    fn show(l: &[Pin]) -> Vec<String> { l.iter().map(|p| match p { Pin::App(a) => a.name.clone(), Pin::Folder(f) => format!("{} : {}", f.name, show(&f.apps).join(", ")) }).collect() }
    fn files() -> Found { Found { name: "Explorateur de fichiers".into(), path: "C:\\Windows\\explorer.exe".into(), key: "c:\\windows\\explorer.exe".into(), game: false } }
    #[test]
    fn pc_de_joueur() {
        let game = |n: &str| Found { game: true, ..f(n) };
        let apps = [f("Microsoft Edge"), f("Google Chrome"), files(), f("Steam"), game("Among Us"), game("Rocket League"), game("Rocket League Support"), f("Spotify"), f("VLC media player"), f("Discord"), f("WhatsApp"), f("Blender 4.2"), f("Bloc-notes"), f("Word"), f("Calculatrice"), f("Paramètres"), f("Wordle Helper"), f("Terminal")];
        let bar = [f("Microsoft Edge"), f("Disquaire"), f("Discord"), f("Microsoft Store")];
        assert_eq!(show(&arrange(&apps, &bar, "chrome")), ["Explorateur de fichiers", "Disquaire", "Discord", "WhatsApp", "Médias : Google Chrome, Spotify, VLC media player", "Utilitaires : Calculatrice, Paramètres, Bloc-notes", "Word", "Blender 4.2", "Jeux : Among Us, Rocket League, Steam"]);
    }
    #[test]
    fn reseaux() {
        let apps = [f("TikTok"), f("Instagram"), f("WhatsApp"), f("Discord"), files()];
        assert_eq!(show(&arrange(&apps, &[f("Discord")], "")), ["Explorateur de fichiers", "Discord", "Réseaux : WhatsApp, Instagram, TikTok"]);
        assert_eq!(show(&arrange(&apps, &[], "")), ["Explorateur de fichiers", "Réseaux : Discord, WhatsApp, Instagram, TikTok"]);
    }
    #[test]
    fn pc_neuf() {
        let apps = [f("Microsoft Edge"), files(), f("Bloc-notes"), f("Paint"), f("Calculatrice"), f("Outil Capture d’écran"), f("Lecteur multimédia")];
        assert_eq!(show(&arrange(&apps, &[], "edge")), ["Microsoft Edge", "Explorateur de fichiers", "Utilitaires : Calculatrice, Outil Capture d’écran, Bloc-notes"]);
        assert!(arrange(&[], &[], "").is_empty());
    }
    #[test]
    fn listes_propres() {
        for g in &GROUPS { for w in g.words.iter().chain(g.basic) { assert_eq!(&plain(w), w); } assert!(g.basic.iter().all(|b| g.words.contains(b)), "{}", g.id); }
        for w in BROWSERS.iter().chain(&CHATS).chain(&PRESET).chain(&SIDE) { assert_eq!(&plain(w), w); }
    }
    #[test]
    fn tuiles() {
        let mut c = Config::default();
        let two = Has { discord: true, screens: 2, ..Default::default() };
        tiles(&mut c, two, &[]);
        assert_eq!((c.tiles.join(" ").as_str(), c.tiles_at((-1920, 0)).join(" ").as_str()), ("start apps | media todos discord deck | notes sound system clock", "start apps | monitor timer time discord deck clip | sound system clock"));
        // fenêtre agrandie : l'autre écran garde sa barre ; ses réglages ne sont pas ceux du principal
        assert_eq!((c.shown_at((-1920, 0), true), c.small_at((-1920, 0)), c.gauges_at((-1920, 0)).len()), (&c.second, &["todos".to_string()][..], 4));
        for id in ASKED { want(&mut c, id, true, true); }
        let same = |c: &Config| (c.tiles.join(" "), c.second.join(" "), c.relay_tiles((-1920, 0)).join(" "));
        assert_eq!(same(&c), (MAIN.into(), OTHER.into(), BOTH.into()));
        want(&mut c, "foot", false, true);
        assert!(!c.uses("foot") && c.uses("ai"));
        // « cours ou travail » retiré puis remis : chaque tuile retrouve sa place, et le principal ne reçoit pas celles de l'autre écran
        let was = same(&c);
        for on in [false, true] { for id in group("travail") { want(&mut c, id, on, true); } }
        assert_eq!(same(&c), was);
        tiles(&mut c, Has { screens: 1, ..Default::default() }, &["ai"]);
        assert_eq!(c.tiles.join(" "), "start apps | monitor ai media todos timer time deck clip | notes system sound clock");
        c.follow_main((-1920, 0));
        assert_eq!(c.tiles_at((-1920, 0)), &c.tiles);
    }
    #[test]
    fn tailles_claude() {
        let mut c = Config::default();
        tiles(&mut c, Has { discord: true, screens: 2, ..Default::default() }, &ASKED);
        assert_eq!([c.size_at((0, 0), "ai"), c.size_at((-1920, 0), "ai"), c.size_at(RELAY, "ai")], [0, 1, 1]);
        c.set_size((0, 0), "ai", 2);
        assert_eq!([c.size_at((0, 0), "ai"), c.size_at((-1920, 0), "ai"), c.size_at(RELAY, "ai")], [2, 1, 1]);
        c.set_size(RELAY, "ai", 2);
        c.set_size((0, 0), "ai", 1);
        assert_eq!([c.size_at((0, 0), "ai"), c.size_at(RELAY, "ai")], [1, 2]);
        assert_eq!(c.small_at((0, 0)), ["todos"]);
    }
}
