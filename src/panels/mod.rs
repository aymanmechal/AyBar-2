//! Panneaux. Chacun se dessine à partir de l'état et renvoie sa hauteur ; la fenêtre s'y adapte.
mod ai;
mod daily;
pub mod discord;
mod lighten;
pub mod more;
mod places;
mod settings;
mod show;
mod start;
mod system;
mod sort;
mod tidy;
mod timer;
mod evening;
mod play;
mod profile;
mod space;
mod transit;
mod twitch;
mod weather;
pub use places::{map_order, map_rect, map_scale};
pub use start::{cell_at, cell_in};
pub use settings::WAITING;
pub use evening::{card, card_h, poster};
pub use play::FACE_STEP;
pub use space::PINS;
pub use transit::plate;
pub use system::trouble;
pub use twitch::face;
pub use more::{deck_icon, on, pick, when, DECK_ICONS};
use crate::app::*;
use crate::ui::{icons as ic, *};

/// Marge intérieure commune.
pub const P: f32 = S4;

pub fn width(p: &Panel, a: &App) -> f32 {
    match p { Panel::Voice => play::voice_w(a), Panel::Show => show::width(a), Panel::Start => 580., Panel::Settings => 560., Panel::DiscordSet => 400., Panel::Places => 460., Panel::Welcome | Panel::News | Panel::Chat => 460., Panel::Notes => if a.note.as_ref().is_some_and(|n| n.art.is_some()) { 560. } else { 400. }, Panel::Postit => 320., Panel::Menu(_) => 256., Panel::Folder(_) => 348., Panel::Agenda | Panel::Calendars => 348., _ => 372. }
}
/// `h` : hauteur connue (celle de l'image d'avant). Renvoie la vraie.
pub fn draw(ui: &mut Ui, a: &App, p: &Panel, h: f32) -> f32 {
    let w = width(p, a);
    let t = ui.t;
    let b = r(0., 0., w, h);
    ui.c.rect(b, R_WIN, t.bg);
    ui.c.stroke(b, R_WIN, t.line, 1.);
    ui.hit(b, Act::None);
    let c = r(P, P, w - 2. * P, 0.);
    match p {
        Panel::Start => start::start(ui, a, c),
        Panel::Folder(id) => start::folder(ui, a, c, id),
        Panel::Media => daily::media(ui, a, c),
        Panel::Timer => timer::timer(ui, a, c),
        Panel::Todos => daily::todos(ui, a, c),
        Panel::Postit => daily::postit(ui, a, c),
        Panel::Agenda => daily::agenda(ui, a, c),
        Panel::Sound => system::sound(ui, a, c),
        Panel::Net => system::net(ui, a, c),
        Panel::Chat => ai::chat(ui, a, c),
        Panel::Bluetooth => system::bluetooth(ui, a, c),
        Panel::Screens => system::screens(ui, a, c),
        Panel::Show => show::show(ui, a, c),
        Panel::Time => system::time(ui, a, c),
        Panel::Notes => daily::notes(ui, a, c),
        Panel::Discord => discord::discord(ui, a, c),
        Panel::DiscordSet => discord::set(ui, a, c),
        Panel::Calendars => daily::calendars(ui, a, c),
        Panel::Clip => daily::clip(ui, a, c),
        Panel::System => system::system(ui, a, c),
        Panel::Monitor => system::monitor(ui, a, c),
        Panel::Places => places::places(ui, a, c),
        Panel::Tidy => tidy::tidy(ui, a, c),
        Panel::Big => tidy::big(ui, a, c),
        Panel::Sort => sort::sort(ui, a, c),
        Panel::Shelf => tidy::shelf(ui, a, c),
        Panel::Lighten => lighten::lighten(ui, a, c),
        Panel::Ai => ai::ai(ui, a, c),
        Panel::Lueur => more::lueur(ui, a, c),
        Panel::Foot => more::foot(ui, a, c),
        Panel::Transit => transit::transit(ui, a, c),
        Panel::Twitch => twitch::twitch(ui, a, c),
        Panel::Series => evening::series(ui, a, c),
        Panel::Evening => evening::evening(ui, a, c),
        Panel::Voice => play::voice(ui, a),
        Panel::Obs => play::obs(ui, a, c),
        Panel::Games => play::games(ui, a, c),
        Panel::Bug => play::bug(ui, a, c),
        Panel::Idea => play::idea(ui, a, c),
        Panel::Weather => weather::weather(ui, a, c),
        Panel::Profiles => profile::models(ui, a, c),
        Panel::Profile(id) => profile::edit(ui, a, c, id),
        Panel::Week => evening::week(ui, a, c),
        Panel::Deck => more::deck(ui, a, c),
        Panel::Spaces => space::models(ui, a, c),
        Panel::DeckEdit(id) => more::deck_edit(ui, a, c, id),
        Panel::Settings => settings::settings(ui, a, c),
        Panel::Name(k, own) => settings::name(ui, a, c, k, own),
        Panel::News => settings::news(ui, a, c),
        Panel::Welcome => settings::welcome(ui, a, c),
        Panel::Menu(l) => menu(ui, l, w),
    }
}
/// Punaise au coin du panneau : visible sous la souris, ou tant qu'il est épinglé. Il se déplace alors par son en-tête.
pub fn pin(ui: &mut Ui, w: f32, on: bool) {
    // sous les boutons de l'en-tête : eux gardent leur clic
    if on { let at = ui.hits.len().min(1); ui.hit(r(0., 0., w, 52.), Act::Carry); if let Some(h) = ui.hits.pop() { ui.hits.insert(at, h); } }
    let v = ui.ease(key("pin", 0), if on || ui.mouse.is_some() { 1. } else { 0. });
    if v < 0.05 { return; }
    let (t, b) = (ui.t, r(w - 19., -7., 26., 26.));
    let hot = ui.hot(b);
    ui.c.circle(b.cx(), b.cy(), 13., (if on { t.accent } else if hot { t.accent_soft } else { t.surface }).a(v));
    ui.c.ring(b.cx(), b.cy(), 12.5, 1., 1., t.line.a(v), t.line.a(v));
    ui.c.glyph(ic::PUSH_PIN, b.cx(), b.cy(), 15., if on { t.on_accent } else { t.ink }.a(v), if on { Font::Fill } else { Font::Icon });
    ui.hit_tip(b, Act::Stick, if on { "Désépingler" } else { "Épingler : reste ouvert" });
}
fn menu(ui: &mut Ui, l: &[Item], w: f32) -> f32 {
    let t = ui.t;
    let mut y = 8.;
    for (i, it) in l.iter().enumerate() {
        if it.act == Act::None {
            if it.label.is_empty() { ui.filet(14., y + 4., w - 28.); y += 9.; continue; }
            ui.text(&it.label, r(18., y, w - 36., 30.), Font::Title, 15., t.ink);
            y += 32.;
            continue;
        }
        let b = r(8., y, w - 16., 34.);
        ui.row_bg(key("menu", i), b, false);
        let c = if it.danger { t.danger } else { t.ink };
        ui.c.icon(it.icon, b.x + 18., b.cy(), 17., if it.danger { t.danger } else { t.muted });
        ui.text(&it.label, r(b.x + 36., b.y, b.w - 44., b.h), Font::Text, 13.5, c);
        ui.hit(b, it.act.clone());
        y += 34.;
    }
    y + 8.
}
/// Palette sur deux rangées ; la dernière case ouvre la teinte libre. Renvoie le y du dessous.
fn swatches(ui: &mut Ui, c: R, cur: &str, act: impl Fn(String) -> Act, free: Option<Act>) -> f32 {
    let t = ui.t;
    let cur = cur.to_lowercase();
    let step = c.w / 12.;
    let known = FOLDERS.iter().any(|x| hex(x.0).to_hex() == cur);
    for i in 0..FOLDERS.len() + free.is_some() as usize {
        let (cx, cy) = (c.x + (i % 12) as f32 * step + step / 2., c.y + (i / 12) as f32 * 28. + 12.);
        let b = r(cx - 13., cy - 13., 26., 26.);
        let hot = ui.hot(b);
        let k = ui.spring(key("fc", i), if hot { 1.14 } else { 1. }, 32., 0.3);
        let (on, tip, ac) = match (FOLDERS.get(i), &free) {
            (Some((h, n)), _) => { let h = hex(*h); ui.c.circle(cx, cy, 9.5 * k, h); (h.to_hex() == cur, *n, act(h.to_hex())) }
            (None, f) => {
                let hs: Vec<C> = (0..7).map(|i| hsl(i as f32 / 6., 0.85, 0.62)).collect();
                ui.c.ramp(r(cx - 9.5 * k, cy - 9.5 * k, 19. * k, 19. * k), 10., &hs);
                (!known && !cur.is_empty(), "Une autre couleur", f.clone().unwrap_or(Act::None))
            }
        };
        if on { ui.c.ring(cx, cy, 12.2, 2., 1., t.ink, t.ink); }
        ui.hit_tip(b, ac, tip);
    }
    c.y + 56. + S2
}
/// Bouton « Réglages » des en-têtes.
fn gear(ui: &mut Ui, c: R) { ui.icon_btn(r(c.right() - 32., c.y, 32., 32.), ic::GEAR_SIX, "Réglages", Act::Open(Panel::Settings)) }
