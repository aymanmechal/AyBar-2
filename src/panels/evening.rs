//! Ce qui se passe loin du travail : séries suivies, mode soirée, bilan de la semaine.
use super::*;
use crate::bar::app_icon;
use crate::core::series::Show;
use crate::core::usage::{dur, Week};

/// Affiche d'une série, ou son initiale.
pub fn poster(ui: &mut Ui, a: &App, s: &Show, b: R) {
    let t = ui.t;
    match a.crests.get(&crate::sys::series::poster(s.id)) {
        Some(i) => ui.c.image(i, b, 4., 1.),
        None => { ui.c.rect(b, 4., t.accent_soft); ui.c.text(&s.name.chars().next().unwrap_or('?').to_uppercase().collect::<String>(), b, Font::Strong, b.w * 0.5, t.ink, Al::M); }
    }
}
/// « demain », « jeudi 3 janvier », avec l'heure le jour même.
fn day(a: &App, at: i64) -> String { let (d, m) = crate::sys::shell::local(at); if d == a.now.day { format!("aujourd'hui à {:02}:{:02}", m / 60, m % 60) } else { d.near(a.now.day).to_lowercase() } }

pub fn series(ui: &mut Ui, a: &App, c: R) -> f32 {
    const ROW: f32 = 64.;
    let t = ui.t;
    let mut y = ui.head(c, "Séries et animes", "");
    let l = &a.cfg.series;
    if l.is_empty() { ui.empty(r(c.x, y, c.w, 116.), ic::TELEVISION, "Aucune série suivie", "AyBar te prévient quand un épisode sort"); y += 124.; }
    let h = l.len().min(6) as f32 * ROW;
    if h > 0. { ui.card(r(c.x, y, c.w, h)); }
    ui.scroll("series", r(c.x, y, c.w, h), l.len() as f32 * ROW, |ui, y0| for (i, s) in l.iter().enumerate() {
        let b = r(c.x, y0 + i as f32 * ROW, c.w - 4., ROW);
        if i > 0 { ui.filet(b.x + S4, b.y, b.w - 2. * S4); }
        poster(ui, a, s, r(b.x + 12., b.cy() - 24., 34., 48.));
        let new = s.fresh(a.unix);
        let w = b.w - 58. - if new.is_some() { 92. } else { 48. };
        ui.text(&s.name, r(b.x + 58., b.y + 12., w, 20.), Font::Strong, 14., t.ink);
        let sub = match (new, s.coming(a.unix)) { (Some(e), _) => format!("{} sorti {}", e.label(), day(a, e.at)), (_, Some(e)) => format!("{} {}", e.label(), day(a, e.at)), _ => if s.over { "Terminée".into() } else { "Pas encore de date".into() } };
        ui.text(&sub, r(b.x + 58., b.y + 33., w, 18.), if new.is_some() { Font::Strong } else { Font::Text }, 12.5, if new.is_some() { t.accent_ink } else { t.muted });
        if new.is_some() { ui.icon_btn_c(r(b.right() - 80., b.cy() - 16., 32., 32.), ic::CHECK, "Vu", t.accent_ink, Font::Icon, Act::SeriesSeen(s.id)); }
        ui.icon_btn_c(r(b.right() - 44., b.cy() - 16., 32., 32.), ic::TRASH, "Ne plus suivre", t.muted, Font::Icon, Act::SeriesDel(s.id));
    });
    y += h + if h > 0. { S3 } else { 0. };
    ui.field(r(c.x, y, c.w, 40.), Some(ic::MAGNIFYING_GLASS), &a.serie, a.focus == Some(Field::Serie), "Suivre une série, puis Entrée", Field::Serie);
    y += 40.;
    if let Some(l) = &a.series {
        y += S2;
        if l.is_empty() { ui.text("Rien trouvé. Essaie le titre original.", r(c.x + 4., y, c.w, 24.), Font::Text, 13., t.muted); y += 26.; }
        for (i, s) in l.iter().enumerate() {
            let b = r(c.x, y, c.w, 36.);
            ui.row_bg(key("serie", i), b, false);
            ui.text(&s.name, r(b.x + 12., b.y, b.w - 110., b.h), Font::Strong, 13.5, t.ink);
            ui.c.text(&s.year, r(b.right() - 92., b.y, 50., b.h), Font::Text, 12.5, t.muted, Al::R);
            let on = a.cfg.series.iter().any(|x| x.id == s.id);
            ui.c.icon(if on { ic::CHECK } else { ic::PLUS }, b.right() - 20., b.cy(), 16., t.accent_ink);
            ui.hit_tip(b, if on { Act::None } else { Act::SeriesAdd(i) }, if on { "Déjà suivie" } else { "Suivre" });
            y += 36.;
        }
    }
    // demandé par TVmaze pour l'usage de ses données
    ui.c.text("Dates : TVmaze", r(c.x, y + S2, c.w, 16.), Font::Text, 11., t.muted, Al::M);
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
        let name = crate::sys::stats::nice(p);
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
