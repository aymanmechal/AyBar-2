//! Alléger ce PC : démarrage de Windows, jeux, effets.
use super::P;
use crate::bar::app_icon;
use crate::app::*;
use crate::ui::{icons as ic, *};

pub fn lighten(ui: &mut Ui, a: &App, c: R) -> f32 {
    const ROW: f32 = 46.;
    let t = ui.t;
    let mut y = super::system::back(ui, c, "Alléger ce PC", Panel::Monitor, "Retour à Ressources");
    let Some(s) = &a.light else { ui.text("Lecture…", r(c.x + 2., y, c.w, 40.), Font::Text, 13.5, t.muted); return y + 44. + P };
    let (n, ram) = s.advised().fold((0, 0.), |(n, m), i| (n + 1, m + i.ram));
    let saved = s.saved(&a.cut_now);
    let b = r(c.x, y, c.w, 76.);
    ui.card(b);
    let big = if n > 0 { format!("{n} app{} à couper", if n > 1 { "s" } else { "" }) } else if saved > 0. { format!("{} de moins", size(saved)) } else { "Déjà léger".into() };
    let sub = if n > 0 && ram > 0. { format!("{} utilisés en ce moment", size(ram)) } else if n > 0 { "Elles se lancent avec Windows".into() } else if saved > 0. { "Au prochain démarrage du PC".into() } else { "Rien d'inutile au démarrage".into() };
    ui.text(&big, r(b.x + S4, b.y + 14., b.w - 160., 28.), Font::Title, 20., t.ink);
    ui.text(&sub, r(b.x + S4, b.y + 43., b.w - 160., 18.), Font::Text, 12.5, t.muted);
    let k = |w: f32| r(b.right() - S4 - w, b.cy() - 18., w, 36.);
    if n > 0 { let w = ui.button_w("Couper", false); ui.button(k(w), "Couper", None, Kind::Main, Act::LightenAll); }
    else if !a.cfg.cut.is_empty() { let w = ui.button_w("Tout rendre", false); ui.button(k(w), "Tout rendre", None, Kind::Soft, Act::LightenBack); }
    y = b.bottom() + S4;

    y = ui.section(c.x, y, c.w, "Lancées avec Windows");
    if s.items.is_empty() { let b = r(c.x, y, c.w, 48.); ui.card(b); ui.text("Aucune app à toi", r(b.x + S4, b.y, b.w, b.h), Font::Text, 13.5, t.muted); y = b.bottom(); }
    else {
        let total = s.items.len() as f32 * ROW + 4.;
        let b = r(c.x, y, c.w, total.min(4.5 * ROW));
        ui.card(b);
        ui.scroll("lighten", b, total, |ui, y0| for (i, x) in s.items.iter().enumerate() {
            let k = r(b.x + 2., y0 + 2. + i as f32 * ROW, b.w - 4., ROW);
            if i > 0 { ui.filet(k.x + 46., k.y, k.w - 46. - S4); }
            let im = a.icon(&x.path);
            app_icon(ui.c, &t, im.as_deref(), &x.name, r(k.x + 12., k.cy() - 12., 24., 24.));
            ui.text(&x.name, r(k.x + 48., k.y + 5., k.w - 120., 19.), Font::Strong, 13.5, if x.on { t.ink } else { t.muted });
            let ram = if x.ram > 0. { size(x.ram) } else { "pas lancée".into() };
            ui.text(&if !x.on { "Coupée. Tu peux toujours l'ouvrir".into() } else if x.advised { format!("Inutile au démarrage · {ram}") } else { ram }, r(k.x + 48., k.y + 24., k.w - 120., 16.), Font::Text, 12., t.muted);
            ui.toggle(k.right() - 14., k.cy(), x.on, &x.id, Act::Lighten(x.id.clone(), !x.on));
        });
        y = b.bottom();
    }
    y += S2;
    let kept = match s.kept { 0 => String::new(), 1 => "1 app à garder allumée".into(), n => format!("{n} apps à garder allumées") };
    ui.text(&kept, r(c.x + 2., y, c.w - 180., 30.), Font::Text, 12.5, t.muted);
    if s.shared > 0 {
        let l = format!("{} dans Windows", if s.shared == 1 { "1 autre".to_string() } else { format!("{} autres", s.shared) });
        let w = ui.button_w(&l, true);
        ui.button(r(c.right() - w, y, w, 30.), &l, Some(ic::ARROW_SQUARE_OUT), Kind::Ghost, Act::OpenUrl("ms-settings:startupapps".into()));
    }
    y += 30. + S3;

    y = ui.section(c.x, y, c.w, "Tout seul");
    let b = r(c.x, y, c.w, 96.);
    ui.card(b);
    for (i, (id, name, help, on)) in [("game", "Priorité au jeu", "Plus de puissance, le fond au ralenti", a.cfg.game), ("recap", "Résumé après une partie", "Messages, tâches, score : ce que tu as raté", a.cfg.recap)].into_iter().enumerate() {
        let k = ui.setting(r(b.x, b.y + i as f32 * 48., b.w, 48.), name, help, 40.);
        ui.toggle(k.right(), k.cy(), on, id, Act::Set(id, if on { "non" } else { "oui" }.into()));
    }
    ui.filet(b.x + S4, b.y + 48., b.w - 2. * S4);
    y = b.bottom() + S4;

    y = ui.section(c.x, y, c.w, "Effets de Windows");
    let b = r(c.x, y, c.w, 84.);
    ui.card(b);
    for (i, (l, on, act)) in [("Transparence", s.clear, Act::Clear(!s.clear)), ("Animations", s.moves, Act::Moves(!s.moves))].into_iter().enumerate() {
        let k = ui.setting(r(b.x, b.y + i as f32 * 42., b.w, 42.), l, "", 40.);
        ui.toggle(k.right(), k.cy(), on, l, act);
    }
    ui.filet(b.x + S4, b.y + 42., b.w - 2. * S4);
    y = b.bottom() + S3;
    ui.c.para("Rien n'est supprimé et tout se rallume ici. Couper les effets aide surtout un vieux PC.", r(c.x + 2., y, c.w - 4., 36.), Font::Text, 12.5, t.muted);
    y + 36. + P
}
