//! Images : décodage, et couleur dominante du fond d'écran.
use crate::ui::{hsl, C};
use windows::Win32::Graphics::Imaging::*;
use windows::Win32::System::Com::*;

/// Décode une image et la réduit pour tenir dans `max` × `max`. Pixels BGRA prémultipliés.
pub fn decode(b: &[u8], max: u32) -> Option<(u32, u32, Vec<u8>)> {
    unsafe {
        let f: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).ok()?;
        let s = f.CreateStream().ok()?;
        s.InitializeFromMemory(b).ok()?;
        let fr = f.CreateDecoderFromStream(&s, std::ptr::null(), WICDecodeMetadataCacheOnDemand).ok()?.GetFrame(0).ok()?;
        let (mut w, mut h) = (0, 0);
        fr.GetSize(&mut w, &mut h).ok()?;
        let k = (max as f32 / w.max(h) as f32).min(1.);
        let (nw, nh) = (((w as f32 * k) as u32).max(1), ((h as f32 * k) as u32).max(1));
        let sc = f.CreateBitmapScaler().ok()?;
        sc.Initialize(&fr, nw, nh, WICBitmapInterpolationModeFant).ok()?;
        let c = f.CreateFormatConverter().ok()?;
        c.Initialize(&sc, &GUID_WICPixelFormat32bppPBGRA, WICBitmapDitherTypeNone, None, 0., WICBitmapPaletteTypeCustom).ok()?;
        let mut px = vec![0u8; (nw * nh * 4) as usize];
        c.CopyPixels(std::ptr::null(), nw * 4, &mut px).ok()?;
        Some((nw, nh, px))
    }
}
pub fn file() -> std::path::PathBuf { std::path::PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join("Microsoft\\Windows\\Themes\\TranscodedWallpaper") }
pub fn color() -> Option<C> { dominant(&decode(&std::fs::read(file()).ok()?, 64)?.2) }

/// Teinte la plus présente, pondérée par sa vivacité. `None` : image sans couleur franche.
pub fn dominant(px: &[u8]) -> Option<C> {
    const N: usize = 24;
    let mut bins = [[0f32; 4]; N];
    let mut total = 0.;
    for p in px.chunks_exact(4) {
        let (b, g, r) = (p[0] as f32 / 255., p[1] as f32 / 255., p[2] as f32 / 255.);
        let (mx, mn) = (r.max(g).max(b), r.min(g).min(b));
        let sat = if mx > 0. { (mx - mn) / mx } else { 0. };
        if sat < 0.2 || mx < 0.15 { continue; }
        let w = sat * sat * mx;
        let n = &mut bins[(hue(r, g, b) * N as f32) as usize % N];
        for (i, v) in [r, g, b].iter().enumerate() { n[i] += v * w; }
        n[3] += w;
        total += w;
    }
    if total / ((px.len() / 4) as f32) < 0.02 { return None; }
    // teintes voisines comptées ensemble
    let near = |i: usize, k: usize| bins[(i + N - 1) % N][k] + bins[i][k] + bins[(i + 1) % N][k];
    let best = (0..N).max_by(|a, b| near(*a, 3).total_cmp(&near(*b, 3)))?;
    let w = near(best, 3);
    let (r, g, b) = (near(best, 0) / w, near(best, 1) / w, near(best, 2) / w);
    let (mx, mn) = (r.max(g).max(b), r.min(g).min(b));
    let l = (mx + mn) / 2.;
    let s = (mx - mn) / (1. - (2. * l - 1.).abs()).max(0.01);
    Some(hsl(hue(r, g, b), s.clamp(0.5, 0.85), l.clamp(0.5, 0.7)))
}
fn hue(r: f32, g: f32, b: f32) -> f32 {
    let (mx, mn) = (r.max(g).max(b), r.min(g).min(b));
    let d = mx - mn;
    if d < 1e-5 { return 0.; }
    (if mx == r { ((g - b) / d).rem_euclid(6.) } else if mx == g { (b - r) / d + 2. } else { (r - g) / d + 4. }) / 6.
}
#[cfg(test)]
mod tests {
    use super::dominant;
    #[test]
    fn dominante() {
        let img = |l: &[(usize, [u8; 3])]| l.iter().flat_map(|(n, c)| std::iter::repeat_n([c[2], c[1], c[0], 255], *n)).flatten().collect::<Vec<u8>>();
        let b = dominant(&img(&[(900, [20, 40, 160]), (100, [230, 60, 40])])).unwrap();
        assert!(b.2 > b.0 && b.2 > b.1);
        assert!(dominant(&img(&[(1000, [128, 128, 130])])).is_none());
        assert!(dominant(&img(&[(500, [0, 0, 0]), (500, [255, 255, 255])])).is_none());
    }
}
