//! Panneaux. Chacun se dessine à partir de l'état et renvoie sa hauteur ; la fenêtre s'y adapte.
mod daily;
mod settings;
mod start;
mod system;
use crate::app::*;
use crate::ui::{icons as ic, *};

/// Marge intérieure commune.
pub const P: f32 = S4;

pub fn width(p: &Panel) -> f32 {
    match p { Panel::Start => 580., Panel::Settings => 560., Panel::Menu(_) => 256., Panel::Folder(_) => 348., Panel::Agenda => 348., _ => 372. }
}
/// `h` : hauteur connue (celle de l'image d'avant). Renvoie la vraie.
pub fn draw(ui: &mut Ui, a: &App, p: &Panel, h: f32) -> f32 {
    let w = width(p);
    let t = ui.t;
    let b = r(0., 0., w, h);
    ui.c.rect(b, R_WIN, t.bg);
    ui.c.stroke(b, R_WIN, t.line, 1.);
    ui.hit(b, Act::None);
    let c = r(P, P, w - 2. * P, 0.);
    match p {
        Panel::Start => start::start(ui, a, c),
        Panel::Folder(id) => start::folder(ui, a, c, id),
        Panel::Now => daily::now(ui, a, c),
        Panel::Agenda => daily::agenda(ui, a, c),
        Panel::Clip => daily::clip(ui, a, c),
        Panel::System => system::system(ui, a, c),
        Panel::Monitor => system::monitor(ui, a, c),
        Panel::Ai => system::ai(ui, a, c),
        Panel::Settings => settings::settings(ui, a, c),
        Panel::Menu(l) => menu(ui, l, w),
    }
}
fn menu(ui: &mut Ui, l: &[Item], w: f32) -> f32 {
    let t = ui.t;
    let mut y = 8.;
    for (i, it) in l.iter().enumerate() {
        if it.act == Act::None {
            if it.label.is_empty() { ui.filet(14., y + 4., w - 28.); y += 9.; continue; }
            ui.text(&it.label, r(18., y, w - 36., 30.), Font::Title, 15., t.ink);
            y += 32.;
            continue;
        }
        let b = r(8., y, w - 16., 34.);
        ui.row_bg(key("menu", i), b, false);
        let c = if it.danger { t.danger } else { t.ink };
        ui.c.icon(it.icon, b.x + 18., b.cy(), 17., if it.danger { t.danger } else { t.muted });
        ui.text(&it.label, r(b.x + 36., b.y, b.w - 44., b.h), Font::Text, 13.5, c);
        ui.hit(b, it.act.clone());
        y += 34.;
    }
    y + 8.
}
/// Bouton « Réglages » des en-têtes.
fn gear(ui: &mut Ui, c: R) { ui.icon_btn(r(c.right() - 32., c.y, 32., 32.), ic::GEAR_SIX, "Réglages", Act::Open(Panel::Settings)) }
