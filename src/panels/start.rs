//! Démarrer (apps, recherche, calculs, fichiers d'Everything) et contenu d'un dossier.
use super::*;
use crate::bar::{app_icon, flat, folder_icon};
use crate::core::config::Pin;

fn grid_app(ui: &mut Ui, a: &App, b: R, path: &str, name: &str, act: Act, k: u64) {
    let t = ui.t;
    ui.row_bg(k, b, false);
    let p = ui.press(k, b);
    let im = a.icon(path);
    let ib = r(b.cx() - 18., b.y + 12., 36., 36.);
    ui.c.with(p, (ib.cx(), ib.cy()), (0., 0.), |c| app_icon(c, &t, im.as_deref(), name, ib));
    ui.c.text(name, r(b.x + 5., b.y + 53., b.w - 10., 18.), Font::Text, 12., t.ink, Al::M);
    // le nom entier, seulement s'il est coupé
    let cut = ui.c.g.measure(name, Font::Text, 12.) > b.w - 10.;
    ui.hit_tip(b, act, if cut { name } else { "" });
}

pub fn start(ui: &mut Ui, a: &App, c: R) -> f32 {
    let t = ui.t;
    ui.field(r(c.x, c.y, c.w, 44.), Some(ic::MAGNIFYING_GLASS), &a.search, true, "Une app, un fichier, un calcul, une question", Field::Search);
    let mut y = c.y + 44. + S4;
    if !a.search.text.trim().is_empty() {
        let rh = 46.;
        let h = (a.found.len() as f32 * rh).clamp(rh * 2., 420.);
        if a.found.is_empty() { ui.empty(r(c.x, y, c.w, 150.), ic::MAGNIFYING_GLASS, "Rien trouvé", "Essaie un autre mot"); return y + 150. + P; }
        ui.scroll("found", r(c.x, y, c.w, h), a.found.len() as f32 * rh, |ui, y0| {
            for (i, f) in a.found.iter().enumerate() {
                let b = r(c.x, y0 + i as f32 * rh, c.w, rh - 2.);
                ui.row_bg(key("fr", i), b, i == a.sel);
                let (icon, title, sub) = match f {
                    Found::App { name, .. } => (ic::APP_WINDOW, name.clone(), "App".to_string()),
                    Found::File { name, dir, folder } => (if *folder { ic::FOLDER_SIMPLE } else { file_icon(name) }, name.clone(), dir.clone()),
                    Found::Calc(v) => (ic::CALCULATOR, v.clone(), "Entrée : copier le résultat".into()),
                    Found::Chrono => (ic::TIMER, "Chronomètre".into(), "Entrée : lancer".into()),
                    Found::Timer(m) => (ic::TIMER, format!("Minuteur de {m} min"), "Entrée : lancer".into()),
                    Found::Todo(s) => (ic::LIST_CHECKS, format!("Ajouter « {s} »"), "Tâche".into()),
                    Found::Note(_, n) => (ic::NOTE, n.clone(), "Tes notes".into()),
                    Found::Task(n, when) => (ic::CHECK_SQUARE, n.clone(), if when.is_empty() { "Tes tâches".into() } else { format!("Tes tâches · {when}") }),
                    Found::Place(n, _) => (ic::GEAR_SIX, n.clone(), "AyBar".into()),
                    Found::Ask(q) => (ic::SPARKLE, format!("Demander à Gemini : « {q} »"), "Mode IA de Google, dans ton navigateur".into()),
                    Found::Web(q) => (ic::GLOBE, format!("Chercher « {q} » sur le web"), "Recherche Google classique".into()),
                };
                let ib = r(b.x + 9., b.cy() - 13., 26., 26.);
                match f {
                    Found::App { path, name } => { let im = a.icon(path); app_icon(ui.c, &t, im.as_deref(), name, ib); }
                    _ => { ui.c.rect(ib, 8., t.accent_soft); ui.c.icon(icon, ib.cx(), ib.cy(), 16., t.accent_ink); }
                }
                let calc = matches!(f, Found::Calc(_));
                ui.text(&title, r(b.x + 46., b.y + 4., b.w - 56., 20.), if calc { Font::Title } else { Font::Strong }, if calc { 16. } else { 13.5 }, t.ink);
                ui.text(&sub, r(b.x + 46., b.y + 23., b.w - 56., 16.), Font::Text, 11.5, t.muted);
                ui.hit(b, Act::Result(i));
            }
        });
        y += h;
        if a.indexing { ui.text("Everything prépare la liste de tes fichiers…", r(c.x + 2., y + S2, c.w, 24.), Font::Text, 12.5, t.muted); y += 24. + S2; }
        if a.no_everything {
            y += S2;
            ui.text(if a.every_busy { "Everything se prépare, tes fichiers arrivent…" } else { "Tes fichiers se cherchent avec Everything." }, r(c.x + 2., y, c.w - 160., 34.), Font::Text, 12.5, t.muted);
            if !a.every_busy { let w = ui.button_w("Activer", false); ui.button(r(c.right() - w, y, w, 34.), "Activer", None, Kind::Soft, Act::Everything); }
            y += 34.;
        }
        return y + P;
    }
    // épinglées : apps et dossiers de la barre
    let cols = 6;
    let cw = c.w / cols as f32;
    let ch = 78.;
    if !a.cfg.pins.is_empty() {
        y = ui.section(c.x, y, c.w, "Épinglées");
        for (i, p) in a.cfg.pins.iter().take(12).enumerate() {
            let b = r(c.x + (i % cols) as f32 * cw, y + (i / cols) as f32 * ch, cw - 4., ch - 4.);
            pin_cell(ui, a, b, p, key("sp", i));
        }
        y += (a.cfg.pins.len().min(12) as f32 / cols as f32).ceil() * ch + S3;
    }
    y = ui.section(c.x, y, c.w, "Toutes les apps");
    let rh = 40.;
    let rows = a.index.len().div_ceil(2);
    let h = (rows as f32 * rh).clamp(rh, 260.);
    ui.scroll("all", r(c.x, y, c.w, h), rows as f32 * rh, |ui, y0| {
        let first = ((y - y0) / rh).max(0.) as usize;
        for (i, (name, path)) in a.index.iter().enumerate().skip(first * 2).take(((h / rh) as usize + 2) * 2) {
            let b = r(c.x + (i % 2) as f32 * (c.w / 2.), y0 + (i / 2) as f32 * rh, c.w / 2. - 8., rh - 2.);
            ui.row_bg(key("al", i), b, false);
            let im = a.icon(path);
            app_icon(ui.c, &t, im.as_deref(), name, r(b.x + 8., b.cy() - 12., 24., 24.));
            ui.text(name, r(b.x + 42., b.y, b.w - 50., b.h), Font::Text, 13.5, t.ink);
            ui.hit(b, Act::Run(path.clone()));
        }
    });
    y += h + S3;
    ui.filet(c.x, y, c.w);
    y += S3;
    let bw = 36.;
    ui.button(r(c.x, y, ui.button_w("Réglages", true), bw), "Réglages", Some(ic::GEAR_SIX), Kind::Ghost, Act::Open(Panel::Settings));
    let mut x = c.right() - bw;
    ui.icon_btn(r(x - 4. * (bw + 4.) - 8., y, bw, bw), ic::TRASH, "Ouvrir la corbeille", Act::OpenUrl("shell:RecycleBinFolder".into()));
    for (i, tip, act) in [(ic::POWER, "Éteindre", Act::Shutdown), (ic::ARROW_CLOCKWISE, "Redémarrer", Act::Restart), (ic::MOON, "Mettre en veille", Act::Sleep), (ic::LOCK, "Verrouiller", Act::Lock)] {
        ui.icon_btn(r(x, y, bw, bw), i, tip, act);
        x -= bw + 4.;
    }
    y + bw + P - 4.
}
fn pin_cell(ui: &mut Ui, a: &App, b: R, p: &Pin, k: u64) {
    pin_body(ui, a, b, p, k);
    let ks = match p { Pin::App(x) => vec![crate::sys::apps::key_of(&x.path)], Pin::Folder(f) => App::keys_in(f) };
    let l: Vec<_> = a.wins.iter().filter(|w| ks.contains(&w.key)).collect();
    let t = ui.t;
    crate::bar::marks(ui.c, &t, b.cx(), b.bottom() - 2., l.len(), if l.iter().any(|w| w.hwnd == a.active) { 1. } else { 0. });
}
fn pin_body(ui: &mut Ui, a: &App, b: R, p: &Pin, k: u64) {
    match p {
        Pin::App(x) => grid_app(ui, a, b, &x.path, &a.named(&crate::sys::apps::key_of(&x.path), &x.name), Act::Run(x.path.clone()), k),
        Pin::Folder(f) => {
            let t = ui.t;
            ui.row_bg(k, b, false);
            let mut kids = vec![];
            flat(&f.apps, &mut kids);
            let ims: Vec<_> = kids.iter().take(4).map(|k| (a.icon(&k.path), k.name.clone())).collect();
            folder_icon(ui.c, &t, parse(&f.color).unwrap_or(t.muted), &ims, r(b.cx() - 18., b.y + 12., 36., 36.));
            ui.c.text(&f.name, r(b.x + 5., b.y + 53., b.w - 10., 18.), Font::Strong, 12., t.ink, Al::M);
            let cut = ui.c.g.measure(&f.name, Font::Strong, 12.) > b.w - 10.;
            ui.hit_tip(b, Act::Open(Panel::Folder(f.id.clone())), if cut { &f.name } else { "" });
        }
    }
}
fn file_icon(n: &str) -> char {
    match n.rsplit('.').next().unwrap_or("").to_lowercase().as_str() {
        "png" | "jpg" | "jpeg" | "webp" | "gif" | "svg" | "bmp" => ic::FILE_IMAGE, "mp4" | "mkv" | "avi" | "mov" | "webm" => ic::FILE_VIDEO, "mp3" | "wav" | "flac" | "ogg" | "m4a" => ic::FILE_AUDIO,
        "zip" | "rar" | "7z" => ic::FILE_ZIP, "pdf" => ic::FILE_PDF, "txt" | "md" | "doc" | "docx" => ic::FILE_TEXT, _ => ic::FILE,
    }
}

const COLS: usize = 4;
const CELL: f32 = 78.;
/// Case `i` d'un dossier, dans un panneau de largeur `w`.
pub fn cell_in(i: usize, w: f32) -> R { let cw = (w - 2. * P) / COLS as f32; r(P + (i % COLS) as f32 * cw, P + 32. + S3 + (i / COLS) as f32 * CELL, cw - 4., CELL - 4.) }
/// Case sous la souris, parmi `n` ; après la dernière, la dernière.
pub fn cell_at(p: (f32, f32), w: f32, n: usize) -> Option<usize> {
    let (x, y) = (p.0 - P, p.1 - P - 32. - S3);
    if n == 0 || x < 0. || y < 0. || x >= w - 2. * P { return None; }
    Some(((y / CELL) as usize * COLS + (x / ((w - 2. * P) / COLS as f32)) as usize).min(n - 1))
}
pub fn folder(ui: &mut Ui, a: &App, c: R, id: &str) -> f32 {
    let t = ui.t;
    let mut cfg = a.cfg.clone();
    let Some(f) = cfg.folder(id) else { return 80. };
    let col = parse(&f.color).unwrap_or(t.muted);
    ui.c.rect(r(c.x, c.y + 7., 18., 18.), R_XS, col);
    if a.editing {
        ui.field(r(c.x + 26., c.y - 1., c.w - 102., 34.), None, &a.rename, a.focus == Some(Field::Name), "Nom du dossier", Field::Name);
        ui.icon_btn(r(c.right() - 68., c.y, 32., 32.), ic::CHECK, "Terminé", Act::FolderDone);
    } else {
        ui.head(r(c.x + 28., c.y, c.w - 100., 0.), &f.name, "");
        ui.icon_btn(r(c.right() - 68., c.y, 32., 32.), ic::PENCIL_SIMPLE, "Nom et couleur", Act::Rename(id.into()));
    }
    ui.icon_btn(r(c.right() - 32., c.y, 32., 32.), ic::TRASH, "Défaire le dossier (ses apps prennent sa place)", Act::DeleteFolder(id.into()));
    let mut y = c.y + 32. + S3;
    if f.apps.is_empty() { ui.empty(r(c.x, y, c.w, 120.), ic::FOLDER_OPEN, "Dossier vide", "Clic droit sur une app, puis « Ranger dans »"); y += 124.; }
    let w = c.w + 2. * P;
    let lift = a.lift.as_ref().filter(|l| l.on && l.folder == id);
    let name = |p: &Pin| match p { Pin::App(x) => x.path.clone(), Pin::Folder(f) => f.id.clone() };
    for (i, p) in f.apps.iter().enumerate() {
        if lift.is_some_and(|l| l.from == i) { continue; }
        // les autres se poussent pour laisser la place
        let at = lift.map_or(i, |l| { let k = i - (i > l.from) as usize; if l.out || k < l.to { k } else { k + 1 } });
        let twin = f.apps[..i].iter().filter(|q| name(q) == name(p)).count();
        let (b, k) = (cell_in(at, w), key(&format!("{id}/{}", name(p)), twin));
        let b = r(ui.spring(k, b.x, 26., 0.), ui.spring(k ^ 1, b.y, 26., 0.), b.w, b.h);
        if lift.is_some_and(|l| l.into == Some(i)) { ui.c.rect(b.pad(3., 0.), R_CTL, t.accent.a(0.22)); ui.c.stroke(b.pad(3., 0.), R_CTL, t.accent, 2.); }
        pin_cell(ui, a, b, p, key("fo", i));
    }
    if let Some((l, p)) = lift.and_then(|l| Some((l, f.apps.get(l.from)?))) {
        let twin = f.apps[..l.from].iter().filter(|q| name(q) == name(p)).count();
        let (b, k) = (cell_in(l.from, w), key(&format!("{id}/{}", name(p)), twin));
        let b = r(ui.spring(k, b.x + l.at.0 - l.start.0, 70., 0.), ui.spring(k ^ 1, b.y + l.at.1 - l.start.1, 70., 0.), b.w, b.h);
        if l.want != l.to { ui.busy = true; }
        // plus petite au-dessus d'une autre : on voit celle qui la reçoit
        let z = ui.ease(k ^ 5, if l.into.is_some() { 1. } else { 0. });
        let old = ui.c.zoom(1. - 0.3 * z, (b.cx(), b.cy()));
        ui.c.shadow(b.pad(6., 2.), R_CTL, t.shadow, 14., 4.);
        ui.c.rect(b.pad(6., 2.), R_CTL, t.surface);
        pin_cell(ui, a, b, p, key("fo", l.from));
        ui.c.unshift(old);
    }
    y += f.apps.len().div_ceil(COLS) as f32 * CELL;
    if !a.editing { return y + P - 4.; }
    y += S2;
    // couleurs : deux rangées de la palette, puis la teinte libre
    ui.filet(c.x, y, c.w);
    y = ui.section(c.x, y + S3, c.w, "Couleur");
    y = swatches(ui, r(c.x, y, c.w, 0.), &f.color, |h| Act::Color(id.into(), h), Some(Act::Hue(id.into())));
    if a.hue.as_deref() == Some(id) {
        let b = r(c.x, y, c.w, 24.);
        let hs: Vec<C> = (0..13).map(|i| hsl(i as f32 / 12., 0.78, 0.62)).collect();
        ui.c.ramp(r(b.x, b.y + 5., b.w, 14.), 7., &hs);
        let v = hue_of(col);
        ui.c.circle(b.x + 9. + (b.w - 18.) * v, b.cy(), 10., t.surface);
        ui.c.circle(b.x + 9. + (b.w - 18.) * v, b.cy(), 7.5, col);
        ui.hit(b, Act::Slide(Sl::Hue));
        y += 24. + S2;
    }
    y + P - S2
}
pub fn hue_of(C(r, g, b, _): C) -> f32 {
    let (mx, mn) = (r.max(g).max(b), r.min(g).min(b));
    let d = mx - mn;
    if d < 1e-4 { return 0.; }
    let h = if mx == r { ((g - b) / d).rem_euclid(6.) } else if mx == g { (b - r) / d + 2. } else { (r - g) / d + 4. };
    h / 6.
}
