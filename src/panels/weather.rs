//! Météo complète : maintenant, heure par heure, le détail du jour choisi et la semaine.
use super::*;
use crate::core::{time::*, weather::{deg, uv}};

/// Couleur d'une température, du bleu à l'orange.
fn heat(v: f32) -> C {
    let l = [(-5., hex(0x5B8DEF)), (8., hex(0x58B7D6)), (17., hex(0x6CC49A)), (25., hex(0xF5B73D)), (34., hex(0xEE5A3A))];
    let i = l.iter().rposition(|x| v >= x.0).unwrap_or(0).min(l.len() - 2);
    l[i].1.mix(l[i + 1].1, ((v - l[i].0) / (l[i + 1].0 - l[i].0)).clamp(0., 1.))
}
pub fn weather(ui: &mut Ui, a: &App, c: R) -> f32 {
    let t = ui.t;
    let mut y = ui.head(r(c.x + 38., c.y, c.w - 80., 0.), a.cfg.city.as_ref().map_or("Météo", |x| x.name.as_str()), "");
    ui.icon_btn(r(c.x - 4., c.y, 32., 32.), ic::CARET_LEFT, "Retour à l'agenda", Act::Open(Panel::Agenda));
    ui.icon_btn(r(c.right() - 32., c.y, 32., 32.), ic::GEAR_SIX, "Changer de ville", Act::Tab(2));
    let Some(w) = a.weather.as_ref().filter(|w| !w.days.is_empty()) else { ui.empty(r(c.x, y, c.w, 120.), ic::CLOUD, "Pas de météo pour l'instant", "Elle revient avec Internet"); return y + 120. + P };
    let sel = a.sky.min(w.days.len() - 1);
    let d = &w.days[sel];
    let b = r(c.x, y, c.w, 84.);
    ui.card(b);
    ui.c.tinted(wx_icon(w.code, w.day), b.x + 38., b.cy(), 44., &wx_tint(w.code, w.day), t.ink.a(0.8));
    ui.text(&deg(w.temp), r(b.x + 74., b.y + 8., 80., 36.), Font::Title, 32., t.ink);
    ui.c.text(wx_label(w.code), r(b.x + 150., b.y + 10., b.w - 164., 18.), Font::Strong, 13.5, t.ink, Al::R);
    ui.c.text(&format!("Ressenti {}", deg(w.feels)), r(b.x + 150., b.y + 28., b.w - 164., 16.), Font::Text, 12., t.muted, Al::R);
    ui.text(&w.note(), r(b.x + 74., b.y + 53., b.w - 84., 20.), Font::Strong, 13., t.accent_ink);
    y += b.h + S4;

    let name = |i: usize, x: Day| match i { 0 => "Aujourd'hui".to_string(), 1 => "Demain".into(), _ => cap(DAYS[x.weekday()]) };
    ui.text(&if sel == 0 { "Prochaines 24 heures".into() } else { name(sel, d.day) }, r(c.x + 2., y, 180., 20.), Font::Strong, 13., t.muted);
    ui.c.text("% : risque de pluie", r(c.right() - 150., y, 148., 20.), Font::Text, 12., t.muted, Al::R);
    y += 24.;
    let b = r(c.x, y, c.w, 126.);
    ui.card(b);
    let l = w.slice(sel);
    let cw = (b.w - 16.) / 8.;
    for (i, k) in l.chunks(3).enumerate() {
        let (h, x) = (&k[0], b.x + 8. + i as f32 * cw);
        // le pire des trois heures : une averse entre deux colonnes se voit quand même
        let code = k.iter().map(|h| h.code).max().unwrap_or(0);
        let rain = k.iter().map(|h| h.rain).max().unwrap_or(0);
        ui.c.text(&format!("{} h", h.h), r(x, b.y + 9., cw, 14.), Font::Text, 11., t.muted, Al::M);
        ui.c.tinted(wx_icon(code, h.light), x + cw / 2., b.y + 36., 20., &wx_tint(code, h.light), t.ink.a(0.8));
        ui.c.text(&deg(h.temp), r(x, b.y + 49., cw, 18.), Font::Strong, 12.5, t.ink, Al::M);
        if rain >= 10 { ui.c.text(&format!("{rain} %"), r(x - 2., b.y + 105., cw + 4., 14.), if rain >= 50 { Font::Strong } else { Font::Text }, 11., if rain >= 50 { t.ink } else { t.muted }, Al::M); }
    }
    // la courbe passe sous chaque heure écrite
    let n = l.len().saturating_sub(1) / 3 * 3;
    if n > 0 {
        let (lo, hi) = l[..=n].iter().fold((f32::MAX, f32::MIN), |s, h| (s.0.min(h.temp), s.1.max(h.temp)));
        let v: Vec<f32> = l[..=n].iter().map(|h| 0.15 + 0.8 * (h.temp - lo) / (hi - lo).max(4.)).collect();
        ui.c.graph(r(b.x + 8. + cw / 2., b.y + 71., cw * n as f32 / 3., 28.), &v, t.accent);
    }
    y += b.h + S2;

    let kw = (c.w - S2) / 2.;
    let num = |v: f32| if v < 10. { format!("{v:.1}").replace('.', ",") } else { format!("{v:.0}") };
    let cells = [
        (ic::WIND, format!("{:.0} km/h", d.wind), format!("Rafales à {:.0}", d.gust)),
        (ic::DROP, if d.mm < 0.1 { "Pas de pluie".into() } else { format!("{} mm", num(d.mm)) }, format!("Risque de {} %", d.rain)),
        (ic::SUN, format!("UV {:.0}", d.uv), cap(uv(d.uv))),
        (ic::SUN_HORIZON, d.rise.clone(), format!("Coucher à {}", d.set)),
    ];
    for (i, (icon, big, small)) in cells.iter().enumerate() {
        let b = r(c.x + (i % 2) as f32 * (kw + S2), y + (i / 2) as f32 * (50. + S2), kw, 50.);
        ui.card(b);
        ui.c.icon(*icon, b.x + 24., b.cy(), 21., t.accent_ink);
        ui.text(big, r(b.x + 46., b.y + 7., b.w - 52., 19.), Font::Strong, 13.5, t.ink);
        ui.text(small, r(b.x + 46., b.y + 26., b.w - 52., 16.), Font::Text, 12., t.muted);
    }
    y += 100. + S2 + S4;

    let rh = 34.;
    let b = r(c.x, y, c.w, w.days.len() as f32 * rh);
    ui.card(b);
    let (lo, hi) = w.days.iter().fold((f32::MAX, f32::MIN), |s, d| (s.0.min(d.min), s.1.max(d.max)));
    for (i, d) in w.days.iter().enumerate() {
        let k = r(b.x, b.y + i as f32 * rh, b.w, rh);
        ui.row_bg(key("sky", i), k, i == sel);
        ui.text(&name(i, d.day), r(k.x + S3, k.y, 90., rh), if i == sel { Font::Strong } else { Font::Text }, 13., t.ink);
        ui.c.tinted(wx_icon(d.code, true), k.x + 116., k.cy(), 19., &wx_tint(d.code, true), t.ink.a(0.8));
        if d.rain >= 10 { ui.text(&format!("{} %", d.rain), r(k.x + 132., k.y, 42., rh), Font::Text, 11.5, t.muted); }
        ui.c.text(&deg(d.min), r(k.x + 168., k.y, 34., rh), Font::Text, 12.5, t.muted, Al::R);
        let bar = r(k.x + 212., k.cy() - 2.5, k.w - 212. - 48., 5.);
        ui.c.rect(bar, 2.5, t.sunk);
        let at = |v: f32| bar.w * (v - lo) / (hi - lo).max(1.);
        let part = r(bar.x + at(d.min), bar.y, (at(d.max) - at(d.min)).max(5.), bar.h);
        ui.c.ramp(part, 2.5, &[heat(d.min), heat((d.min + d.max) / 2.), heat(d.max)]);
        ui.c.text(&deg(d.max), r(k.right() - 44., k.y, 34., rh), Font::Strong, 12.5, t.ink, Al::R);
        ui.hit(k, Act::Sky(i));
    }
    y = b.bottom() + S2;
    let on = a.cfg.rain;
    ui.text("Me prévenir quand la pluie arrive", r(c.x + 2., y, c.w - 60., 32.), Font::Text, 13., t.ink);
    ui.toggle(c.right() - 4., y + 16., on, "rain", Act::Set("rain", if on { "non" } else { "oui" }.into()));
    y + 32. + P - 4.
}
