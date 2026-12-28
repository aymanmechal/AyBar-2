//! Barre toute prête : range les apps du PC par thème et choisit les tuiles de chaque écran.
use super::config::{Config, Folder, Pin, PinApp, OPTIONAL, TILES};
use super::search::fold;

/// App trouvée sur le PC. `game` : reconnue comme un jeu par son dossier, son lanceur ou Windows.
#[derive(Clone, Debug)]
pub struct Found { pub name: String, pub path: String, pub key: String, pub game: bool }
/// Ce que le PC a, pour choisir les tuiles.
#[derive(Clone, Copy, Debug, Default)]
pub struct Has { pub claude: bool, pub lueur: bool }

struct Group { id: &'static str, name: &'static str, color: &'static str, /// Du plus utile au moins utile.
    words: &'static [&'static str], /// Fournies avec Windows : pas de place à elles seules dans la barre.
    basic: &'static [&'static str] }
const GROUPS: [Group; 7] = [
    Group { id: "jeux", name: "Jeux", color: "#9b5de5", words: &["steam", "epic games launcher", "riot client", "valorant", "league of legends", "minecraft", "minecraft launcher", "roblox player", "roblox", "fortnite", "battle net", "ea", "ea app", "ubisoft connect", "gog galaxy", "rockstar games launcher", "xbox", "ps remote play", "geforce now", "curseforge", "playnite", "prism launcher", "genshin impact", "hoyoplay", "overwatch", "world of warcraft", "dofus", "faceit"], basic: &["xbox"] },
    Group { id: "musique", name: "Musique et vidéo", color: "#36b25b", words: &["spotify", "deezer", "apple music", "youtube music", "tidal", "amazon music", "soundcloud", "qobuz", "itunes", "vlc media player", "vlc", "netflix", "disney", "prime video", "amazon prime video", "crunchyroll", "twitch", "plex", "emby", "jellyfin", "kodi", "stremio", "apple tv", "mpc hc", "mpc be", "potplayer", "lecteur multimedia", "media player", "films et tv", "movies tv"], basic: &["lecteur multimedia", "media player", "films et tv", "movies tv"] },
    Group { id: "discussions", name: "Discussions", color: "#3478f6", words: &["discord", "whatsapp", "messenger", "telegram", "telegram desktop", "signal", "snapchat", "instagram", "microsoft teams", "slack", "zoom", "zoom workplace", "skype", "teamspeak", "teamspeak 3 client", "viber", "thunderbird", "mozilla thunderbird", "outlook"], basic: &["microsoft teams", "outlook", "skype"] },
    Group { id: "documents", name: "Documents", color: "#f2a93a", words: &["word", "excel", "powerpoint", "microsoft word", "microsoft excel", "microsoft powerpoint", "notion", "obsidian", "onenote", "libreoffice writer", "libreoffice calc", "libreoffice impress", "libreoffice", "wps office", "adobe acrobat", "acrobat reader", "foxit pdf reader", "google drive", "dropbox", "evernote", "anki", "onedrive", "bloc notes", "notepad", "pense betes", "sticky notes"], basic: &["onenote", "onedrive", "bloc notes", "notepad", "pense betes", "sticky notes"] },
    Group { id: "creation", name: "Création", color: "#e2335f", words: &["adobe photoshop", "photoshop", "adobe illustrator", "adobe premiere pro", "adobe after effects", "adobe lightroom", "adobe lightroom classic", "adobe indesign", "davinci resolve", "capcut", "canva", "figma", "blender", "gimp", "krita", "inkscape", "affinity", "clip studio paint", "obs studio", "audacity", "fl studio", "ableton live", "reaper", "paint net", "cinema 4d", "sketchup", "vegas pro", "paint", "microsoft clipchamp", "clipchamp"], basic: &["paint", "microsoft clipchamp", "clipchamp"] },
    Group { id: "code", name: "Code", color: "#1fb5a3", words: &["visual studio code", "cursor", "visual studio", "intellij idea", "pycharm", "webstorm", "rider", "android studio", "sublime text", "notepad++", "github desktop", "docker desktop", "postman", "git bash", "unity hub", "unity", "unreal engine", "godot", "filezilla", "putty", "winscp", "windows terminal", "terminal"], basic: &["windows terminal", "terminal"] },
    Group { id: "outils", name: "Outils", color: "#8e8a86", words: &["calculatrice", "calculator", "outil capture d ecran", "outil capture", "snipping tool", "photos", "parametres", "settings", "appareil photo", "camera", "everything", "7 zip file manager", "winrar", "nvidia app", "nvidia geforce experience", "amd software", "msi afterburner", "logitech g hub", "razer synapse", "corsair icue", "steelseries gg", "bitwarden", "keepass", "qbittorrent", "teamviewer", "anydesk", "magnetophone", "enregistreur vocal"], basic: &["calculatrice", "calculator", "outil capture d ecran", "outil capture", "snipping tool", "photos", "parametres", "settings", "appareil photo", "camera", "everything", "7 zip file manager", "winrar", "nvidia app", "nvidia geforce experience", "amd software", "msi afterburner", "logitech g hub", "razer synapse", "corsair icue", "steelseries gg", "bitwarden", "keepass", "qbittorrent", "teamviewer", "anydesk", "magnetophone", "enregistreur vocal"] },
];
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
fn plain(s: &str) -> String { fold(s).split(|c: char| !c.is_alphanumeric() && c != '+').filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ") }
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
    let mut o = vec![];
    // le navigateur et les fichiers d'abord
    let mut webs: Vec<(usize, &Found)> = apps.iter().filter_map(|f| Some((rank(&plain(&f.name), &BROWSERS)?, f))).collect();
    webs.sort_by_key(|x| x.0);
    if let Some((_, f)) = webs.iter().find(|x| !web.is_empty() && plain(&x.1.name).contains(web)).or(webs.first()) { if take(f) { o.push(pin(f)); } }
    if let Some(f) = apps.iter().find(|f| f.key.ends_with("\\explorer.exe")) { if take(f) { o.push(pin(f)); } }
    // puis ce que la personne avait elle-même mis à portée de clic
    let mine = bar.iter().filter(|f| !PRESET.contains(&plain(&f.name).as_str()) && take(f)).take(MAX_LOOSE).map(pin).collect::<Vec<_>>();
    o.extend(mine);
    let mut folder = |id: &str, name: &str, color: &str, l: Vec<&Found>| {
        let l: Vec<Pin> = l.into_iter().filter(|f| take(f)).take(if id == "jeux" { MAX + 3 } else { MAX }).map(pin).collect();
        if l.len() > 1 { o.push(Pin::Folder(Folder { id: format!("auto-{id}"), name: name.into(), color: color.into(), apps: l })); } else { o.extend(l); }
    };
    if webs.len() > 3 { folder("web", "Navigateurs", "#2bc4d9", webs.iter().map(|x| x.1).collect()); }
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
        // seules des apps fournies avec Windows : un dossier si elles sont plusieurs, sinon rien
        if l.len() < 2 && l.iter().all(|x| rank(&plain(&x.1.name), g.basic).is_some()) { continue; }
        folder(g.id, g.name, g.color, l.into_iter().map(|x| x.1).collect());
    }
    o
}
/// Écran principal : tout ce qui sert à tous. Autres écrans : ce qu'on y jette un œil, sans répéter le reste.
pub fn tiles(c: &mut Config, has: Has) {
    let skip = |t: &str| match t { "notes" => false, "ai" => !has.claude, "lueur" => !has.lueur, t => OPTIONAL.contains(&t) };
    c.tiles = TILES.iter().map(|t| t.0).filter(|t| !skip(t)).map(String::from).collect();
    c.second = ["start", "apps", "media", "monitor", "sound", "clock"].map(String::from).to_vec();
    c.bars.clear();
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
        assert_eq!(show(&arrange(&apps, &bar, "chrome")), ["Google Chrome", "Explorateur de fichiers", "Disquaire", "Discord", "Jeux : Among Us, Rocket League, Steam", "Musique et vidéo : Spotify, VLC media player", "WhatsApp", "Documents : Word, Bloc-notes", "Blender 4.2", "Outils : Calculatrice, Paramètres"]);
    }
    #[test]
    fn pc_neuf() {
        let apps = [f("Microsoft Edge"), files(), f("Bloc-notes"), f("Paint"), f("Calculatrice"), f("Outil Capture d’écran"), f("Lecteur multimédia")];
        assert_eq!(show(&arrange(&apps, &[], "edge")), ["Microsoft Edge", "Explorateur de fichiers", "Outils : Calculatrice, Outil Capture d’écran"]);
        assert!(arrange(&[], &[], "").is_empty());
    }
    #[test]
    fn listes_propres() {
        for g in &GROUPS { for w in g.words.iter().chain(g.basic) { assert_eq!(&plain(w), w); } assert!(g.basic.iter().all(|b| g.words.contains(b)), "{}", g.id); }
        for w in BROWSERS.iter().chain(&PRESET).chain(&SIDE) { assert_eq!(&plain(w), w); }
    }
    #[test]
    fn tuiles() {
        let mut c = Config::default();
        tiles(&mut c, Has::default());
        assert!(c.tiles.contains(&"notes".into()) && !c.tiles.contains(&"ai".into()) && !c.tiles.contains(&"foot".into()));
        assert_eq!((c.tiles_at((0, 0)).len(), c.tiles_at((-1920, 0)).len()), (c.tiles.len(), 6));
        assert_eq!((c.shown_at((-1920, 0), false).len(), c.shown_at((-1920, 0), true)), (6, &c.tiles));
        c.follow_main((-1920, 0));
        assert_eq!(c.tiles_at((-1920, 0)), &c.tiles);
    }
}
