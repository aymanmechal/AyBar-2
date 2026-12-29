//! Texte à l'écran : on entoure une zone, Windows lit ce qui est écrit. Tout se passe sur ce PC, sur un fil à part.
use std::cell::RefCell;
use windows::core::*;
use windows::Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap};
use windows::Media::Ocr::OcrEngine;
use windows::Storage::Streams::DataWriter;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::{ReleaseCapture, SetCapture, VK_ESCAPE};
use windows::Win32::UI::WindowsAndMessaging::*;

/// Couleur percée dans le voile : on y voit l'écran tel quel.
const HOLE: COLORREF = COLORREF(0x00FE01FE);
#[derive(Default)]
struct Drag { from: Option<POINT>, to: POINT, done: Option<RECT>, end: bool }
thread_local! { static D: RefCell<Drag> = RefCell::default(); }
fn area(a: POINT, b: POINT) -> RECT { RECT { left: a.x.min(b.x), top: a.y.min(b.y), right: a.x.max(b.x), bottom: a.y.max(b.y) } }

unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let at = || POINT { x: (l.0 & 0xffff) as i16 as i32, y: (l.0 >> 16 & 0xffff) as i16 as i32 };
    match m {
        WM_LBUTTONDOWN => { SetCapture(h); D.with_borrow_mut(|d| (d.from, d.to) = (Some(at()), at())); }
        WM_MOUSEMOVE => { if D.with_borrow_mut(|d| { d.to = at(); d.from.is_some() }) { let _ = InvalidateRect(Some(h), None, false); } }
        WM_LBUTTONUP => { let _ = ReleaseCapture(); D.with_borrow_mut(|d| { d.done = d.from.map(|f| area(f, at())); d.end = true; }); }
        WM_RBUTTONUP | WM_CLOSE => D.with_borrow_mut(|d| d.end = true),
        WM_KEYDOWN if w.0 == VK_ESCAPE.0 as usize => D.with_borrow_mut(|d| d.end = true),
        WM_ERASEBKGND => return LRESULT(1),
        WM_PAINT => {
            let mut p = PAINTSTRUCT::default();
            let dc = BeginPaint(h, &mut p);
            let mut all = RECT::default();
            let _ = GetClientRect(h, &mut all);
            if let Some(r) = D.with_borrow(|d| d.from.map(|f| area(f, d.to))) {
                let b = CreateSolidBrush(HOLE);
                FillRect(dc, &r, b);
                let _ = DeleteObject(b.into());
                ExcludeClipRect(dc, r.left, r.top, r.right, r.bottom);
            }
            FillRect(dc, &all, HBRUSH(GetStockObject(BLACK_BRUSH).0));
            let _ = EndPaint(h, &p);
        }
        _ => return DefWindowProcW(h, m, w, l),
    }
    LRESULT(0)
}
/// La zone entourée, en pixels de l'écran ; rien si on a renoncé.
fn zone() -> Option<RECT> {
    unsafe {
        let i = GetModuleHandleW(None).ok()?;
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(proc), hInstance: i.into(), lpszClassName: w!("AyBar2Zone"), hCursor: LoadCursorW(None, IDC_CROSS).ok()?, ..Default::default() });
        let g = |n| GetSystemMetrics(n);
        let (x, y) = (g(SM_XVIRTUALSCREEN), g(SM_YVIRTUALSCREEN));
        D.set(Drag::default());
        let h = CreateWindowExW(WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST, w!("AyBar2Zone"), w!("Entoure le texte à copier"), WS_POPUP, x, y, g(SM_CXVIRTUALSCREEN), g(SM_CYVIRTUALSCREEN), None, None, Some(i.into()), None).ok()?;
        let _ = SetLayeredWindowAttributes(h, HOLE, 96, LWA_ALPHA | LWA_COLORKEY);
        let _ = ShowWindow(h, SW_SHOW);
        let _ = SetForegroundWindow(h);
        let mut m = MSG::default();
        while !D.with_borrow(|d| d.end) && GetMessageW(&mut m, None, 0, 0).as_bool() { DispatchMessageW(&m); }
        let _ = DestroyWindow(h);
        let r = D.with_borrow(|d| d.done)?;
        (r.right - r.left > 5 && r.bottom - r.top > 5).then_some(RECT { left: r.left + x, top: r.top + y, right: r.right + x, bottom: r.bottom + y })
    }
}
/// Image de l'écran, agrandie `k` fois : la lecture rate les petites lettres.
fn grab(r: RECT, k: i32) -> Option<(i32, i32, Vec<u8>)> {
    unsafe {
        let (w, h) = (r.right - r.left, r.bottom - r.top);
        let screen = GetDC(None);
        let dc = CreateCompatibleDC(Some(screen));
        let i = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w * k, biHeight: -h * k, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
        let mut bits = std::ptr::null_mut();
        let b = CreateDIBSection(Some(dc), &i, DIB_RGB_COLORS, &mut bits, None, 0);
        let o = b.as_ref().ok().filter(|_| !bits.is_null()).and_then(|b| {
            let was = SelectObject(dc, (*b).into());
            SetStretchBltMode(dc, HALFTONE);
            let ok = StretchBlt(dc, 0, 0, w * k, h * k, Some(screen), r.left, r.top, w, h, SRCCOPY).as_bool();
            let _ = GdiFlush();
            let mut v = std::slice::from_raw_parts(bits as *const u8, (w * k * h * k * 4) as usize).to_vec();
            for p in v.chunks_exact_mut(4) { p[3] = 255; }
            SelectObject(dc, was);
            ok.then_some((w * k, h * k, v))
        });
        if let Ok(b) = b { let _ = DeleteObject(b.into()); }
        let _ = DeleteDC(dc);
        ReleaseDC(None, screen);
        o
    }
}
fn read(w: i32, h: i32, px: &[u8]) -> Result<Vec<String>> {
    let d = DataWriter::new()?;
    d.WriteBytes(px)?;
    let b = SoftwareBitmap::CreateCopyFromBuffer(&d.DetachBuffer()?, BitmapPixelFormat::Bgra8, w, h)?;
    let r = OcrEngine::TryCreateFromUserProfileLanguages()?.RecognizeAsync(&b)?.join()?;
    r.Lines()?.into_iter().map(|l| Ok(l.Text()?.to_string())).collect()
}
/// Rien : on a renoncé. Sinon le texte, ou pourquoi il n'y en a pas.
pub fn pick() -> Option<std::result::Result<String, String>> {
    let r = zone()?;
    // le voile doit avoir quitté l'écran
    std::thread::sleep(std::time::Duration::from_millis(120));
    let max = OcrEngine::MaxImageDimension().unwrap_or(2600) as i32;
    let side = (r.right - r.left).max(r.bottom - r.top);
    let Some((w, h, px)) = (side <= max).then(|| grab(r, (max / side).clamp(1, 2))).flatten() else { return Some(Err("Zone trop grande : entoure moins large".into())) };
    Some(match read(w, h, &px) {
        Ok(l) if l.iter().all(|x| x.trim().is_empty()) => Err("Aucun texte trouvé dans cette zone".into()),
        Ok(l) => Ok(l.join("\n")),
        Err(e) => { super::log(&format!("texte à l'écran : {e}")); Err("Windows n'a pas de langue pour lire ici".into()) }
    })
}
