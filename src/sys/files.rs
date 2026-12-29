//! Fichiers : recherche instantanée par Everything (voidtools), s'il est lancé.
use super::text;
use std::sync::{Mutex, OnceLock};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::System::DataExchange::COPYDATASTRUCT;
use windows::Win32::UI::WindowsAndMessaging::*;

pub struct File { pub name: String, pub dir: String, pub folder: bool }
static GOT: OnceLock<Mutex<Option<Vec<File>>>> = OnceLock::new();
const REPLY: usize = 0xA2;

unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if m == WM_COPYDATA {
        let c = &*(l.0 as *const COPYDATASTRUCT);
        if c.dwData == REPLY { *GOT.get_or_init(Default::default).lock().unwrap() = Some(parse(std::slice::from_raw_parts(c.lpData as *const u8, c.cbData as usize))); return LRESULT(1); }
    }
    DefWindowProcW(h, m, w, l)
}
/// Réponse EVERYTHING_IPC_LISTW : 7 entiers, puis (drapeaux, position du nom, position du dossier) par fichier.
fn parse(b: &[u8]) -> Vec<File> {
    let n = |i: usize| b.get(i..i + 4).map(|x| u32::from_le_bytes(x.try_into().unwrap()) as usize).unwrap_or(0);
    let s = |o: usize| { let w: Vec<u16> = b.get(o..).unwrap_or(&[]).chunks_exact(2).map(|x| u16::from_le_bytes([x[0], x[1]])).take_while(|c| *c != 0).collect(); text(&w) };
    (0..n(20)).map(|i| 28 + i * 12).filter(|o| o + 12 <= b.len()).map(|o| File { folder: n(o) & 1 == 1, name: s(n(o + 4)), dir: s(n(o + 8)) }).collect()
}
/// Sa liste de fichiers est prête. Faux juste après son lancement, le temps qu'il la prépare.
pub fn ready() -> bool { unsafe { FindWindowW(w!("EVERYTHING_TASKBAR_NOTIFICATION"), None).is_ok_and(|h| { let mut r = 0; SendMessageTimeoutW(h, WM_USER, WPARAM(401), LPARAM(0), SMTO_ABORTIFHUNG, 1000, Some(&mut r)); r != 0 }) } }
/// `None` : Everything n'est pas lancé. À appeler depuis un fil de fond (attend la réponse, 1 s au plus).
pub fn search(q: &str, max: u32) -> Option<Vec<File>> {
    unsafe {
        let ev = FindWindowW(w!("EVERYTHING_TASKBAR_NOTIFICATION"), None).ok()?;
        thread_local!(static W: std::cell::Cell<isize> = const { std::cell::Cell::new(0) });
        if W.get() == 0 {
            let c = WNDCLASSW { lpfnWndProc: Some(proc), lpszClassName: w!("AyBar2Fichiers"), ..Default::default() };
            RegisterClassW(&c);
            W.set(CreateWindowExW(Default::default(), w!("AyBar2Fichiers"), None, Default::default(), 0, 0, 0, 0, Some(HWND_MESSAGE), None, None, None).ok()?.0 as isize);
        }
        let me = W.get();
        let mut b: Vec<u8> = vec![];
        for v in [me as u32, REPLY as u32, 0, 0, max] { b.extend_from_slice(&v.to_le_bytes()); }
        for c in q.encode_utf16().chain([0]) { b.extend_from_slice(&c.to_le_bytes()); }
        *GOT.get_or_init(Default::default).lock().unwrap() = None;
        let c = COPYDATASTRUCT { dwData: 2, cbData: b.len() as u32, lpData: b.as_ptr() as _ };
        let mut r = 0;
        SendMessageTimeoutW(ev, WM_COPYDATA, WPARAM(me as usize), LPARAM(&c as *const _ as isize), SMTO_ABORTIFHUNG, 1000, Some(&mut r));
        if r == 0 { return Some(vec![]); }
        let end = std::time::Instant::now() + std::time::Duration::from_millis(1000);
        let mut m = MSG::default();
        while std::time::Instant::now() < end {
            while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() { DispatchMessageW(&m); }
            if let Some(l) = GOT.get_or_init(Default::default).lock().unwrap().take() { return Some(l); }
            MsgWaitForMultipleObjects(None, false, 50, QS_ALLINPUT);
        }
        Some(vec![])
    }
}
#[cfg(test)]
mod tests {
    #[test]
    fn reponse_everything() {
        let mut b: Vec<u8> = [0u32, 1, 1, 0, 1, 1, 0, 0, 40, 46].iter().flat_map(|v| v.to_le_bytes()).collect();
        for c in "ab\0D:\\é\0".encode_utf16() { b.extend_from_slice(&c.to_le_bytes()); }
        let l = super::parse(&b);
        assert_eq!((l.len(), l[0].name.as_str(), l[0].dir.as_str(), l[0].folder), (1, "ab", "D:\\é", false));
        assert!(super::parse(&[1, 2, 3]).is_empty());
    }
}
