//! Le PC autour de la barre : écrans et mode cinéma, clavier, performances, temps d'écran.
use super::*;
use crate::core::usage::Usage;
use crate::sys::{devices::{self, Light}, display::Do};

/// Film ou jeu en plein écran : fenêtre, son écran, et depuis quand.
struct Film { h: isize, mon: isize, at: Instant }
pub struct Desk { veils: Vec<Veil>, /// Choix fait à la main, par écran.
    hand: Vec<(isize, u8)>, film: Option<Film>, /// Écrans rallumés d'un clic pendant ce film.
    woken: Vec<isize>, count_at: Instant, saved_at: Instant, counted: bool, /// Jeu en cours : AyBar a changé le plan d'alimentation.
    playing: Option<bool>, asked: isize, /// Win+P répété : l'affichage visé est mis quand Win est relâchée. Confirmation demandée, puis son échéance.
    picked: bool, ask: bool, sure: Option<Instant> }
impl Desk { pub fn new() -> Desk { Desk { veils: vec![], hand: vec![], film: None, woken: vec![], count_at: Instant::now(), saved_at: Instant::now(), counted: false, playing: None, asked: 0, picked: false, ask: false, sure: None } }
    /// Une fenêtre en plein écran est au premier plan.
    /// Écran d'un film qui continue pendant qu'on se sert d'un autre écran.
    pub fn beside(&self) -> Option<isize> { self.film.as_ref().filter(|f| wins::fills(f.h) == Some(f.mon) && wins::front_screen() != f.mon).map(|f| f.mon) }
    pub fn in_front(&self) -> bool { self.film.as_ref().is_some_and(|f| f.h == wins::front()) } }
fn usage_file() -> std::path::PathBuf { config::dir().join("temps.json") }

impl Core {
    pub(super) fn desk_screens(&mut self) {
        let old = std::mem::take(&mut self.a.screens);
        self.a.screens = screens(true).into_iter().map(|s| Screen { mon: s.0, at: (s.1.left, s.1.top), main: s.3, size: (s.1.right - s.1.left, s.1.bottom - s.1.top), light: old.iter().find(|o| o.mon == s.0).and_then(|o| o.light), veil: 0 }).collect();
        self.desk.veils.clear();
        self.desk.hand.retain(|h| self.a.screens.iter().any(|s| s.mon == h.0));
        self.veil();
    }
    pub(super) fn desk_start(&mut self) {
        let v1 = std::path::PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join("AyBar").join("screentime.json");
        self.a.usage = config::recover(&usage_file()).or_else(|| Some(Usage::from_v1(&config::read(&v1)?, self.a.cfg.day_end))).unwrap_or_default();
        // plan d'alimentation resté sur « Performances élevées » après un arrêt brutal
        if let Some(p) = self.a.cfg.plan.take() { devices::unboost(&p); self.save(); }
    }
    pub(super) fn desk_opened(&mut self, p: &Panel) {
        match p {
            Panel::Lighten => crate::sys::worker::light(&self.work, || {}),
            Panel::Show => { let d = &self.a.displays; self.a.view = d.now().and_then(|n| d.views().iter().position(|v| *v == n)).unwrap_or(0); self.desk.picked = false; self.display(Do::Read); }
            Panel::Screens => { self.display(Do::Read); let _ = self.work.light.send(Light::Read(self.a.screens.iter().map(|s| s.mon).collect())); }
            Panel::System => { self.a.lang = devices::keyboard(self.last()); if self.a.audio.name.contains("AirPods") { pods(&self.work); } }
            Panel::Sound => if self.a.audio.name.contains("AirPods") { pods(&self.work); },
            Panel::Time => self.a.use_day = crate::core::usage::today(self.a.now.day, self.a.now.min, self.a.cfg.day_end),
            _ => {}
        }
    }
    /// Dernière fenêtre utilisée : la fenêtre active est peut-être un panneau d'AyBar.
    fn last(&self) -> isize { self.a.recent.iter().rev().find(|h| self.a.wins.iter().any(|w| w.hwnd == **h)).copied().unwrap_or(self.a.active) }
    pub(super) fn desk_second(&mut self, now: Instant) {
        self.sure_second(now);
        // plein écran : gardé tant que cette fenêtre remplit son écran, même si on clique ailleurs
        if self.desk.film.as_ref().is_some_and(|f| wins::fills(f.h) != Some(f.mon)) { self.desk.film = None; self.desk.woken.clear(); }
        if self.desk.film.is_none() { let h = wins::front(); if let Some(mon) = wins::fills(h) { self.desk.film = Some(Film { h, mon, at: now }); self.desk.woken.clear(); } }
        let game = self.desk.film.as_ref().filter(|f| f.at.elapsed() > Duration::from_secs(3)).map_or(0, |f| f.h);
        if game != self.desk.asked { self.desk.asked = game; self.game_off(); self.rules_off(); self.calm(); if game != 0 { crate::sys::worker::game(&self.work, game, self.a.cfg.game); } }
        // l'écran principal est pris depuis trois secondes : les autres prennent le relais
        let main = self.a.screens.iter().find(|s| s.main).map(|s| s.mon);
        let on = self.desk.film.as_ref().is_some_and(|f| Some(f.mon) == main && f.at.elapsed() > Duration::from_secs(3));
        if on != self.a.relaying {
            let f = self.desk.film.as_ref().map(|f| format!("{} ({})", wins::exe_of(wins::pid(f.h)).rsplit('\\').next().unwrap_or(""), wins::class(wins::hw(f.h)))).unwrap_or_default();
            crate::sys::log(&if on { format!("relais : {f} remplit l'écran principal") } else { "relais : fini".into() });
            self.a.relaying = on;
            self.dirty();
        }
        self.veil();
        self.listen();
        if now >= self.desk.count_at { self.desk.count_at = now + Duration::from_secs(5); self.count(); }
        if self.desk.counted && self.desk.saved_at.elapsed() > Duration::from_secs(60) { self.save_usage(); }
    }
    pub(super) fn game_window(&self) -> isize { self.desk.asked }
    /// Un jeu vient de prendre l'écran : le PC passe pour lui en performances élevées, sauf sur batterie.
    pub(super) fn gaming(&mut self, h: isize) {
        if self.desk.asked == h { self.game_on(); self.rules_on(h); }
        if self.desk.asked != h || !self.a.cfg.game { crate::sys::worker::rest(); return; }
        let plug = self.a.battery.is_none_or(|b| b.1);
        let own = plug && self.a.cfg.plan.is_none();
        if own { self.a.cfg.plan = devices::boost(); self.save(); }
        self.desk.playing = Some(own);
    }
    /// Jeu fini : tout revient comme avant.
    pub(super) fn calm(&mut self) {
        let Some(own) = self.desk.playing.take() else { return };
        crate::sys::worker::rest();
        if own { if let Some(p) = self.a.cfg.plan.take() { devices::unboost(&p); } self.save(); }
        crate::sys::log("jeu fini : tout est rendu");
    }
    fn count(&mut self) {
        // plus personne depuis 5 minutes : rien n'est compté, sauf pendant un film ou un jeu
        if devices::idle() > 300 && self.desk.film.is_none() { return; }
        let f = wins::front();
        let exe = self.a.wins.iter().find(|w| w.hwnd == f).map(|w| w.exe.clone()).unwrap_or_default();
        if exe.is_empty() || !self.a.cfg.uses("time") { return; }
        self.a.usage.add(self.a.now.day, self.a.now.min, self.a.cfg.day_end, &exe, 5);
        self.desk.counted = true;
    }
    pub(super) fn usage_changed(&mut self) { self.desk.counted = true; self.save_usage(); }
    fn save_usage(&mut self) { if std::mem::take(&mut self.desk.counted) { config::later(&usage_file(), &self.a.usage); } self.desk.saved_at = Instant::now(); }

    // ---------- affichage ----------
    pub(super) fn display(&self, a: Do) { crate::sys::worker::display(&self.work, a); }
    pub(super) fn unsure(&self) -> bool { self.desk.sure.is_some() || self.a.showing && self.desk.ask }
    /// Win+P, sur l'écran de la souris. Ouvert : l'affichage suivant.
    pub(super) fn show_key(&mut self, bar: usize) {
        if self.pop.as_ref().is_some_and(|p| p.p == Panel::Show && !p.closing) { if self.a.view_ask.is_none() { self.view_step(1); self.desk.picked = true; } return; }
        self.show_open(bar);
    }
    fn show_open(&mut self, bar: usize) { if let Some(b) = self.bars.get(bar) { let x = (b.screen.left + b.screen.right) / 2; self.open(Panel::Show, x, bar); } }
    /// Win relâchée : Win+P appuyé plusieurs fois a déjà dit quoi.
    pub(super) fn show_go(&mut self) { if std::mem::take(&mut self.desk.picked) && self.pop.as_ref().is_some_and(|p| p.p == Panel::Show && !p.closing) { self.display_act("view", self.a.view); } }
    fn view_step(&mut self, d: i32) { let n = self.a.displays.views().len() as i32; if n > 0 { self.a.view = (self.a.view as i32 + d).rem_euclid(n) as usize; self.dirty(); } }
    /// Clavier du panneau. Vrai : touche prise.
    pub(super) fn show_press(&mut self, k: VIRTUAL_KEY) -> bool {
        if self.pop.as_ref().is_none_or(|p| p.p != Panel::Show || p.tab.is_some()) { return false; }
        if self.a.view_ask.is_some() { match k { VK_RETURN => self.display_act("keep", 0), VK_ESCAPE => self.display_act("back", 0), _ => return false } return true; }
        match k {
            VK_LEFT | VK_UP => self.view_step(-1), VK_RIGHT | VK_DOWN => self.view_step(1), VK_RETURN => self.display_act("view", self.a.view),
            VIRTUAL_KEY(n @ 0x31..=0x39) => self.display_act("view", n as usize - 0x31), VIRTUAL_KEY(n @ 0x61..=0x69) => self.display_act("view", n as usize - 0x61),
            _ => return false,
        }
        true
    }
    fn display_act(&mut self, k: &str, i: usize) {
        use crate::core::display::View;
        if k == "keep" { (self.a.view_ask, self.desk.sure) = (None, None); self.close(); return; }
        if k == "cast" { self.close(); apps::run("ms-settings-connectabledevices:devicediscovery", false); return; }
        if self.a.showing { return; }
        let d = &self.a.displays;
        let key = d.list.get(i).map(|x| x.key);
        let (a, ask) = match k {
            "view" => {
                let Some(v) = d.views().get(i).copied() else { return };
                if d.now() == Some(v) { self.close(); return; }
                (match v { View::Extend => Do::Extend, View::Twin => Do::Twin, View::Only(n) => Do::Only(d.list[n].key) }, d.risky(v))
            }
            "back" => (Do::Back, false),
            "main" => { let Some(k) = key else { return }; (Do::Main(k), false) }
            "hz" => { let Some((k, n)) = key.zip(d.list[i].faster()) else { return }; (Do::Hz(k, n), true) }
            _ => return,
        };
        if k == "view" { self.a.view = i; }
        (self.a.view_ask, self.desk.sure, self.desk.ask, self.a.showing) = (None, None, ask, true);
        self.display(a);
        self.dirty();
    }
    pub(super) fn displayed(&mut self, l: crate::core::display::Displays, ok: Option<bool>) {
        self.a.displays = l;
        let shown = self.pop.as_ref().is_some_and(|p| p.p == Panel::Show && !p.closing);
        match ok {
            // lu pendant un changement : la réponse du changement suit
            None => { if shown && !self.desk.picked && self.a.view_ask.is_none() && !self.a.showing { let d = &self.a.displays; if self.a.view >= d.views().len() { self.a.view = 0; } } }
            Some(ok) => {
                self.a.showing = false;
                if !ok { let twin = self.a.displays.views().get(self.a.view) == Some(&crate::core::display::View::Twin); self.a.notice = Some(("Affichage inchangé".into(), if twin { "Ces écrans ne peuvent pas montrer la même image" } else { "Windows l'a refusé" }.into(), self.a.clock + 8.)); }
                else if std::mem::take(&mut self.desk.ask) { self.desk.sure = Some(Instant::now() + Duration::from_secs(15)); self.a.view_ask = Some(15); }
                if shown && self.a.view_ask.is_none() { self.close(); }
            }
        }
        self.dirty();
    }
    /// Sans réponse, l'affichage d'avant revient : l'écran choisi est peut-être éteint, ou sur une autre entrée.
    fn sure_second(&mut self, now: Instant) {
        let Some(at) = self.desk.sure else { return };
        if at <= now { self.display_act("back", 0); return; }
        self.a.view_ask = Some((at - now).as_secs() as u8 + 1);
        // les écrans viennent de changer : le panneau est parti avec l'ancienne barre
        if self.screens_at.is_none() && self.pop.as_ref().is_none_or(|p| p.p != Panel::Show) { self.show_open(0); }
        for p in self.panels() { p.v.dirty = true; }
    }

    /// Met les voiles d'accord avec le choix fait à la main et le film en cours.
    fn veil(&mut self) {
        let auto = if self.a.cfg.film == "noir" { 2 } else { 1 };
        let film = self.desk.film.as_ref().filter(|f| self.a.cfg.cinema && f.at.elapsed() > Duration::from_secs(3)).map(|f| f.mon);
        let mut changed = false;
        for s in &mut self.a.screens {
            let hand = self.desk.hand.iter().find(|h| h.0 == s.mon).map(|h| h.1);
            let want = hand.unwrap_or(match film { Some(m) if m != s.mon && !self.desk.woken.contains(&s.mon) => auto, _ => 0 });
            if want == s.veil && self.desk.veils.iter().any(|v| v.mon == s.mon) == (want > 0) { continue; }
            self.desk.veils.retain(|v| v.mon != s.mon);
            s.veil = want;
            changed = true;
            if want > 0 { if let Some(b) = screens(true).into_iter().find(|b| b.0 == s.mon) { self.desk.veils.extend(Veil::new(s.mon, b.1, want, self.a.cfg.dim_at(s.at))); } }
        }
        if !changed { return; }
        // le panneau reste au-dessus du voile
        for p in self.pop.iter().chain(&self.parked) { unsafe { let _ = SetWindowPos(p.v.h, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE); } }
        self.dirty();
    }
    /// Éteint ou rallume les écrans autres que le principal.
    pub(super) fn dim_others(&mut self, on: bool) {
        self.dim_to(if !on { 0 } else if self.a.cfg.film == "noir" { 2 } else { 1 });
    }
    /// 0 rallumés, 1 sombres, 2 noirs.
    pub(super) fn dim_to(&mut self, mode: u8) {
        self.desk.hand = if mode > 0 { self.a.screens.iter().filter(|s| !s.main).map(|s| (s.mon, mode)).collect() } else { self.desk.woken = self.a.screens.iter().map(|s| s.mon).collect(); vec![] };
        self.veil();
    }
    pub(super) fn redim(&mut self) { for v in &self.desk.veils { if let Some(s) = self.a.screens.iter().find(|s| s.mon == v.mon) { v.dim(self.a.cfg.dim_at(s.at)); } } }
    pub(super) fn unveil(&mut self, h: isize) {
        let Some(mon) = self.desk.veils.iter().find(|v| v.h.0 as isize == h).map(|v| v.mon) else { return };
        self.desk.hand.retain(|x| x.0 != mon);
        self.desk.woken.push(mon);
        self.veil();
    }
    pub(super) fn desk(&mut self, a: Act) {
        match a {
            Act::Device(id) => { for l in [&mut self.a.audio.outs, &mut self.a.audio.mics] { if l.iter().any(|d| d.0 == id) { for d in l { d.2 = d.0 == id; } } } let _ = self.work.ask.send(Ask::Device(id)); }
            Act::Veil(mon, mode) => { self.desk.hand.retain(|x| x.0 != mon); if mode > 0 { self.desk.hand.push((mon, mode)); } else { self.desk.woken.push(mon); } self.veil(); }
            Act::Display(k, i) => self.display_act(k, i),
            Act::VeilAll => {
                let on = self.a.screens.iter().any(|s| s.veil > 0);
                self.dim_others(!on);
            }
            Act::Lang => { let h = self.last(); self.a.lang.0 = devices::next_keyboard(h); }
            Act::Lighten(id, on) => self.cut(vec![id], on),
            Act::LightenAll => { let l = self.a.light.as_ref().map(|s| s.advised().map(|i| i.id.clone()).collect()).unwrap_or_default(); self.cut(l, false); }
            Act::LightenBack => { let l = self.a.cfg.cut.clone(); self.cut(l, true); }
            Act::Clear(on) => { if let Some(s) = &mut self.a.light { s.clear = on; } crate::sys::worker::light(&self.work, move || crate::sys::light::set_clear(on)); }
            Act::Moves(on) => { if let Some(s) = &mut self.a.light { s.moves = on; } crate::sys::worker::light(&self.work, move || crate::sys::light::set_moves(on)); }
            Act::Boost => {
                match self.a.cfg.plan.take() {
                    Some(p) => devices::unboost(&p),
                    None => { self.a.cfg.plan = devices::boost(); if self.a.cfg.plan.is_none() { crate::sys::log("performances élevées : plan absent de ce PC"); } }
                }
                self.save();
            }
            _ => {}
        }
    }
    /// Apps du démarrage : coupées ou rendues. Windows les garde dans sa liste.
    fn cut(&mut self, mut ids: Vec<String>, on: bool) {
        use crate::core::light::base;
        // rendre une app du Store : seulement ce qui était allumé avant
        if on { for i in &mut ids { if let Some(c) = self.a.cfg.cut.iter().find(|c| base(c) == base(i)) { *i = c.clone(); } } }
        let mine = |x: &String| ids.iter().any(|i| base(i) == base(x));
        if let Some(s) = &mut self.a.light { for i in s.items.iter_mut().filter(|i| mine(&i.id)) { i.on = on; } }
        for l in [&mut self.a.cfg.cut, &mut self.a.cut_now] { l.retain(|c| !mine(c)); if !on { l.extend(ids.iter().cloned()); } }
        self.save();
        crate::sys::worker::light(&self.work, move || for i in &ids { crate::sys::light::set(i, on); });
    }
    pub(super) fn desk_end(&mut self) {
        if self.desk.playing.is_some() { crate::sys::light::rest(); }
        self.desk.veils.clear();
        self.save_usage();
        if let Some(p) = self.a.cfg.plan.take() { devices::unboost(&p); config::later(&config::dir().join("reglages.json"), &self.a.cfg); }
    }
}
