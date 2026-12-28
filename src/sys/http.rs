//! Une requête HTTPS (WinHTTP, déjà dans Windows). À appeler hors du fil de l'interface.
use super::wide;
use windows::core::*;
use windows::Win32::Networking::WinHttp::*;

struct H(*mut std::ffi::c_void);
impl Drop for H { fn drop(&mut self) { unsafe { let _ = WinHttpCloseHandle(self.0); } } }

pub fn get(host: &str, path: &str, headers: &str) -> Option<(u32, Vec<u8>)> {
    unsafe {
        let ok = |h: *mut std::ffi::c_void| (!h.is_null()).then_some(H(h));
        let s = ok(WinHttpOpen(w!("AyBar"), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, None, None, 0))?;
        let _ = WinHttpSetTimeouts(s.0, 8000, 8000, 10000, 15000);
        let c = ok(WinHttpConnect(s.0, &HSTRING::from(host), 443, 0))?;
        let r = ok(WinHttpOpenRequest(c.0, w!("GET"), &HSTRING::from(path), None, None, std::ptr::null(), WINHTTP_FLAG_SECURE))?;
        let hd = wide(headers);
        WinHttpSendRequest(r.0, (!headers.is_empty()).then_some(&hd[..hd.len() - 1]), None, 0, 0, 0).ok()?;
        WinHttpReceiveResponse(r.0, std::ptr::null_mut()).ok()?;
        let (mut code, mut n) = (0u32, 4u32);
        WinHttpQueryHeaders(r.0, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, None, Some(&mut code as *mut _ as _), &mut n, std::ptr::null_mut()).ok()?;
        let mut o = vec![];
        let mut b = [0u8; 16384];
        loop {
            let mut got = 0;
            WinHttpReadData(r.0, b.as_mut_ptr() as _, b.len() as u32, &mut got).ok()?;
            if got == 0 || o.len() > 8 << 20 { break; }
            o.extend_from_slice(&b[..got as usize]);
        }
        Some((code, o))
    }
}
pub fn json(host: &str, path: &str) -> Option<serde_json::Value> { get(host, path, "").filter(|r| r.0 == 200).and_then(|r| serde_json::from_slice(&r.1).ok()) }
pub fn enc(s: &str) -> String { s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect() }
