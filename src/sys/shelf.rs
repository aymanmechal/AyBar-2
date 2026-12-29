//! Étagère : faire glisser des fichiers hors d'AyBar, vers n'importe quelle app.
use super::wide;
use windows::core::*;
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::IDataObject;
use windows::Win32::System::Ole::{DROPEFFECT_COPY, DROPEFFECT_LINK, DROPEFFECT_NONE};
use windows::Win32::UI::Shell::{Common::ITEMIDLIST, *};

/// Bloque jusqu'au lâcher. Copie ou lien seulement : l'original ne quitte jamais sa place. Vrai si une app l'a pris.
pub fn drag(h: isize, files: &[String]) -> bool {
    unsafe {
        let ids: Vec<*mut ITEMIDLIST> = files.iter().filter_map(|f| { let (f, mut p) = (wide(f), std::ptr::null_mut()); SHParseDisplayName(PCWSTR(f.as_ptr()), None, &mut p, 0, None).ok()?; Some(p) }).collect();
        if ids.is_empty() { return false; }
        let l: Vec<*const ITEMIDLIST> = ids.iter().map(|p| *p as _).collect();
        let r = SHCreateDataObject::<_, IDataObject>(None, Some(&l), None).and_then(|d| SHDoDragDrop(Some(HWND(h as _)), &d, None, DROPEFFECT_COPY | DROPEFFECT_LINK));
        for p in ids { windows::Win32::System::Com::CoTaskMemFree(Some(p as _)); }
        r.is_ok_and(|e| e != DROPEFFECT_NONE)
    }
}
