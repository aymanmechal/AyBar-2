//! Réglages : trois onglets, une carte par sujet.
use super::*;
use crate::core::config::TILES;

pub fn settings(ui: &mut Ui, a: &App, c: R) -> f32 {
    let t = ui.t;
    let g = &a.cfg;
    let mut y = ui.head(c, "Réglages", "");
    ui.segments(r(c.right() - 330., c.y - 1., 330., 36.), "tabs", &[("Apparence", None), ("Tuiles", None), ("Comportement", None)], a.tab, Act::Tab);
    y += S1;
    let rh = 60.;
    let card = |ui: &mut Ui, y: f32, n: usize| -> R { let b = r(c.x, y, c.w, n as f32 * rh); ui.card(b); for i in 1..n { ui.filet(b.x + S4, b.y + i as f32 * rh, b.w - 2. * S4); } b };
    let row = |b: R, i: usize| r(b.x, b.y + i as f32 * rh, b.w, rh);
    let pos = |l: &[&str], v: &str| l.iter().position(|x| *x == v).unwrap_or(0);
    let on = |v: bool| if v { "non" } else { "oui" }.to_string();
    match a.tab {
        0 => {
            let b = card(ui, y, 5);
            let k = ui.setting(row(b, 0), "Thème", "Auto suit Windows", 270.);
            const M: [&str; 3] = ["auto", "clair", "sombre"];
            ui.segments(r(k.x, k.cy() - 18., k.w, 36.), "mode", &[("Auto", Some(ic::CIRCLE_HALF)), ("Clair", Some(ic::SUN)), ("Sombre", Some(ic::MOON))], pos(&M, &g.mode), |i| Act::Set("mode", M[i].into()));
            let help = if g.accent == "fond" && a.wall.is_none() { "Pas de couleur franche dans ton fond d'écran" } else { "Boutons, sélection et progression" };
            let k = ui.setting(row(b, 1), "Couleur", help, 4. * 40.);
            for (i, (id, name)) in ACCENTS.iter().enumerate() {
                let (cx, cy) = (k.x + 20. + i as f32 * 40., k.cy());
                let hot = ui.hot(r(cx - 18., cy - 18., 36., 36.));
                let z = ui.spring(key("acc", i), if hot { 1.1 } else { 1. }, 32., 0.3);
                if *id == "fond" { let l: Vec<C> = (0..7).map(|i| hsl(i as f32 / 6., 0.8, 0.65)).collect(); ui.c.ramp(r(cx - 12. * z, cy - 12. * z, 24. * z, 24. * z), 12., &l); }
                else { ui.c.circle(cx, cy, 12. * z, theme(a.dark(), id, None).accent); }
                if g.accent == *id { ui.c.ring(cx, cy, 15.5, 2., 1., t.ink, t.ink); }
                ui.hit_tip(r(cx - 18., cy - 18., 36., 36.), Act::Set("accent", id.to_string()), name);
            }
            const S: [&str; 3] = ["s", "m", "l"];
            let k = ui.setting(row(b, 2), "Taille", "", 270.);
            ui.segments(r(k.x, k.cy() - 18., k.w, 36.), "size", &[("Petite", None), ("Moyenne", None), ("Grande", None)], pos(&S, &g.size), |i| Act::Set("size", S[i].into()));
            const F: [&str; 3] = ["tous", "calme", "aucun"];
            let k = ui.setting(row(b, 3), "Effets", ["Les apps grossissent et sautent", "Une lumière suit la souris", "Rien ne bouge"][pos(&F, &g.fx)], 270.);
            ui.segments(r(k.x, k.cy() - 18., k.w, 36.), "fx", &[("Tous", None), ("Lumière", None), ("Aucun", None)], pos(&F, &g.fx), |i| Act::Set("fx", F[i].into()));
            let k = ui.setting(row(b, 4), "Position", "", 270.);
            ui.segments(r(k.x, k.cy() - 18., k.w, 36.), "top", &[("En bas", None), ("En haut", None)], g.top as usize, |i| Act::Set("top", if i == 1 { "oui" } else { "non" }.into()));
            b.bottom() + P
        }
        1 => {
            ui.text("Les flèches changent l'ordre dans la barre.", r(c.x + 2., y, c.w, 20.), Font::Text, 13., t.muted);
            y += 28.;
            // d'abord les tuiles affichées, dans l'ordre de la barre
            let mut l: Vec<usize> = g.tiles.iter().filter_map(|x| TILES.iter().position(|t| t.0 == x)).collect();
            let shown = l.len();
            l.extend((0..TILES.len()).filter(|i| !g.tiles.iter().any(|x| x == TILES[*i].0)));
            let rh = 52.;
            let vh = rh * 9.5;
            ui.card(r(c.x, y, c.w, vh));
            ui.scroll("tiles", r(c.x, y, c.w, vh), l.len() as f32 * rh, |ui, y0| for (n, i) in l.iter().enumerate() {
                let b = r(c.x, y0, c.w - 6., 0.);
                let (id, name, help) = TILES[*i];
                let k = r(b.x, b.y + n as f32 * rh, b.w, rh);
                if n > 0 { ui.filet(k.x + S4, k.y, k.w - 2. * S4); }
                let on = n < shown;
                let e = ui.setting(k, name, help, 122.);
                if on && n > 0 { ui.icon_btn(r(e.x, k.cy() - 16., 32., 32.), ic::CARET_UP, "Avancer", Act::TileMove(*i, -1)); }
                if on && n + 1 < shown { ui.icon_btn(r(e.x + 34., k.cy() - 16., 32., 32.), ic::CARET_DOWN, "Reculer", Act::TileMove(*i, 1)); }
                ui.toggle(e.right(), k.cy(), on, id, Act::Tile(*i));
            });
            y + vh + P
        }
        _ => {
            let b = card(ui, y, 7);
            let l = [
                ("replace", "Remplacer la barre de Windows", if a.v1 { "Quitte d'abord AyBar 1" } else { "Elle revient dès que tu quittes AyBar" }, g.replace), ("winkey", "La touche Windows ouvre AyBar", if g.replace { "Win+1 à 9 : tes apps, dans l'ordre" } else { "Quand AyBar remplace la barre" }, g.winkey), ("login", "Lancer au démarrage", "", g.login),
                ("screens", "Sur tous les écrans", "", g.all_screens), ("stretch", "S'étendre avec une fenêtre agrandie", "La barre prend toute la largeur", g.stretch),
                ("autohide", "Masquer automatiquement", "Touche le bord de l'écran pour la revoir", g.autohide),
            ];
            for (i, (id, name, help, v)) in l.into_iter().enumerate() { let k = ui.setting(row(b, i), name, help, 40.); ui.toggle(k.right(), k.cy(), v, id, Act::Set(id, on(v))); }
            let k = ui.setting(row(b, 6), "Ville pour la météo", "", 240.);
            ui.field(r(k.x, k.cy() - 19., k.w, 38.), Some(ic::CLOUD_SUN), &a.city, a.focus == Some(Field::City), g.city.as_ref().map(|c| c.name.as_str()).unwrap_or("Ta ville"), Field::City);
            y = b.bottom() + S4;
            ui.text(concat!("AyBar ", env!("CARGO_PKG_VERSION")), r(c.x + 2., y, 200., 36.), Font::Text, 12.5, t.muted);
            ui.button(r(c.right() - 130., y, 130., 36.), "Quitter AyBar", None, Kind::Danger, Act::Quit);
            y + 36. + P
        }
    }
}
