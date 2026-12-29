//! Limites d'IA et petit chat avec Claude.
use super::*;

pub fn ai(ui: &mut Ui, a: &App, c: R) -> f32 {
    let t = ui.t;
    let mut y = ui.head(c, "Limites d'IA", "");
    ui.button(r(c.right() - 110., c.y - 1., 110., 34.), "Discuter", Some(ic::CHAT_CIRCLE), Kind::Main, Act::Open(Panel::Chat));
    if a.accounts.is_empty() { ui.empty(r(c.x, y, c.w, 130.), ic::SPARKLE, "Aucun compte trouvé", "Connecte le tien dans ton navigateur"); ui.button(r(c.cx() - 90., y + 134., 180., 36.), if a.ai_login.is_some() { "Navigateur…" } else { "Ajouter un compte" }, None, Kind::Main, if a.ai_login.is_some() { Act::None } else { Act::AiAdd }); return y + 170. + P; }
    let left = |s: i64| if s <= 0 { "bientôt".into() } else if s < 3600 { format!("{} min", s / 60 + 1) } else if s < 86400 { format!("{} h {:02}", s / 3600, s / 60 % 60) } else { format!("{} j {} h", s / 86400, s / 3600 % 24) };
    if let Some((x, f)) = a.spare().filter(|_| a.accounts.len() > 1) { ui.text(&format!("Prends {} : il lui reste {:.0} %", x.name, f * 100.), r(c.x + 2., y, c.w, 20.), Font::Strong, 13., t.mint); y += 20. + S2; }
    for (i, x) in a.accounts.iter().enumerate() {
        let b = r(c.x, y, c.w, 46. + if x.error.is_empty() { x.limits.len() as f32 * 52. } else { 30. });
        ui.card(b);
        ui.hit_tip(b, Act::Ai(x.dir.clone()), "Discuter ; clic droit : nom, ordre, affichage");
        ui.c.icon(ic::CLAUDE_LOGO, b.x + 22., b.y + 22., 19., if t.dark { t.accent } else { hex(0xD97757) });
        ui.text(&x.name, r(b.x + 40., b.y + 8., b.w - 130., 28.), Font::Strong, 14., t.ink);
        ui.c.text(&x.plan, r(b.right() - 100., b.y + 8., 88., 28.), Font::Text, 12.5, t.muted, Al::R);
        if !x.error.is_empty() {
            ui.text(&x.error, r(b.x + 40., b.y + 34., b.w - 160., 30.), Font::Text, 13., t.warn);
            let busy = a.ai_login.as_ref() == Some(&x.dir);
            if x.error == crate::sys::ai::LOST { ui.button(r(b.right() - 124., b.y + 34., 112., 32.), if busy { "Navigateur…" } else { "Reconnecter" }, None, Kind::Soft, if busy { Act::None } else { Act::AiLogin(x.dir.clone()) }); }
        }
        else {
            for (j, l) in x.limits.iter().enumerate() {
                let yy = b.y + 42. + j as f32 * 52.;
                let v = ui.spring(key("lim", i * 8 + j), l.used, 10., 0.);
                ui.text(&l.label, r(b.x + 14., yy, 120., 20.), Font::Text, 13., t.ink);
                ui.c.text(&format!("{:.0} % utilisés", l.used * 100.), r(b.right() - 134., yy, 122., 20.), Font::Strong, 12.5, if l.used > 0.9 { t.danger } else { t.ink }, Al::R);
                let k = r(b.x + 14., yy + 22., b.w - 28., 6.);
                ui.bar(k, v, if l.used > 0.9 { t.danger } else { t.accent });
                // trait : part du temps écoulée. À gauche du trait, tu vas moins vite que la limite.
                let at = 1. - (l.reset as f32 / l.span.max(1) as f32).clamp(0., 1.);
                ui.c.rect(r(k.x + (k.w - 2.) * at, k.y - 3., 2., 12.), 1., t.ink.a(0.55));
                ui.text(&format!("Repart dans {}", left(l.reset)), r(b.x + 14., yy + 31., 130., 16.), Font::Text, 11.5, t.muted);
                if let Some((_, d)) = l.pace().filter(|_| l.used < 1.) { ui.c.text(&match l.dry() { Some(s) => format!("{d:+} pts, fini {}", a.around(s)), None => crate::core::time::cap(&crate::app::pace_words(d)) }, r(b.right() - 212., yy + 31., 200., 16.), Font::Strong, 11.5, if d >= 5 { t.danger } else if d <= -5 { t.mint } else { t.muted }, Al::R); }
            }
        }
        y = b.bottom() + S2;
    }
    let l = [("ai_alert", "Prévenir à 80 % utilisés", "", a.cfg.ai_alert > 0), ("ai_solo", "Barre : seulement le premier compte", "", a.cfg.ai_solo), ("ai_chain", "Relancer la session de 5 h", "Un mot à Claude dès qu'elle est finie", a.cfg.ai_chain)];
    let b = r(c.x, y, c.w, l.len() as f32 * 50.);
    ui.card(b);
    for (i, (id, name, help, on)) in l.into_iter().enumerate() {
        let k = r(b.x, b.y + i as f32 * 50., b.w, 50.);
        if i > 0 { ui.filet(k.x + S4, k.y, k.w - 2. * S4); }
        ui.text(name, r(k.x + S4, k.y + if help.is_empty() { 0. } else { 6. }, k.w - 90., if help.is_empty() { k.h } else { 20. }), Font::Strong, 13.5, t.ink);
        ui.text(help, r(k.x + S4, k.y + 26., k.w - 90., 16.), Font::Text, 12., t.muted);
        ui.toggle(k.right() - S3, k.cy(), on, id, Act::Set(id, if on { "non" } else { "oui" }.into()));
    }
    y = b.bottom() + S2;
    let busy = a.ai_login.as_ref().is_some_and(|d| !a.accounts.iter().any(|x| x.dir == *d));
    ui.button(r(c.x, y, c.w, 34.), if busy { "Termine la connexion dans ton navigateur" } else { "Ajouter un compte" }, None, Kind::Ghost, if busy { Act::None } else { Act::AiAdd });
    y + 34. + P - S2
}

pub fn chat(ui: &mut Ui, a: &App, c: R) -> f32 {
    let t = ui.t;
    let who = a.accounts.iter().find(|x| x.dir == a.chat_with).or(a.accounts.first()).map_or("", |x| x.name.as_str());
    let mut y = ui.head(c, "Claude", who);
    ui.icon_btn(r(c.right() - 34., c.y, 34., 34.), ic::PLUS, "Nouvelle discussion", Act::ChatNew);
    let m = crate::sys::claude::MODELS;
    ui.segments(r(c.x, y, c.w, 34.), "modele", &m.map(|x| (x.0, None)), m.iter().position(|x| x.1 == a.cfg.chat_model).unwrap_or(1), Act::ChatModel);
    y += 34. + S2;
    let h = 340.;
    let b = r(c.x, y, c.w, h);
    if a.chat.is_empty() { ui.empty(b, ic::CHAT_CIRCLE, "Pose ta question", "La réponse passe par ton Claude Code"); }
    else {
        let g = ui.c.g.clone();
        let w = c.w - 60.;
        let l: Vec<_> = a.chat.iter().map(|m| (m.0, g.long(&m.1, 13.5, w - 2. * S3))).collect();
        let hs: Vec<f32> = l.iter().map(|x| x.1.as_ref().map_or(20., |l| l.height()) + 2. * 9.).collect();
        let total = hs.iter().map(|h| h + S2).sum::<f32>();
        // suit la réponse qui s'écrit
        let len = (total, a.chat.len() as f32);
        if ui.m.scroll.insert(key("chatlen", 0), len) != Some(len) { ui.m.scroll.entry(key("chat", 0)).or_default().0 = f32::MAX; }
        ui.scroll("chat", b, total, |ui, mut y| for (i, (me, l)) in l.iter().enumerate() {
            let Some(l) = l else { continue };
            let k = r(if *me { b.right() - 8. - w } else { b.x }, y, w, hs[i]);
            ui.c.rect(k, R_CARD, if *me { t.accent_soft } else { t.surface });
            ui.c.long(l, (k.x + S3, k.y + 9.), t.ink, (0, 0), t.accent_soft);
            if !*me { ui.hit_tip(k, Act::ChatCopy(i), "Clic : copier"); }
            y += hs[i] + S2;
        });
    }
    y += h + S2;
    if !a.chat_error.is_empty() { ui.text(&a.chat_error, r(c.x + 4., y, c.w - 8., 20.), Font::Strong, 12.5, t.danger); y += 24.; }
    let end = if a.chat_busy { 92. } else { 0. };
    ui.field(r(c.x, y, c.w - end, 40.), Some(ic::CHAT_CIRCLE), &a.chat_text, a.focus == Some(Field::Chat), if a.chat_busy { "Claude répond…" } else { "Écris, puis Entrée" }, Field::Chat);
    if a.chat_busy { ui.button(r(c.right() - 84., y + 2., 84., 36.), "Arrêter", None, Kind::Soft, Act::ChatStop); }
    y + 40. + P
}
