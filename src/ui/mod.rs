//! Composants communs. Chaque panneau est redessiné en entier à partir de l'état ; les zones cliquables sont notées au passage.
//! Un panneau ne choisit ni couleur, ni marge, ni rayon : il utilise ces composants et les jetons de `theme`.
pub mod canvas;
pub mod icons;
pub mod theme;
use crate::app::{Act, Field, Sl};
pub use canvas::{r, Al, Canvas, Font, Gfx, Img, Long, R};
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
pub use theme::*;

pub struct Hit { pub r: R, pub act: Act, pub tip: String }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Fx { Full, Calm, Off }

struct Anim { v: f32, vel: f32, frame: u32 }
/// Mémoire d'une fenêtre entre deux images : animations et défilement.
#[derive(Default)]
pub struct Mem { /// Largeur de chaque tuile, gardée pendant que la souris va cliquer.
    pub held: HashMap<u64, f32>, anims: HashMap<u64, Anim>, pub scroll: HashMap<u64, (f32, f32)>, frame: u32 }

pub struct Ui<'a> {
    pub c: &'a mut Canvas,
    pub t: Theme,
    pub m: &'a mut Mem,
    pub mouse: Option<(f32, f32)>,
    pub down: bool,
    pub dt: f32,
    pub fx: Fx,
    pub hits: Vec<Hit>,
    /// Une animation n'est pas finie : il faut une autre image.
    pub busy: bool,
    clip: Option<R>,
}

pub fn key(s: &str, i: usize) -> u64 {
    let mut h = std::hash::DefaultHasher::new();
    (s, i).hash(&mut h);
    h.finish()
}

#[derive(Clone, Copy, PartialEq)]
pub enum Kind { Main, Soft, Ghost, Danger }

impl<'a> Ui<'a> {
    pub fn new(c: &'a mut Canvas, t: Theme, m: &'a mut Mem, mouse: Option<(f32, f32)>, down: bool, dt: f32, fx: Fx) -> Ui<'a> {
        m.frame += 1;
        let f = m.frame;
        m.anims.retain(|_, a| f - a.frame < 300);
        Ui { c, t, m, mouse, down, dt, fx, hits: vec![], busy: false, clip: None }
    }
    pub fn hot(&self, b: R) -> bool { self.mouse.is_some_and(|p| b.has(p) && self.clip.is_none_or(|c| c.has(p))) }

    /// Valeur qui rejoint `to` : ressort (`bounce` > 0 : petit rebond) ou arrivée douce.
    pub fn spring(&mut self, k: u64, to: f32, speed: f32, bounce: f32) -> f32 {
        let frame = self.m.frame;
        let a = self.m.anims.entry(k).or_insert(Anim { v: to, vel: 0., frame });
        a.frame = frame;
        if self.fx == Fx::Off { a.v = to; a.vel = 0.; return to; }
        let damp = 2. * speed * (1. - bounce);
        let mut left = self.dt.min(0.05);
        while left > 0. { // petits pas : stable même si une image arrive en retard
            let h = left.min(0.004);
            a.vel += (speed * speed * (to - a.v) - damp * a.vel) * h;
            a.v += a.vel * h;
            left -= h;
        }
        if (a.v - to).abs() < 0.002 && a.vel.abs() < 0.02 { a.v = to; a.vel = 0.; } else { self.busy = true; }
        a.v
    }
    pub fn ease(&mut self, k: u64, to: f32) -> f32 { self.spring(k, to, 28., 0.) }
    /// Point de départ d'une animation qui n'existe pas encore (entrée d'un élément).
    pub fn seed(&mut self, k: u64, from: f32) { let frame = self.m.frame; self.m.anims.entry(k).or_insert(Anim { v: from, vel: 0., frame }); }

    pub fn hit(&mut self, b: R, act: Act) { self.hit_tip(b, act, "") }
    pub fn hit_tip(&mut self, b: R, act: Act, tip: &str) {
        let b = match self.clip { // une ligne qui dépasse de la liste n'est cliquable que dans sa partie visible
            Some(c) => { let (x, y) = (b.x.max(c.x), b.y.max(c.y)); r(x, y, b.right().min(c.right()) - x, b.bottom().min(c.bottom()) - y) }
            None => b,
        };
        if b.w > 0. && b.h > 0. { self.hits.push(Hit { r: b, act, tip: tip.into() }); }
    }
    pub fn text(&mut self, s: &str, b: R, f: Font, size: f32, c: C) { self.c.text(s, b, f, size, c, Al::L) }

    /// Tassement à l'appui (96 %), avec rebond au relâché.
    pub fn press(&mut self, k: u64, b: R) -> f32 {
        let on = self.down && self.hot(b);
        if self.fx != Fx::Full { return 1.; }
        self.spring(k ^ 0x9E37, if on { 0.96 } else { 1. }, 34., 0.45)
    }

    /// Dessine décalé ; les zones cliquables suivent. La souris est déjà donnée dans le repère décalé.
    pub fn moved(&mut self, d: (f32, f32), f: impl FnOnce(&mut Ui)) {
        let old = self.c.shift(d);
        f(self);
        self.c.unshift(old);
        for h in &mut self.hits { h.r.x += d.0; h.r.y += d.1; }
    }

    pub fn button(&mut self, b: R, label: &str, icon: Option<char>, kind: Kind, act: Act) {
        let k = key(label, (b.x + b.y * 7.) as usize);
        let hot = self.hot(b);
        let h = self.ease(k, if hot { 1. } else { 0. });
        let p = self.press(k, b);
        let t = self.t;
        let (bg, fg) = match kind {
            Kind::Main => (t.accent.mix(t.ink, 0.10 * h), t.on_accent),
            // en sombre, `sunk` se confond avec le fond du panneau
            Kind::Soft => (if t.dark { t.line } else { t.sunk }.mix(t.accent_soft, h), t.ink),
            Kind::Ghost => (t.accent_soft.a(h), t.muted.mix(t.ink, h)),
            Kind::Danger => (t.danger.a(0.12 + 0.10 * h), t.danger),
        };
        self.c.with(p, (b.cx(), b.cy()), (0., 0.), |c| {
            c.rect(b, R_CTL, bg);
            let w = c.g.measure(label, Font::Strong, 13.);
            let iw = if icon.is_some() { if label.is_empty() { 18. } else { 18. + 6. } } else { 0. };
            let x = b.cx() - (w + iw) / 2.;
            if let Some(i) = icon { c.icon(i, x + 9., b.cy(), 17., fg); }
            c.text(label, r(x + iw, b.y, w + 2., b.h), Font::Strong, 13., fg, Al::L);
        });
        self.hit(b, act);
    }
    pub fn button_w(&self, label: &str, icon: bool) -> f32 { (self.c.g.measure(label, Font::Strong, 13.) + if icon { 24. } else { 0. } + 2. * S4).ceil() }
    pub fn icon_btn(&mut self, b: R, icon: char, tip: &str, act: Act) { self.icon_btn_c(b, icon, tip, self.t.muted, Font::Icon, act) }
    pub fn icon_btn_c(&mut self, b: R, icon: char, tip: &str, col: C, f: Font, act: Act) {
        let k = key(tip, (b.x + b.y * 7.) as usize);
        let hot = self.hot(b);
        let h = self.ease(k, if hot { 1. } else { 0. });
        let p = self.press(k, b);
        let t = self.t;
        self.c.with(p, (b.cx(), b.cy()), (0., 0.), |c| {
            c.rect(b, R_CTL, t.accent_soft.a(h));
            c.glyph(icon, b.cx(), b.cy(), (b.h * 0.56).min(20.), col.mix(t.ink, h), f);
        });
        self.hit_tip(b, act, tip);
    }

    /// En-tête de panneau : titre (Bricolage) et boutons posés à droite par l'appelant. Renvoie le y sous l'en-tête.
    pub fn head(&mut self, b: R, title: &str, sub: &str) -> f32 {
        let w = self.c.g.measure(title, Font::Title, 20.);
        self.c.text(title, r(b.x, b.y, b.w, 32.), Font::Title, 20., self.t.ink, Al::L);
        self.c.text(sub, r(b.x + w + 10., b.y + 3., b.w - w - 10., 28.), Font::Text, 13., self.t.muted, Al::L);
        b.y + 32. + S3
    }
    pub fn section(&mut self, x: f32, y: f32, w: f32, title: &str) -> f32 {
        self.c.text(title, r(x, y, w, 20.), Font::Strong, 13., self.t.muted, Al::L);
        y + 20. + S2
    }
    /// Carte : surface claire sur le fond pêche.
    pub fn card(&mut self, b: R) { self.c.rect(b, R_CARD, self.t.surface) }
    pub fn filet(&mut self, x: f32, y: f32, w: f32) { self.c.line((x, y), (x + w, y), self.t.line, 1.) }

    /// Fond de ligne au survol.
    pub fn row_bg(&mut self, k: u64, b: R, on: bool) -> f32 {
        let hot = self.hot(b);
        let h = self.ease(k, if on { 1. } else if hot { 0.55 } else { 0. });
        self.c.rect(b, R_CTL, self.t.accent_soft.a(h));
        h
    }
    /// Ligne de réglage : libellé, aide, et place à droite pour la commande (renvoie sa boîte).
    pub fn setting(&mut self, b: R, label: &str, help: &str, cw: f32) -> R {
        let tw = b.w - cw - S4 * 2. - S3;
        if help.is_empty() {
            self.c.text(label, r(b.x + S4, b.y, tw, b.h), Font::Strong, 14., self.t.ink, Al::L);
        } else {
            self.c.text(label, r(b.x + S4, b.y + b.h / 2. - 19., tw, 20.), Font::Strong, 14., self.t.ink, Al::L);
            self.c.text(help, r(b.x + S4, b.y + b.h / 2. + 1., tw, 18.), Font::Text, 12.5, self.t.muted, Al::L);
        }
        r(b.right() - S4 - cw, b.y, cw, b.h)
    }
    pub fn toggle(&mut self, right: f32, cy: f32, on: bool, k: &str, act: Act) {
        let b = r(right - 40., cy - 12., 40., 24.);
        let v = self.spring(key(k, 1), if on { 1. } else { 0. }, 30., 0.35);
        let t = self.t;
        self.c.rect(b, 12., t.sunk.mix(t.accent, v.clamp(0., 1.)));
        if v < 0.98 { self.c.stroke(b.pad(0.5, 0.5), 11.5, t.muted.a(0.7 * (1. - v.clamp(0., 1.))), 1.); }
        self.c.circle(b.x + 12. + 16. * v, cy, 8.5, if on { t.on_accent } else { t.surface.mix(t.ink, if t.dark { 0.5 } else { 0. }) });
        self.hit(b.pad(-6., -8.), act);
    }
    /// Choix côte à côte.
    pub fn segments(&mut self, b: R, k: &str, items: &[(&str, Option<char>)], cur: usize, act: impl Fn(usize) -> Act) {
        let t = self.t;
        self.c.rect(b, R_CTL, t.sunk);
        let w = (b.w - 6.) / items.len() as f32;
        let x = self.spring(key(k, 0), cur as f32, 30., 0.2);
        self.c.rect(r(b.x + 3. + w * x, b.y + 3., w, b.h - 6.), R_CTL - 3., t.surface.mix(t.accent_soft, if t.dark { 0.8 } else { 0. }));
        for (i, (l, ic)) in items.iter().enumerate() {
            let c = r(b.x + 3. + w * i as f32, b.y + 3., w, b.h - 6.);
            let col = if i == cur || self.hot(c) { t.ink } else { t.muted };
            let tw = self.c.g.measure(l, Font::Strong, 13.);
            let iw = if ic.is_some() { 22. } else { 0. };
            let x0 = c.cx() - (tw + iw) / 2.;
            if let Some(ic) = ic { self.c.icon(*ic, x0 + 8., c.cy(), 16., col); }
            self.c.text(l, r(x0 + iw, c.y, tw + 2., c.h), Font::Strong, 13., col, Al::L);
            self.hit(c, act(i));
        }
    }
    pub fn slider(&mut self, b: R, v: f32, id: Sl) {
        let t = self.t;
        let hot = self.hot(b);
        let h = self.ease(key("sl", id.into()), if hot { 1. } else { 0. });
        let tr = r(b.x, b.cy() - 3., b.w, 6.);
        self.c.rect(tr, 3., t.sunk);
        self.c.rect(r(tr.x, tr.y, (tr.w * v).max(6.), 6.), 3., t.accent);
        self.c.circle(tr.x + 8. + (tr.w - 16.) * v, b.cy(), 7. + 1.5 * h, t.accent);
        self.c.circle(tr.x + 8. + (tr.w - 16.) * v, b.cy(), 3., t.on_accent);
        self.hit(b, Act::Slide(id));
    }
    pub fn bar(&mut self, b: R, v: f32, c: C) {
        self.c.rect(b, b.h / 2., self.t.sunk);
        if v > 0.004 { self.c.rect(r(b.x, b.y, (b.w * v.clamp(0., 1.)).max(b.h), b.h), b.h / 2., c); }
    }
    pub fn check(&mut self, x: f32, cy: f32, on: bool, k: u64, act: Act) {
        let b = r(x, cy - 10., 20., 20.);
        let v = self.spring(k, if on { 1. } else { 0. }, 34., 0.4);
        let t = self.t;
        let hot = self.hot(b.pad(-6., -6.));
        self.c.stroke(b, R_XS, if hot { t.accent } else { t.muted.a(0.6) }, 1.6);
        if v > 0.01 {
            self.c.rect(b.zoom(v), R_XS, t.accent);
            self.c.with(v, (b.cx(), b.cy()), (0., 0.), |c| c.glyph(icons::CHECK, b.cx(), b.cy(), 13., t.on_accent, Font::Icon));
        }
        self.hit(b.pad(-6., -6.), act);
    }
    /// Pastille « ! » ou « !! », détourée sur son fond `on`.
    pub fn prio(&mut self, cx: f32, cy: f32, n: u8, on: C) {
        if n == 0 { return; }
        let ((bg, ink), w) = (theme::prio(n), if n > 1 { 17. } else { 13. });
        let b = r(cx - w / 2., cy - 6.5, w, 13.);
        self.c.rect(b.pad(-1.5, -1.5), 8., on);
        self.c.rect(b, 6.5, bg);
        self.c.text(if n > 1 { "!!" } else { "!" }, b, Font::Strong, 10.5, ink, Al::M);
    }
    pub fn field(&mut self, b: R, icon: Option<char>, e: &Edit, focus: bool, hint: &str, id: Field) {
        let t = self.t;
        let f = self.ease(key("fd", id as usize), if focus { 1. } else { 0. });
        self.c.rect(b, R_CTL, t.surface);
        self.c.stroke(b, R_CTL, t.line.mix(t.accent, f), 1. + 0.6 * f);
        let mut x = b.x + S3;
        if let Some(i) = icon { self.c.icon(i, x + 9., b.cy(), 18., t.muted); x += 26.; }
        let area = r(x, b.y, b.right() - S3 - x, b.h);
        if e.text.is_empty() {
            self.c.text(hint, area, Font::Text, 14., t.muted.a(0.85), Al::L);
            if focus { self.c.rect(r(x - 1., b.cy() - 9., 1.6, 18.), 0.8, t.accent); }
        } else {
            let before = |n: usize| -> String { e.text.chars().take(n).collect() };
            let w = |c: &Canvas, n| c.g.measure(&before(n), Font::Text, 14.);
            let cx = w(self.c, e.caret);
            let shift = (cx - area.w + 4.).max(0.);
            let (s0, s1) = (e.caret.min(e.anchor), e.caret.max(e.anchor));
            let (a, z) = (w(self.c, s0), w(self.c, s1));
            self.c.clip(area, |c| {
                if s1 > s0 && focus { c.rect(r(area.x + a - shift, area.cy() - 10., z - a, 20.), 4., t.accent_soft); }
                c.text(&e.text, r(area.x - shift, area.y, 4000., area.h), Font::Text, 14., t.ink, Al::L);
                if focus { c.rect(r(area.x + cx - shift, area.cy() - 9., 1.6, 18.), 0.8, t.accent); }
            });
        }
        self.hit(b, Act::Focus(id));
    }
    /// Éditeur sur plusieurs lignes. Le clic et le clavier passent par `control` avec la même mise en page.
    pub fn area(&mut self, b: R, e: &Edit, focus: bool, hint: &str, id: Field) {
        let t = self.t;
        self.c.rect(b, R_CARD, t.surface);
        let g = self.c.g.clone();
        let Some(l) = g.long(&e.text, NOTE, b.w - 2. * S4) else { return };
        let h = l.height() + 2. * S3;
        let k = key("area", 0);
        // le défilement suit le curseur quand il bouge
        let (cx, cy, ch) = l.caret(e.caret);
        let moved = self.m.scroll.insert(key("caret", 0), (e.caret as f32, e.len() as f32)) != Some((e.caret as f32, e.len() as f32));
        let s = self.m.scroll.entry(k).or_default();
        if moved { s.0 = s.0.clamp((cy + ch + 2. * S3 - b.h).max(0.), cy.max(0.)); }
        self.scroll("area", b, h, |ui, y| {
            let o = (b.x + S4, y + S3);
            if e.text.is_empty() { ui.c.para(hint, r(o.0, o.1, b.w - 2. * S4, 60.), Font::Text, NOTE, t.muted.a(0.85)); }
            ui.c.long(&l, o, t.ink, e.sel(), t.accent_soft);
            if focus { ui.c.rect(r(o.0 + cx - 0.8, o.1 + cy, 1.6, ch), 0.8, t.accent); }
            ui.hit(b, Act::Focus(id));
        });
    }
    /// Zone qui défile. `h` : hauteur du contenu ; `f` reçoit le décalage vertical.
    pub fn scroll(&mut self, k: &str, b: R, h: f32, f: impl FnOnce(&mut Ui, f32)) {
        let id = key(k, 0);
        let max = (h - b.h).max(0.);
        let to = self.m.scroll.entry(id).or_default();
        to.1 = max;
        to.0 = to.0.clamp(0., max);
        let to = to.0;
        // clé à part : une ligne survolée peut porter le même nom
        let y = self.spring(key(k, 1 << 20), to, 26., 0.);
        self.c.clip_push(b);
        let old = self.clip.replace(b);
        f(self, b.y - y);
        self.clip = old;
        self.c.clip_pop();
        if max > 1. {
            let th = (b.h * b.h / h).max(28.);
            let ty = b.y + (b.h - th) * (y / max);
            self.c.rect(r(b.right() - 4., ty, 4., th), 2., self.t.muted.a(0.35));
        }
        self.hits.push(Hit { r: b, act: Act::Scroll(id), tip: String::new() });
    }
    pub fn empty(&mut self, b: R, icon: char, title: &str, sub: &str) {
        let t = self.t;
        self.c.icon(icon, b.cx(), b.cy() - 26., 40., t.accent);
        self.c.text(title, r(b.x, b.cy() + 6., b.w, 22.), Font::Strong, 14., t.ink, Al::M);
        self.c.text(sub, r(b.x, b.cy() + 27., b.w, 20.), Font::Text, 13., t.muted, Al::M);
    }
}

/// Champ de texte : contenu, curseur et sélection, en caractères.
#[derive(Clone, Default, Debug)]
pub struct Edit { pub text: String, pub caret: usize, pub anchor: usize, /// Plusieurs lignes.
    pub multi: bool, past: Vec<(String, usize)>, next: Vec<(String, usize)>, /// Frappe en cours : une seule étape pour tout un mot.
    run: bool }
impl Edit {
    pub fn lines() -> Edit { Edit { multi: true, ..Default::default() } }
    /// Mot de passe : des points à la place du texte.
    pub fn hidden(&self) -> Edit { Edit { text: "•".repeat(self.len()), caret: self.caret, anchor: self.anchor, ..Default::default() } }
    pub fn set(&mut self, s: &str) { (self.past, self.next, self.run) = (vec![], vec![], false); self.text = s.into(); self.caret = s.chars().count(); self.anchor = self.caret; }
    pub fn clear(&mut self) { self.set("") }
    pub fn len(&self) -> usize { self.text.chars().count() }
    fn cut(&mut self, a: usize, b: usize) {
        self.text = self.text.chars().take(a).chain(self.text.chars().skip(b)).collect();
        self.caret = a;
        self.anchor = a;
    }
    /// Retient l'état avant une modification.
    fn keep(&mut self) {
        self.next.clear();
        self.past.push((self.text.clone(), self.caret));
        if self.past.len() > 100 { self.past.remove(0); }
    }
    pub fn undo(&mut self) { self.swap(true) }
    pub fn redo(&mut self) { self.swap(false) }
    fn swap(&mut self, back: bool) {
        let (from, to) = if back { (&mut self.past, &mut self.next) } else { (&mut self.next, &mut self.past) };
        let Some((t, c)) = from.pop() else { return };
        to.push((std::mem::replace(&mut self.text, t), self.caret));
        (self.caret, self.anchor, self.run) = (c, c, false);
    }
    /// Curseur posé en `n` ; `select` garde l'autre bout de la sélection.
    pub fn put(&mut self, n: usize, select: bool) { self.caret = n.min(self.len()); if !select { self.anchor = self.caret; } self.run = false; }
    pub fn sel(&self) -> (usize, usize) { (self.caret.min(self.anchor), self.caret.max(self.anchor)) }
    pub fn selected(&self) -> String { let (a, b) = self.sel(); self.text.chars().skip(a).take(b - a).collect() }
    pub fn insert(&mut self, s: &str) {
        let (a, b) = self.sel();
        let multi = self.multi;
        let s: String = s.chars().filter(|c| !c.is_control() || (multi && matches!(c, '\n' | '\t'))).collect();
        let one = a == b && s.chars().count() == 1 && !s.starts_with(char::is_whitespace);
        if !(one && self.run) { self.keep(); }
        self.run = one;
        self.cut(a, b);
        self.text = self.text.chars().take(a).chain(s.chars()).chain(self.text.chars().skip(a)).collect();
        self.caret = a + s.chars().count();
        self.anchor = self.caret;
    }
    fn word(&self, from: usize, dir: i32) -> usize {
        let t: Vec<char> = self.text.chars().collect();
        let mut i = from as i32;
        let at = |i: i32| t.get(if dir < 0 { i - 1 } else { i } as usize).copied();
        while at(i).is_some_and(|c| c.is_whitespace()) { i += dir; }
        while at(i).is_some_and(|c| !c.is_whitespace()) { i += dir; }
        i.clamp(0, t.len() as i32) as usize
    }
    pub fn back(&mut self, word: bool) {
        self.keep();
        self.run = false;
        let (a, b) = self.sel();
        if a != b { self.cut(a, b) } else if a > 0 { let s = if word { self.word(a, -1) } else { a - 1 }; self.cut(s, a) }
    }
    pub fn del(&mut self, word: bool) {
        self.keep();
        self.run = false;
        let (a, b) = self.sel();
        if a != b { self.cut(a, b) } else if a < self.len() { let e = if word { self.word(a, 1) } else { a + 1 }; self.cut(a, e) }
    }
    pub fn go(&mut self, dir: i32, word: bool, select: bool) {
        let (a, b) = self.sel();
        self.caret = if a != b && !select { if dir < 0 { a } else { b } } else if word { self.word(self.caret, dir) } else { (self.caret as i32 + dir).clamp(0, self.len() as i32) as usize };
        if !select { self.anchor = self.caret; }
    }
    pub fn end(&mut self, last: bool, select: bool) { self.caret = if last { self.len() } else { 0 }; if !select { self.anchor = self.caret; } }
    pub fn all(&mut self) { self.anchor = 0; self.caret = self.len(); }
}

#[cfg(test)]
mod tests {
    use super::Edit;
    #[test]
    fn champ_de_texte() {
        let mut e = Edit::default();
        e.insert("été à la mer");
        e.back(true);
        assert_eq!(e.text, "été à la ");
        e.end(false, false);
        e.go(1, true, true);
        assert_eq!(e.selected(), "été");
        e.insert("hiver\n");
        assert_eq!((e.text.as_str(), e.caret), ("hiver à la ", 5));
        e.undo();
        assert_eq!(e.text, "été à la ");
        e.redo();
        assert_eq!(e.text, "hiver à la ");
        for c in ["o", "k"] { e.insert(c); }
        e.undo();
        assert_eq!(e.text, "hiver à la ", "un mot = une étape");
        e.all();
        e.back(false);
        assert_eq!(e.len(), 0);
    }
}
