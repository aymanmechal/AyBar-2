//! Ce qui se passe loin du travail : séries suivies, mode soirée, bilan de la semaine.
use super::*;
use crate::bar::app_icon;
use crate::core::series::{until, Show};
use crate::core::usage::{dur, Week};

/// Affiche d'une série, ou son initiale.
pub fn poster(ui: &mut Ui, a: &App, s: &Show, b: R) {
    let t = ui.t;
    match a.crests.get(&crate::sys::series::poster(s.id)) {
        Some(i) => ui.c.image(i, b, (b.w * 0.14).min(7.), 1.),
        None => { ui.c.rect(b, (b.w * 0.14).min(7.), t.accent_soft); ui.c.text(&s.name.chars().next().unwrap_or('?').to_uppercase().collect::<String>(), b, Font::Strong, b.w * 0.5, t.ink, Al::M); }
    }
}
/// « dans 5 h » le jour même, sinon « demain » ou « jeudi, dans 3 j ».
fn soon(a: &App, at: i64) -> String {
    let left = at - a.unix;
    if left < 86400 { return until(left); }
    let d = crate::sys::shell::local(at).0;
    let n = d.num() - a.now.day.num();
    if n < 2 { "demain".into() } else { format!("{}, dans {n} j", d.near(a.now.day).to_lowercase()) }
}
fn ago(a: &App, at: i64) -> String { let d = crate::sys::shell::local(at).0; match a.now.day.num() - d.num() { 0 => "aujourd'hui".into(), 1 => "hier".into(), n => format!("il y a {n} j") } }
/// Les sept jours qui viennent : l'affiche de ce qui sort, sous son jour. Rien de prévu : pas de ligne.
fn days(ui: &mut Ui, a: &App, c: R, y: f32) -> f32 {
    let t = ui.t;
    let mut l: Vec<Vec<(&Show, String)>> = vec![vec![]; 7];
    for s in &a.cfg.series {
        let all = a.episodes.get(&s.id).map(|l| l.as_slice()).unwrap_or(s.next.as_slice());
        for e in all.iter().filter(|e| e.at > a.unix) { let n = crate::sys::shell::local(e.at).0.num() - a.now.day.num(); if (0..7).contains(&n) && !l[n as usize].iter().any(|x| x.0.id == s.id) { l[n as usize].push((s, format!("{} · {} · {}", s.name, e.label(), soon(a, e.at)))); } }
    }
    if l.iter().all(|d| d.is_empty()) { return y; }
    let b = r(c.x, y, c.w, 104.);
    ui.card(b);
    let w = (b.w - 2. * S2) / 7.;
    for (i, d) in l.iter().enumerate() {
        let k = r(b.x + S2 + i as f32 * w, b.y + 8., w, 88.);
        if i == 0 { ui.c.rect(k.pad(-1., 0.), R_CTL, t.accent_soft.a(0.7)); }
        let day = a.now.day.add(i as i64);
        ui.c.text(if i == 0 { "auj." } else { &crate::core::time::DAYS[day.weekday()][..3] }, r(k.x, k.y + 6., k.w, 16.), if i == 0 { Font::Strong } else { Font::Text }, 11.5, if i == 0 { t.ink } else { t.muted }, Al::M);
        // la première devant, les autres derrière, un peu décalées
        for (j, (s, _)) in d.iter().take(3).enumerate().rev() { poster(ui, a, s, r(k.cx() - 16. + j as f32 * 4., k.y + 28. + j as f32 * 3., 32., 46.)); }
        if d.is_empty() { ui.c.circle(k.cx(), k.y + 51., 2.2, t.line); }
        else { ui.hit_tip(k, Act::SeriesOpen(d[0].0.id), &d.iter().map(|x| x.1.as_str()).collect::<Vec<_>>().join("  |  ")); }
    }
    b.bottom() + S3
}

pub fn series(ui: &mut Ui, a: &App, c: R) -> f32 {
    const ROW: f32 = 78.;
    const MORE: f32 = 98.;
    let t = ui.t;
    let mut y = ui.head(c, "Séries et animes", "");
    let l = &a.cfg.series;
    if l.is_empty() && a.series.is_none() { ui.empty(r(c.x, y, c.w, 116.), ic::TELEVISION, "Tu suis quoi en ce moment ?", "AyBar te prévient quand un épisode sort"); y += 124.; }
    y = days(ui, a, c, y);
    let searching = a.series.is_some() || a.serie_busy;
    let full: f32 = l.iter().map(|s| ROW + if a.serie_open == Some(s.id) { MORE } else { 0. }).sum();
    let h = full.min(if searching { 2. * ROW } else { 4. * ROW + 20. });
    if h > 0. { ui.card(r(c.x, y, c.w, h)); }
    ui.scroll("series", r(c.x, y, c.w, h), full, |ui, y0| {
        let mut y = y0;
        for (i, s) in l.iter().enumerate() {
            let all = a.episodes.get(&s.id).map(|l| l.as_slice()).unwrap_or(&[]);
            let (k, n) = s.progress(all, a.unix);
            let open = a.serie_open == Some(s.id);
            let b = r(c.x, y, c.w - 4., ROW);
            if i > 0 { ui.filet(b.x + S4, b.y, b.w - 2. * S4); }
            ui.row_bg(key("ser", i), b.pad(2., 2.), false);
            poster(ui, a, s, r(b.x + 12., b.y + 8., 44., 62.));
            let late = n - k;
            let w = b.w - 70. - if late > 0 { 50. } else { 16. };
            ui.text(&s.name, r(b.x + 68., b.y + 11., w, 20.), Font::Strong, 14.5, t.ink);
            // d'abord ce qui reste à voir, sinon ce qui arrive
            let (sub, hot) = if late > 0 && !all.is_empty() { let e = &all[k]; (if late == 1 { format!("{} à voir · {}", e.label(), ago(a, e.at)) } else { format!("{} à voir · {late} épisodes", e.label()) }, true) }
                else if let Some(e) = s.fresh(a.unix) { (format!("{} sorti {}", e.label(), ago(a, e.at)), true) }
                else if let Some(e) = s.coming(a.unix) { (format!("{} {}", e.label(), soon(a, e.at)), false) }
                else { (if s.over { "Terminée, tu as tout vu".into() } else { "À jour, pas encore de date".into() }, false) };
            ui.text(&sub, r(b.x + 68., b.y + 31., w, 18.), if hot { Font::Strong } else { Font::Text }, 12.5, if hot { t.accent_ink } else { t.muted });
            if n > 0 { ui.bar(r(b.x + 68., b.y + 58., w.min(150.), 5.), k as f32 / n as f32, if late == 0 { t.mint } else { t.accent }); }
            ui.hit_tip(b, Act::SeriesOpen(s.id), "");
            if late > 0 && !all.is_empty() { ui.icon_btn_c(r(b.right() - 48., b.cy() - 18., 36., 36.), ic::CHECK, &format!("{} vu", all[k].label()), t.accent_ink, Font::Icon, Act::SeriesStep(s.id, 1)); }
            y += ROW;
            if !open { continue; }
            let q = r(b.x + 12., y, b.w - 24., 40.);
            ui.c.rect(q, R_CTL, t.sunk.a(0.55));
            ui.text("J'en suis à", r(q.x + 12., q.y, 90., q.h), Font::Text, 13., t.muted);
            let at = if k == 0 { "Pas commencée".to_string() } else if n == 0 { "…".into() } else { all[k - 1].label() };
            let m = r(q.right() - 176., q.y, 176., q.h);
            ui.icon_btn_c(r(m.x, m.y + 4., 32., 32.), ic::MINUS, "Un de moins", if k > 0 { t.ink } else { t.line }, Font::Icon, Act::SeriesStep(s.id, -1));
            ui.c.text(&at, r(m.x + 32., m.y, m.w - 64., m.h), Font::Strong, 13.5, t.ink, Al::M);
            ui.icon_btn_c(r(m.right() - 32., m.y + 4., 32., 32.), ic::PLUS, "Un de plus", if k < n { t.ink } else { t.line }, Font::Icon, Act::SeriesStep(s.id, 1));
            let z = y + 48.;
            let mut x = b.x + 8.;
            if !s.site.is_empty() { let name = if s.place.is_empty() { "Site officiel" } else { &s.place }; let w = ui.button_w(name, true).min(150.); ui.button(r(x, z, w, 34.), name, Some(ic::ARROW_SQUARE_OUT), Kind::Ghost, Act::OpenUrl(s.site.clone())); x += w + 2.; }
            if late > 1 { let w = ui.button_w("Tout vu", false); ui.button(r(x, z, w, 34.), "Tout vu", None, Kind::Ghost, Act::SeriesSeen(s.id)); }
            ui.icon_btn_c(r(b.right() - 44., z + 1., 32., 32.), ic::TRASH, "Ne plus suivre", t.muted, Font::Icon, Act::SeriesDel(s.id));
            y += MORE;
        }
    });
    y += h + if h > 0. { S3 } else { 0. };
    ui.field(r(c.x, y, c.w, 40.), Some(ic::MAGNIFYING_GLASS), &a.serie, a.focus == Some(Field::Serie), "Un titre, puis Entrée", Field::Serie);
    y += 40.;
    if a.serie_busy { ui.text("Je cherche…", r(c.x + 4., y + S2, c.w, 24.), Font::Text, 13., t.muted); y += S2 + 26.; }
    if let Some(l) = &a.series {
        y += S2;
        if l.is_empty() { ui.text("Rien trouvé. Essaie le titre original.", r(c.x + 4., y, c.w, 24.), Font::Text, 13., t.muted); y += 26.; }
        for (i, s) in l.iter().enumerate() {
            let b = r(c.x, y, c.w, 52.);
            ui.row_bg(key("serie", i), b, false);
            poster(ui, a, s, r(b.x + 10., b.y + 4., 31., 44.));
            ui.text(&s.name, r(b.x + 52., b.y + 8., b.w - 100., 19.), Font::Strong, 13.5, t.ink);
            ui.text(&[s.year.as_str(), s.place.as_str(), if s.over { "terminée" } else { "" }].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" · "), r(b.x + 52., b.y + 27., b.w - 100., 17.), Font::Text, 12., t.muted);
            let on = a.cfg.series.iter().any(|x| x.id == s.id);
            ui.c.icon(if on { ic::CHECK } else { ic::PLUS }, b.right() - 22., b.cy(), 17., t.accent_ink);
            ui.hit_tip(b, if on { Act::None } else { Act::SeriesAdd(i) }, if on { "Déjà suivie" } else { "Suivre" });
            y += 52.;
        }
    } else if l.is_empty() && !a.trending.is_empty() && !a.serie_busy {
        y = ui.section(c.x, y + S3, c.w, "Animes du moment");
        let mut x = c.x;
        for n in &a.trending {
            let w = ui.c.g.measure(n, Font::Text, 13.).ceil() + 24.;
            if x + w > c.right() { x = c.x; y += 36.; }
            let b = r(x, y, w.min(c.w), 30.);
            let h = ui.hot(b);
            ui.c.rect(b, 15., if h { t.accent_soft } else { t.surface });
            ui.c.text(n, b, Font::Text, 13., t.ink, Al::M);
            ui.hit(b, Act::SeriesTry(n.clone()));
            x += w + 6.;
        }
        y += 34.;
    }
    // demandé par TVmaze pour l'usage de ses données
    ui.c.text("Dates : TVmaze · titres français : AniList", r(c.x, y + S2, c.w, 16.), Font::Text, 11., t.muted, Al::M);
    y + S2 + 16. + P
}

pub fn evening(ui: &mut Ui, a: &App, c: R) -> f32 {
    let t = ui.t;
    let e = &a.cfg.evening;
    let mut y = super::system::back(ui, c, "Mode soirée", Panel::System, "Retour aux réglages rapides");
    let several = a.screens.len() > 1;
    let mut l = vec![];
    if several { l.push(("screens", "Éteindre les autres écrans", "Un clic sur un écran le rallume", e.screens)); }
    l.push(("quiet", "Couper les notifications", "Windows et AyBar, sauf les réveils", e.quiet));
    l.push(("sound", "Régler le son", "Remis comme avant à la fin", e.sound));
    let b = r(c.x, y, c.w, l.len() as f32 * 58. + if e.sound { 40. } else { 0. });
    ui.card(b);
    for (i, (id, name, help, on)) in l.into_iter().enumerate() {
        let k = r(b.x, b.y + i as f32 * 58., b.w, 58.);
        if i > 0 { ui.filet(k.x + S4, k.y, k.w - 2. * S4); }
        let q = ui.setting(k, name, help, 40.);
        ui.toggle(q.right(), q.cy(), on, id, Act::Evening(id));
    }
    if e.sound {
        ui.slider(r(b.x + S4 - 8., b.bottom() - 34., b.w - 90., 22.), e.level, Sl::Evening);
        ui.c.text(&format!("{:.0} %", e.level * 100.), r(b.right() - 66., b.bottom() - 34., 50., 22.), Font::Strong, 12.5, t.ink, Al::R);
    }
    y = b.bottom() + S3;
    ui.button(r(c.x, y, c.w, 42.), if e.on { "Finir la soirée" } else { "Lancer la soirée" }, Some(if e.on { ic::SUN } else { ic::MOON_STARS }), if e.on { Kind::Soft } else { Kind::Main }, Act::Evening("go"));
    y + 42. + P
}

/// Hauteur du bilan.
pub fn card_h(w: &Week) -> f32 { 214. + w.top.len().min(5) as f32 * 34. + if w.late.is_some() { 34. } else { 0. } }
/// Le bilan lui-même : le même dessin dans le panneau et dans l'image à partager.
pub fn card(ui: &mut Ui, a: &App, b: R, w: &Week) {
    let t = ui.t;
    let (m, s) = (a.monday(), a.monday().add(6));
    let month = |d: crate::core::time::Day| crate::core::time::MONTHS[d.m as usize - 1];
    ui.card(b);
    let (x, iw) = (b.x + S4, b.w - 2. * S4);
    ui.text(&if m.m == s.m { format!("Ma semaine du {} au {} {}", m.d, s.d, month(s)) } else { format!("Ma semaine du {} {} au {} {}", m.d, month(m), s.d, month(s)) }, r(x, b.y + 14., iw, 18.), Font::Text, 13., t.muted);
    ui.text(&dur(w.total), r(x, b.y + 34., iw, 40.), Font::Title, 32., t.accent_ink);
    if w.before > 0 && a.week < 0 {
        let more = w.total >= w.before;
        ui.c.text(&format!("{}{} que la semaine d'avant", if more { "+ " } else { "− " }, dur(w.total.abs_diff(w.before))), r(x, b.y + 76., iw, 18.), Font::Text, 12.5, t.muted, Al::L);
    }
    let top = w.days.iter().copied().max().unwrap_or(0).max(3600) as f32;
    let cw = iw / 7.;
    for (i, d) in w.days.iter().enumerate() {
        let k = r(x + i as f32 * cw, b.y + 102., cw, 84.);
        let h = (62. * *d as f32 / top).max(4.);
        ui.c.rect(r(k.cx() - 11., k.y + 62. - h, 22., h), 6., if *d == 0 { t.sunk } else if *d as f32 >= top { t.accent } else { t.accent.a(0.5) });
        ui.c.text(&crate::core::time::DAYS[i][..3], r(k.x, k.y + 66., k.w, 16.), Font::Text, 12., t.muted, Al::M);
    }
    let mut y = b.y + 198.;
    for (p, s) in w.top.iter().take(5) {
        let im = a.icon(p);
        let name = a.title(p);
        app_icon(ui.c, &t, im.as_deref(), &name, r(x, y + 5., 24., 24.));
        ui.text(&name, r(x + 36., y, iw - 126., 34.), Font::Strong, 14., t.ink);
        ui.c.text(&dur(*s), r(b.right() - S4 - 90., y, 90., 34.), Font::Strong, 13.5, t.ink, Al::R);
        y += 34.;
    }
    if let Some((d, h)) = w.late { ui.c.icon(ic::MOON_STARS, x + 12., y + 17., 18., t.accent_ink); ui.text(&format!("Couché le plus tard : {}, vers {h} h", crate::core::time::DAYS[d.weekday()]), r(x + 36., y, iw - 36., 34.), Font::Text, 13., t.muted); }
}
pub fn week(ui: &mut Ui, a: &App, c: R) -> f32 {
    let t = ui.t;
    let mut y = super::system::back(ui, c, "Bilan", Panel::Time, "Retour au temps d'écran");
    ui.icon_btn(r(c.right() - 66., c.y, 32., 32.), ic::CARET_LEFT, "Semaine d'avant", Act::WeekGo(-1));
    if a.week < 0 { ui.icon_btn(r(c.right() - 32., c.y, 32., 32.), ic::CARET_RIGHT, "Semaine d'après", Act::WeekGo(1)); }
    let w = a.usage.week(a.monday(), a.cfg.day_end);
    if w.total == 0 { ui.empty(r(c.x, y, c.w, 130.), ic::HOURGLASS, "Rien de compté cette semaine-là", "Garde la tuile Temps d'écran dans ta barre"); return y + 130. + P; }
    let h = card_h(&w);
    card(ui, a, r(c.x, y, c.w, h), &w);
    y += h + S3;
    ui.button(r(c.x, y, c.w, 40.), if a.copied { "Copiée : colle-la avec Ctrl+V" } else { "Copier l'image" }, Some(if a.copied { ic::CHECK } else { ic::COPY }), Kind::Main, Act::WeekCopy);
    y += 40. + S2;
    ui.c.text("Rien n'est envoyé : c'est toi qui la partages.", r(c.x, y, c.w, 18.), Font::Text, 12.5, t.muted, Al::M);
    y + 18. + P
}
