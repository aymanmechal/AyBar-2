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
fn read(h: isize, open: Option<&str>) -> windows::core::Result<Vec<Sender>> {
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
                l.push(s);
            }
        }
        if open.is_some() { return Ok(l); }
        let all = root.FindAllBuildCache(TreeScope_Descendants, &item, &cache)?;
        for i in 0..all.Length()? { if let Some(s) = server(&all.GetElement(i)?.CachedName()?.to_string()) { l.push(s); } }
        Ok(l)
    }
}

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
