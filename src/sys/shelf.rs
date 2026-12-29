//! Étagère : faire glisser des fichiers hors d'AyBar, vers n'importe quelle app.
use super::wide;
use windows::core::*;
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::IDataObject;
use windows::Win32::System::Ole::{DROPEFFECT_COPY, DROPEFFECT_LINK, DROPEFFECT_NONE};
use windows::Win32::UI::Shell::{Common::ITEMIDLIST, *};

/// Les fichiers, comme les donnerait l'Explorateur, même venus de plusieurs dossiers.
fn object(files: &[String]) -> Option<IDataObject> {
    unsafe {
        let ids: Vec<*mut ITEMIDLIST> = files.iter().filter_map(|f| { let (f, mut p) = (wide(f), std::ptr::null_mut()); SHParseDisplayName(PCWSTR(f.as_ptr()), None, &mut p, 0, None).ok()?; Some(p) }).collect();
        if ids.is_empty() { return None; }
        let l: Vec<*const ITEMIDLIST> = ids.iter().map(|p| *p as _).collect();
        let d = SHCreateShellItemArrayFromIDLists(&l).and_then(|a| a.BindToHandler::<_, IDataObject>(None, &BHID_DataObject));
        for p in ids { windows::Win32::System::Com::CoTaskMemFree(Some(p as _)); }
        d.ok()
    }
}
/// Bloque jusqu'au lâcher. Copie ou lien seulement : l'original ne quitte jamais sa place. Vrai si une app l'a pris.
pub fn drag(h: isize, files: &[String]) -> bool {
    let Some(d) = object(files) else { return false };
    unsafe { SHDoDragDrop(Some(HWND(h as _)), &d, None, DROPEFFECT_COPY | DROPEFFECT_LINK).is_ok_and(|e| e != DROPEFFECT_NONE) }
}

#[cfg(test)]
mod tests {
    #[test]
    fn de_vrais_fichiers() {
        use windows::Win32::{System::{Com::*, Ole::{OleInitialize, ReleaseStgMedium, CF_HDROP}}, UI::Shell::*};
        let root = std::env::temp_dir().join(format!("aybar-essai-etagere-{}", std::process::id()));
        let l: Vec<String> = ["a", "b"].iter().map(|d| { let d = root.join(d); std::fs::create_dir_all(&d).unwrap(); let f = d.join("x.txt"); std::fs::write(&f, "x").unwrap(); f.to_string_lossy().into() }).collect();
        unsafe {
            OleInitialize(None).unwrap();
            let d = super::object(&l).unwrap();
            let mut m = d.GetData(&FORMATETC { cfFormat: CF_HDROP.0, ptd: std::ptr::null_mut(), dwAspect: DVASPECT_CONTENT.0, lindex: -1, tymed: TYMED_HGLOBAL.0 as u32 }).unwrap();
            assert_eq!(DragQueryFileW(HDROP(m.u.hGlobal.0), u32::MAX, None), 2);
            ReleaseStgMedium(&mut m);
        }
        std::fs::remove_dir_all(root).unwrap();
    }
}
