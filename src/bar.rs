//! La barre : une rangée de tuiles sur une seule surface. Trois groupes (apps, infos, système) collés au centre, ou répartis
//! sur toute la largeur quand une fenêtre est agrandie.
use crate::app::*;
use crate::sys::discord::Ask as Voice;
use crate::core::now::Topic;
use crate::core::time::{cap, DAYS, MONTHS};
use crate::ui::{icons as ic, *};

/// Marge sous la barre, et place au-dessus pour la loupe et les sauts.
pub const GAP: f32 = 8.;
pub const HEAD: f32 = 40.;
const PAD: f32 = 6.;

pub fn height(size: &str) -> f32 { match size { "s" => 46., "l" => 62., _ => 54. } }
pub fn window_h(size: &str) -> f32 { height(size) + GAP + HEAD }

fn group(t: &str) -> usize { match t { "start" | "apps" => 0, "system" | "clock" | "desktop" => 2, _ => 1 } }

struct Bar<'a, 'b> { ui: &'a mut Ui<'b>, a: &'a App, it: f32, y: f32, top: bool, /// Place manquante : 0 = tout, puis les tuiles se réduisent à leur icône.
    tight: u8, /// Pas d'une app à la suivante.
    cell: f32 }

/// Dessine la barre dans une fenêtre de largeur `w`. `full` : 0 = pilule, 1 = pleine largeur. Renvoie la boîte de la barre.
/// `away` : la barre est rangée hors de l'écran.
pub fn draw(ui: &mut Ui, a: &App, tiles: &[String], w: f32, full: bool, away: bool) -> R {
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
    let mut b = Bar { ui, a, it: h - 2. * PAD, y: y0 + PAD, top, tight: 0, cell: h - 2. * PAD + 2. };
    // largeur de chaque groupe, et place entre les groupes
    let gap = |t: &str| if t == "start" || t == "desktop" { 4. } else { PAD };
    let sep = 13.;
    let (tiles, gw, total) = loop {
        let tiles: Vec<(&str, f32)> = tiles.iter().map(|t| (t.as_str(), b.width(t))).filter(|t| t.1 > 0.).collect();
        let mut gw = [0f32; 3];
        for (t, w) in &tiles { gw[group(t)] += w + gap(t); }
        let used = gw.iter().filter(|g| **g > 0.).count();
        let total = gw.iter().sum::<f32>() + sep * used.saturating_sub(1) as f32 + PAD;
        let over = total - (w - 2. * GAP);
        if over <= 0. || b.tight == 4 { break (tiles, gw, total); }
        b.tight += 1;
        // en dernier, les apps se serrent
        if b.tight == 4 { b.cell = (b.cell - over / a.slots.len().max(1) as f32).max(22.); }
    };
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
        b.tile(id, r(x, b.y, *tw, b.it));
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
    fn width(&self, id: &str) -> f32 {
        let (it, a) = (self.it, self.a);
        match id {
            "start" => it,
            "apps" => a.slots.len() as f32 * self.cell - if a.slots.is_empty() { 0. } else { 2. },
            "now" => [212., 160., 160., it, it][self.tight as usize],
            "ai" => { let n = a.bar_accounts().len().max(1) as f32; n * (it - 14.) + (n - 1.) * 6. + 20. }
            "monitor" => 2. * (it - 14.) + 6. + 20.,
            "clip" | "deck" | "notes" => it,
            "foot" | "discord" | "lueur" | "time" if self.tight > 1 => it,
            "discord" => if a.voice.channel.is_some() { it + 116. } else { it },
            "time" => 74.,
            "lueur" => if a.lueur.lit() { it + 30. } else { it },
            "foot" => if a.foot.iter().any(|f| f.main(a.unix).is_some()) { it + 78. } else { it },
            "system" => 20. + 26. * (2 + a.battery.is_some() as i32) as f32 - 6. + if a.battery.is_some() { 24. } else { 0. },
            "clock" => (if a.weather.is_some() { 132. } else { 92. }) + if a.cfg.seconds { 14. } else { 0. },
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
        match id {
            "start" => {
                let p = self.base(id, b, Act::Open(Panel::Start), "Démarrer et rechercher", false);
                let k = b.pad(5., 5.).zoom(p);
                self.ui.c.rect(k, R_CTL, t.accent);
                self.ui.c.glyph(ic::SQUARES_FOUR, k.cx(), k.cy(), k.h * 0.6, t.on_accent, Font::Fill);
            }
            "apps" => self.apps(b),
            "now" => self.now(b),
            "ai" => {
                self.base(id, b, Act::Open(Panel::Ai), &self.ai_tip(), true);
                let d = self.it - 14.;
                if a.accounts.is_empty() { self.ui.c.icon(ic::SPARKLE, b.cx(), b.cy(), 19., t.muted); }
                for (i, ac) in a.bar_accounts().iter().enumerate() {
                    let (cx, cy) = (b.x + 10. + d / 2. + i as f32 * (d + 6.), b.cy());
                    let left = 1. - ac.limits.iter().map(|l| l.used).fold(0., f32::max);
                    let v = self.ui.spring(key("air", i), if ac.error.is_empty() { left } else { 0. }, 12., 0.);
                    self.ui.c.ring(cx, cy, d / 2. - 1.5, 3., v, t.sunk, if left < 0.1 { t.danger } else if left < 0.25 { t.warn } else { t.accent });
                    if ac.error.is_empty() { self.ui.c.text(&format!("{:.0}", left * 100.), r(cx - d / 2., cy - d / 2., d, d), Font::Strong, 10.5, t.ink, Al::M); }
                    else { self.ui.c.icon(ic::WARNING, cx, cy, 13., t.warn); }
                }
            }
            "monitor" => {
                self.base(id, b, Act::Open(Panel::Monitor), &format!("Processeur {:.0} % · Mémoire {:.0} %", a.stats.cpu * 100., a.stats.ram * 100.), true);
                let d = self.it - 14.;
                for (i, (v, icon)) in [(a.stats.cpu, ic::CPU), (a.stats.ram, ic::MEMORY)].into_iter().enumerate() {
                    let (cx, cy) = (b.x + 10. + d / 2. + i as f32 * (d + 6.), b.cy());
                    self.ui.c.ring(cx, cy, d / 2. - 1.5, 3., v, t.sunk, if v > 0.9 { t.danger } else { t.accent });
                    self.ui.c.icon(icon, cx, cy, d * 0.5, t.muted);
                }
            }
            "clip" => { let p = self.base(id, b, Act::Open(Panel::Clip), "Presse-papiers", false); self.ui.c.icon(ic::CLIPBOARD_TEXT, b.cx(), b.cy(), 21. * p, t.ink); }
            "notes" => { let p = self.base(id, b, Act::Open(Panel::Notes), "Notes", false); self.ui.c.icon(ic::NOTE_PENCIL, b.cx(), b.cy(), 21. * p, t.ink); }
            "time" => {
                let n = crate::core::usage::dur(a.usage.total(crate::core::usage::today(a.now.day, a.now.min, a.cfg.day_end)));
                self.base(id, b, Act::Open(Panel::Time), &format!("Temps d'écran : {n}"), true);
                if self.tight > 1 { self.ui.c.icon(ic::HOURGLASS, b.cx(), b.cy(), 20., t.muted); return; }
                self.ui.c.icon(ic::HOURGLASS, b.x + 17., b.cy(), 18., t.muted);
                self.ui.c.text(&n.replace(" min", "'").replace(" h ", "h"), r(b.x + 26., b.y, b.w - 34., b.h), Font::Strong, 13., t.ink, Al::R);
            }
            "deck" => { let p = self.base(id, b, Act::Open(Panel::Deck), "Raccourcis", false); self.ui.c.icon(ic::LIGHTNING, b.cx(), b.cy(), 21. * p, t.ink); }
            "discord" => {
                let v = &a.voice;
                let on = v.channel.is_some();
                let muted = v.mute || v.deaf;
                let p = self.base(id, b, Act::Open(Panel::Discord), &match &v.channel { Some((c, g)) => format!("{c}{}{g}", if g.is_empty() { "" } else { " · " }), None => "Discord".into() }, on);
                self.ui.c.glyph(ic::DISCORD_LOGO, b.x + self.it / 2., b.cy(), 23. * p, if on { t.accent_ink } else { t.ink }, if on { Font::Fill } else { Font::Icon });
                if self.tight > 1 && on { if muted { self.ui.c.circle(b.right() - 9., b.y + 9., 4., t.warn); } }
                else if let Some((c, _)) = &v.channel {
                    let x = b.x + self.it - 3.;
                    let n = v.members.len();
                    self.ui.text(c, r(x, b.cy() - 17., b.right() - 36. - x, 18.), Font::Strong, 12.5, t.ink);
                    self.ui.text(&if n < 2 { "Tout seul".into() } else { format!("{n} personnes") }, r(x, b.cy() + 0.5, b.right() - 36. - x, 16.), Font::Text, 11.5, t.muted);
                    self.ui.icon_btn_c(r(b.right() - 34., b.cy() - 14., 28., 28.), if muted { ic::MICROPHONE_SLASH } else { ic::MICROPHONE }, if muted { "Rouvrir ton micro dans Discord" } else { "Couper ton micro dans Discord" }, if muted { t.warn } else { t.ink }, Font::Icon, Act::Voice(Voice::Mute(!muted)));
                } else if let Some(im) = a.discord().and_then(|w| a.badges.get(&w.hwnd)) { self.ui.c.image(im, r(b.right() - 17., b.y + 1., 16., 16.), 0., 1.); }
            }
            "lueur" => {
                let l = &a.lueur;
                let on = l.lit();
                let tip = if !l.up { "Lueur : pas lancé".into() } else if on { format!("Lueur : {:.0} %", l.bright * 100.) } else { "Lueur : éteint".into() };
                self.base(id, b, Act::Open(Panel::Lueur), &tip, on);
                self.ui.c.glyph(ic::LIGHTBULB, b.x + self.it / 2., b.cy(), 21., if on { t.accent_ink } else { t.muted }, if on { Font::Fill } else { Font::Icon });
                if on && self.tight < 2 {
                    let s = r(b.x + self.it - 4., b.cy() - 5., 26., 10.);
                    let cs: Vec<C> = crate::panels::pick(&l.leds, 6).into_iter().map(hex).collect();
                    if cs.len() > 1 { self.ui.c.ramp(s, 5., &cs); } else { self.ui.c.rect(s, 5., parse(&format!("#{}", l.color)).unwrap_or(t.sunk)); }
                }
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
            "system" => {
                let au = &a.audio;
                let tip = format!("{} · Volume {:.0} %{}", if a.net.on { a.net.name.as_str() } else { "Pas de connexion" }, au.vol * 100., if au.mute { " (coupé)" } else { "" });
                self.base(id, b, Act::Open(Panel::System), &tip, true);
                let mut x = b.x + 20.;
                self.ui.c.icon(net_icon(&a.net), x, b.cy(), 19., if a.net.on { t.ink } else { t.warn });
                x += 26.;
                self.ui.c.icon(vol_icon(au), x, b.cy(), 19., if au.mute { t.warn } else { t.ink });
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
                if let Some(w) = wx {
                    self.ui.c.icon(wx_icon(w.code, w.day), x + 8., b.cy() - 7., 18., t.accent_ink);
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
        self.a.accounts.iter().map(|x| if x.error.is_empty() { format!("{} : {:.0} % restants", x.name, 100. - x.limits.iter().map(|l| l.used).fold(0., f32::max) * 100.) } else { format!("{} : {}", x.name, x.error) }).collect::<Vec<_>>().join(" · ")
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
            if cnt > 0 {
                let w = 5. + 11. * on;
                if on > 0.05 || cnt == 1 { self.ui.c.rect(r(c.cx() - w / 2., y - 2., w, 4.), 2., t.muted.a(0.7).mix(t.accent, on.clamp(0., 1.))); }
                else { let m = cnt.min(3); for j in 0..m { self.ui.c.circle(c.cx() + (j as f32 - (m - 1) as f32 / 2.) * 6., y, 2., t.muted.a(0.7)); } }
            }
        }
    }

    fn now(&mut self, b: R) {
        let (t, a) = (self.ui.t, self.a);
        let topic = a.topic();
        let (icon, title, sub, right, fill, act): (char, String, String, String, f32, Option<(char, Act, &str)>) = match topic {
            Topic::Ring => (ic::BELL, a.ring.clone().unwrap_or_default(), if a.sure { "Tu es bien levé ?" } else { "Ça sonne" }.into(), String::new(), 1., Some((ic::STOP, Act::RingStop, if a.sure { "Je suis levé" } else { "Arrêter" }))),
            Topic::Undo => (ic::TRASH, a.undo.as_ref().map_or("", |u| u.what).into(), "Clique pour annuler".into(), String::new(), 0., Some((ic::ARROW_U_UP_LEFT, Act::Restore, "Annuler"))),
            Topic::Notice => { let (n, s, _) = a.notice.clone().unwrap_or_default(); (ic::SPARKLE, n, s, String::new(), 0., None) }
            Topic::Volume => (vol_icon(&a.audio), if a.audio.mute { "Son coupé".into() } else { "Volume".into() }, a.audio.name.clone(), format!("{:.0} %", a.audio.vol * 100.), if a.audio.mute { 0. } else { a.audio.vol }, None),
            Topic::Timer => {
                let (tm, l) = (&a.timer, a.timer.shown());
                let end = (a.now.min * 60 + a.now.sec + l) / 60 % 1440;
                (ic::TIMER, if tm.focus > 0 { if tm.focus % 2 == 0 { "Pause" } else { "Focus" } } else if tm.up { "Chronomètre" } else { "Minuteur" }.into(), if !tm.on { "En pause".into() } else if tm.up { "En marche".into() } else { format!("Fini à {:02}:{:02}", end / 60, end % 60) }, clock(l), if tm.up { 0. } else { tm.left / tm.total.max(1) as f32 },
                    Some(if tm.on { (ic::PAUSE, Act::TimerToggle, "Pause") } else { (ic::PLAY, Act::TimerToggle, "Reprendre") }))
            }
            Topic::Next => { let (n, m) = a.next().map(|(t, m)| (t.to_string(), m)).unwrap_or_default(); (ic::CALENDAR_CHECK, n, if m <= 0 { "C'est maintenant".into() } else { format!("Dans {m} min") }, String::new(), 0., None) }
            Topic::Media => {
                let m = a.media.clone().unwrap_or_default();
                (ic::MUSIC_NOTE, m.title, if m.artist.is_empty() { m.app } else { m.artist }, String::new(), if m.dur > 1. { m.pos / m.dur } else { 0. }, Some((ic::PAUSE, Act::Media(0), "Pause")))
            }
            Topic::Late => { let n = a.todos.iter().filter(|t| a.late(t)).count(); (ic::CHECK_SQUARE, format!("{n} tâche{} en retard", if n > 1 { "s" } else { "" }), "Clic pour les voir".into(), String::new(), 0., None) }
            Topic::Idle => {
                let n = a.open_todos().len();
                (if (7..20).contains(&(a.now.min / 60)) { ic::SUN } else { ic::MOON_STARS }, a.greet().into(), if n == 0 { "Rien à faire".into() } else { format!("{n} tâche{} à faire", if n > 1 { "s" } else { "" }) }, String::new(), 0., None)
            }
        };
        let tip = [title.as_str(), sub.as_str(), right.as_str()].iter().filter(|s| !s.is_empty()).copied().collect::<Vec<_>>().join(" · ");
        self.base("now", b, if topic == Topic::Undo { Act::Restore } else if topic == Topic::Notice { Act::Open(Panel::Ai) } else { Act::Open(Panel::Now) }, &tip, true);
        let warn = matches!(topic, Topic::Ring | Topic::Late);
        // la tuile se remplit : minuteur, morceau, volume
        // seul le volume glisse : animer une valeur qui change chaque seconde ferait redessiner la barre sans arrêt
        let v = if topic == Topic::Volume { self.ui.spring(key("nowfill", 0), fill, 34., 0.) } else { fill };
        if v > 0.003 { let c = t.accent.a(if t.dark { 0.20 } else { 0.22 }); self.ui.c.clip(r(b.x, b.y, b.w * v, b.h), |cv| cv.rect(b, R_CARD, c)); }
        let k = key("nowin", topic as usize + title.len() * 16);
        self.ui.seed(k, 1.);
        let slide = self.ui.spring(k, 0., 20., 0.15);
        let al = (1. - slide).clamp(0., 1.);
        let d = self.it - 10.;
        let art = r(b.x + 5., b.y + 5., d, d);
        let img = a.art.clone().filter(|_| topic == Topic::Media);
        self.ui.c.with(1., (0., 0.), (0., 9. * slide), |cv| {
            match &img {
                Some(i) => cv.image(i, art, R_CARD - 5., al),
                None => { cv.rect(art, R_CARD - 5., if warn { t.warn.a(0.16 * al) } else { t.accent_soft.a(al) }); cv.icon(icon, art.cx(), art.cy(), d * 0.58, if warn { t.warn.a(al) } else { t.accent_ink.a(al) }); }
            }
            let rw = if right.is_empty() { 0. } else { cv.g.measure(&right, Font::Strong, 14.) + 6. };
            let bw = if act.is_some() { 32. } else { 6. };
            let x = art.right() + 9.;
            let w = b.right() - bw - rw - 4. - x;
            if w < 20. { return; }
            cv.text(&title, r(x, b.cy() - 17., w, 18.), Font::Strong, 12.5, t.ink.a(al), Al::L);
            cv.text(&sub, r(x, b.cy() + 0.5, w, 16.), Font::Text, 11.5, t.muted.a(al), Al::L);
            cv.text(&right, r(b.right() - bw - rw - 2., b.y, rw, b.h), Font::Strong, 14., t.ink.a(al), Al::R);
        });
        if let Some((i, ac, tip)) = act.filter(|_| self.tight < 3) { let s = 26.; self.ui.icon_btn_c(r(b.right() - s - 6., b.cy() - s / 2., s, s), i, tip, t.ink, Font::Fill, ac); }
    }
}

pub fn flat(l: &[crate::core::config::Pin], o: &mut Vec<crate::core::config::PinApp>) {
    for p in l { match p { crate::core::config::Pin::App(a) => o.push(a.clone()), crate::core::config::Pin::Folder(f) => flat(&f.apps, o) } }
}
/// Icône d'app, ou sa première lettre tant qu'elle n'est pas chargée.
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
pub fn net_icon(n: &Net) -> char { if !n.on { ic::WIFI_SLASH } else if !n.wifi { ic::PLUGS_CONNECTED } else if n.bars >= 4 { ic::WIFI_HIGH } else if n.bars >= 2 { ic::WIFI_MEDIUM } else { ic::WIFI_LOW } }
pub fn bat_icon(p: u8, ch: bool) -> char { if ch { ic::BATTERY_CHARGING } else if p > 80 { ic::BATTERY_FULL } else if p > 55 { ic::BATTERY_HIGH } else if p > 30 { ic::BATTERY_MEDIUM } else if p > 8 { ic::BATTERY_LOW } else { ic::BATTERY_EMPTY } }
