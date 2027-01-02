//! Système (son, réseau, batterie, thème), ressources du PC et limites d'IA.
use super::*;
use crate::bar::{app_icon, bat_icon, net_icon, net_name, vol_icon};

pub fn system(ui: &mut Ui, a: &App, c: R) -> f32 {
    let t = ui.t;
    let mut y = ui.head(c, "Réglages rapides", "");
    gear(ui, c);
    // réseau et thème : deux grandes cases
    let hw = (c.w - S2) / 2.;
    let n = &a.net;
    let speed = |v: f64| if v < 1000. { "0 Ko/s".to_string() } else { format!("{}/s", size(v)) };
    let dark = a.dark();
    let pods = a.pods.as_ref().filter(|_| a.audio.name.contains("AirPods"));
    let cells = [
        (net_icon(n), net_name(a), if n.on { if a.cut_off() { "Voir pourquoi".into() } else { format!("↓ {}", speed(n.down)) } } else { "Voir le réseau".into() }, n.on, Act::Open(Panel::Net)),
        (if dark { ic::MOON } else { ic::SUN }, if dark { "Sombre".into() } else { "Clair".to_string() }, "Tout Windows".into(), dark, Act::ThemeWin),
        (if pods.is_some() { ic::HEADPHONES } else { ic::BLUETOOTH }, pods.map_or("Bluetooth".into(), |p| p.name.into()), pods.and_then(|p| p.low()).map_or("Casque, enceinte".into(), |l| format!("{l} % de batterie")), pods.is_some(), Act::Open(Panel::Bluetooth)),
        (ic::MONITOR, "Écrans".into(), match a.screens.iter().filter(|s| s.veil > 0).count() { 0 => if a.cfg.cinema { "Cinéma automatique".into() } else { "Luminosité, cinéma".into() }, n => format!("{n} écran{} au repos", if n > 1 { "s" } else { "" }) }, a.screens.iter().any(|s| s.veil > 0), Act::Open(Panel::Screens)),
        (ic::KEYBOARD, if a.lang.0.is_empty() { "Clavier".into() } else { a.lang.0.clone() }, if a.lang.1 > 1 { "Changer de langue" } else { "Une seule langue" }.into(), false, if a.lang.1 > 1 { Act::Lang } else { Act::OpenUrl("ms-settings:regionlanguage".into()) }),
        (ic::BELL, "Notifications".into(), "Voir le centre".into(), false, Act::Notifs),
        (ic::COFFEE, "Rester éveillé".into(), if a.awake && a.awake_until > 0 { format!("Encore {} min", (a.awake_until - a.unix).max(0) / 60 + 1) } else if a.awake { "Sans limite".into() } else { "Veille normale".into() }, a.awake, Act::AwakeAsk),
        (ic::CAMERA, "Capture".into(), "Image, texte".into(), false, Act::OpenUrl("ms-screenclip:".into())),
    ];
    for (i, (icon, title, sub, on, act)) in cells.into_iter().enumerate() {
        let b = r(c.x + (i % 2) as f32 * (hw + S2), y + (i / 2) as f32 * (60. + S2), hw, 60.);
        ui.card(b);
        ui.row_bg(key("sys", i), b, false);
        let ib = r(b.x + 10., b.cy() - 18., 36., 36.);
        ui.c.rect(ib, R_CTL, if on { t.accent } else { t.sunk });
        ui.c.icon(icon, ib.cx(), ib.cy(), 19., if on { t.on_accent } else { t.ink });
        let cam = icon == ic::CAMERA;
        let w = b.right() - ib.right() - if cam { 48. } else { 16. };
        ui.text(&title, r(ib.right() + 10., b.cy() - 18., w, 18.), Font::Strong, 13., t.ink);
        ui.text(&sub, r(ib.right() + 10., b.cy() + 0.5, w, 16.), Font::Text, 11.5, t.muted);
        ui.hit(b, act);
        if cam { ui.icon_btn(r(b.right() - 38., b.cy() - 16., 32., 32.), ic::TEXT_T, "Copier un texte à l'écran (Ctrl+Alt+Maj+T)", Act::ReadText); }
    }
    y += 4. * (60. + S2);
    let b = r(c.x, y, c.w, 60.);
    let on = a.cfg.evening.on;
    ui.card(b);
    ui.row_bg(key("sys", 8), b, false);
    let ib = r(b.x + 10., b.cy() - 18., 36., 36.);
    ui.c.rect(ib, R_CTL, if on { t.accent } else { t.sunk });
    ui.c.icon(ic::MOON_STARS, ib.cx(), ib.cy(), 19., if on { t.on_accent } else { t.ink });
    ui.text("Mode soirée", r(ib.right() + 10., b.cy() - 18., 180., 18.), Font::Strong, 13., t.ink);
    ui.text(if on { "En cours" } else { "Écrans, notifications et son en un clic" }, r(ib.right() + 10., b.cy() + 0.5, b.w - 130., 16.), Font::Text, 11.5, t.muted);
    ui.hit(b, Act::Open(Panel::Evening));
    ui.toggle(b.right() - S4, b.cy(), on, "evening", Act::Evening("go"));
    y += 60. + 2. * S2;
    if !a.tray.is_empty() {
        y = ui.section(c.x, y, c.w, "Icônes cachées");
        let per = 8;
        let rows = a.tray.len().div_ceil(per).min(3);
        let b = r(c.x, y, c.w, rows as f32 * 40. + 8.);
        ui.card(b);
        let step = (b.w - 8.) / per as f32;
        for (i, (k, tip, im)) in a.tray.iter().take(per * 3).enumerate() {
            let q = r(b.x + 4. + (i % per) as f32 * step, b.y + 4. + (i / per) as f32 * 40., step, 40.).pad(1., 1.);
            ui.row_bg(key(k, 0), q, false);
            let (white, black) = im.flat();
            if if t.dark { black } else { white } { ui.c.rect(r(q.cx() - 14., q.cy() - 14., 28., 28.), R_XS + 2., t.muted); }
            ui.c.image(im, r(q.cx() - 10., q.cy() - 10., 20., 20.), 0., 1.);
            ui.hit_tip(q, Act::Tray(k.clone()), tip);
        }
        y = b.bottom() + S4;
    }
    // la tuile Son a déjà tout ça
    if !a.cfg.uses("sound") {
        y = ui.section(c.x, y, c.w, "Son");
        ui.button(r(c.right() - 118., y - 32., 118., 28.), "Mélangeur", None, Kind::Ghost, Act::Open(Panel::Sound));
        y = levels(ui, a, r(c.x, y, c.w, 0.));
    }
    if let Some((p, ch)) = a.battery {
        let b = r(c.x, y, c.w, 48.);
        ui.card(b);
        ui.c.icon(bat_icon(p, ch), b.x + 25., b.cy(), 22., if p <= 15 && !ch { t.danger } else { t.ink });
        ui.text(if ch { "Batterie en charge" } else { "Batterie" }, r(b.x + 52., b.y, 160., b.h), Font::Strong, 13.5, t.ink);
        ui.bar(r(b.right() - 150., b.cy() - 3., 90., 6.), p as f32 / 100., if p <= 15 { t.danger } else { t.accent });
        ui.c.text(&format!("{p} %"), r(b.right() - 56., b.y, 44., b.h), Font::Strong, 13., t.ink, Al::R);
        y += 48. + S4;
    }
    y
}

/// Volume et micro.
fn levels(ui: &mut Ui, a: &App, c: R) -> f32 {
    let au = &a.audio;
    let rows = 1 + (!au.mic_name.is_empty()) as usize;
    let b = r(c.x, c.y, c.w, rows as f32 * 58.);
    ui.card(b);
    level(ui, r(b.x, b.y, b.w, 58.), (if au.name.is_empty() { "Aucune sortie son" } else { &au.name }, vol_icon(au), au.vol, au.mute), Sl::Volume, Act::Mute);
    if rows > 1 { level(ui, r(b.x, b.y + 58., b.w, 58.), (&au.mic_name, if au.mic_mute { ic::MICROPHONE_SLASH } else { ic::MICROPHONE }, au.mic, au.mic_mute), Sl::Mic, Act::MicMute); }
    b.bottom() + S4
}
/// Nom, bouton « couper » et curseur.
fn level(ui: &mut Ui, b: R, (name, icon, v, mute): (&str, char, f32, bool), s: Sl, m: Act) {
    let t = ui.t;
    ui.icon_btn_c(r(b.x + 8., b.y + 13., 34., 34.), icon, if mute { "Remettre le son" } else { "Couper" }, if mute { t.warn } else { t.ink }, Font::Icon, m);
    ui.text(name, r(b.x + 52., b.y + 8., b.w - 110., 18.), Font::Text, 12., t.muted);
    ui.c.text(&format!("{:.0} %", v * 100.), r(b.right() - 60., b.y + 8., 48., 18.), Font::Strong, 12., t.ink, Al::R);
    ui.slider(r(b.x + 52., b.y + 26., b.w - 64., 22.), v, s);
}
/// En-tête d'un panneau ouvert depuis un autre.
pub fn back(ui: &mut Ui, c: R, title: &str, to: Panel, tip: &str) -> f32 {
    ui.icon_btn(r(c.x - 4., c.y, 32., 32.), ic::CARET_LEFT, tip, Act::Open(to));
    ui.head(r(c.x + 36., c.y, c.w - 36., 0.), title, "")
}
pub fn sound(ui: &mut Ui, a: &App, c: R) -> f32 {
    let t = ui.t;
    let au = &a.audio;
    let mut y = if a.cfg.uses("sound") { ui.head(c, "Son", "") } else { back(ui, c, "Son", Panel::System, "Retour aux réglages rapides") };
    if let Some(p) = a.pods.as_ref().filter(|_| au.name.contains("AirPods")) {
        let b = r(c.x, y, c.w, 72.);
        ui.card(b);
        let l = if p.single { vec![(p.name, 0)] } else { vec![("Gauche", 0), ("Droite", 1), ("Boîtier", 2)] };
        let w = b.w / l.len() as f32;
        for (i, (n, k)) in l.into_iter().enumerate() {
            let q = r(b.x + i as f32 * w, b.y, w, b.h);
            ui.c.text(n, r(q.x, q.y + 11., w, 16.), Font::Text, 12., t.muted, Al::M);
            ui.c.text(&p.level[k].map_or("–".into(), |v| format!("{v} %")), r(q.x, q.y + 28., w, 20.), Font::Strong, 15., t.ink, Al::M);
            ui.bar(r(q.cx() - 30., q.y + 54., 60., 5.), p.level[k].unwrap_or(0) as f32 / 100., if p.charging[k] { t.mint } else if p.level[k].is_some_and(|v| v <= 20) { t.danger } else { t.accent });
        }
        y += 72. + S4;
    }
    y = levels(ui, a, r(c.x, y, c.w, 0.));
    if !au.mix.is_empty() {
        y = ui.section(c.x, y, c.w, "Volume des apps");
        let b = r(c.x, y, c.w, au.mix.len().min(5) as f32 * 40. + 6.);
        ui.card(b);
        for (i, m) in au.mix.iter().take(5).enumerate() {
            let yy = b.y + 3. + i as f32 * 40.;
            let im = a.icon(&m.path);
            let ib = r(b.x + 14., yy + 9., 22., 22.);
            app_icon(ui.c, &t, im.as_deref(), &m.name, ib);
            if m.mute { ui.c.rect(ib, 6., t.surface.a(0.6)); ui.c.icon(ic::SPEAKER_SLASH, ib.cx(), ib.cy(), 16., t.warn); }
            ui.hit_tip(ib.pad(-5., -5.), Act::MixMute(i), if m.mute { "Remettre le son" } else { "Couper cette app" });
            ui.text(&m.name, r(b.x + 52., yy, 96., 40.), Font::Text, 13., t.ink);
            ui.slider(r(b.x + 152., yy + 9., b.w - 164., 22.), m.vol, Sl::Mixer(i));
        }
        y = b.bottom() + S4;
    }
    for (title, l, icon) in [("Sortie", &au.outs, ic::SPEAKER_HIGH), ("Micro", &au.mics, ic::MICROPHONE)] {
        if l.is_empty() { continue; }
        y = ui.section(c.x, y, c.w, title);
        let n = l.len().min(5);
        let b = r(c.x, y, c.w, n as f32 * 38. + 4.);
        ui.card(b);
        for (i, (id, name, on)) in l.iter().take(5).enumerate() {
            let k = r(b.x + 2., b.y + 2. + i as f32 * 38., b.w - 4., 38.);
            ui.row_bg(key(id, 0), k, *on);
            ui.c.icon(if *on { ic::CHECK } else { icon }, k.x + 22., k.cy(), 17., if *on { t.accent_ink } else { t.muted });
            ui.text(name, r(k.x + 44., k.y, k.w - 54., k.h), if *on { Font::Strong } else { Font::Text }, 13.5, t.ink);
            ui.hit(k, Act::Device(id.clone()));
        }
        y = b.bottom() + S4;
    }
    y
}
pub fn screens(ui: &mut Ui, a: &App, c: R) -> f32 {
    let t = ui.t;
    let mut y = back(ui, c, "Écrans", Panel::System, "Retour aux réglages rapides");
    let n = a.screens.len();
    ui.button(r(c.x, y, c.w, 38.), "Étendre, dupliquer, un seul écran", Some(ic::MONITOR), Kind::Soft, Act::Open(Panel::Show));
    y += 38. + S2;
    for (i, s) in a.screens.iter().enumerate().take(4) {
        let shade = s.veil == 1;
        // noir : rien à régler ; sinon chaque écran a sa jauge, ou dit pourquoi il n'en a pas
        let d = a.displays.at(s.at).map(|k| (k, &a.displays.list[k]));
        // ce qui peut être mieux : plus d'images par seconde, ou un autre écran principal
        let fast = d.and_then(|(k, d)| d.faster().map(|f| (k, f)));
        let base = 88. + if s.veil == 2 { 0. } else { 36. };
        let b = r(c.x, y, c.w, base + if fast.is_some() { 44. } else { 0. } + if s.main || d.is_none() { 0. } else { 38. });
        ui.card(b);
        ui.text(&if s.main { "Écran principal".to_string() } else if n == 2 { "Autre écran".into() } else { format!("Écran {}", i + 1) }, r(b.x + S4, b.y + 10., 200., 22.), Font::Strong, 14., t.ink);
        ui.c.text(&(format!("{} × {}", s.size.0, s.size.1) + &d.filter(|d| d.1.hz > 1).map_or(String::new(), |d| format!(" · {} Hz", d.1.hz))), r(b.right() - 176., b.y + 10., 160., 22.), Font::Text, 12.5, t.muted, Al::R);
        ui.segments(r(b.x + S3, b.y + 40., b.w - 2. * S3, 36.), &format!("veil{i}"), &[("Allumé", None), ("Assombri", None), ("Noir", None)], s.veil as usize, |k| Act::Veil(s.mon, k as u8));
        let g = if shade { Some((ic::MOON, (a.cfg.dim_at(s.at) - 0.1) / 0.85, a.cfg.dim_at(s.at), Sl::Shade(i))) } else { s.light.filter(|_| s.veil == 0).map(|v| (ic::SUN, v, v, Sl::Light(i))) };
        if let Some((icon, v, shown, id)) = g {
            ui.c.icon(icon, b.x + 26., b.y + 99., 18., t.muted);
            ui.slider(r(b.x + 46., b.y + 88., b.w - 110., 22.), v, id);
            ui.c.text(&format!("{:.0} %", shown * 100.), r(b.right() - 62., b.y + 88., 48., 22.), Font::Strong, 12., t.ink, Al::R);
        } else if s.veil == 0 { ui.text("Pas de luminosité réglable : choisis « Assombri »", r(b.x + S4, b.y + 86., b.w - 2. * S4, 26.), Font::Text, 12., t.muted); }
        let mut by = b.y + base;
        if let Some((k, f)) = fast { ui.button(r(b.x + S3, by, b.w - 2. * S3, 34.), &format!("Passer à {f} Hz : plus fluide"), Some(ic::GAUGE), Kind::Main, Act::Display("hz", k)); by += 44.; }
        if let Some((k, _)) = d.filter(|_| !s.main) { ui.button(r(b.x + S3, by - 4., b.w - 2. * S3, 34.), "En faire l'écran principal", None, Kind::Ghost, Act::Display("main", k)); }
        y = b.bottom() + S2;
    }
    if a.cfg.film == "assombri" && a.cfg.cinema {
        let b = r(c.x, y, c.w, 44.);
        ui.card(b);
        ui.text("Tous à", r(b.x + S4, b.y, 90., b.h), Font::Text, 13., t.ink);
        ui.slider(r(b.x + 110., b.y + 11., b.w - 174., 22.), (a.cfg.dim - 0.1) / 0.85, Sl::Dim);
        ui.c.text(&format!("{:.0} %", a.cfg.dim * 100.), r(b.right() - 62., b.y, 48., b.h), Font::Strong, 12., t.ink, Al::R);
        y += 44. + S2;
    }
    if n > 1 {
        let on = a.screens.iter().any(|s| s.veil > 0);
        ui.button(r(c.x, y, c.w, 38.), if on { "Rallumer tous les écrans" } else { "Éteindre les autres écrans" }, None, if on { Kind::Soft } else { Kind::Main }, Act::VeilAll);
        y += 38. + S4;
        y = ui.section(c.x, y, c.w, "Pendant un film ou un jeu");
        let b = r(c.x, y, c.w, 108.);
        ui.card(b);
        let k = ui.setting(r(b.x, b.y, b.w, 56.), "Automatique", "Dès qu'une app est en plein écran", 40.);
        ui.toggle(k.right(), k.cy(), a.cfg.cinema, "cinema", Act::Set("cinema", if a.cfg.cinema { "non" } else { "oui" }.into()));
        const F: [&str; 2] = ["noir", "assombri"];
        ui.segments(r(b.x + S3, b.y + 60., b.w - 2. * S3, 36.), "film", &[("Écrans noirs", None), ("Assombris", None)], (a.cfg.film != "noir") as usize, |i| Act::Set("film", F[i].into()));
        y += 108. + S2;
    }
    ui.text("Un clic sur un écran noir le rallume.", r(c.x + 2., y, c.w, 18.), Font::Text, 12.5, t.muted);
    y + 18. + P
}
pub fn time(ui: &mut Ui, a: &App, c: R) -> f32 {
    use crate::core::usage::{dur, today};
    let t = ui.t;
    let u = &a.usage;
    let now = today(a.now.day, a.now.min, a.cfg.day_end);
    let d = a.use_day;
    let mut y = ui.head(c, "Temps d'écran", "");
    let w = ui.button_w("Bilan de la semaine", false);
    ui.button(r(c.right() - w, c.y, w, 32.), "Bilan de la semaine", None, Kind::Soft, Act::Open(Panel::Week));
    let b = r(c.x, y, c.w, 164.);
    ui.card(b);
    ui.text(&crate::core::time::cap(&d.near(now)), r(b.x + S4, b.y + 12., 200., 18.), Font::Text, 13., t.muted);
    ui.text(&dur(u.total(d)), r(b.x + S4, b.y + 30., 200., 32.), Font::Title, 25., t.ink);
    let m = u.mean(d);
    if m > 0 { ui.c.text("Moyenne sur 7 jours", r(b.right() - 160., b.y + 12., 144., 18.), Font::Text, 12., t.muted, Al::R); ui.c.text(&dur(m), r(b.right() - 160., b.y + 32., 144., 22.), Font::Strong, 14., t.ink, Al::R); }
    // heure par heure
    let hs = u.day(d).map(|d| d.hours.clone()).unwrap_or_default();
    let (gx, gw, base) = (b.x + S4, b.w - 2. * S4, b.y + 134.);
    for i in 0..24 {
        let v = hs.get(i).copied().unwrap_or(0) as f32 / 3600.;
        let w = gw / 24.;
        ui.c.rect(r(gx + i as f32 * w + 1.5, base - 58. * v.clamp(0.035, 1.), w - 3., 58. * v.clamp(0.035, 1.)), 2.5, if v > 0. { t.accent } else { t.sunk });
    }
    for i in 0..5 { let h = (a.cfg.day_end + i * 6) % 24; ui.c.text(&format!("{h} h"), r(gx + gw * i as f32 / 4. - 20., base + 6., 40., 16.), Font::Text, 11., t.muted, Al::M); }
    y = b.bottom() + S2;
    // sept derniers jours : un clic ouvre la journée
    let b = r(c.x, y, c.w, 92.);
    ui.card(b);
    let top = (0..7).map(|i| u.total(now.add(-i))).max().unwrap_or(0).max(3600) as f32;
    let w = (b.w - 2. * S3) / 7.;
    for i in 0..7 {
        let x = now.add(i as i64 - 6);
        let k = r(b.x + S3 + i as f32 * w, b.y + 6., w, b.h - 12.);
        ui.row_bg(key("day", i), k, x == d);
        let h = 44. * u.total(x) as f32 / top;
        ui.c.rect(r(k.cx() - 9., k.bottom() - 24. - h.max(3.), 18., h.max(3.)), 5., if x == d { t.accent } else { t.accent.a(0.45) });
        ui.c.text(&crate::core::time::DAYS[x.weekday()][..3], r(k.x, k.bottom() - 21., k.w, 16.), if x == d { Font::Strong } else { Font::Text }, 12., t.ink, Al::M);
        ui.hit_tip(k, Act::Day(x), &dur(u.total(x)));
    }
    y = b.bottom() + S4;
    y = ui.section(c.x, y, c.w, "Apps");
    let l = u.top(d);
    if l.is_empty() { ui.text("Rien de compté ce jour-là.", r(c.x + 2., y, c.w, 24.), Font::Text, 13., t.muted); return y + 24. + P; }
    let b = r(c.x, y, c.w, l.len().min(6) as f32 * 40. + 4.);
    ui.card(b);
    let max = l[0].1.max(1) as f32;
    ui.scroll("use", b.pad(0., 2.), l.len() as f32 * 40., |ui, y0| for (i, (p, s)) in l.iter().enumerate() {
        let k = r(b.x + 2., y0 + i as f32 * 40., b.w - 8., 40.);
        if k.bottom() < b.y || k.y > b.bottom() { continue; }
        let im = a.icon(p);
        let name = a.title(p);
        app_icon(ui.c, &t, im.as_deref(), &name, r(k.x + 11., k.cy() - 11., 22., 22.));
        ui.text(&name, r(k.x + 44., k.y, 128., k.h), Font::Text, 13.5, t.ink);
        ui.bar(r(k.x + 180., k.cy() - 3., k.w - 262., 6.), *s as f32 / max, t.accent);
        ui.c.text(&dur(*s), r(k.right() - 78., k.y, 68., k.h), Font::Strong, 12.5, t.ink, Al::R);
    });
    b.bottom() + P
}

/// « Pourquoi ça rame ? » : trois causes au plus, et quoi faire.
fn lag(ui: &mut Ui, a: &App, c: R) -> f32 {
    use crate::core::lag::Kind as K;
    let t = ui.t;
    let mut y = ui.head(r(c.x + 38., c.y, c.w - 80., 0.), "Pourquoi ça rame ?", "");
    ui.icon_btn(r(c.x - 4., c.y, 32., 32.), ic::CARET_LEFT, "Retour aux ressources", Act::LagBack);
    let Some((l, played)) = &a.lag.res else {
        ui.empty(r(c.x, y, c.w, 130.), ic::GAUGE, "Je regarde…", "Processeur, mémoire, disque et connexion");
        return y + 130. + P;
    };
    if l.is_empty() {
        ui.empty(r(c.x, y, c.w, 130.), ic::SHIELD_CHECK, if *played { "Rien d'anormal pendant ta partie" } else { "Rien d'anormal en ce moment" }, "Si un seul jeu rame, c'est sans doute son serveur");
        y += 130. + S2;
    } else {
        ui.text(if *played { "Pendant ta partie" } else { "En ce moment" }, r(c.x + 2., y, c.w, 20.), Font::Strong, 13., t.muted);
        y += 26.;
        for x in l {
            let b = r(c.x, y, c.w, 62.);
            ui.card(b);
            let icon = match x.kind { K::Memory => ic::MEMORY, K::App => ic::APP_WINDOW, K::Cpu | K::Slowed => ic::CPU, K::Heat => ic::THERMOMETER, K::Disk => ic::HARD_DRIVE, K::Video | K::Card => ic::GRAPHICS_CARD, K::Wifi => ic::WIFI_LOW, K::Line => ic::GLOBE, K::Screen => ic::MONITOR };
            ui.c.icon(icon, b.x + 26., b.cy(), 22., t.accent_ink);
            // une mesure prise pendant le jeu date : l'app est peut-être déjà fermée
            let end = x.app.as_ref().filter(|p| !p.sys && !played);
            let set = a.displays.list.iter().position(|d| d.faster().is_some()).filter(|_| x.kind == K::Screen);
            let w = b.w - 60. - if end.is_some() || set.is_some() { 82. } else { 0. };
            ui.text(&x.title, r(b.x + 50., b.y + 11., w, 20.), Font::Strong, 13.5, t.ink);
            ui.text(&x.help, r(b.x + 50., b.y + 32., w, 18.), Font::Text, 12.5, t.muted);
            if let Some(p) = end { ui.button(r(b.right() - 84., b.cy() - 16., 74., 32.), "Fermer", None, Kind::Soft, Act::Kill(p.pid)); }
            if let Some(i) = set { ui.button(r(b.right() - 84., b.cy() - 16., 74., 32.), "Régler", None, Kind::Main, Act::Display("hz", i)); }
            y = b.bottom() + S2;
        }
    }
    ui.button(r(c.x, y, c.w, 38.), "Mesurer maintenant", Some(ic::ARROW_CLOCKWISE), Kind::Ghost, Act::LagAgain);
    y + 38. + P
}
pub fn monitor(ui: &mut Ui, a: &App, c: R) -> f32 {
    let t = ui.t;
    let s = &a.stats;
    if a.lag.open { return lag(ui, a, c); }
    let mut y = ui.head(c, "Ressources", "");
    ui.button(r(c.right() - 148., c.y, 148., 34.), "Pourquoi ça rame ?", None, Kind::Soft, Act::Lag);
    // ce que la barre d'où vient ce panneau montre en permanence
    let shown = a.cfg.gauges_at(a.pop_at);
    let l = a.gauge_list();
    let b = r(c.x, y, c.w, 46.);
    ui.card(b);
    ui.text("Dans la barre", r(b.x + 12., b.y, 100., b.h), Font::Strong, 13., t.ink);
    for (i, (id, name, _)) in l.iter().enumerate() {
        let k = r(b.right() - 7. - (l.len() - i) as f32 * 36., b.y + 6., 34., 34.);
        let on = shown.contains(id);
        let v = ui.ease(key(id, 91), if on { 1. } else { 0. });
        let z = ui.press(key(id, 92), k);
        ui.c.rect(k.zoom(z), R_CTL, t.sunk.mix(t.accent, v));
        let col = if on { t.on_accent } else { t.muted };
        match id.as_str() { "cpu" => ui.c.icon(ic::CPU, k.cx(), k.cy(), 18., col), "ram" => ui.c.icon(ic::MEMORY, k.cx(), k.cy(), 18., col), "gpu" => ui.c.icon(ic::GRAPHICS_CARD, k.cx(), k.cy(), 18., col), d => ui.c.text(d, k, Font::Strong, 12.5, col, Al::M) }
        ui.hit_tip(k, Act::Gauge(id.clone()), &format!("{} {}", if on { "Ne plus montrer :" } else { "Montrer :" }, name.to_lowercase()));
    }
    y = b.bottom() + S2;
    let hw = (c.w - S2) / 2.;
    for (i, (l, v, sub, h)) in [("Processeur", s.cpu, String::new(), &s.cpu_hist), ("Mémoire", s.ram, format!("{} / {}", size(s.ram_used), size(s.ram_total)), &s.ram_hist)].into_iter().enumerate() {
        let b = r(c.x + i as f32 * (hw + S2), y, hw, 100.);
        ui.card(b);
        ui.text(l, r(b.x + 12., b.y + 9., b.w - 24., 18.), Font::Strong, 12.5, t.muted);
        ui.text(&format!("{:.0} %", v * 100.), r(b.x + 12., b.y + 27., b.w - 24., 28.), Font::Title, 23., t.ink);
        ui.c.text(&sub, r(b.x + 70., b.y + 9., b.w - 82., 18.), Font::Text, 11.5, t.muted, Al::R);
        ui.c.graph(r(b.x + 12., b.y + 64., b.w - 24., 28.), h, if v > 0.9 { t.danger } else { t.accent });
    }
    y += 100. + S2;
    if let Some(g) = &s.gpu {
        let b = r(c.x, y, c.w, 58.);
        ui.card(b);
        ui.c.icon(ic::GRAPHICS_CARD, b.x + 24., b.cy(), 20., t.muted);
        // une carte sans mémoire à elle : le nom seul
        let own = g.total > 0.;
        ui.text(&g.name, r(b.x + 48., b.y + if own { 10. } else { 20. }, b.w - 120., 18.), Font::Strong, 13., t.ink);
        if own { ui.text(&format!("Mémoire {} / {}", size(g.used.max(0.)), size(g.total)), r(b.x + 48., b.y + 30., b.w - 120., 18.), Font::Text, 12., t.muted); }
        ui.c.text(&format!("{:.0} %", g.load * 100.), r(b.right() - 76., b.y, 62., b.h), Font::Title, 20., t.ink, Al::R);
        y += 58. + S2;
    }
    y += S2;
    y = ui.section(c.x, y, c.w, "Disques");
    let b = r(c.x, y, c.w, s.disks.len() as f32 * 42. + 4.);
    ui.card(b);
    for (i, (n, free, total)) in s.disks.iter().enumerate() {
        let yy = b.y + 2. + i as f32 * 42.;
        let used = 1. - (free / total.max(1.)) as f32;
        ui.c.icon(ic::HARD_DRIVE, b.x + 24., yy + 21., 19., t.muted);
        ui.text(n, r(b.x + 44., yy, 40., 42.), Font::Strong, 13.5, t.ink);
        ui.bar(r(b.x + 84., yy + 18., b.w - 210., 6.), used, if used > 0.93 { t.danger } else { t.accent });
        ui.c.text(&format!("{} libres", size(*free)), r(b.right() - 120., yy, 108., 42.), Font::Text, 12.5, t.muted, Al::R);
    }
    y = b.bottom() + S4;
    y = ui.section(c.x, y, c.w, "Apps les plus gourmandes");
    let l = &s.procs;
    let b = r(c.x, y, c.w, l.len().clamp(1, 4) as f32 * 40. + 4.);
    ui.card(b);
    for (i, p) in l.iter().take(4).enumerate() {
        let k = r(b.x + 2., b.y + 2. + i as f32 * 40., b.w - 4., 40.);
        let hot = ui.hot(k);
        let im = a.icon(&p.path);
        app_icon(ui.c, &t, im.as_deref(), &p.name, r(k.x + 11., k.cy() - 11., 22., 22.));
        ui.text(&p.name, r(k.x + 44., k.y, k.w - 200., k.h), Font::Text, 13.5, t.ink);
        ui.c.text(&format!("{:.0} %", p.cpu * 100.), r(k.right() - 150., k.y, 46., k.h), Font::Text, 12.5, t.muted, Al::R);
        ui.c.text(&size(p.ram), r(k.right() - 100., k.y, if hot { 56. } else { 90. }, k.h), Font::Strong, 12.5, t.ink, Al::R);
        if hot { ui.icon_btn(r(k.right() - 38., k.y + 4., 32., 32.), ic::X, &format!("Fermer {}", p.name), Act::Kill(p.pid)); }
    }
    y = b.bottom() + S4;
    let b = r(c.x, y, c.w, 104.);
    ui.card(b);
    let on = a.cfg.plan.is_some();
    let k = ui.setting(r(b.x, b.y, b.w, 56.), "Performances élevées", "Tout seul pendant un jeu", 40.);
    ui.toggle(k.right(), k.cy(), on, "boost", Act::Boost);
    ui.filet(b.x + S4, b.y + 56., b.w - 2. * S4);
    for (i, (name, p)) in [("Jeux", Panel::Games), ("Alléger", Panel::Lighten), ("Ménage", Panel::Tidy)].into_iter().enumerate() {
        let w = (b.w - 4.) / 3.;
        let k = r(b.x + 2. + i as f32 * w, b.y + 58., w, 44.);
        ui.row_bg(key("startup", i), k, false);
        ui.text(name, r(k.x + S3, k.y, k.w - 36., k.h), Font::Strong, 13.5, t.ink);
        ui.c.icon(ic::CARET_RIGHT, k.right() - 16., k.cy(), 13., t.muted);
        ui.hit(k, Act::Open(p));
    }
    b.bottom() + P
}

pub fn bluetooth(ui: &mut Ui, a: &App, c: R) -> f32 {
    let t = ui.t;
    let mut y = ui.head(c, "Bluetooth", "");
    ui.button(r(c.right() - 150., c.y, 150., 34.), "Ajouter un appareil", None, Kind::Ghost, Act::OpenUrl("ms-settings:bluetooth".into()));
    match &a.bts {
        None => { ui.text("Lecture…", r(c.x + 2., y, c.w, 40.), Font::Text, 13.5, t.muted); y += 44.; }
        Some(l) if l.is_empty() && a.cells.is_empty() => { ui.empty(r(c.x, y, c.w, 130.), ic::BLUETOOTH, "Aucun casque ni enceinte", "Ceux que tu appaires dans Windows s'affichent ici"); y += 130. + S2; }
        Some(l) => {
            // manettes et souris : rien à relier d'ici, mais leur batterie se lit
            let same = |d: &crate::sys::bt::Device, x: &crate::sys::power::Cell| !x.id.is_empty() && d.id.eq_ignore_ascii_case(&x.id);
            let more: Vec<_> = a.cells.iter().filter(|x| !l.iter().any(|d| same(d, x))).take(3).collect();
            let b = r(c.x, y, c.w, (l.len().min(6) + more.len()) as f32 * 52.);
            ui.card(b);
            let row = |ui: &mut Ui, i: usize| { let k = r(b.x, b.y + i as f32 * 52., b.w, 52.); if i > 0 { ui.filet(k.x + 48., k.y, k.w - 48. - S4); } k };
            for (i, x) in more.iter().enumerate() {
                let k = row(ui, i);
                ui.c.icon(if x.pad { ic::GAME_CONTROLLER } else { ic::BLUETOOTH }, k.x + 26., k.cy(), 21., t.accent_ink);
                ui.text(&x.name, r(k.x + 48., k.y, k.w - 170., k.h), Font::Strong, 14., t.ink);
                ui.c.text(&x.said(), r(k.right() - 116., k.y, 104., k.h), Font::Strong, 13., if x.low() { t.danger } else { t.muted }, Al::R);
            }
            for (i, d) in l.iter().take(6).enumerate() {
                let k = row(ui, i + more.len());
                let busy = a.bt_busy.as_ref() == Some(&d.id);
                let cell = a.cells.iter().find(|x| same(d, x)).filter(|_| d.on);
                ui.c.icon(ic::HEADPHONES, k.x + 26., k.cy(), 21., if d.on { t.accent_ink } else { t.muted });
                ui.text(&d.name, r(k.x + 48., k.y + 8., k.w - 160., 20.), Font::Strong, 14., t.ink);
                ui.text(&if busy { "Un instant…".into() } else if let Some(x) = cell { format!("Relié · batterie {}", x.said()) } else if d.on { "Relié".into() } else { "Pas relié".to_string() }, r(k.x + 48., k.y + 28., k.w - 160., 16.), Font::Text, 12., if cell.is_some_and(|x| x.low()) { t.danger } else { t.muted });
                ui.button(r(k.right() - 98., k.y + 9., 88., 34.), if d.on { "Couper" } else { "Relier" }, None, if d.on { Kind::Soft } else { Kind::Main }, if busy { Act::None } else { Act::Bt(d.id.clone(), !d.on) });
            }
            y = b.bottom() + S2;
        }
    }
    let b = r(c.x, y, c.w, 56.);
    ui.card(b);
    ui.text("AirPods : pause automatique", r(b.x + S4, b.y + 9., b.w - 90., 20.), Font::Strong, 14., t.ink);
    ui.text("Quand tu retires un écouteur", r(b.x + S4, b.y + 30., b.w - 90., 16.), Font::Text, 12., t.muted);
    let on = a.cfg.pods_pause;
    ui.toggle(b.right() - S3, b.cy(), on, "pods_pause", Act::Set("pods_pause", if on { "non" } else { "oui" }.into()));
    b.bottom() + P
}
/// Ce qui bloque Internet, et quoi faire : dit simplement.
pub fn trouble(f: crate::sys::net::Fault, gate: bool, wifi: bool) -> (&'static str, &'static str) {
    use crate::sys::net::Fault::*;
    match f {
        _ if gate => ("Ce réseau demande une connexion", "Ouvre sa page pour t'identifier"),
        Fine => ("Internet marche", "Windows dit le contraire, il se trompe"),
        Router if wifi => ("Ta box ne répond pas", "Rapproche-toi, ou relance le Wi-Fi"),
        Router => ("Ta box ne répond pas", "Vérifie le câble, ou redémarre-la"),
        Line => ("Internet est coupé", "Ta box répond, la panne est chez l'opérateur"),
        Names => ("Internet passe, pas les sites", "Le DNS ne répond pas : redémarre ta box"),
    }
}
pub fn net(ui: &mut Ui, a: &App, c: R) -> f32 {
    use crate::sys::speed::mbps;
    let t = ui.t;
    let n = &a.net;
    let mut y = ui.head(c, "Réseau", "");
    ui.icon_btn(r(c.right() - 34., c.y, 34., 34.), ic::GEAR_SIX, "Réglages réseau de Windows", Act::OpenUrl("ms-settings:network-status".into()));
    let b = r(c.x, y, c.w, 60.);
    ui.card(b);
    ui.c.icon(net_icon(n), b.x + 26., b.cy(), 21., if n.on { t.accent_ink } else { t.muted });
    ui.text(&if n.on && !n.wifi { "Relié par câble".into() } else { net_name(a) }, r(b.x + 48., b.y + 11., b.w - 60., 20.), Font::Strong, 14., t.ink);
    ui.text(&format!("↓ {}/s   ↑ {}/s", size(n.down), size(n.up)), r(b.x + 48., b.y + 32., b.w - 60., 16.), Font::Text, 12., t.muted);
    if !n.on || n.wifi { let w = ui.button_w("Wi-Fi", true); ui.button(r(b.right() - S3 - w, b.cy() - 16., w, 32.), "Wi-Fi", Some(ic::WIFI_HIGH), if n.on { Kind::Ghost } else { Kind::Main }, Act::OpenUrl("ms-availablenetworks:".into())); }
    y = b.bottom() + S4;
    if n.on && !n.web {
        let f = a.fault;
        let (s, help) = f.or(n.gate.then_some(crate::sys::net::Fault::Line)).map_or(("Relié, mais sans Internet", "Je cherche où ça coince…"), |f| trouble(f, n.gate, n.wifi));
        let act = if n.gate { Some(("Ouvrir la page", Act::OpenUrl("http://www.msftconnecttest.com/redirect".into()))) } else if n.wifi && f.is_some_and(|f| f != crate::sys::net::Fault::Fine) { Some(("Relancer le Wi-Fi", Act::WifiAgain)) } else { None };
        y -= S2;
        let b = r(c.x, y, c.w, if act.is_some() { 108. } else { 62. });
        ui.card(b);
        let fine = f == Some(crate::sys::net::Fault::Fine) && !n.gate;
        ui.c.icon(if fine { ic::CHECK } else { ic::WARNING }, b.x + 26., b.y + 31., 21., if fine { t.mint } else { t.warn });
        ui.text(s, r(b.x + 48., b.y + 12., b.w - 60., 20.), Font::Strong, 14., t.ink);
        ui.text(help, r(b.x + 48., b.y + 33., b.w - 60., 17.), Font::Text, 12., t.muted);
        if let Some((l, act)) = act { ui.button(r(b.x + S3, b.bottom() - 44., b.w - 2. * S3, 34.), l, None, Kind::Main, act); }
        y = b.bottom() + S4;
    }
    y = ui.section(c.x, y, c.w, "Test de débit");
    let b = r(c.x, y, c.w, 116.);
    ui.card(b);
    let last = a.speeds.last().copied();
    let (s, v) = (a.speed, last.unwrap_or_default());
    let live = |phase: u8, end: f64| match s { Some(s) if s.phase >= phase => Some(a.speed_got[phase as usize]), Some(_) => None, None => last.map(|_| end) };
    let w = b.w / 3.;
    for (i, (name, unit, x)) in [("Réception", "Mb/s", live(1, v.down)), ("Envoi", "Mb/s", live(2, v.up)), ("Délai", "ms", live(0, v.ping))].into_iter().enumerate() {
        let k = r(b.x + i as f32 * w, b.y, w, 0.);
        let on = s.is_some_and(|s| s.phase as usize == [1, 2, 0][i]);
        ui.c.text(name, r(k.x, b.y + 10., w, 16.), Font::Text, 12., if on { t.accent_ink } else { t.muted }, Al::M);
        ui.c.text(&match x { Some(x) if i == 2 => format!("{x:.0}"), Some(x) => mbps(x), None => "–".into() }, r(k.x, b.y + 25., w, 26.), Font::Title, 21., t.ink, Al::M);
        ui.c.text(unit, r(k.x, b.y + 50., w, 14.), Font::Text, 11., t.muted, Al::M);
    }
    let k = r(b.x + S3, b.bottom() - 44., b.w - 2. * S3, 34.);
    match s {
        Some(s) => {
            ui.bar(r(k.x, k.cy() - 3., k.w - 98., 6.), (s.phase as f32 + s.part) / 3., t.accent);
            ui.button(r(k.right() - 86., k.y, 86., 34.), "Arrêter", None, Kind::Soft, Act::SpeedTest);
        }
        None => ui.button(k, if last.is_some() { "Refaire le test" } else { "Lancer le test" }, None, Kind::Main, Act::SpeedTest),
    }
    y = b.bottom() + S2;
    ui.text(if a.speed_bad { "Pas de réponse du serveur : réessaie dans une minute" } else { "Environ 15 s, avec un serveur de Cloudflare." }, r(c.x + 4., y, c.w - 8., 18.), Font::Text, 12., if a.speed_bad { t.danger } else { t.muted });
    y += 18. + S4;
    let old: Vec<_> = a.speeds.iter().rev().skip(1).take(4).collect();
    if !old.is_empty() {
        y = ui.section(c.x, y, c.w, "Avant");
        let b = r(c.x, y, c.w, old.len() as f32 * 38.);
        ui.card(b);
        for (i, x) in old.iter().enumerate() {
            let k = r(b.x + S4, b.y + i as f32 * 38., b.w - 2. * S4, 38.);
            if i > 0 { ui.filet(k.x, k.y, k.w); }
            let (d, m) = crate::sys::shell::local(x.at / 1000);
            ui.text(&format!("{}, {:02}:{:02}", crate::core::time::cap(&d.near(a.now.day)), m / 60, m % 60), r(k.x, k.y, k.w * 0.45, k.h), Font::Text, 12.5, t.muted);
            ui.c.text(&format!("↓ {}   ↑ {}   {:.0} ms", mbps(x.down), mbps(x.up), x.ping), r(k.x + k.w * 0.4, k.y, k.w * 0.6, k.h), Font::Strong, 12.5, t.ink, Al::R);
        }
        y = b.bottom() + S4;
    }
    y + P - S4
}
