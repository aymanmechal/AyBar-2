//! Twitch : chaînes suivies en direct, et celles qui préviennent.
use super::*;
use crate::core::twitch::{count, Live};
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
            const ROW: f32 = 56.;
            ui.icon_btn(r(c.right() - 32., c.y, 32., 32.), ic::SIGN_OUT, &format!("Délier {}", s.user), Act::TwitchLogout);
            if s.live.is_empty() { ui.empty(r(c.x, y, c.w, 120.), ic::TWITCH_LOGO, if s.read { "Personne en direct" } else { "Lecture des chaînes…" }, if s.read { "Tes chaînes apparaîtront ici" } else { "" }); y += 120.; }
            let h = s.live.len().min(8) as f32 * ROW;
            ui.scroll("tw", r(c.x, y, c.w, h), s.live.len() as f32 * ROW, |ui, y0| for (i, x) in s.live.iter().enumerate() {
                let b = r(c.x, y0 + i as f32 * ROW, c.w - 6., ROW - 2.);
                ui.row_bg(key("tw", i), b, false);
                face(ui, a, x, r(b.x + 8., b.cy() - 18., 36., 36.));
                let w = b.w - 54. - 42.;
                ui.text(&x.name, r(b.x + 54., b.y + 8., w, 20.), Font::Strong, 14., t.ink);
                let sub = [x.game.clone(), count(x.viewers), since(a.unix - x.since)].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" · ");
                ui.text(&sub, r(b.x + 54., b.y + 28., w, 18.), Font::Text, 12., t.muted);
                ui.hit_tip(b, Act::OpenUrl(format!("https://www.twitch.tv/{}", x.login)), &x.title);
                let on = a.cfg.twitch.contains(&x.id);
                ui.icon_btn_c(r(b.right() - 38., b.cy() - 16., 32., 32.), if on { ic::BELL_RINGING } else { ic::BELL }, if on { "Ne plus me prévenir" } else { "Me prévenir quand cette chaîne commence" }, if on { t.accent_ink } else { t.muted }, Font::Icon, Act::TwitchBell(x.id.clone()));
            });
            y += h;
        }
    }
    if !s.error.is_empty() { ui.c.para(&s.error, r(c.x + 2., y + S2, c.w, 36.), Font::Strong, 12.5, t.danger); y += 44.; }
    y + P
}
