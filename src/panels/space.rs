//! Réglage d'un espace : ses apps, l'ambiance autour, son allure.
use super::*;
use crate::core::deck::{Button, Mood, MODELS};

/// Panneaux qu'un espace peut épingler.
pub const PINS: [(&str, &str); 8] = [("sound", "Son"), ("media", "Musique"), ("discord", "Discord"), ("twitch", "Twitch"), ("monitor", "PC"), ("notes", "Notes"), ("todos", "Tâches"), ("timer", "Minuteur")];
const GLOWS: [(&str, &str); 4] = [("", "Inchangée"), ("cine", "Ciné"), ("equilibre", "Équilibrée"), ("off", "Éteinte")];

/// Nouvel espace : un modèle déjà rempli avec les apps d'ici, ou les fenêtres du moment.
pub fn models(ui: &mut Ui, a: &App, c: R) -> f32 {
    const ROW: f32 = 56.;
    let t = ui.t;
    let y = ui.head(r(c.x + 38., c.y, c.w - 38., 0.), "Nouvel espace", "");
    ui.icon_btn(r(c.x - 4., c.y, 32., 32.), ic::CARET_LEFT, "Retour", Act::Open(Panel::Deck));
    let k = r(c.x, y, c.w, MODELS.len() as f32 * ROW);
    ui.card(k);
    for (i, m) in MODELS.iter().enumerate() {
        let q = r(k.x, k.y + i as f32 * ROW, k.w, ROW);
        if i > 0 { ui.filet(q.x + 60., q.y, q.w - 60. - S4); }
        ui.row_bg(key("model", i), q.pad(2., 2.), false);
        let (col, b) = (parse(m.color).unwrap_or(t.accent), r(q.x + 12., q.cy() - 18., 36., 36.));
        ui.c.rect(b, R_CTL, col);
        ui.c.glyph(super::more::deck_icon(m.icon), b.cx(), b.cy(), 20., super::more::on(col), Font::Fill);
        let l = m.found(&a.index);
        let n = l.len().min(3);
        for (j, (name, path, _)) in l.iter().take(n).enumerate() {
            let im = a.icon(path);
            crate::bar::app_icon(ui.c, &t, im.as_deref(), name, r(q.right() - S3 - (n - j) as f32 * 24. + 4., q.cy() - 10., 20., 20.));
        }
        let w = q.w - 60. - S3 - n as f32 * 24.;
        ui.text(m.name, r(q.x + 60., q.y + 10., w, 19.), Font::Strong, 14., t.ink);
        ui.text(m.line, r(q.x + 60., q.y + 29., w, 17.), Font::Text, 12.5, t.muted);
        ui.hit(q, Act::SpaceFrom(i));
    }
    let y = k.bottom() + S3;
    ui.button(r(c.x, y, c.w, 38.), "Avec mes fenêtres ouvertes", Some(ic::APP_WINDOW), Kind::Soft, Act::SpaceNew);
    y + 38. + P
}
pub fn edit(ui: &mut Ui, a: &App, c: R, b: &Button) -> f32 {
    let on = a.cfg.live.as_ref().is_some_and(|l| l.id == b.id);
    ui.segments(r(c.x, c.y, c.w, 36.), "space", &[("Apps", None), ("Ambiance", None), ("Allure", None)], a.space_tab, Act::SpaceTab);
    let c = r(c.x, c.y + 36. + S3, c.w, 0.);
    let m = b.mood.clone().unwrap_or_default();
    let y = match a.space_tab { 0 => list(ui, a, c, b, &m), 1 => mood(ui, a, c, &m), _ => super::more::button_look(ui, c, b) } + S3;
    ui.button(r(c.x, y, c.w, 38.), if on { "Quitter cet espace" } else { "Lancer cet espace" }, Some(if on { ic::X } else { ic::PLAY }), Kind::Main, Act::Deck(b.id.clone()));
    y + 38. + P
}
fn list(ui: &mut Ui, a: &App, c: R, b: &Button, m: &Mood) -> f32 {
    const ROW: f32 = 48.;
    let t = ui.t;
    let mut y = c.y;
    let n = b.wins.len();
    if n == 0 { ui.empty(r(c.x, y, c.w, 96.), ic::APP_WINDOW, "Aucune app", "Ajoute celles qui doivent s'ouvrir"); y += 96. + S2; } else {
        let k = r(c.x, y, c.w, n.min(5) as f32 * ROW);
        ui.card(k);
        ui.scroll("space", k, n as f32 * ROW, |ui, y0| for (i, p) in b.wins.iter().enumerate() {
            let q = r(k.x, y0 + i as f32 * ROW, k.w, ROW);
            if i > 0 { ui.filet(q.x + 46., q.y, q.w - 46. - S4); }
            let im = a.icon(&p.path);
            crate::bar::app_icon(ui.c, &t, im.as_deref(), &p.name, r(q.x + 12., q.cy() - 12., 24., 24.));
            let w = q.w - 48. - 108.;
            ui.text(&p.name, r(q.x + 48., q.y + 6., w, 19.), Font::Strong, 13.5, t.ink);
            let s = if p.low { "Réduite une fois ouverte" } else if p.size.0 == 0 { "Là où elle s'ouvre" } else if p.screen == (0, 0) { "Écran principal" } else if p.screen.0 < 0 { "Écran de gauche" } else if p.screen.0 > 0 { "Écran de droite" } else { "Autre écran" };
            ui.text(s, r(q.x + 48., q.y + 25., w, 16.), Font::Text, 12., t.muted);
            let z = |i: f32| r(q.right() - 106. + i * 33., q.cy() - 15., 30., 30.);
            if i > 0 { ui.icon_btn(z(0.), ic::CARET_UP, "Lancer plus tôt", Act::SpaceUp(i)); }
            if p.low { ui.c.rect(z(1.), R_CTL, t.accent_soft); }
            ui.icon_btn_c(z(1.), ic::MINUS, if p.low { "La laisser visible" } else { "La réduire une fois ouverte" }, if p.low { t.accent_ink } else { t.muted }, Font::Icon, Act::SpaceLow(i));
            ui.icon_btn(z(2.), ic::X, "Retirer de l'espace", Act::SpaceDel(i));
        });
        y = k.bottom() + S2;
    }
    ui.field(r(c.x, y, c.w, 38.), Some(ic::PLUS), &a.deck_value, a.focus == Some(Field::DeckValue), "Ajouter une app", Field::DeckValue);
    y += 38. + S2;
    if !a.space_found.is_empty() {
        let k = r(c.x, y, c.w, a.space_found.len() as f32 * 40.);
        ui.card(k);
        for (i, (name, path)) in a.space_found.iter().enumerate() {
            let q = r(k.x, k.y + i as f32 * 40., k.w, 40.);
            ui.row_bg(key("space-add", i), q.pad(2., 2.), i == 0);
            let im = a.icon(path);
            crate::bar::app_icon(ui.c, &t, im.as_deref(), name, r(q.x + 12., q.cy() - 11., 22., 22.));
            ui.text(name, r(q.x + 46., q.y, q.w - 60., q.h), Font::Strong, 13.5, t.ink);
            ui.hit(q, Act::SpaceAdd(i));
        }
        return k.bottom();
    }
    if n > 1 {
        let k = r(c.x, y, c.w, 54.);
        ui.card(k);
        let q = ui.setting(k, "L'une après l'autre", "Attend chaque fenêtre, et ton accord", 40.);
        ui.toggle(q.right(), q.cy(), m.chain, "chain", Act::SpaceChain);
        y += 54. + S2;
    }
    ui.button(r(c.x, y, c.w, 34.), "Reprendre mes fenêtres d'en ce moment", Some(ic::ARROW_CLOCKWISE), Kind::Ghost, Act::SpaceAgain);
    y + 34.
}
fn mood(ui: &mut Ui, a: &App, c: R, m: &Mood) -> f32 {
    let t = ui.t;
    let mut y = c.y;
    if a.screens.len() > 1 {
        y = ui.section(c.x, y, c.w, if a.screens.len() > 2 { "Les autres écrans" } else { "L'autre écran" });
        ui.segments(r(c.x, y, c.w, 36.), "sveil", &[("Inchangé", None), ("Sombre", None), ("Noir", None)], m.veil.min(2) as usize, |i| Act::SpaceVeil(i as u8));
        y += 36. + S4;
    }
    if a.lueur.up || a.lueur.installed {
        y = ui.section(c.x, y, c.w, "Lueur");
        ui.segments(r(c.x, y, c.w, 36.), "sglow", &GLOWS.map(|g| (g.1, None)), GLOWS.iter().position(|g| g.0 == m.glow).unwrap_or(0), |i| Act::SpaceGlow(GLOWS[i].0));
        y += 36. + S4;
    }
    if !a.cfg.profiles.is_empty() {
        y = ui.section(c.x, y, c.w, "Barre");
        let l: Vec<(&str, &str)> = std::iter::once(("", "Inchangée")).chain(a.cfg.profiles.iter().map(|p| (p.id.as_str(), p.name.as_str()))).collect();
        let w = (c.w - 2. * 6.) / 3.;
        for (i, (id, name)) in l.iter().enumerate() { ui.button(r(c.x + (i % 3) as f32 * (w + 6.), y + (i / 3) as f32 * 38., w, 32.), name, None, if m.bar == *id { Kind::Main } else { Kind::Soft }, Act::SpaceBar(id.to_string())); }
        y += l.len().div_ceil(3) as f32 * 38. + S2;
    }
    y = ui.section(c.x, y, c.w, "Panneaux épinglés");
    let w = (c.w - 3. * 6.) / 4.;
    for (i, (id, name)) in PINS.into_iter().enumerate() {
        let on = m.panels.iter().any(|p| p.0 == id);
        ui.button(r(c.x + (i % 4) as f32 * (w + 6.), y + (i / 4) as f32 * 38., w, 32.), name, None, if on { Kind::Main } else { Kind::Soft }, Act::SpacePin(id));
    }
    y += 76.;
    ui.text("Déplace-les une fois l'espace lancé : leur place est retenue.", r(c.x + 2., y, c.w, 18.), Font::Text, 12., t.muted);
    y += 18. + S4;
    let k = r(c.x, y, c.w, 54.);
    ui.card(k);
    let q = ui.setting(k, "Couper les notifications", "Rendues quand tu quittes l'espace", 40.);
    ui.toggle(q.right(), q.cy(), m.quiet, "squiet", Act::SpaceQuiet);
    y + 54.
}
