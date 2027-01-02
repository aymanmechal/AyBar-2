//! Où s'ouvrent les apps : la carte des écrans, et une ligne par app.
use super::*;
use crate::bar::app_icon;
use crate::core::places::Place;

/// Écrans réunis : coin en haut à gauche, largeur et hauteur.
fn span(a: &App) -> (i32, i32, i32, i32) {
    let l = &a.screens;
    let (x0, y0) = (l.iter().map(|s| s.at.0).min().unwrap_or(0), l.iter().map(|s| s.at.1).min().unwrap_or(0));
    (x0, y0, l.iter().map(|s| s.at.0 + s.size.0).max().unwrap_or(1920) - x0, l.iter().map(|s| s.at.1 + s.size.1).max().unwrap_or(1080) - y0)
}
/// Points de la carte par pixel d'écran, pour une carte large de `w`.
pub fn map_scale(a: &App, w: f32) -> f32 { let s = span(a); ((w - 16.) / s.2.max(1) as f32).min(220. / s.3.max(1) as f32) }
fn origin(a: &App, r: R, k: f32) -> (f32, f32) { let s = span(a); (r.x + (r.w - s.2 as f32 * k) / 2. - s.0 as f32 * k, r.y + 8. - s.1 as f32 * k) }
/// Rectangle d'une app sur la carte ; rien si son écran n'est pas branché.
pub fn map_rect(a: &App, m: R, k: f32, p: &Place) -> Option<R> {
    let s = a.screens.iter().find(|s| s.at.0.abs_diff(p.screen.0) < 9 && s.at.1.abs_diff(p.screen.1) < 9)?;
    let o = origin(a, m, k);
    let (x, y) = (o.0 + s.at.0 as f32 * k, o.1 + s.at.1 as f32 * k);
    if p.max { return Some(r(x, y, s.size.0 as f32 * k, s.size.1 as f32 * k).pad(2., 2.)); }
    Some(r(x + p.at.0 as f32 * k, y + p.at.1 as f32 * k, p.size.0 as f32 * k, p.size.1 as f32 * k).pad(1., 1.))
}
/// Des plus grandes aux plus petites : aucune n'est cachée par une autre.
pub fn map_order(a: &App) -> Vec<usize> {
    let l = &a.cfg.places;
    let mut o: Vec<usize> = (0..l.len()).collect();
    o.sort_by_key(|i| std::cmp::Reverse(if l[*i].max { i64::MAX } else { l[*i].size.0 as i64 * l[*i].size.1 as i64 }));
    o
}
pub fn places(ui: &mut Ui, a: &App, c: R) -> f32 {
    let t = ui.t;
    let l = &a.cfg.places;
    let mut y = ui.head(c, "Où s'ouvrent tes apps", "");
    if let Some((_, _, n)) = &a.script {
        let b = r(c.x, y, c.w, 60.);
        ui.c.rect(b, R_CARD, t.accent_soft);
        ui.text("Ton script Fenetres est là", r(b.x + S4, b.y + 11., b.w - 130., 20.), Font::Strong, 14., t.ink);
        ui.text(&format!("{n} apps. AyBar prend sa suite et l'arrête"), r(b.x + S4, b.y + 32., b.w - 130., 16.), Font::Text, 12., t.muted);
        let w = ui.button_w("Reprendre", false);
        ui.button(r(b.right() - w - 12., b.cy() - 18., w, 36.), "Reprendre", None, Kind::Main, Act::PlaceImport);
        y = b.bottom() + S2;
    }
    // la carte
    let k = map_scale(a, c.w);
    let m = r(c.x, y, c.w, span(a).3 as f32 * k + 16.);
    ui.c.rect(m, R_CARD, t.sunk);
    let o = origin(a, m, k);
    for s in &a.screens {
        let b = r(o.0 + s.at.0 as f32 * k, o.1 + s.at.1 as f32 * k, s.size.0 as f32 * k, s.size.1 as f32 * k).pad(1.5, 1.5);
        ui.c.rect(b, 6., t.surface);
    }
    ui.hit(m, Act::PlaceMap);
    let sel = a.place_sel.filter(|i| *i < l.len());
    for i in map_order(a).into_iter().filter(|i| Some(*i) != sel).chain(sel) {
        let Some(b) = map_rect(a, m, k, &l[i]) else { continue };
        let on = Some(i) == sel;
        let b = r(ui.spring(key("plx", i), b.x, 40., 0.), ui.spring(key("ply", i), b.y, 40., 0.), ui.spring(key("plw", i), b.w, 40., 0.), ui.spring(key("plh", i), b.h, 40., 0.));
        ui.c.rect(b, 5., if on { t.accent_soft } else { t.surface.mix(t.accent_soft, 0.6).a(0.94) });
        ui.c.stroke(b, 5., if on { t.accent } else { t.line.mix(t.muted, 0.3) }, if on { 2. } else { 1. });
        let q = 22f32.min(b.w - 6.).min(b.h - 6.);
        if q > 8. { let im = a.icon(&l[i].path); app_icon(ui.c, &t, im.as_deref(), &l[i].name, r(b.cx() - q / 2., b.cy() - q / 2., q, q)); }
        if on && !l[i].max { ui.c.rect(r(b.right() - 9., b.bottom() - 9., 7., 7.), 2., t.accent); }
    }
    // par-dessus les fenêtres : on sait toujours quel écran est lequel
    for (i, s) in a.screens.iter().enumerate() {
        let n = if s.main { "Principal".to_string() } else { format!("Écran {}", i + 1) };
        let w = ui.c.g.measure(&n, Font::Strong, 11.) + 14.;
        let b = r(o.0 + (s.at.0 as f32 + s.size.0 as f32 / 2.) * k - w / 2., o.1 + (s.at.1 + s.size.1) as f32 * k - 23., w, 17.);
        ui.c.rect(b, 8.5, t.surface);
        ui.c.text(&n, b, Font::Strong, 11., t.muted, Al::M);
    }
    y = m.bottom() + S2;
    if sel.is_some() {
        let w = (c.w - 2. * 6.) / 3.;
        for (i, n) in ["Moitié gauche", "Moitié droite", "Agrandie"].into_iter().enumerate() { ui.button(r(c.x + i as f32 * (w + 6.), y, w, 34.), n, None, Kind::Soft, Act::PlaceTo(i)); }
        y += 34. + S2;
    } else { ui.text(if l.is_empty() { "Ajoute une app ci-dessous : AyBar retient sa place actuelle." } else { "Glisse une fenêtre sur la carte, ou son coin pour sa taille." }, r(c.x + 2., y, c.w, 24.), Font::Text, 12.5, t.muted); y += 24. + S2; }
    if !l.is_empty() {
        let h = l.len().min(5) as f32 * 44. + if l.len() > 5 { 20. } else { 0. };
        ui.card(r(c.x, y, c.w, h));
        ui.scroll("places", r(c.x, y, c.w, h), l.len() as f32 * 44., |ui, y0| for (i, p) in l.iter().enumerate() {
            let k = r(c.x, y0 + i as f32 * 44., c.w - 6., 44.);
            ui.row_bg(key("plrow", i), k.pad(4., 2.), Some(i) == sel);
            ui.hit(k, Act::PlaceSel(i));
            let im = a.icon(&p.path);
            app_icon(ui.c, &t, im.as_deref(), &p.name, r(k.x + 12., k.cy() - 12., 24., 24.));
            ui.text(&p.name, r(k.x + 48., k.y + 4., k.w - 100., 20.), Font::Strong, 13.5, t.ink);
            let n = a.screens.iter().position(|s| s.at.0.abs_diff(p.screen.0) < 9 && s.at.1.abs_diff(p.screen.1) < 9);
            let on = match n { Some(i) if a.screens[i].main => "Écran principal".to_string(), Some(i) => format!("Écran {}", i + 1), None => "Écran débranché".into() };
            ui.text(&if p.max { format!("{on} · agrandie") } else { format!("{on} · {} × {}", p.size.0, p.size.1) }, r(k.x + 48., k.y + 23., k.w - 100., 16.), Font::Text, 12., t.muted);
            ui.icon_btn(r(k.right() - 40., k.cy() - 16., 32., 32.), ic::TRASH, "Oublier sa place", Act::PlaceForget(i));
        });
        y += h + S2;
    }
    // apps ouvertes sans place retenue
    let mut new: Vec<&Win> = vec![];
    for w in &a.wins { if !w.min && !l.iter().any(|p| p.app == w.app) && !new.iter().any(|n| n.key == w.key) { new.push(w); } }
    if !new.is_empty() {
        let b = r(c.x, y, c.w, 48.);
        ui.card(b);
        ui.text("Ajouter", r(b.x + S4, b.y, 70., b.h), Font::Strong, 13., t.ink);
        let n = ((b.w - 96.) / 40.) as usize;
        for (i, w) in new.iter().take(n).enumerate() {
            let q = r(b.x + 84. + i as f32 * 40., b.y + 6., 36., 36.);
            ui.row_bg(key("pladd", i), q, false);
            let im = a.icon(&w.exe);
            let name = a.named(&w.key, &crate::sys::stats::nice(&w.exe));
            app_icon(ui.c, &t, im.as_deref(), &name, q.pad(6., 6.));
            ui.hit_tip(q, Act::PlaceKeep(w.key.clone()), &format!("{name} : toujours l'ouvrir où elle est"));
        }
        y = b.bottom() + S2;
    }
    if !l.is_empty() {
        ui.button(r(c.x, y, c.w, 38.), "Tout remettre en place", Some(ic::LAYOUT), Kind::Main, Act::PlaceAll);
        y += 38. + 6.;
        ui.c.text("Ctrl+Alt+Maj : F retient la fenêtre active, X l'oublie, R remet tout", r(c.x, y, c.w, 18.), Font::Text, 11.5, t.muted, Al::M);
        y += 18.;
    }
    y + P
}
