//! Une requête HTTPS, ou HTTP vers ce PC (WinHTTP, déjà dans Windows). À appeler hors du fil de l'interface.
use super::wide;
use windows::core::*;
use windows::Win32::Networking::WinHttp::*;

struct H(*mut std::ffi::c_void);
impl Drop for H { fn drop(&mut self) { unsafe { let _ = WinHttpCloseHandle(self.0); } } }

type Answer = Option<(u32, Vec<u8>)>;
pub fn get(host: &str, path: &str, headers: &str) -> Answer { send("GET", host, 443, path, headers, None) }
/// App de ce PC qui écoute sur 127.0.0.1. Avec un corps : POST en JSON.
pub fn local(port: u16, path: &str, body: Option<&str>) -> Answer { send(if body.is_some() { "POST" } else { "GET" }, "127.0.0.1", port, path, if body.is_some() { "Content-Type: application/json" } else { "" }, body) }
/// Adresse complète, en HTTPS seulement.
pub fn url(method: &str, url: &str, headers: &str, body: Option<&str>) -> Answer { let (h, p) = split(url)?; send(method, h, 443, p, headers, body) }
/// « https://hôte:443/chemin » → (hôte, chemin).
pub fn split(url: &str) -> Option<(&str, &str)> {
    let u = url.strip_prefix("https://").or_else(|| url.strip_prefix("webcal://"))?;
    let (h, p) = u.find('/').map(|i| u.split_at(i)).unwrap_or((u, "/"));
    Some((h.strip_suffix(":443").unwrap_or(h), p))
}
fn send(method: &str, host: &str, port: u16, path: &str, headers: &str, body: Option<&str>) -> Answer {
    let web = port == 443;
    unsafe {
        let ok = |h: *mut std::ffi::c_void| (!h.is_null()).then_some(H(h));
        let s = ok(WinHttpOpen(w!("AyBar"), if web { WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY } else { WINHTTP_ACCESS_TYPE_NO_PROXY }, None, None, 0))?;
        let _ = if web { WinHttpSetTimeouts(s.0, 8000, 8000, 10000, 15000) } else { WinHttpSetTimeouts(s.0, 500, 700, 1500, 1500) };
        let c = ok(WinHttpConnect(s.0, &HSTRING::from(host), port, 0))?;
        let r = ok(WinHttpOpenRequest(c.0, &HSTRING::from(method), &HSTRING::from(path), None, None, std::ptr::null(), if web { WINHTTP_FLAG_SECURE } else { Default::default() }))?;
        let hd = wide(headers);
        WinHttpSendRequest(r.0, (!headers.is_empty()).then_some(&hd[..hd.len() - 1]), body.map(|b| b.as_ptr() as _), body.map_or(0, |b| b.len() as u32), body.map_or(0, |b| b.len() as u32), 0).ok()?;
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

#[cfg(test)]
mod tests {
    #[test]
    fn adresses() {
        assert_eq!(super::split("https://p12-caldav.icloud.com:443/1/cal/"), Some(("p12-caldav.icloud.com", "/1/cal/")));
        assert_eq!(super::split("webcal://a.fr"), Some(("a.fr", "/")));
        assert_eq!(super::split("http://a.fr/x"), None);
    }
}
