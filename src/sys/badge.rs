//! Pastille que Discord pose sur son bouton de la barre de Windows : retrouver le nombre dessiné dessus.
use super::{tray::Px, wide};
use std::collections::HashMap;
use std::path::Path;
use std::sync::Mutex;
use windows::core::PCWSTR;
use crate::core::badge::{dm, server, Sender};
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Accessibility::*;
use windows::Win32::UI::WindowsAndMessaging::*;

pub fn ours(exe: &str) -> bool { exe.to_lowercase().rsplit('\\').next().is_some_and(|f| matches!(f, "discord.exe" | "discordptb.exe" | "discordcanary.exe")) }

/// Qui attend une réponse, lu dans la fenêtre de Discord par l'accessibilité : marche aussi en « Ne pas déranger », sans connexion.
/// Discord construit cet arbre à la première demande : le premier essai peut ne rien voir.
pub fn senders(h: isize) -> Vec<Sender> { read(h, None).unwrap_or_default() }
/// Ouvre la conversation de cette personne, comme un clic dans Discord.
pub fn enter(h: isize, who: &str) { let _ = read(h, Some(who)); }
/// Photos de ceux qui attendent une réponse, prises dans la colonne de gauche de Discord. Rien si sa fenêtre est réduite.
pub fn faces(h: isize) -> Vec<(String, Px)> {
    static SEEN: Mutex<Vec<(String, Vec<u8>)>> = Mutex::new(vec![]);
    let l: Vec<_> = read_at(h, None).unwrap_or_default().into_iter().filter_map(|(s, r)| Some((s.who, r?))).collect();
    let Some((at, (w, wh, px))) = (!l.is_empty()).then(|| shot(h)).flatten() else { return vec![] };
    let mut seen = SEEN.lock().unwrap();
    l.into_iter().filter_map(|(who, r)| {
        let (x, y, n) = ((r.left - at.0) as usize, (r.top - at.1) as usize, (r.right - r.left).min(r.bottom - r.top) as usize);
        if r.left < at.0 || r.top < at.1 || x + n > w as usize || y + n > wh as usize { return None; }
        let p: Vec<u8> = (y..y + n).flat_map(|y| px[(y * w as usize + x) * 4..(y * w as usize + x + n) * 4].iter().copied()).collect();
        let mark = crate::core::badge::face(&p, n)?;
        // une fenêtre recouverte garde parfois son ancienne image : la photo d'un autre ne passe pas
        if seen.iter().any(|(o, m)| *o != who && crate::core::badge::same(m, &mark)) { return None; }
        seen.retain(|x| x.0 != who);
        seen.push((who.clone(), mark));
        Some((who, (n as u32, n as u32, p)))
    }).collect()
}
/// Image de la fenêtre, même derrière une autre, et sa place à l'écran.
fn shot(h: isize) -> Option<((i32, i32), Px)> {
    use windows::Win32::Graphics::Gdi::*;
    use windows::Win32::Storage::Xps::{PrintWindow, PRINT_WINDOW_FLAGS};
    unsafe {
        let h = super::windows::hw(h);
        if IsIconic(h).as_bool() || !IsWindowVisible(h).as_bool() { return None; }
        let mut r = windows::Win32::Foundation::RECT::default();
        GetWindowRect(h, &mut r).ok()?;
        let (w, wh) = (r.right - r.left, r.bottom - r.top);
        if w < 100 || wh < 100 { return None; }
        let dc = CreateCompatibleDC(None);
        let i = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -wh, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
        let mut bits = std::ptr::null_mut();
        let o = CreateDIBSection(Some(dc), &i, DIB_RGB_COLORS, &mut bits, None, 0).ok().and_then(|b| {
            let old = SelectObject(dc, b.into());
            // 2 : contenu dessiné par la carte graphique compris
            let ok = PrintWindow(h, dc, PRINT_WINDOW_FLAGS(2)).as_bool();
            let _ = GdiFlush();
            let mut px = std::slice::from_raw_parts(bits as *const u8, (w * wh * 4) as usize).to_vec();
            px.chunks_exact_mut(4).for_each(|p| p[3] = 255);
            SelectObject(dc, old);
            let _ = DeleteObject(b.into());
            ok.then_some(((r.left, r.top), (w as u32, wh as u32, px)))
        });
        let _ = DeleteDC(dc);
        o
    }
}
/// Icônes de serveurs visibles et lisibles, pour `--lire`.
pub fn sight(h: isize) -> Option<(u32, u32, usize)> {
    let (_, (w, wh, px)) = shot(h)?;
    let c: std::collections::HashSet<&[u8]> = px.chunks_exact(4).step_by(37).collect();
    Some((w, wh, c.len()))
}
fn read(h: isize, open: Option<&str>) -> windows::core::Result<Vec<Sender>> { Ok(read_at(h, open)?.into_iter().map(|x| x.0).collect()) }
/// Avec la place de la photo à l'écran : le premier carré autour du texte.
fn read_at(h: isize, open: Option<&str>) -> windows::core::Result<Vec<(Sender, Option<windows::Win32::Foundation::RECT>)>> {
    unsafe {
        let ui: IUIAutomation = CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER)?;
        let is = |k, v: VARIANT| ui.CreatePropertyCondition(k, &v);
        let (text, item) = (is(UIA_ControlTypePropertyId, VARIANT::from(UIA_TextControlTypeId.0))?, is(UIA_ControlTypePropertyId, VARIANT::from(UIA_TreeItemControlTypeId.0))?);
        let cache = ui.CreateCacheRequest()?;
        cache.AddProperty(UIA_NamePropertyId)?;
        let root = ui.ElementFromHandle(super::windows::hw(h))?;
        let mut l = vec![];
        if let Ok(g) = root.FindFirst(TreeScope_Descendants, &is(UIA_AutomationIdPropertyId, VARIANT::from("guild-list-unread-dms"))?) {
            let all = g.FindAllBuildCache(TreeScope_Descendants, &text, &cache)?;
            for i in 0..all.Length()? {
                let e = all.GetElement(i)?;
                let Some(s) = dm(&e.CachedName()?.to_string()) else { continue };
                if open == Some(s.who.as_str()) { ui.ControlViewWalker()?.GetParentElement(&e)?.GetCurrentPatternAs::<IUIAutomationInvokePattern>(UIA_InvokePatternId)?.Invoke()?; return Ok(l); }
                // la liste bouge pendant la lecture : une photo introuvable n'efface pas les autres
                let (w, mut e, mut at) = (ui.ControlViewWalker()?, e, None);
                for _ in 0..4 {
                    let Ok(r) = e.CurrentBoundingRectangle() else { break };
                    if square(&r) { at = Some(r); break; }
                    let Ok(p) = w.GetParentElement(&e) else { break };
                    e = p;
                }
                l.push((s, at));
            }
        }
        if open.is_some() { return Ok(l); }
        let all = root.FindAllBuildCache(TreeScope_Descendants, &item, &cache)?;
        for i in 0..all.Length()? { let e = all.GetElement(i)?; if let Some(s) = server(&e.CachedName()?.to_string()).filter(|s| !s.folder || !spread(&e)) { l.push((s, e.CurrentBoundingRectangle().ok().filter(square))); } }
        Ok(l)
    }
}

/// Dossier ouvert : ses serveurs sont dans la liste, chacun avec ses mentions.
fn spread(e: &IUIAutomationElement) -> bool { unsafe { e.GetCurrentPatternAs::<IUIAutomationExpandCollapsePattern>(UIA_ExpandCollapsePatternId).and_then(|p| p.CurrentExpandCollapseState()).is_ok_and(|s| s == ExpandCollapseState_Expanded) } }
fn square(r: &windows::Win32::Foundation::RECT) -> bool { let (w, h) = (r.right - r.left, r.bottom - r.top); (28..=160).contains(&w) && (w - h).abs() * 8 <= w }

fn small((w, h, px): &Px) -> Vec<u8> { if (*w, *h) == (16, 16) { px.clone() } else { crate::ui::canvas::resize(px, (*w, *h), (16, 16)) } }
/// Les onze pastilles de Discord : 1 à 9, « 9+ », puis le point.
fn references(exe: &str) -> Vec<Vec<u8>> {
    let find = || -> Option<Vec<Vec<u8>>> {
        let mods = Path::new(exe).parent()?.join("modules");
        let core = std::fs::read_dir(&mods).ok()?.flatten().find(|d| d.file_name().to_string_lossy().starts_with("discord_desktop_core"))?;
        let dir = core.path().join("discord_desktop_core\\app\\images\\badges");
        (1..=11).map(|i| {
            let f = wide(&dir.join(format!("badge-{i}.ico")).to_string_lossy());
            unsafe {
                let h = LoadImageW(None, PCWSTR(f.as_ptr()), IMAGE_ICON, 16, 16, LR_LOADFROMFILE).ok()?;
                let p = super::apps::hicon(h.0 as isize);
                let _ = DestroyIcon(HICON(h.0));
                Some(small(&p?))
            }
        }).collect()
    };
    find().unwrap_or_default()
}
/// 0 = messages sans mention, 1 à 9, 10 = « 9+ ». Sans modèle à comparer (autre version de Discord), 0 en attendant la description.
pub fn count(exe: &str, px: &Px) -> u8 {
    static SEEN: Mutex<Option<HashMap<String, Vec<Vec<u8>>>>> = Mutex::new(None);
    let mut s = SEEN.lock().unwrap();
    let l = s.get_or_insert_default().entry(exe.to_lowercase()).or_insert_with(|| references(exe));
    let p = small(px);
    let gap = |r: &Vec<u8>| r.iter().zip(&p).map(|(a, b)| a.abs_diff(*b) as u64).sum::<u64>();
    let i = l.iter().enumerate().min_by_key(|x| gap(x.1)).map_or(0, |x| x.0 + 1);
    if i > 10 { 0 } else { i as u8 }
}
/// La description ne sert que si Discord n'a pas ses modèles : celle de l'app classique a un cran de retard.
pub fn known(exe: &str) -> bool { !references(exe).is_empty() }
