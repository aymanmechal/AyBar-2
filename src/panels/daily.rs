//! Au quotidien : En ce moment, agenda et météo, presse-papiers.
use super::*;
use crate::core::time::*;

pub fn now(ui: &mut Ui, a: &App, c: R) -> f32 {
    let t = ui.t;
    let mut y = ui.head(c, a.greet(), &a.now.day.long());
    gear(ui, c);
    if let Some(l) = &a.ring {
        let b = r(c.x, y, c.w, 56.);
        ui.c.rect(b, R_CARD, t.warn.a(0.16));
        ui.c.glyph(ic::BELL, b.x + 26., b.cy(), 22., t.warn, Font::Fill);
        ui.text(l, r(b.x + 48., b.y, b.w - 150., b.h), Font::Strong, 14., t.ink);
        ui.button(r(b.right() - 96., b.y + 10., 86., 36.), "Arrêter", None, Kind::Main, Act::RingStop);
        y += 56. + S2;
    }
    if let Some(m) = &a.media {
        let b = r(c.x, y, c.w, 84.);
        ui.card(b);
        let art = r(b.x + 12., b.y + 12., 60., 60.);
        match &a.art { Some(i) => ui.c.image(i, art, R_CTL - 2., 1.), None => { ui.c.rect(art, R_CTL - 2., t.accent_soft); ui.c.icon(ic::MUSIC_NOTES, art.cx(), art.cy(), 28., t.accent_ink); } }
        let x = art.right() + 12.;
        ui.text(&m.title, r(x, b.y + 11., b.right() - 116. - x, 20.), Font::Strong, 14., t.ink);
        ui.text(if m.artist.is_empty() { &m.app } else { &m.artist }, r(x, b.y + 30., b.right() - 116. - x, 18.), Font::Text, 12.5, t.muted);
        let mut bx = b.right() - 108.;
        for (i, tip, d, on) in [(ic::SKIP_BACK, "Précédent", -1, m.prev), (if m.playing { ic::PAUSE } else { ic::PLAY }, if m.playing { "Pause" } else { "Lecture" }, 0, true), (ic::SKIP_FORWARD, "Suivant", 1, m.next)] {
            let k = r(bx, b.y + 13., 32., 32.);
            if on { ui.icon_btn_c(k, i, tip, t.ink, Font::Fill, Act::Media(d)); } else { ui.c.glyph(i, k.cx(), k.cy(), 18., t.muted.a(0.35), Font::Fill); }
            bx += 34.;
        }
        if m.dur > 1. {
            ui.bar(r(x, b.y + 58., b.right() - 12. - x - 84., 4.), m.pos / m.dur, t.accent);
            ui.c.text(&format!("{} / {}", clock(m.pos as u32), clock(m.dur as u32)), r(b.right() - 96., b.y + 51., 84., 18.), Font::Text, 11.5, t.muted, Al::R);
        }
        y += 84. + S2;
    }
    let b = r(c.x, y, c.w, 60.);
    ui.card(b);
    ui.c.icon(ic::TIMER, b.x + 26., b.cy(), 21., t.accent_ink);
    if a.timer.total > 0 {
        let l = a.timer.left.ceil() as u32;
        ui.text(&clock(l), r(b.x + 48., b.y + 8., 120., 26.), Font::Title, 21., t.ink);
        ui.text(if a.timer.on { "Minuteur en marche" } else { "En pause" }, r(b.x + 48., b.y + 34., 140., 16.), Font::Text, 12., t.muted);
        ui.button(r(b.right() - 92., b.y + 12., 82., 36.), "Arrêter", None, Kind::Soft, Act::TimerStop);
        ui.icon_btn_c(r(b.right() - 134., b.y + 12., 36., 36.), if a.timer.on { ic::PAUSE } else { ic::PLAY }, if a.timer.on { "Pause" } else { "Reprendre" }, t.ink, Font::Fill, Act::TimerToggle);
    } else {
        ui.text("Minuteur", r(b.x + 48., b.y, 90., b.h), Font::Strong, 14., t.ink);
        let mut x = b.right() - 10.;
        for m in [45, 25, 10, 5] { x -= 46.; ui.button(r(x, b.y + 13., 42., 34.), &format!("{m}"), None, Kind::Soft, Act::Timer(m)); }
        ui.c.text("min", r(x - 40., b.y, 34., b.h), Font::Text, 12., t.muted, Al::R);
    }
    y += 60. + S4;
    y = ui.section(c.x, y, c.w, "Tâches");
    let l = a.open_todos();
    let rh = 38.;
    let h = (l.len() as f32 * rh).min(rh * 6.);
    if l.is_empty() { ui.text("Rien à faire pour l'instant.", r(c.x, y, c.w, 30.), Font::Text, 13.5, t.muted); y += 34.; }
    else {
        ui.scroll("todos", r(c.x, y, c.w, h), l.len() as f32 * rh, |ui, y0| {
            for (i, d) in l.iter().enumerate() {
                let b = r(c.x, y0 + i as f32 * rh, c.w, rh);
                if i > 0 { ui.filet(b.x + 32., b.y, b.w - 32.); }
                let hot = ui.hot(b);
                ui.check(b.x + 2., b.cy(), d.done, key("tdc", d.id as usize), Act::Todo(d.id));
                let when = match (d.due, d.min) { (Some(x), m) => format!("{}{}", if x == a.now.day && m.is_some() { String::new() } else { x.near(a.now.day) }, m.map(|m| format!(" {:02}:{:02}", m / 60, m % 60)).unwrap_or_default()).trim().to_string(), _ => String::new() };
                let ww = if hot { 34. } else { ui.c.g.measure(&when, Font::Text, 12.) + 6. };
                ui.text(&d.text, r(b.x + 32., b.y, b.w - 40. - ww, b.h), Font::Text, 14., t.ink);
                if hot { ui.icon_btn(r(b.right() - 32., b.y + 4., 30., 30.), ic::TRASH, "Supprimer la tâche", Act::TodoDel(d.id)); }
                else { ui.c.text(&when, r(b.right() - ww, b.y, ww, b.h), if a.late(d) { Font::Strong } else { Font::Text }, 12., if a.late(d) { t.danger } else { t.muted }, Al::R); }
            }
        });
        y += h + S2;
    }
    ui.field(r(c.x, y, c.w, 40.), Some(ic::PLUS), &a.todo, a.focus == Some(Field::Todo), "Dentiste demain 15h", Field::Todo);
    y += 40.;
    if !a.todo.text.trim().is_empty() {
        let q = crate::core::quick::quick(&a.todo.text, a.now);
        if let Some(d) = q.due {
            ui.text(&format!("{}{}", cap(&d.near(a.now.day)), q.min.map(|m| format!(" à {:02}:{:02}, avec un rappel", m / 60, m % 60)).unwrap_or_default()), r(c.x + 4., y + 6., c.w, 18.), Font::Text, 12.5, t.accent_ink);
            y += 24.;
        }
    }
    y + P
}

pub fn agenda(ui: &mut Ui, a: &App, c: R) -> f32 {
    let t = ui.t;
    let mut y = c.y;
    if let Some(w) = &a.weather {
        let b = r(c.x, y, c.w, 134.);
        ui.card(b);
        ui.c.icon(wx_icon(w.code, w.day), b.x + 34., b.y + 36., 38., t.accent_ink);
        ui.text(&format!("{:.0}°", w.temp), r(b.x + 64., b.y + 12., 80., 34.), Font::Title, 30., t.ink);
        let city = a.cfg.city.as_ref().map(|x| x.name.as_str()).unwrap_or("");
        ui.text(&format!("{} · ressenti {:.0}°", wx_label(w.code), w.feels), r(b.x + 64., b.y + 45., b.w - 74., 16.), Font::Text, 12., t.muted);
        ui.c.text(city, r(b.x + 130., b.y + 14., b.w - 142., 18.), Font::Strong, 12.5, t.muted, Al::R);
        let cw = (b.w - 16.) / 6.;
        for (i, (h, temp, code)) in w.hours.iter().take(6).enumerate() {
            let x = b.x + 8. + i as f32 * cw;
            ui.c.text(&format!("{h} h"), r(x, b.y + 72., cw, 14.), Font::Text, 11., t.muted, Al::M);
            ui.c.icon(wx_icon(*code, (7..21).contains(h)), x + cw / 2., b.y + 96., 17., t.ink);
            ui.c.text(&format!("{temp:.0}°"), r(x, b.y + 107., cw, 18.), Font::Strong, 12., t.ink, Al::M);
        }
        y += 134. + S4;
    }
    let m = a.month;
    ui.text(&cap(&format!("{} {}", MONTHS[m.m.max(1) as usize - 1], m.y)), r(c.x + 2., y, 200., 32.), Font::Title, 18., t.ink);
    ui.icon_btn(r(c.right() - 32., y, 32., 32.), ic::CARET_RIGHT, "Mois suivant", Act::Month(1));
    ui.icon_btn(r(c.right() - 66., y, 32., 32.), ic::CARET_LEFT, "Mois précédent", Act::Month(-1));
    if (m.y, m.m) != (a.now.day.y, a.now.day.m) { ui.button(r(c.right() - 178., y, 106., 32.), "Aujourd'hui", None, Kind::Ghost, Act::Day(a.now.day)); }
    y += 32. + S2;
    let cw = c.w / 7.;
    for (i, d) in ["L", "M", "M", "J", "V", "S", "D"].iter().enumerate() { ui.c.text(d, r(c.x + i as f32 * cw, y, cw, 20.), Font::Strong, 11.5, t.muted, Al::M); }
    y += 22.;
    let first = Day { d: 1, ..m };
    let from = first.add(-(first.weekday() as i64));
    let rows = (first.weekday() as u32 + first.month_len()).div_ceil(7);
    for i in 0..rows as i64 * 7 {
        let d = from.add(i);
        let (cx, cy) = (c.x + (i % 7) as f32 * cw + cw / 2., y + (i / 7) as f32 * 36. + 17.);
        let b = r(cx - 16., cy - 16., 32., 32.);
        let (today, sel) = (d == a.now.day, d == a.day);
        let hot = ui.hot(b);
        let h = ui.ease(key("day", i as usize), if hot || sel { 1. } else { 0. });
        ui.c.rect(b, R_CTL, if today { t.accent } else { t.accent_soft.a(h) });
        ui.c.text(&d.d.to_string(), b, if today || sel { Font::Strong } else { Font::Text }, 13.5, if today { t.on_accent } else if d.m == m.m { t.ink } else { t.muted.a(0.55) }, Al::M);
        if a.todos.iter().any(|x| !x.done && x.due == Some(d)) { ui.c.circle(cx, cy + 11.5, 1.9, if today { t.on_accent } else { t.accent }); }
        ui.hit(b, Act::Day(d));
    }
    y += rows as f32 * 36. + S2;
    ui.filet(c.x, y, c.w);
    y += S3;
    let l: Vec<&Todo> = a.open_todos().into_iter().filter(|x| x.due == Some(a.day)).collect();
    ui.text(&cap(&a.day.long()), r(c.x + 2., y, c.w - 90., 22.), Font::Strong, 13.5, t.ink);
    ui.c.text(&format!("Semaine {}", a.day.week()), r(c.right() - 90., y, 88., 22.), Font::Text, 12., t.muted, Al::R);
    y += 26.;
    if l.is_empty() { ui.text("Rien de prévu ce jour-là.", r(c.x + 2., y, c.w, 24.), Font::Text, 13., t.muted); y += 26.; }
    for d in l.iter().take(4) {
        ui.check(c.x + 2., y + 16., d.done, key("agc", d.id as usize), Act::Todo(d.id));
        ui.text(&d.text, r(c.x + 32., y, c.w - 90., 32.), Font::Text, 13.5, t.ink);
        if let Some(m) = d.min { ui.c.text(&format!("{:02}:{:02}", m / 60, m % 60), r(c.right() - 50., y, 48., 32.), Font::Text, 12., t.muted, Al::R); }
        y += 34.;
    }
    y + P - 4.
}

pub fn clip(ui: &mut Ui, a: &App, c: R) -> f32 {
    let t = ui.t;
    let mut y = ui.head(c, "Presse-papiers", "");
    let Some(l) = &a.clips else {
        ui.empty(r(c.x, y, c.w, 130.), ic::CLIPBOARD_TEXT, "L'historique est coupé", "Windows peut garder tes 25 dernières copies");
        ui.button(r(c.cx() - 80., y + 134., 160., 36.), "Ouvrir le réglage", None, Kind::Main, Act::OpenUrl("ms-settings:clipboard".into()));
        return y + 170. + P;
    };
    if l.is_empty() { ui.empty(r(c.x, y, c.w, 130.), ic::CLIPBOARD_TEXT, "Rien de copié", "Ce que tu copies apparaît ici"); return y + 130. + P; }
    ui.icon_btn(r(c.right() - 32., c.y, 32., 32.), ic::TRASH, "Vider l'historique", Act::ClipClear);
    let hs: Vec<f32> = l.iter().map(|x| match x { Clip::Text(s) => if ui.c.g.measure(s.lines().next().unwrap_or(""), Font::Text, 13.) > c.w - 30. || s.lines().count() > 1 { 58. } else { 42. }, Clip::Image(_) => 96. }).collect();
    let total: f32 = hs.iter().map(|h| h + S2).sum();
    let h = total.min(440.);
    ui.scroll("clip", r(c.x, y, c.w, h), total, |ui, y0| {
        let mut yy = y0;
        for (i, x) in l.iter().enumerate() {
            let b = r(c.x, yy, c.w - 8., hs[i]);
            ui.card(b);
            ui.row_bg(key("cl", i), b, false);
            match x {
                Clip::Text(s) => ui.c.clip(r(b.x + 12., b.y + 11., b.w - 24., if b.h > 50. { 34. } else { 20. }), |cv| cv.para(s.trim(), r(b.x + 12., b.y + 11., b.w - 24., 200.), Font::Text, 13., t.ink)),
                Clip::Image(im) => { let k = ((b.h - 16.) / im.h as f32).min((b.w - 16.) / im.w as f32); let im = im.clone(); ui.c.image(&im, r(b.x + 8., b.y + 8., im.w as f32 * k, im.h as f32 * k), R_XS, 1.); }
            }
            ui.hit_tip(b, Act::Clip(i), "Clic : recopier");
            yy += hs[i] + S2;
        }
    });
    y += h;
    y + P
}
