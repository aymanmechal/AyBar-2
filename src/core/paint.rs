//! Dessin des notes : une image en mémoire, des traits lissés, un pot de peinture et l'historique.
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tool { Brush, Eraser, Fill, Pick, Line, Rect, Ellipse }
/// Crayon choisi : il reste le même d'un dessin à l'autre.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pen { pub tool: Tool, pub color: u32, pub size: usize }
pub const SIZES: [f32; 3] = [4., 12., 32.];
const WHITE: u32 = 0xFFFF_FFFF;
const UNDO: usize = 40;
type P = (f32, f32);
/// Image gardée pour revenir en arrière : suites de pixels identiques, bien plus petites qu'une copie.
type Packed = Vec<(u32, u32)>;
struct Stroke { pen: Pen, base: Vec<u32>, /// Part de couleur posée par ce trait, pixel par pixel.
    ink: Vec<u8>, from: P, last: P }
/// Pixels 0xAARRGGBB, toujours opaques.
pub struct Paint { pub w: usize, pub h: usize, pub px: Vec<u32>, past: Vec<Packed>, next: Vec<Packed>, stroke: Option<Stroke> }

fn pack(px: &[u32]) -> Packed { let mut o: Packed = vec![]; for p in px { match o.last_mut() { Some(l) if l.0 == *p => l.1 += 1, _ => o.push((*p, 1)) } } o }
fn unpack(p: &Packed) -> Vec<u32> { p.iter().flat_map(|(c, n)| std::iter::repeat_n(*c, *n as usize)).collect() }
fn mix(a: u32, b: u32, k: u8) -> u32 { let k = k as u32; [0, 8, 16].iter().fold(0xFF00_0000, |o, s| o | (((a >> s & 255) * (255 - k) + (b >> s & 255) * k + 127) / 255) << s) }
fn gap(a: u32, b: u32) -> u32 { [0, 8, 16].iter().map(|s| (a >> s & 255).abs_diff(b >> s & 255)).sum() }

impl Paint {
    pub fn blank() -> Paint { Paint::new(744, 520, vec![WHITE; 744 * 520]) }
    pub fn new(w: usize, h: usize, px: Vec<u32>) -> Paint { Paint { w, h, px, past: vec![], next: vec![], stroke: None } }
    /// Pixels BGRA prémultipliés, posés sur du blanc.
    pub fn from_bgra(w: usize, h: usize, b: &[u8]) -> Paint {
        Paint::new(w, h, b.chunks_exact(4).map(|p| { let a = 255 - p[3]; 0xFF00_0000 | (p[2].saturating_add(a) as u32) << 16 | (p[1].saturating_add(a) as u32) << 8 | p[0].saturating_add(a) as u32 }).collect())
    }
    pub fn bgra(&self) -> Vec<u8> { self.px.iter().flat_map(|p| p.to_le_bytes()).collect() }
    pub fn can(&self) -> (bool, bool) { (!self.past.is_empty(), !self.next.is_empty()) }
    fn keep(&mut self, was: Packed) { self.past.push(was); self.next.clear(); if self.past.len() > UNDO { self.past.remove(0); } }
    pub fn undo(&mut self, back: bool) -> bool {
        if self.stroke.is_some() { return false; }
        let Some(p) = (if back { self.past.pop() } else { self.next.pop() }) else { return false };
        let now = pack(&self.px);
        self.px = unpack(&p);
        if back { self.next.push(now) } else { self.past.push(now) }
        true
    }
    pub fn wipe(&mut self) -> bool { if self.px.iter().all(|p| *p == WHITE) { return false; } let was = pack(&self.px); self.px.fill(WHITE); self.keep(was); true }
    pub fn at(&self, p: P) -> u32 { self.px[(p.1.max(0.) as usize).min(self.h - 1) * self.w + (p.0.max(0.) as usize).min(self.w - 1)] }
    /// Vrai si l'image a changé.
    pub fn down(&mut self, pen: Pen, p: P) -> bool {
        match pen.tool {
            Tool::Pick => false,
            Tool::Fill => self.fill(p, pen.color),
            _ => {
                self.stroke = Some(Stroke { pen, base: self.px.clone(), ink: vec![0; self.px.len()], from: p, last: p });
                if matches!(pen.tool, Tool::Brush | Tool::Eraser) { self.trace(p, p); }
                true
            }
        }
    }
    /// `even` : trait à 45°, carré ou cercle.
    pub fn go(&mut self, p: P, even: bool) {
        let Some(s) = &mut self.stroke else { return };
        let (a, last) = (s.from, std::mem::replace(&mut s.last, p));
        if matches!(s.pen.tool, Tool::Brush | Tool::Eraser) { self.trace(last, p); return; }
        self.px.copy_from_slice(&s.base);
        s.ink.fill(0);
        let tool = s.pen.tool;
        let (mut x, mut y) = (p.0 - a.0, p.1 - a.1);
        if even && tool == Tool::Line { let (g, l) = ((y.atan2(x) / (PI / 4.)).round() * PI / 4., x.hypot(y)); (x, y) = (g.cos() * l, g.sin() * l); }
        else if even { let m = x.abs().max(y.abs()); (x, y) = (m.copysign(x), m.copysign(y)); }
        let b = (a.0 + x, a.1 + y);
        match tool {
            Tool::Line => self.trace(a, b),
            Tool::Rect => for (p, q) in [(a, (b.0, a.1)), ((b.0, a.1), b), (b, (a.0, b.1)), ((a.0, b.1), a)] { self.trace(p, q); },
            _ => {
                let n = ((x.abs() + y.abs()) / 6.).clamp(24., 240.) as usize;
                let pt = |i: usize| { let g = i as f32 / n as f32 * TAU; (a.0 + x / 2. * (1. + g.cos()), a.1 + y / 2. * (1. + g.sin())) };
                for i in 0..n { self.trace(pt(i), pt(i + 1)); }
            }
        }
    }
    /// Fin du trait. Faux si rien n'a été dessiné.
    pub fn up(&mut self) -> bool {
        let Some(s) = self.stroke.take() else { return false };
        if s.base == self.px { return false; }
        self.keep(pack(&s.base));
        true
    }
    fn trace(&mut self, a: P, b: P) {
        let Some(s) = &mut self.stroke else { return };
        let rad = SIZES[s.pen.size.min(2)] / 2. * if s.pen.tool == Tool::Eraser { 2. } else { 1. };
        let color = if s.pen.tool == Tool::Eraser { WHITE } else { s.pen.color | 0xFF00_0000 };
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let len = dx * dx + dy * dy;
        let side = |lo: f32, hi: f32, n: usize| (lo - rad - 1.).max(0.) as usize..((hi + rad + 2.).max(0.) as usize).min(n);
        for y in side(a.1.min(b.1), a.1.max(b.1), self.h) {
            for x in side(a.0.min(b.0), a.0.max(b.0), self.w) {
                let (px, py) = (x as f32 + 0.5 - a.0, y as f32 + 0.5 - a.1);
                let t = if len > 0. { ((px * dx + py * dy) / len).clamp(0., 1.) } else { 0. };
                let k = ((rad + 0.5 - (px - t * dx).hypot(py - t * dy)).clamp(0., 1.) * 255.) as u8;
                let i = y * self.w + x;
                if k > s.ink[i] { s.ink[i] = k; self.px[i] = mix(s.base[i], color, k); }
            }
        }
    }
    /// Remplit la zone de couleur proche, plus un pixel autour pour couvrir le bord adouci des traits.
    fn fill(&mut self, p: P, color: u32) -> bool {
        let (w, h, color, was) = (self.w, self.h, color | 0xFF00_0000, self.at(p));
        if was == color { return false; }
        let old = pack(&self.px);
        let mut seen = vec![false; w * h];
        let mut todo = vec![(p.1.max(0.) as usize).min(h - 1) * w + (p.0.max(0.) as usize).min(w - 1)];
        while let Some(i) = todo.pop() {
            if seen[i] || gap(self.px[i], was) > 192 { continue; }
            seen[i] = true;
            let x = i % w;
            if x > 0 { todo.push(i - 1); }
            if x + 1 < w { todo.push(i + 1); }
            if i >= w { todo.push(i - w); }
            if i + w < w * h { todo.push(i + w); }
        }
        for i in (0..w * h).filter(|i| seen[*i]) {
            let x = i % w;
            self.px[i] = color;
            if x > 0 { self.px[i - 1] = color; }
            if x + 1 < w { self.px[i + 1] = color; }
            if i >= w { self.px[i - w] = color; }
            if i + w < w * h { self.px[i + w] = color; }
        }
        self.keep(old);
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dessin() {
        let pen = |tool| Pen { tool, color: 0x141414, size: 0 };
        let mut p = Paint::blank();
        assert!(!p.wipe());
        p.down(pen(Tool::Rect), (100., 100.));
        p.go((160., 130.), true);
        assert!(p.up());
        assert_eq!((p.at((100., 150.)), p.at((160., 160.)), p.at((130., 130.))), (0xFF141414, 0xFF141414, WHITE), "carré avec Maj");
        assert!(p.down(Pen { color: 0xFF0000, ..pen(Tool::Fill) }, (130., 130.)));
        assert_eq!((p.at((130., 110.)), p.at((50., 50.))), (0xFFFF0000, WHITE), "le pot reste dans le carré");
        p.down(pen(Tool::Eraser), (130., 130.));
        assert!(p.up() && p.at((130., 130.)) == WHITE);
        assert!(p.undo(true) && p.at((130., 130.)) == 0xFFFF0000);
        assert!(p.undo(true) && p.undo(true) && !p.undo(true) && p.px.iter().all(|c| *c == WHITE));
        assert!(p.undo(false) && p.at((100., 150.)) == 0xFF141414);
        // un trait hors de l'image ne casse rien ; rien dessiné, rien à annuler
        p.down(pen(Tool::Brush), (-50., -50.));
        p.go((-20., 900.), false);
        assert!(!p.up());
        assert_eq!(Paint::from_bgra(1, 2, &[0, 0, 0, 0, 10, 20, 30, 255]).px, vec![WHITE, 0xFF1E140A]);
    }
}
