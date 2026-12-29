//! Jetons de la DA « Ay » (ma-da/DA.md) : la seule source de couleurs, d'espacements et de rayons.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct C(pub f32, pub f32, pub f32, pub f32);

pub const fn hex(v: u32) -> C {
    C(((v >> 16) & 255) as f32 / 255., ((v >> 8) & 255) as f32 / 255., (v & 255) as f32 / 255., 1.)
}
pub fn parse(s: &str) -> Option<C> {
    let s = s.strip_prefix('#')?;
    if s.len() != 6 { return None; }
    u32::from_str_radix(s, 16).ok().map(hex)
}
impl C {
    pub const fn a(self, a: f32) -> C { C(self.0, self.1, self.2, self.3 * a) }
    pub fn mix(self, o: C, t: f32) -> C {
        let l = |a: f32, b: f32| a + (b - a) * t;
        C(l(self.0, o.0), l(self.1, o.1), l(self.2, o.2), l(self.3, o.3))
    }
    pub fn luma(self) -> f32 {
        let f = |x: f32| if x <= 0.03928 { x / 12.92 } else { ((x + 0.055) / 1.055).powf(2.4) };
        0.2126 * f(self.0) + 0.7152 * f(self.1) + 0.0722 * f(self.2)
    }
    pub fn contrast(self, o: C) -> f32 {
        let (a, b) = (self.luma(), o.luma());
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }
    pub fn to_hex(self) -> String {
        let f = |x: f32| (x * 255.).round() as u8;
        format!("#{:02x}{:02x}{:02x}", f(self.0), f(self.1), f(self.2))
    }
}
pub fn hsl(h: f32, s: f32, l: f32) -> C {
    let f = |n: f32| {
        let k = (n + h * 12.) % 12.;
        l - s * l.min(1. - l) * (-1f32).max((k - 3.).min(9. - k).min(1.))
    };
    C(f(0.), f(8.), f(4.), 1.)
}

/// Espacements (base 4) et rayons.
pub const S1: f32 = 4.;
pub const S2: f32 = 8.;
pub const S3: f32 = 12.;
pub const S4: f32 = 16.;
/// Taille du texte des notes.
pub const NOTE: f32 = 14.5;
pub const R_XS: f32 = 6.;
pub const R_CTL: f32 = 10.;
pub const R_CARD: f32 = 12.;
pub const R_WIN: f32 = 18.;

#[derive(Clone, Copy)]
pub struct Theme {
    pub dark: bool,
    pub bg: C, pub surface: C, pub sunk: C, pub line: C, pub ink: C, pub muted: C,
    pub accent: C, pub accent_ink: C, pub on_accent: C, pub accent_soft: C,
    pub mint: C, pub danger: C, pub warn: C,
    pub shadow: C,
}

/// Priorité d'une tâche : fond et signe. Jaune : importante, rouge : urgente ; les mêmes en clair et en sombre.
pub fn prio(n: u8) -> (C, C) { if n > 1 { (hex(0xD42A2A), hex(0xFFF6EF)) } else { (hex(0xFFC83D), hex(0x2B1B14)) } }

/// Accents de la DA (section 10), plus la couleur du fond d'écran.
pub const ACCENTS: [(&str, &str); 4] = [("corail", "Corail"), ("framboise", "Framboise"), ("menthe", "Menthe"), ("fond", "Fond d'écran")];

pub fn theme(dark: bool, accent: &str, wall: Option<C>) -> Theme {
    let mut t = if dark {
        Theme {
            dark, bg: hex(0x1C1512), surface: hex(0x261D18), sunk: hex(0x17110E), line: hex(0x3A2C25), ink: hex(0xF4E9DE), muted: hex(0xB5A193),
            accent: hex(0xFF7650), accent_ink: hex(0xFF9A7A), on_accent: hex(0x2A1004), accent_soft: hex(0x4A2519),
            mint: hex(0x5FD3A6), danger: hex(0xFF7D9C), warn: hex(0xF2B544), shadow: C(0., 0., 0., 0.5),
        }
    } else {
        Theme {
            dark, bg: hex(0xFBE2D3), surface: hex(0xFFF6EF), sunk: hex(0xF6D3C0), line: hex(0xF0CDB9), ink: hex(0x2B1B14), muted: hex(0x6E5246),
            accent: hex(0xFF6B45), accent_ink: hex(0xA4381A), on_accent: hex(0x2A1004), accent_soft: hex(0xFFD2BF),
            mint: hex(0x1A6B4F), danger: hex(0xB4234F), warn: hex(0x8A5A00), shadow: C(120. / 255., 50. / 255., 20. / 255., 0.30),
        }
    };
    let own = match accent {
        "framboise" => Some((if dark { hex(0xFF7D9C) } else { hex(0xF0587F) }, if dark { hex(0xFF9DB4) } else { hex(0xB4234F) })),
        "menthe" => Some((hex(0x5FD3A6), if dark { hex(0x5FD3A6) } else { hex(0x1A6B4F) })),
        "fond" => wall.map(|w| {
            // éclairci pour porter un texte foncé, foncé (ou éclairci) pour servir de texte
            let (mut fill, mut ink) = (w, w);
            while fill.contrast(t.on_accent) < 5. { fill = fill.mix(hex(0xFFFFFF), 0.08); }
            while ink.contrast(t.bg) < 4.6 { ink = ink.mix(if dark { hex(0xFFFFFF) } else { hex(0x000000) }, 0.08); }
            (fill, ink)
        }),
        _ => None,
    };
    if let Some((fill, ink)) = own {
        t.accent = fill;
        t.accent_ink = ink;
        t.accent_soft = t.surface.mix(fill, if dark { 0.24 } else { 0.32 });
    }
    t
}

/// Couleurs de dossiers. La dernière case du sélecteur ouvre la teinte libre.
pub const FOLDERS: [(u32, &str); 23] = [
    (0xFF6B45, "Corail"), (0xE5484D, "Rouge"), (0xE2335F, "Framboise"), (0xF272A8, "Rose"), (0xC544C0, "Magenta"), (0x9B5DE5, "Violet"),
    (0x6A5CF0, "Indigo"), (0x3478F6, "Bleu"), (0x3FA9F5, "Azur"), (0x2BC4D9, "Cyan"), (0x1FB5A3, "Turquoise"), (0x5FD3A6, "Menthe"),
    (0x36B25B, "Vert"), (0x9CC93B, "Anis"), (0x8A9A3B, "Olive"), (0xF7D348, "Jaune"), (0xF2A93A, "Ambre"), (0xF5822A, "Orange"),
    (0xA0623F, "Brun"), (0xD2B08F, "Sable"), (0xFFB59E, "Pêche"), (0x8E8A86, "Gris"), (0x4A3A33, "Encre"),
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn contrastes_aa() {
        for dark in [false, true] {
            for (a, _) in ACCENTS {
                for wall in [hex(0x102A80), hex(0xF2E33A), hex(0x808080)] {
                    let t = theme(dark, a, Some(wall));
                    for bg in [t.bg, t.surface] {
                        assert!(t.ink.contrast(bg) > 4.5 && t.muted.contrast(bg) > 4.5, "{a} {dark}");
                        assert!(t.accent_ink.contrast(bg) > 4.4, "{a} {dark} {:?}", t.accent_ink.contrast(bg));
                    }
                    assert!(t.accent.contrast(t.on_accent) > 4.5, "{a} {dark}");
                }
            }
        }
    }
    #[test]
    fn couleurs() {
        assert_eq!(parse("#ff6b45").unwrap().to_hex(), "#ff6b45");
        assert_eq!(hsl(0., 1., 0.5).to_hex(), "#ff0000");
        assert!(parse("rouge").is_none());
    }
}
