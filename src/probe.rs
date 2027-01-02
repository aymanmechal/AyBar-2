//! `aybar --lire` : ce que lit chaque module, dans la console. Aucune fenêtre, aucun réglage changé.
use crate::core::{config, deck};
use crate::sys::{big, sort, tidy, self, *};
use ::windows::Win32::System::Com::*;
fn p2(o: &mut String, k: &str, v: String) { *o += &format!("{k:<12} {v}\n"); }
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
    { let t = std::time::Instant::now(); let d = crate::sys::display::read(); p("affichage", format!("{:?} en {:?}", d.now(), t.elapsed())); for x in &d.list { p("", format!("{x:?}")); } }
    for x in w.iter().filter(|x| badge::ours(&x.exe)) { let t = std::time::Instant::now(); let l = badge::senders(x.hwnd); p("discord", format!("{} non lus {:?} en {:?}", l.len(), l.iter().map(|s| (s.who.chars().count(), s.n, s.server)).collect::<Vec<_>>(), t.elapsed())); p("photos", format!("{:?} · fenêtre {:?}", badge::faces(x.hwnd).iter().map(|f| f.1.0).collect::<Vec<_>>(), badge::sight(x.hwnd))); }
    {
        let (tx, rx) = std::sync::mpsc::channel();
        let _ = tx.send(transit::Ask::Lines(crate::core::transit::Stop { id: "fr-reseau-urbain-et-interurbain-dile-de-france-mobilites_IDFM:73626".into(), name: "Gare de Lyon".into(), town: String::new(), modes: vec!["REGIONAL_RAIL".into()] }));
        let t = std::time::Instant::now();
        let got = std::cell::RefCell::new(vec![]);
        let tx = std::cell::RefCell::new(Some(tx));
        transit::run(rx, |o| match o {
            transit::Out::Lines(_, l) => { let l = l.unwrap_or_default(); got.borrow_mut().push(format!("{} lignes en {:?}", l.len(), t.elapsed())); if let Some(tx) = tx.borrow_mut().take() { let _ = tx.send(transit::Ask::Read(l.into_iter().filter(|x| x.short == "D").collect())); } }
            transit::Out::Passes(l) => for (_, p) in l { got.borrow_mut().push(format!("{} passages, dont en direct {}, le premier dans {} s vers {}", p.len(), p.iter().filter(|p| p.live).count(), p.first().map_or(0, |p| p.at - ai::unix()), p.first().map_or("", |p| &p.to))); },
            _ => {}
        });
        for g in got.into_inner() { p("rer d", g); }
    }
    p("internet", { let t = std::time::Instant::now(); format!("{:?} en {:?}", net::check(), t.elapsed()) });
    p("ça rame", { let t = std::time::Instant::now(); let s = lag::sample(ai::unix(), "", false); format!("processeur {:.2} · mémoire {:.2} · carte {:?} {:?} · {:?}° · disque {:?} · vitesse {:?} · internet {:?} ms (écart {:.0}, perdu {:.2}) · box {:?} ms · causes {:?} · en {:?}", s.cpu, s.ram, s.gpu, s.vram, s.heat, s.disk, s.speed, s.ping, s.jitter, s.lost, s.near, crate::core::lag::causes(std::slice::from_ref(&s)).iter().map(|c| c.kind).collect::<Vec<_>>(), t.elapsed()) });
    p("batteries", format!("{:?}", power::list().iter().map(|c| (&c.name, c.level, c.pad, !c.id.is_empty())).collect::<Vec<_>>()));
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
    p("clips", { let o = obs::read(); format!("ouvert {} · tournent {} · fermé {} · touches {:?} · {} s · profil {} · dernier {} · programme {}", o.on, o.live, o.closed, o.keys, o.secs, o.profile, o.last.is_some(), obs::exe().is_some()) });
    p("dérangement", format!("{:?}", quiet::get()));
    p("séries", series::read(1505).map_or("rien".into(), |(s, l)| format!("{} · {} épisodes · {:?} · {} · affiche {:?} · « attaque des titans » {:?} · du moment {:?}", s.name, l.len(), s.next, s.place, series::image(&s.image).map(|i| (i.0, i.1)), series::search("attaque des titans").iter().map(|s| s.name.clone()).collect::<Vec<_>>(), series::trending())));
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
    p("ia", format!("{:?}", ai::load(&config::load().claude, false).iter().map(|a| (a.plan.clone(), a.limits.len(), a.error.clone())).collect::<Vec<_>>()));
    let t = std::time::Instant::now();
    let s = light::read();
    p("alléger", format!("{} gardées, {} partagées, transparence {}, animations {}, en {:?}", s.kept, s.shared, s.clear, s.moves, t.elapsed()));
    for i in &s.items { p("", format!("{} · {} · allumée {} · conseillée {} · {}", i.name, i.id, i.on, i.advised, crate::app::size(i.ram))); }
    let t = std::time::Instant::now();
    let (l, has) = setup::ready();
    p("rangement", format!("{has:?} en {:?}", t.elapsed()));
    for x in &l { p("", match x { config::Pin::App(a) => format!("{} · {}", a.name, apps::key_of(&a.path)), config::Pin::Folder(f) => format!("[{}] {}", f.name, f.apps.iter().map(|a| if let config::Pin::App(a) = a { a.name.as_str() } else { "" }).collect::<Vec<_>>().join(", ")) }); }
    let t = std::time::Instant::now();
    for x in setup::taskbar() { p("barre win", format!("{} · {}", x.1.name, x.1.path)); }
    p("", format!("{:?}", t.elapsed()));
    let _ = sys::log;
    let c = config::load();
    o += &format!("\nréglages : tuiles {:?}, {} raccourcis {:?}\n", c.tiles, c.deck.len(), c.deck.iter().filter_map(|b| b.steps.iter().find_map(deck::problem)).collect::<Vec<_>>());
    for f in foot::Foot::default().read(&c.teams) { o += &format!("foot : {} · {} à venir, {} joués, classement {} · {:?}\n", f.team.name, f.next.len(), f.past.len(), f.table.len(), f.main(ai::unix())); }
    p2(&mut o, "notes", format!("{:?} : {} notes", c.notes_dir(), notes::list(&c.notes_dir(), &c.draw_dir()).len()));
    let u = config::read::<serde_json::Value>(&std::path::PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join("AyBar").join("screentime.json")).map(|v| crate::core::usage::Usage::from_v1(&v, c.day_end)).unwrap_or_default();
    p2(&mut o, "écran", format!("{} jours, aujourd'hui {}, moyenne {}", u.days.len(), crate::core::usage::dur(u.total(n.day)), crate::core::usage::dur(u.mean(n.day))));
    p2(&mut o, "clavier", format!("{:?}", devices::keyboard(windows::front())));
    p2(&mut o, "sorties", format!("{:?}", audio::Sound::new().map(|s| { let a = s.read(true); (a.outs.iter().map(|x| (x.1.clone(), x.2)).collect::<Vec<_>>(), a.mics.len()) })));
    if let Some(g) = devices::GpuMeter::new() { std::thread::sleep(std::time::Duration::from_millis(500)); p2(&mut o, "graphique", format!("{:?}", g.read())); }
    let (tx, rx) = std::sync::mpsc::channel();
    let _ = tx.send(devices::Light::Read(crate::win::screens(true).iter().map(|s| s.0).collect()));
    drop(tx);
    let l = std::cell::RefCell::new(vec![]);
    devices::lights(rx, |v| l.borrow_mut().extend(v));
    p2(&mut o, "luminosité", format!("{:?}", l.borrow().iter().map(|x| x.1).collect::<Vec<_>>()));
    p2(&mut o, "réveils v1", format!("{:?}", crate::core::v1::stored("reveils").map(|v| crate::core::alarm::from_v1(&v).iter().map(|a| (a.min, a.label(), a.on)).collect::<Vec<_>>())));
    let t = crate::core::v1::stored("todos").map(|v| crate::core::v1::todos(&v)).unwrap_or_default();
    p2(&mut o, "tâches v1", format!("{} à faire, {} datées", t.len(), t.iter().filter(|t| t.1.is_some()).count()));
    let t = std::time::Instant::now();
    let l: Vec<_> = apps::installed().iter().take(40).filter_map(|a| apps::pixels(&a.1, 64)).collect();
    p2(&mut o, "icônes", format!("{} de 40, {} Ko, {:?}", l.len(), l.iter().map(|i| i.2.len()).sum::<usize>() / 1024, t.elapsed()));
    let t = std::time::Instant::now();
    let l = recent::list();
    let mut by: std::collections::BTreeMap<&str, usize> = Default::default();
    for r in &l { *by.entry(&r.app).or_default() += 1; }
    p2(&mut o, "récents", format!("{} en {:?} : {by:?}", l.len(), t.elapsed()));
    p2(&mut o, "écrans", format!("{:?}", crate::win::screens(true).iter().map(|s| ((s.1.left, s.1.top, s.1.right, s.1.bottom), (s.2.top, s.2.bottom), s.4, c.tiles_at((s.1.left, s.1.top)))).collect::<Vec<_>>()));
    p2(&mut o, "noms", format!("{:?}", c.names.keys().map(|k| apps::norm(k)).collect::<Vec<_>>()));
    let l = lueur::load();
    o += &format!("lueur : {} {} {} LED, {} appareils\n", l.up, l.mode, l.leds.len(), l.devices.len());
    // ménage : lecture seule, rien n'est déplacé ni effacé
    if let Some(p) = tidy::Places::here() {
        let l = tidy::scan(&p, &tidy::used(&p));
        o += &format!("ménage       {:?}\n", p.to);
        for (k, f) in &l { o += &format!("ménage       [{k}] {} -> {}\n", f.display(), crate::core::tidy::dest(k, &f.file_name().unwrap_or_default().to_string_lossy(), &p.to).display()); }
    }
    for j in tidy::junk() { o += &format!("nettoyer     {} : {}{}\n", j.name, crate::app::size(j.size), if j.open { " (ouverte : laissée)" } else { "" }); }
    let t = std::time::Instant::now();
    let l = big::list(&[]);
    o += &format!("gros         {} en {:?}\n", l.len(), t.elapsed());
    for b in l { o += &format!("gros         {} {} j {}\n", crate::app::size(b.size), b.days, b.path); }
    let t = std::time::Instant::now();
    if let Some(p) = sort::look(&[]) {
        o += &format!("grand        {} en vrac, {} dossiers, {:?}\n", p.items.len(), p.have.len(), t.elapsed());
        for i in &p.items { o += &format!("grand        {} -> {}\n", i.path.display(), i.to.map_or("?".into(), |d| p.short(&p.dirs[d].path))); }
    }
    o
}
