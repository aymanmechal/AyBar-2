//! Twitch : chaînes suivies en direct, et celles qui préviennent.
use super::*;
use crate::core::twitch::{count, find, Live};
use crate::sys::twitch::{face as face_key, Status};

/// Image d'une chaîne, ou son initiale.
pub fn face(ui: &mut Ui, a: &App, x: &Live, b: R) {
    let t = ui.t;
    match a.crests.get(&face_key(&x.id)) {
        Some(i) => ui.c.image(i, b, b.w / 2., 1.),
        None => { ui.c.circle(b.cx(), b.cy(), b.w / 2., t.accent_soft); ui.c.text(&x.name.chars().next().unwrap_or('?').to_uppercase().collect::<String>(), b, Font::Strong, b.w * 0.46, t.ink, Al::M); }
    }
}
/// « 25 min », « 3 h 05 ».
fn since(s: i64) -> String { let m = (s / 60).max(0); if m < 60 { format!("{m} min") } else { format!("{} h {:02}", m / 60, m % 60) } }

pub fn twitch(ui: &mut Ui, a: &App, c: R) -> f32 {
    let t = ui.t;
    let s = &a.twitch;
    let mut y = ui.head(c, "Twitch", "");
    match s.status {
        Status::Off => {
            ui.empty(r(c.x, y, c.w, 120.), ic::TWITCH_LOGO, "Qui est en direct ?", "Les chaînes que tu suis, dans ta barre");
            y += 128.;
            if a.ids.1.is_empty() { ui.c.text("Arrive dans une prochaine version.", r(c.x, y, c.w, 20.), Font::Text, 13., t.muted, Al::M); return y + 20. + P; }
            ui.button(r(c.cx() - 100., y, 200., 38.), "Relier Twitch", Some(ic::TWITCH_LOGO), Kind::Main, Act::TwitchLogin);
            y += 38. + S3;
            ui.c.text("AyBar lit seulement les chaînes que tu suis.", r(c.x, y, c.w, 18.), Font::Text, 12.5, t.muted, Al::M);
            y += 18.;
        }
        Status::Code => {
            ui.c.para("Sur la page de Twitch, vérifie que ce code est le bon, puis accepte :", r(c.x, y, c.w, 38.), Font::Text, 13.5, t.ink);
            y += 44.;
            let b = r(c.x, y, c.w, 64.);
            ui.card(b);
            ui.c.text(&s.code, b, Font::Title, 28., t.ink, Al::M);
            y = b.bottom() + S3;
            let w = (c.w - S2) / 2.;
            ui.button(r(c.x, y, w, 36.), "Annuler", None, Kind::Ghost, Act::TwitchLogout);
            ui.button(r(c.x + w + S2, y, w, 36.), "Ouvrir la page", None, Kind::Main, Act::TwitchPage);
            y += 36.;
        }
        Status::Ready => {
            ui.icon_btn(r(c.right() - 32., c.y, 32., 32.), ic::SIGN_OUT, &format!("Délier {}", s.user), Act::TwitchLogout);
            let top = a.cfg.top_channels();
            // les prioritaires : toujours là, en grand, dans l'ordre choisi. `i` : leur place dans la liste
            let l: Vec<(usize, Live, bool)> = top.iter().enumerate().filter_map(|(i, id)| match s.live.iter().find(|x| x.id == *id) {
                Some(x) => Some((i, x.clone(), true)),
                None => s.all.iter().find(|x| x.id == *id).map(|x| (i, Live { id: x.id.clone(), login: x.login.clone(), name: x.name.clone(), ..Default::default() }, false)),
            }).collect();
            let rest: Vec<&Live> = s.live.iter().filter(|x| !top.contains(&x.id)).collect();
            if top.is_empty() {
                let b = r(c.x, y, c.w, 58.);
                ui.card(b);
                ui.c.icon(ic::STAR, b.x + 26., b.cy(), 20., t.accent_ink);
                ui.text("Choisis tes chaînes préférées", r(b.x + 48., b.y + 10., b.w - 60., 20.), Font::Strong, 13.5, t.ink);
                ui.text("En haut, même hors ligne, et dans ta barre", r(b.x + 48., b.y + 30., b.w - 60., 18.), Font::Text, 12.5, t.muted);
                y = b.bottom() + S3;
            }
            const ROW: f32 = 56.;
            let h = l.len().min(6) as f32 * ROW;
            if h > 0. { ui.card(r(c.x, y, c.w, h)); }
            ui.scroll("tw", r(c.x, y, c.w, h), l.len() as f32 * ROW, |ui, y0| for (n, (i, x, on)) in l.iter().enumerate() {
                let dy = n as f32 * ROW;
                let b = r(c.x, y0 + dy + ui.spring(key(&x.id, 74), dy, 26., 0.) - dy, c.w - 6., ROW);
                let (held, moving) = (a.channel_drag.as_ref() == Some(&x.id), a.channel_drag.is_some());
                let v = ui.ease(key(&x.id, 75), if held { 1. } else { 0. });
                if v > 0.01 { ui.c.rect(b.pad(3., 2.), R_CTL, t.accent_soft.a(v)); } else if !moving { ui.row_bg(key("tw", n), b.pad(2., 2.), false); }
                if l.len() > 1 { for j in 0..3 { for x in [b.x + 8., b.x + 13.] { ui.c.circle(x, b.cy() + (j as f32 - 1.) * 5., 1.2, t.muted.a(0.7)); } } }
                let k = r(b.x + 20., b.cy() - 18., 36., 36.);
                face(ui, a, x, k);
                // hors ligne : présente, mais éteinte
                if !on { ui.c.rect(k, 18., t.surface.a(0.55)); } else { ui.c.circle(k.right() - 4., k.bottom() - 4., 6.5, t.surface); ui.c.circle(k.right() - 4., k.bottom() - 4., 4.5, t.danger); }
                let w = b.w - 66. - 78.;
                ui.text(&x.name, r(b.x + 66., b.y + 9., w, 20.), Font::Strong, 14., if *on { t.ink } else { t.muted });
                let sub = if *on { [x.game.clone(), count(x.viewers), since(a.unix - x.since)].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" · ") } else { "Hors ligne".into() };
                ui.text(&sub, r(b.x + 66., b.y + 29., w, 18.), Font::Text, 12., t.muted);
                ui.hit_tip(b, Act::OpenUrl(format!("https://www.twitch.tv/{}", x.login)), if *on { &x.title } else { "Voir sa page" });
                // pas pendant qu'on glisse : cette zone suit l'animation, et renverrait la chaîne d'où elle vient
                if !moving { ui.hit_tip(r(b.x, b.y, 60., ROW), Act::TwitchRow(*i), if l.len() > 1 { "Glisse pour changer l'ordre" } else { "" }); }
                let bell = a.cfg.twitch.contains(&x.id);
                ui.icon_btn_c(r(b.right() - 74., b.cy() - 16., 32., 32.), if bell { ic::BELL_RINGING } else { ic::BELL }, if bell { "Ne plus me prévenir" } else { "Me prévenir quand cette chaîne commence" }, if bell { t.accent_ink } else { t.muted }, Font::Icon, Act::TwitchBell(x.id.clone()));
                ui.icon_btn_c(r(b.right() - 40., b.cy() - 16., 32., 32.), ic::STAR, "Retirer de mes chaînes", t.accent_ink, Font::Fill, Act::TwitchTop(x.id.clone()));
                // la zone sensible est déjà à la bonne place, pendant que la ligne y glisse
                if moving { ui.hit(r(c.x, y0 + dy, c.w, ROW), Act::TwitchRow(*i)); }
            });
            y += h + if h > 0. { S3 } else { 0. };
            // toutes les chaînes suivies, en direct ou non
            if !s.all.is_empty() {
                ui.field(r(c.x, y, c.w, 38.), Some(ic::MAGNIFYING_GLASS), &a.channel, a.focus == Some(Field::Channel), "Ajouter une chaîne que tu suis", Field::Channel);
                y += 38. + S2;
                let found = find(&s.all, &a.channel.text);
                if found.is_empty() && !a.channel.text.trim().is_empty() { ui.text("Aucune chaîne suivie à ce nom.", r(c.x + 4., y, c.w, 24.), Font::Text, 12.5, t.muted); y += 28.; }
                for (i, x) in found.into_iter().enumerate() {
                    let b = r(c.x, y, c.w, 32.);
                    let on = top.contains(&x.id);
                    ui.row_bg(key("twf", i), b, false);
                    ui.text(&x.name, r(b.x + 12., b.y, b.w - 60., b.h), Font::Strong, 13.5, t.ink);
                    ui.c.glyph(ic::STAR, b.right() - 22., b.cy(), 16., if on { t.accent_ink } else { t.muted }, if on { Font::Fill } else { Font::Icon });
                    ui.hit_tip(b, Act::TwitchTop(x.id.clone()), if on { "Retirer de mes chaînes" } else { "Mettre dans mes chaînes" });
                    y += 32.;
                }
            }
            if !s.read { ui.text("Lecture des chaînes…", r(c.x + 4., y, c.w, 24.), Font::Text, 12.5, t.muted); y += 28.; }
            else if l.is_empty() && rest.is_empty() { ui.text("Personne en direct pour l'instant.", r(c.x + 4., y, c.w, 24.), Font::Text, 12.5, t.muted); y += 28.; }
            // le reste : une ligne fine chacun, sans rien qui attire l'œil
            if !rest.is_empty() {
                const THIN: f32 = 28.;
                y += S1;
                ui.text(&format!("{} en direct · {}", if top.is_empty() { "Tes abonnements" } else { "Les autres" }, rest.len()), r(c.x + 4., y, c.w, 18.), Font::Text, 12., t.muted);
                y += 22.;
                let h = rest.len().min(if l.len() > 4 { 4 } else { 6 }) as f32 * THIN;
                ui.scroll("twr", r(c.x, y, c.w, h), rest.len() as f32 * THIN, |ui, y0| for (i, x) in rest.iter().enumerate() {
                    let b = r(c.x, y0 + i as f32 * THIN, c.w - 6., THIN);
                    let hot = ui.hot(b);
                    ui.row_bg(key("twr", i), b, false);
                    face(ui, a, x, r(b.x + 6., b.cy() - 9., 18., 18.));
                    let sub = [x.game.as_str(), &count(x.viewers)].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" · ");
                    ui.text(&x.name, r(b.x + 32., b.y, 128., b.h), Font::Text, 12.5, if hot { t.ink } else { t.muted });
                    if !hot { ui.c.text(&sub, r(b.x + 164., b.y, b.w - 172., b.h), Font::Text, 11.5, t.muted.a(0.8), Al::R); }
                    ui.hit_tip(b, Act::OpenUrl(format!("https://www.twitch.tv/{}", x.login)), &format!("{sub} · {}", x.title));
                    if hot { ui.icon_btn_c(r(b.right() - 32., b.cy() - 13., 26., 26.), ic::STAR, "Mettre dans mes chaînes", t.accent_ink, Font::Icon, Act::TwitchTop(x.id.clone())); }
                });
                y += h;
            }
        }
    }
    if !s.error.is_empty() { ui.c.para(&s.error, r(c.x + 2., y + S2, c.w, 36.), Font::Strong, 12.5, t.danger); y += 44.; }
    y + P
}
