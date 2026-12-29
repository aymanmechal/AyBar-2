//! Grand rangement : le plan proposé, à changer avant de l'appliquer.
use super::P;
use crate::app::*;
use crate::bar::app_icon;
use crate::ui::{icons as ic, *};
use std::path::PathBuf;

const ROW: f32 = 44.;
const FILE: f32 = 40.;

pub fn sort(ui: &mut Ui, a: &App, c: R) -> f32 {
    let t = ui.t;
    let back = if a.sort_pick { Act::SortPick(false) } else { Act::Open(Panel::Tidy) };
    ui.icon_btn(r(c.x - 6., c.y, 32., 32.), ic::CARET_LEFT, "Retour", back);
    let mut y = ui.head(r(c.x + 30., c.y, c.w - 30., c.h), if a.sort_pick { "Où les mettre ?" } else { "Grand rangement" }, "");
    let Some(p) = &a.sort else { ui.text("Je regarde tes dossiers…", r(c.x + 2., y, c.w, 40.), Font::Text, 13.5, t.muted); return y + 44. + P };
    if a.sort_pick { return pick(ui, a, c, y); }
    if p.items.is_empty() { ui.empty(r(c.x, y, c.w, 130.), ic::CHECK, "Rien ne traîne", "Documents, images, vidéos et musique sont rangés"); return y + 130. + P; }
    let used = p.used();
    let lost = p.of(None);
    let mut rows: Vec<(Option<usize>, usize)> = used.iter().map(|x| (Some(x.0), x.1)).collect();
    if !lost.is_empty() { rows.push((None, lost.len())); }
    ui.text("Rien ne bouge avant « Appliquer ».", r(c.x + 2., y, c.w - 4., 20.), Font::Text, 12.5, t.muted);
    y += 20. + S2;
    let open = |d: Option<usize>| if a.sort_open == Some(d) { p.of(d) } else { vec![] };
    let total: f32 = rows.iter().map(|x| ROW + open(x.0).len() as f32 * FILE).sum();
    let b = r(c.x, y, c.w, total.min(480.));
    ui.card(b);
    ui.scroll("sort", b, total, |ui, y0| {
        let mut y = y0;
        for (n, (d, count)) in rows.iter().enumerate() {
            let k = r(b.x, y, b.w, ROW);
            let dir = d.map(|d| &p.dirs[d]);
            if n > 0 { ui.filet(k.x + S4, k.y, k.w - 2. * S4); }
            let on = dir.is_none_or(|x| x.on);
            if d.is_some() && a.sort_edit == *d {
                ui.field(r(k.x + 8., k.y + 4., k.w - 16., 36.), Some(ic::FOLDER_SIMPLE), &a.sort_name, a.focus == Some(Field::SortName), "Nom du dossier", Field::SortName);
                y += ROW;
                continue;
            }
            ui.row_bg(key("sortdir", n), k.pad(3., 3.), a.sort_open == Some(*d));
            ui.hit(k, Act::SortOpen(*d));
            ui.c.icon(if a.sort_open == Some(*d) { ic::CARET_DOWN } else { ic::CARET_RIGHT }, k.x + 18., k.cy(), 13., t.muted);
            let (name, tip) = dir.map_or(("Sans idée : laissés en place".to_string(), String::new()), |x| (x.path.file_name().unwrap_or_default().to_string_lossy().to_string(), p.short(x.path.parent().unwrap_or(&x.path))));
            let w = k.w - 34. - if d.is_some() { 142. } else { 60. };
            if tip.is_empty() { ui.text(&name, r(k.x + 34., k.y, w, k.h), Font::Strong, 13.5, t.muted); } else {
                ui.text(&name, r(k.x + 34., k.y + 4., w, 19.), Font::Strong, 13.5, if on { t.ink } else { t.muted });
                ui.text(&if dir.is_some_and(|x| x.new) { format!("{tip} · nouveau") } else { tip }, r(k.x + 34., k.y + 23., w, 16.), Font::Text, 12., t.muted);
            }
            let right = k.right() - if d.is_some() { 62. } else { S4 };
            ui.c.text(&count.to_string(), r(right - 40., k.y, 40., k.h), Font::Strong, 13., t.muted, Al::R);
            if let (Some(d), Some(x)) = (d, dir) {
                if x.new { ui.icon_btn(r(right - 74., k.cy() - 15., 30., 30.), ic::PENCIL_SIMPLE, "Renommer", Act::SortName(*d)); }
                ui.toggle(k.right() - S3, k.cy(), x.on, &format!("sort{d}"), Act::SortOn(*d));
            }
            y += ROW;
            for i in open(*d) {
                let f = &p.items[i].path;
                let k = r(b.x, y, b.w, FILE);
                let name = f.file_name().unwrap_or_default().to_string_lossy().to_string();
                ui.row_bg(key("sortfile", i), k.pad(3., 2.), a.sort_sel.contains(&i));
                ui.check(k.x + 16., k.cy(), a.sort_sel.contains(&i), key("sorttick", i), Act::SortTick(i));
                if y + FILE > b.y && y < b.bottom() { let im = a.icon(&f.to_string_lossy()); app_icon(ui.c, &t, im.as_deref(), &name, r(k.x + 46., k.cy() - 15., 30., 30.)); }
                ui.text(&name, r(k.x + 86., k.y, k.w - 86. - S4, k.h), Font::Text, 13., t.ink);
                ui.hit(k, Act::SortTick(i));
                y += FILE;
            }
        }
    });
    y = b.bottom() + S3;
    let n = a.sort_sel.len();
    if n > 0 { ui.button(r(c.x, y, c.w, 38.), &if n > 1 { format!("Mettre les {n} cochés dans…") } else { "Mettre ce fichier dans…".into() }, Some(ic::FOLDER_OPEN), Kind::Soft, Act::SortPick(true)); y += 38. + S2; }
    else if let Some(d) = a.sort_open { ui.button(r(c.x, y, c.w, 38.), "Tout cocher", Some(ic::LIST_CHECKS), Kind::Soft, Act::SortTickAll(d)); y += 38. + S2; }
    let m = p.moves().len();
    if m > 0 { ui.button(r(c.x, y, c.w, 40.), &format!("Appliquer : {m} fichier{}", if m > 1 { "s" } else { "" }), None, Kind::Main, if a.tidy_busy { Act::None } else { Act::SortGo }); y += 40. + S2; }
    ui.text(if m > 0 { "Tout pourra revenir en place d'un clic, dans Ménage." } else { "Ouvre une ligne et coche des fichiers pour les ranger." }, r(c.x + 2., y, c.w - 4., 20.), Font::Text, 12.5, t.muted);
    y + 20. + P - 4.
}
/// Choisir un dossier pour les fichiers cochés : ceux du plan d'abord.
fn pick(ui: &mut Ui, a: &App, c: R, mut y: f32) -> f32 {
    let t = ui.t;
    let Some(p) = &a.sort else { return y };
    let root = a.sort_sel.first().and_then(|i| p.items.get(*i)).map(|i| p.roots.of(&i.path.file_name().unwrap_or_default().to_string_lossy()).to_path_buf()).unwrap_or_default();
    let mut l: Vec<&PathBuf> = p.used().iter().map(|x| &p.dirs[x.0].path).collect();
    let mut have: Vec<&PathBuf> = p.have.iter().filter(|h| **h != root && !l.contains(h)).collect();
    // le bon genre de dossier d'abord, puis les moins enfouis
    have.sort_by_key(|h| (!h.starts_with(&root), h.components().count() > root.components().count() + 1, h.to_string_lossy().to_lowercase()));
    l.extend(have);
    let w = (c.w - S2) / 2.;
    ui.button(r(c.x, y, w, 38.), "Nouveau dossier", Some(ic::PLUS), Kind::Main, Act::SortNew);
    ui.button(r(c.x + w + S2, y, w, 38.), "Laisser en place", None, Kind::Soft, Act::SortTo(None));
    y += 38. + S3;
    let total = l.len() as f32 * ROW;
    let b = r(c.x, y, c.w, total.min(520.));
    ui.card(b);
    ui.scroll("sortpick", b, total, |ui, y0| for (i, d) in l.iter().enumerate() {
        let k = r(b.x, y0 + i as f32 * ROW, b.w, ROW);
        if k.bottom() < b.y || k.y > b.bottom() { continue; }
        ui.row_bg(key("sortto", i), k.pad(3., 3.), false);
        ui.c.icon(ic::FOLDER_SIMPLE, k.x + 22., k.cy(), 18., t.accent_ink);
        ui.text(&d.file_name().unwrap_or_default().to_string_lossy(), r(k.x + 42., k.y + 4., k.w - 42. - S4, 19.), Font::Strong, 13.5, t.ink);
        ui.text(&p.short(d.parent().unwrap_or(d)), r(k.x + 42., k.y + 23., k.w - 42. - S4, 16.), Font::Text, 12., t.muted);
        ui.hit(k, Act::SortTo(Some(d.to_path_buf())));
    });
    b.bottom() + P
}
