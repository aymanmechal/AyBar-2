//! `aybar --lire` : ce que lit chaque module, dans la console. Aucune fenêtre, aucun réglage changé.
use crate::core::{config, deck};
use crate::sys::{self, *};
use ::windows::Win32::System::Com::*;
pub fn run() -> String {
    unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); }
    let mut o = String::new();
    let mut p = |k: &str, v: String| { o += &format!("{k:<12} {v}\n"); };
    let n = shell::now();
    p("heure", format!("{} {}", n.day.long(), n.hm()));
    p("sombre", shell::dark().to_string());
    p("aybar 1", shell::v1_running().to_string());
    let w = windows::list();
    p("fenêtres", format!("{}", w.len()));
    for x in &w { p("", format!("{} · {} caractères de titre", x.key, x.title.chars().count())); }
    let a = audio::Sound::new().map(|s| s.read(true));
    p("son", format!("{a:?}"));
    p("musique", media::Player::new().map(|mut m| { let (x, art) = m.read(); format!("{:?} pochette {:?}", x.map(|x| (x.app, x.playing, x.dur > 0.)), art.flatten().map(|a| (a.0, a.1))) }).unwrap_or("indisponible".into()));
    let mut nm = net::Meter::default(); nm.read();
    let mut st = stats::Meter::default(); st.cpu(); st.procs();
    std::thread::sleep(std::time::Duration::from_millis(400));
    let x = nm.read();
    p("réseau", format!("connecté {} wifi {} barres {} ↓{:.0}", x.on, x.wifi, x.bars, x.down));
    p("processeur", format!("{:.2}", st.cpu()));
    p("mémoire", format!("{:?}", stats::ram()));
    p("disques", format!("{:?}", stats::disks()));
    p("batterie", format!("{:?}", stats::battery()));
    p("gourmandes", format!("{:?}", st.procs().iter().map(|p| (p.name.clone(), crate::app::size(p.ram), (p.cpu * 100.) as i32)).collect::<Vec<_>>()));
    let t = std::time::Instant::now();
    let l = apps::installed();
    p("apps", format!("{} en {:?}, dont {:?}", l.len(), t.elapsed(), l.iter().take(4).map(|x| (&x.0, apps::key_of(&x.1))).collect::<Vec<_>>()));
    let t = std::time::Instant::now();
    let ok = l.iter().take(40).filter(|x| apps::pixels(&x.1, 64).is_some()).count();
    p("icônes", format!("{ok}/40 en {:?}", t.elapsed()));
    p("everything", format!("{:?}", files::search("notepad.exe", 5).map(|l| l.iter().map(|f| format!("{}\\{}", f.dir, f.name)).collect::<Vec<_>>())));
    p("presse-pap.", format!("activé {}, {} éléments", clip::enabled(), clip::list().len()));
    p("fond", format!("{:?}", wall::color().map(|c| c.to_hex())));
    let c = weather::find("Lyon");
    p("météo", format!("{:?}", c.and_then(|c| weather::load(&c)).map(|w| (w.temp, w.code, w.hours.len(), w.days.len()))));
    p("ia", format!("{:?}", ai::load().iter().map(|a| (a.plan.clone(), a.limits.len(), a.error.clone())).collect::<Vec<_>>()));
    let _ = sys::log;
    let c = config::load();
    o += &format!("\nréglages : tuiles {:?}, {} raccourcis {:?}\n", c.tiles, c.deck.len(), c.deck.iter().filter_map(|b| b.steps.iter().find_map(deck::problem)).collect::<Vec<_>>());
    for f in foot::Foot::default().read(&c.teams) { o += &format!("foot : {} · {} à venir, {} joués, classement {} · {:?}\n", f.team.name, f.next.len(), f.past.len(), f.table.len(), f.main(ai::unix())); }
    let l = lueur::load();
    o += &format!("lueur : {} {} {} LED, {} appareils\n", l.up, l.mode, l.leds.len(), l.devices.len());
    o
}
