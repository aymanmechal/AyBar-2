//! Profils de barre : la bande de choix dans les réglages, les modèles, et les réglages d'un profil.
use super::*;
use crate::core::{config::Pin, profile::{Profile, BASES, HOME, LOGO, MAX, MODELS}};

/// Pastille d'un profil, à sa couleur.
fn mark(c: &Canvas, b: R, icon: &str, color: &str, t: &Theme) {
    let col = parse(color);
    c.rect(b, b.w * 0.28, col.unwrap_or(t.accent));
    c.glyph(super::more::deck_icon(icon), b.cx(), b.cy(), b.w * 0.58, col.map_or(t.on_accent, super::more::on), Font::Fill);
}
/// En haut des tuiles : le profil qu'on règle est celui qu'on porte. Rend le y du dessous.
pub fn strip(ui: &mut Ui, a: &App, c: R) -> f32 {
    let t = ui.t;
    let l = &a.cfg.profiles;
    let mut y = c.y;
    if l.is_empty() {
        let b = r(c.x, y, c.w, 56.);
        ui.card(b);
        let k = ui.setting(b, "Une barre pour chaque moment", "Étude, jeu, film : change tout d'un clic", 150.);
        ui.button(r(k.right() - 144., k.cy() - 17., 144., 34.), "Créer un profil", Some(ic::PLUS), Kind::Soft, Act::Open(Panel::Profiles));
        return b.bottom() + S3;
    }
    let (n, end) = (4, c.w - 78.);
    let w = (end - (n - 1) as f32 * 6.) / n as f32;
    for (i, p) in l.iter().enumerate() {
        let b = r(c.x + (i % n) as f32 * (w + 6.), y + (i / n) as f32 * 44., w, 38.);
        let on = p.id == a.cfg.profile;
        let v = ui.ease(key(&p.id, 61), if on { 1. } else { 0. });
        ui.card(b);
        ui.row_bg(key(&p.id, 62), b, on);
        ui.c.stroke(b, R_CARD, t.line.mix(t.accent, v), 1. + 0.6 * v);
        mark(ui.c, r(b.x + 8., b.cy() - 11., 22., 22.), &p.icon, &p.color, &t);
        ui.text(&p.name, r(b.x + 37., b.y, b.w - 42., b.h), Font::Strong, 13., t.ink);
        ui.hit(b, Act::Profile(p.id.clone()));
    }
    ui.icon_btn(r(c.right() - 70., y + 3., 32., 32.), ic::SLIDERS_HORIZONTAL, "Régler ce profil", Act::Open(Panel::Profile(a.cfg.profile.clone())));
    if l.len() < MAX { ui.icon_btn(r(c.right() - 34., y + 3., 32., 32.), ic::PLUS, "Nouveau profil", Act::Open(Panel::Profiles)); }
    y += l.len().div_ceil(n) as f32 * 44. - 6.;
    y + S3
}
/// Les barres de base, deux par ligne. `on` : celle qu'on porte. Rend le y du dessous.
pub fn bases(ui: &mut Ui, c: R, on: Option<usize>, act: impl Fn(usize) -> Act) -> f32 {
    const H: f32 = 54.;
    let t = ui.t;
    let w = (c.w - S2) / 2.;
    for (i, x) in BASES.iter().enumerate() {
        let b = r(c.x + (i % 2) as f32 * (w + S2), c.y + (i / 2) as f32 * (H + S2), w, H);
        let v = ui.ease(key("base", i), if on == Some(i) { 1. } else { 0. });
        ui.card(b);
        ui.row_bg(key("baseh", i), b, false);
        ui.c.rect(b, R_CARD, t.accent_soft.a(v));
        ui.c.stroke(b, R_CARD, t.line.mix(t.accent, v), 1. + 0.6 * v);
        mark(ui.c, r(b.x + 10., b.cy() - 15., 30., 30.), LOGO, "", &t);
        ui.text(x.name, r(b.x + 50., b.y + 9., b.w - 56., 19.), Font::Strong, 14., t.ink);
        ui.text(x.line, r(b.x + 50., b.y + 28., b.w - 56., 17.), Font::Text, 12., t.muted);
        ui.hit(b, act(i));
    }
    c.y + BASES.len().div_ceil(2) as f32 * (H + S2) - S2
}
pub fn models(ui: &mut Ui, a: &App, c: R) -> f32 {
    const ROW: f32 = 40.;
    let t = ui.t;
    let y = ui.head(r(c.x + 38., c.y, c.w - 38., 0.), "Nouveau profil", "");
    ui.icon_btn(r(c.x - 4., c.y, 32., 32.), ic::CARET_LEFT, "Retour", Act::Tab(1));
    let y = ui.section(c.x, y, c.w, "Barres de base");
    let y = bases(ui, r(c.x, y, c.w, 0.), None, Act::ProfileBase) + S4;
    let y = ui.section(c.x, y, c.w, "Pour un moment");
    let w = (c.w - S2) / 2.;
    for (i, m) in MODELS.iter().enumerate() {
        let b = r(c.x + (i % 2) as f32 * (w + S2), y + (i / 2) as f32 * (ROW + S2), w, ROW);
        ui.card(b);
        ui.row_bg(key("pmodel", i), b, false);
        mark(ui.c, r(b.x + 10., b.cy() - 12., 24., 24.), m.icon, m.color, &t);
        ui.text(m.name, r(b.x + 44., b.y, b.w - 50., b.h), Font::Strong, 13.5, t.ink);
        ui.hit_tip(b, Act::ProfileNew(Some(i)), m.line);
    }
    let y = y + MODELS.len().div_ceil(2) as f32 * (ROW + S2) - S2 + S3;
    ui.button(r(c.x, y, c.w, 38.), "À partir de ma barre actuelle", Some(ic::COPY), Kind::Soft, Act::ProfileNew(None));
    let y = y + 38. + S2;
    ui.c.text(if a.cfg.profiles.is_empty() { "Ta barre d'aujourd'hui est gardée, sous le nom « Habituel »." } else { "Tout se change après : tuiles, tailles et options." }, r(c.x, y, c.w, 20.), Font::Text, 12.5, t.muted, Al::M);
    y + 20. + P
}
pub fn edit(ui: &mut Ui, a: &App, c: R, id: &str) -> f32 {
    let t = ui.t;
    let Some(p) = a.cfg.profiles.iter().find(|p| p.id == id) else { return 80. };
    let mut y = ui.head(r(c.x + 38., c.y, c.w - 80., 0.), "Profil", "");
    ui.icon_btn(r(c.x - 4., c.y, 32., 32.), ic::CARET_LEFT, "Retour aux tuiles", Act::Tab(1));
    if id != HOME { ui.icon_btn(r(c.right() - 32., c.y, 32., 32.), ic::TRASH, "Supprimer ce profil", Act::ProfileDel(id.into())); }
    mark(ui.c, r(c.x, y, 40., 40.), &p.icon, &p.color, &t);
    ui.field(r(c.x + 48., y, c.w - 48., 40.), None, &a.profile_name, a.focus == Some(Field::ProfileName), "Nom du profil", Field::ProfileName);
    y += 40. + S3;
    y = super::more::look(ui, r(c.x, y, c.w, 0.), &p.icon, &p.color, |i| Act::ProfileIcon(id.into(), i), |h| Act::ProfileColor(id.into(), h)) + S2;
    let l: [(&str, &str, &'static str, bool); 3] = [("Couper les notifications", "Celles de Windows, rendues après", "quiet", p.quiet), ("Rien pour me distraire", "Ni pastille Discord, ni annonce de live", "calm", p.calm), ("Lancer un Focus", "Le minuteur part tout seul", "focus", p.focus)];
    let b = r(c.x, y, c.w, l.len() as f32 * 54.);
    ui.card(b);
    for (i, (name, help, k, on)) in l.into_iter().enumerate() {
        let q = r(b.x, b.y + i as f32 * 54., b.w, 54.);
        if i > 0 { ui.filet(q.x + S4, q.y, q.w - 2. * S4); }
        let q = ui.setting(q, name, help, 40.);
        ui.toggle(q.right(), q.cy(), on, k, Act::ProfileSet(id.into(), k));
    }
    y = b.bottom() + S4;
    if !a.cfg.pins.is_empty() { y = apps(ui, a, r(c.x, y, c.w, 0.), p); }
    let on = a.cfg.profile == id;
    ui.button(r(c.x, y, c.w, 38.), if on { "Choisir ses tuiles" } else { "Mettre ce profil" }, Some(if on { ic::SQUARES_FOUR } else { ic::CHECK }), Kind::Main, if on { Act::Tab(1) } else { Act::Profile(id.into()) });
    y + 38. + P
}
/// Apps et dossiers de la barre : un clic cache ou montre.
fn apps(ui: &mut Ui, a: &App, c: R, p: &Profile) -> f32 {
    let t = ui.t;
    let y = ui.section(c.x, c.y, c.w, "Apps montrées");
    const N: usize = 7;
    let w = c.w / N as f32;
    let rows = a.cfg.pins.len().div_ceil(N);
    let b = r(c.x, y, c.w, rows.min(2) as f32 * 44. + 8.);
    ui.card(b);
    ui.scroll("papps", b, rows as f32 * 44. + 8., |ui, y0| for (i, x) in a.cfg.pins.iter().enumerate() {
        let k = r(b.x + (i % N) as f32 * w + w / 2. - 18., y0 + 8. + (i / N) as f32 * 44., 36., 36.);
        let (id, name) = match x { Pin::App(x) => (crate::sys::apps::key_of(&x.path), &x.name), Pin::Folder(f) => (f.id.clone(), &f.name) };
        let off = p.hide.contains(&id);
        let z = ui.press(key(&id, 63), k);
        let q = k.pad(4., 4.).zoom(z);
        match x {
            Pin::App(x) => { let im = a.icon(&x.path); crate::bar::app_icon(ui.c, &t, im.as_deref(), name, q); }
            Pin::Folder(f) => { let col = parse(&f.color).unwrap_or(t.accent); ui.c.rect(q, R_CTL - 2., col); ui.c.glyph(ic::FOLDER_SIMPLE, q.cx(), q.cy(), 17., super::more::on(col), Font::Fill); }
        }
        if off { ui.c.rect(k.pad(2., 2.), R_CTL, t.surface.a(0.72)); ui.c.icon(ic::EYE_SLASH, k.cx(), k.cy(), 18., t.ink); }
        ui.hit_tip(k, Act::ProfileHide(p.id.clone(), id), &format!("{name} : {}", if off { "cachée ici, sauf ouverte" } else { "montrée" }));
    });
    b.bottom() + S4
}
