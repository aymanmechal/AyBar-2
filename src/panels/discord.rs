//! Discord : vocal, messages non lus, son, et réglages de ses pastilles.
use super::*;
use crate::core::badge::{label, text, Badges, COLORS};

fn paint(s: &str, t: &Theme) -> C { if s == "auto" { t.ink } else { parse(s).unwrap_or(t.danger) } }
/// Texte posé sur une pastille : blanc s'il se lit assez, sinon encre.
fn ink(c: C) -> C { let w = hex(0xFFFFFF); if c.contrast(w) >= 3. { w } else { hex(0x1A1410) } }
/// Pastille des messages, centrée en `at` : nombre, point ou anneau.
pub fn badge(c: &mut Canvas, t: &Theme, g: &Badges, at: (f32, f32), n: Option<u8>, k: f32) {
    let Some(n) = n else { return };
    let k = k * g.zoom();
    let col = paint(if n > 0 { &g.color } else { &g.dot }, t);
    if n > 0 && g.number {
        let d = if n > 9 { 18. } else { 16. } * k;
        c.circle(at.0, at.1, d / 2., col);
        c.text(&label(n), r(at.0 - d, at.1 - d / 2., 2. * d, d), Font::Strong, if n > 9 { 9. } else { 10.5 } * k, ink(col), Al::M);
    } else if n == 0 && g.ring { c.ring(at.0, at.1, 4.2 * k, 2.4 * k, 1., col, col); } else { c.circle(at.0, at.1, 5. * k, col); }
}
/// Logo de Discord et ses pastilles, chacune dans son coin, détourées sur `back`. `voice` : icône du micro ou du casque coupé, ou un simple point.
pub fn logo(c: &mut Canvas, t: &Theme, g: &Badges, at: (f32, f32), size: f32, col: C, font: Font, back: C, n: Option<u8>, voice: Option<Option<char>>) {
    c.glyph(ic::DISCORD_LOGO, at.0, at.1, size, col, font);
    let k = g.zoom();
    if let Some(n) = n {
        let p = (at.0 + size * 0.54, at.1 - size * 0.48);
        c.circle(p.0, p.1, if n > 9 { 9. } else if n > 0 && g.number { 8. } else { 5.2 } * k + 1.8, back);
        badge(c, t, g, p, Some(n), 1.);
    }
    if let Some(v) = voice.filter(|_| g.voice) {
        let p = (at.0 - size * 0.54, at.1 + size * 0.46);
        let (col, d) = (paint(&g.vocal, t), if v.is_some() { 7.5 } else { 5. } * k);
        c.circle(p.0, p.1, d + 1.8, back);
        c.circle(p.0, p.1, d, col);
        if let Some(i) = v { c.icon(i, p.0, p.1, 10.5 * k, ink(col)); }
    }
}
/// Photo d'une personne, ou son initiale.
pub fn who(ui: &mut Ui, a: &App, m: &crate::sys::discord::Member, k: R) {
    let t = ui.t;
    match a.crests.get(&m.face) { Some(im) => ui.c.image(im, k, k.w / 2., 1.), None => { ui.c.circle(k.cx(), k.cy(), k.w / 2., t.accent_soft); ui.c.text(&m.name.chars().next().unwrap_or('?').to_uppercase().collect::<String>(), k, Font::Strong, k.w * 0.44, t.ink, Al::M); } }
}
/// Pastilles, compte relié, état des serveurs.
pub fn set(ui: &mut Ui, a: &App, c: R) -> f32 {
    let t = ui.t;
    let g = &a.cfg.discord;
    let mut y = super::system::back(ui, c, "Pastilles de Discord", Panel::Discord, "Retour à Discord");
    // aperçu : ce que montrera la tuile
    let b = r(c.x, y, c.w, 84.);
    ui.card(b);
    for (i, (l, on, n, v)) in [("Mention", g.mentions, Some(3), None), ("Sans mention", g.unread, Some(0), None), ("En vocal", g.voice, None, Some(None)), ("Micro coupé", g.voice, None, Some(Some(ic::MICROPHONE_SLASH)))].into_iter().enumerate() {
        let k = r(b.x + i as f32 * b.w / 4., b.y, b.w / 4., b.h);
        logo(ui.c, &t, g, (k.cx(), k.y + 34.), 28., if on { t.ink } else { t.muted.a(0.45) }, Font::Icon, t.surface, n.filter(|_| on), v);
        ui.c.text(if on { l } else { "Masqué" }, r(k.x, k.bottom() - 26., k.w, 18.), Font::Text, 11.5, t.muted, Al::M);
    }
    y = b.bottom() + S4;
    let yes = |v: bool| if v { "non" } else { "oui" }.to_string();
    let colors = |ui: &mut Ui, k: R, id: &'static str, cur: &str| {
        for (i, (h, name)) in COLORS.iter().enumerate() {
            let (cx, cy) = (k.right() - S4 - 9. - (COLORS.len() - 1 - i) as f32 * 25., k.cy());
            let b = r(cx - 12., cy - 12., 24., 24.);
            let z = ui.spring(key(id, 40 + i), if ui.hot(b) { 1.14 } else { 1. }, 32., 0.3);
            ui.c.circle(cx, cy, 8.5 * z, paint(h, &t));
            if cur == *h { ui.c.ring(cx, cy, 11.2, 2., 1., t.ink, t.ink); }
            ui.hit_tip(b, Act::Dc(id, h.to_string()), name);
        }
        ui.text("Couleur", r(k.x + S4, k.y, 80., k.h), Font::Text, 13.5, t.ink);
    };
    let shape = |ui: &mut Ui, k: R, id: &'static str, l: [&str; 2], first: bool| {
        ui.text("Forme", r(k.x + S4, k.y, 80., k.h), Font::Text, 13.5, t.ink);
        ui.segments(r(k.right() - S4 - 170., k.cy() - 16., 170., 32.), id, &[(l[0], None), (l[1], None)], if first { 0 } else { 1 }, |i| Act::Dc(id, if (i == 0) == (id == "number") { "oui" } else { "non" }.into()));
    };
    const ROW: f32 = 46.;
    for (title, id, on, col, cur) in [("Mentions et messages privés", "mentions", g.mentions, "color", &g.color), ("Messages sans mention", "unread", g.unread, "dot", &g.dot), ("En vocal", "voice", g.voice, "vocal", &g.vocal)] {
        let rows = if !on { 1. } else if id == "voice" { 2. } else { 3. };
        let b = r(c.x, y, c.w, rows * ROW);
        ui.card(b);
        ui.text(title, r(b.x + S4, b.y, b.w - 80., ROW), Font::Strong, 14., t.ink);
        ui.toggle(b.right() - S4, b.y + ROW / 2., on, id, Act::Dc(id, yes(on)));
        if on {
            for i in 1..rows as usize { ui.filet(b.x + S4, b.y + i as f32 * ROW, b.w - 2. * S4); }
            match id { "mentions" => shape(ui, r(b.x, b.y + ROW, b.w, ROW), "number", ["Nombre", "Point"], g.number), "unread" => shape(ui, r(b.x, b.y + ROW, b.w, ROW), "ring", ["Point", "Anneau"], !g.ring), _ => {} }
            colors(ui, r(b.x, b.bottom() - ROW, b.w, ROW), col, cur);
        }
        y = b.bottom() + S2;
    }
    let b = r(c.x, y, c.w, ROW + 56.);
    ui.card(b);
    ui.text("Taille", r(b.x + S4, b.y, 80., ROW), Font::Strong, 14., t.ink);
    ui.segments(r(b.right() - S4 - 220., b.y + ROW / 2. - 16., 220., 32.), "dcsize", &[("Petite", None), ("Normale", None), ("Grande", None)], match g.size.as_str() { "s" => 0, "l" => 2, _ => 1 }, |i| Act::Dc("size", ["s", "m", "l"][i].into()));
    ui.filet(b.x + S4, b.y + ROW, b.w - 2. * S4);
    let k = ui.setting(r(b.x, b.y + ROW, b.w, 56.), "Garder jusqu'à l'ouverture", "Même si Discord l'enlève avant", 40.);
    ui.toggle(k.right(), k.cy(), g.keep, "keep", Act::Dc("keep", yes(g.keep)));
    y = b.bottom() + S3;
    ui.button(r(c.x, y, ui.button_w("Par défaut", false), 34.), "Par défaut", None, Kind::Ghost, Act::Dc("reset", String::new()));
    let w = ui.button_w("État des serveurs", false);
    let mut x = c.right() - w;
    ui.button(r(x, y, w, 34.), "État des serveurs", None, Kind::Ghost, Act::OpenUrl("https://discordstatus.com".into()));
    if a.voice.status != crate::sys::discord::Status::Off { let w = ui.button_w("Délier", false); x -= w + 4.; ui.button(r(x, y, w, 34.), "Délier", None, Kind::Ghost, Act::Voice(crate::sys::discord::Ask::Logout)); }
    y + 34. + P
}

/// Le nombre tombe là où Discord a mis le sien.
fn count(ui: &mut Ui, k: R, n: usize) {
    let t = ui.t;
    let n = n.min(99).to_string();
    let w = 11. + 6.5 * n.len() as f32;
    let q = r(k.right() + 3. - w, k.bottom() - 14.5, w, 17.5);
    ui.c.rect(q.pad(-2., -2.), 11., t.surface);
    ui.c.rect(q, 9., t.accent);
    ui.c.text(&n, q, Font::Strong, 11., t.on_accent, Al::M);
}
/// Qui a écrit, par conversation, la plus récente en premier. Un clic la déplie ; répondre se fait dans Discord.
fn inbox(ui: &mut Ui, a: &App, c: R, mut y: f32) -> f32 {
    use crate::sys::discord::{Ask, Note, Status};
    let t = ui.t;
    let v = &a.voice;
    if v.status != Status::Ready { return y; }
    if !v.notes {
        // en vocal, proposé seulement si un message attend : le salon passe d'abord
        if a.unread().is_none() && v.channel.is_some() && !v.asking && !v.refused { return y; }
        let b = r(c.x, y, c.w, 58.);
        ui.card(b);
        let (n, h) = if v.asking { ("Clique sur « Autoriser »", "La demande est affichée dans Discord") } else if v.refused { ("Discord n'a pas accepté", "Le vocal marche toujours") } else { ("Lire les messages ici", "Sauf en « Ne pas déranger »") };
        ui.text(n, r(b.x + S4, b.y + 10., b.w - 120., 20.), Font::Strong, 13.5, t.ink);
        ui.text(h, r(b.x + S4, b.y + 30., b.w - 120., 18.), Font::Text, 12.5, t.muted);
        if !v.asking { ui.button(r(b.right() - 100., b.cy() - 16., 88., 32.), if v.refused { "Réessayer" } else { "Activer" }, None, Kind::Soft, Act::Voice(Ask::Notes)); }
        return b.bottom() + S2;
    }
    let mut l: Vec<Vec<&Note>> = vec![];
    for n in v.inbox.iter().rev() { match l.iter_mut().find(|g| g[0].channel == n.channel) { Some(g) => g.push(n), None => l.push(vec![n]) } }
    if l.is_empty() { return y; }
    const ROW: f32 = 54.;
    let line = |ui: &Ui, s: &str, w: f32| (s.lines().map(|l| (ui.c.g.measure(l, Font::Text, 13.) / (w * 0.94)).ceil().max(1.)).sum::<f32>()).min(6.) * 18.;
    let w = c.w - 2. * S4 - 4.;
    let more = |ui: &Ui, g: &[&Note]| g.iter().take(4).map(|n| line(ui, &n.text, w) + if g.iter().any(|x| x.who != g[0].who) { 22. } else { 6. }).sum::<f32>() + 50.;
    let full: f32 = l.iter().map(|g| ROW + if a.dc_open == g[0].channel { more(ui, g) } else { 0. }).sum();
    let h = full.min(if a.dc_open.is_empty() { 3. * ROW + 14. } else if v.channel.is_some() { 226. } else { 280. });
    ui.card(r(c.x, y, c.w, h));
    ui.scroll("inbox", r(c.x, y, c.w, h), full, |ui, y0| {
        let mut y = y0;
        for (i, g) in l.iter().enumerate() {
            let n = g[0];
            let b = r(c.x, y, c.w - 4., ROW);
            if i > 0 { ui.filet(b.x + S4, b.y, b.w - 2. * S4); }
            ui.row_bg(key("inbox", i), b.pad(2., 2.), false);
            let k = r(b.x + 10., b.cy() - 17., 34., 34.);
            let face = a.note_face(n);
            let worn = face.is_some_and(|f| f.1);
            match face { Some((im, _)) => { ui.c.image(im, k, 17., 1.); if worn { count(ui, k, g.len()); } } None => { ui.c.circle(k.cx(), k.cy(), 17., t.accent_soft); ui.c.text(&n.who.chars().next().unwrap_or('?').to_uppercase().collect::<String>(), k, Font::Strong, 14., t.ink, Al::M); } }
            let ago = (a.unix - n.at) / 60;
            ui.c.text(&if ago < 1 { "maintenant".into() } else if ago < 60 { format!("{ago} min") } else { format!("{} h", ago / 60) }, r(b.right() - 84., b.y + 8., 72., 18.), Font::Text, 11.5, t.muted, Al::R);
            ui.text(&if n.place.is_empty() { n.who.clone() } else { [n.who.as_str(), n.guild.as_str(), n.place.as_str()].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" · ") }, r(b.x + 54., b.y + 8., b.w - 144., 19.), Font::Strong, 13.5, t.ink);
            if a.dc_open != n.channel { ui.text(&n.text.replace('\n', " "), r(b.x + 54., b.y + 27., b.w - 104., 18.), Font::Text, 12.5, t.muted); }
            if g.len() > 1 && !worn { let k = r(b.right() - 32., b.y + 27., 20., 18.); ui.c.rect(k, 9., t.accent); ui.c.text(&g.len().min(99).to_string(), k, Font::Strong, 11., t.on_accent, Al::M); }
            ui.hit(b, Act::DcOpen(n.channel.clone()));
            y += ROW;
            if a.dc_open != n.channel { continue; }
            // du plus ancien au plus récent, comme dans Discord
            let several = g.iter().any(|x| x.who != n.who);
            for m in g.iter().take(4).rev() {
                if several { ui.text(&m.who, r(b.x + S4, y, w, 16.), Font::Strong, 11.5, t.accent_ink); y += 16.; }
                let h = line(ui, &m.text, w);
                ui.c.para(&m.text, r(b.x + S4, y, w, h), Font::Text, 13., t.ink);
                y += h + 6.;
            }
            ui.button(r(b.x + S3, y + 4., b.w - 2. * S3 - 112., 34.), "Répondre dans Discord", Some(ic::ARROW_SQUARE_OUT), Kind::Main, Act::DcShow(n.channel.clone()));
            ui.button(r(b.right() - S3 - 104., y + 4., 104., 34.), "Marquer lu", None, Kind::Ghost, Act::Voice(Ask::Read(n.channel.clone())));
            y += 50.;
        }
    });
    y += h + S3;
    y
}
pub fn discord(ui: &mut Ui, a: &App, c: R) -> f32 {
    use crate::sys::discord::{Ask, Status};
    let t = ui.t;
    let v = &a.voice;
    let mut y = ui.head(c, "Discord", "");
    ui.icon_btn(r(c.right() - 32., c.y, 32., 32.), ic::GEAR_SIX, "Pastilles et réglages", Act::Open(Panel::DiscordSet));
    ui.icon_btn(r(c.right() - 66., c.y, 32., 32.), ic::ARROW_SQUARE_OUT, "Afficher Discord", Act::DiscordShow);
    if v.status == Status::Ready { ui.icon_btn(r(c.right() - 100., c.y, 32., 32.), ic::ARROWS_IN, "En tout petit, toujours visible", Act::Mini(true)); }
    // ceux dont le message est déjà affiché plus bas n'ont pas besoin d'une seconde ligne
    let l: Vec<_> = a.senders.iter().filter(|_| a.unread().is_some()).filter(|s| s.server || !v.inbox.iter().any(|n| n.place.is_empty() && n.who == s.who)).collect();
    if !l.is_empty() {
        const ROW: f32 = 50.;
        let b = r(c.x, y, c.w, l.len().min(4) as f32 * ROW);
        ui.card(b);
        ui.scroll("senders", b, l.len() as f32 * ROW, |ui, y0| for (i, s) in l.iter().enumerate() {
            let q = r(b.x, y0 + i as f32 * ROW, b.w - 4., ROW);
            if i > 0 { ui.filet(q.x + 54., q.y, q.w - 54. - S4); }
            ui.row_bg(key("sender", i), q.pad(2., 2.), false);
            let k = r(q.x + 10., q.cy() - 17., 34., 34.);
            match a.face_of(s) {
                Some(im) => { ui.c.image(im, k, 17., 1.); count(ui, k, s.n as usize); }
                None if s.folder => { ui.c.circle(k.cx(), k.cy(), 17., t.accent_soft); ui.c.glyph(ic::FOLDER, k.cx(), k.cy(), 18., t.ink, Font::Icon); }
                None => { ui.c.circle(k.cx(), k.cy(), 17., t.accent_soft); ui.c.text(&s.who.chars().next().unwrap_or('?').to_uppercase().collect::<String>(), k, Font::Strong, 14., t.ink, Al::M); }
            }
            ui.text(&s.who, r(q.x + 54., q.y + 7., q.w - 100., 19.), Font::Strong, 13.5, t.ink);
            let (what, more) = (if s.server { "mention" } else { "message" }, if s.n > 1 { "s" } else { "" });
            ui.text(&format!("{} {what}{more}{}", s.n, if s.folder { " dans ce dossier" } else { "" }), r(q.x + 54., q.y + 26., q.w - 100., 17.), Font::Text, 12.5, t.muted);
            ui.c.glyph(ic::ARROW_SQUARE_OUT, q.right() - 24., q.cy(), 17., t.muted, Font::Icon);
            ui.hit(q, if s.server { Act::DiscordShow } else { Act::DcFrom(s.who.clone()) });
        });
        y = b.bottom() + S2;
    } else if let Some(n) = a.unread().filter(|_| v.inbox.is_empty()) {
        let b = r(c.x, y, c.w, 48.);
        ui.card(b);
        let g = &a.cfg.discord;
        badge(ui.c, &t, g, (b.x + 26., b.cy()), Some(n), 1.1);
        let gone = a.unread.values().max() != Some(&n);
        ui.text(&text(n), r(b.x + 46., b.y, b.w - if gone { 140. } else { 60. }, b.h), Font::Strong, 13., t.ink);
        ui.hit(b, Act::DiscordShow);
        if gone { let w = ui.button_w("Effacer", false); ui.button(r(b.right() - w - 8., b.cy() - 16., w, 32.), "Effacer", None, Kind::Ghost, Act::DcSeen); }
        y = b.bottom() + S2;
    }
    y = inbox(ui, a, c, y);
    if let Some((name, guild)) = &v.channel {
        let b = r(c.x, y, c.w, 64.);
        ui.card(b);
        ui.text(name, r(b.x + S4, b.y + 12., b.w - 160., 20.), Font::Strong, 14.5, t.ink);
        ui.text(if guild.is_empty() { "Appel privé" } else { guild }, r(b.x + S4, b.y + 33., b.w - 160., 18.), Font::Text, 12.5, t.muted);
        let muted = v.mute || v.deaf;
        let k = |i: f32| r(b.right() - 46. - i * 42., b.cy() - 18., 36., 36.);
        ui.icon_btn_c(k(2.), if muted { ic::MICROPHONE_SLASH } else { ic::MICROPHONE }, if muted { "Rouvrir ton micro" } else { "Couper ton micro" }, if muted { t.warn } else { t.ink }, Font::Icon, Act::Voice(Ask::Mute(!muted)));
        ui.icon_btn_c(k(1.), if v.deaf { ic::SPEAKER_SLASH } else { ic::HEADPHONES }, if v.deaf { "Réentendre les autres" } else { "Ne plus rien entendre" }, if v.deaf { t.warn } else { t.ink }, Font::Icon, Act::Voice(Ask::Deaf(!v.deaf)));
        ui.icon_btn_c(k(0.), ic::SIGN_OUT, "Quitter le salon", t.danger, Font::Icon, Act::Voice(Ask::Leave));
        y += 64. + S4;
        let n = v.members.len();
        y = ui.section(c.x, y, c.w, "Dans le salon");
        let h = n.min(6) as f32 * 44.;
        ui.card(r(c.x, y, c.w, h));
        ui.scroll("dcm", r(c.x, y, c.w, h), n as f32 * 44., |ui, y0| for (i, m) in v.members.iter().enumerate() {
            let b = r(c.x, y0 + i as f32 * 44., c.w - 4., 44.);
            let k = r(b.x + 12., b.cy() - 14., 28., 28.);
            // contour corail : la personne parle
            if m.talks { ui.c.ring(k.cx(), k.cy(), 16., 2.2, 1., t.accent, t.accent); }
            who(ui, a, m, k);
            ui.text(&if m.me { format!("{} (toi)", m.name) } else { m.name.clone() }, r(k.right() + 10., b.y, 130., b.h), if m.talks { Font::Strong } else { Font::Text }, 13.5, t.ink);
            if m.mute || m.deaf { ui.c.icon(if m.deaf { ic::SPEAKER_SLASH } else { ic::MICROPHONE_SLASH }, b.x + 194., b.cy(), 16., t.muted); }
            if !m.me { ui.slider(r(b.x + 212., b.cy() - 11., b.w - 226., 22.), m.volume / 200., Sl::Voice(i)); }
        });
        y += h;
    } else { match v.status {
        Status::Off if !a.ids.0.is_empty() && !a.own_app => {
            ui.empty(r(c.x, y, c.w, 116.), ic::HEADPHONES, "Ton salon vocal dans la barre", "Qui est là, ton micro et ton casque");
            y += 124.;
            ui.button(r(c.cx() - 100., y, 200., 38.), "Relier Discord", Some(ic::DISCORD_LOGO), Kind::Main, Act::DiscordJoin);
            y += 38. + S2;
            ui.c.text("Puis clique sur « Autoriser » dans Discord.", r(c.x, y, c.w, 18.), Font::Text, 12.5, t.muted, Al::M);
            y += 18. + S2;
            let w = ui.button_w("Utiliser ma propre app Discord", false);
            ui.button(r(c.cx() - w / 2., y, w, 30.), "Utiliser ma propre app Discord", None, Kind::Ghost, Act::DiscordOwn(true));
            y += 30.;
        }
        Status::Off => {
            ui.c.para("Vois qui est dans ton salon vocal et coupe ton micro d'ici. À faire une seule fois :", r(c.x, y, c.w, 36.), Font::Text, 13., t.ink);
            y += 44.;
            for (i, s) in ["Sur le site de Discord, crée une app nommée AyBar.", "Dans OAuth2, ajoute l'adresse http://localhost et copie les deux codes.", "Colle-les ici, puis clique sur « Autoriser » dans Discord."].iter().enumerate() {
                ui.c.circle(c.x + 11., y + 11., 11., t.accent_soft);
                ui.c.text(&(i + 1).to_string(), r(c.x, y, 22., 22.), Font::Strong, 12.5, t.ink, Al::M);
                ui.c.para(s, r(c.x + 32., y + 2., c.w - 32., 36.), Font::Text, 13., t.ink);
                y += if ui.c.g.measure(s, Font::Text, 13.) > c.w - 34. { 42. } else { 28. };
            }
            y += S1;
            ui.field(r(c.x, y, c.w, 38.), Some(ic::USER), &a.client, a.focus == Some(Field::ClientId), "Client ID", Field::ClientId);
            y += 38. + S2;
            let hidden = a.client_secret.hidden();
            ui.field(r(c.x, y, c.w, 38.), Some(ic::LOCK), &hidden, a.focus == Some(Field::ClientSecret), "Client Secret", Field::ClientSecret);
            y += 38. + S3;
            let w = (c.w - S2) / 2.;
            ui.button(r(c.x, y, w, 36.), "Ouvrir le site", None, Kind::Soft, Act::OpenUrl("https://discord.com/developers/applications".into()));
            ui.button(r(c.x + w + S2, y, w, 36.), "Relier", None, Kind::Main, Act::DiscordLogin);
            y += 36.;
        }
        Status::Ready if a.cfg.room.is_some() => {
            let k = a.cfg.room.as_ref().unwrap();
            let l = a.waiting();
            y = ui.section(c.x, y, c.w, "Ton salon");
            let b = r(c.x, y, c.w, 64. + if l.is_empty() { 0. } else { 44. });
            ui.card(b);
            ui.text(&k.name, r(b.x + S4, b.y + 12., b.w - 80., 20.), Font::Strong, 14.5, t.ink);
            ui.text(&k.guild, r(b.x + S4, b.y + 33., b.w - 80., 18.), Font::Text, 12.5, t.muted);
            let on = a.cfg.room_bell;
            ui.icon_btn_c(r(b.right() - 48., b.y + 14., 36., 36.), if on { ic::BELL_RINGING } else { ic::BELL }, if on { "Ne plus me prévenir" } else { "Me prévenir quand quelqu'un arrive" }, if on { t.accent_ink } else { t.muted }, Font::Icon, Act::RoomBell);
            for (i, m) in l.iter().take(5).enumerate() {
                let k = r(b.x + S4 + i as f32 * 24., b.y + 62., 30., 30.);
                ui.c.circle(k.cx(), k.cy(), 17., t.surface);
                who(ui, a, m, k);
            }
            let x = b.x + S4 + l.len().min(5) as f32 * 24. + 16.;
            ui.text(&crate::sys::discord::names(l), r(x, b.y + 62., b.right() - S3 - x, 30.), Font::Text, 13., t.ink);
            y = b.bottom() + S2;
            let there = v.there.is_some();
            ui.button(r(c.x, y, c.w, 40.), if !there { "Rejoindre" } else if l.is_empty() { "Personne : y aller en premier" } else { "Rejoindre" }, Some(ic::HEADPHONES), if l.is_empty() { Kind::Soft } else { Kind::Main }, Act::Voice(Ask::Join(k.id.clone())));
            y += 40.;
        }
        _ => {
            let (icon, title, sub) = match v.status {
                Status::Ready => (ic::HEADPHONES, "Pas dans un salon vocal".to_string(), format!("Relié au compte de {}", v.user)),
                Status::Authorizing => (ic::CURSOR_CLICK, "Clique sur « Autoriser »".into(), "La demande est affichée dans Discord".into()),
                Status::Connecting => (ic::DISCORD_LOGO, "Connexion à Discord…".into(), "Trente secondes au plus".into()),
                Status::Error => (ic::WARNING, "Discord n'est pas relié".into(), String::new()),
                _ => (ic::DISCORD_LOGO, "Discord est fermé".into(), "Le vocal revient tout seul à son ouverture".into()),
            };
            ui.empty(r(c.x, y, c.w, 120.), icon, &title, &sub);
            y += 124.;
            let w = (c.w - S2) / 2.;
            ui.button(r(c.x, y, w, 36.), "Déconnecter", None, Kind::Ghost, Act::Voice(Ask::Logout));
            if v.status == Status::Error { ui.button(r(c.x + w + S2, y, w, 36.), "Réessayer", None, Kind::Main, Act::Voice(Ask::Retry)); } else { ui.button(r(c.x + w + S2, y, w, 36.), "Afficher Discord", None, Kind::Soft, Act::DiscordShow); }
            y += 36.;
        }
    } }
    if !v.error.is_empty() { ui.c.para(&v.error, r(c.x + 2., y + S2, c.w, 36.), Font::Strong, 12.5, t.danger); y += 44.; }
    y = ui.section(c.x, y + S4, c.w, "Son");
    let b = r(c.x, y, c.w, 100.);
    ui.card(b);
    if let Some((i, m)) = a.discord_mix().and_then(|i| Some((i, a.audio.mix.get(i)?))) {
        ui.icon_btn_c(r(b.x + 8., b.y + 8., 34., 34.), if m.mute { ic::SPEAKER_SLASH } else { ic::SPEAKER_HIGH }, if m.mute { "Remettre le son de Discord" } else { "Couper le son de Discord" }, if m.mute { t.warn } else { t.ink }, Font::Icon, Act::MixMute(i));
        ui.slider(r(b.x + 48., b.y + 14., b.w - 112., 22.), m.vol, Sl::Mixer(i));
        ui.c.text(&format!("{:.0} %", m.vol * 100.), r(b.right() - 58., b.y, 44., 50.), Font::Strong, 12.5, t.ink, Al::R);
    } else { ui.text("Volume : visible quand Discord joue un son", r(b.x + S4, b.y, b.w - 2. * S4, 50.), Font::Text, 13., t.muted); }
    ui.filet(b.x + S4, b.y + 50., b.w - 2. * S4);
    let on = !a.cfg.solo.is_empty();
    let k = ui.setting(r(b.x, b.y + 50., b.w, 50.), "Rien que Discord", if on { "Les autres apps sont coupées" } else { "Coupe le son des autres apps" }, 40.);
    ui.toggle(k.right(), k.cy(), on, "solo", Act::Solo);
    b.bottom() + P
}
