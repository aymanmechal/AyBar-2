//! Ménage et étagère.
use super::P;
use crate::app::*;
use crate::bar::app_icon;
use crate::core::tidy::{BIN, KINDS};
use crate::ui::{icons as ic, *};

pub fn tidy(ui: &mut Ui, a: &App, c: R) -> f32 {
    const ROW: f32 = 38.;
    let t = ui.t;
    let mut y = ui.head(c, "Ménage", "");
    if !a.cfg.uses("tidy") { let w = ui.button_w("Mettre sur la barre", true); ui.button(r(c.right() - w, c.y, w, 32.), "Mettre sur la barre", Some(ic::PUSH_PIN), Kind::Ghost, Act::Side("tidy".into(), 2)); }
    let Some(s) = &a.tidy else { ui.text("Lecture…", r(c.x + 2., y, c.w, 40.), Font::Text, 13.5, t.muted); return y + 44. + P };
    let n = s.count(&a.cfg.tidy_off);
    // ce qu'il y a à faire, et le bouton
    let top = |ui: &mut Ui, y: f32, big: &str, sub: &str, btn: Option<(&str, Kind, Act)>| {
        let b = r(c.x, y, c.w, 72.);
        ui.card(b);
        let w = btn.as_ref().map_or(0., |x| ui.button_w(x.0, false));
        ui.text(big, r(b.x + S4, b.y + 12., b.w - w - 3. * S4, 28.), Font::Title, 18., t.ink);
        ui.text(sub, r(b.x + S4, b.y + 41., b.w - w - 3. * S4, 18.), Font::Text, 12.5, t.muted);
        if let Some((l, k, act)) = btn { ui.button(r(b.right() - S4 - w, b.cy() - 18., w, 36.), l, None, k, if a.tidy_busy { Act::None } else { act }); }
        b.bottom() + S2
    };
    let plural = |n: usize| if n > 1 { "s" } else { "" };
    let (ids, sum) = s.picked(&a.cfg.clean_off, a.tidy_bin);
    if n > 0 && !ids.is_empty() { ui.button(r(c.x, y, c.w, 40.), if a.tidy_busy { "En cours…" } else { "Ranger et nettoyer" }, Some(ic::BROOM), Kind::Main, if a.tidy_busy { Act::None } else { Act::TidyAll }); y += 40. + S3; }
    y = ui.section(c.x, y, c.w, "Ranger");
    let said = !a.tidy_said.is_empty();
    y = if n > 0 { top(ui, y, &format!("{n} fichier{} à ranger", plural(n)), if a.tidy_busy { "En cours…" } else { "Déplacés, jamais supprimés" }, Some(("Ranger", Kind::Soft, Act::TidyGo))) }
        else { top(ui, y, "Tout est rangé", if s.last > 0 { "Le dernier rangement peut s'annuler" } else { "Téléchargements, bureau et captures" }, None) };
    if !s.found.is_empty() {
        let b = r(c.x, y, c.w, (s.found.len() as f32).min(2.4) * ROW);
        ui.card(b);
        ui.scroll("tidyk", b, s.found.len() as f32 * ROW, |ui, y0| for (i, (id, n)) in s.found.iter().enumerate() {
            let k = r(b.x, y0 + i as f32 * ROW, b.w, ROW);
            if i > 0 { ui.filet(k.x + S4, k.y, k.w - 2. * S4); }
            let on = !a.cfg.tidy_off.contains(id);
            ui.text(KINDS.iter().find(|x| x.0 == id).map_or("", |x| x.1), r(k.x + S4, k.y, 200., k.h), Font::Text, 13.5, if on { t.ink } else { t.muted });
            ui.c.text(&n.to_string(), r(k.right() - 120., k.y, 56., k.h), Font::Strong, 13., t.muted, Al::R);
            ui.toggle(k.right() - S4, k.cy(), on, id, Act::TidyKind(id.clone()));
        });
        y = b.bottom() + S2;
    }
    if s.last > 0 { let l = format!("Remettre les {} fichiers du dernier rangement", s.last); let l = if s.last == 1 { "Remettre le dernier fichier rangé" } else { &l }; ui.button(r(c.x, y, c.w, 34.), l, Some(ic::ARROW_U_UP_LEFT), Kind::Ghost, if a.tidy_busy { Act::None } else { Act::TidyBack }); y += 34. + S1; }
    y += S2;

    y = ui.section(c.x, y, c.w, "Libérer de la place");
    let bin = ids.iter().any(|i| i == BIN);
    y = if ids.is_empty() { top(ui, y, "Rien à nettoyer", if s.junk.is_empty() { "Reviens dans quelques jours" } else { "Coche une ligne, ou reviens plus tard" }, None) }
        else { top(ui, y, &size(sum), if bin { "Avec la corbeille, pour de bon" } else { "Les apps recréent ces fichiers" }, Some(("Nettoyer", Kind::Soft, Act::TidyClean))) };
    if !s.junk.is_empty() {
        let b = r(c.x, y, c.w, (s.junk.len() as f32).min(2.4) * ROW);
        ui.card(b);
        ui.scroll("tidyj", b, s.junk.len() as f32 * ROW, |ui, y0| for (i, j) in s.junk.iter().enumerate() {
            let k = r(b.x, y0 + i as f32 * ROW, b.w, ROW);
            if i > 0 { ui.filet(k.x + S4, k.y, k.w - 2. * S4); }
            let on = if j.id == BIN { a.tidy_bin } else { !a.cfg.clean_off.contains(&j.id) };
            ui.text(&j.name, r(k.x + S4, k.y, 180., k.h), Font::Text, 13.5, if j.open { t.muted } else { t.ink });
            if j.open { ui.c.text("Ferme l'app d'abord", r(k.right() - 180., k.y, 180. - S4, k.h), Font::Text, 12.5, t.muted, Al::R); continue; }
            ui.c.text(&size(j.size), r(k.right() - 140., k.y, 76., k.h), Font::Strong, 13., t.muted, Al::R);
            ui.toggle(k.right() - S4, k.cy(), on, &j.id, if j.id == BIN { Act::TidyBin } else { Act::TidyLine(j.id.clone()) });
        });
        y = b.bottom() + S2;
    }
    let b = r(c.x, y, c.w, 140.);
    ui.card(b);
    let k = ui.setting(r(b.x, b.y, b.w, 54.), "Ranger tout seul", "Une fois par semaine, quand tu n'es pas là", 40.);
    ui.toggle(k.right(), k.cy(), a.cfg.tidy_auto, "tidyauto", Act::TidyAuto);
    ui.filet(b.x + S4, b.y + 54., b.w - 2. * S4);
    for (i, (l, p)) in [("Grand rangement", Panel::Sort), ("Gros fichiers oubliés", Panel::Big)].into_iter().enumerate() {
        let k = r(b.x + 2., b.y + 55. + i as f32 * 42., b.w - 4., 42.);
        ui.row_bg(key("tidymore", i), k, false);
        ui.text(l, r(b.x + S4, k.y, 240., k.h), Font::Strong, 14., t.ink);
        ui.c.icon(ic::CARET_RIGHT, k.right() - 24., k.cy(), 15., t.muted);
        ui.hit(k, Act::Open(p));
    }
    y = b.bottom() + S2;
    ui.text(if said { &a.tidy_said } else { "Dossiers du bureau et raccourcis : jamais touchés." }, r(c.x + 2., y, c.w - 4., 20.), if said { Font::Strong } else { Font::Text }, 12.5, if said { t.mint } else { t.muted });
    y + 20. + P - 4.
}

pub fn shelf(ui: &mut Ui, a: &App, c: R) -> f32 {
    use crate::sys::paper::{kind, Kind as Doc};
    const ROW: f32 = 46.;
    let t = ui.t;
    let mut y = ui.head(c, "Étagère", "");
    let l = &a.cfg.shelf;
    let row = |ui: &mut Ui, k: R, f: &str, act: Act, btn: (char, &str, Act)| {
        ui.row_bg(key(f, 7), k.pad(3., 3.), false);
        let (dir, name) = f.rsplit_once('\\').unwrap_or(("", f));
        let im = a.icon(f);
        app_icon(ui.c, &t, im.as_deref(), name, r(k.x + 12., k.cy() - 13., 26., 26.));
        ui.text(name, r(k.x + 50., k.y + 5., k.w - 96., 19.), Font::Strong, 13.5, t.ink);
        ui.text(&crate::core::config::short(std::path::Path::new(dir)), r(k.x + 50., k.y + 24., k.w - 96., 16.), Font::Text, 12., t.muted);
        ui.hit_tip(k, act, "Fais-le glisser où tu veux ; clic : ouvrir");
        ui.icon_btn(r(k.right() - 38., k.cy() - 15., 30., 30.), btn.0, btn.1, btn.2);
    };
    if !a.got.is_empty() {
        y = ui.section(c.x, y, c.w, "Vient d'arriver");
        let b = r(c.x, y, c.w, a.got.len() as f32 * ROW);
        ui.card(b);
        for (n, (i, g)) in a.got.iter().enumerate().rev().enumerate() { row(ui, r(b.x, b.y + n as f32 * ROW, b.w, ROW), &g.0, Act::GotItem(i), (ic::PAPERCLIP, "Garder sur l'étagère", Act::GotKeep(i))); }
        y = b.bottom() + S4;
        if !l.is_empty() { y = ui.section(c.x, y, c.w, "Gardés"); }
    }
    if l.is_empty() { if a.got.is_empty() { ui.empty(r(c.x, y, c.w, 130.), ic::PAPERCLIP, "Rien sur l'étagère", "Fais glisser un fichier sur la barre"); y += 130. + S2; } }
    else {
        ui.icon_btn(r(c.right() - 32., c.y, 32., 32.), ic::BROOM, "Vider l'étagère, sans toucher aux fichiers", Act::ShelfClear);
        let b = r(c.x, y, c.w, l.len().min(if a.got.is_empty() { 6 } else { 4 }) as f32 * ROW);
        ui.card(b);
        ui.scroll("shelf", b, l.len() as f32 * ROW, |ui, y0| for (i, f) in l.iter().enumerate() { row(ui, r(b.x, y0 + i as f32 * ROW, b.w, ROW), f, Act::ShelfItem(i), (ic::X, "Retirer de l'étagère", Act::ShelfDel(i))); });
        y = b.bottom() + S2;
        if l.len() > 1 {
            ui.button(r(c.x, y, c.w, 36.), &format!("Glisse d'ici pour prendre les {}", l.len()), Some(ic::STACK), Kind::Soft, Act::ShelfAll);
            y += 36. + S2;
        }
        // photos et PDF : de quoi les envoyer
        let docs: Vec<Doc> = l.iter().filter_map(|f| kind(f)).collect();
        if a.paper { ui.c.text("Un instant…", r(c.x, y, c.w, 36.), Font::Strong, 13., t.muted, Al::M); y += 36. + S2; }
        else if !docs.is_empty() {
            let join = docs.len() > 1 || docs[0] == Doc::Picture;
            let w = if join { (c.w - S2) / 2. } else { c.w };
            if join { ui.button(r(c.x, y, w, 36.), if docs.len() > 1 { "En un seul PDF" } else { "En faire un PDF" }, Some(ic::FILE_PDF), Kind::Soft, Act::Paper(true)); }
            ui.button(r(c.right() - w, y, w, 36.), "Alléger", Some(ic::ARROWS_IN), Kind::Soft, Act::Paper(false));
            y += 36. + S2;
        }
        ui.text("Tes fichiers restent à leur place : c'est une copie qui part.", r(c.x + 2., y, c.w - 4., 20.), Font::Text, 12.5, t.muted);
        y += 20. + S2;
    }
    let on = a.cfg.got;
    ui.text("Montrer mes téléchargements", r(c.x + 2., y, c.w - 60., 32.), Font::Text, 13., t.ink);
    ui.toggle(c.right() - 4., y + 16., on, "got", Act::Set("got", if on { "non" } else { "oui" }.into()));
    y + 32. + P - 4.
}

/// Gros fichiers que rien n'a touchés depuis trois mois.
pub fn big(ui: &mut Ui, a: &App, c: R) -> f32 {
    const ROW: f32 = 50.;
    let t = ui.t;
    ui.icon_btn(r(c.x - 6., c.y, 32., 32.), ic::CARET_LEFT, "Ménage", Act::Open(Panel::Tidy));
    let mut y = ui.head(r(c.x + 30., c.y, c.w - 30., c.h), "Gros fichiers oubliés", "");
    let Some(l) = &a.big else { ui.text("Je cherche…", r(c.x + 2., y, c.w, 40.), Font::Text, 13.5, t.muted); return y + 44. + P };
    if l.is_empty() { ui.empty(r(c.x, y, c.w, 130.), ic::CHECK, "Rien de gros qui dort", "Rien de plus de 100 Mo gardé depuis 3 mois"); return y + 130. + P; }
    ui.text(&format!("{} en {} fichier{}, pas modifiés depuis 3 mois", size(l.iter().map(|b| b.size).sum()), l.len(), if l.len() > 1 { "s" } else { "" }), r(c.x + 2., y, c.w - 4., 20.), Font::Text, 12.5, t.muted);
    y += 20. + S2;
    let b = r(c.x, y, c.w, l.len().min(8) as f32 * ROW);
    ui.card(b);
    ui.scroll("big", b, l.len() as f32 * ROW, |ui, y0| for (i, f) in l.iter().enumerate() {
        let k = r(b.x, y0 + i as f32 * ROW, b.w, ROW);
        ui.row_bg(key("big", i), k.pad(3., 3.), false);
        let (dir, name) = f.path.rsplit_once('\\').unwrap_or(("", &f.path));
        let asked = a.big_ask == Some(i);
        let w = if asked { ui.button_w("À la corbeille", false) } else { 112. };
        ui.text(name, r(k.x + S4, k.y + 7., k.w - w - 2. * S4 - 8., 19.), Font::Strong, 13.5, t.ink);
        let age = match f.days { d if d >= 730 => format!("{} ans", d / 365), d if d >= 365 => "1 an".into(), d => format!("{} mois", d / 30) };
        ui.text(&format!("{age} · {}", crate::core::config::short(std::path::Path::new(dir))), r(k.x + S4, k.y + 26., k.w - w - 2. * S4 - 8., 16.), Font::Text, 12., t.muted);
        ui.hit_tip(k, Act::BigShow(i), "Voir dans son dossier");
        if asked { ui.button(r(k.right() - w - S2, k.cy() - 16., w, 32.), "À la corbeille", None, Kind::Danger, Act::BigBin(i)); continue; }
        ui.c.text(&size(f.size), r(k.right() - 120., k.y, 76., k.h), Font::Strong, 13., t.ink, Al::R);
        ui.icon_btn(r(k.right() - 38., k.cy() - 15., 30., 30.), ic::TRASH, "Mettre à la corbeille", Act::BigAsk(i));
    });
    y = b.bottom() + S2;
    ui.text(&if a.big_out > 0. { format!("{} à la corbeille : vide-la pour libérer la place", size(a.big_out)) } else { "Clique sur un fichier pour le voir. Rien ne part tout seul.".into() }, r(c.x + 2., y, c.w - 4., 20.), if a.big_out > 0. { Font::Strong } else { Font::Text }, 12.5, if a.big_out > 0. { t.mint } else { t.muted });
    y + 20. + P - 4.
}
