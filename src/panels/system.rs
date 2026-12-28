//! Système (son, réseau, batterie, thème), ressources du PC et limites d'IA.
use super::*;
use crate::bar::{app_icon, bat_icon, net_icon, vol_icon};

pub fn system(ui: &mut Ui, a: &App, c: R) -> f32 {
    let t = ui.t;
    let mut y = ui.head(c, "Système", "");
    gear(ui, c);
    // réseau et thème : deux grandes cases
    let hw = (c.w - S2) / 2.;
    let n = &a.net;
    let speed = |v: f64| if v < 1000. { "0 Ko/s".to_string() } else { format!("{}/s", size(v)) };
    let dark = a.dark();
    let cells = [
        (net_icon(n), if n.on { n.name.clone() } else { "Pas de connexion".into() }, if n.on { format!("↓ {}", speed(n.down)) } else { "Ouvrir les réglages".into() }, n.on, Act::OpenUrl("ms-settings:network-status".into())),
        (if dark { ic::MOON } else { ic::SUN }, if dark { "Sombre".into() } else { "Clair".to_string() }, "Tout Windows".into(), dark, Act::ThemeWin),
        (ic::BLUETOOTH, "Bluetooth".into(), "Ouvrir les réglages".into(), false, Act::OpenUrl("ms-settings:bluetooth".into())),
        (ic::BELL, "Notifications".into(), "Voir le centre".into(), false, Act::Notifs),
        (ic::COFFEE, "Rester éveillé".into(), if a.awake { "Pas de veille" } else { "Veille normale" }.into(), a.awake, Act::Awake),
        (ic::CAMERA, "Capture".into(), "Une zone de l'écran".into(), false, Act::OpenUrl("ms-screenclip:".into())),
    ];
    for (i, (icon, title, sub, on, act)) in cells.into_iter().enumerate() {
        let b = r(c.x + (i % 2) as f32 * (hw + S2), y + (i / 2) as f32 * (60. + S2), hw, 60.);
        ui.card(b);
        ui.row_bg(key("sys", i), b, false);
        let ib = r(b.x + 10., b.cy() - 18., 36., 36.);
        ui.c.rect(ib, R_CTL, if on { t.accent } else { t.sunk });
        ui.c.icon(icon, ib.cx(), ib.cy(), 19., if on { t.on_accent } else { t.ink });
        ui.text(&title, r(ib.right() + 10., b.cy() - 18., b.right() - ib.right() - 16., 18.), Font::Strong, 13., t.ink);
        ui.text(&sub, r(ib.right() + 10., b.cy() + 0.5, b.right() - ib.right() - 16., 16.), Font::Text, 11.5, t.muted);
        ui.hit(b, act);
    }
    y += 3. * (60. + S2) + S2;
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
    y = ui.section(c.x, y, c.w, "Son");
    let au = &a.audio;
    let rows = 1 + (!au.mic_name.is_empty()) as usize;
    let mix = au.mix.len().min(5);
    let b = r(c.x, y, c.w, rows as f32 * 58. + mix as f32 * 40. + if mix > 0 { 10. } else { 0. });
    ui.card(b);
    let mut yy = b.y;
    let mut line = |ui: &mut Ui, name: &str, icon: char, v: f32, mute: bool, s: Sl, m: Act| {
        ui.icon_btn_c(r(b.x + 8., yy + 13., 34., 34.), icon, if mute { "Remettre le son" } else { "Couper" }, if mute { t.warn } else { t.ink }, Font::Icon, m);
        ui.text(name, r(b.x + 52., yy + 8., b.w - 110., 18.), Font::Text, 12., t.muted);
        ui.c.text(&format!("{:.0} %", v * 100.), r(b.right() - 60., yy + 8., 48., 18.), Font::Strong, 12., t.ink, Al::R);
        ui.slider(r(b.x + 52., yy + 26., b.w - 64., 22.), v, s);
        yy += 58.;
    };
    line(ui, if au.name.is_empty() { "Aucune sortie son" } else { &au.name }, vol_icon(au), au.vol, au.mute, Sl::Volume, Act::Mute);
    if rows > 1 { line(ui, &au.mic_name, if au.mic_mute { ic::MICROPHONE_SLASH } else { ic::MICROPHONE }, au.mic, au.mic_mute, Sl::Mic, Act::MicMute); }
    if mix > 0 { ui.filet(b.x + 12., yy + 1., b.w - 24.); yy += 5.; }
    for (i, m) in au.mix.iter().take(5).enumerate() {
        let im = a.icon(&m.path);
        let ib = r(b.x + 14., yy + 9., 22., 22.);
        app_icon(ui.c, &t, im.as_deref(), &m.name, ib);
        if m.mute { ui.c.rect(ib, 6., t.surface.a(0.6)); ui.c.icon(ic::SPEAKER_SLASH, ib.cx(), ib.cy(), 16., t.warn); }
        ui.hit_tip(ib.pad(-5., -5.), Act::MixMute(i), if m.mute { "Remettre le son" } else { "Couper cette app" });
        ui.text(&m.name, r(b.x + 52., yy, 96., 40.), Font::Text, 13., t.ink);
        ui.slider(r(b.x + 152., yy + 9., b.w - 164., 22.), m.vol, Sl::Mixer(i));
        yy += 40.;
    }
    y = b.bottom() + S4;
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

pub fn monitor(ui: &mut Ui, a: &App, c: R) -> f32 {
    let t = ui.t;
    let s = &a.stats;
    let mut y = ui.head(c, "Ressources", "");
    let hw = (c.w - S2) / 2.;
    for (i, (l, v, sub, h)) in [("Processeur", s.cpu, String::new(), &s.cpu_hist), ("Mémoire", s.ram, format!("{} / {}", size(s.ram_used), size(s.ram_total)), &s.ram_hist)].into_iter().enumerate() {
        let b = r(c.x + i as f32 * (hw + S2), y, hw, 116.);
        ui.card(b);
        ui.text(l, r(b.x + 12., b.y + 9., b.w - 24., 18.), Font::Strong, 12.5, t.muted);
        ui.text(&format!("{:.0} %", v * 100.), r(b.x + 12., b.y + 27., b.w - 24., 28.), Font::Title, 23., t.ink);
        ui.c.text(&sub, r(b.x + 70., b.y + 9., b.w - 82., 18.), Font::Text, 11.5, t.muted, Al::R);
        ui.c.graph(r(b.x + 12., b.y + 64., b.w - 24., 40.), h, if v > 0.9 { t.danger } else { t.accent });
    }
    y += 116. + S4;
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
    let b = r(c.x, y, c.w, l.len().clamp(1, 6) as f32 * 40. + 4.);
    ui.card(b);
    for (i, p) in l.iter().take(6).enumerate() {
        let k = r(b.x + 2., b.y + 2. + i as f32 * 40., b.w - 4., 40.);
        let hot = ui.hot(k);
        let im = a.icon(&p.path);
        app_icon(ui.c, &t, im.as_deref(), &p.name, r(k.x + 11., k.cy() - 11., 22., 22.));
        ui.text(&p.name, r(k.x + 44., k.y, k.w - 200., k.h), Font::Text, 13.5, t.ink);
        ui.c.text(&format!("{:.0} %", p.cpu * 100.), r(k.right() - 150., k.y, 46., k.h), Font::Text, 12.5, t.muted, Al::R);
        ui.c.text(&size(p.ram), r(k.right() - 100., k.y, if hot { 56. } else { 90. }, k.h), Font::Strong, 12.5, t.ink, Al::R);
        if hot { ui.icon_btn(r(k.right() - 38., k.y + 4., 32., 32.), ic::X, &format!("Fermer {}", p.name), Act::Kill(p.pid)); }
    }
    b.bottom() + P
}

pub fn ai(ui: &mut Ui, a: &App, c: R) -> f32 {
    let t = ui.t;
    let mut y = ui.head(c, "Limites d'IA", "");
    if a.accounts.is_empty() { ui.empty(r(c.x, y, c.w, 130.), ic::SPARKLE, "Aucun compte trouvé", "Connecte-toi dans Claude Code, il apparaîtra ici"); return y + 130. + P; }
    let left = |s: i64| if s <= 0 { "bientôt".into() } else if s < 3600 { format!("{} min", s / 60 + 1) } else if s < 86400 { format!("{} h {:02}", s / 3600, s / 60 % 60) } else { format!("{} j {} h", s / 86400, s / 3600 % 24) };
    for (i, x) in a.accounts.iter().enumerate() {
        let b = r(c.x, y, c.w, 46. + if x.error.is_empty() { x.limits.len() as f32 * 52. } else { 30. });
        ui.card(b);
        ui.c.glyph(ic::SPARKLE, b.x + 22., b.y + 22., 17., t.accent, Font::Fill);
        ui.text(&x.name, r(b.x + 40., b.y + 8., b.w - 130., 28.), Font::Strong, 14., t.ink);
        ui.c.text(&x.plan, r(b.right() - 100., b.y + 8., 88., 28.), Font::Text, 12.5, t.muted, Al::R);
        if !x.error.is_empty() { ui.text(&x.error, r(b.x + 40., b.y + 34., b.w - 52., 30.), Font::Text, 13., t.warn); }
        else {
            for (j, l) in x.limits.iter().enumerate() {
                let yy = b.y + 42. + j as f32 * 52.;
                let v = ui.spring(key("lim", i * 8 + j), l.used, 10., 0.);
                ui.text(&l.label, r(b.x + 14., yy, 120., 20.), Font::Text, 13., t.ink);
                ui.c.text(&format!("{:.0} % utilisés", l.used * 100.), r(b.right() - 134., yy, 122., 20.), Font::Strong, 12.5, if l.used > 0.9 { t.danger } else { t.ink }, Al::R);
                let k = r(b.x + 14., yy + 22., b.w - 28., 6.);
                ui.bar(k, v, if l.used > 0.9 { t.danger } else { t.accent });
                // trait : part du temps écoulée. À gauche du trait, tu vas moins vite que la limite.
                let at = 1. - (l.reset as f32 / l.span.max(1) as f32).clamp(0., 1.);
                ui.c.rect(r(k.x + (k.w - 2.) * at, k.y - 3., 2., 12.), 1., t.ink.a(0.55));
                ui.text(&format!("Repart dans {}{}", left(l.reset), if l.used > at + 0.08 && l.used < 1. { " · plus vite que prévu" } else { "" }), r(b.x + 14., yy + 31., b.w - 28., 16.), Font::Text, 11.5, t.muted);
            }
        }
        y = b.bottom() + S2;
    }
    y + P - S2
}
