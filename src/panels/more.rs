//! Lueur, foot, raccourcis.
use super::*;
use crate::core::{deck::*, foot::{Match, State}, time::cap};
use crate::sys::{lueur::Cmd, shell::local};

pub fn lueur(ui: &mut Ui, a: &App, c: R) -> f32 {
    let t = ui.t;
    let l = &a.lueur;
    let mut y = ui.head(c, "Lueur", "");
    if !l.up {
        let (title, sub) = if a.glow_busy { ("Lueur s'installe…", "Une minute environ") } else if a.glow_new { ("Lueur démarre…", "Il cherche tes appareils") } else if l.installed { ("Lueur n'est pas lancé", "Il pilote les LED de ton PC") } else { ("La couleur de tes LED", "Clavier, souris, manette, bandes lumineuses") };
        ui.empty(r(c.x, y, c.w, 130.), ic::LIGHTBULB, title, sub);
        y += 134.;
        if a.glow_busy { return y + P; }
        if l.installed { ui.button(r(c.cx() - 80., y, 160., 36.), "Lancer Lueur", None, Kind::Main, Act::LueurOpen); return y + 36. + P; }
        ui.button(r(c.cx() - 100., y, 200., 38.), "Installer Lueur", Some(ic::DOWNLOAD_SIMPLE), Kind::Main, Act::GlowGet);
        y += 38. + S3;
        for s in ["Gratuit, du même auteur qu'AyBar.", "17 Mo à télécharger, environ 85 Mo de mémoire."] { ui.c.text(s, r(c.x, y, c.w, 18.), Font::Text, 12.5, t.muted, Al::M); y += 19.; }
        if let Some(n) = a.glow_rival { y += S2; ui.c.text(&format!("Ferme {n} d'abord : les deux se gêneraient."), r(c.x, y, c.w, 18.), Font::Strong, 12.5, t.warn, Al::M); y += 20.; }
        return y + P;
    }
    if a.cfg.glow_simple { return colors(ui, a, c, y); }
    ui.icon_btn(r(c.right() - 32., c.y, 32., 32.), ic::ARROW_SQUARE_OUT, "Ouvrir Lueur", Act::LueurOpen);
    // les LED en ce moment, et l'interrupteur
    let b = r(c.x, y, c.w, 72.);
    ui.card(b);
    let on = l.lit();
    ui.text(if !l.linked { "OpenRGB ne répond pas" } else if on { "Allumé" } else { "Éteint" }, r(b.x + S4, b.y + 10., 200., 24.), Font::Strong, 14.5, if l.linked { t.ink } else { t.warn });
    ui.toggle(b.right() - S4, b.y + 22., on, "glow", Act::Lueur(Cmd::Toggle));
    let s = r(b.x + S4, b.y + 46., b.w - 2. * S4, 12.);
    let cs: Vec<C> = if on { pick(&l.leds, 14).into_iter().map(hex).collect() } else { vec![] };
    if cs.len() > 1 { ui.c.ramp(s, 6., &cs); } else { ui.c.rect(s, 6., if on { parse(&format!("#{}", l.color)).unwrap_or(t.sunk) } else { t.sunk }); }
    y += 72. + S2;
    const M: [&str; 3] = ["ambilight", "static", "off"];
    ui.segments(r(c.x, y, c.w, 36.), "lmode", &[("Écran", None), ("Couleur", None), ("Éteint", None)], M.iter().position(|m| *m == l.mode).unwrap_or(0), |i| Act::Lueur(Cmd::Mode(M[i])));
    y += 36. + S4;
    if l.mode == "static" {
        y = ui.section(c.x, y, c.w, "Couleur");
        y = swatches(ui, r(c.x, y, c.w, 0.), &format!("#{}", l.color), |h| Act::Lueur(Cmd::Color(u32::from_str_radix(&h[1..], 16).unwrap_or(0))), None) + S2;
    } else if on {
        const P3: [&str; 3] = ["leger", "equilibre", "cine"];
        y = ui.section(c.x, y, c.w, "Ambiance");
        ui.segments(r(c.x, y, c.w, 36.), "lprof", &[("Légère", None), ("Équilibrée", None), ("Ciné", None)], P3.iter().position(|m| *m == l.profile).unwrap_or(1), |i| Act::Lueur(Cmd::Profile(P3[i])));
        y += 36. + S2;
        let b = r(c.x, y, c.w, 52.);
        ui.card(b);
        let k = ui.setting(b, "Ciné tout seul en plein écran", "", 40.);
        ui.toggle(k.right(), k.cy(), l.auto, "lauto", Act::Lueur(Cmd::Auto(!l.auto)));
        y += 52. + S4;
    }
    if on { y = strength(ui, a, c, y); }
    devices(ui, a, c, y) + P
}
/// Panneau simple : une couleur, sa force et les appareils.
fn colors(ui: &mut Ui, a: &App, c: R, mut y: f32) -> f32 {
    let (t, l) = (ui.t, &a.lueur);
    ui.toggle(c.right() - 4., c.y + 15., l.lit(), "glow", Act::Lueur(Cmd::Toggle));
    if !l.linked { ui.text("Il cherche encore tes appareils…", r(c.x + 2., y, c.w, 20.), Font::Text, 12.5, t.muted); y += 24.; }
    else if l.devices.is_empty() { ui.text("Aucun appareil à LED trouvé pour l'instant.", r(c.x + 2., y, c.w, 20.), Font::Text, 12.5, t.muted); y += 24.; }
    y = swatches(ui, r(c.x, y, c.w, 0.), &format!("#{}", l.color), |h| Act::Lueur(Cmd::Color(u32::from_str_radix(&h[1..], 16).unwrap_or(0))), None) + S2;
    if l.lit() { y = strength(ui, a, c, y); }
    y = devices(ui, a, c, y);
    if !l.devices.is_empty() { y += S3; }
    ui.button(r(c.x, y, c.w, 36.), "Ambilight et effets", Some(ic::ARROW_SQUARE_OUT), Kind::Ghost, Act::GlowFull);
    y + 36. + P
}
fn strength(ui: &mut Ui, a: &App, c: R, y: f32) -> f32 {
    let b = r(c.x, y, c.w, 48.);
    ui.card(b);
    ui.c.icon(ic::SUN, b.x + 24., b.cy(), 19., ui.t.muted);
    ui.slider(r(b.x + 48., b.y + 8., b.w - 48. - 62., 32.), a.lueur.bright, Sl::Glow);
    ui.c.text(&format!("{:.0} %", a.lueur.bright * 100.), r(b.right() - 58., b.y, 46., b.h), Font::Strong, 12.5, ui.t.ink, Al::R);
    y + 48. + S4
}
fn devices(ui: &mut Ui, a: &App, c: R, mut y: f32) -> f32 {
    let (t, l) = (ui.t, &a.lueur);
    if l.devices.is_empty() { return y; }
    y = ui.section(c.x, y, c.w, "Appareils");
    let n = l.devices.len();
    let h = n.min(4) as f32 * 42.;
    ui.card(r(c.x, y, c.w, h));
    ui.scroll("ldev", r(c.x, y, c.w, h), n as f32 * 42., |ui, y0| for (i, d) in l.devices.iter().enumerate() {
        let b = r(c.x, y0 + i as f32 * 42., c.w - 6., 42.);
        if i > 0 { ui.filet(b.x + S4, b.y, b.w - 2. * S4); }
        ui.text(&d.name, r(b.x + S4, b.y, b.w - 80., b.h), Font::Text, 13.5, t.ink);
        ui.toggle(b.right() - S3, b.cy(), d.on, &d.key, Act::Lueur(Cmd::Device(d.key.clone(), !d.on)));
    });
    y + h
}
/// `n` couleurs réparties sur toute la bande.
pub fn pick(l: &[u32], n: usize) -> Vec<u32> { if l.len() <= n { l.to_vec() } else { (0..n).map(|i| l[i * l.len() / n]).collect() } }

/// « demain 21:00 », « 63' », « Terminé ».
pub fn when(a: &App, m: &Match) -> String {
    match m.state {
        State::Live => if m.half { "Mi-temps".into() } else { m.clock.clone() },
        State::Done => "Terminé".into(),
        State::Off => "Reporté".into(),
        State::Before => { let (d, min) = local(m.start); let j = d.near(a.now.day); if m.timed { format!("{j} {:02}:{:02}", min / 60, min % 60) } else { j } }
    }
}
fn crest(ui: &mut Ui, a: &App, id: &str, abbr: &str, b: R) {
    let t = ui.t;
    match a.crests.get(id) { Some(i) => ui.c.image(i, b, 0., 1.), None => { ui.c.circle(b.cx(), b.cy(), b.w / 2., t.accent_soft); ui.c.text(abbr, b, Font::Strong, b.w * 0.32, t.ink, Al::M); } }
}
pub fn foot(ui: &mut Ui, a: &App, c: R) -> f32 {
    let t = ui.t;
    let mut y = ui.head(c, "Foot", "");
    for f in a.foot.iter().take(2) {
        if let Some(m) = f.main(a.unix) {
            let b = r(c.x, y, c.w, 116.);
            ui.card(b);
            ui.c.text(&m.comp, r(b.x, b.y + 10., b.w, 16.), Font::Text, 12., t.muted, Al::M);
            let (l, rr) = (r(b.x + 34., b.y + 32., 44., 44.), r(b.right() - 78., b.y + 32., 44., 44.));
            let (us, them) = if m.home { (l, rr) } else { (rr, l) };
            crest(ui, a, &f.team.id, &f.team.abbr, us);
            crest(ui, a, "", &m.opp_abbr, them);
            for (k, n) in [(us, &f.team.name), (them, &m.opp)] { ui.c.text(n, r(k.cx() - 56., b.y + 82., 112., 18.), Font::Strong, 12.5, t.ink, Al::M); }
            let mid = r(b.cx() - 60., b.y + 32., 120., 30.);
            if a.secret(m) { ui.button(r(mid.cx() - 50., mid.y, 100., 30.), "Voir le score", None, Kind::Soft, Act::Score(m.id.clone())); }
            else { match m.score { Some((x, z)) => ui.c.text(&if m.home { format!("{x} – {z}") } else { format!("{z} – {x}") }, mid, Font::Title, 25., t.ink, Al::M), None => ui.c.text("contre", mid, Font::Text, 13., t.muted, Al::M) } }
            ui.c.text(&cap(&when(a, m)), r(mid.x - 10., mid.bottom(), 140., 18.), Font::Strong, 12.5, if m.state == State::Live { t.accent_ink } else { t.muted }, Al::M);
            y += 116. + S2;
        }
        let b = r(c.x, y, c.w, 44.);
        ui.card(b);
        ui.text("Rappel", r(b.x + S4, b.y, 80., b.h), Font::Strong, 13.5, t.ink);
        const R3: [u32; 4] = [0, 15, 30, 60];
        ui.segments(r(b.right() - 268., b.y + 5., 226., 34.), &format!("rem{}", f.team.id), &[("Non", None), ("15 min", None), ("30 min", None), ("1 h", None)], R3.iter().position(|x| *x == f.team.remind).unwrap_or(0), |i| Act::TeamRemind(f.team.id.clone(), R3[i]));
        ui.icon_btn(r(b.right() - 38., b.y + 6., 32., 32.), ic::TRASH, "Ne plus suivre", Act::TeamDel(f.team.id.clone()));
        y += 44. + S4;
        let l: Vec<(&Match, bool)> = f.past.iter().take(2).map(|m| (m, true)).chain(f.next.iter().filter(|m| m.state == State::Before).skip(1).take(2).map(|m| (m, false))).collect();
        for (m, past) in l {
            let b = r(c.x + 2., y, c.w - 4., 28.);
            ui.text(&format!("{} {}", if m.home { "contre" } else { "chez" }, m.opp), r(b.x, b.y, b.w - 130., b.h), Font::Text, 13.5, t.ink);
            let hide = a.secret(m);
            if hide { ui.hit_tip(b, Act::Score(m.id.clone()), "Voir le score"); }
            let s = match (past, m.score) { (true, Some(_)) if hide => "Voir le score".into(), (true, Some((x, z))) => format!("{x} – {z}"), _ => when(a, m) };
            let col = match m.score.filter(|_| !hide) { Some((x, z)) if past && x > z => t.mint.mix(t.ink, 0.4), Some((x, z)) if past && x < z => t.danger, _ => t.muted };
            ui.c.text(&s, r(b.right() - 130., b.y, 130., b.h), Font::Strong, 13., col, Al::R);
            y += 28.;
        }
        // classement : l'équipe et ses voisines ; lui aussi donnerait le résultat
        if let Some(i) = f.table.iter().filter(|_| !f.past.first().is_some_and(|m| a.secret(m))).collect::<Vec<_>>().iter().position(|x| x.id == f.team.id) {
            y = ui.section(c.x, y + S2, c.w, "Classement");
            let from = i.saturating_sub(2).min(f.table.len().saturating_sub(5));
            for x in &f.table[from..(from + 5).min(f.table.len())] {
                let b = r(c.x, y, c.w, 28.);
                let me = x.id == f.team.id;
                if me { ui.c.rect(b, R_XS + 2., t.accent_soft); }
                let fnt = if me { Font::Strong } else { Font::Text };
                ui.c.text(&x.rank.to_string(), r(b.x + 6., b.y, 24., b.h), Font::Strong, 12.5, t.muted, Al::M);
                ui.text(&x.name, r(b.x + 38., b.y, b.w - 160., b.h), fnt, 13.5, t.ink);
                ui.c.text(&format!("{} j.", x.played), r(b.right() - 112., b.y, 44., b.h), Font::Text, 12., t.muted, Al::R);
                ui.c.text(&format!("{} pts", x.points), r(b.right() - 64., b.y, 56., b.h), fnt, 13., t.ink, Al::R);
                y += 28.;
            }
        }
        y += S4;
    }
    if a.cfg.teams.is_empty() { ui.empty(r(c.x, y, c.w, 110.), ic::SOCCER_BALL, "Aucune équipe suivie", "Cherche la tienne juste en dessous"); y += 118.; }
    else if a.foot.is_empty() { ui.text("Lecture des matchs…", r(c.x, y, c.w, 30.), Font::Text, 13.5, t.muted); y += 38.; }
    if !a.cfg.teams.is_empty() {
        let b = r(c.x, y, c.w, 46.);
        ui.card(b);
        ui.text("Cacher les scores", r(b.x + S4, b.y, b.w - 90., b.h), Font::Strong, 13.5, t.ink);
        let on = a.cfg.no_spoil;
        ui.toggle(b.right() - S3, b.cy(), on, "no_spoil", Act::Set("no_spoil", if on { "non" } else { "oui" }.into()));
        y += 46. + S2;
    }
    if a.cfg.teams.len() < 2 {
        ui.field(r(c.x, y, c.w, 40.), Some(ic::MAGNIFYING_GLASS), &a.team, a.focus == Some(Field::Team), "Suivre une équipe, puis Entrée", Field::Team);
        y += 40.;
        if let Some(l) = &a.teams {
            y += S2;
            if l.is_empty() { ui.text("Aucune équipe trouvée.", r(c.x + 4., y, c.w, 24.), Font::Text, 13., t.muted); y += 26.; }
            for (i, x) in l.iter().take(5).enumerate() {
                let b = r(c.x, y, c.w, 34.);
                ui.row_bg(key("team", i), b, false);
                ui.text(&x.name, r(b.x + 12., b.y, b.w - 120., b.h), Font::Strong, 13.5, t.ink);
                ui.c.text(&crate::core::foot::comp(&serde_json::json!({ "slug": x.league })), r(b.right() - 130., b.y, 118., b.h), Font::Text, 12., t.muted, Al::R);
                ui.hit(b, Act::TeamAdd(i));
                y += 34.;
            }
        }
    }
    y + P
}

pub const DECK_ICONS: [(&str, char, &str); 24] = [
    ("logo", ic::SQUARES_FOUR, "Logo de base"), ("eclair", ic::LIGHTNING, "Éclair"), ("note", ic::NOTE, "Note"), ("film", ic::FILM_STRIP, "Vidéo"), ("dossier", ic::FOLDER_SIMPLE, "Dossier"), ("manette", ic::GAME_CONTROLLER, "Jeu"), ("musique", ic::MUSIC_NOTE, "Musique"), ("globe", ic::GLOBE, "Site"), ("clavier", ic::KEYBOARD, "Clavier"),
    ("balle", ic::SOCCER_BALL, "Foot"), ("lampe", ic::LIGHTBULB, "Lumière"), ("micro", ic::MICROPHONE, "Micro"), ("ecran", ic::MONITOR, "Écran"), ("coeur", ic::HEART, "Cœur"), ("etoile", ic::STAR, "Étoile"), ("menage", ic::TRASH, "Ménage"), ("code", ic::COMMAND, "Commande"),
    ("maison", ic::HOUSE, "Maison"), ("diplome", ic::GRADUATION_CAP, "Étude"), ("mallette", ic::BRIEFCASE, "Travail"), ("popcorn", ic::POPCORN, "Popcorn"), ("palette", ic::PALETTE, "Palette"), ("antenne", ic::BROADCAST, "Direct"), ("plume", ic::FEATHER, "Plume"),
];
/// Icône d'un raccourci ; celles d'AyBar 1 sont rapprochées des nôtres.
pub fn deck_icon(s: &str) -> char {
    let n = match s.trim_start_matches("lib:") { "bolt" => "eclair", "dkRec" | "video" => "film", "folder" => "dossier", "dkPad" | "gamepad" => "manette", "music" => "musique", "keyboard" => "clavier", "mic" => "micro", "trash" => "menage", x => x };
    DECK_ICONS.iter().find(|i| i.0 == n).map(|i| i.1).unwrap_or(ic::LIGHTNING)
}
/// Encre ou blanc, selon ce qui se lit le mieux sur la couleur.
pub fn on(c: C) -> C { let (k, w) = (hex(0x211512), hex(0xFFFFFF)); if k.contrast(c) >= w.contrast(c) { k } else { w } }

pub fn deck(ui: &mut Ui, a: &App, c: R) -> f32 {
    let t = ui.t;
    let mut y = ui.head(c, "Raccourcis", "");
    ui.icon_btn(r(c.right() - 32., c.y, 32., 32.), ic::PLUS, "Nouveau raccourci", Act::DeckNew);
    ui.icon_btn(r(c.right() - 66., c.y, 32., 32.), ic::LAYOUT, "Nouvel espace", Act::Open(Panel::Spaces));
    let l = &a.cfg.deck;
    if l.is_empty() { ui.empty(r(c.x, y, c.w, 130.), ic::LIGHTNING, "Aucun raccourci", "Un bouton peut ouvrir une app, un lien, taper des touches…"); ui.button(r(c.cx() - 90., y + 134., 180., 36.), "Créer un raccourci", Some(ic::PLUS), Kind::Main, Act::DeckNew); return y + 170. + P; }
    let (w, h) = ((c.w - 2. * S2) / 3., 88.);
    let rows = l.len().div_ceil(3);
    let vh = rows.min(5) as f32 * (h + S2) - S2;
    ui.scroll("deck", r(c.x, y, c.w, vh), rows as f32 * (h + S2) - S2, |ui, y0| for (i, b) in l.iter().enumerate() {
        let k = r(c.x + (i % 3) as f32 * (w + S2), y0 + (i / 3) as f32 * (h + S2), w, h);
        let id = key(&b.id, 0);
        ui.card(k);
        ui.row_bg(id, k, false);
        let z = ui.press(id, k);
        let col = parse(&b.color).unwrap_or(t.accent);
        let q = r(k.cx() - 19., k.y + 12., 38., 38.).zoom(z);
        ui.c.rect(q, R_CTL, col);
        ui.c.glyph(deck_icon(&b.icon), q.cx(), q.cy(), 21., on(col), Font::Fill);
        if a.cfg.live.as_ref().is_some_and(|l| l.id == b.id) { ui.c.stroke(k, R_CARD, t.accent, 2.); }
        ui.c.text(if b.label.is_empty() { "Sans nom" } else { &b.label }, r(k.x + 6., k.y + 57., k.w - 12., 20.), Font::Strong, 12.5, t.ink, Al::M);
        ui.hit(k, Act::Deck(b.id.clone()));
    });
    y += vh + S3;
    match &a.deck_error {
        Some((id, e)) => ui.text(&format!("{} : {e}", l.iter().find(|b| b.id == *id).map(|b| b.label.as_str()).unwrap_or("")), r(c.x + 2., y, c.w, 20.), Font::Strong, 12.5, t.danger),
        None => ui.text("Clic droit sur un bouton pour le modifier.", r(c.x + 2., y, c.w, 20.), Font::Text, 12.5, t.muted),
    }
    y + 20. + P - 4.
}

pub fn button_look(ui: &mut Ui, c: R, b: &crate::core::deck::Button) -> f32 { look(ui, c, &b.icon, &b.color, |i| Act::DeckIcon(b.id.clone(), i), |h| Act::DeckColor(b.id.clone(), h)) }
/// Icône et couleur, au choix.
pub fn look(ui: &mut Ui, c: R, icon: &str, color: &str, on_icon: impl Fn(usize) -> Act, on_color: impl Fn(String) -> Act) -> f32 {
    let t = ui.t;
    let w = c.w / 8.;
    for (i, (_, ch, name)) in DECK_ICONS.iter().enumerate() {
        let k = r(c.x + (i % 8) as f32 * w + w / 2. - 17., c.y + (i / 8) as f32 * 38., 34., 34.);
        if deck_icon(icon) == *ch { ui.c.rect(k, R_CTL, t.accent_soft); }
        ui.icon_btn_c(k, *ch, name, t.muted, Font::Icon, on_icon(i));
    }
    swatches(ui, r(c.x, c.y + DECK_ICONS.len().div_ceil(8) as f32 * 38. + S2, c.w, 0.), color, on_color, None)
}
pub fn deck_edit(ui: &mut Ui, a: &App, c: R, id: &str) -> f32 {
    let t = ui.t;
    let Some(b) = a.cfg.deck.iter().find(|b| b.id == id) else { return 80. };
    let mut y = ui.head(r(c.x + 38., c.y, c.w - 80., 0.), if b.space() { "Espace" } else { "Raccourci" }, "");
    ui.icon_btn(r(c.x - 4., c.y, 32., 32.), ic::CARET_LEFT, "Retour", Act::Open(Panel::Deck));
    ui.icon_btn(r(c.right() - 32., c.y, 32., 32.), ic::TRASH, "Supprimer", Act::DeckDel(id.into()));
    let col = parse(&b.color).unwrap_or(t.accent);
    let q = r(c.x, y, 40., 40.);
    ui.c.rect(q, R_CTL, col);
    ui.c.glyph(deck_icon(&b.icon), q.cx(), q.cy(), 22., on(col), Font::Fill);
    ui.field(r(c.x + 48., y, c.w - 48., 40.), None, &a.deck_name, a.focus == Some(Field::DeckName), "Nom du bouton", Field::DeckName);
    y += 40. + S3;
    if b.space() { return super::space::edit(ui, a, r(c.x, y, c.w, 0.), b); }
    y = button_look(ui, r(c.x, y, c.w, 0.), b) + S2;
    y = ui.section(c.x, y, c.w, if b.steps.len() > 1 { "Étapes, dans l'ordre" } else { "Ce qu'il fait" });
    let i = a.step.min(b.steps.len().saturating_sub(1));
    let mut x = c.x;
    if b.steps.len() > 1 { for n in 0..b.steps.len() { ui.button(r(x, y, 36., 32.), &format!("{}", n + 1), None, if n == i { Kind::Main } else { Kind::Soft }, Act::DeckStep(n)); x += 40.; } }
    let bw = ui.button_w("Ajouter une étape", true);
    if b.steps.len() < 6 && x + bw <= c.right() - if b.steps.len() > 1 { 36. } else { 0. } { ui.button(r(x, y, bw, 32.), "Ajouter une étape", Some(ic::PLUS), Kind::Ghost, Act::DeckMore); } else if b.steps.len() < 6 { ui.icon_btn(r(x, y, 32., 32.), ic::PLUS, "Ajouter une étape", Act::DeckMore); }
    if b.steps.len() > 1 { ui.icon_btn(r(c.right() - 32., y, 32., 32.), ic::MINUS, "Retirer cette étape", Act::DeckLess); }
    y += 32. + S2;
    let Some(s) = b.steps.get(i) else { return y + P };
    let kind = KINDS.iter().position(|k| k.0 == s.kind).unwrap_or(0);
    let kw = (c.w - 3. * 6.) / 4.;
    for (n, (_, name, _)) in KINDS.iter().enumerate() { ui.button(r(c.x + (n % 4) as f32 * (kw + 6.), y + (n / 4) as f32 * 38., kw, 32.), name, None, if n == kind { Kind::Main } else { Kind::Soft }, Act::DeckKind(n)); }
    y += 76. + S1;
    // un choix dans une liste : des boutons, pas un code à connaître
    if let Some(l) = crate::core::deck::picks(&s.kind) {
        let kw = (c.w - 2. * 6.) / 3.;
        for (n, (v, name)) in l.iter().enumerate() { ui.button(r(c.x + (n % 3) as f32 * (kw + 6.), y + (n / 3) as f32 * 38., kw, 32.), name, None, if *v == s.value { Kind::Main } else { Kind::Soft }, Act::DeckPick(v)); }
        y += l.len().div_ceil(3) as f32 * 38. - 6.;
    } else {
        ui.field(r(c.x, y, c.w, 40.), None, &a.deck_value, a.focus == Some(Field::DeckValue), KINDS[kind].2, Field::DeckValue);
        y += 40.;
    }
    if let Some(e) = problem(s).filter(|_| !s.value.is_empty()) { ui.text(&e, r(c.x + 4., y + 6., c.w, 18.), Font::Strong, 12.5, t.danger); y += 24.; }
    ui.button(r(c.x, y + S3, c.w, 38.), "Essayer", Some(ic::PLAY), Kind::Main, Act::Deck(id.into()));
    y + S3 + 38. + P
}
