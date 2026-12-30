//! Pendant qu'on joue : vocal en tout petit, clips d'OBS, réglages par jeu. Et le rapport « Ça bug ».
use super::*;
use crate::sys::discord::{Ask, Member};

const FACE: f32 = 36.;
/// D'une photo à la suivante.
pub const FACE_STEP: f32 = FACE + 8.;
fn seen(a: &App) -> &[Member] { if a.voice.channel.is_some() { &a.voice.members } else { a.waiting() } }
/// Le petit vocal grandit avec le nombre de personnes, huit au plus.
pub fn voice_w(a: &App) -> f32 { let n = seen(a).len().min(8); let faces = if n == 0 { 104. } else { n as f32 * (FACE + 8.) }; 14. + faces + if a.voice.channel.is_some() { 3. } else { 2. } * 36. + 10. }
pub fn voice(ui: &mut Ui, a: &App) -> f32 {
    let t = ui.t;
    let v = &a.voice;
    let (l, w) = (seen(a), voice_w(a));
    if l.is_empty() { ui.text(if v.channel.is_some() { "Tout seul" } else { "Personne" }, r(14., 0., 104., 60.), Font::Text, 13., t.muted); }
    for (i, m) in l.iter().take(8).enumerate() {
        let k = r(14. + i as f32 * (FACE + 8.), 30. - FACE / 2., FACE, FACE);
        let on = ui.ease(key(&m.id, 91), if m.talks { 1. } else { 0. });
        if on > 0.02 { ui.c.ring(k.cx(), k.cy(), FACE / 2. + 2.5, 3., 1., t.accent.a(on), t.accent.a(on)); }
        super::discord::who(ui, a, m, k);
        if a.voice_turn.0 == i && a.clock < a.voice_turn.1 { ui.c.circle(k.cx(), k.cy(), FACE / 2., t.ink.a(0.78)); ui.c.text(&format!("{:.0}", m.volume), k, Font::Strong, 13., t.bg, Al::M); }
        if m.mute || m.deaf { let (x, y) = (k.right() - 5., k.bottom() - 5.); ui.c.circle(x, y, 8.5, t.bg); ui.c.icon(if m.deaf { ic::SPEAKER_SLASH } else { ic::MICROPHONE_SLASH }, x, y, 12., t.warn); }
        ui.hit_tip(k, Act::Carry, &if l.len() > 8 && i == 7 { format!("{} et {} autres", m.name, l.len() - 8) } else if m.me || v.channel.is_none() { m.name.clone() } else { format!("{} · molette : {:.0} %", m.name, m.volume) });
    }
    let b = |i: f32| r(w - 10. - 36. * (i + 1.) + 2., 14., 32., 32.);
    ui.icon_btn_c(b(0.), ic::ARROWS_OUT, "Afficher en grand", t.muted, Font::Icon, Act::Mini(false));
    let off = v.mute || v.deaf;
    if v.channel.is_some() {
        ui.icon_btn_c(b(1.), if v.deaf { ic::SPEAKER_SLASH } else { ic::HEADPHONES }, if v.deaf { "Réentendre les autres" } else { "Ne plus rien entendre" }, if v.deaf { t.warn } else { t.ink }, Font::Icon, Act::Voice(Ask::Deaf(!v.deaf)));
        ui.icon_btn_c(b(2.), if off { ic::MICROPHONE_SLASH } else { ic::MICROPHONE }, if off { "Rouvrir ton micro" } else { "Couper ton micro" }, if off { t.warn } else { t.ink }, Font::Icon, Act::Voice(Ask::Mute(!off)));
    } else if let Some(k) = &a.cfg.room { ui.icon_btn_c(b(1.), ic::HEADPHONES, "Rejoindre le salon", t.accent_ink, Font::Icon, Act::Voice(Ask::Join(k.id.clone()))); }
    60.
}

/// « Alt+² » : la touche comme elle est écrite sur ce clavier.
fn touches(k: &[u16]) -> String { k.iter().map(|k| match k { 0x11 => "Ctrl".into(), 0x12 => "Alt".into(), 0x10 => "Maj".into(), 0x5b => "Win".into(), k => crate::sys::keys::label(*k) }).collect::<Vec<_>>().join("+") }
pub fn obs(ui: &mut Ui, a: &App, c: R) -> f32 {
    let t = ui.t;
    let o = &a.obs;
    let mut y = ui.head(c, "Clips OBS", "");
    let (title, sub) = if !o.read { ("Lecture d'OBS…", String::new()) } else if o.live { ("Tes clips tournent", format!("Les {} dernières secondes sont gardées", o.secs)) } else if o.stuck() { ("OBS est bloqué", "Fermé, mais il tourne encore en fond".into()) } else if o.on { ("OBS est ouvert, sans les clips", "Démarre le tampon de relecture dans OBS".into()) } else { ("OBS est fermé", "Aucun clip ne peut être sauvé".into()) };
    let b = r(c.x, y, c.w, 72.);
    ui.card(b);
    let col = if o.live { t.mint } else { t.warn };
    ui.c.circle(b.x + 28., b.cy(), 15., col.a(0.2));
    ui.c.circle(b.x + 28., b.cy(), 6., col);
    ui.text(title, r(b.x + 56., b.y + 15., b.w - 66., 22.), Font::Strong, 14.5, t.ink);
    ui.text(&sub, r(b.x + 56., b.y + 38., b.w - 66., 18.), Font::Text, 12.5, t.muted);
    y = b.bottom() + S3;
    if o.live && o.keys.is_empty() { ui.c.para("Choisis un raccourci pour « Sauver la relecture » dans OBS : Paramètres, Raccourcis clavier.", r(c.x + 2., y, c.w, 36.), Font::Text, 12.5, t.muted); y += 44.; }
    else if o.live {
        ui.button(r(c.x, y, c.w, 42.), if a.obs_busy { "Clip en cours…" } else { "Sauver le clip" }, Some(ic::FILM_STRIP), Kind::Main, Act::ObsSave);
        y += 42. + S2;
        ui.c.text(&format!("Ou {} n'importe où", touches(&o.keys)), r(c.x, y, c.w, 18.), Font::Text, 12.5, t.muted, Al::M);
        y += 18. + S3;
    } else if (!o.on || o.stuck()) && o.read { ui.button(r(c.x, y, c.w, 42.), if o.stuck() { "Relancer OBS avec les clips" } else { "Lancer OBS avec les clips" }, Some(ic::PLAY), Kind::Main, Act::ObsStart); y += 42. + S3; }
    let b = r(c.x, y, c.w, 56. + if o.last.is_some() { 48. } else { 0. });
    ui.card(b);
    let on = a.cfg.obs_alert;
    let k = ui.setting(r(b.x, b.y, b.w, 56.), "Me prévenir s'ils s'arrêtent", "Et quand un jeu démarre sans eux", 40.);
    ui.toggle(k.right(), k.cy(), on, "obs_alert", Act::Set("obs_alert", if on { "non" } else { "oui" }.into()));
    if let Some(l) = &o.last {
        ui.filet(b.x + S4, b.y + 56., b.w - 2. * S4);
        ui.text(l.rsplit(['/', '\\']).next().unwrap_or(l), r(b.x + S4, b.y + 56., b.w - 110., 48.), Font::Text, 13., t.ink);
        ui.button(r(b.right() - 82., b.y + 64., 70., 32.), "Voir", None, Kind::Ghost, Act::Reveal(l.replace('/', "\\")));
    }
    b.bottom() + P
}

/// Heure d'arrêt, puis les réglages de chaque jeu connu.
pub fn games(ui: &mut Ui, a: &App, c: R) -> f32 {
    let t = ui.t;
    let mut y = super::system::back(ui, c, "Jeux", Panel::Monitor, "Retour aux ressources");
    let b = r(c.x, y, c.w, 98.);
    ui.card(b);
    let stop = a.cfg.stop_at;
    let left = (stop - a.unix).max(0) / 60;
    ui.text("J'arrête de jouer", r(b.x + S4, b.y + 12., 160., 20.), Font::Strong, 14., t.ink);
    let (d, m) = crate::sys::shell::local(stop);
    let _ = d;
    ui.c.text(&if stop == 0 { "Rappel à la fin de ta partie".into() } else { format!("Vers {}:{:02}", m / 60, m % 60) }, r(b.right() - 190., b.y + 12., 174., 20.), if stop == 0 { Font::Text } else { Font::Strong }, 12.5, if stop == 0 { t.muted } else { t.accent_ink }, Al::R);
    const L: [i64; 4] = [0, 30, 60, 120];
    let cur = if stop == 0 { 0 } else { (1..4).min_by_key(|i| (L[*i] - left).abs()).unwrap_or(0) };
    ui.segments(r(b.x + S3, b.y + 46., b.w - 2. * S3, 38.), "stop", &[("Non", None), ("30 min", None), ("1 h", None), ("2 h", None)], cur, |i| Act::StopIn(L[i]));
    y = b.bottom() + S4;
    y = ui.section(c.x, y, c.w, "Réglages par jeu");
    let l = &a.cfg.games;
    if l.is_empty() { ui.empty(r(c.x, y, c.w, 110.), ic::GAME_CONTROLLER, "Aucun jeu pour l'instant", "Lance-en un en plein écran : il arrive ici"); return y + 110. + P; }
    let outs = &a.audio.outs;
    const ROW: f32 = 48.;
    let high = |g: &crate::core::config::Game| ROW + if a.game_open.as_ref() == Some(&g.key) { 52. + if g.vol.is_some() { 34. } else { 0. } + 52. + if a.screens.len() > 1 { 52. } else { 0. } } else { 0. };
    let full: f32 = l.iter().map(high).sum();
    let h = full.min(380.);
    ui.card(r(c.x, y, c.w, h));
    ui.scroll("games", r(c.x, y, c.w, h), full, |ui, y0| {
        let mut y = y0;
        for (i, g) in l.iter().enumerate() {
            let open = a.game_open.as_ref() == Some(&g.key);
            let b = r(c.x, y, c.w - 4., ROW);
            if i > 0 { ui.filet(b.x + S4, b.y, b.w - 2. * S4); }
            ui.row_bg(key("game", i), b.pad(2., 2.), false);
            let im = a.icon(&g.key);
            crate::bar::app_icon(ui.c, &t, im.as_deref(), &g.name, r(b.x + 12., b.cy() - 13., 26., 26.));
            ui.text(&g.name, r(b.x + 48., b.y, b.w - 170., b.h), Font::Strong, 13.5, t.ink);
            let n = g.vol.is_some() as u8 + g.out.is_some() as u8 + g.mini as u8;
            ui.c.text(&match n { 0 => String::new(), 1 => "1 réglage".into(), n => format!("{n} réglages") }, r(b.right() - 124., b.y, 90., b.h), Font::Text, 12., t.muted, Al::R);
            ui.c.icon(if open { ic::CARET_UP } else { ic::CARET_DOWN }, b.right() - 20., b.cy(), 14., t.muted);
            ui.hit(b, Act::GameOpen(g.key.clone()));
            y += ROW;
            if !open { continue; }
            let sub = |y: f32| r(b.x + 12., y, b.w - 12., 52.);
            let k = ui.setting(sub(y), "Son du PC", if g.vol.is_some() { "Remis comme avant à la fin" } else { "Pas touché" }, 40.);
            ui.toggle(k.right(), k.cy(), g.vol.is_some(), &format!("gv{i}"), Act::GameSet(g.key.clone(), "vol"));
            y += 52.;
            if let Some(v) = g.vol { ui.slider(r(b.x + 20., y, b.w - 90., 22.), v, Sl::Game(i)); ui.c.text(&format!("{:.0} %", v * 100.), r(b.right() - 62., y, 46., 22.), Font::Strong, 12.5, t.ink, Al::R); y += 34.; }
            let k = ui.setting(sub(y), "Sortie audio", &g.out.as_ref().map_or("Pas touchée".to_string(), |o| o.1.clone()), 100.);
            if outs.len() > 1 || g.out.is_some() { ui.button(r(k.x, k.cy() - 16., k.w, 32.), "Changer", None, Kind::Ghost, Act::GameSet(g.key.clone(), "out")); }
            y += 52.;
            if a.screens.len() > 1 {
                let k = ui.setting(sub(y), "Vocal en tout petit", "Sur l'autre écran, pendant la partie", 40.);
                ui.toggle(k.right(), k.cy(), g.mini, &format!("gm{i}"), Act::GameSet(g.key.clone(), "mini"));
                y += 52.;
            }
        }
    });
    y + h + P
}

pub fn bug(ui: &mut Ui, a: &App, c: R) -> f32 {
    let t = ui.t;
    let mut y = ui.head(c, "Ça bug ?", "");
    ui.text("Que faisais-tu, et qu'as-tu vu ?", r(c.x + 2., y, c.w, 20.), Font::Strong, 13.5, t.ink);
    y += 26.;
    ui.field(r(c.x, y, c.w, 40.), Some(ic::CHAT_TEXT), &a.bug, a.focus == Some(Field::Bug), "Le panneau Twitch reste vide", Field::Bug);
    y += 40. + S3;
    ui.button(r(c.x, y, c.w, 42.), if a.copied { "Copié : colle-le avec Ctrl+V" } else { "Copier le rapport" }, Some(if a.copied { ic::CHECK } else { ic::COPY }), Kind::Main, Act::Report);
    y += 42. + S3;
    let b = r(c.x, y, c.w, 84.);
    ui.card(b);
    for (i, (icon, s)) in [(ic::INFO, "Dedans : version, écrans, tuiles, journal d'AyBar"), (ic::SHIELD_CHECK, "Jamais : messages, notes, agenda, mots de passe"), (ic::CHAT_CIRCLE, "Rien n'est envoyé : c'est toi qui le colles")].into_iter().enumerate() {
        let y = b.y + 8. + i as f32 * 23.;
        ui.c.icon(icon, b.x + 22., y + 11., 15., t.muted);
        ui.text(s, r(b.x + 40., y, b.w - 50., 22.), Font::Text, 12.5, t.ink);
    }
    b.bottom() + P
}

/// Proposer un ajout : on écrit, on copie, on colle à qui s'occupe d'AyBar.
pub fn idea(ui: &mut Ui, a: &App, c: R) -> f32 {
    let t = ui.t;
    let mut y = ui.head(c, "Une idée ?", "");
    ui.text("Qu'est-ce qui te manque, ou t'agace ?", r(c.x + 2., y, c.w, 20.), Font::Strong, 13.5, t.ink);
    y += 26.;
    ui.area(r(c.x, y, c.w, 130.), &a.idea, a.focus == Some(Field::Idea), "Je voudrais voir l'heure de mon bus sans sortir mon téléphone", Field::Idea);
    y += 130. + S3;
    let ready = !a.idea.text.trim().is_empty();
    ui.button(r(c.x, y, c.w, 42.), if a.copied { "Copiée : colle-la avec Ctrl+V" } else { "Copier mon idée" }, Some(if a.copied { ic::CHECK } else { ic::COPY }), if ready { Kind::Main } else { Kind::Soft }, if ready { Act::IdeaCopy } else { Act::None });
    y += 42. + S2;
    ui.c.text("Envoie-la ensuite à Ayman, sur Discord par exemple.", r(c.x, y, c.w, 20.), Font::Text, 12.5, t.muted, Al::M);
    y + 20. + P
}
