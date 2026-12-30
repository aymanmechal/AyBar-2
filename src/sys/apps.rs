//! Apps : identité (pour relier une épingle à ses fenêtres), icône, liste du menu Démarrer, lancement.
use super::{text, wide};
use crate::ui::Img;
use std::{cell::RefCell, collections::HashMap, rc::Rc};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Storage::EnhancedStorage::{PKEY_Link_Arguments, PKEY_Link_TargetParsingPath};
use windows::Win32::System::Com::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

const STORE: &str = "shell:appsfolder\\";

/// Clé d'une app : chemin de son programme, ou identifiant (AppUserModelID) d'une app du Store. En minuscules.
pub fn key_of(p: &str) -> String {
    thread_local!(static C: RefCell<HashMap<String, String>> = RefCell::default());
    if let Some(k) = C.with_borrow(|c| c.get(p).cloned()) { return k; }
    let k = resolve(p);
    C.with_borrow_mut(|c| c.insert(p.into(), k.clone()));
    k
}
fn resolve(p: &str) -> String {
    let low = p.to_lowercase();
    if let Some(id) = low.strip_prefix(STORE) {
        // « {dossier connu}\x\y.exe » : programme classique vu par le menu Démarrer
        if let Some((g, rest)) = id.strip_prefix('{').and_then(|s| s.split_once("}\\")) {
            if let Ok(g) = u128::from_str_radix(&g.replace('-', ""), 16) {
                if let Ok(d) = unsafe { SHGetKnownFolderPath(&GUID::from_u128(g), KF_FLAG_DEFAULT, None) } {
                    let s = unsafe { d.to_string() }.unwrap_or_default();
                    unsafe { CoTaskMemFree(Some(d.0 as _)) };
                    return norm(&format!("{s}\\{rest}"));
                }
            }
        }
        if id == "microsoft.windows.explorer" { return norm(&format!("{}\\explorer.exe", std::env::var("WINDIR").unwrap_or_default())); }
        // programme classique avec un nom à lui (« Chrome ») : la clé est celle de ses fenêtres
        if !id.contains('!') { if let Some(k) = store_link(p).and_then(|(t, a)| aim(&t, &a)) { return k; } }
        return id.into();
    }
    if low.ends_with(".url") { if let Some((_, i)) = super::setup::url_file(p).filter(|u| u.1.to_lowercase().ends_with(".exe")) { return norm(&i); } }
    if low.ends_with(".lnk") { if let Some((t, a)) = link(p).filter(|l| !l.0.is_empty()) { return aim(&t, &a).unwrap_or_else(|| low.clone()); } }
    norm(p)
}
/// « …\app-1.0.9271\Discord.exe » → « …\app\discord.exe » : l'app garde sa clé après une mise à jour.
pub fn norm(p: &str) -> String {
    p.to_lowercase().split('\\').map(|s| {
        let v = s.strip_prefix("app-").unwrap_or(s);
        if v.contains('.') && v.chars().all(|c| c.is_ascii_digit() || c == '.' || c == '-') { "app" } else { s }
    }).collect::<Vec<_>>().join("\\")
}
/// Clé d'un programme lancé par un raccourci. Avec des options, seul « Update.exe --processStart X.exe » se devine.
fn aim(exe: &str, args: &str) -> Option<String> {
    if let Some(x) = args.split_once("--processStart ").map(|x| x.1.trim_start().trim_matches('"').split(['"', ' ']).next().unwrap_or("")) { return Some(norm(&format!("{}\\app\\{x}", exe.rsplit_once('\\')?.0))); }
    let file = exe.rsplit('\\').next().unwrap_or("").to_lowercase();
    // app web, ou programme qui en lance un autre : ses fenêtres ne sont pas les siennes
    let other = !args.trim().is_empty() && (args.contains("--app") || ["cmd.exe", "powershell.exe", "pwsh.exe", "wscript.exe", "rundll32.exe", "mmc.exe", "explorer.exe", "java.exe", "javaw.exe", "steam.exe", "riotclientservices.exe", "update.exe", "launcher.exe"].contains(&file.as_str()));
    (file.ends_with(".exe") && !other).then(|| norm(exe))
}
/// Programme et options derrière une app du menu Démarrer.
fn store_link(p: &str) -> Option<(String, String)> {
    unsafe {
        let it: IShellItem2 = SHCreateItemFromParsingName(&HSTRING::from(p), None).ok()?;
        let get = |k| it.GetString(k).ok().map(|s| { let v = s.to_string().unwrap_or_default(); CoTaskMemFree(Some(s.0 as _)); v });
        Some((get(&PKEY_Link_TargetParsingPath)?, get(&PKEY_Link_Arguments).unwrap_or_default()))
    }
}
/// Nom affiché d'une app du menu Démarrer ; `None` si elle n'est plus là.
pub fn title(p: &str) -> Option<String> {
    unsafe { let it: IShellItem = SHCreateItemFromParsingName(&HSTRING::from(p), None).ok()?; let s = it.GetDisplayName(SIGDN_NORMALDISPLAY).ok()?; let v = s.to_string().ok(); CoTaskMemFree(Some(s.0 as _)); v }
}
/// Programme et options d'un raccourci.
pub fn link(lnk: &str) -> Option<(String, String)> {
    unsafe {
        let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
        l.cast::<IPersistFile>().ok()?.Load(&HSTRING::from(lnk), STGM_READ).ok()?;
        let mut a = [0u16; 1024];
        let _ = l.GetArguments(&mut a);
        Some((target(lnk).unwrap_or_default(), text(&a)))
    }
}
pub fn target(lnk: &str) -> Option<String> {
    unsafe {
        let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
        l.cast::<IPersistFile>().ok()?.Load(&HSTRING::from(lnk), STGM_READ).ok()?;
        let mut b = [0u16; 1024];
        l.GetPath(&mut b, std::ptr::null_mut(), 0).ok()?;
        let s = text(&b);
        (!s.is_empty()).then_some(s)
    }
}
/// Icône choisie pour un raccourci : un site installé par Chrome a la sienne, pas celle du programme qui l'ouvre.
fn own_icon(lnk: &str) -> Option<(u32, u32, Vec<u8>)> {
    unsafe {
        let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
        l.cast::<IPersistFile>().ok()?.Load(&HSTRING::from(lnk), STGM_READ).ok()?;
        let (mut b, mut n) = ([0u16; 1024], 0);
        l.GetIconLocation(&mut b, &mut n).ok()?;
        let (mut full, s) = ([0u16; 1024], text(&b));
        if s.is_empty() { return None; }
        windows::Win32::System::Environment::ExpandEnvironmentStringsW(&HSTRING::from(&s), Some(&mut full));
        let mut h = HICON::default();
        SHDefExtractIconW(PCWSTR(full.as_ptr()), n, 0, Some(&mut h), None, 256).ok().ok()?;
        let r = hicon(h.0 as isize);
        let _ = DestroyIcon(h);
        r
    }
}
/// Icône en `s` pixels. Lent (disque) : à appeler hors du fil de l'interface.
pub fn pixels(p: &str, s: i32) -> Option<(u32, u32, Vec<u8>)> {
    if p.is_empty() { return None; }
    if let Some(i) = p.to_lowercase().ends_with(".lnk").then(|| own_icon(p)).flatten() { return Some(shrink(i, s as u32)); }
    unsafe {
        // raccourci de jeu : l'icône de son programme
        let game = p.to_lowercase().ends_with(".url").then(|| super::setup::url_file(p)).flatten().map(|u| u.1).filter(|i| i.to_lowercase().ends_with(".exe") && std::path::Path::new(i).exists());
        let src = if let Some(g) = game { g } else if p.to_lowercase().ends_with(".lnk") { target(p).filter(|t| std::path::Path::new(t).exists()).unwrap_or(p.into()) } else { p.into() };
        let it: IShellItemImageFactory = SHCreateItemFromParsingName(&HSTRING::from(&src), None).ok()?;
        // image, vidéo ou PDF : son aperçu, coupé en carré
        let seen = p.contains(':') && matches!(crate::core::tidy::kind(p), Some("images" | "captures" | "videos")) || p.to_lowercase().ends_with(".pdf");
        let of = |f| { let bmp = it.GetImage(SIZE { cx: s, cy: s }, f).ok()?; let r = bitmap(bmp); let _ = DeleteObject(bmp.into()); r };
        let view = seen.then(|| of(SIIGBF_THUMBNAILONLY | SIIGBF_BIGGERSIZEOK)).flatten().map(square);
        view.or_else(|| of(SIIGBF_ICONONLY | SIIGBF_BIGGERSIZEOK)).map(|i| shrink(i, s as u32))
    }
}
fn square((w, h, px): (u32, u32, Vec<u8>)) -> (u32, u32, Vec<u8>) {
    let s = w.min(h);
    let (x, y) = ((w - s) / 2, (h - s) / 2);
    (s, s, (y..y + s).flat_map(|y| { let a = ((y * w + x) * 4) as usize; &px[a..a + (s * 4) as usize] }).copied().collect())
}
/// Windows donne souvent 256 × 256.
fn shrink((w, h, px): (u32, u32, Vec<u8>), s: u32) -> (u32, u32, Vec<u8>) {
    if w.max(h) <= s { return (w, h, px); }
    let (nw, nh) = ((w * s / w.max(h)).max(1), (h * s / w.max(h)).max(1));
    (nw, nh, crate::ui::canvas::resize(&px, (w, h), (nw, nh)))
}
unsafe fn bitmap(b: HBITMAP) -> Option<(u32, u32, Vec<u8>)> {
    let mut i = BITMAP::default();
    if GetObjectW(b.into(), size_of::<BITMAP>() as i32, Some(&mut i as *mut _ as _)) == 0 { return None; }
    let (w, h) = (i.bmWidth, i.bmHeight.abs());
    let mut px = vec![0u8; (w * h * 4) as usize];
    let dc = CreateCompatibleDC(None);
    let mut bi = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: 40, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
    let n = GetDIBits(dc, b, 0, h as u32, Some(px.as_mut_ptr() as _), &mut bi, DIB_RGB_COLORS);
    let _ = DeleteDC(dc);
    if n == 0 { return None; }
    if px.chunks_exact(4).all(|p| p[3] == 0) { for p in px.chunks_exact_mut(4) { p[3] = 255; } } // vieille icône sans transparence
    // Windows donne parfois des couleurs non prémultipliées
    if px.chunks_exact(4).any(|p| p[0].max(p[1]).max(p[2]) > p[3]) { for p in px.chunks_exact_mut(4) { for c in 0..3 { p[c] = (p[c] as u32 * p[3] as u32 / 255) as u8; } } }
    // petite icône posée au milieu d'un grand carré vide : recadrée
    let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0, 0);
    for y in 0..h { for x in 0..w { if px[((y * w + x) * 4 + 3) as usize] > 8 { x0 = x0.min(x); x1 = x1.max(x); y0 = y0.min(y); y1 = y1.max(y); } } }
    if x1 >= x0 && (x1 - x0).max(y1 - y0) < w * 6 / 10 {
        let s = (x1 - x0).max(y1 - y0) + 1;
        let (cx, cy) = (((x0 + x1 + 1 - s) / 2).clamp(0, w - s), ((y0 + y1 + 1 - s) / 2).clamp(0, h - s));
        let mut o = Vec::with_capacity((s * s * 4) as usize);
        for y in 0..s { let a = (((cy + y) * w + cx) * 4) as usize; o.extend_from_slice(&px[a..a + (s * 4) as usize]); }
        return Some((s as u32, s as u32, o));
    }
    Some((w as u32, h as u32, px))
}
/// Icône déjà chargée par une app.
pub fn hicon(h: isize) -> Option<(u32, u32, Vec<u8>)> {
    unsafe {
        let mut i = ICONINFO::default();
        GetIconInfo(HICON(h as _), &mut i).ok()?;
        let r = if i.hbmColor.is_invalid() { None } else { bitmap(i.hbmColor) };
        let _ = DeleteObject(i.hbmColor.into());
        let _ = DeleteObject(i.hbmMask.into());
        r
    }
}
pub fn icon(p: &str, s: i32) -> Option<Rc<Img>> { pixels(p, s).map(|(w, h, px)| Img::new(w, h, px)) }

/// Apps du menu Démarrer : (nom, chemin à lancer), sans les programmes de désinstallation ni les sites.
pub fn installed() -> Vec<(String, String)> {
    let mut o: Vec<(String, String)> = vec![];
    unsafe {
        let Ok(f) = SHCreateItemFromParsingName::<_, _, IShellItem>(w!("shell:AppsFolder"), None) else { return o };
        let Ok(e) = f.BindToHandler::<_, IEnumShellItems>(None, &BHID_EnumItems) else { return o };
        loop {
            let mut it = [None];
            if e.Next(&mut it, None).is_err() { break; }
            let Some(it) = it[0].take() else { break };
            let get = |k| it.GetDisplayName(k).ok().map(|p| { let s = p.to_string().unwrap_or_default(); CoTaskMemFree(Some(p.0 as _)); s });
            let (Some(n), Some(id)) = (get(SIGDN_NORMALDISPLAY), get(SIGDN_PARENTRELATIVEPARSING)) else { continue };
            let l = crate::core::search::fold(&n);
            if n.is_empty() || id.starts_with("http") || ["desinstall", "uninstall", "readme", "lisez-moi"].iter().any(|w| l.contains(w)) { continue; }
            o.push((n, format!("shell:AppsFolder\\{id}")));
        }
    }
    o.sort_by_cached_key(|x| crate::core::search::fold(&x.0));
    o.dedup_by(|a, b| a.0 == b.0);
    o
}
/// Ouvre un programme, un raccourci, un fichier, un dossier ou une adresse.
pub fn run(p: &str, admin: bool) -> bool {
    let dir = std::path::Path::new(p).parent().filter(|d| d.is_dir()).map(|d| HSTRING::from(d.as_os_str())).unwrap_or_default();
    let h = unsafe { ShellExecuteW(None, if admin { w!("runas") } else { w!("open") }, &HSTRING::from(p), None, &dir, SW_SHOWNORMAL) };
    h.0 as usize > 32
}
/// Programme rangé dans un dossier à son numéro de version (Discord, EA) : après une mise à jour, le plus récent.
pub fn heal(p: &str) -> String {
    use std::path::{Component, Path, PathBuf};
    if !p.contains(":\\") || Path::new(p).exists() { return p.into(); }
    let l: Vec<Component> = Path::new(p).components().collect();
    let Some(i) = (1..l.len()).find(|i| !l[..=*i].iter().collect::<PathBuf>().exists()).filter(|i| i + 1 < l.len()) else { return p.into() };
    let rest: PathBuf = l[i + 1..].iter().collect();
    let dirs = std::fs::read_dir(l[..i].iter().collect::<PathBuf>()).into_iter().flatten().flatten();
    dirs.map(|d| d.path().join(&rest)).filter(|f| f.is_file()).max_by_key(|f| f.metadata().and_then(|m| m.modified()).ok()).map_or(p.into(), |f| f.to_string_lossy().into())
}
/// Lance une app, réduite ou non. Attend la réponse à « Autoriser cette application ? ». `Err(true)` : refusée.
pub fn launch(p: &str, low: bool, owner: isize) -> std::result::Result<(), bool> {
    let p = heal(p);
    let dir = std::path::Path::new(&p).parent().filter(|d| d.is_dir()).map(|d| HSTRING::from(d.as_os_str())).unwrap_or_default();
    let h = unsafe { ShellExecuteW(Some(HWND(owner as _)), w!("open"), &HSTRING::from(p), None, &dir, if low { SW_SHOWMINNOACTIVE } else { SW_SHOWNORMAL }) };
    match h.0 as usize { 33.. => Ok(()), n => Err(n == 5) }
}
/// Ouvre un fichier avec une app.
pub fn open_with(app: &str, file: &str) { run_args(app, &format!("\"{file}\"")) }
pub fn run_args(app: &str, args: &str) {
    let a = wide(args);
    unsafe { ShellExecuteW(None, w!("open"), &HSTRING::from(app), PCWSTR(a.as_ptr()), None, SW_SHOWNORMAL); }
}
pub fn reveal(p: &str) {
    let p = if p.to_lowercase().ends_with(".lnk") { target(p).unwrap_or(p.into()) } else { p.into() };
    let a = wide(&format!("/select,\"{p}\""));
    unsafe { ShellExecuteW(None, w!("open"), w!("explorer.exe"), PCWSTR(a.as_ptr()), None, SW_SHOWNORMAL); }
}
#[cfg(test)]
mod tests {
    #[test]
    fn version_changee() {
        let d = std::env::temp_dir().join(format!("aybar-heal-{}", std::process::id()));
        let new = d.join("13.9\\EA\\ea.exe");
        std::fs::create_dir_all(new.parent().unwrap()).unwrap();
        std::fs::write(&new, "x").unwrap();
        let old = d.join("13.8\\EA\\ea.exe").to_string_lossy().to_string();
        assert_eq!(super::heal(&old), new.to_string_lossy());
        let gone = d.join("13.8\\EA\\autre.exe").to_string_lossy().to_string();
        assert_eq!(super::heal(&gone), gone);
        assert_eq!(super::heal("shell:AppsFolder\\X!Y"), "shell:AppsFolder\\X!Y");
        let _ = std::fs::remove_dir_all(d);
    }
    #[test]
    fn icone_reduite() {
        let px: Vec<u8> = (0..36).flat_map(|i| if i % 6 < 3 { [0, 0, 0, 0] } else { [200, 100, 50, 255] }).collect();
        let (w, h, o) = super::shrink((6, 6, px), 4);
        assert_eq!((w, h, &o[..4]), (4, 4, &[0, 0, 0, 0][..]));
        assert!(o[12..16].iter().zip([200, 100, 50, 255]).all(|(a, b)| a.abs_diff(b) < 5), "{:?}", &o[12..16]);
        assert_eq!(super::shrink((2, 1, vec![9; 8]), 4), (2, 1, vec![9; 8]));
    }
    #[test]
    fn cles() {
        let k = super::norm("C:\\Users\\a\\AppData\\Local\\Discord\\app-1.0.9271\\Discord.exe");
        assert_eq!(k, "c:\\users\\a\\appdata\\local\\discord\\app\\discord.exe");
        assert_eq!(k, super::norm("c:\\users\\a\\appdata\\local\\discord\\app-1.0.9300\\discord.exe"));
        assert_eq!(super::norm("C:\\X\\7-Zip\\7zFM.exe"), "c:\\x\\7-zip\\7zfm.exe");
        assert_eq!(super::aim("C:\\D\\Update.exe", "--processStart Discord.exe").as_deref(), Some("c:\\d\\app\\discord.exe"));
        assert_eq!(super::aim("C:\\C\\chrome.exe", "--profile-directory=Default").as_deref(), Some("c:\\c\\chrome.exe"));
        assert_eq!(super::aim("C:\\C\\chrome_proxy.exe", "--app-id=x"), None);
        assert_eq!(super::key_of("shell:AppsFolder\\SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify"), "spotifyab.spotifymusic_zpdnekdrzrea0!spotify");
    }
}
