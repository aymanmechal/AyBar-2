//! Captures sans fenêtre : `aybar --captures <dossier>` dessine la barre et chaque panneau, avec des données d'exemple, en PNG.
use crate::app::*;
use crate::core::{config::*, time::*};
use crate::{bar, panels, ui::*};
use std::path::Path;
use windows::core::*;
use windows::Win32::Graphics::Imaging::*;
use windows::Win32::System::Com::*;

pub fn png(path: &Path, w: u32, h: u32, bgra: &[u8]) -> Result<()> {
    unsafe {
        let f: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let s = f.CreateStream()?;
        s.InitializeFromFilename(&HSTRING::from(path), 0x40000000)?;
        let e = f.CreateEncoder(&GUID_ContainerFormatPng, std::ptr::null())?;
        e.Initialize(&s, WICBitmapEncoderNoCache)?;
        let mut fr = None;
        e.CreateNewFrame(&mut fr, std::ptr::null_mut())?;
        let fr = fr.unwrap();
        fr.Initialize(None)?;
        fr.SetSize(w, h)?;
        let mut pf = GUID_WICPixelFormat32bppBGRA;
        fr.SetPixelFormat(&mut pf)?;
        fr.WritePixels(h, w * 4, bgra)?;
        fr.Commit()?;
        e.Commit()
    }
}
/// Pose l'image (prémultipliée) sur un faux fond d'écran.
fn over(px: &[u8], w: usize, dark: bool) -> Vec<u8> {
    let mut o = px.to_vec();
    if site() {
        for p in o.chunks_exact_mut(4) { let a = p[3].max(1) as u32; for c in &mut p[..3] { *c = (*c as u32 * 255 / a).min(255) as u8; } }
        return o;
    }
    for (i, p) in o.chunks_exact_mut(4).enumerate() {
        let (x, y) = ((i % w) as f32, (i / w) as f32);
        let k = ((x * 0.004 + y * 0.003).sin() * 0.5 + 0.5) * 40.;
        let bg = if dark { [70. + k, 48. + k * 0.6, 40. + k * 0.3] } else { [196. - k * 0.5, 170. + k * 0.4, 140. + k] };
        let a = p[3] as f32 / 255.;
        for c in 0..3 { p[c] = (p[c] as f32 + bg[c] * (1. - a)).min(255.) as u8; }
        p[3] = 255;
    }
    o
}
/// `--site` : fond transparent et échelle 2, pour le site.
fn site() -> bool { std::env::args().any(|a| a == "--site") }
pub fn demo(real: bool) -> App {
    let mut a = App::new(Config::default());
    let app = |n: &str, p: &str| Pin::App(PinApp { name: n.into(), path: p.into() });
    let fo = |id: &str, n: &str, c: &str, apps: Vec<Pin>| Pin::Folder(Folder { id: id.into(), name: n.into(), color: c.into(), apps });
    a.cfg.pins = if real { load().pins } else { vec![] };
    if a.cfg.pins.is_empty() {
        a.cfg.pins = vec![fo("m", "MEDIAS", "#36b25b", vec![app("Chrome", "x:chrome"), app("Spotify", "x:spotify"), app("Emby", "x:emby")]), fo("u", "UTILITAIRES", "#f7d348", vec![app("Explorateur", "C:\\Windows\\explorer.exe"), app("Bloc-notes", "C:\\Windows\\System32\\notepad.exe"), app("Terminal", "C:\\Windows\\System32\\cmd.exe"), app("Regedit", "C:\\Windows\\regedit.exe")]),
            fo("j", "JEUX", "#9b5de5", vec![app("Steam", "x:steam"), app("LoL", "x:lol")]), app("Explorateur", "C:\\Windows\\explorer.exe"), app("Bloc-notes", "C:\\Windows\\System32\\notepad.exe"), app("Discord", "x:discord"), app("Code", "x:code")];
    }
    a.slots = a.cfg.pins.iter().map(|p| match p { Pin::App(x) => Slot::App { key: crate::sys::apps::key_of(&x.path), path: x.path.clone(), name: x.name.clone(), pinned: true }, Pin::Folder(f) => Slot::Folder(f.clone()) }).collect();
    let keys: Vec<String> = a.slots.iter().filter_map(|s| if let Slot::App { key, .. } = s { Some(key.clone()) } else { None }).collect();
    for (i, k) in keys.iter().enumerate().take(3) { for j in 0..=i { a.wins.push(Win { hwnd: (i * 10 + j + 1) as isize, key: k.clone(), title: format!("Fenêtre {j}"), ..Default::default() }); } }
    for (i, k) in a.slots.iter().find_map(|s| if let Slot::Folder(f) = s { Some(App::keys_in(f)) } else { None }).unwrap_or_default().into_iter().enumerate().take(2) { for j in 0..=i { a.wins.push(Win { hwnd: (90 + i * 10 + j) as isize, key: k.clone(), title: format!("Fenêtre {j}"), ..Default::default() }); } }
    a.active = 1;
    a.now = Now { day: Day { y: 2026, m: 12, d: 28 }, min: 14 * 60 + 32, sec: 10 };
    (a.month, a.day) = (a.now.day, a.now.day);
    a.audio = Audio { vol: 0.62, name: "Casque (Arctis 7)".into(), mic: 0.8, mic_name: "Micro (Blue Yeti)".into(), outs: vec![("a".into(), "Casque (Arctis 7)".into(), true), ("b".into(), "Écran (Radeon)".into(), false)], mics: vec![("c".into(), "Micro (Blue Yeti)".into(), true)], mix: vec![Mix { name: "Spotify".into(), vol: 0.5, ..Default::default() }, Mix { name: "Chrome".into(), vol: 1., mute: true, ..Default::default() }], ..Default::default() };
    a.net = Net { on: true, web: true, gate: false, wifi: true, bars: 4, name: "Maison".into(), down: 2.4e6, up: 1e5 };
    let hist = |o: f32| (0..60).map(|i| (0.35 + o + 0.2 * (i as f32 * 0.35 + o * 9.).sin() + 0.08 * (i as f32 * 1.3).cos()).clamp(0., 1.)).collect::<Vec<_>>();
    a.stats = Stats { cpu: 0.27, ram: 0.58, ram_used: 18.6e9, ram_total: 32e9, cpu_hist: hist(-0.05), ram_hist: hist(0.15), disks: vec![("C:".into(), 199e9, 931e9), ("D:".into(), 61e9, 1000e9)], procs: [("Chrome", 2.4e9, 0.08), ("Discord", 7.8e8, 0.02), ("Spotify", 4.1e8, 0.01), ("Explorateur", 2.2e8, 0.)].iter().map(|p| Proc { name: p.0.into(), ram: p.1, cpu: p.2, pid: 1, path: String::new() }).collect(), gpu: None };
    a.stats.gpu = Some(crate::sys::devices::Gpu { name: "Radeon RX 590".into(), load: 0.34, used: 2.1e9, total: 8.6e9 });
    a.screens = vec![Screen { mon: 1, at: (0, 0), main: true, size: (1920, 1080), light: Some(0.6), veil: 0 }, Screen { mon: 2, at: (-1920, 0), main: false, size: (1920, 1080), light: Some(0.45), veil: 1 }];
    a.lang = ("Français".into(), 2);
    a.use_day = a.now.day;
    for (back, app, from, to) in [(0, "chrome", 9, 12), (0, "spotify", 12, 14), (0, "discord", 13, 15), (1, "chrome", 10, 17), (2, "discord", 18, 21), (3, "chrome", 9, 14), (5, "steam", 14, 22)] { for h in from..to { a.usage.add(a.now.day.add(-back), h * 60, 4, &format!("x:\\{app}.exe"), 1500 + h * 37); } }
    a.cfg.day_end = 4;
    a.timer = Default::default();
    a.cfg.playlists = ["Conduite", "Révisions"].map(|n| crate::core::config::Playlist { name: n.into(), uri: String::new() }).to_vec();
    a.speeds = [(138e6, 187.9e6, 71.), (230e6, 230.8e6, 50.), (938e6, 612e6, 9.)].iter().enumerate().map(|(i, x)| crate::sys::speed::Test { down: x.0, up: x.1, ping: x.2, jitter: 2., at: (a.unix - (2 - i as i64) * 90000) * 1000 }).collect();
    a.cal_edit = None;
    a.alarms = vec![crate::core::alarm::Alarm { dawn: 20, ..crate::core::alarm::Alarm::new(410, crate::core::alarm::Repeat::Week) }, crate::core::alarm::Alarm { on: false, ..crate::core::alarm::Alarm::new(1140, crate::core::alarm::Repeat::Once) }];
    a.media = Some(Media { title: "Nuit blanche".into(), artist: "Les Idoles".into(), app: "Spotify".into(), id: "s".into(), from: vec![("s".into(), "Spotify".into()), ("c".into(), "Chrome".into())], playing: true, pos: 83., dur: 214., prev: true, next: true, seek: true, shuffle: Some(true), repeat: Some(0) });
    let d = a.now.day;
    let td = |id, text: &str, due, min| Todo { id, text: text.into(), due, min, done: false, rung: false, on: None, prio: (id == 2) as u8 + 2 * (id == 3) as u8, every: String::new() };
    a.todos = vec![td(1, "Rendre le livre à la bibliothèque", Some(d.add(-1)), None), td(2, "Dentiste", Some(d.add(1)), Some(900)), td(3, "Appeler mamie", Some(d), Some(1080)), td(4, "Trier les photos", None, None)];
    {
        use crate::core::weather::{Hour, Sky};
        let sky = |i: i64, min, max, code, rain, mm| Sky { day: d.add(i), min, max, code, rain, mm, wind: 18. + i as f32 * 4., gust: 34. + i as f32 * 7., uv: 1.2, rise: "08:22".into(), set: "17:02".into() };
        let hours = (15..168).map(|n: u32| { let h = n % 24; Hour { day: d.add(n as i64 / 24), h, temp: 4. + 4. * ((h as f32 - 9.) / 24. * std::f32::consts::TAU).sin() - n as f32 / 60., code: match n { 17..=19 => 61, 40..=50 => 73, _ => [2, 3, 3, 1][n as usize / 2 % 4] }, light: (8..17).contains(&h), rain: match n { 17..=19 => 70, 40..=50 => 55, _ => n * 7 % 23 } } }).collect();
        a.weather = Some(Weather { temp: 7., feels: 4., code: 2, day: true, near: vec![0., 0., 0.3], first: 8, hours, days: vec![sky(0, 1., 8., 61, 70, 2.4), sky(1, -1., 5., 73, 55, 4.), sky(2, -4., 3., 3, 15, 0.), sky(3, -2., 6., 1, 0, 0.), sky(4, 2., 9., 2, 5, 0.), sky(5, 4., 11., 80, 80, 12.), sky(6, 3., 8., 3, 20, 0.3)] });
    }
    a.cfg.city = Some(City { name: "Lyon".into(), lat: 45.7, lon: 4.8 });
    let lim = |l: &str, u, rs, sp| Limit { label: l.into(), used: u, reset: rs, span: sp, idle: false };
    a.accounts = vec![Account { dir: "a".into(), name: "Perso".into(), plan: "Max 5x".into(), limits: vec![lim("Session", 0.42, 7800, 18000), lim("Semaine", 0.71, 190000, 604800)], error: String::new() }, Account { dir: "b".into(), name: "Compte 2".into(), plan: "Pro".into(), limits: vec![lim("Session", 0.08, 15000, 18000), lim("Semaine", 0.93, 86400 * 3, 604800)], error: String::new() }];
    a.clips = Some(vec![Clip::Text("https://github.com/aymanmechal/AyBar".into()), Clip::Text("On se retrouve à 20 h devant le cinéma, je prends les places et tu ramènes à manger pour tout le monde ?".into()), Clip::Text("#FF6B45".into())]);
    a.index = ["Audacity", "Bloc-notes", "Calculatrice", "Discord", "Everything", "Explorateur de fichiers", "Figma", "Google Chrome", "OBS Studio", "Paint", "Paramètres", "Spotify", "Steam", "Terminal", "Visual Studio Code"].iter().map(|n| (n.to_string(), format!("x:{n}"))).collect();
    a.tray = (0..6).map(|i| { let c = FOLDERS[i * 3].0.to_le_bytes(); (format!("t{i}"), format!("App {i}"), Img::new(1, 1, vec![c[0], c[1], c[2], 255])) }).collect();
    use crate::core::{deck, foot::*};
    use crate::sys::lueur::{Device, Lueur};
    a.unix = crate::sys::ai::unix();
    let team = Team { id: "83".into(), name: "Barcelona".into(), abbr: "BAR".into(), logo: "https://a.espncdn.com/i/teamlogos/soccer/500/83.png".into(), remind: 15, ..Default::default() };
    let m = |opp: &str, ab: &str, h: i64, state, score| Match { id: opp.into(), comp: "Liga".into(), start: a.unix + h * 3600, timed: true, home: h % 2 == 0, opp: opp.into(), opp_abbr: ab.into(), state, clock: "63'".into(), score, ..Default::default() };
    a.foot = vec![Follow { next: vec![m("Real Madrid", "RMA", 0, State::Live, Some((2, 1))), m("Getafe", "GET", 71, State::Before, None), m("Séville", "SEV", 190, State::Before, None)], past: vec![m("Betis", "BET", -80, State::Done, Some((3, 0))), m("Inter", "INT", -151, State::Done, Some((0, 1)))],
        table: ["Barcelona", "Real Madrid", "Atlético", "Villarreal", "Betis", "Séville"].iter().enumerate().map(|(i, n)| Rank { id: if i == 0 { "83".into() } else { i.to_string() }, name: n.to_string(), rank: i as i64 + 1, played: 17, points: 43 - 3 * i as i64 }).collect(), team: team.clone() }];
    a.cfg.teams = vec![team];
    a.lueur = Lueur { up: true, installed: true, mode: "ambilight".into(), profile: "equilibre".into(), auto: true, bright: 0.7, color: "ff6b45".into(), linked: true, leds: (0..54).map(|i| u32::from_str_radix(&hsl(i as f32 / 54., 0.9, 0.6).to_hex()[1..], 16).unwrap()).collect(),
        devices: ["Bande écran", "Souris G502", "Clavier", "Mémoire vive", "Ventilateur"].iter().enumerate().map(|(i, n)| Device { key: n.to_string(), name: n.to_string(), on: i != 2 }).collect() };
    let ev = |title: &str, d: u32, min, len, color: &str| crate::core::ical::Event { title: title.into(), day: Day { y: 2026, m: 12, d }, min, len, color: color.into(), href: "x".into(), ..Default::default() };
    a.cal.events = vec![ev("Vacances", 24, None, 5 * 1440, "#34c759"), ev("Dîner chez Léa", 28, Some(1200), 120, "#3478f6"), ev("Nouvel An", 31, None, 1440, "#ff9f0a")];
    a.cal.cals = ["Perso", "Travail", "Famille"].iter().zip(["#3478f6", "#ff9f0a", "#34c759"]).enumerate().map(|(i, (n, k))| crate::sys::cal::Cal { url: n.to_string(), name: n.to_string(), color: k.into(), on: i != 1 }).collect();
    let nt = |t: &str, s: &str, d: u64| crate::sys::notes::Note { path: format!("C:\\{t}.md").into(), title: t.into(), start: s.into(), at: std::time::UNIX_EPOCH + std::time::Duration::from_secs(1798466400 - d * 86400) };
    a.notes = vec![nt("Courses de samedi", "Pain, lait, œufs, café", 0), nt("Choses à faire", "Rappeler le garage avant midi", 1), crate::sys::notes::Note { path: "C:\\x.png".into(), ..nt("Plan du salon", "Dessin", 2) }, nt("Idées de projets", "Une app qui range les photos par lieu", 9)];
    use crate::sys::discord::{Member, State as Voice, Status};
    a.voice = Voice { status: Status::Ready, user: "Ayman".into(), channel: Some(("Général".into(), "Les potes".into())), members: ["Ayman", "Léa", "Karim", "Tom"].iter().enumerate().map(|(i, n)| Member { id: i.to_string(), name: n.to_string(), me: i == 0, talks: i == 1, mute: i == 2, volume: 100. - 30. * (i == 3) as i32 as f32, ..Default::default() }).collect(), ..Default::default() };
    let d = |id: &str, label: &str, icon: &str, color: &str, kind: &str, value: &str| deck::Button { mood: None, id: id.into(), label: label.into(), icon: icon.into(), color: color.into(), steps: vec![deck::Step { kind: kind.into(), value: value.into(), wait: 0 }], wins: vec![] };
    a.cfg.deck = vec![d("a", "Mode Partage", "lib:bolt", "#ffcc00", "app", "C:\\x.vbs"), d("b", "Ménage", "lib:note", "#f2f0ea", "app", "C:\\x.vbs"), d("c", "Clip", "lib:dkRec", "#141414", "app", "C:\\x.vbs"), d("d", "Ranger", "lib:folder", "#30d158", "app", "C:\\x.vbs"), d("e", "Jeu Flash", "lib:dkPad", "#0a84ff", "url", "https://absoluflash.co"), d("f", "Muet", "micro", "#9b5de5", "keys", "Ctrl+Maj+Truc")];
    a.todos.push(Todo { id: 9, text: "Sortir les poubelles".into(), due: Some(a.now.day), min: None, done: true, rung: false, on: Some(a.now.day), prio: 0, every: String::new() });
    let px: Vec<u8> = (0..256 * 256).flat_map(|i| { let (x, y) = ((i % 256) as f32 / 256., (i / 256) as f32 / 256.); let (s, b, t) = (hsl(0.12, 0.9, 0.7), hsl(0.72 + y * 0.12, 0.6, 0.35 + y * 0.2), ((0.24 - (x - 0.5).hypot(y - 0.45)) * 256.).clamp(0., 1.)); let m = |s: f32, b: f32| ((b + (s - b) * t) * 255.) as u8; [m(s.2, b.2), m(s.1, b.1), m(s.0, b.0), 255] }).collect();
    a.tint = crate::sys::wall::dominant(&px);
    a.art = Some(Img::new(256, 256, px));
    a.cfg.tiles = TILES.iter().map(|t| t.0.to_string()).filter(|t| t != "clip").collect();
    a
}
struct Shot<'a> { g: std::rc::Rc<Gfx>, dir: &'a Path, scale: f32 }
impl Shot<'_> {
    fn icons(&self, a: &mut App) { for p in a.want.take() { let i = crate::sys::apps::icon(&p, 64); a.icons.insert(p, i); } }
    fn bar(&self, name: &str, a: &mut App, full: bool, mouse: Option<(f32, f32)>) { let t = a.cfg.tiles.clone(); self.bar_on(name, a, (1920., &t), full, mouse) }
    fn bar_on(&self, name: &str, a: &mut App, (w, tiles): (f32, &[String]), full: bool, mouse: Option<(f32, f32)>) {
        let h = bar::window_h(&a.cfg.size);
        let mut m = Mem::default();
        let mut c = Canvas::new(&self.g, w, h, self.scale).unwrap();
        for i in 0..60 { c.begin(); let mut u = Ui::new(&mut c, a.theme(), &mut m, mouse.filter(|_| i > 1), false, 0.03, a.fx()); bar::draw(&mut u, a, tiles, (0, 0), w, full, false); c.end(); self.icons(a); }
        self.save(name, &c, a.dark());
    }
    fn panel(&self, name: &str, a: &mut App, p: Panel, mouse: Option<(f32, f32)>) {
        let w = panels::width(&p, a);
        let mut m = Mem::default();
        let mut c = Canvas::new(&self.g, w, 760., self.scale).unwrap();
        let mut h = 300.;
        for i in 0..60 { c.begin(); let mut u = Ui::new(&mut c, a.theme(), &mut m, mouse.filter(|_| i > 1), false, 0.03, a.fx()); h = panels::draw(&mut u, a, &p, h); if name.ends_with("-epingle") { panels::pin(&mut u, w, true); } c.end(); self.icons(a); }
        assert!(h <= 760., "{name} : panneau trop haut ({h})");
        let ph = (h * self.scale).ceil() as usize;
        let full = c.pixels();
        let o = over(&full[..c.pw as usize * 4 * ph], c.pw as usize, a.dark());
        png(&self.dir.join(format!("{name}.png")), c.pw as u32, ph as u32, &o).unwrap();
    }
    fn save(&self, name: &str, c: &Canvas, dark: bool) { png(&self.dir.join(format!("{name}.png")), c.pw as u32, c.ph as u32, &over(c.pixels(), c.pw as usize, dark)).unwrap(); }
}
/// `--neuf` : la barre toute prête, avec les apps de ce PC, comme au premier lancement.
fn first(s: &Shot) {
    for mode in ["clair", "sombre"] {
        let mut a = demo(false);
        a.cfg = Config { mode: mode.into(), replace: true, ..Default::default() };
        let (pins, has) = crate::sys::setup::ready();
        a.cfg.pins = pins;
        crate::core::setup::tiles(&mut a.cfg, crate::core::setup::Has { screens: 2, ..has }, &[]);
        (a.wins, a.slots, a.media, a.todos, a.alarms) = (vec![], vec![], None, vec![], vec![]);
        a.rebuild();
        let (main, second, wide) = (a.cfg.tiles.clone(), a.cfg.second.clone(), a.cfg.shown_at((-1920, 0), true).clone());
        for (n, w, t, full) in [("neuf-1", 1920., &main, false), ("neuf-1-large", 1920., &main, true), ("neuf-1-portable", 1366., &main, false), ("neuf-2", 1920., &second, false), ("neuf-2-large", 1920., &wide, true), ("neuf-2-large-petit", 1280., &wide, true)] { s.bar_on(&format!("{mode}-{n}"), &mut a, (w, t), full, None); }
        s.panel(&format!("{mode}-neuf-accueil"), &mut a, Panel::Welcome, None);
        if let Some(Pin::Folder(f)) = a.cfg.pins.iter().find(|p| matches!(p, Pin::Folder(_))).cloned() { s.panel(&format!("{mode}-neuf-dossier"), &mut a, Panel::Folder(f.id), None); }
        a.tab = 1;
        s.panel(&format!("{mode}-neuf-tuiles"), &mut a, Panel::Settings, None);
    }
}
/// Quelques séries à différents moments : en retard, à jour, qui sort bientôt, terminée. Affiches : `captures/avatars`, s'il y en a.
fn series_demo(a: &mut App) {
    use crate::core::series::{Ep, Show};
    let now = a.unix;
    let eps = |id: i64, season: i64, n: i64, first: i64, every: i64| (0..n).map(|i| Ep { id: id * 1000 + i, season, number: i + 1, at: now + first + i * every }).collect::<Vec<_>>();
    let d = 86400;
    let l = [(44933, "Severance", "Apple TV", eps(44933, 3, 10, -23 * d, 7 * d), 1), (1505, "One Piece", "Crunchyroll", eps(1505, 2026, 27, -25 * 7 * d + 3 * d, 7 * d), 25), (61444, "The Bear", "Disney+", eps(61444, 5, 8, -7 * d + 5 * 3600, 7 * d), 1), (48450, "Jujutsu Kaisen", "Crunchyroll", eps(48450, 3, 12, -100 * d, 7 * d), 12), (169, "Breaking Bad", "Netflix", eps(169, 5, 16, -4000 * d, 7 * d), 9)];
    a.cfg.series.clear();
    for (id, name, place, all, seen) in l {
        if let Some((w, h, px)) = std::fs::read(format!("captures/avatars/serie-{id}.png")).ok().and_then(|b| crate::sys::wall::decode(&b, 200)) { a.crests.insert(crate::sys::series::poster(id), Img::new(w, h, px)); }
        let (last, next) = (all.iter().rfind(|e| e.at <= now).cloned(), all.iter().find(|e| e.at > now).cloned());
        a.cfg.series.push(Show { id, name: name.into(), place: place.into(), site: "https://exemple.fr".into(), over: id == 169, seen: all[seen - 1].id, last, next, ..Default::default() });
        a.episodes.insert(id, all);
    }
}
/// `--guide` : les images du guide des amis (`tools/guide.py`), avec les logos posés dans `captures/avatars`.
fn guide(s: &Shot) {
    use crate::core::twitch::Live;
    use crate::sys::twitch::{face, State, Status};
    let mut a = demo(false);
    a.cfg.mode = "clair".into();
    let mut f = crate::sys::foot::Foot::default();
    f.read(&a.cfg.teams);
    a.crests = f.logos.into_iter().filter_map(|(k, v)| v.map(|(w, h, px)| (k, Img::new(w, h, px)))).collect();
    a.foot[0].next[0].score = Some((5, 0));
    for (m, n) in a.voice.members.iter_mut().zip(["Ayman", "Messi", "Iniesta", "Xavi"]) { m.name = n.into(); }
    let l = [("kamet0", "Kameto", "League of Legends", 24_300, 9_100), ("jltomy", "JLTomy", "Grand Theft Auto V", 8_400, 5_400), ("mowraa", "Mowraa", "Just Chatting", 3_100, 1_900)];
    for x in l { if let Some((w, h, px)) = std::fs::read(format!("captures/avatars/{}.png", x.0)).ok().and_then(|b| crate::sys::wall::decode(&b, 96)) { a.crests.insert(face(x.0), Img::new(w, h, px)); } }
    a.twitch = State { status: Status::Ready, read: true, live: l.iter().map(|x| Live { id: x.0.into(), login: x.0.into(), name: x.1.into(), game: x.2.into(), title: String::new(), viewers: x.3, since: a.unix - x.4 }).collect(), ..Default::default() };
    (a.cfg.twitch, a.cfg.twitch_top) = (vec!["mowraa".into()], Some(l.iter().map(|x| x.0.to_string()).collect()));
    s.panel("discord", &mut a, Panel::Discord, None);
    s.panel("twitch", &mut a, Panel::Twitch, None);
    s.panel("foot", &mut a, Panel::Foot, None);
    series_demo(&mut a);
    s.panel("series", &mut a, Panel::Series, None);
    s.bar_on("barre", &mut a, (1920., &["start", "apps", "media", "foot", "twitch", "sound", "clock"].map(String::from)), false, None);
}
pub fn run(dir: &Path, real: bool) -> Result<()> {
    unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); }
    let _ = std::fs::create_dir_all(dir);
    let s = Shot { g: Gfx::new()?, dir, scale: if site() { 2. } else if std::env::args().any(|a| a == "--net") { 1.5 } else { 1. } };
    if std::env::args().any(|a| a == "--neuf") { first(&s); return Ok(()); }
    if std::env::args().any(|a| a == "--guide") { guide(&s); return Ok(()); }
    for mode in ["clair", "sombre"] {
        let mut a = demo(real);
        a.cfg.mode = mode.into();
        if real { let mut f = crate::sys::foot::Foot::default(); f.read(&a.cfg.teams); a.crests = f.logos.into_iter().filter_map(|(k, v)| v.map(|(w, h, px)| (k, Img::new(w, h, px)))).collect(); }
        let id = match &a.cfg.pins[0] { Pin::Folder(f) => f.id.clone(), _ => "u".into() };
        s.bar(&format!("{mode}-barre"), &mut a, false, None);
        a.cfg.small = Some([(String::new(), crate::core::config::SIZED.map(String::from).to_vec())].into());
        s.bar(&format!("{mode}-barre-icones"), &mut a, false, None);
        a.cfg.small = None;
        s.bar_on(&format!("{mode}-barre-blocs"), &mut a, (1920., &["start", "apps", "clock", "|", "media", "sound", "|", "lueur", "monitor", "system"].map(String::from)), true, None);
        a.cfg.bar_decks = Some([(String::new(), vec!["a".to_string(), "d".into(), "e".into()])].into());
        a.drag_on = a.slots.iter().find_map(|s| match s { Slot::App { key, .. } => Some((key.clone(), -9.)), _ => None });
        s.bar_on(&format!("{mode}-barre-raccourcis"), &mut a, (1920., &["start", "apps", "deck", "media", "sound", "clock"].map(String::from)), false, None);
        (a.cfg.bar_decks, a.drag_on) = (None, None);
        a.cfg.gauges = Some([(String::new(), ["cpu", "ram", "gpu", "C:", "D:"].map(String::from).to_vec())].into());
        s.bar_on(&format!("{mode}-barre-ressources"), &mut a, (1920., &["start", "apps", "media", "monitor", "sound", "clock"].map(String::from)), false, None);
        a.cfg.small = Some([(String::new(), vec!["monitor".to_string()])].into());
        s.bar_on(&format!("{mode}-barre-ressources-icone"), &mut a, (1920., &["start", "apps", "media", "monitor", "sound", "clock"].map(String::from)), false, None);
        (a.cfg.gauges, a.cfg.small) = (None, None);
        s.bar_on(&format!("{mode}-barre-claude"), &mut a, (1920., &["start", "apps", "media", "ai", "monitor", "sound", "clock"].map(String::from)), false, None);
        a.cfg.set_size((0, 0), "ai", 2);
        s.bar_on(&format!("{mode}-barre-claude-grand"), &mut a, (1920., &["start", "apps", "ai", "monitor", "sound", "clock"].map(String::from)), false, None);
        a.cfg.ai_solo = true;
        s.bar_on(&format!("{mode}-barre-claude-grand-seul"), &mut a, (1920., &["start", "apps", "ai", "monitor", "sound", "clock"].map(String::from)), false, None);
        (a.cfg.ai_solo, a.cfg.large) = (false, None);
        a.cfg.seconds = true;
        s.bar(&format!("{mode}-barre-large"), &mut a, true, None);
        let pins = a.cfg.pins.len();
        for i in 0..9 { a.slots.push(Slot::App { key: format!("k{i}"), path: String::new(), name: format!("{i}"), pinned: false }); }
        s.bar(&format!("{mode}-barre-pleine"), &mut a, false, None);
        a.slots.truncate(pins);
        s.bar(&format!("{mode}-barre-loupe"), &mut a, false, Some((330., 70.)));
        s.panel(&format!("{mode}-demarrer"), &mut a, Panel::Start, None);
        s.panel(&format!("{mode}-dossier"), &mut a, Panel::Folder(id.clone()), None);
        a.lift = Some(Lift { folder: id.clone(), from: 0, to: 1, want: 1, on: true, start: (50., 100.), at: (128., 112.), ..Default::default() });
        s.panel(&format!("{mode}-dossier-deplace"), &mut a, Panel::Folder(id.clone()), None);
        a.lift = Some(Lift { folder: id.clone(), from: 0, into: Some(2), on: true, start: (50., 100.), at: (218., 108.), ..Default::default() });
        s.panel(&format!("{mode}-dossier-range"), &mut a, Panel::Folder(id.clone()), None);
        a.lift = None;
        (a.hue, a.editing, a.focus) = (Some(id.clone()), true, Some(Field::Name));
        a.rename.set("Jeux");
        s.panel(&format!("{mode}-dossier-modifie"), &mut a, Panel::Folder(id), None);
        (a.hue, a.editing, a.focus) = (None, false, None);
        a.todo_pick = Some(2);
        a.todo.set("!! Loyer demain");
        s.panel(&format!("{mode}-taches-priorite"), &mut a, Panel::Todos, None);
        a.todo_pick = None;
        a.todo.clear();
        for (n, p) in [("musique", Panel::Media), ("minuteur", Panel::Timer), ("taches", Panel::Todos), ("pense-bete-vide", Panel::Postit)] { s.panel(&format!("{mode}-{n}"), &mut a, p, None); }
        for (i, n) in [(1, "chrono"), (2, "focus"), (3, "reveil")] { a.clock_tab = i; s.panel(&format!("{mode}-minuteur-{n}"), &mut a, Panel::Timer, None); }
        (a.clock_tab, a.form.edit) = (3, Some(0));
        s.panel(&format!("{mode}-reveil-modifier"), &mut a, Panel::Timer, None);
        (a.clock_tab, a.form.edit) = (1, None);
        a.timer = Timer { total: 0, left: 83.42, on: false, up: true, focus: 0 };
        a.laps = vec![21.4, 40.05, 62.8];
        s.panel(&format!("{mode}-minuteur-tours"), &mut a, Panel::Timer, None);
        a.clock_tab = 0;
        a.timer = Timer { total: 900, left: 754., on: true, up: false, focus: 0 };
        s.panel(&format!("{mode}-minuteur-compte"), &mut a, Panel::Timer, None);
        a.laps.clear();
        a.clock_tab = 2;
        a.timer = Timer { total: 1500, left: 912., on: true, up: false, focus: 1 };
        a.postit.set("Code du portail : 48B2\nRappeler Karim pour samedi");
        a.vol_until = 1.;
        s.panel(&format!("{mode}-minuteur-lance"), &mut a, Panel::Timer, None);
        s.panel(&format!("{mode}-pense-bete"), &mut a, Panel::Postit, None);
        s.bar(&format!("{mode}-barre-occupee"), &mut a, false, None);
        a.ring = Some("Pâtes".into());
        a.undo = None;
        s.bar(&format!("{mode}-barre-sonne"), &mut a, false, None);
        a.ring = None;
        a.vol_until = -1.;
        a.timer = Default::default();
        a.postit.clear();
        s.panel(&format!("{mode}-agenda"), &mut a, Panel::Agenda, None);
        s.panel(&format!("{mode}-meteo"), &mut a, Panel::Weather, None);
        a.sky = 1;
        s.panel(&format!("{mode}-meteo-demain"), &mut a, Panel::Weather, None);
        a.sky = 0;
        { let was = (a.day, a.month); a.day = crate::sys::shell::local(a.foot[0].next[1].start).0; a.month = a.day; s.panel(&format!("{mode}-agenda-match"), &mut a, Panel::Agenda, None); (a.day, a.month) = was; }
        a.plan.set("Dîner chez Léa 28/12 20h");
        a.cal_edit = a.cal.events.get(1).cloned().map(Box::new);
        a.plan_opt = (2, 60, false);
        a.plan_count = true;
        s.panel(&format!("{mode}-agenda-modifier"), &mut a, Panel::Agenda, None);
        a.plan_count = false;
        a.plan.clear();
        (a.cal_edit, a.plan_opt) = (None, (0, 10, false));
        a.cfg.counts = [("a", "Partiel de droit", 12), ("b", "Vacances", 40)].map(|(k, t, n)| (k.to_string(), (t.to_string(), a.now.day.add(n)))).into();
        s.panel(&format!("{mode}-agenda-jours"), &mut a, Panel::Agenda, None);
        s.bar_on(&format!("{mode}-barre-jours"), &mut a, (900., &["start", "sound", "clock"].map(String::from)), false, None);
        a.cfg.counts.clear();
        s.panel(&format!("{mode}-systeme"), &mut a, Panel::System, None);
        let net = std::mem::replace(&mut a.net, Net { on: true, web: true, name: "Ethernet".into(), down: 2.4e6, ..Default::default() });
        s.panel(&format!("{mode}-systeme-cable"), &mut a, Panel::System, None);
        for (n, wifi, f) in [("box", true, crate::sys::net::Fault::Router), ("operateur", false, crate::sys::net::Fault::Line)] {
            (a.net.web, a.net.wifi, a.fault) = (false, wifi, Some(f));
            s.panel(&format!("{mode}-reseau-{n}"), &mut a, Panel::Net, None);
        }
        (a.net.on, a.fault) = (false, None);
        s.bar_on(&format!("{mode}-barre-coupee"), &mut a, (900., &["start", "sound", "system", "clock"].map(String::from)), false, None);
        a.net = net;
        a.pods = crate::core::pods::decode(&[7, 0x19, 1, 0x14, 0x20, 0x2b, 0x79, 0x45]);
        let name = std::mem::replace(&mut a.audio.name, "AirPods Pro d'Ayman".into());
        s.panel(&format!("{mode}-reseau"), &mut a, Panel::Net, None);
        a.bts = Some(vec![crate::sys::bt::Device { id: "a".into(), name: "AirPods Pro".into(), on: true }, crate::sys::bt::Device { id: "b".into(), name: "Enceinte salon".into(), on: false }]);
        s.panel(&format!("{mode}-bluetooth"), &mut a, Panel::Bluetooth, None);
        a.cells = vec![crate::sys::power::Cell { id: String::new(), name: "Manette Xbox".into(), level: 33, pad: true, steps: true }, crate::sys::power::Cell { id: String::new(), name: "Souris MX".into(), level: 70, pad: false, steps: false }];
        s.panel(&format!("{mode}-bluetooth-batteries"), &mut a, Panel::Bluetooth, None);
        a.cells.clear();
        a.chat = vec![(true, "C'est quoi la différence entre un SSD et un disque dur ?".into()), (false, "Un SSD n'a aucune pièce qui bouge : il est bien plus rapide et silencieux. Un disque dur coûte moins cher pour stocker beaucoup.".into())];
        s.panel(&format!("{mode}-chat"), &mut a, Panel::Chat, None);
        s.panel(&format!("{mode}-son"), &mut a, Panel::Sound, None);
        a.audio.name = name;
        {
            use crate::core::display::{Display, Displays};
            let d = |i: u32, name: &str, link, on, x, hz, best| Display { key: (0, i), name: name.into(), link, on, main: x == 0, at: (x, 0), size: (1920, 1080), hz, best };
            a.displays = Displays { list: vec![d(1, "DELL S2721DGF", "DisplayPort", true, 0, 60, 165), d(2, "LG ULTRAGEAR", "HDMI", true, -1920, 60, 60)], twin: false };
            a.view = 1;
            s.panel(&format!("{mode}-affichage"), &mut a, Panel::Show, None);
            a.view_ask = Some(12);
            s.panel(&format!("{mode}-affichage-sur"), &mut a, Panel::Show, None);
            a.view_ask = None;
            a.displays.list.push(d(3, "SAMSUNG TV", "HDMI", false, 0, 0, 0));
            s.panel(&format!("{mode}-affichage-trois"), &mut a, Panel::Show, None);
            let l = std::mem::take(&mut a.displays);
            s.panel(&format!("{mode}-affichage-seul"), &mut a, Panel::Show, None);
            a.displays = l;
        }
        s.panel(&format!("{mode}-ecrans"), &mut a, Panel::Screens, None);
        let l = a.screens[0].light.take();
        s.panel(&format!("{mode}-ecrans-muet"), &mut a, Panel::Screens, None);
        a.screens[0].light = l;
        s.panel(&format!("{mode}-temps"), &mut a, Panel::Time, None);
        s.panel(&format!("{mode}-ressources"), &mut a, Panel::Monitor, None);
        {
            use crate::core::lag::{causes, Heavy, Sample};
            let app = |name: &str, cpu, ram, game| Heavy { name: name.into(), pid: 1, cpu, ram, sys: false, game };
            let x = Sample { cpu: 0.8, ram: 0.94, lost: 0.25, ping: Some(60.), apps: vec![app("Chrome", 0.31, 4.2e9, false), app("LoL", 0.4, 3e9, true)], ..Default::default() };
            (a.lag.open, a.lag.res) = (true, None);
            s.panel(&format!("{mode}-rame-mesure"), &mut a, Panel::Monitor, None);
            a.lag.res = Some((causes(&[x]), false));
            s.panel(&format!("{mode}-rame"), &mut a, Panel::Monitor, None);
            a.lag.res = Some((causes(&[Sample { screen: Some((60, 165)), ..Default::default() }]), false));
            s.panel(&format!("{mode}-rame-ecran"), &mut a, Panel::Monitor, None);
            a.lag.res = Some((vec![], true));
            s.panel(&format!("{mode}-rame-rien"), &mut a, Panel::Monitor, None);
            a.lag = Default::default();
        }
        {
            use crate::core::light::{Item, State};
            let x = |n: &str, on, advised, mo: f64| Item { id: n.into(), name: n.into(), path: String::new(), on, advised, ram: mo * 1048576. };
            a.light = Some(State { items: vec![x("Steam", true, true, 412.), x("Epic Games Launcher", true, true, 286.), x("Spotify", true, true, 0.), x("Discord", true, false, 538.), x("OneDrive", true, false, 96.)], kept: 3, shared: 2, clear: true, moves: true });
            s.panel(&format!("{mode}-alleger"), &mut a, Panel::Lighten, None);
            let two: Vec<_> = a.screens.iter().map(|s| (s.at, s.size)).collect();
            a.cfg.places = crate::core::places::from_ini("[Chrome.exe]\nposition=-1064,49,1030,923\n[Discord.exe]\nposition=-1890,48,816,925\n[Code.exe]\nposition=26,26,1200,983\n[Notepad.exe]\nposition=1100,500,760,480\n[Emby.exe]\nposition=0,0,1900,1000\nagrandie=1\n", &two);
            a.place_sel = Some(1);
            s.panel(&format!("{mode}-places"), &mut a, Panel::Places, None);
            (a.place_sel, a.script) = (None, Some(("x".into(), String::new(), 12)));
            a.cfg.places.clear();
            s.panel(&format!("{mode}-places-script"), &mut a, Panel::Places, None);
            a.script = None;
            if let Some(l) = &mut a.light { for i in &mut l.items { if i.advised { i.on = false; } } }
            a.cfg.cut = vec!["Steam".into(), "Epic Games Launcher".into()];
            a.cut_now = a.cfg.cut.clone();
            s.panel(&format!("{mode}-allege"), &mut a, Panel::Lighten, None);
            a.cfg.cut.clear();
            a.cut_now.clear();
        }
        s.panel(&format!("{mode}-ia"), &mut a, Panel::Ai, None);
        a.cfg.clips = Some(vec!["12 rue des Lilas, 69003 Lyon".into(), "FR76 1234 5678 9012".into()]);
        s.panel(&format!("{mode}-copies"), &mut a, Panel::Clip, None);
        a.cfg.clips = None;
        s.panel(&format!("{mode}-calendriers"), &mut a, Panel::Calendars, None);
        a.cal.user = "ayman@icloud.com".into();
        s.panel(&format!("{mode}-calendriers-relies"), &mut a, Panel::Calendars, None);
        a.cal.user.clear();
        a.cfg.from_v1 = true;
        a.rename.set("Chrome");
        a.cfg.names.insert("k".into(), "Chrome".into());
        s.panel(&format!("{mode}-renommer"), &mut a, Panel::Name("k".into(), "Google Chrome".into()), None);
        s.panel(&format!("{mode}-accueil"), &mut a, Panel::Welcome, None);
        a.news = Some(0);
        s.panel(&format!("{mode}-nouveautes"), &mut a, Panel::News, None);
        a.news = None;
        s.panel(&format!("{mode}-nouveautes-passage"), &mut a, Panel::News, None);
        (a.old_news, a.news) = (true, Some(8));
        s.panel(&format!("{mode}-nouveautes-v1"), &mut a, Panel::News, None);
        a.old_news = false;
        a.tour = true;
        s.panel(&format!("{mode}-prise-en-main"), &mut a, Panel::Welcome, None);
        a.tour = false;
        s.panel(&format!("{mode}-notes"), &mut a, Panel::Notes, None);
        a.note = Some(crate::sys::notes::Open { path: "C:\\x.md".into(), text: String::new(), crlf: false, at: None, art: None });
        a.note_title.set("Courses de samedi");
        a.note_text.set("# Courses\n\n- Pain, lait, œufs\n- Café en grains, celui de la dernière fois, parce que l'autre était vraiment trop amer\n\n## Pour dimanche\nPrendre un dessert pour six.");
        a.note_text.put(12, false);
        a.note_text.put(27, true);
        a.focus = Some(Field::Note);
        s.panel(&format!("{mode}-note"), &mut a, Panel::Notes, None);
        {
            use crate::core::paint::*;
            let mut p = Paint::blank();
            for (tool, color, size, l) in [(Tool::Rect, 0x141414, 0, [(90., 90.), (640., 440.)]), (Tool::Ellipse, 0x3478F6, 1, [(300., 200.), (460., 330.)]), (Tool::Line, 0xE5484D, 1, [(90., 300.), (230., 300.)]), (Tool::Brush, 0x36B25B, 2, [(520., 150.), (580., 210.)])] { p.down(Pen { tool, color, size }, l[0]); p.go(l[1], false); p.up(); }
            p.down(Pen { tool: Tool::Fill, color: 0xFFB59E, size: 0 }, (380., 260.));
            a.note = Some(crate::sys::notes::Open { path: "C:\\x.png".into(), text: String::new(), crlf: false, at: None, art: Some(Default::default()) });
            a.note_title.set("Plan du salon");
            a.paint_img = Some(Img::new(p.w as u32, p.h as u32, p.bgra()));
            a.paint = Some(p);
            s.panel(&format!("{mode}-dessin"), &mut a, Panel::Notes, None);
        }
        a.note = None;
        a.focus = None;
        a.unread.insert(0, 3);
        a.audio.mix.push(Mix { pid: 0, name: "Discord".into(), path: "C:\\Discord\\Discord.exe".into(), vol: 0.8, mute: false });
        s.panel(&format!("{mode}-discord"), &mut a, Panel::Discord, None);
        let from = |who: &str, n, server| crate::core::badge::Sender { who: who.into(), n, server, folder: false };
        (a.voice.notes, a.senders) = (true, vec![from("Léa", 2, false), from("Les potes", 1, true), crate::core::badge::Sender { folder: true, ..from("Zenkai, Révisions, FC27 entre nous, …", 1, true) }]);
        // une photo comme Discord la donne, sa pastille rouge comprise
        let px = (0..48 * 48).flat_map(|i| { let (x, y) = (i % 48, i / 48); let d = ((x as f32 - 39.).powi(2) + (y as f32 - 39.).powi(2)).sqrt(); let (hx, hy) = (x as f32 - 24., y as f32 - 20.); if d < 8. { [60, 63, 242, 255] } else if d < 12. { [40, 34, 32, 255] } else if hx * hx + hy * hy < 90. || (y > 32 && hx.abs() < 15.) { [120, 170, 225, 255] } else { [150, 110, (60 + y) as u8, 255] } }).collect();
        a.crests.insert("dc:Léa".into(), Img::new(48, 48, px));
        s.panel(&format!("{mode}-discord-qui"), &mut a, Panel::Discord, None);
        // les mêmes, lus dans AyBar : la photo reste
        a.voice.inbox = (0..3).map(|i| crate::sys::discord::Note { channel: "2".into(), who: "Léa".into(), text: "t'es là ?".into(), at: a.unix - 60 * (3 - i), ..Default::default() }).collect();
        s.panel(&format!("{mode}-discord-plusieurs"), &mut a, Panel::Discord, None);
        a.voice.inbox.clear();
        a.crests.remove("dc:Léa");
        (a.voice.notes, a.senders) = (false, vec![]);
        a.cfg.discord.unread = true;
        s.panel(&format!("{mode}-discord-pastilles"), &mut a, Panel::DiscordSet, None);
        a.cfg.discord.unread = false;
        a.voice.mute = true;
        a.cfg.small = Some([(String::new(), vec!["discord".to_string()])].into());
        s.bar_on(&format!("{mode}-barre-discord"), &mut a, (900., &["start", "discord", "sound", "clock"].map(String::from)), false, None);
        a.cfg.small = None;
        {
            use crate::core::transit::{Line, Pass, Stop};
            let l = |short: &str, color: &str, mode: &str, to: &str, walk| Line { stop: "s".into(), place: "Gare de Lyon".into(), mode: mode.into(), route: short.into(), short: short.into(), color: color.into(), dir: "1".into(), to: to.into(), walk, leave: None, days: 0 };
            let p = |m: i64, late: i64, to: &str, track: &str, live, off| Pass { at: a.unix + m * 60 + 20, plan: a.unix + (m - late) * 60 + 20, live, to: to.into(), track: track.into(), off };
            let all = vec![l("D", "00643c", "REGIONAL_RAIL", "Corbeil-Essonnes, Melun", 5), l("14", "640082", "SUBWAY", "Aéroport d'Orly", 0), l("4135", "ff1400", "BUS", "Brunoy", 0)];
            let got = [vec![p(3, 0, "Melun", "3", true, false), p(9, 2, "Corbeil-Essonnes", "1", true, false), p(18, 0, "Melun", "3", true, true)], vec![p(0, 0, "Aéroport d'Orly", "", true, false), p(2, 0, "Aéroport d'Orly", "", true, false)], vec![p(12, 0, "Brunoy", "", false, false)]];
            a.transit = crate::core::transit::State { passes: all.iter().map(Line::key).zip(got).collect(), at: a.unix, ..Default::default() };
            s.panel(&format!("{mode}-transports-vide"), &mut a, Panel::Transit, None);
            a.cfg.transit = all.clone();
            s.panel(&format!("{mode}-transports"), &mut a, Panel::Transit, None);
            (a.trip, a.cfg.transit[0].leave, a.cfg.transit[0].days) = (Some(0), Some(465), 0b11111);
            s.panel(&format!("{mode}-transports-trajet"), &mut a, Panel::Transit, None);
            (a.trip, a.cfg.transit) = (None, all.clone());
            let tiles = ["start", "transit", "sound", "clock"].map(String::from);
            s.bar_on(&format!("{mode}-barre-transports"), &mut a, (900., &tiles), false, None);
            a.cfg.small = Some([(String::new(), vec!["transit".to_string()])].into());
            s.bar_on(&format!("{mode}-barre-transports-petit"), &mut a, (900., &tiles), false, None);
            a.cfg.small = None;
            let stop = |n: &str, t: &str, m: &[&str]| Stop { id: n.into(), name: n.into(), town: t.into(), modes: m.iter().map(|m| m.to_string()).collect() };
            a.transit.stops = Some(vec![stop("Gare de Lyon", "Paris", &["REGIONAL_RAIL", "SUBWAY", "BUS"]), stop("Bellecour", "Lyon", &["SUBWAY"])]);
            s.panel(&format!("{mode}-transports-recherche"), &mut a, Panel::Transit, None);
            (a.transit.stop, a.transit.lines) = (Some(stop("Gare de Lyon", "Paris", &[])), Some(all));
            s.panel(&format!("{mode}-transports-lignes"), &mut a, Panel::Transit, None);
            (a.transit, a.cfg.transit) = (Default::default(), vec![]);
        }
        a.voice.mute = false;
        a.unread.clear();
        a.audio.mix.pop();
        let v = std::mem::take(&mut a.voice);
        s.panel(&format!("{mode}-discord-relier"), &mut a, Panel::Discord, None);
        a.voice.status = crate::sys::discord::Status::Ready;
        a.voice.user = "Ayman".into();
        s.panel(&format!("{mode}-discord-seul"), &mut a, Panel::Discord, None);
        a.ids = ("1".into(), "1".into());
        a.voice = Default::default();
        s.panel(&format!("{mode}-discord-un-clic"), &mut a, Panel::Discord, None);
        a.voice = v;
        {
            use crate::core::twitch::Live;
            use crate::sys::twitch::{State, Status};
            s.panel(&format!("{mode}-twitch-relier"), &mut a, Panel::Twitch, None);
            a.twitch = State { status: Status::Code, code: "WDJBMJHT".into(), ..Default::default() };
            s.panel(&format!("{mode}-twitch-code"), &mut a, Panel::Twitch, None);
            let at = a.unix;
            let x = |id: &str, name: &str, game: &str, viewers, ago: i64| Live { id: id.into(), login: "x".into(), name: name.into(), game: game.into(), title: "Un titre".into(), viewers, since: at - ago };
            a.twitch = State { status: Status::Ready, user: "ayman".into(), read: true, live: vec![x("1", "LaPote", "League of Legends", 84, 1500), x("2", "UnGrosStreamerConnu", "Just Chatting", 12430, 11100), x("3", "Zenkai", "nanos world", 312, 7500)], ..Default::default() };
            s.panel(&format!("{mode}-twitch-sans-choix"), &mut a, Panel::Twitch, None);
            a.cfg.twitch = vec!["8".into(), "1".into()];
            let ch = |id: &str, n: &str| crate::core::twitch::Chan { id: id.into(), login: n.to_lowercase(), name: n.into() };
            a.twitch.all = vec![ch("1", "LaPote"), ch("8", "Kameto"), ch("9", "Mowraa"), ch("10", "MowgliTV")];
            a.twitch.live.extend((20..28).map(|i| x(&i.to_string(), ["Ponce", "Antoine Daniel", "ZeratoR", "Etoiles", "Rivenzi", "Locklear", "Gotaga", "Domingo"][i - 20], ["Just Chatting", "Minecraft", "Trackmania", "VALORANT", "Just Chatting", "World of Warcraft", "Fortnite", "Mario Kart World"][i - 20], 9000 - 700 * (i as u32 - 20), 4000)));
            a.cfg.twitch_top = Some(vec!["1".into(), "8".into(), "2".into(), "9".into()]);
            a.channel.insert("mow");
            s.panel(&format!("{mode}-twitch-ajouter"), &mut a, Panel::Twitch, None);
            a.channel.clear();
            (a.streaming, a.cfg.stream) = (true, true);
            s.bar(&format!("{mode}-barre-direct"), &mut a, false, None);
            (a.streaming, a.cfg.stream) = (false, false);
            s.panel(&format!("{mode}-twitch"), &mut a, Panel::Twitch, None);
            let l = ["start", "apps", "media", "twitch", "sound", "clock"].map(String::from);
            s.bar_on(&format!("{mode}-barre-twitch"), &mut a, (1920., &l), false, None);
            a.cfg.small = Some([(String::new(), vec!["twitch".to_string()])].into());
            s.bar_on(&format!("{mode}-barre-twitch-petit"), &mut a, (900., &["start", "twitch", "sound", "clock"].map(String::from)), false, None);
            a.cfg.small = None;
            let nt = |c: &str, who: &str, place: &str, s: &str, m: i64| crate::sys::discord::Note { channel: c.into(), who: who.into(), place: place.into(), guild: if place.is_empty() { String::new() } else { "Les potes".into() }, text: s.into(), face: String::new(), at: a.unix - m * 60 };
            let (l, held) = (vec![nt("1", "Karim", "#général", "quelqu'un lance un LoL ce soir ?", 42), nt("2", "Léa", "", "t'es là ?", 9), nt("2", "Léa", "", "j'ai fini le visuel pour le site, dis-moi ce que tu en penses avant que je l'envoie", 8), nt("3", "Tom", "#foot", "BUUUT", 0)], a.held);
            a.held = Some(2);
            s.panel(&format!("{mode}-discord-proposer"), &mut a, Panel::Discord, None);
            (a.voice.inbox, a.voice.notes) = (l, true);
            s.panel(&format!("{mode}-discord-messages"), &mut a, Panel::Discord, None);
            a.dc_open = "2".into();
            s.panel(&format!("{mode}-discord-message-ouvert"), &mut a, Panel::Discord, None);
            (a.dc_open, a.held) = (String::new(), held);
            (a.voice.inbox, a.voice.notes) = (vec![], false);
            s.panel(&format!("{mode}-vocal-mini-epingle"), &mut a, Panel::Voice, None);
            a.obs = crate::core::obs::State { read: true, on: true, live: true, used: true, keys: vec![0x12, 0xde], secs: 60, last: Some("D:/Clips/Relecture 2026-12-29 23-57-19.mp4".into()), ..Default::default() };
            s.panel(&format!("{mode}-clips"), &mut a, Panel::Obs, None);
            s.bar_on(&format!("{mode}-barre-clips"), &mut a, (900., &["start", "media", "obs", "sound", "clock"].map(String::from)), false, None);
            a.obs = crate::core::obs::State { read: true, secs: 60, ..Default::default() };
            s.panel(&format!("{mode}-clips-ferme"), &mut a, Panel::Obs, None);
            a.obs = Default::default();
            s.panel(&format!("{mode}-jeux-vide"), &mut a, Panel::Games, None);
            let g = |k: &str, n: &str| Game { key: k.into(), name: n.into(), ..Default::default() };
            a.cfg.games = vec![Game { vol: Some(0.4), out: Some(("a".into(), "Casque (Arctis 7)".into())), mini: true, ..g("x:ac", "Assetto Corsa") }, g("x:lol", "League of Legends"), g("x:fc", "EA Sports FC 27"), g("x:valo", "VALORANT")];
            (a.game_open, a.cfg.stop_at) = (Some("x:ac".into()), a.unix + 3600);
            s.panel(&format!("{mode}-jeux"), &mut a, Panel::Games, None);
            (a.game_open, a.cfg.stop_at) = (None, 0);
            s.panel(&format!("{mode}-bug"), &mut a, Panel::Bug, None);
            {
                use crate::core::profile::MODELS;
                let was = a.cfg.clone();
                let timer = a.timer;
                s.panel(&format!("{mode}-profils-modeles"), &mut a, Panel::Profiles, None);
                for (i, m) in MODELS.iter().enumerate() {
                    let id = format!("m{i}");
                    let new = m.profile(&a.cfg.pins);
                    a.cfg.add_profile(id.clone(), Some(new));
                    a.cfg.wear(&id);
                    a.rebuild();
                    a.timer = Default::default();
                    s.bar(&format!("{mode}-barre-profil-{i}"), &mut a, false, None);
                    if i == 0 {
                        a.timer = crate::app::Timer { total: 1500, left: 1104., on: true, up: false, focus: 1 };
                        s.bar(&format!("{mode}-barre-profil-focus"), &mut a, false, None);
                    }
                }
                a.cfg.wear("m0");
                a.rebuild();
                a.profile_name.set("Étude");
                s.panel(&format!("{mode}-profil"), &mut a, Panel::Profile("m0".into()), None);
                let tab = std::mem::replace(&mut a.tab, 1);
                s.panel(&format!("{mode}-reglages-profils"), &mut a, Panel::Settings, None);
                a.tab = tab;
                (a.cfg, a.timer) = (was, timer);
                a.rebuild();
            }
            s.panel(&format!("{mode}-idee-vide"), &mut a, Panel::Idea, None);
            (a.idea, a.focus) = (Edit::lines(), Some(Field::Idea));
            a.idea.set("Voir le niveau de batterie de ma manette dans la barre, avec une alerte à 10 %");
            s.panel(&format!("{mode}-idee"), &mut a, Panel::Idea, None);
            (a.idea, a.focus) = (Edit::lines(), None);
            use crate::core::series::{Ep, Show};
            let now = a.unix;
            let ep = |id, season, number, h: i64| Some(Ep { id, season, number, at: now + h * 3600 });
            a.trending = ["ONE PIECE", "Blue Box", "Dragon Ball Super: Beerus", "Detective Conan", "Chiikawa", "Witch Hat Atelier"].map(String::from).to_vec();
            s.panel(&format!("{mode}-series-vide"), &mut a, Panel::Series, None);
            a.trending.clear();
            a.cfg.series = vec![Show { id: 1, name: "Severance".into(), last: ep(1, 3, 4, -5), ..Default::default() }, Show { id: 2, name: "One Piece".into(), next: ep(2, 2027, 1, 30), ..Default::default() }, Show { id: 3, name: "Jujutsu Kaisen".into(), ..Default::default() }, Show { id: 4, name: "Breaking Bad".into(), over: true, ..Default::default() }];
            series_demo(&mut a);
            s.panel(&format!("{mode}-series-liste"), &mut a, Panel::Series, None);
            a.serie_open = Some(44933);
            s.panel(&format!("{mode}-series-ouverte"), &mut a, Panel::Series, None);
            a.serie_open = None;
            a.series = Some(vec![Show { id: 5, name: "The Bear".into(), year: "2022".into(), ..Default::default() }, Show { id: 1, name: "Severance".into(), year: "2022".into(), ..Default::default() }]);
            s.panel(&format!("{mode}-series"), &mut a, Panel::Series, None);
            s.panel(&format!("{mode}-series-epingle"), &mut a, Panel::Series, None);
            let l = ["start", "apps", "media", "series", "discord", "sound", "clock"].map(String::from);
            let voice = std::mem::take(&mut a.voice);
            a.cfg.room = Some(Room { id: "1".into(), name: "Général".into(), guild: "Les potes".into() });
            a.voice = crate::sys::discord::State { status: crate::sys::discord::Status::Ready, there: Some(vec![]), ..Default::default() };
            s.panel(&format!("{mode}-discord-salon-vide"), &mut a, Panel::Discord, None);
            a.voice.there = Some(voice.members[1..].to_vec());
            s.panel(&format!("{mode}-discord-salon"), &mut a, Panel::Discord, None);
            a.cfg.evening.on = true;
            s.bar_on(&format!("{mode}-barre-soiree"), &mut a, (1920., &l), false, None);
            a.cfg.evening.sound = true;
            s.panel(&format!("{mode}-soiree"), &mut a, Panel::Evening, None);
            a.cfg.evening = Default::default();
            a.voice = voice;
            a.week = -1;
            s.panel(&format!("{mode}-bilan"), &mut a, Panel::Week, None);
            (a.week, a.series) = (0, None);
            a.cfg.series.clear();
            let (v1, tiles) = (std::mem::take(&mut a.cfg.from_v1), a.cfg.tiles.clone());
            a.cfg.tiles.retain(|t| !["ai", "lueur", "foot"].contains(&t.as_str()));
            s.panel(&format!("{mode}-accueil-neuf"), &mut a, Panel::Welcome, None);
            {
                use crate::core::profile::BASES;
                let was = a.cfg.clone();
                for (i, b) in BASES.iter().enumerate() {
                    let has = a.pc();
                    a.cfg.base(b, has);
                    a.rebuild();
                    if i == 1 { s.panel(&format!("{mode}-accueil-choisi"), &mut a, Panel::Welcome, None); }
                    s.bar(&format!("{mode}-barre-base-{i}"), &mut a, false, None);
                }
                // portable, un seul écran : chaque barre de l'accueil avec douze apps. Démarrer et l'heure doivent y être
                let (had, bat, slots) = (a.battery.replace((60, false)), a.cfg.clone(), a.slots.clone());
                a.slots = (0..12).map(|i| Slot::App { key: format!("k{i}"), path: String::new(), name: ((b'A' + i) as char).to_string(), pinned: true }).collect();
                for (i, b) in BASES.iter().enumerate() {
                    a.cfg.base(b, crate::core::setup::Has { screens: 1, ..a.pc() });
                    let t = a.cfg.tiles.clone();
                    for w in [1280., 1366.] { s.bar_on(&format!("{mode}-portable-{i}-{w}"), &mut a, (w, &t), false, None); }
                }
                (a.battery, a.cfg, a.slots) = (had, bat, slots);
                a.cfg = was;
                a.rebuild();
            }
            (a.cfg.from_v1, a.cfg.tiles, a.twitch) = (v1, tiles, Default::default());
            (a.cfg.twitch, a.cfg.twitch_top) = (vec![], None);
            let it = |icon, l: &str| Item { icon, label: l.into(), act: if icon == ' ' { Act::None } else { Act::Close }, danger: false };
            s.panel(&format!("{mode}-matin"), &mut a, Panel::Menu(vec![it(' ', "Aujourd'hui"), it(icons::CALENDAR_CHECK, "20:00 · Dîner chez Léa"), it(icons::CHECK_SQUARE, "Rendre le livre · en retard"), it(icons::SOCCER_BALL, "21:00 · Barcelone – Getafe"), it(icons::CLOUD_SUN, "Éclaircies, 3° à 9°")]), None);
        }
        s.panel(&format!("{mode}-foot"), &mut a, Panel::Foot, None);
        s.panel(&format!("{mode}-lueur"), &mut a, Panel::Lueur, None);
        a.cfg.glow_simple = true;
        s.panel(&format!("{mode}-lueur-couleurs"), &mut a, Panel::Lueur, None);
        a.cfg.glow_simple = false;
        let on = std::mem::take(&mut a.lueur);
        a.glow_rival = Some("iCUE");
        s.panel(&format!("{mode}-lueur-proposer"), &mut a, Panel::Lueur, None);
        a.glow = Some(("Corsair", 1e9));
        s.bar_on(&format!("{mode}-barre-lueur"), &mut a, (1920., &["start", "apps", "todos", "sound", "clock"].map(String::from)), false, None);
        (a.lueur, a.glow) = (on, None);
        s.panel(&format!("{mode}-raccourcis"), &mut a, Panel::Deck, None);
        {
            use crate::core::{places::Place, tidy::{Junk, State}};
            use crate::ui::icons as ic;
            let w = |name: &str, x: i32, max: bool| Place { name: name.into(), screen: (x, 0), size: (900, 700), max, ..Default::default() };
            a.cfg.deck.push(crate::core::deck::Button { mood: None, id: "esp".into(), label: "Stream".into(), icon: "ecran".into(), color: "#9b5de5".into(), steps: vec![], wins: vec![w("OBS Studio", -1920, false), w("Google Chrome", 0, true), w("Discord", -1920, false)] });
            {
                let b = a.cfg.deck.last_mut().unwrap();
                b.wins.insert(0, Place { name: "EA app".into(), low: true, ..Default::default() });
                b.mood = Some(crate::core::deck::Mood { veil: 1, glow: "cine".into(), bar: String::new(), panels: ["sound", "media", "discord"].map(|t| (t.into(), 0, 0)).to_vec(), quiet: false, chain: true });
            }
            a.deck_name.set("Stream");
            for (i, n) in ["espace", "espace-ambiance", "espace-allure"].iter().enumerate() { a.space_tab = i; s.panel(&format!("{mode}-{n}"), &mut a, Panel::DeckEdit("esp".into()), None); }
            a.space_tab = 0;
            s.panel(&format!("{mode}-espace-modeles"), &mut a, Panel::Spaces, None);
            a.cfg.live = Some(crate::core::deck::Live { id: "esp".into(), ..Default::default() });
            a.deck_value.set("spo");
            a.space_found = ["Spotify", "Sports Mod Tool", "Spout Viewer"].map(|n| (n.into(), String::new())).to_vec();
            s.panel(&format!("{mode}-espace-ajout"), &mut a, Panel::DeckEdit("esp".into()), None);
            s.panel(&format!("{mode}-raccourcis-espace"), &mut a, Panel::Deck, None);
            (a.cfg.live, a.space_found) = (None, vec![]);
            a.deck_value.clear();
            a.cfg.deck.pop();
            let j = |id: &str, name: &str, size: f64, open: bool| Junk { id: id.into(), name: name.into(), size, open };
            a.tidy = Some(State { found: [("captures", 34), ("images", 4), ("documents", 6), ("archives", 3), ("installeurs", 5), ("dossiers", 4)].map(|x| (x.0.into(), x.1)).to_vec(), junk: vec![j("temp", "Fichiers temporaires", 1.24e9, false), j("rapports", "Rapports d'erreur", 8.6e7, false), j("chrome", "Cache de Chrome", 9.1e8, true), j("discord", "Cache de Discord", 4.4e8, false), j("corbeille", "Corbeille", 3.2e9, false)], last: 27 });
            s.panel(&format!("{mode}-menage"), &mut a, Panel::Tidy, None);
            let g = |p: &str, size: f64, days: u64| crate::core::tidy::Big { path: format!("C:\\Users\\Moi\\{p}"), size, days };
            a.big = Some(vec![g("Downloads\\Windows 11.iso", 6.4e9, 410), g("Videos\\Vacances 2023\\Montage final.mp4", 3.1e9, 820), g("Downloads\\Jeu de course (sauvegarde).zip", 1.2e9, 130), g("Documents\\Ancien PC\\image.vhdx", 8.9e8, 95)]);
            a.big_ask = Some(2);
            s.panel(&format!("{mode}-gros"), &mut a, Panel::Big, None);
            {
                use crate::core::sort::{plan, Roots, Seen};
                let h = |p: &str| std::path::PathBuf::from(format!("C:\\Users\\Moi\\{p}"));
                let files = ["Documents\\CV Moi 2026.pdf", "Documents\\Lettre de motivation.docx", "Documents\\Facture internet.pdf", "Documents\\Facture vélo.pdf", "Documents\\Devis cuisine.pdf", "Documents\\Ordonnance.pdf", "Documents\\TP2 réseau.pdf", "Pictures\\IMG_20260714_1530.jpg", "Pictures\\IMG_20260715_0911.jpg", "Pictures\\Goku rose.png", "Pictures\\téléchargement (3).jpeg", "Pictures\\9b725e566d0b.jpg", "Pictures\\Design sans titre.png"].map(h).to_vec();
                let seen = [("Documents\\Études", vec![]), ("Documents\\Stage et Alternance", vec![]), ("Pictures\\Dragon Ball", vec!["Goku icon.jpeg".to_string()]), ("Pictures\\Fonds d'écran", vec![])].map(|(p, files)| Seen { path: h(p), files });
                a.sort = Some(plan(Roots { docs: h("Documents"), images: h("Pictures"), videos: h("Videos"), music: h("Music") }, files, &seen));
                s.panel(&format!("{mode}-grand"), &mut a, Panel::Sort, None);
                a.sort_open = Some(None);
                a.sort_sel = [10, 11].into();
                s.panel(&format!("{mode}-grand-coche"), &mut a, Panel::Sort, None);
                a.sort_pick = true;
                s.panel(&format!("{mode}-grand-choix"), &mut a, Panel::Sort, None);
                (a.sort, a.sort_open, a.sort_pick) = (None, None, false);
                a.sort_sel.clear();
            }
            (a.tidy, a.tidy_said) = (Some(State::default()), "52 fichiers rangés".into());
            s.panel(&format!("{mode}-menage-fini"), &mut a, Panel::Tidy, None);
            a.cfg.shelf = ["C:\\Users\\Moi\\Pictures\\Affiche du tournoi.png", "C:\\Users\\Moi\\Documents\\Devis.pdf"].map(String::from).to_vec();
            s.panel(&format!("{mode}-etagere"), &mut a, Panel::Shelf, None);
            a.got = vec![("C:\\Users\\Moi\\Downloads\\Convocation.pdf".into(), a.clock)];
            s.panel(&format!("{mode}-etagere-recu"), &mut a, Panel::Shelf, None);
            s.bar_on(&format!("{mode}-barre-recu"), &mut a, (900., &["start", "sound", "clock"].map(String::from)), false, None);
            a.got.clear();
            s.bar_on(&format!("{mode}-barre-etagere"), &mut a, (1920., &["start", "apps", "media", "sound", "tidy", "clock"].map(String::from)), false, None);
            a.cfg.shelf.clear();
            let it = |icon, l: &str| Item { icon, label: l.into(), act: if icon == ' ' { Act::None } else { Act::Close }, danger: false };
            s.panel(&format!("{mode}-partie"), &mut a, Panel::Menu(vec![it(' ', "Pendant ta partie · 1 h 20"), it(ic::DISCORD_LOGO, "3 messages pour toi"), it(ic::SOCCER_BALL, "Barcelone · Real Madrid : 2 – 1"), it(ic::CLAUDE_LOGO, "Perso : session repartie à zéro")]), None);
        }
        a.deck_name.set("Muet");
        a.deck_value.set("Ctrl+Maj+Truc");
        s.panel(&format!("{mode}-raccourci"), &mut a, Panel::DeckEdit("f".into()), None);
        for t in 0..3 { a.tab = t; s.panel(&format!("{mode}-reglages-{t}"), &mut a, Panel::Settings, None); }
        (a.tab, a.tile_screen) = (1, 2);
        s.panel(&format!("{mode}-reglages-relais"), &mut a, Panel::Settings, None);
        a.tile_screen = 0;
        a.cfg.second = ["start", "apps", "monitor", "sound", "clock"].map(String::from).to_vec();
        let (t, _) = a.cfg.look((-1920, 0), false, true);
        s.bar_on(&format!("{mode}-barre-relais"), &mut a, (1920., &t), false, None);
        a.cfg.second.clear();
        a.search.set("calc");
        a.found = vec![Found::App { name: "Calculatrice".into(), path: "x:calc".into() }, Found::Calc("1\u{202f}250,5".into()), Found::Note("x".into(), "Calcul du loyer".into()), Found::Place("Calendriers".into(), Act::Close), Found::File { name: "calcul loyer.xlsx".into(), dir: "C:\\Users\\ayman\\Documents".into(), folder: false }, Found::Ask("calc".into()), Found::Web("calc".into())];
        s.panel(&format!("{mode}-recherche"), &mut a, Panel::Start, None);
        let it = |i, l: &str, act, danger| Item { icon: i, label: l.into(), act, danger };
        s.panel(&format!("{mode}-menu"), &mut a, Panel::Menu(vec![it(' ', "Discord", Act::None, false), it(icons::PLUS, "Nouvelle fenêtre", Act::Close, false), it(icons::PUSH_PIN, "Épingler à la barre", Act::Close, false), it(icons::FOLDER_SIMPLE, "Ranger dans JEUX", Act::Close, false), it(' ', "", Act::None, false), it(icons::X, "Fermer", Act::Close, true)]), None);
    }
    Ok(())
}
