//! Transports : les lignes suivies et leurs prochains passages, et de quoi en ajouter.
use super::*;
use crate::control::hm;
use crate::core::transit::{kind, wait, Line, OLD};

pub fn mode_icon(m: &str) -> char { match kind(m).0 { 0 => ic::TRAIN, 1 => ic::SUBWAY, 2 => ic::TRAM, 5 => ic::BOAT, _ => ic::BUS } }
/// Pastille de la ligne, à ses couleurs.
pub fn plate(ui: &mut Ui, l: &Line, b: R) {
    let col = parse(&format!("#{}", l.color)).unwrap_or(ui.t.accent);
    ui.c.rect(b, R_XS + 2., col);
    if l.short.chars().count() > 5 { ui.c.icon(mode_icon(&l.mode), b.cx(), b.cy(), b.h * 0.66, super::more::on(col)); return; }
    let n = l.short.chars().count() as f32;
    ui.c.text(&l.short, b, Font::Strong, (b.h * 0.56).min(b.w * 1.25 / n.max(1.)), super::more::on(col), Al::M);
}
pub fn transit(ui: &mut Ui, a: &App, c: R) -> f32 {
    let t = ui.t;
    let s = &a.transit;
    if let Some(stop) = &s.stop { return choose(ui, a, c, &stop.name); }
    let mut y = ui.head(c, "Transports", "");
    let l = &a.cfg.transit;
    if l.is_empty() && s.stops.is_none() && !s.busy { ui.empty(r(c.x, y, c.w, 110.), ic::TRAIN, "Ton prochain train, d'un coup d'œil", "Cherche ta gare ou ton arrêt juste en dessous"); y += 118.; }
    let rows = if l.len() > 2 { if a.trip.is_some() { 1 } else { 2 } } else { 3 };
    if s.stops.is_none() { for (i, x) in l.iter().enumerate() { y = line(ui, a, r(c.x, y, c.w, 0.), i, x, rows) + S2; } }
    if l.len() < 4 {
        ui.field(r(c.x, y, c.w, 40.), Some(ic::MAGNIFYING_GLASS), &a.stop, a.focus == Some(Field::Stop), "Une gare ou un arrêt, puis Entrée", Field::Stop);
        y += 40. + S2;
    }
    if s.busy { ui.text("Recherche…", r(c.x + 4., y, c.w, 24.), Font::Text, 13., t.muted); y += 28.; }
    if s.error { ui.text("Pas de réponse. Réessaie dans un instant.", r(c.x + 4., y, c.w, 24.), Font::Text, 13., t.danger); y += 28.; }
    if let Some(l) = &s.stops {
        if l.is_empty() { ui.text("Aucun arrêt trouvé.", r(c.x + 4., y, c.w, 24.), Font::Text, 13., t.muted); y += 28.; } else {
            const ROW: f32 = 46.;
            let k = r(c.x, y, c.w, l.len().min(6) as f32 * ROW);
            ui.card(k);
            for (i, x) in l.iter().take(6).enumerate() {
                let q = r(k.x, k.y + i as f32 * ROW, k.w, ROW);
                if i > 0 { ui.filet(q.x + 46., q.y, q.w - 46. - S4); }
                ui.row_bg(key("stop", i), q.pad(2., 2.), false);
                ui.c.icon(mode_icon(x.modes.iter().min_by_key(|m| kind(m).0).map_or("", |m| m)), q.x + 24., q.cy(), 20., t.accent_ink);
                ui.text(&x.name, r(q.x + 46., q.y + 5., q.w - 60., 19.), Font::Strong, 13.5, t.ink);
                let mut m: Vec<_> = x.modes.iter().map(|m| kind(m)).collect();
                m.sort_unstable();
                m.dedup();
                let m = m.into_iter().map(|m| m.1).collect::<Vec<_>>().join(", ");
                ui.text(&if x.town.is_empty() { m } else { format!("{} · {m}", x.town) }, r(q.x + 46., q.y + 24., q.w - 60., 17.), Font::Text, 12.5, t.muted);
                ui.hit(q, Act::TransitStop(i));
            }
            y = k.bottom() + S2;
        }
        if !a.cfg.transit.is_empty() { ui.button(r(c.x, y, c.w, 34.), "Retour à mes lignes", None, Kind::Ghost, Act::TransitBack); y += 34. + S2; }
    }
    credit(ui, c, y)
}
/// Demandé par Transitous : ses sources, visibles.
fn credit(ui: &mut Ui, c: R, y: f32) -> f32 {
    let b = r(c.x, y, c.w, 20.);
    ui.c.text("Horaires : Transitous et ses sources", b, Font::Text, 11.5, ui.t.muted, Al::M);
    ui.hit(b, Act::OpenUrl("https://transitous.org/sources/".into()));
    y + 20. + S3
}
fn line(ui: &mut Ui, a: &App, c: R, i: usize, l: &Line, rows: usize) -> f32 {
    let t = ui.t;
    const ROW: f32 = 27.;
    // les ratés récents n'aident pas ; un train supprimé, si
    let p: Vec<_> = a.line_passes(l).iter().filter(|p| p.at > a.unix - 30).take(rows).collect();
    let open = a.trip == Some(i);
    let b = r(c.x, c.y, c.w, 58. + p.len().max(1) as f32 * ROW + 6. + if open { HABIT } else { 0. });
    ui.card(b);
    plate(ui, l, r(b.x + S3, b.y + 11., 38., 28.));
    let w = b.w - 62. - if i > 0 { 136. } else { 104. };
    ui.text(&format!("vers {}", l.to), r(b.x + 60., b.y + 7., w, 19.), Font::Strong, 13.5, t.ink);
    let stale = a.transit.at > 0 && a.unix - a.transit.at > OLD;
    ui.text(&if stale { format!("Horaires d'il y a {} min", (a.unix - a.transit.at) / 60) } else { l.place.clone() }, r(b.x + 60., b.y + 26., w, 17.), Font::Text, 12.5, if stale { t.warn } else { t.muted });
    let k = |n: f32| r(b.right() - 8. - n * 32., b.y + 9., 30., 30.);
    ui.icon_btn(k(1.), ic::TRASH, "Ne plus suivre", Act::TransitDel(i));
    if i > 0 { ui.icon_btn(k(2.), ic::CARET_UP, "Montrer celle-ci dans la barre", Act::TransitUp(i)); }
    let q = k(if i > 0 { 3. } else { 2. });
    ui.icon_btn_c(q, ic::PERSON_SIMPLE_WALK, &if l.walk == 0 { "Temps à pied jusqu'à l'arrêt".to_string() } else { format!("À {} min à pied", l.walk) }, if l.walk > 0 { t.accent_ink } else { t.muted }, Font::Icon, Act::TransitWalk(i));
    let trip = k(if i > 0 { 4. } else { 3. });
    ui.icon_btn_c(trip, ic::CLOCK, &l.leave.map_or("Mon trajet habituel : prévenu s'il y a un souci".into(), |m| format!("Je pars à {:02}:{:02}", m / 60, m % 60)), if l.leave.is_some() { t.accent_ink } else { t.muted }, Font::Icon, Act::TripOpen(i));
    let mut y = b.y + 50.;
    ui.filet(b.x + S3, y - 3., b.w - 2. * S3);
    if p.is_empty() { ui.text(if a.transit.at == 0 { "Lecture des horaires…" } else { "Aucun passage annoncé" }, r(b.x + S3, y, b.w - 2. * S3, ROW), Font::Text, 13., t.muted); }
    for x in p {
        let q = r(b.x + S3, y, b.w - 2. * S3, ROW);
        let late = (x.at - x.plan) / 60;
        let miss = x.at < a.unix + l.walk as i64 * 60;
        let ink = if x.off { t.danger } else if miss { t.muted } else { t.ink };
        ui.text(&if x.off { "supprimé".into() } else { wait(x.at, a.unix, hm) }, r(q.x, q.y, 84., q.h), Font::Strong, 13.5, ink);
        ui.text(&if x.track.is_empty() { x.to.clone() } else { format!("{} · voie {}", x.to, x.track) }, r(q.x + 86., q.y, q.w - 86. - 82., q.h), Font::Text, 12.5, if x.off || miss { t.muted } else { t.ink });
        let (s, col) = if x.off { (hm(x.plan), t.muted) } else if late > 0 { (format!("{} · +{late}", hm(x.at)), t.warn) } else if x.live { (hm(x.at), t.mint.mix(t.ink, 0.4)) } else { (format!("{} prévu", hm(x.at)), t.muted) };
        ui.c.text(&s, r(q.right() - 82., q.y, 82., q.h), Font::Strong, 12.5, col, Al::R);
        y += ROW;
    }
    if open { habit(ui, r(b.x + S3, b.bottom() - HABIT, b.w - 2. * S3, HABIT), i, l); }
    b.bottom()
}
const HABIT: f32 = 118.;
/// Trajet habituel : l'heure où l'on part, et les jours.
fn habit(ui: &mut Ui, b: R, i: usize, l: &Line) {
    let t = ui.t;
    let m = l.leave.unwrap_or(480);
    ui.filet(b.x, b.y, b.w);
    let k = r(b.x, b.y + 7., b.w, 32.);
    ui.text("Je pars à", r(k.x, k.y, 80., k.h), Font::Strong, 13.5, t.ink);
    ui.icon_btn(r(k.right() - 132., k.y, 32., 32.), ic::MINUS, "5 min plus tôt", Act::TripTime(i, -5));
    ui.c.text(&format!("{:02}:{:02}", m / 60, m % 60), r(k.right() - 100., k.y, 68., 32.), Font::Title, 17., t.ink, Al::M);
    ui.icon_btn(r(k.right() - 32., k.y, 32., 32.), ic::PLUS, "5 min plus tard", Act::TripTime(i, 5));
    let w = (b.w - 6. * 6.) / 7.;
    for (d, n) in ["L", "M", "M", "J", "V", "S", "D"].iter().enumerate() {
        let k = r(b.x + d as f32 * (w + 6.), b.y + 45., w, 30.);
        let on = l.days >> d & 1 == 1;
        ui.c.rect(k, R_CTL, if on { t.accent } else { t.sunk });
        ui.c.text(n, k, Font::Strong, 12.5, if on { t.on_accent } else { t.muted }, Al::M);
        ui.hit(k, Act::TripDay(i, d as u8));
    }
    ui.text("Prévenu si ton train a un souci", r(b.x, b.y + 81., b.w - 80., 30.), Font::Text, 12.5, t.muted);
    ui.button(r(b.right() - 76., b.y + 81., 76., 30.), "Retirer", None, Kind::Ghost, Act::TripOff(i));
}
fn choose(ui: &mut Ui, a: &App, c: R, stop: &str) -> f32 {
    let t = ui.t;
    let s = &a.transit;
    let mut y = ui.head(r(c.x + 38., c.y, c.w - 38., 0.), stop, "");
    ui.icon_btn(r(c.x - 4., c.y, 32., 32.), ic::CARET_LEFT, "Retour", Act::TransitBack);
    let Some(l) = &s.lines else {
        ui.text(if s.error { "Pas de réponse. Réessaie dans un instant." } else { "Recherche des lignes…" }, r(c.x, y, c.w, 30.), Font::Text, 13.5, if s.error { t.danger } else { t.muted });
        return y + 30. + P;
    };
    if l.is_empty() { ui.empty(r(c.x, y, c.w, 100.), ic::TRAIN, "Aucun départ annoncé", "Essaie un autre arrêt"); return y + 100. + P; }
    y = ui.section(c.x, y, c.w, if a.cfg.transit.len() < 4 { "Touche ta ligne, dans ton sens" } else { "Quatre lignes au plus" });
    const ROW: f32 = 46.;
    let k = r(c.x, y, c.w, l.len().min(8) as f32 * ROW);
    ui.card(k);
    ui.scroll("lines", k, l.len() as f32 * ROW, |ui, y0| for (i, x) in l.iter().enumerate() {
        let q = r(k.x, y0 + i as f32 * ROW, k.w - 4., ROW);
        if q.bottom() < k.y || q.y > k.bottom() { continue; }
        let on = a.cfg.transit.iter().any(|o| o.key() == x.key());
        if i > 0 { ui.filet(q.x + 60., q.y, q.w - 60. - S4); }
        ui.row_bg(key("line", i), q.pad(2., 2.), on);
        plate(ui, x, r(q.x + S3, q.cy() - 13., 38., 26.));
        ui.text(&x.to, r(q.x + 60., q.y + 5., q.w - 100., 19.), Font::Strong, 13.5, t.ink);
        ui.text(kind(&x.mode).1, r(q.x + 60., q.y + 24., q.w - 100., 17.), Font::Text, 12.5, t.muted);
        ui.c.icon(if on { ic::CHECK } else { ic::PLUS }, q.right() - 22., q.cy(), 18., if on { t.accent_ink } else { t.muted });
        ui.hit(q, Act::TransitPick(i));
    });
    y = k.bottom() + S3;
    ui.button(r(c.x, y, c.w, 38.), "Terminé", None, Kind::Main, Act::TransitBack);
    credit(ui, c, y + 38. + S2)
}
