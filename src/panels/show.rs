//! Win+P : étendre, dupliquer, ou un seul écran.
use super::{system::back, *};
use crate::core::display::{Displays, View};

const CARD: f32 = 138.;
fn cols(n: usize) -> usize { match n { 0..=2 => 2, 5 | 6 => 3, n => n.min(4) } }
pub fn width(a: &App) -> f32 { if a.view_ask.is_some() || a.displays.views().is_empty() { 372. } else { let n = cols(a.displays.views().len()) as f32; n * CARD + (n - 1.) * S2 + 2. * P } }
/// Les écrans, dessinés comme sur le bureau. Allumé : plein.
fn sketch(ui: &mut Ui, b: R, d: &Displays, v: View, on: bool) {
    let t = ui.t;
    let (lit, ink) = (if on { t.accent } else { t.accent_soft }, if on { t.on_accent } else { t.ink });
    let screen = |ui: &mut Ui, q: R, n: &str, full: bool| {
        if full { ui.c.rect(q, 4., lit); } else { ui.c.stroke(q.pad(0.75, 0.75), 4., t.muted.a(0.45), 1.5); }
        ui.c.line((q.cx() - 6., q.bottom() + 4.), (q.cx() + 6., q.bottom() + 4.), if full { lit } else { t.muted.a(0.45) }, 2.);
        ui.c.text(n, q, Font::Strong, 12., if full { ink } else { t.muted }, Al::M);
    };
    let row = d.row();
    let n = row.len().min(4) as f32;
    let w = ((b.w - 6. * (n - 1.)) / n).min(46.);
    let (h, x0) = (w * 0.62, b.cx() - (n * w + 6. * (n - 1.)) / 2.);
    for (k, i) in row.iter().take(4).enumerate() {
        let q = r(x0 + k as f32 * (w + 6.), b.cy() - h / 2. - 2., w, h);
        let name = match v { View::Twin => "1".into(), _ => format!("{}", i + 1) };
        screen(ui, q, &name, !matches!(v, View::Only(o) if o != *i));
    }
}
pub fn show(ui: &mut Ui, a: &App, c: R) -> f32 {
    let t = ui.t;
    let d = &a.displays;
    if let Some(s) = a.view_ask {
        let y = ui.head(c, "Tu vois bien cet écran ?", "");
        ui.c.para(&format!("Sans réponse, l'affichage d'avant revient dans {s} s."), r(c.x, y, c.w, 40.), Font::Text, 13.5, t.muted);
        let w = (c.w - S2) / 2.;
        ui.button(r(c.x, y + 48., w, 38.), "Garder", Some(ic::CHECK), Kind::Main, Act::Display("keep", 0));
        ui.button(r(c.x + w + S2, y + 48., w, 38.), "Revenir", None, Kind::Soft, Act::Display("back", 0));
        return y + 86. + P;
    }
    let mut y = back(ui, c, "Affichage", Panel::Screens, "Luminosité et réglages des écrans");
    let l = d.views();
    if l.is_empty() {
        ui.empty(r(c.x, y, c.w, 130.), ic::MONITOR, "Un seul écran branché", "Branche une télé ou un autre écran : il apparaît ici.");
        y += 134.;
    }
    let (n, now) = (cols(l.len()), d.now());
    for (i, v) in l.iter().enumerate() {
        let b = r(c.x + (i % n) as f32 * (CARD + S2), y + (i / n) as f32 * (124. + S2), CARD, 124.);
        let (on, seen) = (now == Some(*v), a.view == i);
        ui.card(b);
        ui.row_bg(key("view", i), b, false);
        if seen { ui.c.stroke(b.pad(1., 1.), R_CARD - 1., t.accent, 2.); }
        sketch(ui, r(b.x + 12., b.y + 12., b.w - 24., 50.), d, *v, seen);
        let (name, sub) = match v {
            View::Extend => ("Étendre".to_string(), "Un bureau par écran".to_string()),
            View::Twin => ("Dupliquer".into(), "La même image".into()),
            View::Only(k) => (format!("Écran {} seul", k + 1), d.list[*k].name.clone()),
        };
        ui.c.text(&name, r(b.x + 6., b.y + 70., b.w - 12., 20.), Font::Strong, 13.5, t.ink, Al::M);
        ui.c.text(&if on { "En ce moment".into() } else if a.showing && seen { "Un instant…".into() } else { sub }, r(b.x + 8., b.y + 91., b.w - 16., 18.), Font::Text, 11.5, if on { t.accent_ink } else { t.muted }, Al::M);
        ui.c.text(&format!("{}", i + 1), r(b.x + 8., b.y + 7., 14., 14.), Font::Text, 11., t.muted, Al::M);
        ui.hit(b, Act::Display("view", i));
    }
    y += l.len().div_ceil(n) as f32 * (124. + S2);
    if !l.is_empty() {
        ui.text("Win+P plusieurs fois, puis relâche.", r(c.x + 2., y + 2., c.w - 160., 32.), Font::Text, 12.5, t.muted);
    }
    let w = ui.button_w("Écran sans fil", false);
    ui.button(r(c.right() - w, y + 2., w, 32.), "Écran sans fil", None, Kind::Ghost, Act::Display("cast", 0));
    y + 34. + P
}
