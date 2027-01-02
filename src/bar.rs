//! La barre : une rangée de tuiles sur une seule surface. Trois groupes (apps, infos, système) collés au centre, ou répartis
//! sur toute la largeur quand une fenêtre est agrandie.
use crate::app::*;
use crate::sys::discord::Ask as Voice;
use crate::core::time::{cap, DAYS, MONTHS};
use crate::ui::{icons as ic, *};

/// Marge sous la barre, et place au-dessus pour la loupe et les sauts.
pub const GAP: f32 = 8.;
pub const HEAD: f32 = 40.;
const PAD: f32 = 6.;
/// Place du compte à rebours, à gauche de la météo.
const COUNT: f32 = 66.;
/// Place du temps en très grand : minutes, puis heures.
const BIG: [f32; 2] = [78., 104.];

pub fn height(size: &str) -> f32 { match size { "s" => 46., "l" => 62., _ => 54. } }
pub fn window_h(size: &str) -> f32 { height(size) + GAP + HEAD }


/// Largeur du nom et du pourcentage d'un compte Claude.
const AI_TEXT: f32 = 72.;
/// Limites d'IA en grand : colonne du logo (seul, ou avec le nom du compte), puis les deux barres.
const AI_HEAD: [f32; 2] = [28., 52.];
const AI_ROWS: f32 = 166.;

struct Bar<'a, 'b> { ui: &'a mut Ui<'b>, a: &'a App, it: f32, y: f32, top: bool, /// Place manquante : 0 = tout, puis les tuiles se réduisent à leur icône.
    tight: u8, /// Message en cours, et la tuile qui le montre.
    host: Option<(Banner, &'static str)>, /// Pas d'une app à la suivante.
    cell: f32, /// Tuiles que tu veux en icône seule.
    small: &'a [String], decks: Vec<&'a crate::core::deck::Button>, /// Jauges de cette barre.
    shown: Vec<String>, /// Limites d'IA en grand.
    clock: bool, big: bool }
/// Une jauge de la tuile Ressources. `free` : place libre d'un disque ; `text` : largeur de sa valeur.
struct Gauge { id: String, name: String, v: f32, icon: Option<char>, free: Option<f64>, text: f32 }

/// Tuiles qui s'effacent quand tout ne tient pas, la première d'abord. Leurs panneaux s'ouvrent aussi depuis Démarrer (`PLACES`).
const YIELD: [&str; 19] = ["desktop", "tidy", "clip", "obs", "time", "deck", "lueur", "transit", "series", "twitch", "foot", "ai", "notes", "monitor", "discord", "shelf", "media", "timer", "todos"];
/// Dessine la barre dans une fenêtre de largeur `w`. `full` : 0 = pilule, 1 = pleine largeur. Renvoie la boîte de la barre.
/// `away` : la barre est rangée hors de l'écran.
pub fn draw(ui: &mut Ui, a: &App, tiles: &[String], at: (i32, i32), w: f32, full: bool, away: bool) -> R {
    let h = height(&a.cfg.size);
    let f = ui.spring(key("full", 0), if full { 1. } else { 0. }, 20., 0.);
    let top = a.cfg.top;
    let gone = ui.spring(key("away", 0), if away { 1. } else { 0. }, 24., 0.);
    let slide = gone * (h + GAP + 4.);
    let y0 = if top { GAP * (1. - f) - slide } else { HEAD + GAP * f + slide };
    if gone > 0.98 { // presque invisible, mais sent la souris au bord de l'écran
        let e = r(0., if top { 0. } else { window_h(&a.cfg.size) - 2. }, w, 2.);
        ui.c.rect(e, 0., C(0., 0., 0., 0.012));
        ui.hit(e, Act::None);
        return e;
    }
    let mut b = Bar { big: a.cfg.size_at(at, "ai") == 2, clock: a.cfg.size_at(at, "timer") == 2, ui, a, it: h - 2. * PAD, y: y0 + PAD, top, tight: 0, small: a.cfg.small_at(at), decks: a.cfg.decks_at(at), shown: a.cfg.gauges_at(at), host: a.host(tiles), cell: h - 2. * PAD + 2. };
    // largeur de chaque groupe, et place entre les groupes
    let gap = |t: &str| if t == "start" || t == "desktop" { 4. } else { PAD };
    let sep = 13.;
    let sides = crate::core::config::blocks(tiles);
    let group = |t: &str| sides.iter().position(|b| b.iter().any(|x| x == t)).unwrap_or_else(|| crate::core::config::block_of(t));
    let mut names: Vec<&str> = tiles.iter().map(String::as_str).collect();
    if let Some((_, "now")) = b.host { names.push("now"); }
    if !a.cfg.shelf.is_empty() || a.arrived().is_some() { names.push("shelf"); }
    if a.cfg.evening.on { names.push("evening"); }
    let mut room = 0f32;
    // la souris va cliquer : rien ne change de largeur ni ne s'efface avant, sinon le bouton visé glisse. Un contenu trop large attend en icône
    let still = a.still.is_some();
    let cell = b.cell;
    let mut tiles = loop {
        let tiles: Vec<(&str, f32)> = names.iter().map(|t| (*t, b.width(t))).filter(|t| t.1 > 0.).collect();
        let mut gw = [0f32; 3];
        for (t, w) in &tiles { gw[group(t)] += w + gap(t); }
        let used = gw.iter().filter(|g| **g > 0.).count();
        let total = gw.iter().sum::<f32>() + sep * used.saturating_sub(1) as f32 + PAD;
        let over = total - (w - 2. * GAP);
        if over <= 0.5 { room = room.max(-over); break tiles; }
        if b.tight < 4 { b.tight += 1; continue; }
        // petit écran : les apps se serrent un peu, puis les tuiles les moins pressées s'effacent. Démarrer et l'heure restent toujours
        let (n, least) = (a.slots.len().max(1) as f32, cell.min(30.));
        if b.cell > least { b.cell = (b.cell - over / n).max(least); continue; }
        if let Some(i) = YIELD.iter().find_map(|d| names.iter().position(|t| t == d && b.host.is_none_or(|h| h.1 != *d) && !(still && b.ui.m.held.contains_key(&key(d, 78))))) { b.ui.m.held.remove(&key(names.remove(i), 78)); b.cell = cell; continue; }
        if b.cell > 22. { b.cell = (b.cell - over / n).max(22.); continue; }
        break tiles;
    };
    // serrée, mais il reste de la place : d'abord à la tâche, puis à la musique, pour qu'on puisse les lire
    for (id, full) in [("todos", 190.), ("media", 206.)] {
        if let Some(x) = tiles.iter_mut().find(|x| b.tight > 0 && x.0 == id && x.1 > b.it && x.1 < full) { let d = room.min(full - x.1); x.1 += d; room -= d; }
    }
    // une tuile qui change de taille pousse les autres en douceur
    let mut wait: Vec<&str> = vec![];
    let tiles: Vec<(&str, f32)> = tiles.into_iter().filter_map(|(t, w)| {
        let k = key(t, 78);
        let to = if still && t != "apps" { *b.ui.m.held.get(&k)? } else { b.ui.m.held.insert(k, w); w };
        if to < w - 1. { wait.push(t); }
        Some((t, b.ui.spring(k, to, 24., 0.)))
    }).collect();
    let mut gw = [0f32; 3];
    for (t, w) in &tiles { gw[group(t)] += w + gap(t); }
    let total = gw.iter().sum::<f32>() + sep * gw.iter().filter(|g| **g > 0.).count().saturating_sub(1) as f32 + PAD;
    let bw = total + (w - total) * f;
    let bx = (w - bw) / 2.;
    let bar = r(bx, y0, bw, h);
    let rad = R_WIN * (1. - f);
    let t = b.ui.t;
    if f < 0.99 { b.ui.c.shadow(bar, rad, t.shadow.a(1. - f), 16., if top { 3. } else { 4. }); }
    b.ui.c.rect(bar, rad, t.bg);
    if t.dark && f < 0.5 { b.ui.c.stroke(bar, rad, t.line, 1.); }
    b.ui.hit(bar, Act::None);
    // départ de chaque groupe : à la suite (pilule), ou gauche / centre / droite (pleine largeur)
    let mut x = bx + PAD;
    let mut start = [0f32; 3];
    for g in 0..3 { start[g] = x; if gw[g] > 0. { x += gw[g] + sep; } }
    // au centre de l'écran si la place le permet, sinon contre les apps
    let right = bar.right() - gw[2];
    let wide = [bx + PAD, ((w - gw[1]) / 2.).min(right - gw[1]).max(bx + PAD + gw[0]), right];
    let mut xs = [0f32; 3];
    for g in 0..3 { xs[g] = start[g] + (wide[g] - start[g]) * f; }
    let xs0 = xs;
    for (id, tw) in &tiles {
        let g = group(id);
        let x = b.ui.spring(key(id, 77), xs[g], 26., 0.) ;
        let (old, own) = (b.tight, b.tight_of(id));
        b.tight = if wait.contains(id) { 4 } else { own };
        b.tile(id, r(x, b.y, *tw, b.it));
        b.tight = old;
        xs[g] += tw + gap(id);
    }
    for g in 1..3 {
        if gw[g] > 0. && gw[..g].iter().any(|v| *v > 0.) && f < 0.98 {
            let x = xs0[g] - (sep + PAD) / 2.;
            b.ui.c.line((x, bar.y + 15.), (x, bar.bottom() - 15.), t.line.mix(t.muted, 0.15).a(1. - f), 1.2);
        }
    }
    bar
}

impl Bar<'_, '_> {
    fn gauges(&self) -> Vec<Gauge> {
        self.a.gauge_list().into_iter().filter(|g| self.shown.contains(&g.0)).map(|(id, name, v)| {
            let free = self.a.stats.disks.iter().find(|d| d.0 == id).map(|d| d.1);
            let icon = match id.as_str() { "cpu" => Some(ic::CPU), "ram" => Some(ic::MEMORY), "gpu" => Some(ic::GRAPHICS_CARD), _ => None };
            Gauge { text: if free.is_some() { 48. } else { 33. }, id, name, v, icon, free }
        }).collect()
    }
    /// Valeurs écrites à côté des anneaux, tant que la place le permet.
    fn wide_gauges(&self, tight: u8) -> bool { tight == 0 }
    /// Nom et pourcentage de chaque compte : gardés plus longtemps quand il n'y en a qu'un.
    fn ai_big(&self, tight: u8) -> bool { self.big && tight < 2 && !self.a.discreet() }
    fn ai_long(&self, tight: u8) -> bool { !self.a.discreet() && tight < if self.a.bar_accounts().len() > 1 { 2 } else { 3 } }
    /// Place d'une tuile : 4, son icône seule. Un message en cours garde sa largeur.
    fn tight_of(&self, id: &str) -> u8 { if self.small.iter().any(|t| t == id) && self.host.is_none_or(|h| h.1 != id) { 4 } else { self.tight } }
    fn width(&self, id: &str) -> f32 {
        let (it, a, tight) = (self.it, self.a, self.tight_of(id));
        match id {
            "start" => it,
            "apps" => a.slots.len() as f32 * self.cell - if a.slots.is_empty() { 0. } else { 2. },
            _ if self.host.is_some_and(|h| h.1 == id) => [206., 170., 160., 110., it][tight as usize],
            "media" => if a.media.is_some() { [206., 170., 150., it, it][tight as usize] } else { it },
            "timer" if self.clock && tight < 3 => if a.timer.set() { it + BIG[(a.timer.shown() >= 3600) as usize] + 68. } else { it + 172. },
            "timer" => if a.timer.set() { if tight < 3 { it + if a.timer.shown() >= 3600 { 62. } else { 48. } } else { it } } else if tight < 2 && a.wake().is_some() { it + 38. } else { it },
            "todos" => if a.open_todos().is_empty() || a.discreet() { it } else { [190., 160., 130., it, it][tight as usize] },
            "sound" => it,
            "ai" => { let (n, d) = (a.bar_accounts().len() as f32, it - 14.); if self.ai_big(tight) && n > 0. { n * (AI_HEAD[(n > 1.) as usize] + AI_ROWS) + (n - 1.) * 12. + 16. } else if tight == 4 || n == 0. { it } else if self.ai_long(tight) { n * (d + 7. + AI_TEXT) + (n - 1.) * 8. + 16. } else { n * d + (n - 1.) * 6. + 20. } }
            "monitor" => { let l = self.gauges(); if l.is_empty() { it } else { let text: f32 = if self.wide_gauges(tight) { l.iter().map(|g| g.text + 5.).sum() } else { 0. }; l.len() as f32 * (it - 14. + 6.) - 6. + 16. + text } }
            "deck" => it + if tight > 2 { 0. } else { self.decks.len() as f32 * (it - 4.) },
            "clip" | "notes" | "tidy" | "shelf" | "obs" => it,
            "foot" | "transit" | "discord" | "time" | "twitch" | "series" if tight > 1 => it,
            "series" => if a.serie_now().is_empty() { it } else { it + 100. },
            "transit" => if a.next_pass().is_none() || a.discreet() { it } else { it + 100. },
            "evening" => it,
            "twitch" => if a.my_live().is_empty() { it } else { it + 100. },
            "discord" => if a.voice.channel.is_some() || !a.waiting().is_empty() { it + 116. } else { it },
            "time" => 74.,
            "lueur" => it,
            "foot" => if a.foot.iter().any(|f| f.main(a.unix).is_some()) { it + 78. } else { it },
            "system" => it + if a.battery.is_some() { 46. } else { 0. },
            "clock" => (if a.countdown().is_some() && self.tight < 2 { COUNT } else { 0. }) + (if a.weather.is_some() { 124. } else { 92. }) + if a.cfg.seconds { 14. } else { 0. },
            "desktop" => 10.,
            _ => 0.,
        }
    }
    /// Fond de tuile, lumière sous la souris et zone cliquable.
    fn base(&mut self, id: &str, b: R, act: Act, tip: &str, filled: bool) -> f32 {
        let t = self.ui.t;
        let hot = self.ui.hot(b);
        let h = self.ui.ease(key(id, 0), if hot { 1. } else { 0. });
        let rad = R_CARD;
        if filled { self.ui.c.rect(b, rad, t.surface); }
        if !filled || self.ui.fx == Fx::Off { self.ui.c.rect(b, rad, t.accent_soft.a(h * if filled { 0.6 } else { 0.8 })); }
        if self.ui.fx != Fx::Off && h > 0. {
            let at = self.ui.mouse.unwrap_or((b.cx(), b.cy()));
            self.ui.c.glow(b, rad, at, 64., t.accent.a(0.34 * h));
        }
        self.ui.hit_tip(b, act, tip);
        self.ui.press(key(id, 9), b)
    }
    fn tile(&mut self, id: &str, b: R) {
        let (t, a) = (self.ui.t, self.a);
        if let Some((k, _)) = self.host.filter(|h| h.1 == id) { self.banner(id, k, b); return; }
        match id {
            "start" => {
                let pro = a.cfg.profile().filter(|p| p.id != crate::core::profile::HOME);
                let p = self.base(id, b, Act::Open(Panel::Start), &pro.map_or("Démarrer et rechercher".into(), |p| format!("Démarrer · profil {}", p.name)), false);
                let k = b.pad(5., 5.).zoom(p);
                // un profil met son icône à la place du logo
                let (ch, col, ink) = pro.map_or((ic::SQUARES_FOUR, t.accent, t.on_accent), |p| { let c = parse(&p.color); (crate::panels::deck_icon(&p.icon), c.unwrap_or(t.accent), c.map_or(t.on_accent, crate::panels::on)) });
                self.ui.c.rect(k, R_CTL, col);
                self.ui.c.glyph(ch, k.cx(), k.cy(), k.h * 0.6, ink, Font::Fill);
            }
            "apps" => self.apps(b),
            "media" => self.media(b),
            "timer" => self.timer(b),
            "todos" => self.todos(b),
            "sound" => {
                let au = &a.audio;
                let p = self.base(id, b, Act::Open(Panel::Sound), &format!("Son {:.0} %{} · molette : volume", au.vol * 100., if au.mute { ", coupé" } else { "" }), false);
                // le chiffre, le temps d'un réglage
                if a.clock < a.vol_until && !au.mute {
                    let d = self.it - 12.;
                    self.ui.c.ring(b.cx(), b.cy(), d / 2. - 1.5, 3., au.vol, t.line, t.accent);
                    self.ui.c.text(&format!("{:.0}", au.vol * 100.), r(b.cx() - d / 2., b.cy() - d / 2., d, d), Font::Strong, 11., t.ink, Al::M);
                } else { self.ui.c.icon(vol_icon(au), b.cx(), b.cy(), 21. * p, if au.mute { t.warn } else { t.ink }); }
            }
            "ai" => {
                self.base(id, b, Act::Open(Panel::Ai), &self.ai_tip(), true);
                let d = self.it - 14.;
                let l = a.bar_accounts();
                // icône seule : le premier compte
                let l = if self.tight == 4 { &l[..l.len().min(1)] } else { l };
                if l.is_empty() { self.ui.c.icon(ic::CLAUDE_LOGO, b.cx(), b.cy(), 20., t.muted); }
                if self.ai_big(self.tight) { return self.ai_rows(b, l); }
                let long = self.ai_long(self.tight);
                let step = if long { d + 7. + AI_TEXT + 8. } else { d + 6. };
                let x0 = if self.tight == 4 { b.cx() } else { b.x + if long { 8. } else { 10. } + d / 2. };
                for (i, ac) in l.iter().enumerate() {
                    let (cx, cy) = (x0 + i as f32 * step, b.cy());
                    let top = ac.limits.iter().max_by(|x, y| x.used.total_cmp(&y.used)).filter(|_| ac.error.is_empty());
                    let used = top.map_or(0., |l| l.used);
                    let v = self.ui.spring(key("air", i), used, 12., 0.);
                    let col = if used > 0.9 { t.danger } else if used > 0.75 { t.warn } else { t.accent };
                    self.ui.c.ring(cx, cy, d / 2. - 1.5, 3., v, t.sunk, col);
                    // point : où en serait une consommation régulière
                    if let Some((at, _)) = top.and_then(|l| l.pace()) { let (s, c) = (at * std::f32::consts::TAU).sin_cos(); let q = d / 2. - 1.5; self.ui.c.circle(cx + q * s, cy - q * c, 2.2, t.ink); }
                    if ac.error.is_empty() { self.ui.c.icon(ic::CLAUDE_LOGO, cx, cy, d * 0.56, if t.dark { t.accent } else { hex(0xD97757) }); } else { self.ui.c.icon(ic::WARNING, cx, cy, 13., t.warn); }
                    if !long { continue; }
                    let x = cx + d / 2. + 7.;
                    self.ui.text(&ac.name, r(x, cy - 17., AI_TEXT, 18.), Font::Strong, 12.5, t.ink);
                    let sub = top.map_or("à relier".into(), |l| { let s = l.reset; format!("{:.0} %{}", used * 100., if l.idle || s <= 0 { String::new() } else if s < 3600 { format!(" · {} min", s / 60 + 1) } else if s < 86400 { format!(" · {}h{:02}", s / 3600, s / 60 % 60) } else { format!(" · {} j", s / 86400) }) });
                    self.ui.text(&sub, r(x, cy + 0.5, AI_TEXT, 16.), Font::Text, 11.5, if used > 0.9 { t.danger } else { t.muted });
                }
            }
            "monitor" => {
                let l = self.gauges();
                let tip = l.iter().map(|g| match g.free { Some(f) => format!("{} : {} libres", g.name, size(f)), None => format!("{} : {:.0} %", g.name, g.v * 100.) }).collect::<Vec<_>>().join(" · ");
                self.base(id, b, Act::Open(Panel::Monitor), if l.is_empty() { "Ressources" } else { &tip }, true);
                let d = self.it - 14.;
                if l.is_empty() { self.ui.c.icon(ic::GAUGE, b.cx(), b.cy(), 20., t.muted); return; }
                let mut x = b.x + 8.;
                for g in &l {
                    let (cx, cy) = (x + d / 2., b.cy());
                    let hot = g.v > if g.free.is_some() { 0.93 } else { 0.9 };
                    self.ui.c.ring(cx, cy, d / 2. - 1.5, 3., g.v, t.sunk, if hot { t.danger } else { t.accent });
                    match g.icon { Some(i) => self.ui.c.icon(i, cx, cy, d * 0.5, t.muted), None => self.ui.c.text(&g.id[..1], r(cx - d / 2., cy - d / 2., d, d), Font::Strong, 12., t.muted, Al::M) }
                    x += d;
                    if self.wide_gauges(self.tight) {
                        let s = match g.free { Some(f) => size(f).replace(",0 ", " "), None => format!("{:.0} %", g.v * 100.) };
                        self.ui.c.text(&s, r(x + 5., b.y, g.text, b.h), Font::Strong, 12.5, if hot { t.danger } else { t.ink }, Al::L);
                        x += g.text + 5.;
                    }
                    x += 6.;
                }
            }
            "clip" => { let p = self.base(id, b, Act::Open(Panel::Clip), "Presse-papiers", false); self.ui.c.icon(ic::CLIPBOARD_TEXT, b.cx(), b.cy(), 21. * p, t.ink); }
            "tidy" => { let p = self.base(id, b, Act::Open(Panel::Tidy), "Ménage ; clic droit : ranger ou nettoyer tout de suite", false); self.ui.c.icon(ic::BROOM, b.cx(), b.cy(), 21. * p, t.ink); }
            // là seulement quand un fichier y est posé
            "shelf" => {
                let n = a.cfg.shelf.len();
                let new = a.arrived();
                let tip = match new { Some(f) => format!("Téléchargé : {}", f.rsplit('\\').next().unwrap_or(f)), None => format!("Étagère : {n} fichier{}", if n > 1 { "s" } else { "" }) };
                let p = self.base(id, b, Act::Open(Panel::Shelf), &tip, false);
                self.ui.c.icon(if new.is_some() { ic::DOWNLOAD_SIMPLE } else { ic::PAPERCLIP }, b.cx(), b.cy(), 21. * p, if new.is_some() { t.accent_ink } else { t.ink });
                if n > 0 {
                    self.ui.c.circle(b.cx() + 10., b.cy() - 9., 7.5, t.accent);
                    self.ui.c.text(&n.to_string(), r(b.cx() + 2., b.cy() - 17., 16., 16.), Font::Strong, 10., t.on_accent, Al::M);
                }
            }
            "notes" => {
                // coloriée quand quelque chose y est écrit
                let s = a.postit.text.trim();
                let p = self.base(id, b, Act::Open(Panel::Postit), if s.is_empty() { "Pense-bête" } else { s.lines().next().unwrap_or("") }, false);
                if s.is_empty() { self.ui.c.icon(ic::NOTE, b.cx(), b.cy(), 22. * p, t.ink); } else { self.ui.c.tinted(ic::NOTE, b.cx(), b.cy(), 22. * p, &[hex(0xF7D348)], if t.dark { hex(0x2B1B14) } else { t.ink }); }
            }
            "time" => {
                let n = crate::core::usage::dur(a.usage.total(crate::core::usage::today(a.now.day, a.now.min, a.cfg.day_end)));
                self.base(id, b, Act::Open(Panel::Time), &format!("Temps d'écran : {n}"), true);
                if self.tight > 1 { self.ui.c.icon(ic::HOURGLASS, b.cx(), b.cy(), 20., t.muted); return; }
                self.ui.c.icon(ic::HOURGLASS, b.x + 17., b.cy(), 18., t.muted);
                self.ui.c.text(&n.replace(" min", "'").replace(" h ", "h"), r(b.x + 26., b.y, b.w - 34., b.h), Font::Strong, 13., t.ink, Al::R);
            }
            "deck" => {
                let (it, w) = (self.it, self.it - 4.);
                let n = if b.w > it + 1. { self.decks.len() } else { 0 };
                for (i, d) in self.decks.clone().into_iter().take(n).enumerate() {
                    let k = r(b.x + i as f32 * w, b.y, w, it);
                    let p = self.base(&d.id, k, Act::Deck(d.id.clone()), if d.label.is_empty() { "Sans nom" } else { &d.label }, a.cfg.live.as_ref().is_some_and(|l| l.id == d.id));
                    let col = parse(&d.color).unwrap_or(t.accent);
                    let q = r(k.cx() - it * 0.32, k.cy() - it * 0.32, it * 0.64, it * 0.64).zoom(p);
                    self.ui.c.rect(q, R_CTL, col);
                    self.ui.c.glyph(crate::panels::more::deck_icon(&d.icon), q.cx(), q.cy(), q.h * 0.58, crate::panels::more::on(col), Font::Fill);
                }
                let k = r(b.right() - it, b.y, it, it);
                let p = self.base(id, k, Act::Open(Panel::Deck), "Raccourcis", false);
                self.ui.c.icon(ic::LIGHTNING, k.cx(), k.cy(), 21. * p, t.ink);
            }
            "discord" => {
                let v = &a.voice;
                let on = v.channel.is_some();
                let muted = v.mute || v.deaf;
                let (n, alone) = (a.unread().filter(|_| !a.cfg.calm()), !a.cfg.solo.is_empty());
                let mut tip = match &v.channel { Some((c, g)) => format!("{c}{}{g}", if g.is_empty() { "" } else { " · " }), None => "Discord".into() };
                if let Some(n) = n { tip += &format!(" · {}", crate::core::badge::text(n)); }
                if let Some(m) = v.inbox.last() { tip += &format!(" · {} : {}", m.who, m.text.lines().next().unwrap_or("").chars().take(60).collect::<String>()); }
                if alone { tip += " · les autres apps sont coupées"; }
                let (there, seen) = (a.waiting(), a.cfg.room.as_ref().map_or("", |r| &r.name));
                if !there.is_empty() { tip = format!("{} : {}", seen, crate::sys::discord::names(there)); }
                let p = self.base(id, b, Act::Open(Panel::Discord), &tip, on || !there.is_empty());
                let icon = self.tight > 1 || !on && there.is_empty();
                let voice = (on && icon).then_some(if v.deaf { Some(ic::SPEAKER_SLASH) } else if v.mute { Some(ic::MICROPHONE_SLASH) } else { None });
// son volume, le temps d'un réglage à la molette
                if a.clock < a.dc_vol.1 {
                    let (cx, d) = (b.x + self.it / 2., self.it - 12.);
                    self.ui.c.ring(cx, b.cy(), d / 2. - 1.5, 3., a.dc_vol.0, t.line, t.accent);
                    self.ui.c.text(&format!("{:.0}", a.dc_vol.0 * 100.), r(cx - d / 2., b.cy() - d / 2., d, d), Font::Strong, 11., t.ink, Al::M);
                } else { crate::panels::discord::logo(self.ui.c, &t, &a.cfg.discord, (b.x + self.it / 2., b.cy()), 23. * p, if on || alone { t.accent_ink } else { t.ink }, if on { Font::Fill } else { Font::Icon }, if on { t.surface } else { t.bg }, n, voice); }
                if icon { return; }
                if !there.is_empty() {
                    let x = b.x + self.it - 3.;
                    let w = b.right() - 36. - x;
                    self.ui.text(&if a.discreet() { format!("{} en vocal", there.len()) } else { crate::sys::discord::names(there) }, r(x, b.cy() - 17., w, 18.), Font::Strong, 12.5, t.ink);
                    self.ui.text(if a.discreet() { "" } else { seen }, r(x, b.cy() + 0.5, w, 16.), Font::Text, 11.5, t.muted);
                    if let Some(k) = &a.cfg.room { self.ui.icon_btn_c(r(b.right() - 34., b.cy() - 14., 28., 28.), ic::HEADPHONES, "Rejoindre le salon", t.accent_ink, Font::Icon, Act::Voice(Voice::Join(k.id.clone()))); }
                }
                if let Some((c, _)) = &v.channel {
                    let x = b.x + self.it - 3.;
                    let n = v.members.len();
                    self.ui.text(if a.discreet() { "En vocal" } else { c }, r(x, b.cy() - 17., b.right() - 36. - x, 18.), Font::Strong, 12.5, t.ink);
                    self.ui.text(&if n < 2 { "Tout seul".into() } else { format!("{n} personnes") }, r(x, b.cy() + 0.5, b.right() - 36. - x, 16.), Font::Text, 11.5, t.muted);
                    self.ui.icon_btn_c(r(b.right() - 34., b.cy() - 14., 28., 28.), if muted { ic::MICROPHONE_SLASH } else { ic::MICROPHONE }, if muted { "Rouvrir ton micro dans Discord" } else { "Couper ton micro dans Discord" }, if muted { t.warn } else { t.ink }, Font::Icon, Act::Voice(Voice::Mute(!muted)));
                }
            }
            "lueur" => {
                let l = &a.lueur;
                let on = l.lit();
                let tip = if !l.up { "Lueur : pas lancé".into() } else if on { format!("Lueur : {:.0} %", l.bright * 100.) } else { "Lueur : éteint".into() };
                let p = self.base(id, b, Act::Open(Panel::Lueur), &tip, false);
                if !on { self.ui.c.icon(ic::LIGHTBULB, b.cx(), b.cy(), 22. * p, t.muted); return; }
                // l'ampoule prend les couleurs des LED, et son halo leur luminosité
                let mut cs: Vec<C> = crate::panels::pick(&l.leds, 5).into_iter().map(hex).collect();
                if cs.is_empty() { cs.push(parse(&format!("#{}", l.color)).unwrap_or(t.accent)); }
                self.ui.c.glow(b, R_CARD, (b.cx(), b.cy() - 2.), self.it * 0.62, cs[cs.len() / 2].a(0.25 + 0.45 * l.bright));
                self.ui.c.tinted(ic::LIGHTBULB, b.cx(), b.cy(), 22. * p, &cs, t.ink);
            }
            "foot" => {
                let Some((f, m)) = a.foot.iter().find_map(|f| Some((f, f.main(a.unix)?))).filter(|_| self.tight < 2) else { self.base(id, b, Act::Open(Panel::Foot), "Foot", false); self.ui.c.icon(ic::SOCCER_BALL, b.cx(), b.cy(), 21., t.ink); return };
                let live = m.state == crate::core::foot::State::Live;
                let (x, y) = if m.home { (&f.team.name, &m.opp) } else { (&m.opp, &f.team.name) };
                self.base(id, b, Act::Open(Panel::Foot), &format!("{x} – {y} · {}", m.comp), true);
                let k = r(b.x + 7., b.cy() - 13., 26., 26.);
                match a.crests.get(&f.team.id) { Some(i) => self.ui.c.image(i, k, 0., 1.), None => self.ui.c.icon(ic::SOCCER_BALL, k.cx(), k.cy(), 21., t.accent_ink) }
                let tx = k.right() + 8.;
                let w = b.right() - 8. - tx;
                let top = match m.score.filter(|_| !a.secret(m)) { Some((x, y)) => if m.home { format!("{x} – {y}") } else { format!("{y} – {x}") }, None => m.opp_abbr.clone() };
                self.ui.c.text(&top, r(tx, b.cy() - 17., w, 18.), Font::Strong, 13., t.ink, Al::L);
                self.ui.c.text(&crate::panels::when(a, m), r(tx, b.cy() + 0.5, w, 16.), if live { Font::Strong } else { Font::Text }, 11., if live { t.accent_ink } else { t.muted }, Al::L);
            }
            "transit" => {
                let x = a.next_pass().filter(|_| !a.discreet());
                let hm = crate::control::hm;
                let tip = x.map_or("Transports".into(), |(l, p)| format!("{} · {} à {}{}", l.place, p.to, hm(p.at), if p.track.is_empty() { String::new() } else { format!(", voie {}", p.track) }));
                let p = self.base(id, b, Act::Open(Panel::Transit), &tip, x.is_some() && self.tight < 2);
                let Some((l, x)) = x else { self.ui.c.icon(ic::TRAIN, b.cx(), b.cy(), 21. * p, t.ink); return };
                let wait = crate::core::transit::wait(x.at, a.unix, hm);
                if self.tight > 1 {
                    crate::panels::plate(self.ui, l, r(b.cx() - 13., b.y + 5., 26., 16.));
                    self.ui.c.text(&match (x.at - a.unix) / 60 { m @ 0..60 => format!("{m}'"), _ => wait }, r(b.x, b.bottom() - 19., b.w, 15.), Font::Strong, 11., t.ink, Al::M);
                    return;
                }
                crate::panels::plate(self.ui, l, r(b.x + 7., b.cy() - 12., 30., 24.));
                let tx = b.x + 45.;
                let w = b.right() - 8. - tx;
                self.ui.text(&wait, r(tx, b.cy() - 17., w, 18.), Font::Strong, 13., t.ink);
                // à quelle heure partir compte plus que la destination, qu'on connaît
                let go = (x.at - a.unix) / 60 - l.walk as i64;
                self.ui.text(&if l.walk == 0 { x.to.clone() } else if go < 1 { "pars maintenant".into() } else { format!("pars dans {go} min") }, r(tx, b.cy() + 0.5, w, 16.), if l.walk > 0 && go < 3 { Font::Strong } else { Font::Text }, 11., if l.walk > 0 && go < 3 { t.accent_ink } else { t.muted });
            }
            "twitch" => {
                // seules les chaînes choisies se montrent ; la première de la liste d'abord
                let l = a.my_live();
                let tip = match l.len() { 0 => "Twitch".into(), 1 => format!("{} est en direct", l[0].name), n => format!("Twitch : {n} de tes chaînes en direct") };
                let Some(x) = l.first().filter(|_| self.tight < 2) else {
                    let p = self.base(id, b, Act::Open(Panel::Twitch), &tip, false);
                    self.ui.c.icon(ic::TWITCH_LOGO, b.cx(), b.cy(), 21. * p, if l.is_empty() { t.muted } else { t.ink });
                    if !l.is_empty() { let k = r(b.cx() + 2., b.cy() - 16., 16., 16.); self.ui.c.circle(k.cx(), k.cy(), 8., t.accent); self.ui.c.text(&l.len().min(99).to_string(), k, Font::Strong, 9.5, t.on_accent, Al::M); }
                    return;
                };
                self.base(id, b, Act::Open(Panel::Twitch), &tip, true);
                let k = r(b.x + 7., b.cy() - 13., 26., 26.);
                crate::panels::face(self.ui, a, x, k);
                let tx = k.right() + 8.;
                let w = b.right() - 8. - tx;
                self.ui.text(&x.name, r(tx, b.cy() - 17., w, 18.), Font::Strong, 13., t.ink);
                let sub = if l.len() > 1 { format!("et {} en direct", l.len() - 1) } else if x.game.is_empty() { "en direct".into() } else { x.game.clone() };
                self.ui.text(&sub, r(tx, b.cy() + 0.5, w, 16.), Font::Text, 11., t.muted);
            }
            // un clic sauve le clip ; rien ne tourne : il explique
            "obs" => {
                let o = &a.obs;
                let live = o.live && !o.keys.is_empty();
                let tip = if a.obs_busy { "Clip en cours…".into() } else if live { format!("Sauver les {} dernières secondes", o.secs) } else if o.live { "Clips : il manque un raccourci dans OBS".into() } else if o.stuck() { "OBS est bloqué, tes clips ne tournent pas".into() } else if o.read { "Tes clips ne tournent pas".into() } else { "Clips OBS".to_string() };
                let p = self.base(id, b, if live { Act::ObsSave } else { Act::Open(Panel::Obs) }, &tip, false);
                self.ui.c.icon(ic::FILM_STRIP, b.cx(), b.cy(), 21. * p, if o.live { t.ink } else { t.muted });
                if o.read { self.ui.c.circle(b.cx() + 10., b.cy() - 9., 6., t.bg); self.ui.c.circle(b.cx() + 10., b.cy() - 9., 4., if o.live { t.danger } else { t.muted.a(0.6) }); }
            }
            // là seulement pendant la soirée
            "evening" => { let p = self.base(id, b, Act::Open(Panel::Evening), "Mode soirée en cours", false); self.ui.c.icon(ic::MOON_STARS, b.cx(), b.cy(), 21. * p, t.accent_ink); }
            "series" => {
                let l = a.serie_now();
                let when = |e: &crate::core::series::Ep| if e.at <= a.unix { "sorti".to_string() } else { crate::core::series::until(e.at - a.unix) };
                let tip = l.first().map_or("Séries et animes".into(), |(s, e)| format!("{} : {} {}", s.name, e.label(), when(e)));
                let Some((s, e)) = l.first().filter(|_| self.tight < 2) else {
                    let p = self.base(id, b, Act::Open(Panel::Series), &tip, false);
                    self.ui.c.icon(ic::TELEVISION, b.cx(), b.cy(), 21. * p, t.ink);
                    if !l.is_empty() { let k = r(b.cx() + 2., b.cy() - 16., 16., 16.); self.ui.c.circle(k.cx(), k.cy(), 8., t.accent); self.ui.c.text(&l.len().min(99).to_string(), k, Font::Strong, 9.5, t.on_accent, Al::M); }
                    return;
                };
                self.base(id, b, Act::Open(Panel::Series), &tip, true);
                let k = r(b.x + 8., b.cy() - 14., 20., 28.);
                crate::panels::poster(self.ui, a, s, k);
                let tx = k.right() + 9.;
                let w = b.right() - 8. - tx;
                self.ui.text(&s.name, r(tx, b.cy() - 17., w, 18.), Font::Strong, 13., t.ink);
                self.ui.text(&if l.len() > 1 { format!("{} · {} de plus", e.label(), l.len() - 1) } else { format!("{} {}", e.label(), when(e)) }, r(tx, b.cy() + 0.5, w, 16.), Font::Text, 11., t.muted);
            }
            "system" => {
                self.base(id, b, Act::Open(Panel::System), &format!("Réglages rapides · {}", net_name(a)), a.battery.is_some());
                let mut x = b.x + self.it / 2.;
                self.ui.c.icon(ic::SLIDERS_HORIZONTAL, x, b.cy(), 21., t.ink);
                // plus d'Internet : ça doit se voir sans ouvrir
                if !a.net.on || a.cut_off() { self.ui.c.circle(x + 10., b.cy() - 9., 8.8, if a.battery.is_some() { t.surface } else { t.bg }); self.ui.c.icon(ic::WIFI_SLASH, x + 10., b.cy() - 9., 13., t.warn); }
                if let Some((p, ch)) = a.battery {
                    x += 26.;
                    self.ui.c.icon(bat_icon(p, ch), x, b.cy(), 20., if ch { t.mint } else if p <= 15 { t.danger } else { t.ink });
                    self.ui.c.text(&p.to_string(), r(x + 13., b.y, 26., b.h), Font::Strong, 12., t.ink, Al::L);
                }
            }
            "clock" => {
                let n = a.now;
                let wx = a.weather.as_ref();
                let tip = format!("{}{}", cap(&n.day.long()), wx.map(|w| format!(" · {:.0}°, {}", w.temp, wx_label(w.code).to_lowercase())).unwrap_or_default());
                self.base(id, b, Act::Open(Panel::Agenda), &tip, true);
                let mut x = b.x + 12.;
                if let Some((s, n)) = a.countdown().filter(|_| self.tight < 2) {
                    self.ui.c.text(&if n == 0 { "Jour J".into() } else { format!("J-{n}") }, r(x - 2., b.cy() - 18., COUNT - 10., 20.), Font::Strong, 13.5, t.accent_ink, Al::M);
                    // en direct, le nom de l'événement ne regarde personne
                    self.ui.c.text(if a.discreet() { "à venir" } else { s }, r(x - 2., b.cy() + 1., COUNT - 10., 16.), Font::Text, 11., t.muted, Al::M);
                    x += COUNT;
                }
                if let Some(w) = wx {
                    self.ui.c.tinted(wx_icon(w.code, w.day), x + 8., b.cy() - 7., 19., &wx_tint(w.code, w.day), t.ink.a(0.8));
                    self.ui.c.text(&format!("{:.0}°", w.temp), r(x - 8., b.cy() + 2., 34., 15.), Font::Strong, 11.5, t.muted, Al::M);
                    x += 34.;
                }
                let w = b.right() - 12. - x;
                let sw = if a.cfg.seconds { 20. } else { 0. };
                if a.cfg.seconds { self.ui.c.text(&format!("{:02}", n.sec), r(x + w - 18., b.cy() - 16.5, 18., 18.), Font::Strong, 11.5, t.muted, Al::R); }
                self.ui.c.text(&n.hm(), r(x, b.cy() - 18., w - sw, 20.), Font::Strong, 15., t.ink, Al::R);
                let m = MONTHS[n.day.m.max(1) as usize - 1];
                let m: String = if m.chars().count() > 4 { m.chars().take(if n.day.m == 7 { 4 } else { 3 }).collect() } else { m.into() };
                self.ui.c.text(&format!("{} {} {}", &DAYS[n.day.weekday()][..3], n.day.d, m), r(x - 10., b.cy() + 1., w + 10., 16.), Font::Text, 11.5, t.muted, Al::R);
            }
            "desktop" => {
                let hot = self.ui.hot(b.pad(-2., -PAD));
                let h = self.ui.ease(key(id, 0), if hot { 1. } else { 0. });
                self.ui.c.rect(r(b.cx() - 1.5 - h, b.y + 10., 3. + 2. * h, b.h - 20.), 3., t.line.mix(t.accent, h));
                self.ui.hit_tip(b.pad(-2., -PAD), Act::Desktop, "Afficher le bureau");
            }
            _ => {}
        }
    }
    fn ai_tip(&self) -> String {
        if self.a.accounts.is_empty() { return "Limites d'IA".into(); }
        self.a.accounts.iter().map(|x| if x.error.is_empty() { format!("{} : {}", x.name, x.limits.iter().take(2).map(|l| format!("{} {:.0} %{}", l.label.to_lowercase(), l.used * 100., l.pace().map_or(String::new(), |p| format!(" ({:+})", p.1).replace('-', "\u{2212}")))).collect::<Vec<_>>().join(", ")) } else { format!("{} : {}", x.name, x.error) }).collect::<Vec<_>>().join(" · ")
    }

    /// Session et semaine en barres. Le trait marque une consommation régulière, le nombre l'écart en points.
    fn ai_rows(&mut self, b: R, l: &[Account]) {
        let t = self.ui.t;
        let head = AI_HEAD[(l.len() > 1) as usize];
        for (i, ac) in l.iter().enumerate() {
            let (x, cy) = (b.x + 8. + i as f32 * (head + AI_ROWS + 12.), b.cy());
            let col = if t.dark { t.accent } else { hex(0xD97757) };
            if l.len() > 1 {
                self.ui.c.icon(ic::CLAUDE_LOGO, x + 22., cy - 7., 17., col);
                self.ui.c.text(&ac.name, r(x, cy + 3., 44., 15.), Font::Strong, 10.5, t.ink, Al::M);
            } else { self.ui.c.icon(ic::CLAUDE_LOGO, x + 11., cy, 22., col); }
            let x = x + head;
            if !ac.error.is_empty() { self.ui.text(&ac.error, r(x, b.y, AI_ROWS, b.h), Font::Text, 12., t.warn); continue; }
            for (j, m) in ac.limits.iter().take(2).enumerate() {
                let y = cy + if j == 0 { -9. } else { 9. };
                self.ui.text(&m.label, r(x, y - 8., 52., 16.), Font::Text, 11.5, t.muted);
                let k = r(x + 54., y - 2.5, 48., 5.);
                let v = self.ui.spring(key("aib", i * 2 + j), m.used, 12., 0.);
                self.ui.bar(k, v, if m.used > 0.9 { t.danger } else if m.used > 0.75 { t.warn } else { t.accent });
                self.ui.c.text(&format!("{:.0} %", m.used * 100.), r(x + 102., y - 8., 34., 16.), Font::Strong, 11.5, if m.used > 0.9 { t.danger } else { t.ink }, Al::R);
                let Some((at, d)) = m.pace() else { continue };
                self.ui.c.rect(r(k.x + (k.w - 2.) * at, k.y - 2.5, 2., 10.), 1., t.ink.a(0.6));
                let (s, c) = if d >= 5 { (format!("+{d}"), t.danger) } else if d <= -5 { (format!("\u{2212}{}", -d), t.mint) } else { ("=".into(), t.muted) };
                self.ui.c.text(&s, r(x + 140., y - 8., 26., 16.), Font::Strong, 11., c, Al::L);
            }
        }
    }

    fn apps(&mut self, b: R) {
        let (t, a, it) = (self.ui.t, self.a, self.it);
        let n = a.slots.len();
        let cw = self.cell - 2.;
        let cell = |i: usize| r(b.x + i as f32 * (cw + 2.), b.y, cw, it);
        let near = self.ui.mouse.filter(|m| b.pad(-4., -PAD).has(*m)).map(|m| m.0);
        let dir = if self.top { 1. } else { -1. };
        for i in 0..n {
            let c = cell(i);
            let slot = &a.slots[i];
            let (id, name, act) = match slot {
                Slot::App { key, name, .. } => (key.clone(), name.clone(), Act::App(key.clone())),
                Slot::Folder(f) => (f.id.clone(), f.name.clone(), Act::Open(Panel::Folder(f.id.clone()))),
            };
            let k = key(&id, 5);
            // glissée : l'icône suit la souris, au-dessus de sa place
            let pull = a.drag.as_ref().filter(|d| d.0 == id).map(|d| d.1 - c.cx());
            self.base(&id, c, act, &name, false);
            // loupe : la taille suit la distance à la souris
            let want = match (near, self.ui.fx) {
                (Some(x), Fx::Full) => { let d = (1. - (x - c.cx()).abs() / (it * 2.2)).max(0.); 1. + 0.24 * d * d * (3. - 2. * d) }
                _ => 1.,
            };
            let z = self.ui.spring(k, want, 30., 0.15) * self.ui.press(k ^ 3, c);
            let mut dy = dir * (z - 1.) * it * 0.34;
            if let Some((at, _)) = a.hop.get(&id) { // saut jusqu'à la fenêtre
                if self.ui.fx == Fx::Full { let p = ((a.clock - at) / 0.62).fract(); dy += dir * 4. * p * (1. - p) * 17.; self.ui.busy = true; }
            }
            let dx = pull.unwrap_or(0.);
            if pull.is_some() { dy += dir * 8.; }
            if let Some((_, since)) = a.drag_on.as_ref().filter(|d| d.0 == id) {
                // assez longtemps au-dessus : lâcher fait un dossier
                let ready = a.clock - since >= DWELL;
                let v = self.ui.spring(k ^ 11, if ready { 1. } else { 0. }, 26., 0.2);
                self.ui.c.rect(c, R_CARD, t.accent.a(0.32 * v.clamp(0., 1.)));
                if !ready { self.ui.busy = true; }
            }
            if a.flash.contains(&id) { self.ui.c.rect(c, R_CARD, t.warn.a(0.28)); }
            let s = (it * 0.72).min(cw - 2.);
            let box_ = r(c.cx() - s / 2., c.cy() - s / 2. - 2., s, s);
            match slot {
                Slot::App { path, name, .. } => {
                    let im = a.icon(path);
                    self.ui.c.with(z, (box_.cx(), box_.cy()), (dx, dy), |cv| app_icon(cv, &t, im.as_deref(), name, box_));
                }
                Slot::Folder(f) => {
                    let col = parse(&f.color).unwrap_or(t.muted);
                    let mut kids = vec![];
                    flat(&f.apps, &mut kids);
                    let ims: Vec<_> = kids.iter().take(4).map(|k| (a.icon(&k.path), k.name.clone())).collect();
                    self.ui.c.with(z, (box_.cx(), box_.cy()), (dx, dy), |cv| folder_icon(cv, &t, col, &ims, box_));
                }
            }
            // pastille de l'app (messages non lus)
            let wk = match slot { Slot::App { key, .. } => vec![key.clone()], Slot::Folder(f) => App::keys_in(f) };
            if let Some(im) = a.wins.iter().filter(|w| wk.contains(&w.key)).find_map(|w| a.badges.get(&w.hwnd)) { self.ui.c.image(im, r(box_.right() - 11., box_.y - 4. + dy, 16., 16.), 0., 1.); }
            // fenêtres ouvertes : un trait si l'app est devant, sinon un point par fenêtre (3 au plus)
            let (cnt, front) = match slot {
                Slot::App { key, .. } => { let w = a.wins_of(key); (w.len(), w.iter().any(|w| w.hwnd == a.active)) }
                Slot::Folder(f) => { let ks = App::keys_in(f); (a.wins.iter().filter(|w| ks.contains(&w.key)).count(), a.wins.iter().any(|w| w.hwnd == a.active && ks.contains(&w.key))) }
            };
            let y = if self.top { c.y + 2.5 } else { c.bottom() - 2.5 };
            let on = self.ui.spring(k ^ 7, if front { 1. } else { 0. }, 26., 0.2);
            marks(self.ui.c, &t, c.cx(), y, cnt, on);
        }
    }

    /// Tuile longue : image ou icône, deux lignes, et ses boutons.
    fn strip(&mut self, id: &str, b: R, s: Strip) {
        let (t, a) = (self.ui.t, self.a);
        let tip = if s.tip.is_empty() { [s.title.as_str(), s.sub.as_str()].iter().filter(|s| !s.is_empty()).copied().collect::<Vec<_>>().join(" · ") } else { s.tip };
        self.base(id, b, s.act, &tip, true);
        let tint = s.tint.unwrap_or(t.accent);
        // animer une valeur qui change chaque seconde ferait redessiner la barre sans arrêt
        if s.fill > 0.003 { self.ui.c.clip(r(b.x, b.y, b.w * s.fill, b.h), |cv| cv.rect(b, R_CARD, tint.a(if t.dark { 0.26 } else { 0.28 }))); }
        let k = key("strip", key(&s.title, id.len()) as usize);
        self.ui.seed(k, 1.);
        let slide = self.ui.spring(k, 0., 20., 0.15);
        let al = (1. - slide).clamp(0., 1.);
        let d = self.it - 10.;
        let art = r(b.x + 5., b.y + 5., d, d);
        let img = a.art.clone().filter(|_| id == "media" && s.icon == ic::MUSIC_NOTE);
        let btns = if self.tight > 2 { vec![] } else if self.tight > 0 { s.btns.into_iter().take(1).collect() } else { s.btns };
        let bw = btns.len() as f32 * 27. + 7.;
        self.ui.c.with(1., (0., 0.), (0., 9. * slide), |cv| {
            match &img {
                Some(i) => cv.image(i, art, R_CARD - 5., al),
                None => { cv.rect(art, R_CARD - 5., if s.warn { t.warn.a(0.16 * al) } else { t.accent_soft.a(al) }); cv.icon(s.icon, art.cx(), art.cy(), d * 0.58, if s.warn { t.warn.a(al) } else { t.accent_ink.a(al) }); }
            }
            let x = art.right() + 9.;
            let w = b.right() - bw - 2. - x;
            if w < 20. { return; }
            cv.text(&s.title, r(x, b.cy() - 17., w, 18.), Font::Strong, 12.5, t.ink.a(al), Al::L);
            cv.text(&s.sub, r(x, b.cy() + 0.5, w, 16.), Font::Text, 11.5, t.muted.a(al), Al::L);
        });
        let n = btns.len() as f32;
        for (i, (icon, ac, tip)) in btns.into_iter().enumerate() { self.ui.icon_btn_c(r(b.right() - 6. - 27. * (n - i as f32) + 1., b.cy() - 13., 26., 26.), icon, tip, t.ink, Font::Fill, ac); }
    }
    fn banner(&mut self, id: &str, k: Banner, b: R) {
        let a = self.a;
        let mut s = match k {
            Banner::Ring => Strip { icon: ic::BELL, title: a.ring.clone().unwrap_or_default(), sub: if a.sure { "Tu es bien levé ?" } else { "Ça sonne" }.into(), warn: true, act: Act::Open(Panel::Timer), btns: vec![(ic::STOP, Act::RingStop, if a.sure { "Je suis levé" } else { "Arrêter" })], ..Default::default() },
            Banner::Undo => Strip { icon: ic::TRASH, title: a.undo.as_ref().map_or("", |u| u.what).into(), sub: "Clique pour annuler".into(), act: Act::Restore, btns: vec![(ic::ARROW_U_UP_LEFT, Act::Restore, "Annuler")], ..Default::default() },
            Banner::Missed => Strip { icon: ic::BELL, title: "Manqué pendant la veille".into(), sub: a.missed.clone().unwrap_or_default(), act: Act::MissedOff, ..Default::default() },
            Banner::Notice => { let (title, sub, _) = a.notice.clone().unwrap_or_default(); let (icon, act) = a.notice_to.as_ref().filter(|x| x.0 == title).map_or((ic::SPARKLE, Act::NoticeOff), |x| (x.1, Act::NoticeGo)); Strip { icon, title, sub, act, ..Default::default() } }
            Banner::Glow => Strip { icon: ic::LIGHTBULB, title: format!("Tes LED {}", a.glow.map_or("", |g| g.0)), sub: "Choisis leur couleur ici".into(), act: Act::Open(Panel::Lueur), btns: vec![(ic::X, Act::GlowNo, "Non merci")], ..Default::default() },
            Banner::Next => { let (n, m) = a.soon().unwrap_or_default(); Strip { icon: ic::CALENDAR_CHECK, title: n.into(), sub: if m <= 0 { "C'est maintenant".into() } else { format!("Dans {m} min") }, act: Act::Open(Panel::Agenda), ..Default::default() } }
        };
        // en direct, le vrai texte n'est que dans la bulle au survol, que les spectateurs ne voient pas
        if a.discreet() {
            s.tip = format!("{} · {}", s.title, s.sub);
            match k { Banner::Ring => s.title = "Réveil".into(), Banner::Notice | Banner::Missed => (s.title, s.sub) = ("Notification".into(), "Survole pour lire".into()), Banner::Next => s.title = "Rendez-vous".into(), _ => {} }
        }
        self.strip(id, b, s);
    }
    fn media(&mut self, b: R) {
        let a = self.a;
        let Some(m) = a.media.as_ref().filter(|_| self.tight < 3) else {
            let p = self.base("media", b, Act::Open(Panel::Media), a.media.as_ref().map_or("Musique", |m| &m.title), false);
            match &a.art { Some(i) if a.media.is_some() => self.ui.c.image(i, b.pad(6., 6.), R_CTL - 2., 1.), _ => self.ui.c.icon(ic::MUSIC_NOTES, b.cx(), b.cy(), 21. * p, self.ui.t.ink) }
            return;
        };
        let mut btns = vec![(if m.playing { ic::PAUSE } else { ic::PLAY }, Act::Media(0), if m.playing { "Pause" } else { "Lecture" })];
        if m.next { btns.push((ic::SKIP_FORWARD, Act::Media(1), "Suivant")); }
        self.strip("media", b, Strip { icon: ic::MUSIC_NOTE, title: m.title.clone(), sub: if a.media_cut { "Son coupé".into() } else if a.clock < a.media_vol.1 { format!("Son {:.0} %", a.media_vol.0 * 100.) } else if m.artist.is_empty() { m.app.clone() } else { m.artist.clone() }, fill: if m.dur > 1. { m.pos / m.dur } else { 0. }, tint: a.tint, act: Act::Open(Panel::Media), btns, ..Default::default() });
    }
    /// Au repos : une icône, ou l'heure du prochain réveil. En marche : le temps, et l'anneau qui se vide.
    fn timer(&mut self, b: R) {
        let (t, a) = (self.ui.t, self.a);
        let tm = &a.timer;
        let big = self.clock && self.tight < 3;
        if !tm.set() && big {
            let p = self.base("timer", b, Act::Open(Panel::Timer), "Minuteur, chronomètre, réveil", true);
            self.ui.c.icon(ic::TIMER, b.x + self.it / 2., b.cy(), 22. * p, t.accent_ink);
            let (y, h) = (b.cy() - 15., 30.);
            self.ui.button(r(b.x + self.it - 2., y, 88., h), "Focus", Some(ic::PLAY), Kind::Main, Act::Focus25);
            self.ui.button(r(b.x + self.it + 90., y, 76., h), &format!("{} min", a.cfg.minutes), None, Kind::Soft, Act::Timer(a.cfg.minutes));
            return;
        }
        if !tm.set() {
            let wake = a.wake().map(|w| format!("{}:{:02}", w.min / 60, w.min % 60));
            let p = self.base("timer", b, Act::Open(Panel::Timer), &wake.as_ref().map_or("Minuteur, chronomètre, réveil".into(), |w| format!("Réveil à {w}")), wake.is_some() && self.tight < 2);
            self.ui.c.icon(if wake.is_some() { ic::ALARM } else { ic::TIMER }, b.x + self.it / 2., b.cy(), 21. * p, t.ink);
            if let Some(w) = wake.filter(|_| self.tight < 2) { self.ui.c.text(&w, r(b.x + self.it - 6., b.y, b.w - self.it - 4., b.h), Font::Strong, 13., t.ink, Al::R); }
            return;
        }
        let rest = tm.focus > 0 && tm.focus % 2 == 0;
        let name = if rest { "Pause" } else if tm.focus > 0 { "Focus" } else if tm.up { "Chronomètre" } else { "Minuteur" };
        self.base("timer", b, Act::Open(Panel::Timer), &format!("{name} : {}", clock(tm.shown())), true);
        if big && !tm.up {
            // toute la tuile se vide avec le temps
            let k = b.pad(3., 3.);
            let v = (tm.left / tm.total.max(1) as f32).clamp(0., 1.);
            self.ui.c.rect(r(k.x, k.y, (k.w * v).max(k.h), k.h), R_CARD - 3., if rest { t.mint } else { t.accent }.a(0.16));
        }
        let d = self.it - 10.;
        let (cx, cy) = (b.x + self.it / 2., b.cy());
        self.ui.c.ring(cx, cy, d / 2. - 1.5, 3., if tm.up { (tm.left / 60.).fract() } else { tm.left / tm.total.max(1) as f32 }, t.sunk, if rest { t.mint } else if !tm.up && tm.left <= 60. { t.warn } else { t.accent });
        self.ui.icon_btn_c(r(cx - 11., cy - 11., 22., 22.), if tm.on { ic::PAUSE } else { ic::PLAY }, if tm.on { "Pause" } else { "Reprendre" }, t.ink, Font::Fill, Act::TimerToggle);
        if big {
            let w = BIG[(tm.shown() >= 3600) as usize];
            self.ui.c.text(&clock(tm.shown()), r(b.x + self.it - 2., b.y, w, b.h), Font::Title, 23., if tm.on { t.ink } else { t.muted }, Al::M);
            let k = |i: f32| r(b.right() - 6. - (2. - i) * 30., cy - 14., 28., 28.);
            if tm.focus > 0 { self.ui.icon_btn(k(0.), ic::SKIP_FORWARD, if rest { "Reprendre le travail" } else { "Passer à la pause" }, Act::FocusSkip); } else if !tm.up { self.ui.icon_btn(k(0.), ic::PLUS, "5 min de plus", Act::TimerAdd(5)); }
            self.ui.icon_btn(k(1.), ic::STOP, "Arrêter", Act::TimerStop);
            return;
        }
        if self.tight < 3 { self.ui.c.text(&clock(tm.shown()), r(b.x + self.it - 6., b.y, b.w - self.it - 4., b.h), Font::Strong, 14., if tm.on { t.ink } else { t.muted }, Al::R); }
    }
    /// L'anneau : ce qui est fait aujourd'hui. Puis la prochaine tâche, à cocher sans rien ouvrir.
    fn todos(&mut self, b: R) {
        let (t, a) = (self.ui.t, self.a);
        let (l, done) = (a.open_todos(), a.done_today().len());
        let late = l.iter().filter(|x| a.late(x)).count();
        let tip = match (l.len(), late) { (0, _) => "Aucune tâche à faire".into(), (n, 0) => format!("{n} tâche{} à faire", if n > 1 { "s" } else { "" }), (n, k) => format!("{n} à faire, {k} en retard") };
        let long = !l.is_empty() && self.tight < 3 && !a.discreet();
        let p = self.base("todos", b, Act::Open(Panel::Todos), &tip, long);
        let (cx, cy, d) = (b.x + self.it / 2., b.cy(), self.it - 14.);
        if l.is_empty() && done == 0 { self.ui.c.icon(ic::CHECK_SQUARE, cx, cy, 21. * p, t.ink); return; }
        let v = self.ui.spring(key("tdring", 0), done as f32 / (done + l.len()) as f32, 14., 0.);
        self.ui.c.ring(cx, cy, d / 2. - 1.5, 3., v, if l.is_empty() || long { t.sunk } else { t.line }, if l.is_empty() { t.mint } else { t.accent });
        let Some(x) = l.first() else { self.ui.c.icon(ic::CHECK, cx, cy, 14., t.mint); return };
        self.ui.c.text(&l.len().to_string(), r(cx - d / 2., cy - d / 2., d, d), Font::Strong, 12., if late > 0 { t.danger } else { t.ink }, Al::M);
        self.ui.prio(cx + d * 0.4, cy - d * 0.38, l.iter().map(|x| x.prio).max().unwrap_or(0), if long { t.surface } else { t.bg });
        if !long { return; }
        let when = x.when(a.now.day);
        let tx = b.x + self.it + if l.iter().any(|x| x.prio > 0) { 4. } else { 0. };
        let end = b.right() - 36.;
        let k = key("tdname", x.id as usize);
        self.ui.seed(k, 1.);
        let slide = self.ui.spring(k, 0., 20., 0.15);
        let al = (1. - slide).clamp(0., 1.);
        self.ui.c.with(1., (0., 0.), (0., 9. * slide), |cv| {
            if when.is_empty() { cv.text(&x.text, r(tx, b.y, end - tx, b.h), Font::Strong, 12.5, t.ink.a(al), Al::L); return; }
            cv.text(&x.text, r(tx, cy - 17., end - tx, 18.), Font::Strong, 12.5, t.ink.a(al), Al::L);
            cv.text(&when, r(tx, cy + 0.5, end - tx, 16.), Font::Text, 11.5, if a.late(x) { t.danger.a(al) } else { t.muted.a(al) }, Al::L);
        });
        self.ui.check(b.right() - 31., cy, false, key("tdtile", x.id as usize), Act::Todo(x.id));
    }
}
/// Contenu d'une tuile longue.
#[derive(Default)]
struct Strip { icon: char, title: String, sub: String, /// Bulle au survol, si elle dit autre chose.
    tip: String, /// Part remplie, et sa couleur.
    fill: f32, tint: Option<C>, warn: bool, act: Act, btns: Vec<(char, Act, &'static str)> }

pub fn flat(l: &[crate::core::config::Pin], o: &mut Vec<crate::core::config::PinApp>) {
    for p in l { match p { crate::core::config::Pin::App(a) => o.push(a.clone()), crate::core::config::Pin::Folder(f) => flat(&f.apps, o) } }
}
/// Icône d'app, ou sa première lettre tant qu'elle n'est pas chargée.
/// Fenêtres ouvertes d'une app : un point chacune (3 au plus), étiré en trait quand elle est devant (`on` = 1).
pub fn marks(c: &mut Canvas, t: &Theme, x: f32, y: f32, n: usize, on: f32) {
    if n == 0 { return; }
    let w = 5. + 11. * on;
    if on > 0.05 || n == 1 { c.rect(r(x - w / 2., y - 2., w, 4.), 2., t.muted.a(0.7).mix(t.accent, on.clamp(0., 1.))); }
    else { let m = n.min(3); for j in 0..m { c.circle(x + (j as f32 - (m - 1) as f32 / 2.) * 6., y, 2., t.muted.a(0.7)); } }
}
pub fn app_icon(c: &mut Canvas, t: &Theme, im: Option<&Img>, name: &str, b: R) {
    match im {
        Some(i) => c.image(i, b, 0., 1.),
        None => { c.rect(b, b.w * 0.24, t.sunk); let l: String = name.chars().next().unwrap_or('?').to_uppercase().collect(); c.text(&l, b, Font::Title, b.h * 0.5, t.muted, Al::M); }
    }
}
/// Dossier : sa couleur en fond, quatre apps dedans.
pub fn folder_icon(c: &mut Canvas, t: &Theme, col: C, ims: &[(Option<std::rc::Rc<Img>>, String)], b: R) {
    let bg = if t.dark { t.surface.mix(col, 0.62) } else { t.surface.mix(col, 0.72) };
    c.rect(b, b.w * 0.27, bg);
    let g = b.w * 0.09;
    let s = (b.w - 3. * g) / 2.;
    for (i, (im, name)) in ims.iter().enumerate() { app_icon(c, t, im.as_deref(), name, r(b.x + g + (i % 2) as f32 * (s + g), b.y + g + (i / 2) as f32 * (s + g), s, s)); }
    if ims.is_empty() { c.glyph(ic::FOLDER_SIMPLE, b.cx(), b.cy(), b.w * 0.55, t.on_accent.a(0.7), Font::Fill); }
}
pub fn vol_icon(a: &Audio) -> char { if a.mute { ic::SPEAKER_SLASH } else if a.vol < 0.01 { ic::SPEAKER_NONE } else if a.vol < 0.5 { ic::SPEAKER_LOW } else { ic::SPEAKER_HIGH } }
/// Nom de la connexion : celui du Wi-Fi ; un câble n'en a pas d'utile.
pub fn net_name(a: &App) -> String { let n = &a.net; if !n.on { "Pas de connexion".into() } else if a.cut_off() { if n.wifi { format!("{}, sans Internet", n.name) } else { "Sans Internet".into() } } else if n.wifi { n.name.clone() } else { "Internet".into() } }
pub fn net_icon(n: &Net) -> char { if !n.on { ic::WIFI_SLASH } else if !n.wifi { ic::GLOBE } else if n.bars >= 4 { ic::WIFI_HIGH } else if n.bars >= 2 { ic::WIFI_MEDIUM } else { ic::WIFI_LOW } }
pub fn bat_icon(p: u8, ch: bool) -> char { if ch { ic::BATTERY_CHARGING } else if p > 80 { ic::BATTERY_FULL } else if p > 55 { ic::BATTERY_HIGH } else if p > 30 { ic::BATTERY_MEDIUM } else if p > 8 { ic::BATTERY_LOW } else { ic::BATTERY_EMPTY } }
