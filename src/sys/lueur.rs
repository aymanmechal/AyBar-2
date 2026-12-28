//! Lueur, l'app qui pilote les LED : son API locale (127.0.0.1:6743), et rien d'autre.
use super::http;
use serde_json::{json, Value};

const PORT: u16 = 6743;
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Device { pub key: String, pub name: String, pub on: bool }
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Lueur { pub up: bool, pub installed: bool, pub mode: String, pub profile: String, pub auto: bool, pub bright: f32, pub color: String, pub linked: bool, pub leds: Vec<u32>, pub devices: Vec<Device> }
impl Lueur { pub fn lit(&self) -> bool { self.up && self.mode != "off" } }

fn call(path: &str, body: Option<Value>) -> Option<Value> {
    let b = body.map(|b| b.to_string());
    http::local(PORT, path, b.as_deref()).filter(|r| r.0 < 400).and_then(|r| serde_json::from_slice(&r.1).ok())
}
pub fn exe() -> Option<std::path::PathBuf> {
    let p = std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("Programs\\Lueur\\Lueur.exe");
    p.exists().then_some(p)
}
/// Couleurs « rrggbbrrggbb… » : la teinte à pleine intensité, sinon un écran sombre ne montrerait rien.
pub fn colors(s: &str) -> Vec<u32> {
    s.as_bytes().chunks(6).filter_map(|c| u32::from_str_radix(std::str::from_utf8(c).ok()?, 16).ok()).map(|v| {
        let p = [v >> 16 & 255, v >> 8 & 255, v & 255];
        let m = p[0].max(p[1]).max(p[2]);
        if m < 3 { 0x282828 } else { p.iter().fold(0, |a, x| (a << 8) | (x * 255 / m)) }
    }).collect()
}
pub fn load() -> Lueur {
    let Some(s) = call("/status", None) else { return Lueur { installed: exe().is_some(), ..Default::default() } };
    let t = |k: &str| s[k].as_str().unwrap_or("").to_string();
    let mode = t("mode");
    let leds = if mode == "off" { vec![] } else { call("/preview", None).map(|p| colors(p["outer"].as_str().filter(|x| !x.is_empty()).or(p["colors"].as_str()).unwrap_or(""))).unwrap_or_default() };
    let devices = call("/layout", None).and_then(|l| l["devices"].as_array().map(|l| l.iter().take(20).filter_map(|d| Some(Device {
        key: d["key"].as_str()?.into(), name: d["alias"].as_str().filter(|a| !a.is_empty()).or(d["name"].as_str()).unwrap_or("Appareil").into(), on: d["on"] != false,
    })).collect())).unwrap_or_default();
    Lueur { up: true, installed: true, mode, profile: t("profile"), auto: s["auto_cine"] == true, bright: (s["brightness"].as_f64().unwrap_or(0.) / 100.) as f32, color: t("static_color"), linked: s["connected"] == true, leds, devices }
}
#[derive(Clone, Debug, PartialEq)]
pub enum Cmd { Toggle, Mode(&'static str), Profile(&'static str), Auto(bool), Color(u32), Bright(f32), Device(String, bool), /// Aube du réveil, par-dessus l'ambiance : couleur et luminosité ; rien : fin en fondu.
    Dawn(Option<(u32, f32)>) }
pub fn send(c: &Cmd) {
    let (p, b) = match c {
        Cmd::Toggle => ("/toggle".into(), None),
        Cmd::Mode(m) => (format!("/mode?name={m}"), None),
        Cmd::Profile(m) => (format!("/profile?name={m}"), None),
        Cmd::Auto(on) => (format!("/auto?on={}", *on as u8), None),
        Cmd::Color(c) => (format!("/color?hex={c:06x}"), None),
        Cmd::Bright(v) => (format!("/brightness?v={:.0}", v * 100.), None),
        Cmd::Dawn(None) => ("/stop?channel=aybar-aube".into(), None),
        Cmd::Dawn(Some((c, v))) => ("/play?channel=aybar-aube&force=1".into(), Some(json!({ "effect": { "name": "aybar-aube", "label": "Réveil AyBar", "base": "black", "priority": 4, "fade_in": 0, "fade_out": 3000, "steps": [{ "ms": 0, "type": "solid", "color": format!("{c:06x}"), "opacity": v }] } }))),
        Cmd::Device(k, on) => ("/device/set".into(), Some(json!({ "key": k, "on": on }))),
    };
    call(&p, b);
}
#[cfg(test)]
mod tests {
    #[test]
    fn couleurs_des_led() { assert_eq!(super::colors("7f0000000000zz"), [0xff0000, 0x282828]); }
}
