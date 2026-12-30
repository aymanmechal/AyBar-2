//! Dessin : Direct2D en mode logiciel dans une image en mémoire. La même image va à l'écran (UpdateLayeredWindow) ou dans un
//! PNG (captures sans fenêtre). Pas de carte graphique utilisée : rien à partager avec un jeu, et peu de mémoire.
use super::theme::C;
use std::{cell::RefCell, collections::HashMap, rc::Rc};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::{Direct2D::Common::*, Direct2D::*, DirectWrite::*, Dxgi::Common::*, Gdi::*};
use windows_numerics::{Matrix3x2, Vector2};

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct R { pub x: f32, pub y: f32, pub w: f32, pub h: f32 }
pub const fn r(x: f32, y: f32, w: f32, h: f32) -> R { R { x, y, w, h } }
impl R {
    pub fn has(&self, (x, y): (f32, f32)) -> bool { x >= self.x && y >= self.y && x < self.right() && y < self.bottom() }
    pub fn right(&self) -> f32 { self.x + self.w }
    pub fn bottom(&self) -> f32 { self.y + self.h }
    pub fn cx(&self) -> f32 { self.x + self.w / 2. }
    pub fn cy(&self) -> f32 { self.y + self.h / 2. }
    pub fn pad(&self, x: f32, y: f32) -> R { r(self.x + x, self.y + y, self.w - 2. * x, self.h - 2. * y) }
    /// Même centre, agrandi de `k`.
    pub fn zoom(&self, k: f32) -> R { r(self.cx() - self.w * k / 2., self.cy() - self.h * k / 2., self.w * k, self.h * k) }
    fn d2d(&self) -> D2D_RECT_F { D2D_RECT_F { left: self.x, top: self.y, right: self.right(), bottom: self.bottom() } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Font { Title, Text, Strong, Icon, Fill }
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Al { L, M, R }

/// Réduit une image à `w` × `h`, nette et sans crénelage : filtre de Catmull-Rom élargi à la réduction, en deux passes.
pub fn resize(px: &[u8], (sw, sh): (u32, u32), (w, h): (u32, u32)) -> Vec<u8> {
    let taps = |from: u32, to: u32| -> Vec<(usize, Vec<f32>)> {
        let k = from as f32 / to as f32;
        (0..to).map(|i| {
            let c = (i as f32 + 0.5) * k - 0.5;
            let (a, b) = ((c - 2. * k).ceil().max(0.) as usize, ((c + 2. * k).floor() as usize).min(from as usize - 1));
            let l: Vec<f32> = (a..=b).map(|j| { let x = (j as f32 - c).abs() / k; if x < 1. { 1.5 * x * x * x - 2.5 * x * x + 1. } else { -0.5 * x * x * x + 2.5 * x * x - 4. * x + 2. } }).collect();
            let s: f32 = l.iter().sum();
            (a, l.into_iter().map(|v| v / s).collect())
        }).collect()
    };
    let (tx, ty) = (taps(sw, w), taps(sh, h));
    let mut mid = Vec::with_capacity((w * sh) as usize);
    for row in px.chunks_exact(sw as usize * 4) { for (a, l) in &tx {
        let mut c = [0f32; 4];
        for (p, k) in row[a * 4..].chunks_exact(4).zip(l) { for n in 0..4 { c[n] += p[n] as f32 * k; } }
        mid.push(c);
    } }
    let mut o = Vec::with_capacity((w * h * 4) as usize);
    for (a, l) in &ty { for x in 0..w as usize {
        let mut c = [0f32; 4];
        for (j, k) in l.iter().enumerate() { let p = mid[(a + j) * w as usize + x]; for n in 0..4 { c[n] += p[n] * k; } }
        let al = c[3].round().clamp(0., 255.);
        o.extend([c[0].round().clamp(0., al) as u8, c[1].round().clamp(0., al) as u8, c[2].round().clamp(0., al) as u8, al as u8]);
    } }
    o
}
/// Image BGRA prémultipliée (icône, pochette).
pub struct Img { pub id: u64, pub w: u32, pub h: u32, pub px: Vec<u8> }
impl Img {
    /// Icône presque toute blanche ou toute noire : (blanche, noire). Invisible sur un fond de la même teinte.
    pub fn flat(&self) -> (bool, bool) {
        let (mut n, mut w, mut b) = (0, 0, 0);
        for p in self.px.chunks_exact(4).filter(|p| p[3] > 128) { let v = (p[0] as u32 + p[1] as u32 + p[2] as u32) * 255 / (3 * p[3] as u32); n += 1; w += (v > 225) as u32; b += (v < 40) as u32; }
        (n > 0 && w * 10 > n * 8, n > 0 && b * 10 > n * 8)
    }
    pub fn new(w: u32, h: u32, px: Vec<u8>) -> Rc<Img> {
        thread_local!(static N: RefCell<u64> = const { RefCell::new(0) });
        Rc::new(Img { id: N.with_borrow_mut(|n| { *n += 1; *n }), w, h, px })
    }
}

pub struct Gfx { d2d: ID2D1Factory, dw: IDWriteFactory5, fonts: IDWriteFontCollection1, fmts: RefCell<HashMap<(Font, u32, Al, bool), IDWriteTextFormat>>, round: ID2D1StrokeStyle, /// Lissage du texte, et des icônes (jamais calées sur les pixels : leurs courbes restent rondes).
    smooth: [IDWriteRenderingParams3; 2] }
impl Gfx {
    pub fn new() -> Result<Rc<Gfx>> {
        unsafe {
            let d2d: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let dw: IDWriteFactory5 = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            let ld = dw.CreateInMemoryFontFileLoader()?;
            dw.RegisterFontFileLoader(&ld)?;
            let set = dw.CreateFontSetBuilder()?;
            let files: [&'static [u8]; 5] = [
                include_bytes!("../../assets/AyTitre.ttf"), include_bytes!("../../assets/AyTexte.ttf"), include_bytes!("../../assets/AyFort.ttf"),
                include_bytes!("../../assets/AyIcones.ttf"), include_bytes!("../../assets/AyIconesPleines.ttf"),
            ];
            for f in files {
                set.AddFontFile(&ld.CreateInMemoryFontFileReference(&dw, f.as_ptr() as _, f.len() as u32, None)?)?;
            }
            let fonts = dw.CreateFontCollectionFromFontSet(&set.CreateFontSet()?)?;
            let round = d2d.CreateStrokeStyle(&D2D1_STROKE_STYLE_PROPERTIES { startCap: D2D1_CAP_STYLE_ROUND, endCap: D2D1_CAP_STYLE_ROUND, lineJoin: D2D1_LINE_JOIN_ROUND, miterLimit: 10., ..Default::default() }, None)?;
            let smooth = [DWRITE_GRID_FIT_MODE_DEFAULT, DWRITE_GRID_FIT_MODE_DISABLED].map(|fit| dw.CreateCustomRenderingParams(1.8, 0.4, 0.6, 0., DWRITE_PIXEL_GEOMETRY_FLAT, DWRITE_RENDERING_MODE1_NATURAL_SYMMETRIC, fit));
            let [a, b] = smooth;
            Ok(Rc::new(Gfx { d2d, dw, fonts, fmts: Default::default(), round, smooth: [a?, b?] }))
        }
    }
    fn fmt(&self, f: Font, size: f32, al: Al, wrap: bool) -> IDWriteTextFormat {
        self.fmts.borrow_mut().entry((f, (size * 8.) as u32, al, wrap)).or_insert_with(|| unsafe {
            let name = match f { Font::Title => w!("Ay Titre"), Font::Text => w!("Ay Texte"), Font::Strong => w!("Ay Fort"), Font::Icon => w!("Ay Icones"), Font::Fill => w!("Ay Icones Pleines") };
            let t = self.dw.CreateTextFormat(name, &self.fonts, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, size, w!("fr-FR")).unwrap();
            let _ = t.SetTextAlignment(match al { Al::L => DWRITE_TEXT_ALIGNMENT_LEADING, Al::M => DWRITE_TEXT_ALIGNMENT_CENTER, Al::R => DWRITE_TEXT_ALIGNMENT_TRAILING });
            if !wrap {
                let _ = t.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);
                let _ = t.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
                if matches!(f, Font::Title | Font::Text | Font::Strong) {
                    if let Ok(dots) = self.dw.CreateEllipsisTrimmingSign(&t) {
                        let _ = t.SetTrimming(&DWRITE_TRIMMING { granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER, delimiter: 0, delimiterCount: 0 }, &dots);
                    }
                }
            }
            t
        }).clone()
    }
    fn layout(&self, s: &str, f: Font, size: f32, al: Al, wrap: bool, w: f32, h: f32) -> Option<IDWriteTextLayout> {
        let t: Vec<u16> = s.encode_utf16().collect();
        unsafe {
            let l = self.dw.CreateTextLayout(&t, &self.fmt(f, size, al, wrap), w.max(0.), h.max(0.)).ok()?;
            let all = DWRITE_TEXT_RANGE { startPosition: 0, length: t.len() as u32 };
            if matches!(f, Font::Text | Font::Strong) {
                // chiffres de même largeur : rien ne bouge quand une valeur change
                if let Ok(ty) = self.dw.CreateTypography() {
                    let _ = ty.AddFontFeature(DWRITE_FONT_FEATURE { nameTag: DWRITE_FONT_FEATURE_TAG_TABULAR_FIGURES, parameter: 1 });
                    let _ = l.SetTypography(&ty, all);
                }
            } else if f == Font::Title {
                if let Ok(l1) = l.cast::<IDWriteTextLayout1>() { let _ = l1.SetCharacterSpacing(0., -0.025 * size, 0., all); }
            }
            Some(l)
        }
    }
    /// Texte long, à la ligne tout seul ; les titres « # » sont en gras.
    pub fn long(&self, s: &str, size: f32, w: f32) -> Option<Long> {
        let l = self.layout(s, Font::Text, size, Al::L, true, w, 1e6)?;
        let mut at = 0;
        for line in s.split('\n') {
            let n = line.encode_utf16().count() as u32;
            if line.starts_with('#') { let g = DWRITE_TEXT_RANGE { startPosition: at, length: n }; unsafe { let _ = l.SetFontFamilyName(w!("Ay Fort"), g); let _ = l.SetFontSize(size + if line.starts_with("# ") { 3. } else { 1.5 }, g); } }
            at += n + 1;
        }
        Some(Long { l, t: s.encode_utf16().collect(), w })
    }
    pub fn measure(&self, s: &str, f: Font, size: f32) -> f32 {
        let Some(l) = self.layout(s, f, size, Al::L, false, 4000., 100.) else { return 0. };
        let mut m = DWRITE_TEXT_METRICS::default();
        unsafe { let _ = l.GetMetrics(&mut m); }
        m.widthIncludingTrailingWhitespace
    }
}

/// Texte long mis en page. Les positions sont en caractères, comme dans `Edit`.
pub struct Long { l: IDWriteTextLayout, t: Vec<u16>, w: f32 }
impl Long {
    fn to16(&self, n: usize) -> u32 { char::decode_utf16(self.t.iter().copied()).take(n).map(|c| c.map_or(1, |c| c.len_utf16())).sum::<usize>() as u32 }
    pub fn height(&self) -> f32 { let mut m = DWRITE_TEXT_METRICS::default(); unsafe { let _ = self.l.GetMetrics(&mut m); } m.height }
    /// Curseur : x, y et hauteur.
    pub fn caret(&self, n: usize) -> (f32, f32, f32) {
        let (mut x, mut y, mut m) = (0., 0., DWRITE_HIT_TEST_METRICS::default());
        unsafe { let _ = self.l.HitTestTextPosition(self.to16(n), false, &mut x, &mut y, &mut m); }
        (x, y, m.height)
    }
    /// Caractère sous un point.
    pub fn at(&self, x: f32, y: f32) -> usize {
        let (mut after, mut inside, mut m) = (BOOL(0), BOOL(0), DWRITE_HIT_TEST_METRICS::default());
        unsafe { let _ = self.l.HitTestPoint(x, y, &mut after, &mut inside, &mut m); }
        let p = m.textPosition as usize;
        // au bout d'une ligne : avant le retour, pas au début de la suivante
        let p = if after.as_bool() && self.t.get(p) != Some(&10) { p + m.length as usize } else { p };
        char::decode_utf16(self.t[..p.min(self.t.len())].iter().copied()).count()
    }
    /// Ligne du dessus (-1) ou du dessous (1).
    pub fn line(&self, n: usize, dir: i32) -> usize {
        let (x, y, h) = self.caret(n);
        let to = if dir < 0 { y - 2. } else { y + h + 2. };
        if to < 0. { 0 } else if to > self.height() { self.len() } else { self.at(x, to) }
    }
    /// Début ou fin de la ligne.
    pub fn edge(&self, n: usize, last: bool) -> usize { let (_, y, h) = self.caret(n); self.at(if last { self.w + 1. } else { -1. }, y + h / 2.) }
    fn len(&self) -> usize { char::decode_utf16(self.t.iter().copied()).count() }
    fn boxes(&self, a: usize, b: usize) -> Vec<R> {
        let (a, b) = (self.to16(a), self.to16(b));
        let mut n = 0;
        unsafe {
            let _ = self.l.HitTestTextRange(a, b - a, 0., 0., None, &mut n);
            let mut v = vec![DWRITE_HIT_TEST_METRICS::default(); n as usize];
            let _ = self.l.HitTestTextRange(a, b - a, 0., 0., Some(&mut v), &mut n);
            v.iter().map(|m| r(m.left, m.top, m.width.max(5.), m.height)).collect()
        }
    }
}

pub struct Canvas {
    pub g: Rc<Gfx>,
    rt: ID2D1DCRenderTarget,
    pub dc: HDC,
    bmp: HBITMAP,
    old: HGDIOBJ,
    bits: *mut u8,
    pub pw: i32, pub ph: i32,
    pub scale: f32,
    brush: ID2D1SolidColorBrush,
    imgs: HashMap<(u64, u32, u32), (ID2D1Bitmap, u32)>,
    frame: u32,
    base: Matrix3x2,
}
impl Canvas {
    /// `w` × `h` en points, `scale` : zoom de l'écran (1,25 = 125 %).
    pub fn new(g: &Rc<Gfx>, w: f32, h: f32, scale: f32) -> Result<Canvas> {
        unsafe {
            let (pw, ph) = (((w * scale).ceil() as i32).max(1), ((h * scale).ceil() as i32).max(1));
            let dc = CreateCompatibleDC(None);
            let bi = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: 40, biWidth: pw, biHeight: -ph, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
            let mut bits = std::ptr::null_mut();
            let bmp = CreateDIBSection(Some(dc), &bi, DIB_RGB_COLORS, &mut bits, None, 0)?;
            let old = SelectObject(dc, bmp.into());
            let rt = g.d2d.CreateDCRenderTarget(&D2D1_RENDER_TARGET_PROPERTIES {
                r#type: D2D1_RENDER_TARGET_TYPE_SOFTWARE,
                pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED },
                dpiX: 96. * scale, dpiY: 96. * scale, ..Default::default()
            })?;
            rt.BindDC(dc, &RECT { left: 0, top: 0, right: pw, bottom: ph })?;
            rt.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            let brush = rt.CreateSolidColorBrush(&D2D1_COLOR_F::default(), None)?;
            Ok(Canvas { g: g.clone(), rt, dc, bmp, old, bits: bits as _, pw, ph, scale, brush, imgs: HashMap::new(), frame: 0, base: Matrix3x2::identity() })
        }
    }
    pub fn begin(&mut self) { self.frame += 1; unsafe { self.rt.BeginDraw(); self.rt.Clear(None); } self.set_base(Matrix3x2::identity()); }
    pub fn end(&mut self) {
        unsafe { let _ = self.rt.EndDraw(None, None); let _ = GdiFlush(); }
        let f = self.frame;
        self.imgs.retain(|_, (_, used)| f - *used < 120); // images plus dessinées depuis 120 images : mémoire rendue
    }
    /// Pixels BGRA prémultipliés, ligne par ligne.
    pub fn pixels(&self) -> &[u8] { unsafe { std::slice::from_raw_parts(self.bits, (self.pw * self.ph * 4) as usize) } }

    fn set_base(&mut self, m: Matrix3x2) { self.base = m; unsafe { self.rt.SetTransform(&m); } }
    /// Dessine `f` agrandi de `k` autour de (cx, cy) et décalé de (dx, dy).
    pub fn with(&mut self, k: f32, (cx, cy): (f32, f32), (dx, dy): (f32, f32), f: impl FnOnce(&mut Canvas)) {
        let old = self.base;
        let m = Matrix3x2 { M11: k, M12: 0., M21: 0., M22: k, M31: cx - cx * k + dx, M32: cy - cy * k + dy };
        self.set_base(m * old);
        f(self);
        self.set_base(old);
    }
    pub fn shift(&mut self, d: (f32, f32)) -> Matrix3x2 { let old = self.base; self.set_base(Matrix3x2 { M11: 1., M12: 0., M21: 0., M22: 1., M31: d.0, M32: d.1 } * old); old }
    /// Agrandi de `k` autour de (cx, cy), jusqu'à `unshift`.
    pub fn zoom(&mut self, k: f32, (cx, cy): (f32, f32)) -> Matrix3x2 { let old = self.base; self.set_base(Matrix3x2 { M11: k, M12: 0., M21: 0., M22: k, M31: cx - cx * k, M32: cy - cy * k } * old); old }
    pub fn unshift(&mut self, m: Matrix3x2) { self.set_base(m); }
    fn col(&self, c: C) -> &ID2D1SolidColorBrush { unsafe { self.brush.SetColor(&D2D1_COLOR_F { r: c.0, g: c.1, b: c.2, a: c.3 }); } &self.brush }
    fn rr(b: R, rad: f32) -> D2D1_ROUNDED_RECT { let k = rad.min(b.w / 2.).min(b.h / 2.).max(0.); D2D1_ROUNDED_RECT { rect: b.d2d(), radiusX: k, radiusY: k } }

    pub fn rect(&self, b: R, rad: f32, c: C) {
        if c.3 <= 0.002 || b.w <= 0. || b.h <= 0. { return; }
        unsafe { self.rt.FillRoundedRectangle(&Self::rr(b, rad), self.col(c)); }
    }
    /// Contour tracé à l'intérieur de la boîte.
    pub fn stroke(&self, b: R, rad: f32, c: C, w: f32) {
        if c.3 <= 0.002 { return; }
        unsafe { self.rt.DrawRoundedRectangle(&Self::rr(b.pad(w / 2., w / 2.), rad - w / 2.), self.col(c), w, None); }
    }
    pub fn circle(&self, cx: f32, cy: f32, rad: f32, c: C) {
        unsafe { self.rt.FillEllipse(&D2D1_ELLIPSE { point: Vector2 { X: cx, Y: cy }, radiusX: rad, radiusY: rad }, self.col(c)); }
    }
    pub fn line(&self, a: (f32, f32), b: (f32, f32), c: C, w: f32) {
        unsafe { self.rt.DrawLine(Vector2 { X: a.0, Y: a.1 }, Vector2 { X: b.0, Y: b.1 }, self.col(c), w, &self.g.round); }
    }
    /// Texte long posé en (x, y), avec sa sélection.
    pub fn long(&self, l: &Long, (x, y): (f32, f32), c: C, sel: (usize, usize), hl: C) {
        if sel.0 < sel.1 { for b in l.boxes(sel.0, sel.1) { self.rect(r(x + b.x, y + b.y, b.w, b.h), 3., hl); } }
        unsafe { self.rt.DrawTextLayout(Vector2 { X: x, Y: y }, &l.l, self.col(c), D2D1_DRAW_TEXT_OPTIONS_NONE); }
    }
    /// Ombre douce : des contours de plus en plus larges et de plus en plus transparents.
    pub fn shadow(&self, b: R, rad: f32, c: C, blur: f32, dy: f32) {
        let n = 12;
        for i in 0..n {
            let t = i as f32 / n as f32;
            let g = blur * (1. - t);
            let a = c.3 * 2.4 / n as f32 * t * t;
            self.rect(r(b.x - g, b.y - g + dy, b.w + 2. * g, b.h + 2. * g), rad + g, C(c.0, c.1, c.2, a));
        }
    }
    /// Lumière ronde sous la souris, coupée à la forme de la tuile.
    pub fn glow(&self, b: R, rad: f32, at: (f32, f32), size: f32, c: C) {
        if c.3 <= 0.002 { return; }
        unsafe {
            let s = |p: f32, a: f32| D2D1_GRADIENT_STOP { position: p, color: D2D1_COLOR_F { r: c.0, g: c.1, b: c.2, a: c.3 * a } };
            let Ok(st) = self.rt.CreateGradientStopCollection(&[s(0., 1.), s(0.5, 0.4), s(1., 0.)], D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) else { return };
            let p = D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES { center: Vector2 { X: at.0, Y: at.1 }, gradientOriginOffset: Vector2 { X: 0., Y: 0. }, radiusX: size, radiusY: size };
            if let Ok(br) = self.rt.CreateRadialGradientBrush(&p, None, &st) { self.rt.FillRoundedRectangle(&Self::rr(b, rad), &br); }
        }
    }
    /// Bande de couleurs horizontale (choix de la teinte).
    pub fn ramp(&self, b: R, rad: f32, cs: &[C]) {
        unsafe {
            let st: Vec<_> = cs.iter().enumerate().map(|(i, c)| D2D1_GRADIENT_STOP { position: i as f32 / (cs.len() - 1) as f32, color: D2D1_COLOR_F { r: c.0, g: c.1, b: c.2, a: c.3 } }).collect();
            let Ok(st) = self.rt.CreateGradientStopCollection(&st, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) else { return };
            let p = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES { startPoint: Vector2 { X: b.x, Y: 0. }, endPoint: Vector2 { X: b.right(), Y: 0. } };
            if let Ok(br) = self.rt.CreateLinearGradientBrush(&p, None, &st) { self.rt.FillRoundedRectangle(&Self::rr(b, rad), &br); }
        }
    }
    /// Anneau de progression (0 à 1), départ en haut.
    pub fn ring(&self, cx: f32, cy: f32, rad: f32, w: f32, t: f32, track: C, c: C) {
        unsafe {
            let e = D2D1_ELLIPSE { point: Vector2 { X: cx, Y: cy }, radiusX: rad, radiusY: rad };
            self.rt.DrawEllipse(&e, self.col(track), w, None);
            let t = t.clamp(0., 1.);
            if t < 0.005 { return; }
            if t > 0.995 { self.rt.DrawEllipse(&e, self.col(c), w, None); return; }
            let a = t * std::f32::consts::TAU;
            let Ok(p) = self.g.d2d.CreatePathGeometry() else { return };
            let Ok(s) = p.Open() else { return };
            s.BeginFigure(Vector2 { X: cx, Y: cy - rad }, D2D1_FIGURE_BEGIN_HOLLOW);
            s.AddArc(&D2D1_ARC_SEGMENT { point: Vector2 { X: cx + rad * a.sin(), Y: cy - rad * a.cos() }, size: D2D_SIZE_F { width: rad, height: rad }, rotationAngle: 0., sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE, arcSize: if t > 0.5 { D2D1_ARC_SIZE_LARGE } else { D2D1_ARC_SIZE_SMALL } });
            s.EndFigure(D2D1_FIGURE_END_OPEN);
            let _ = s.Close();
            self.rt.DrawGeometry(&p, self.col(c), w, &self.g.round);
        }
    }
    /// Courbe (valeurs 0 à 1), remplie en dessous.
    pub fn graph(&self, b: R, v: &[f32], c: C) {
        if v.len() < 2 { return; }
        let at = |i: usize| Vector2 { X: b.x + b.w * i as f32 / (v.len() - 1) as f32, Y: b.bottom() - b.h * v[i].clamp(0., 1.) };
        unsafe {
            for fill in [true, false] {
                let Ok(p) = self.g.d2d.CreatePathGeometry() else { return };
                let Ok(s) = p.Open() else { return };
                if fill { s.BeginFigure(Vector2 { X: b.x, Y: b.bottom() }, D2D1_FIGURE_BEGIN_FILLED); s.AddLine(at(0)); } else { s.BeginFigure(at(0), D2D1_FIGURE_BEGIN_HOLLOW); }
                for i in 1..v.len() { s.AddLine(at(i)); }
                if fill { s.AddLine(Vector2 { X: b.right(), Y: b.bottom() }); }
                s.EndFigure(if fill { D2D1_FIGURE_END_CLOSED } else { D2D1_FIGURE_END_OPEN });
                let _ = s.Close();
                if fill { self.rt.FillGeometry(&p, self.col(c.a(0.18)), None); } else { self.rt.DrawGeometry(&p, self.col(c), 1.6, &self.g.round); }
            }
        }
    }
    pub fn text(&self, s: &str, b: R, f: Font, size: f32, c: C, al: Al) { self.put(s, b, f, size, c, al, false) }
    pub fn para(&self, s: &str, b: R, f: Font, size: f32, c: C) { self.put(s, b, f, size, c, Al::L, true) }
    #[allow(clippy::too_many_arguments)]
    fn put(&self, s: &str, b: R, f: Font, size: f32, c: C, al: Al, wrap: bool) {
        if s.is_empty() || c.3 <= 0.002 { return; }
        if let Some(l) = self.g.layout(s, f, size, al, wrap, b.w, b.h) {
            unsafe { self.rt.SetTextRenderingParams(&self.g.smooth[matches!(f, Font::Icon | Font::Fill) as usize]); self.rt.DrawTextLayout(Vector2 { X: b.x, Y: b.y }, &l, self.col(c), if wrap { D2D1_DRAW_TEXT_OPTIONS_CLIP } else { D2D1_DRAW_TEXT_OPTIONS_NONE }); }
        }
    }
    pub fn icon(&self, i: char, cx: f32, cy: f32, size: f32, c: C) { self.glyph(i, cx, cy, size, c, Font::Icon) }
    pub fn glyph(&self, i: char, cx: f32, cy: f32, size: f32, c: C, f: Font) {
        self.text(i.encode_utf8(&mut [0; 4]), r(cx - size, cy - size, size * 2., size * 2.), f, size, c, Al::M);
    }
    /// Icône pleine en dégradé, de gauche à droite.
    pub fn glyph_ramp(&self, i: char, cx: f32, cy: f32, size: f32, cs: &[C]) {
        let (Some(l), Some(a)) = (self.g.layout(i.encode_utf8(&mut [0; 4]), Font::Fill, size, Al::M, false, size * 2., size * 2.), cs.first()) else { return };
        unsafe {
            self.rt.SetTextRenderingParams(&self.g.smooth[1]);
            let at = Vector2 { X: cx - size, Y: cy - size };
            if cs.len() < 2 { self.rt.DrawTextLayout(at, &l, self.col(*a), D2D1_DRAW_TEXT_OPTIONS_NONE); return; }
            let st: Vec<_> = cs.iter().enumerate().map(|(i, c)| D2D1_GRADIENT_STOP { position: i as f32 / (cs.len() - 1) as f32, color: D2D1_COLOR_F { r: c.0, g: c.1, b: c.2, a: c.3 } }).collect();
            let Ok(st) = self.rt.CreateGradientStopCollection(&st, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) else { return };
            let p = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES { startPoint: Vector2 { X: cx - size * 0.34, Y: 0. }, endPoint: Vector2 { X: cx + size * 0.34, Y: 0. } };
            if let Ok(br) = self.rt.CreateLinearGradientBrush(&p, None, &st) { self.rt.DrawTextLayout(at, &l, &br, D2D1_DRAW_TEXT_OPTIONS_NONE); }
        }
    }
    /// Icône coloriée : la couleur dedans, le trait par-dessus.
    pub fn tinted(&self, i: char, cx: f32, cy: f32, size: f32, cs: &[C], ink: C) { self.glyph_ramp(i, cx, cy, size, cs); self.icon(i, cx, cy, size, ink); }
    pub fn image(&mut self, im: &Img, b: R, rad: f32, a: f32) {
        let f = self.frame;
        // réduite une fois à sa taille exacte à l'écran, puis posée sur des pixels entiers
        let k = self.base.M11 * self.scale;
        let (w, h) = (((b.w * k).round() as u32).max(1), ((b.h * k).round() as u32).max(1));
        let small = w < im.w && h < im.h && im.w * im.h <= 1 << 19;
        let (w, h) = if small { (w, h) } else { (im.w, im.h) };
        let b = if small && self.base.M11 == 1. { let on = |v: f32, m: f32| ((v + m) * self.scale).round() / self.scale - m; r(on(b.x, self.base.M31), on(b.y, self.base.M32), w as f32 / k, h as f32 / k) } else { b };
        let id = (im.id, w, h);
        if let std::collections::hash_map::Entry::Vacant(e) = self.imgs.entry(id) {
            let px = if small { std::borrow::Cow::Owned(resize(&im.px, (im.w, im.h), (w, h))) } else { std::borrow::Cow::Borrowed(&im.px) };
            let p = D2D1_BITMAP_PROPERTIES { pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED }, dpiX: 96., dpiY: 96. };
            let Ok(bm) = (unsafe { self.rt.CreateBitmap(D2D_SIZE_U { width: w, height: h }, Some(px.as_ptr() as _), w * 4, &p) }) else { return };
            e.insert((bm, f));
        }
        let e = self.imgs.get_mut(&id).unwrap();
        e.1 = f;
        let bm = e.0.clone();
        unsafe {
            if rad <= 0. {
                self.rt.DrawBitmap(&bm, Some(&b.d2d()), a, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, None);
            } else {
                let (kx, ky) = (b.w / w as f32, b.h / h as f32);
                let bp = D2D1_BITMAP_BRUSH_PROPERTIES { extendModeX: D2D1_EXTEND_MODE_CLAMP, extendModeY: D2D1_EXTEND_MODE_CLAMP, interpolationMode: D2D1_BITMAP_INTERPOLATION_MODE_LINEAR };
                let pr = D2D1_BRUSH_PROPERTIES { opacity: a, transform: Matrix3x2 { M11: kx, M12: 0., M21: 0., M22: ky, M31: b.x, M32: b.y } };
                if let Ok(br) = self.rt.CreateBitmapBrush(&bm, Some(&bp), Some(&pr)) { self.rt.FillRoundedRectangle(&Self::rr(b, rad), &br); }
            }
        }
    }
    pub fn clip(&mut self, b: R, f: impl FnOnce(&mut Canvas)) {
        unsafe { self.rt.PushAxisAlignedClip(&b.d2d(), D2D1_ANTIALIAS_MODE_PER_PRIMITIVE); }
        f(self);
        unsafe { self.rt.PopAxisAlignedClip(); }
    }
}
impl Canvas {
    pub fn clip_push(&mut self, b: R) { unsafe { self.rt.PushAxisAlignedClip(&b.d2d(), D2D1_ANTIALIAS_MODE_PER_PRIMITIVE); } }
    pub fn clip_pop(&mut self) { unsafe { self.rt.PopAxisAlignedClip(); } }
}
impl Drop for Canvas {
    fn drop(&mut self) { unsafe { SelectObject(self.dc, self.old); let _ = DeleteObject(self.bmp.into()); let _ = DeleteDC(self.dc); } }
}
