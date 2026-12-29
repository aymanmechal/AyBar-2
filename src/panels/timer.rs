//! Minuteur, chronomètre, Focus et réveils : un onglet chacun.
use super::*;
use crate::core::alarm::{typed, Repeat, Typed};

/// Bouton rond d'un réglage : − ou +.
fn step(ui: &mut Ui, at: (f32, f32), d: f32, label: &str, act: Act) {
    let t = ui.t;
    let b = r(at.0 - d / 2., at.1 - d / 2., d, d);
    let k = key("step", (at.0 * 7. + at.1 * 977.) as usize);
    let h = ui.ease(k, if ui.hot(b) { 1. } else { 0. });
    let z = ui.press(k, b);
    let b2 = b.zoom(z);
    ui.c.rect(b2, d / 2., t.sunk.mix(t.accent_soft, h));
    match label { "+" => ui.c.icon(ic::PLUS, at.0, at.1, d * 0.42, t.ink), "-" => ui.c.icon(ic::MINUS, at.0, at.1, d * 0.42, t.ink), s => ui.c.text(s, b2, Font::Strong, 13., t.ink, Al::M) }
    ui.hit(b, act);
}
fn hours(min: u32) -> String { if min < 60 { format!("{min} min") } else if min % 60 == 0 { format!("{} h", min / 60) } else { format!("{} h {:02}", min / 60, min % 60) } }
fn at(a: &App, secs: u32) -> String { let e = (a.now.min * 60 + a.now.sec + secs) / 60 % 1440; format!("{:02}:{:02}", e / 60, e % 60) }

pub fn timer(ui: &mut Ui, a: &App, c: R) -> f32 {
    let mut y = super::daily::ringing(ui, a, c, c.y);
    ui.segments(r(c.x, y, c.w, 36.), "clock", &[("Minuteur", None), ("Chrono", None), ("Focus", None), ("Réveil", None)], a.clock_tab.min(3), Act::ClockTab);
    y += 36. + S3;
    let tm = &a.timer;
    let kind = if !tm.set() { None } else if tm.up { Some(1) } else if tm.focus > 0 { Some(2) } else { Some(0) };
    y = match a.clock_tab {
        1 => chrono(ui, a, c, y, kind == Some(1)),
        2 => if kind == Some(2) { running(ui, a, c, y) } else { focus(ui, a, c, y) },
        3 => alarms(ui, a, c, y),
        _ => if kind == Some(0) { running(ui, a, c, y) } else { minutes(ui, a, c, y) },
    };
    let t = ui.t;
    if let Some(k) = kind.filter(|k| *k != a.clock_tab && a.clock_tab < 3) {
        ui.text(&format!("{} en cours : démarrer ici le remplace.", ["Un minuteur est", "Un chrono est", "Un Focus est"][k]), r(c.x + 4., y, c.w, 18.), Font::Text, 12.5, t.muted);
        y += 18. + S2;
    }
    if a.clock_tab == 0 || a.clock_tab == 3 {
        ui.field(r(c.x, y, c.w, 40.), Some(ic::PLUS), &a.when, a.focus == Some(Field::Time), if a.clock_tab == 3 { "réveil 7h en semaine" } else { "Ou écris : 1h30" }, Field::Time);
        y += 40.;
        if let Some(x) = typed(&a.when.text, a.now) {
            ui.text(&match x { Typed::Timer(m) => format!("Minuteur de {}", hours(m)), Typed::Alarm(x) => format!("Réveil à {:02}:{:02} · {}", x.min / 60, x.min % 60, x.label().to_lowercase()) }, r(c.x + 4., y + 6., c.w, 18.), Font::Text, 12.5, t.accent_ink);
            y += 24.;
        }
        y += S2;
        if a.lueur.installed {
            let b = r(c.x, y, c.w, 44.);
            ui.card(b);
            ui.text("Tes LED respirent quand ça sonne", r(b.x + S4, b.y, b.w - 80., b.h), Font::Text, 13.5, t.ink);
            let on = a.cfg.ring_leds;
            ui.toggle(b.right() - S4, b.cy(), on, "ring_leds", Act::Set("ring_leds", if on { "non" } else { "oui" }.into()));
            y = b.bottom() + S2;
        }
    }
    y + P - S2
}
/// Choisir la durée : boutons, molette, durées toutes prêtes.
fn minutes(ui: &mut Ui, a: &App, c: R, y: f32) -> f32 {
    let t = ui.t;
    let m = a.cfg.minutes;
    let b = r(c.x, y, c.w, 146.);
    ui.card(b);
    let cy = b.y + 50.;
    ui.hit_tip(r(b.x + 100., b.y + 10., b.w - 200., 80.), Act::Dial(Dial::Minutes), "Molette pour changer");
    let (big, unit) = if m < 60 { (m.to_string(), if m > 1 { "minutes" } else { "minute" }) } else { (format!("{}:{:02}", m / 60, m % 60), "heures") };
    ui.c.text(&big, r(b.x + 90., b.y + 14., b.w - 180., 50.), Font::Title, 44., t.ink, Al::M);
    ui.c.text(unit, r(b.x + 90., b.y + 64., b.w - 180., 18.), Font::Text, 12.5, t.muted, Al::M);
    for (x, l, d) in [(b.x + 28., "−5", -5), (b.x + 72., "-", -1), (b.right() - 72., "+", 1), (b.right() - 28., "+5", 5)] { step(ui, (x, cy), 36., l, Act::Step(Dial::Minutes, d)); }
    ui.button(r(b.x + 12., b.bottom() - 48., b.w - 24., 38.), &format!("Démarrer · fini à {}", at(a, m * 60)), Some(ic::PLAY), Kind::Main, Act::Timer(m));
    let y = b.bottom() + S2;
    let w = (c.w - 3. * 6.) / 4.;
    for (i, m) in [1, 3, 5, 10, 15, 30, 45, 60].into_iter().enumerate() { ui.button(r(c.x + (i % 4) as f32 * (w + 6.), y + (i / 4) as f32 * 40., w, 34.), &hours(m), None, Kind::Soft, Act::Timer(m)); }
    y + 74. + S2
}
/// Compte à rebours en cours : minuteur ou Focus.
fn running(ui: &mut Ui, a: &App, c: R, y: f32) -> f32 {
    let (t, tm) = (ui.t, &a.timer);
    let b = r(c.x, y, c.w, 176.);
    ui.card(b);
    let rest = tm.focus > 0 && tm.focus % 2 == 0;
    let (cx, cy) = (b.x + 84., b.cy());
    ui.c.ring(cx, cy, 66., 8., tm.left / tm.total.max(1) as f32, t.sunk, if rest { t.mint } else { t.accent });
    ui.c.text(&clock(tm.shown()), r(cx - 60., cy - 20., 120., 40.), Font::Title, if tm.shown() >= 3600 { 24. } else { 30. }, t.ink, Al::M);
    let x = b.x + 168.;
    let w = b.right() - 12. - x;
    let name = if rest { if tm.focus % 8 == 0 { "Longue pause".to_string() } else { "Pause".into() } } else if tm.focus > 0 { format!("Focus {}/4", tm.focus / 2 % 4 + 1) } else { format!("Sur {}", hours(tm.total.div_ceil(60))) };
    ui.text(&name, r(x, b.y + 14., w, 22.), Font::Strong, 15., t.ink);
    ui.text(&if tm.on { format!("Fini à {}", at(a, tm.shown())) } else { "En pause".into() }, r(x, b.y + 36., w, 18.), Font::Text, 13., t.muted);
    ui.button(r(x, b.y + 62., w, 36.), if tm.on { "Pause" } else { "Reprendre" }, Some(if tm.on { ic::PAUSE } else { ic::PLAY }), Kind::Main, Act::TimerToggle);
    if tm.focus > 0 { ui.button(r(x, b.y + 102., w, 30.), "Passer", Some(ic::SKIP_FORWARD), Kind::Soft, Act::FocusSkip); }
    else { let h = (w - 6.) / 2.; ui.button(r(x, b.y + 102., h, 30.), "+1 min", None, Kind::Soft, Act::TimerAdd(1)); ui.button(r(x + h + 6., b.y + 102., h, 30.), "+5 min", None, Kind::Soft, Act::TimerAdd(5)); }
    ui.button(r(x, b.y + 136., w, 30.), "Arrêter", None, Kind::Ghost, Act::TimerStop);
    b.bottom() + S2
}
fn hundredths(s: f32) -> String { format!("{},{:02}", clock(s as u32), (s.fract() * 100.) as u32) }
fn chrono(ui: &mut Ui, a: &App, c: R, y: f32, on: bool) -> f32 {
    let (t, tm) = (ui.t, &a.timer);
    let b = r(c.x, y, c.w, 146.);
    ui.card(b);
    let s = if on { tm.left } else { 0. };
    // les centièmes seulement à l'arrêt : la barre ne se redessine pas cent fois par seconde
    ui.c.text(&if on && !tm.on { hundredths(s) } else { clock(s as u32) }, r(b.x, b.y + 16., b.w, 64.), Font::Title, 44., t.ink, Al::M);
    let k = b.bottom() - 48.;
    if !on { ui.button(r(b.x + 12., k, b.w - 24., 38.), "Démarrer", Some(ic::PLAY), Kind::Main, Act::Chrono); return b.bottom() + S2; }
    let w = (b.w - 24. - 12.) / 3.;
    ui.button(r(b.x + 12., k, w, 38.), if tm.on { "Tour" } else { "Effacer" }, None, Kind::Soft, if tm.on { Act::Lap } else { Act::TimerStop });
    ui.button(r(b.x + 18. + w, k, 2. * w + 6., 38.), if tm.on { "Pause" } else { "Reprendre" }, Some(if tm.on { ic::PAUSE } else { ic::PLAY }), Kind::Main, Act::TimerToggle);
    let mut y = b.bottom() + S2;
    if !a.laps.is_empty() {
        let n = a.laps.len();
        let h = n.min(5) as f32 * 32. + 4.;
        ui.card(r(c.x, y, c.w, h));
        ui.scroll("laps", r(c.x, y, c.w, h), n as f32 * 32. + 4., |ui, y0| for i in 0..n {
            let (j, k) = (n - 1 - i, r(c.x + S4, y0 + 2. + i as f32 * 32., c.w - 2. * S4 - 6., 32.));
            let was = if j > 0 { a.laps[j - 1] } else { 0. };
            ui.text(&format!("Tour {}", j + 1), r(k.x, k.y, 90., k.h), Font::Text, 13., t.muted);
            ui.c.text(&format!("+{}", hundredths(a.laps[j] - was)), r(k.x + 80., k.y, k.w - 180., k.h), Font::Text, 13., t.muted, Al::R);
            ui.c.text(&hundredths(a.laps[j]), r(k.right() - 96., k.y, 96., k.h), Font::Strong, 13.5, t.ink, Al::R);
        });
        y += h + S2;
    }
    y
}
fn focus(ui: &mut Ui, a: &App, c: R, y: f32) -> f32 {
    let t = ui.t;
    let b = r(c.x, y, c.w, 3. * 48.);
    ui.card(b);
    for (i, (l, sub, d)) in [("Travail", "", Dial::Work), ("Pause", "", Dial::Rest), ("Longue pause", "Après 4 tours", Dial::Long)].into_iter().enumerate() {
        let k = r(b.x, b.y + i as f32 * 48., b.w, 48.);
        if i > 0 { ui.filet(k.x + S4, k.y, k.w - 2. * S4); }
        ui.setting(k, l, sub, 160.);
        ui.hit_tip(r(k.right() - 130., k.y + 4., 84., 40.), Act::Dial(d), "Molette pour changer");
        ui.c.text(&format!("{} min", a.cfg.focus[i]), r(k.right() - 134., k.y, 92., k.h), Font::Strong, 14., t.ink, Al::M);
        let n = if a.cfg.focus[i] > 5 || i == 0 { 5 } else { 1 };
        step(ui, (k.right() - 146., k.cy()), 28., "-", Act::Step(d, -n));
        step(ui, (k.right() - 30., k.cy()), 28., "+", Act::Step(d, if a.cfg.focus[i] >= 5 { 5 } else { 1 }));
    }
    let y = b.bottom() + S2;
    ui.button(r(c.x, y, c.w, 40.), "Démarrer", Some(ic::PLAY), Kind::Main, Act::Focus25);
    let n = if a.cfg.focus_done.0 == a.now.day.long() { a.cfg.focus_done.1 } else { 0 };
    ui.c.text(&if n == 0 { "Pas encore de tour aujourd'hui".into() } else { if n > 1 { format!("{n} tours finis aujourd'hui") } else { "1 tour fini aujourd'hui".into() } }, r(c.x, y + 44., c.w, 20.), Font::Text, 12.5, t.muted, Al::M);
    y + 64. + S2
}
fn alarms(ui: &mut Ui, a: &App, c: R, y: f32) -> f32 {
    let t = ui.t;
    let f = &a.form;
    let edit = f.edit.is_some();
    let b = r(c.x, y, c.w, 172.);
    ui.card(b);
    for (i, (v, d, n)) in [(f.min / 60, Dial::Hour, 1), (f.min % 60, Dial::Minute, 5)].into_iter().enumerate() {
        let cx = b.cx() + if i == 0 { -84. } else { 84. };
        ui.hit_tip(r(cx - 34., b.y + 12., 68., 56.), Act::Dial(d), "Molette pour changer");
        ui.c.text(&format!("{v:02}"), r(cx - 40., b.y + 12., 80., 56.), Font::Title, 44., t.ink, Al::M);
        step(ui, (cx - 50., b.y + 40.), 28., "-", Act::Step(d, -n));
        step(ui, (cx + 50., b.y + 40.), 28., "+", Act::Step(d, n));
    }
    ui.c.text(":", r(b.cx() - 10., b.y + 10., 20., 56.), Font::Title, 34., t.muted, Al::M);
    ui.segments(r(b.x + 12., b.y + 80., b.w - 24., 34.), "alrep", &[("Une fois", None), ("Chaque jour", None), ("En semaine", None)], match f.repeat { Repeat::Once => 0, Repeat::Daily => 1, Repeat::Week => 2 }, Act::AlarmRepeat);
    let w = if edit { (b.w - 30.) / 2. } else { b.w - 24. };
    ui.button(r(b.right() - 12. - w, b.y + 124., w, 38.), if edit { "Enregistrer" } else { "Ajouter ce réveil" }, None, Kind::Main, Act::AlarmSave);
    if edit { ui.button(r(b.x + 12., b.y + 124., w, 38.), "Annuler", None, Kind::Ghost, Act::AlarmCancel); }
    let mut y = b.bottom() + S2;
    // réveil modifié : son aube sur les LED
    if let Some(x) = f.edit.and_then(|i| a.alarms.get(i)).filter(|_| a.lueur.installed) {
        use crate::core::alarm::{DAWN, SKIES};
        let b = r(c.x, y, c.w, if x.dawn > 0 { 154. } else { 78. });
        ui.card(b);
        ui.text("Aube sur tes LED, avant l'heure", r(b.x + S4, b.y + 8., b.w - 24., 22.), Font::Strong, 13., t.muted);
        ui.segments(r(b.x + 12., b.y + 34., b.w - 24., 34.), "aube", &[("Aucune", None), ("10 min", None), ("20 min", None), ("40 min", None)], DAWN.iter().position(|d| *d >= x.dawn).unwrap_or(3), Act::DawnTime);
        if x.dawn > 0 {
            for (i, (name, from, to)) in SKIES.into_iter().enumerate() {
                let k = r(b.x + 14. + i as f32 * 46., b.y + 78., 38., 28.);
                ui.c.ramp(k, 8., &[hex(from), hex(to)]);
                if (x.from, x.to) == (from, to) { ui.c.rect(r(k.x + 8., k.bottom() + 3., k.w - 16., 3.), 1.5, t.accent); }
                ui.hit_tip(k, Act::DawnColor(i), name);
            }
            ui.c.icon(ic::SUN, b.x + 26., b.y + 132., 19., t.muted);
            ui.slider(r(b.x + 48., b.y + 121., b.w - 110., 22.), x.high as f32 / 100., Sl::Dawn);
            ui.c.text(&format!("{} %", x.high), r(b.right() - 58., b.y + 121., 44., 22.), Font::Strong, 12., t.ink, Al::R);
        }
        y = b.bottom() + S2;
    }
    let k = r(c.x, y, c.w, 44.);
    ui.card(k);
    ui.c.icon(ic::BELL, k.x + 26., k.cy(), 19., t.muted);
    ui.slider(r(k.x + 48., k.cy() - 11., k.w - 110., 22.), a.cfg.chime, Sl::Chime);
    ui.c.text(&format!("{:.0} %", a.cfg.chime * 100.), r(k.right() - 58., k.y, 44., k.h), Font::Strong, 12., t.ink, Al::R);
    y += 44. + S2;
    if !a.alarms.is_empty() {
        let n = a.alarms.len() as f32;
        let b = r(c.x, y, c.w, n.min(4.) * 52.);
        ui.card(b);
        ui.scroll("alarms", b, n * 52., |ui, y0| for (i, x) in a.alarms.iter().enumerate() {
            let k = r(b.x, y0 + i as f32 * 52., b.w, 52.);
            if i > 0 { ui.filet(k.x + 48., k.y, k.w - 48. - S4); }
            ui.row_bg(key("alrow", i), k.pad(3., 2.), f.edit == Some(i));
            ui.hit_tip(k, Act::AlarmEdit(i), "Modifier ; clic droit : options");
            let col = if x.on { t.ink } else { t.muted };
            ui.c.icon(ic::ALARM, k.x + 26., k.cy(), 21., if x.on { t.accent_ink } else { t.muted });
            ui.text(&format!("{:02}:{:02}", x.min / 60, x.min % 60), r(k.x + 48., k.y + 7., 70., 22.), Font::Title, 17., col);
            ui.text(&x.label(), r(k.x + 48., k.y + 29., k.w - 170., 16.), Font::Text, 12., t.muted);
            if ui.hot(k) { ui.icon_btn(r(k.right() - 92., k.cy() - 15., 30., 30.), ic::TRASH, "Supprimer le réveil", Act::AlarmDel(i)); }
            if a.lueur.installed { ui.icon_btn_c(r(k.right() - 122., k.cy() - 15., 30., 30.), ic::SUN, "Aube sur tes LED : 20 min, 40 min ou aucune", if x.dawn > 0 { t.accent_ink } else { t.muted }, if x.dawn > 0 { Font::Fill } else { Font::Icon }, Act::AlarmDawn(i)); }
            ui.toggle(k.right() - S3, k.cy(), x.on, &format!("al{i}"), Act::Alarm(i));
        });
        y = b.bottom() + S2;
    }
    y
}
