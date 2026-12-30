//! Réglages : trois onglets, une carte par sujet.
use super::*;
use crate::core::config::TILES;
use crate::core::news::{Version, NEWS};

/// Tuiles qui ne servent que si on les ouvre : les autres sont utiles rien qu'à les regarder.
pub const WAITING: [&str; 7] = ["timer", "todos", "deck", "notes", "clip", "tidy", "lueur"];
/// Premier lancement : ce qui a été repris, ce qu'il reste à relier.
pub fn welcome(ui: &mut Ui, a: &App, c: R) -> f32 {
    let t = ui.t;
    let g = &a.cfg;
    if a.tour { return tour(ui, a, c); }
    let mut y = ui.head(c, "Bienvenue dans AyBar 2", "");
    if g.from_v1 {
        y = ui.section(c.x, y, c.w, "Repris d'AyBar 1, qui n'a pas changé");
        let mut apps = vec![];
        crate::bar::flat(&g.pins, &mut apps);
        let folders = g.pins.iter().filter(|p| matches!(p, crate::core::config::Pin::Folder(_))).count();
        let l = [(apps.len(), "app", "apps"), (folders, "dossier", "dossiers"), (g.deck.len(), "raccourci", "raccourcis"), (a.notes.len(), "note ou dessin", "notes et dessins"), (a.todos.iter().filter(|t| !t.done).count(), "tâche", "tâches"), (a.usage.days.len(), "jour d'écran", "jours d'écran")];
        let w = (c.w - 2. * S2) / 3.;
        for (i, (n, one, more)) in l.into_iter().enumerate() {
            let b = r(c.x + (i % 3) as f32 * (w + S2), y + (i / 3) as f32 * (66. + S2), w, 66.);
            ui.card(b);
            ui.text(&n.to_string(), r(b.x + S3, b.y + 8., b.w - 2. * S3, 28.), Font::Title, 22., t.ink);
            ui.text(if n > 1 { more } else { one }, r(b.x + S3, b.y + 38., b.w - 2. * S3, 18.), Font::Text, 12.5, t.muted);
        }
        y += 2. * (66. + S2) + S2;
    } else {
        y = ui.section(c.x, y, c.w, if a.arranging { "Je range tes apps…" } else { "Ta barre est prête, avec tes apps" });
        let mut l: Vec<String> = g.pins.iter().filter_map(|p| if let crate::core::config::Pin::Folder(f) = p { Some(f.name.clone()) } else { None }).collect();
        let b = r(c.x, y, c.w, 66.);
        ui.card(b);
        let mut apps = vec![];
        crate::bar::flat(&g.pins, &mut apps);
        ui.text(&if l.is_empty() { format!("{} apps", apps.len()) } else { format!("{} apps, {} dossiers", apps.len(), l.len()) }, r(b.x + S4, b.y + 12., b.w - 2. * S4, 22.), Font::Strong, 14., t.ink);
        if l.is_empty() { l.push("Clic droit sur une app pour la garder dans la barre".into()); }
        ui.text(&l.join(", "), r(b.x + S4, b.y + 34., b.w - 2. * S4, 20.), Font::Text, 12.5, t.muted);
        y += 66. + S4;
        y = ui.section(c.x, y, c.w, "Tu fais quoi sur ton PC ?");
        let mut l = vec![("jeux", ic::GAME_CONTROLLER, "Je joue"), ("travail", ic::GRADUATION_CAP, "Cours ou travail"), ("series", ic::TELEVISION, "Séries et animes"), ("foot", ic::SOCCER_BALL, "Je suis le foot"), ("transit", ic::TRAIN, "Train, métro, bus"), ("ai", ic::CLAUDE_LOGO, "J'utilise Claude"), ("lueur", ic::LIGHTBULB, "J'ai des LED"), ("obs", ic::FILM_STRIP, "Je garde des clips")];
        if !a.ids.1.is_empty() { l.insert(1, ("twitch", ic::TWITCH_LOGO, "Je regarde Twitch")); }
        let (w, h) = ((c.w - S2) / 2., 34.);
        for (i, (id, icon, name)) in l.iter().enumerate() {
            let b = r(c.x + (i % 2) as f32 * (w + S2), y + (i / 2) as f32 * (h + S2), w, h);
            let on = !a.arranging && crate::core::setup::group(id).iter().any(|t| g.uses(t));
            let v = ui.ease(key(id, 90), if on { 1. } else { 0. });
            ui.card(b);
            ui.c.rect(b, R_CARD, t.accent_soft.a(v));
            ui.c.stroke(b, R_CARD, t.line.mix(t.accent, v), 1. + 0.6 * v);
            ui.c.icon(*icon, b.x + 24., b.cy(), 20., if on { t.accent_ink } else { t.muted });
            ui.text(name, r(b.x + 46., b.y, b.w - 52., b.h), Font::Strong, 13.5, t.ink);
            ui.hit(b, if a.arranging { Act::None } else { Act::Want(id.to_string()) });
        }
        y += l.len().div_ceil(2) as f32 * (h + S2) - S2 + S4;
    }
    y = ui.section(c.x, y, c.w, "À toi de voir");
    let keep = !a.installed;
    // seulement ce qui va avec les réponses du dessus
    let mut links = vec![];
    if g.uses("discord") { links.push(("Vocal Discord", "Micro, casque et personnes du salon", !matches!(a.voice.status, crate::sys::discord::Status::Off), Panel::Discord)); }
    if g.uses("twitch") { links.push(("Twitch", "Tes chaînes en direct", a.twitch.status == crate::sys::twitch::Status::Ready, Panel::Twitch)); }
    if g.from_v1 { links.push(("Calendrier iCloud", "Tes rendez-vous dans l'horloge", !a.cal.user.is_empty(), Panel::Calendars)); }
    let b = r(c.x, y, c.w, 60. * (1 + links.len() + keep as usize) as f32);
    ui.card(b);
    let row = |i: usize| r(b.x, b.y + i as f32 * 60., b.w, 60.);
    let k = ui.setting(row(0), "Remplacer la barre de Windows", if a.v1 { "Quitte d'abord AyBar 1" } else { "Elle revient dès que tu quittes AyBar" }, 40.);
    ui.toggle(k.right(), k.cy(), g.replace, "replace", Act::Set("replace", if g.replace { "non" } else { "oui" }.into()));
    let last = links.len() + 1;
    for (i, (name, help, ok, to)) in links.into_iter().enumerate() {
        ui.filet(b.x + S4, row(i + 1).y, b.w - 2. * S4);
        let k = ui.setting(row(i + 1), name, help, 100.);
        if ok { ui.c.text("Relié", r(k.x, k.y, k.w, k.h), Font::Strong, 13., t.mint, Al::R); } else { ui.button(r(k.x, k.cy() - 17., k.w, 34.), "Relier", None, Kind::Soft, Act::Open(to)); }
    }
    if keep {
        ui.filet(b.x + S4, row(last).y, b.w - 2. * S4);
        let k = ui.setting(row(last), "Garder AyBar", if a.update.is_empty() { "Installé, à jour et lancé avec Windows" } else { &a.update }, 100.);
        ui.button(r(k.x, k.cy() - 17., k.w, 34.), "Installer", None, Kind::Main, Act::Install);
    }
    y += b.h + S4;
    let w = (c.w - S2) / 2.;
    ui.button(r(c.x, y, w, 40.), "Fermer", None, Kind::Ghost, Act::Close);
    ui.button(r(c.x + w + S2, y, w, 40.), "Prise en main", Some(ic::ARROW_RIGHT), if keep { Kind::Soft } else { Kind::Main }, Act::Tour(true));
    y + 40. + P
}
/// Accueil, seconde page : les gestes qui ne se devinent pas.
fn tour(ui: &mut Ui, a: &App, c: R) -> f32 {
    let t = ui.t;
    let mut y = ui.head(c, "Prise en main", "");
    let mut l = vec![
        (ic::SQUARES_FOUR, "Démarrer", "Touche Windows ou clic, puis écris : app, fichier, calcul"),
        (ic::CHECK_SQUARE, "Sans rien ouvrir", "Coche ta tâche ou mets la musique en pause dans la barre"),
        (ic::SPEAKER_HIGH, "Son", "Clic : volume des apps. Molette : volume. Milieu : couper"),
        (ic::NOTE, "Notes", "Un clic, tu écris, c'est gardé"),
        (ic::TIMER, "Minuteur", "Écris « 12 min » ou « réveil 7h en semaine »"),
        (ic::CURSOR_CLICK, "Clic droit", "Sur une app : la ranger. Sur la barre : choisir les tuiles"),
    ];
    if a.cfg.from_v1 { l.push((ic::ARROW_U_UP_LEFT, "Revenir à AyBar 1", "Clic droit, Quitter AyBar, puis relance AyBar")); }
    let b = r(c.x, y, c.w, l.len() as f32 * 58.);
    ui.card(b);
    for (i, (icon, name, help)) in l.into_iter().enumerate() {
        let k = r(b.x, b.y + i as f32 * 58., b.w, 58.);
        if i > 0 { ui.filet(k.x + 56., k.y, k.w - 56. - S4); }
        ui.c.icon(icon, k.x + 30., k.cy(), 22., t.accent_ink);
        ui.text(name, r(k.x + 56., k.y + 10., k.w - 56. - S3, 20.), Font::Strong, 14., t.ink);
        ui.text(help, r(k.x + 56., k.y + 30., k.w - 56. - S3, 18.), Font::Text, 12.5, t.muted);
    }
    y += b.h + S4;
    let w = (c.w - S2) / 2.;
    ui.button(r(c.x, y, w, 40.), "Retour", None, Kind::Ghost, Act::Tour(false));
    ui.button(r(c.x + w + S2, y, w, 40.), "C'est parti", None, Kind::Main, Act::Close);
    y + 40. + P
}
/// Nouveautés : AyBar 2 d'abord, le passage à la 2.0 bien visible, puis AyBar 1, replié et discret.
pub fn news(ui: &mut Ui, a: &App, c: R) -> f32 {
    const ROW: f32 = 38.;
    const OLD: f32 = 34.;
    const BANNER: f32 = 92.;
    let t = ui.t;
    let n = &*NEWS;
    let y = ui.head(c, "Nouveautés", concat!("Tu as la ", env!("CARGO_PKG_VERSION")));
    let g = ui.c.g.clone();
    // une seule version dépliée à la fois
    let text = a.news.and_then(|i| {
        let v = n.two.iter().chain(&n.one).nth(i)?;
        let w = c.w - 2. * S4 - 14.;
        Some(v.items.iter().filter_map(|x| g.long(x, 13., w)).collect::<Vec<_>>())
    }).unwrap_or_default();
    let open = |i: usize| if a.news == Some(i) { text.iter().map(|l| l.height() + S2).sum::<f32>() + S2 } else { 0. };
    let two: f32 = (0..n.two.len()).map(|i| ROW + open(i)).sum();
    let one: f32 = if a.old_news { (0..n.one.len()).map(|i| OLD + open(n.two.len() + i)).sum() } else { 0. };
    let total = two + S3 + BANNER + S3 + 36. + one;
    let h = 560.;
    let b = r(c.x, y, c.w, h);
    ui.scroll("news", b, total, |ui, y0| {
        let mut y = y0;
        let version = |ui: &mut Ui, y: f32, i: usize, v: &Version, rh: f32, old: bool| {
            let k = r(c.x, y, c.w - 8., rh);
            let on = a.news == Some(i);
            ui.row_bg(key("newsrow", i), k.pad(4., 3.), false);
            let name = v.name.strip_prefix("2.0.0-alpha.").map_or(v.name.to_string(), |x| format!("2.0 alpha {x}"));
            let (f, s, col) = if old { (Font::Text, 13., t.muted) } else { (Font::Strong, 14., t.ink) };
            ui.text(&name, r(k.x + S4, k.y, 160., rh), f, s, col);
            ui.c.text(v.date, r(k.x, k.y, k.w - S4 - 22., rh), Font::Text, 12.5, t.muted, Al::R);
            ui.c.icon(if on { ic::CARET_UP } else { ic::CARET_DOWN }, k.right() - S4 - 4., k.cy(), 14., t.muted);
            ui.hit(k, Act::News(i));
            let mut y = y + rh;
            if on { for l in &text {
                ui.c.circle(k.x + S4 + 3., y + 9., 2., if old { t.muted } else { t.accent });
                ui.c.long(l, (k.x + S4 + 14., y), if old { t.muted } else { t.ink }, (0, 0), t.accent_soft);
                y += l.height() + S2;
            } y += S2; }
            y
        };
        ui.card(r(c.x, y, c.w - 8., two));
        for (i, v) in n.two.iter().enumerate() {
            if i > 0 { ui.filet(c.x + S4, y, c.w - 8. - 2. * S4); }
            y = version(ui, y, i, v, ROW, false);
        }
        y += S3;
        let k = r(c.x, y, c.w - 8., BANNER);
        ui.c.rect(k, R_CARD, t.accent);
        ui.text("AyBar 2.0", r(k.x + S4, k.y + 9., k.w - 2. * S4, 34.), Font::Title, 26., t.on_accent);
        ui.text("Tout est réécrit de zéro, en bien plus léger.", r(k.x + S4, k.y + 43., k.w - 2. * S4, 20.), Font::Strong, 13.5, t.on_accent);
        ui.text(n.two.last().map_or("", |v| v.date), r(k.x + S4, k.y + 62., k.w - 2. * S4, 20.), Font::Text, 12.5, t.on_accent);
        y += BANNER + S3;
        let k = r(c.x, y, c.w - 8., 36.);
        ui.row_bg(key("oldnews", 0), k, false);
        ui.text(&format!("Avant : AyBar 1, {} versions", n.one.len()), r(k.x + S4, k.y, k.w - 60., k.h), Font::Text, 13., t.muted);
        ui.c.icon(if a.old_news { ic::CARET_UP } else { ic::CARET_DOWN }, k.right() - S4 - 4., k.cy(), 14., t.muted);
        ui.hit(k, Act::OldNews);
        y += 36.;
        if a.old_news { for (i, v) in n.one.iter().enumerate() { y = version(ui, y, n.two.len() + i, v, OLD, true); } }
    });
    y + h + P
}
/// Nom affiché pour une app.
pub fn name(ui: &mut Ui, a: &App, c: R, key: &str, own: &str) -> f32 {
    let mut y = ui.head(c, "Renommer", own);
    ui.field(r(c.x, y, c.w, 38.), Some(ic::PENCIL_SIMPLE), &a.rename, a.focus == Some(Field::Name), own, Field::Name);
    y += 38. + S3;
    let w = (c.w - S2) / 2.;
    if a.cfg.names.contains_key(key) { ui.button(r(c.x, y, w, 36.), "Nom d'origine", None, Kind::Ghost, Act::NameReset); }
    ui.button(r(c.x + w + S2, y, w, 36.), "Renommer", None, Kind::Main, Act::NameApp(key.into(), own.into()));
    y + 36. + P
}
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
            let b = card(ui, y, 8);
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
            let k = ui.setting(row(b, 5), "Secondes à l'horloge", "", 40.);
            ui.toggle(k.right(), k.cy(), g.seconds, "seconds", Act::Set("seconds", on(g.seconds)));
            let k = ui.setting(row(b, 6), "Résumé du matin", "Agenda, tâches et matchs du jour, une seule fois", 40.);
            ui.toggle(k.right(), k.cy(), g.morning, "morning", Act::Set("morning", on(g.morning)));
            let k = ui.setting(row(b, 7), "Cacher mes infos perso en direct", if a.discreet() { "En ce moment : tes spectateurs ne les voient pas" } else { "Avec OBS ouvert : agenda, notes, tâches, messages" }, 40.);
            ui.toggle(k.right(), k.cy(), g.stream, "stream", Act::Set("stream", on(g.stream)));
            b.bottom() + P
        }
        1 => {
            // chaque écran peut avoir sa propre barre
            y = super::profile::strip(ui, a, r(c.x, y, c.w, 0.));
            let several = g.all_screens && a.screens.len() > 1;
            use crate::core::config::{GRAND, RELAY};
            let relay = several && a.tile_screen == a.screens.len();
            // aucun : l'écran principal
            let cur = if relay { Some(RELAY) } else { a.screens.get(a.tile_screen).filter(|s| several && !s.main).map(|s| s.at) };
            if several {
                let mut names: Vec<String> = a.screens.iter().enumerate().map(|(i, s)| if s.main { "Principal".into() } else { format!("Écran {}", i + 1) }).collect();
                names.push("Relais".into());
                let l: Vec<(&str, Option<char>)> = names.iter().enumerate().map(|(i, n)| (n.as_str(), Some(if i == a.screens.len() { ic::GAME_CONTROLLER } else { ic::MONITOR }))).collect();
                ui.segments(r(c.x, y, c.w, 36.), "tscreen", &l, a.tile_screen.min(l.len() - 1), Act::TileScreen);
                y += 36. + S3;
            }
            if relay {
                let b = r(c.x, y, c.w, 56.);
                ui.card(b);
                let on = g.relay != Some(false);
                let k = ui.setting(b, "Pendant un jeu ou un film en plein écran", "La barre principale est cachée : l'autre écran montre celle-ci", 40.);
                ui.toggle(k.right(), k.cy(), on, "relay", Act::Relay(!on));
                y = b.bottom() + S3;
            }
            let own = if relay { g.has_relay() } else { cur.is_some_and(|s| g.own_bar(s)) };
            ui.text(if relay && !own { "D'office : la barre de cet écran, plus ce qui manque." } else if cur.is_some_and(|s| !relay && g.stretch && g.light_bar(s)) { "Avec une fenêtre agrandie : la barre complète." } else if relay && g.relay != Some(false) { "Tu la vois sur l'autre écran pendant que tu la règles." } else if cur.is_none() || own { "Glisse une ligne pour la changer de place ou de bloc." } else { "La même barre que l'écran principal, tant que tu ne changes rien." }, r(c.x + 2., y, c.w - 180., 20.), Font::Text, 13., t.muted);
            if own { ui.button(r(c.right() - 170., y - 6., 170., 30.), if relay { "Remettre d'office" } else { "Comme le principal" }, None, Kind::Ghost, Act::TileSame); }
            y += 28.;
            let relayed;
            let tiles = if relay { relayed = g.relay_tiles(a.screens.iter().find(|s| !s.main).map_or((0, 0), |s| s.at)); &relayed } else { cur.map_or(&g.tiles, |s| g.tiles_at(s)) };
            // les trois blocs de la barre, puis ce qui est masqué
            let parts = crate::core::config::blocks(tiles);
            let find = |id: &String| TILES.iter().position(|t| t.0 == id);
            let mut l: Vec<(Option<usize>, usize)> = vec![]; // titre (`None`) ou tuile, et son bloc
            for (g, b) in parts.iter().enumerate() { l.push((None, g)); l.extend(b.iter().filter_map(find).map(|i| (Some(i), g))); }
            let hidden: Vec<usize> = (0..TILES.len()).filter(|i| !tiles.iter().any(|x| x == TILES[*i].0)).collect();
            if !hidden.is_empty() { l.push((None, 3)); l.extend(hidden.into_iter().map(|i| (Some(i), 3))); }
            let first = l.iter().find_map(|x| x.0);
            let last = l.iter().rev().find(|x| x.1 < 3).and_then(|x| x.0);
            const ROW: f32 = 50.;
            const HEAD: f32 = 32.;
            let vh = if relay { 320. } else if several { 390. } else { 440. } - if a.cfg.profiles.len() > 4 { 40. } else { 0. };
            let total: f32 = l.iter().map(|x| if x.0.is_some() { ROW } else { HEAD }).sum();
            ui.card(r(c.x, y, c.w, vh));
            ui.scroll("tiles", r(c.x, y, c.w, vh), total, |ui, y0| {
                let mut dy = 0.;
                for (tile, g) in &l {
                    let Some(i) = tile else {
                        let k = r(c.x, y0 + dy, c.w - 6., HEAD);
                        ui.c.rect(k, 0., t.sunk.a(0.55));
                        ui.text(["À gauche", "Au milieu", "À droite", "Masquées"][*g], r(k.x + S4, k.y, 200., k.h), Font::Strong, 12.5, t.muted);
                        ui.hit(k, if *g < 3 { Act::TileHead(*g) } else { Act::None });
                        dy += HEAD;
                        continue;
                    };
                    let (id, name, help) = TILES[*i];
                    let idle = *g < 3 && WAITING.contains(&id) && a.cfg.used.get(id).is_some_and(|u| a.unix - u > 21 * 86400);
                    let help = if idle { "Pas ouverte depuis trois semaines" } else { help };
                    // la ligne glisse vers sa place ; la zone sensible y est déjà
                    let k = r(c.x, y0 + dy, c.w - 6., ROW);
                    let slide = ui.spring(key(id, 71), dy, 26., 0.) - dy;
                    let on = *g < 3;
                    let held = a.tile_drag == Some(*i);
                    if on { ui.hit(k, Act::TileRow(*i)); }
                    let k = r(k.x, k.y + slide, k.w, k.h);
                    let h = ui.ease(key(id, 72), if held { 1. } else { 0. });
                    if h > 0.01 { ui.c.rect(k.pad(4., 2.), R_CTL, t.accent_soft.a(h)); }
                    if on { for j in 0..3 { let gy = k.cy() + (j as f32 - 1.) * 5.; for x in [k.x + 11., k.x + 16.] { ui.c.circle(x, gy, 1.2, t.muted.a(0.7)); } } }
                    let two = on && crate::core::config::SIZED.contains(&id);
                    let e = ui.setting(r(k.x + 12., k.y, k.w - 12., k.h), name, help, if two { 156. } else { 122. });
                    let e = r(e.right() - 122., e.y, 122., e.h);
                    if two {
                        let at = if relay && !own { a.screens.iter().find(|s| !s.main).map_or((0, 0), |s| s.at) } else { cur.unwrap_or_default() };
                        let small = a.cfg.small_at(at).iter().any(|t| t == id);
                        let (icon, tip) = match (GRAND.contains(&id), a.cfg.size_at(at, id)) { (true, 0) => (ic::ARROWS_OUT, "Taille moyenne"), (true, 1) => (ic::ARROWS_OUT, if id == "ai" { "En grand : session et semaine" } else { "En très grand" }), _ if small => (ic::ARROWS_OUT, "Afficher en grand"), _ => (ic::ARROWS_IN, "Icône seule") };
                        ui.icon_btn(r(e.x - 34., k.cy() - 16., 32., 32.), icon, tip, Act::SmallAt(*i));
                    }
                    if on && (Some(*i) != first || *g > 0) { ui.icon_btn(r(e.x, k.cy() - 16., 32., 32.), ic::CARET_UP, "Avancer", Act::TileMove(*i, -1)); }
                    if on && (Some(*i) != last || *g < 2) { ui.icon_btn(r(e.x + 34., k.cy() - 16., 32., 32.), ic::CARET_DOWN, "Reculer", Act::TileMove(*i, 1)); }
                    ui.toggle(e.right(), k.cy(), on, id, Act::Tile(*i));
                    dy += ROW;
                }
            });
            y += vh + S3;
            ui.text(if a.arranging { "Je range tes apps…" } else { "Barre conseillée : tes apps rangées par thème" }, r(c.x + 2., y, c.w - 170., 36.), Font::Text, 12.5, t.muted);
            ui.button(r(c.right() - 160., y, 160., 36.), "Refaire ma barre", Some(ic::SPARKLE), Kind::Ghost, Act::ArrangeAsk);
            y + 36. + P
        }
        _ => {
            let b = card(ui, y, 8);
            let l = [
                ("replace", "Remplacer la barre de Windows", if a.v1 { "Quitte d'abord AyBar 1" } else { "Elle revient dès que tu quittes AyBar" }, g.replace), ("winkey", "La touche Windows ouvre AyBar", if g.replace { "Win+1 à 9 : tes apps, dans l'ordre" } else { "Quand AyBar remplace la barre" }, g.winkey), ("login", "Lancer au démarrage", "", g.login),
                ("screens", "Sur tous les écrans", "", g.all_screens), ("stretch", "S'étendre avec une fenêtre agrandie", "La barre prend toute la largeur", g.stretch),
                ("autohide", "Masquer automatiquement", "Touche le bord de l'écran pour la revoir", g.autohide),
                ("everything", "Chercher dans mes fichiers", "Garde Everything installé et lancé", g.everything),
            ];
            for (i, (id, name, help, v)) in l.into_iter().enumerate() { let k = ui.setting(row(b, i), name, help, 40.); ui.toggle(k.right(), k.cy(), v, id, Act::Set(id, on(v))); }
            let k = ui.setting(row(b, 7), "Ville pour la météo", "", 240.);
            ui.field(r(k.x, k.cy() - 19., k.w, 38.), Some(ic::CLOUD_SUN), &a.city, a.focus == Some(Field::City), g.city.as_ref().map(|c| c.name.as_str()).unwrap_or("Ta ville"), Field::City);
            y = b.bottom() + S4;
            ui.text(concat!("AyBar ", env!("CARGO_PKG_VERSION")), r(c.x + 2., y, 200., 36.), Font::Text, 12.5, t.muted);
            ui.button(r(c.right() - 130. - S2 - 130., y, 130., 36.), "Revoir l'accueil", None, Kind::Ghost, Act::Open(Panel::Welcome));
            ui.button(r(c.right() - 130., y, 130., 36.), "Quitter AyBar", None, Kind::Danger, Act::Quit);
            y += 36. + S2;
            ui.text(if !a.update.is_empty() { &a.update } else if a.installed { "Mises à jour automatiques" } else { "Pas encore installé" }, r(c.x + 2., y, c.w - 290., 36.), Font::Text, 12.5, if a.ready.is_some() { t.accent_ink } else { t.muted });
            let (label, kind, act) = if !a.installed { ("Installer AyBar", Kind::Soft, Act::Install) } else if a.ready.is_some() { ("Redémarrer", Kind::Main, Act::Relaunch) } else { ("Vérifier", Kind::Ghost, Act::Update) };
            ui.button(r(c.right() - 150. - S2 - 114., y, 114., 36.), "Nouveautés", None, Kind::Ghost, Act::Open(Panel::News));
            ui.button(r(c.right() - 150., y, 150., 36.), label, None, kind, act);
            y += 36. + S2;
            ui.button(r(c.x, y, 130., 36.), "Une idée ?", Some(ic::LIGHTBULB), Kind::Soft, Act::Open(Panel::Idea));
            ui.button(r(c.x + 130. + S2, y, 130., 36.), "Ça bug ?", Some(ic::CHAT_TEXT), Kind::Ghost, Act::Open(Panel::Bug));
            ui.button(r(c.right() - 170., y, 170., 36.), "Partager ma barre", Some(ic::EXPORT), Kind::Ghost, Act::ShareBar);
            y += 36. + S2;
            ui.text(a.saved.as_deref().unwrap_or("Une copie est gardée chaque jour sur ce PC"), r(c.x + 2., y, c.w - 270., 36.), Font::Text, 12.5, if a.saved.is_some() { t.accent_ink } else { t.muted });
            ui.button(r(c.right() - 130. - S2 - 130., y, 130., 36.), "Reprendre", Some(ic::UPLOAD_SIMPLE), Kind::Ghost, Act::Import);
            ui.button(r(c.right() - 130., y, 130., 36.), "Enregistrer", Some(ic::DOWNLOAD_SIMPLE), Kind::Ghost, Act::Export);
            y + 36. + P
        }
    }
}
