//! Au quotidien : En ce moment, agenda et météo, presse-papiers.
use super::*;
use super::start::hue_of;
use crate::core::{paint::{Paint, Tool}, time::*, weather::deg};

/// Ce qui sonne : arrêter, ou cinq minutes de plus.
pub fn ringing(ui: &mut Ui, a: &App, c: R, y: f32) -> f32 {
    let t = ui.t;
    let Some(l) = &a.ring else { return y };
    let b = r(c.x, y, c.w, 56.);
    ui.c.rect(b, R_CARD, t.warn.a(0.16));
    ui.c.glyph(ic::BELL, b.x + 26., b.cy(), 22., t.warn, Font::Fill);
    let w = if a.sure { 118. } else { 86. };
    ui.text(if a.sure { "Tu es bien levé ?" } else { l }, r(b.x + 48., b.y, b.w - 130. - w, b.h), Font::Strong, 14., t.ink);
    ui.button(r(b.right() - w - 78., b.y + 10., 62., 36.), "5 min", None, Kind::Soft, Act::Snooze);
    ui.button(r(b.right() - w - 10., b.y + 10., w, 36.), if a.sure { "Je suis levé" } else { "Arrêter" }, None, Kind::Main, Act::RingStop);
    y + 56. + S2
}
pub fn media(ui: &mut Ui, a: &App, c: R) -> f32 {
    let t = ui.t;
    let mut y = c.y;
    if let Some(m) = &a.media {
        // deux lecteurs ouverts : lequel commander
        if m.from.len() > 1 {
            let l: Vec<(&str, Option<char>)> = m.from.iter().take(4).map(|x| (x.1.as_str(), None)).collect();
            ui.segments(r(c.x, y, c.w, 34.), "lecteurs", &l, m.from.iter().position(|x| x.0 == m.id).unwrap_or(0), |i| Act::MediaFrom(m.from[i].0.clone()));
            y += 34. + S2;
        }
        let long = m.dur > 1.;
        let b = r(c.x, y, c.w, if long { 198. } else { 164. });
        ui.card(b);
        // la carte prend la couleur de la pochette
        if let Some(k) = a.tint { ui.c.rect(b, R_CARD, k.a(if t.dark { 0.16 } else { 0.18 })); }
        let art = r(b.x + 12., b.y + 12., 100., 100.);
        match &a.art { Some(i) => ui.c.image(i, art, R_CTL - 2., 1.), None => { ui.c.rect(art, R_CTL - 2., t.accent_soft); ui.c.icon(ic::MUSIC_NOTES, art.cx(), art.cy(), 40., t.accent_ink); } }
        ui.hit_tip(art, Act::MediaShow, &format!("Ouvrir {}", m.app));
        let x = art.right() + 14.;
        let w = b.right() - 12. - x;
        ui.text(&m.title, r(x, b.y + 14., w, 22.), Font::Strong, 15., t.ink);
        ui.text(if m.artist.is_empty() { &m.app } else { &m.artist }, r(x, b.y + 36., w, 18.), Font::Text, 13., t.muted);
        let k = r(x, b.y + 66., 40., 40.);
        for (i, icon, tip, d, on) in [(0., ic::SKIP_BACK, "Précédent", -1, m.prev), (2., ic::SKIP_FORWARD, "Suivant", 1, m.next)] {
            let k = r(x + i * 46., k.y + 2., 36., 36.);
            if on { ui.icon_btn_c(k, icon, tip, t.ink, Font::Fill, Act::Media(d)); } else { ui.c.glyph(icon, k.cx(), k.cy(), 20., t.muted.a(0.35), Font::Fill); }
        }
        let k = r(x + 44., k.y, 40., 40.);
        ui.c.rect(k, R_CARD, t.accent);
        ui.icon_btn_c(k, if m.playing { ic::PAUSE } else { ic::PLAY }, if m.playing { "Pause" } else { "Lecture" }, t.on_accent, Font::Fill, Act::Media(0));
        let mut end = b.right() - 10.;
        if let Some(k) = m.repeat { end -= 30.; ui.icon_btn_c(r(end, b.y + 71., 30., 30.), if k == 2 { ic::REPEAT_ONCE } else { ic::REPEAT }, ["Répéter la liste", "Répéter ce morceau", "Ne plus répéter"][k as usize % 3], if k > 0 { t.accent_ink } else { t.muted }, Font::Icon, Act::Media(4 + (k as i32 + 1) % 3)); }
        if let Some(on) = m.shuffle { end -= 30.; ui.icon_btn_c(r(end, b.y + 71., 30., 30.), ic::SHUFFLE, if on { "Remettre dans l'ordre" } else { "Lecture aléatoire" }, if on { t.accent_ink } else { t.muted }, Font::Icon, Act::Media(if on { 2 } else { 3 })); }
        if m.dur > 1. {
            let ty = b.y + 126.;
            ui.text(&clock(m.pos as u32), r(b.x + 14., ty, 44., 20.), Font::Text, 11.5, t.muted);
            ui.c.text(&clock(m.dur as u32), r(b.right() - 58., ty, 44., 20.), Font::Text, 11.5, t.muted, Al::R);
            let k = r(b.x + 56., ty, b.w - 112., 20.);
            if m.seek { ui.slider(k, (m.pos / m.dur).clamp(0., 1.), Sl::Seek); } else { ui.bar(r(k.x, k.cy() - 2., k.w, 4.), m.pos / m.dur, t.accent); }
        }
        // son volume à lui ; à défaut, celui du PC
        let own = a.media_mix().and_then(|i| Some((i, a.audio.mix.get(i)?)));
        let (v, mute, s, act) = match own { Some((i, x)) => (x.vol, x.mute, Sl::Mixer(i), Act::MixMute(i)), None => (a.audio.vol, a.audio.mute, Sl::Volume, Act::Mute) };
        let ky = b.bottom() - 40.;
        let who = if own.is_some() { m.app.as_str() } else { "tout le PC" };
        ui.icon_btn_c(r(b.x + 10., ky, 32., 32.), if mute { ic::SPEAKER_SLASH } else if v < 0.5 { ic::SPEAKER_LOW } else { ic::SPEAKER_HIGH }, &format!("{} : {who}", if mute { "Remettre le son" } else { "Couper le son" }), if mute { t.warn } else { t.ink }, Font::Icon, act);
        ui.slider(r(b.x + 56., ky + 5., b.w - 112., 22.), v, s);
        ui.c.text(&format!("{:.0} %", v * 100.), r(b.right() - 58., ky, 44., 32.), Font::Strong, 12., if mute { t.muted } else { t.ink }, Al::R);
        y += b.h + S2;
    } else { ui.empty(r(c.x, y, c.w, 120.), ic::MUSIC_NOTES, "Rien ne joue", "Lance un morceau, il s'affiche ici"); y += 120. + S2; }
    {
        let b = r(c.x, y, c.w, 52.);
        ui.card(b);
        ui.c.glyph(ic::SPOTIFY_LOGO, b.x + 26., b.cy(), 21., t.accent_ink, Font::Fill);
        let (mut x, end) = (b.x + 48., b.right() - 48.);
        for (i, p) in a.cfg.playlists.iter().enumerate() {
            let w = ui.button_w(&p.name, false).min(150.);
            if x + w > end { break; }
            ui.button(r(x, b.y + 9., w, 34.), &p.name, None, Kind::Soft, Act::Playlist(i));
            x += w + 6.;
        }
        if a.cfg.playlists.is_empty() { ui.text("Épingle tes playlists", r(x, b.y, end - x, b.h), Font::Text, 13., t.muted); }
        ui.icon_btn(r(b.right() - 44., b.y + 9., 34., 34.), ic::PLUS, "Épingler le lien Spotify copié", Act::PlaylistAdd);
        y += 52. + S2;
    }
    y + P - S2
}
pub fn todos(ui: &mut Ui, a: &App, c: R) -> f32 {
    let t = ui.t;
    let l = a.open_todos();
    let done = a.done_today();
    let mut y = ui.head(c, "Tâches", &if done.is_empty() { cap(&a.now.day.long()) } else { format!("{} faite{} aujourd'hui", done.len(), if done.len() > 1 { "s" } else { "" }) });
    ui.field(r(c.x, y, c.w - 44., 40.), Some(ic::PLUS), &a.todo, a.focus == Some(Field::Todo), if a.todo_edit.is_some() { "Modifier la tâche" } else { "Dentiste demain 15h" }, Field::Todo);
    let n = crate::core::quick::prio(&a.todo.text).1;
    flag(ui, r(c.right() - 38., y + 1., 38., 38.), n, ["Priorité : normale", "Priorité : importante", "Priorité : urgente"][n as usize], Act::TodoMark);
    if !done.is_empty() { ui.icon_btn(r(c.right() - 32., c.y, 32., 32.), ic::BROOM, "Effacer les tâches terminées", Act::TodoSweep); }
    y += 40.;
    if !a.todo.text.trim().is_empty() {
        let (q, rule) = crate::core::quick::every(&a.todo.text, a.now);
        if let Some(x) = crate::core::alarm::parse_alarm(&a.todo.text, a.now) { ui.text(&format!("Réveil à {:02}:{:02} · {}", x.min / 60, x.min % 60, x.label().to_lowercase()), r(c.x + 4., y + 6., c.w, 18.), Font::Text, 12.5, t.accent_ink); y += 24.; }
        else if let Some(d) = q.due {
            ui.text(&format!("{}{}{}", cap(&d.near(a.now.day)), q.min.map(|m| format!(" à {:02}:{:02}, avec un rappel", m / 60, m % 60)).unwrap_or_default(), if rule.is_empty() { "" } else { ", puis la suivante une fois faite" }), r(c.x + 4., y + 6., c.w, 18.), Font::Text, 12.5, t.accent_ink);
            y += 24.;
        }
    }
    y += S2;
    if l.is_empty() && done.is_empty() { ui.empty(r(c.x, y, c.w, 120.), ic::CHECK_SQUARE, "Rien à faire", "Écris une tâche, puis Entrée"); return y + 120. + P; }
    let rh = 40.;
    // celles du jour restent en bas, pour en décocher une
    let n = l.len() + done.len();
    let h = n.min(9) as f32 * rh;
    ui.card(r(c.x, y, c.w, h));
    ui.scroll("todos", r(c.x, y, c.w, h), n as f32 * rh, |ui, y0| for (i, d) in l.iter().chain(&done).enumerate() {
        let b = r(c.x, y0 + i as f32 * rh, c.w, rh);
        if i > 0 { ui.filet(b.x + 44., b.y, b.w - 44. - S3); }
        let hot = ui.hot(b);
        ui.check(b.x + 13., b.cy(), d.done, key("tdc", d.id as usize), Act::Todo(d.id));
        let when = if d.done { String::new() } else { d.when(a.now.day) };
        let pick = !d.done && a.todo_pick == Some(d.id);
        let ww = if pick { 106. } else if d.done { if hot { 38. } else { 4. } } else if hot { 70. } else { ui.c.g.measure(&when, Font::Text, 12.) + 46. };
        let up = !d.done && d.prio > 0;
        let tx = b.x + 46.;
        if a.todo_edit == Some(d.id) { ui.c.rect(b.pad(3., 3.), R_CTL, t.accent_soft); }
        ui.text(&d.text, r(tx, b.y, b.right() - ww - 4. - tx, b.h), if up { Font::Strong } else { Font::Text }, 14., if d.done { t.muted } else { t.ink });
        ui.hit_tip(r(b.x + 42., b.y, b.w - ww - 44., b.h), if d.done { Act::None } else { Act::TodoEdit(d.id) }, if d.done { "" } else { "Modifier ; clic droit : priorité" });
        if up { ui.prio(b.x + 33., b.cy() - 9., d.prio, if a.todo_edit == Some(d.id) { t.accent_soft } else { t.surface }); }
        if pick {
            for (n, tip) in ["Normale", "Importante", "Urgente"].iter().enumerate() {
                let k = r(b.right() - 102. + n as f32 * 33., b.y + 5., 30., 30.);
                if d.prio == n as u8 { ui.c.rect(k, R_CTL, t.sunk); }
                flag(ui, k, n as u8, tip, Act::TodoPrio(d.id, n as u8));
            }
            continue;
        }
        if !d.done { flag(ui, r(b.right() - 36., b.y + 5., 30., 30.), d.prio, "Choisir la priorité", Act::TodoPick(d.id)); }
        if hot { ui.icon_btn(r(b.right() - if d.done { 36. } else { 68. }, b.y + 5., 30., 30.), ic::TRASH, "Supprimer la tâche", Act::TodoDel(d.id)); }
        else if !d.done { ui.c.text(&when, r(b.right() - ww - 2., b.y, ww - 40., b.h), if a.late(d) { Font::Strong } else { Font::Text }, 12., if a.late(d) { t.danger } else { t.muted }, Al::R); }
    });
    y + h + P
}

/// Drapeau de priorité : au trait si normale, plein et en couleur sinon.
fn flag(ui: &mut Ui, b: R, n: u8, tip: &str, act: Act) {
    let (col, f) = if n > 0 { (theme::prio(n).0, Font::Fill) } else { (ui.t.muted.a(0.7), Font::Icon) };
    ui.icon_btn_c(b, ic::FLAG, tip, col, f, act);
}

/// Matchs de tes équipes ce jour-là, et leur heure d'ici.
fn matches(a: &App, d: Day) -> Vec<(&crate::core::foot::Follow, &crate::core::foot::Match, u32)> {
    let near = |s: i64| (s / 86400 - d.num()).abs() < 2; // l'heure d'ici n'est calculée que pour les jours voisins
    let mut l: Vec<_> = a.foot.iter().flat_map(|f| f.next.iter().chain(&f.past).map(move |m| (f, m))).filter(|x| near(x.1.start) && x.1.state != crate::core::foot::State::Off).filter_map(|(f, m)| { let (on, at) = crate::sys::shell::local(m.start); (on == d).then_some((f, m, at)) }).collect();
    l.sort_by_key(|x| x.1.start);
    l.dedup_by_key(|x| x.1.id.clone());
    l
}
pub fn agenda(ui: &mut Ui, a: &App, c: R) -> f32 {
    let t = ui.t;
    let mut y = c.y;
    // la météo laisse sa place aux options de l'événement qu'on écrit
    let writing = a.cal_edit.is_some() || !a.plan.text.trim().is_empty();
    if let Some(w) = a.weather.as_ref().filter(|_| !writing) {
        let b = r(c.x, y, c.w, 134.);
        ui.card(b);
        ui.row_bg(key("wx", 0), b, false);
        ui.c.tinted(wx_icon(w.code, w.day), b.x + 34., b.y + 36., 38., &wx_tint(w.code, w.day), t.ink.a(0.8));
        ui.text(&deg(w.temp), r(b.x + 64., b.y + 12., 80., 34.), Font::Title, 30., t.ink);
        let city = a.cfg.city.as_ref().map(|x| x.name.as_str()).unwrap_or("");
        ui.text(&format!("{} · ressenti {}", wx_label(w.code), deg(w.feels)), r(b.x + 64., b.y + 45., b.w - 74., 16.), Font::Text, 12., t.muted);
        ui.c.text(city, r(b.x + 130., b.y + 14., b.w - 158., 18.), Font::Strong, 12.5, t.muted, Al::R);
        ui.c.icon(ic::CARET_RIGHT, b.right() - 17., b.y + 23.5, 13., t.muted);
        ui.hit_tip(b, Act::Open(Panel::Weather), "Toute la météo");
        let cw = (b.w - 16.) / 6.;
        for (i, h) in w.hours.iter().take(6).enumerate() {
            let x = b.x + 8. + i as f32 * cw;
            ui.c.text(&format!("{} h", h.h), r(x, b.y + 72., cw, 14.), Font::Text, 11., t.muted, Al::M);
            let (code, day) = (h.code, h.light);
            ui.c.tinted(wx_icon(code, day), x + cw / 2., b.y + 96., 18., &wx_tint(code, day), t.ink.a(0.8));
            ui.c.text(&deg(h.temp), r(x, b.y + 107., cw, 18.), Font::Strong, 12., t.ink, Al::M);
        }
        y += 134. + S4;
    }
    // jours comptés, le plus proche d'abord
    if !writing {
        let mut l: Vec<_> = a.cfg.counts.values().filter(|x| x.1.num() >= a.now.day.num()).collect();
        l.sort_by_key(|x| x.1);
        for (s, d) in l.iter().take(2) {
            let b = r(c.x, y - S2, c.w, 30.);
            ui.row_bg(key(s, 8), b, false);
            ui.c.icon(ic::HOURGLASS, b.x + 12., b.cy(), 16., t.accent_ink);
            ui.text(s, r(b.x + 28., b.y, b.w - 140., b.h), Font::Strong, 13., t.ink);
            let n = d.num() - a.now.day.num();
            ui.c.text(&match n { 0 => "aujourd'hui".into(), 1 => "demain".into(), _ => format!("dans {n} jours") }, r(b.right() - 114., b.y, 108., b.h), Font::Text, 12.5, t.muted, Al::R);
            ui.hit(b, Act::Day(*d));
            y += 30.;
        }
    }
    let m = a.month;
    ui.text(&cap(&format!("{} {}", MONTHS[m.m.max(1) as usize - 1], m.y)), r(c.x + 2., y, 150., 32.), Font::Title, 18., t.ink);
    ui.icon_btn(r(c.right() - 32., y, 32., 32.), ic::CARET_RIGHT, "Mois suivant", Act::Month(1));
    ui.icon_btn(r(c.right() - 66., y, 32., 32.), ic::CARET_LEFT, "Mois précédent", Act::Month(-1));
    ui.icon_btn(r(c.right() - 100., y, 32., 32.), ic::GEAR_SIX, "Calendriers", Act::Open(Panel::Calendars));
    if (m.y, m.m) != (a.now.day.y, a.now.day.m) { ui.button(r(c.right() - 192., y, 92., 32.), "Aujourd'hui", None, Kind::Ghost, Act::Day(a.now.day)); }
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
        // un point par calendrier qui a quelque chose ce jour-là, trois au plus
        let mut dots: Vec<C> = if a.todos.iter().any(|x| !x.done && x.due == Some(d)) { vec![t.accent] } else { vec![] };
        for e in a.cal.events.iter().filter(|e| e.on(d)) { let k = parse(&e.color).unwrap_or(t.accent); if !dots.contains(&k) && dots.len() < 3 { dots.push(k); } }
        if dots.len() < 3 && !matches(a, d).is_empty() { dots.push(t.mint); }
        for (n, k) in dots.iter().enumerate() { ui.c.circle(cx + (n as f32 - (dots.len() - 1) as f32 / 2.) * 5.5, cy + 11.5, 1.9, if today { t.on_accent } else { *k }); }
        ui.hit(b, Act::Day(d));
    }
    y += rows as f32 * 36. + S2;
    ui.filet(c.x, y, c.w);
    y += S3;
    let l: Vec<&Todo> = a.open_todos().into_iter().filter(|x| x.due == Some(a.day)).collect();
    ui.text(&cap(&a.day.long()), r(c.x + 2., y, c.w - 90., 22.), Font::Strong, 13.5, t.ink);
    ui.c.text(&format!("Semaine {}", a.day.week()), r(c.right() - 90., y, 88., 22.), Font::Text, 12., t.muted, Al::R);
    y += 26.;
    let ev: Vec<_> = a.cal.events.iter().filter(|e| e.on(a.day)).collect();
    let games = matches(a, a.day);
    let n = l.len() + ev.len() + games.len();
    if n == 0 { ui.text("Rien de prévu ce jour-là.", r(c.x + 2., y, c.w, 24.), Font::Text, 13., t.muted); y += 28.; }
    else {
        let h = n.min(4) as f32 * 34.;
        ui.scroll("agd", r(c.x, y, c.w, h), n as f32 * 34., |ui, mut y| {
            for e in &ev {
                let b = r(c.x, y, c.w, 34.);
                let hot = ui.hot(b);
                ui.c.rect(r(c.x + 10., y + 8., 4., 18.), 2., parse(&e.color).unwrap_or(t.accent));
                let when = match e.min { Some(m) if e.day == a.day => format!("{:02}:{:02}", m / 60, m % 60), Some(_) => "suite".into(), None => "journée".into() };
                ui.text(&if e.place.is_empty() { e.title.clone() } else { format!("{} · {}", e.title, e.place) }, r(c.x + 32., y, c.w - 100., 34.), Font::Text, 13.5, if a.cfg.event(e.key()).1 { t.muted } else { t.ink });
                if !e.href.is_empty() { ui.hit_tip(b, Act::CalEdit(Some(Box::new((*e).clone()))), "Modifier ; clic droit : supprimer"); }
                if hot && !e.href.is_empty() && !e.repeats { ui.icon_btn(r(c.right() - 38., y + 2., 30., 30.), ic::TRASH, "Supprimer de l'agenda", Act::CalDelete(e.href.clone())); }
                else { ui.c.text(&when, r(c.right() - 66., y, 58., 34.), Font::Text, 12., t.muted, Al::R); }
                y += 34.;
            }
            for (f, m, at) in &games {
                let b = r(c.x, y, c.w, 34.);
                ui.row_bg(key(&m.id, 0), b, false);
                match a.crests.get(&f.team.id) { Some(i) => ui.c.image(i, r(c.x + 3., y + 8., 18., 18.), 0., 1.), None => ui.c.icon(ic::SOCCER_BALL, c.x + 12., y + 17., 17., t.mint) }
                let (x, z) = if m.home { (&f.team.name, &m.opp) } else { (&m.opp, &f.team.name) };
                ui.text(&format!("{x} – {z}"), r(c.x + 32., y, c.w - 100., 34.), Font::Text, 13.5, t.ink);
                let s = match m.score.filter(|_| !a.secret(m)) { Some((u, v)) => if m.home { format!("{u} – {v}") } else { format!("{v} – {u}") }, None if !m.timed => "à fixer".into(), None => format!("{:02}:{:02}", at / 60, at % 60) };
                ui.c.text(&s, r(c.right() - 66., y, 58., 34.), Font::Text, 12., t.muted, Al::R);
                ui.hit_tip(b, Act::Open(Panel::Foot), &m.comp);
                y += 34.;
            }
            for d in &l {
                ui.check(c.x + 2., y + 17., d.done, key("agc", d.id as usize), Act::Todo(d.id));
                ui.text(&d.text, r(c.x + 32., y, c.w - 100., 34.), Font::Text, 13.5, t.ink);
                if let Some(m) = d.min { ui.c.text(&format!("{:02}:{:02}", m / 60, m % 60), r(c.right() - 66., y, 58., 34.), Font::Text, 12., t.muted, Al::R); }
                y += 34.;
            }
        });
        y += h + S2;
    }
    if let Some(e) = &a.cal_edit {
        ui.text(&if e.repeats { "Toute la série : titre et heure".into() } else { format!("Modifier « {} »", e.title) }, r(c.x + 4., y, c.w - 100., 28.), Font::Strong, 12.5, t.accent_ink);
        ui.button(r(c.right() - 88., y, 88., 28.), "Annuler", None, Kind::Ghost, Act::CalEdit(None));
        y += 32.;
    }
    let hint = if a.cal.cals.iter().any(|c| c.on) { "iCloud : « Yoga lundi 19h »" } else { "« Yoga lundi 19h »" };
    ui.field(r(c.x, y, c.w, 38.), Some(if a.cal_edit.is_some() { ic::PENCIL_SIMPLE } else { ic::PLUS }), &a.plan, a.focus == Some(Field::Plan), hint, Field::Plan);
    y += 38.;
    if writing {
        use crate::core::ical::REMIND;
        let (rule, remind, quiet) = a.plan_opt;
        y += S2;
        for (name, k, l, cur, act) in [("Répéter", "prep", ["Non", "Jour", "Sem.", "Mois", "An"], rule, Act::PlanRule as fn(usize) -> Act), ("Rappel", "prap", ["Non", "Pile", "10 min", "1 h", "Veille"], REMIND.iter().position(|x| *x == remind).unwrap_or(2), Act::PlanRemind)] {
            ui.text(name, r(c.x + 4., y, 60., 32.), Font::Strong, 12.5, t.muted);
            ui.segments(r(c.x + 64., y, c.w - 64., 32.), k, &l.map(|x| (x, None)), cur, act);
            y += 32. + 6.;
        }
        ui.text("Le montrer sur la barre avant l'heure", r(c.x + 4., y, c.w - 60., 32.), Font::Text, 13., t.ink);
        ui.toggle(c.right() - 4., y + 16., !quiet, "planq", Act::PlanQuiet);
        y += 32. + 4.;
        ui.text("Compter les jours dans la barre", r(c.x + 4., y, c.w - 60., 32.), Font::Text, 13., t.ink);
        ui.toggle(c.right() - 4., y + 16., a.plan_count, "planc", Act::PlanCount);
        y += 32.;
    }
    if !a.cal.error.is_empty() { ui.text(&a.cal.error, r(c.x + 4., y + 5., c.w - 8., 18.), Font::Text, 12., t.danger); y += 22.; }
    y + P
}

/// État de l'enregistrement, sous la note ou le dessin.
fn saved(a: &App, t: Theme) -> (&str, C) {
    if !a.note_error.is_empty() { (&a.note_error, t.danger) } else if a.note_busy { ("Claude relit ta note…", t.accent_ink) } else if a.note_dirty { ("Enregistrement…", t.muted) } else if !a.note_info.is_empty() { (a.note_info, t.muted) } else { ("Enregistré", t.muted) }
}
/// Couleurs du crayon, puis la teinte libre.
const INKS: [(u32, &str); 12] = [(0x141414, "Noir"), (0x8E8A86, "Gris"), (0xE5484D, "Rouge"), (0xF5822A, "Orange"), (0xF7D348, "Jaune"), (0x36B25B, "Vert"), (0x2BC4D9, "Cyan"), (0x3478F6, "Bleu"), (0x9B5DE5, "Violet"), (0xF272A8, "Rose"), (0xA0623F, "Marron"), (0xFFB59E, "Pêche")];
fn drawing(ui: &mut Ui, a: &App, p: &Paint, c: R) -> f32 {
    let t = ui.t;
    let mut y = c.y;
    let tools = [(Tool::Brush, ic::PAINT_BRUSH, "Pinceau (B)"), (Tool::Eraser, ic::ERASER, "Gomme (E)"), (Tool::Fill, ic::PAINT_BUCKET, "Remplir une zone (G)"), (Tool::Pick, ic::EYEDROPPER, "Prendre une couleur du dessin (I)"),
        (Tool::Line, ic::LINE_SEGMENT, "Trait droit (L), Maj : à 45°"), (Tool::Rect, ic::RECTANGLE, "Rectangle (R), Maj : carré"), (Tool::Ellipse, ic::CIRCLE, "Ellipse (O), Maj : cercle")];
    for (i, (k, icon, tip)) in tools.into_iter().enumerate() {
        let b = r(c.x + i as f32 * 38., y, 34., 34.);
        let on = a.pen.tool == k;
        if on { ui.c.rect(b, R_CTL, t.accent); }
        ui.icon_btn_c(b, icon, tip, if on { t.on_accent } else { t.ink }, if on { Font::Fill } else { Font::Icon }, Act::Tool(k));
    }
    for (i, tip) in ["Trait fin", "Trait moyen", "Trait épais"].into_iter().enumerate() {
        let b = r(c.x + 290. + i as f32 * 34., y, 32., 34.);
        if a.pen.size == i { ui.c.rect(b, R_CTL, t.accent_soft); }
        ui.c.circle(b.cx(), b.cy(), [2., 4.5, 8.][i], t.ink);
        ui.hit_tip(b, Act::PenSize(i), tip);
    }
    let can = p.can();
    for (i, (icon, tip, on, act)) in [(ic::ARROW_U_UP_LEFT, "Annuler (Ctrl+Z)", can.0, Act::Undo(true)), (ic::ARROW_U_UP_RIGHT, "Rétablir (Ctrl+Y)", can.1, Act::Undo(false)), (ic::BROOM, "Tout effacer", true, Act::Wipe)].into_iter().enumerate() {
        ui.icon_btn_c(r(c.right() - 110. + i as f32 * 38., y, 34., 34.), icon, tip, if on { t.ink } else { t.ink.a(0.3) }, Font::Icon, if on { act } else { Act::None });
    }
    y += 34. + S2;
    let inks = !matches!(a.pen.tool, Tool::Eraser | Tool::Pick);
    for (i, (h, name)) in INKS.into_iter().enumerate() {
        let b = r(c.x + i as f32 * 28., y, 28., 28.);
        let k = if ui.hot(b) { 1.14 } else { 1. };
        let k = ui.spring(key("ink", i), k, 32., 0.3);
        ui.c.circle(b.cx(), b.cy(), 9.5 * k, hex(h));
        if inks && a.pen.color == h { ui.c.ring(b.cx(), b.cy(), 12.2, 2., 1., t.ink, t.ink); }
        ui.hit_tip(b, Act::Ink(h), name);
    }
    let b = r(c.x + 12. * 28. + S3, y + 2., c.w - 12. * 28. - S3, 24.);
    let hs: Vec<C> = (0..13).map(|i| hsl(i as f32 / 12., 0.78, 0.52)).collect();
    ui.c.ramp(r(b.x, b.y + 5., b.w, 14.), 7., &hs);
    if inks && !INKS.iter().any(|x| x.0 == a.pen.color) {
        let x = b.x + 9. + (b.w - 18.) * hue_of(hex(a.pen.color));
        ui.c.circle(x, b.cy(), 10., t.surface);
        ui.c.circle(x, b.cy(), 7.5, hex(a.pen.color));
    }
    ui.hit_tip(b, Act::Slide(Sl::Ink), "Une autre couleur");
    y += 28. + S3;
    // la feuille garde ses proportions
    let k = (c.w / p.w as f32).min(520. / p.h as f32);
    let b = r(c.x + (c.w - p.w as f32 * k) / 2., y, p.w as f32 * k, p.h as f32 * k);
    if let Some(i) = &a.paint_img { ui.c.image(i, b, R_CARD, 1.); }
    ui.c.stroke(b, R_CARD, t.line, 1.);
    ui.hit(b, Act::Canvas);
    y += b.h + S2;
    let (s, col) = saved(a, t);
    ui.text(s, r(c.x + 4., y, c.w - 8., 20.), Font::Text, 12.5, col);
    y + 20. + S3
}
/// Pense-bête : le curseur est prêt, le texte reste là tant qu'on ne l'efface pas.
pub fn postit(ui: &mut Ui, a: &App, c: R) -> f32 {
    let c = r(c.x - 4., c.y - 4., c.w + 8., 0.);
    ui.area(r(c.x, c.y, c.w, 190.), &a.postit, a.focus == Some(Field::Postit), "Écris, c'est gardé tout seul.", Field::Postit);
    let mut y = c.y + 190. + S2;
    let empty = a.postit.text.trim().is_empty();
    if !empty {
        let t = ui.t;
        let w = ui.button_w("Mettre au clair", true);
        let (s, col) = if a.note_busy { ("Claude relit…", t.accent_ink) } else if !a.note_error.is_empty() { (a.note_error.as_str(), t.danger) } else { (a.note_info, t.muted) };
        ui.text(s, r(c.x + 4., y, c.w - w - 12., 34.), Font::Text, 12.5, col);
        ui.button(r(c.right() - w, y, w, 34.), "Mettre au clair", Some(ic::SPARKLE), Kind::Soft, if a.note_busy { Act::None } else { Act::NoteClear });
        y += 34. + 6.;
    }
    ui.button(r(c.x, y, 96., 32.), "Mes notes", None, Kind::Ghost, Act::Open(Panel::Notes));
    if !empty {
        ui.icon_btn(r(c.right() - 70., y, 32., 32.), ic::TRASH, "Effacer", Act::PostitClear);
        ui.button(r(c.right() - 74. - 118., y, 118., 32.), "Garder en note", None, Kind::Ghost, Act::PostitKeep);
    }
    ui.icon_btn(r(c.right() - 32., y, 32., 32.), ic::PAINT_BRUSH, "Dessiner", Act::NoteSwap);
    y + 32. + S3
}
pub fn notes(ui: &mut Ui, a: &App, c: R) -> f32 {
    let t = ui.t;
    let mut y = c.y;
    if let Some(n) = &a.note {
        ui.icon_btn(r(c.x - 4., y + 3., 32., 32.), ic::CARET_LEFT, "Toutes les notes", Act::NoteBack);
        ui.field(r(c.x + 36., y, c.w - 36. - 112., 38.), None, &a.note_title, a.focus == Some(Field::NoteTitle), "Titre", Field::NoteTitle);
        let (icon, tip) = if n.art.is_some() { (ic::NOTE_PENCIL, "Revenir au texte") } else { (ic::PAINT_BRUSH, "Dessiner") };
        ui.icon_btn(r(c.right() - 106., y + 3., 32., 32.), icon, tip, Act::NoteSwap);
        ui.icon_btn(r(c.right() - 70., y + 3., 32., 32.), ic::FOLDER_OPEN, "Montrer dans son dossier", Act::Reveal(n.path.to_string_lossy().into()));
        ui.icon_btn(r(c.right() - 34., y + 3., 32., 32.), ic::TRASH, "Mettre à la corbeille", Act::NoteDel(n.path.clone()));
        y += 38. + S3;
        if let (Some(_), Some(p)) = (&n.art, &a.paint) { return drawing(ui, a, p, r(c.x, y, c.w, 0.)); }
        ui.area(r(c.x, y, c.w, 300.), &a.note_text, a.focus == Some(Field::Note), "Écris ici. C'est enregistré tout seul.", Field::Note);
        y += 300. + S2;
        let (s, col) = saved(a, t);
        ui.text(s, r(c.x + 4., y, c.w - 160., 32.), Font::Text, 12.5, col);
        ui.button(r(c.right() - 150., y, 150., 32.), "Mettre au clair", Some(ic::SPARKLE), Kind::Soft, Act::NoteClear);
        return y + 32. + S3;
    }
    ui.icon_btn(r(c.x - 4., c.y, 32., 32.), ic::CARET_LEFT, "Pense-bête", Act::Open(Panel::Postit));
    y = ui.head(r(c.x + 34., y, c.w, 0.), "Notes", "");
    ui.icon_btn(r(c.right() - 68., c.y, 32., 32.), ic::PAINT_BRUSH, "Nouveau dessin", Act::NoteDraw);
    ui.icon_btn(r(c.right() - 32., c.y, 32., 32.), ic::PLUS, "Nouvelle note", Act::NoteNew);
    if a.notes.is_empty() { ui.empty(r(c.x, y, c.w, 150.), ic::NOTE, "Aucune note ici", "Tes notes et tes dessins s'affichent ici"); y += 150.; }
    else {
        let n = a.notes.len();
        let b = r(c.x, y, c.w, n.min(6) as f32 * 56.);
        ui.card(b);
        ui.scroll("notes", b, n as f32 * 56., |ui, y0| for (i, x) in a.notes.iter().enumerate() {
            let k = r(b.x + 2., y0 + i as f32 * 56. + 1., b.w - 8., 54.);
            ui.row_bg(key("note", i), k, false);
            ui.text(&x.title, r(k.x + 14., k.y + 8., k.w - 130., 20.), Font::Strong, 14., t.ink);
            let dx = if crate::sys::notes::drawn(&x.path) { ui.c.icon(ic::PAINT_BRUSH, k.x + 21., k.y + 37., 13., t.muted); 18. } else { 0. };
            ui.text(&x.start, r(k.x + 14. + dx, k.y + 28., k.w - 28. - dx, 18.), Font::Text, 12.5, t.muted);
            let d = crate::sys::shell::local(x.at.duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)).0;
            ui.c.text(&cap(&d.near(a.now.day)), r(k.right() - 120., k.y + 8., 108., 20.), Font::Text, 12., t.muted, Al::R);
            ui.hit(k, Act::NoteOpen(x.path.clone()));
        });
        y += b.h;
    }
    if !a.note_error.is_empty() { ui.text(&a.note_error, r(c.x + 4., y + S2, c.w, 18.), Font::Text, 12.5, t.danger); y += 26.; }
    y = ui.section(c.x, y + S4, c.w, "Où ils sont enregistrés");
    let b = r(c.x, y, c.w, 2. * 50.);
    ui.card(b);
    for (i, (l, d, art)) in [("Notes", a.cfg.notes_dir(), false), ("Dessins", a.cfg.draw_dir(), true)].into_iter().enumerate() {
        let k = r(b.x, b.y + i as f32 * 50., b.w, 50.);
        if i > 0 { ui.filet(k.x + S4, k.y, k.w - 2. * S4); }
        let w = ui.button_w("Changer", false);
        ui.text(l, r(k.x + S4, k.y + 6., k.w - w - 40., 20.), Font::Strong, 13.5, t.ink);
        ui.text(&crate::core::config::short(&d), r(k.x + S4, k.y + 26., k.w - w - 40., 16.), Font::Text, 12., t.muted);
        ui.hit_tip(r(k.x, k.y, k.w - w - 20., k.h), Act::Run(d.to_string_lossy().into()), "Ouvrir le dossier");
        ui.button(r(k.right() - w - 8., k.cy() - 17., w, 34.), "Changer", None, Kind::Soft, Act::NoteDir(art));
    }
    y = b.bottom() + S2;
    ui.text("Ceux déjà enregistrés ne sont pas déplacés.", r(c.x + 2., y, c.w, 20.), Font::Text, 12., t.muted);
    y + 20. + P
}

pub fn calendars(ui: &mut Ui, a: &App, c: R) -> f32 {
    let t = ui.t;
    let s = &a.cal;
    let mut y = ui.head(r(c.x + 38., c.y, c.w - 40., 0.), "Calendriers", "");
    ui.icon_btn(r(c.x - 4., c.y, 32., 32.), ic::CARET_LEFT, "Retour à l'agenda", Act::Open(Panel::Agenda));
    y = ui.section(c.x, y, c.w, "iCloud");
    if s.user.is_empty() {
        ui.c.para("Il faut un « mot de passe pour app », créé sur le site d'Apple. Il est chiffré par Windows et reste sur ce PC.", r(c.x, y, c.w, 54.), Font::Text, 12.5, t.muted);
        y += 54.;
        ui.field(r(c.x, y, c.w, 38.), Some(ic::USER), &a.user, a.focus == Some(Field::User), "Identifiant Apple", Field::User);
        y += 38. + S2;
        let hidden = a.pass.hidden();
        ui.field(r(c.x, y, c.w, 38.), Some(ic::LOCK), &hidden, a.focus == Some(Field::Pass), "Mot de passe pour app", Field::Pass);
        y += 38. + S3;
        let w = (c.w - S2) / 2.;
        ui.button(r(c.x, y, w, 36.), "Créer sur Apple", None, Kind::Soft, Act::OpenUrl("https://account.apple.com/account/manage".into()));
        ui.button(r(c.x + w + S2, y, w, 36.), if a.cal_busy { "Connexion…" } else { "Relier" }, None, Kind::Main, if a.cal_busy { Act::None } else { Act::CalLogin });
        y += 36. + S2;
    } else {
        let n = s.cals.len().min(6);
        let b = r(c.x, y, c.w, n as f32 * 42.);
        ui.card(b);
        ui.scroll("cals", b, s.cals.len() as f32 * 42., |ui, y0| for (i, k) in s.cals.iter().enumerate() {
            let b = r(c.x, y0 + i as f32 * 42., c.w - 4., 42.);
            if i > 0 { ui.filet(b.x + S4, b.y, b.w - 2. * S4); }
            ui.c.circle(b.x + 22., b.cy(), 6., parse(&k.color).unwrap_or(t.accent));
            ui.text(&k.name, r(b.x + 40., b.y, b.w - 110., b.h), Font::Strong, 13.5, t.ink);
            ui.toggle(b.right() - S3, b.cy(), k.on, &k.url, Act::CalToggle(k.url.clone()));
        });
        y += b.h + S2;
        ui.text(&s.user, r(c.x + 2., y, c.w - 130., 32.), Font::Text, 12.5, t.muted);
        ui.button(r(c.right() - 116., y, 116., 32.), "Déconnecter", None, Kind::Ghost, Act::CalLogout);
        y += 32. + S2;
    }
    y = ui.section(c.x, y + S2, c.w, "Autres calendriers");
    for f in &a.cfg.feeds {
        let b = r(c.x, y, c.w, 36.);
        ui.c.circle(b.x + 12., b.cy(), 6., parse(&f.color).unwrap_or(t.accent));
        ui.text(s.feeds.iter().find(|x| x.0 == f.url).map(|x| x.1.as_str()).unwrap_or("Lecture…"), r(b.x + 28., b.y, b.w - 70., b.h), Font::Text, 13.5, t.ink);
        ui.icon_btn(r(b.right() - 32., b.y + 2., 32., 32.), ic::TRASH, "Retirer ce calendrier", Act::FeedDel(f.url.clone()));
        y += 36.;
    }
    ui.field(r(c.x, y, c.w, 38.), Some(ic::LINK), &a.feed, a.focus == Some(Field::Feed), "Lien .ics (Google, Outlook…)", Field::Feed);
    y += 38.;
    if !s.error.is_empty() { ui.c.para(&s.error, r(c.x + 2., y + S2, c.w, 36.), Font::Strong, 12.5, t.danger); y += 40.; }
    y + P
}

pub fn clip(ui: &mut Ui, a: &App, c: R) -> f32 {
    let t = ui.t;
    let mut y = ui.head(c, "Presse-papiers", "");
    let Some(l) = &a.clips else {
        ui.empty(r(c.x, y, c.w, 130.), ic::CLIPBOARD_TEXT, "L'historique est coupé", "Windows peut garder tes 25 dernières copies");
        ui.button(r(c.cx() - 80., y + 134., 160., 36.), "Ouvrir le réglage", None, Kind::Main, Act::OpenUrl("ms-settings:clipboard".into()));
        return y + 170. + P;
    };
    let kept = a.cfg.clips.as_deref().unwrap_or(&[]);
    if !kept.is_empty() {
        let h = kept.len().min(4) as f32 * 40.;
        ui.card(r(c.x, y, c.w, h));
        ui.scroll("kept", r(c.x, y, c.w, h), kept.len() as f32 * 40., |ui, y0| for (i, s) in kept.iter().enumerate() {
            let b = r(c.x, y0 + i as f32 * 40., c.w - 6., 40.);
            if i > 0 { ui.filet(b.x + 40., b.y, b.w - 52.); }
            ui.row_bg(key("kept", i), b.pad(3., 2.), false);
            ui.c.glyph(ic::PUSH_PIN, b.x + 22., b.cy(), 16., t.accent_ink, Font::Fill);
            ui.text(s.trim().lines().next().unwrap_or(""), r(b.x + 42., b.y, b.w - 84., b.h), Font::Text, 13.5, t.ink);
            ui.hit_tip(b, Act::ClipKept(i), "Clic : recopier");
            ui.icon_btn(r(b.right() - 38., b.y + 4., 32., 32.), ic::PUSH_PIN_SLASH, "Ne plus garder", Act::ClipUnpin(i));
        });
        y += h + S2;
    }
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
            if ui.hot(b) {
                let k = r(b.right() - 36., b.y + 5., 32., 32.);
                ui.c.rect(r(k.x - 38., k.y, 74., 32.), R_CTL, t.surface);
                ui.icon_btn(k, ic::TRASH, "Effacer celui-ci", Act::ClipDel(i));
                if matches!(x, Clip::Text(_)) { ui.icon_btn(r(k.x - 36., k.y, 32., 32.), ic::PUSH_PIN, "Garder en haut", Act::ClipPin(i)); }
            }
            yy += hs[i] + S2;
        }
    });
    y += h;
    y + P
}
