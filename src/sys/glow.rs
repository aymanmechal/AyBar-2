//! Proposer Lueur à qui a du matériel à LED : reconnaître la marque sans rien ouvrir, puis l'installer à la demande.
use super::{http, install::sha256};
use std::os::windows::{fs::OpenOptionsExt, process::CommandExt};
use windows::Win32::UI::Input::*;

const FROM: &str = "https://github.com/aymanmechal/Lueur/releases/download/";
/// Marque d'un clavier, d'une souris ou d'une manette à LED, d'après son numéro.
fn brand(vid: u32, pid: u32) -> Option<&'static str> {
    Some(match vid {
        0x1B1C => "Corsair", 0x1532 => "Razer", 0x1038 => "SteelSeries", 0x0951 => "HyperX", 0x1E7D => "Roccat", 0x2516 => "Cooler Master", 0x31E3 => "Wooting",
        // Logitech vend surtout du matériel sans LED : seulement les numéros de sa gamme de jeu
        0x046D if matches!(pid, 0xC07D | 0xC07E | 0xC081..=0xC09F | 0xC32B..=0xC34F | 0xC539..=0xC547) => "Logitech G",
        // manettes PlayStation 4 et 5 : leur barre lumineuse
        0x054C if matches!(pid, 0x05C4 | 0x09CC | 0x0CE6 | 0x0DF2) => "PlayStation",
        _ => return None,
    })
}
/// « \\\\?\\HID#VID_1B1C&PID_1B3D… » → (0x1B1C, 0x1B3D).
fn ids(name: &str) -> Option<(u32, u32)> {
    let n = name.to_uppercase();
    let hex = |k: &str| u32::from_str_radix(n.split(k).nth(1)?.get(..4)?, 16).ok();
    Some((hex("VID_")?, hex("PID_")?))
}
/// Windows donne la liste des claviers, souris et manettes : aucun appareil n'est ouvert.
pub fn found() -> Option<&'static str> {
    unsafe {
        let one = size_of::<RAWINPUTDEVICELIST>() as u32;
        let mut n = 0;
        GetRawInputDeviceList(None, &mut n, one);
        let mut l = vec![RAWINPUTDEVICELIST::default(); n as usize + 4];
        n = l.len() as u32;
        let n = GetRawInputDeviceList(Some(l.as_mut_ptr()), &mut n, one);
        if n == u32::MAX { return None; }
        l.iter().take(n as usize).find_map(|d| {
            let mut b = [0u16; 512];
            let mut len = b.len() as u32;
            GetRawInputDeviceInfoW(Some(d.hDevice), RIDI_DEVICENAME, Some(b.as_mut_ptr() as _), &mut len);
            let (v, p) = ids(&super::text(&b))?;
            brand(v, p)
        })
    }
}
/// Logiciel de marque déjà lancé : deux apps qui pilotent les mêmes LED se gênent.
pub fn rival() -> Option<&'static str> {
    const L: [(&str, &str); 7] = [("icue.exe", "iCUE"), ("razerappengine.exe", "Razer Synapse"), ("razer synapse 3.exe", "Razer Synapse"), ("lghub.exe", "Logitech G HUB"), ("steelseriesgg.exe", "SteelSeries GG"), ("armourycrate.exe", "Armoury Crate"), ("signalrgb.exe", "SignalRGB")];
    let l = super::stats::names();
    L.iter().find(|x| l.iter().any(|n| n.eq_ignore_ascii_case(x.0))).map(|x| x.1)
}
/// Installeur de la dernière version : adresse et empreinte.
fn setup(v: &serde_json::Value) -> Option<(String, String)> {
    v["assets"].as_array()?.iter().find_map(|a| {
        let (n, u) = (a["name"].as_str()?, a["browser_download_url"].as_str()?);
        (n.starts_with("Lueur-Setup-") && n.ends_with(".exe") && u.starts_with(FROM)).then_some((u.to_string(), a["digest"].as_str()?.strip_prefix("sha256:")?.to_lowercase()))
    })
}
/// Télécharge Lueur, vérifie son empreinte et l'installe sans fenêtre ni droits d'administrateur. Il se lance seul, en fond.
pub fn install() -> Result<(), &'static str> {
    const LOST: &str = "Téléchargement impossible";
    let (url, sum) = http::json("api.github.com", "/repos/aymanmechal/Lueur/releases/latest").as_ref().and_then(setup).ok_or(LOST)?;
    let (host, path) = http::split(&url).ok_or(LOST)?;
    let mut b = vec![];
    http::Conn::open(host, 443).and_then(|c| c.ask("GET", path, "", None, |x| { b.extend_from_slice(x); b.len() <= 80 << 20 })).filter(|r| r.0 == 200).ok_or(LOST)?;
    if sha256(&b) != sum { return Err("Fichier abîmé : il est ignoré"); }
    let file = std::env::temp_dir().join("Lueur-Setup-AyBar.exe");
    std::fs::write(&file, &b).map_err(|_| LOST)?;
    // gardé ouvert en lecture seule, puis relu : c'est bien ce fichier-là qui est lancé
    let hold = std::fs::OpenOptions::new().read(true).share_mode(1).open(&file).map_err(|_| LOST)?;
    let same = std::fs::read(&file).is_ok_and(|b| sha256(&b) == sum);
    let ok = same && std::process::Command::new(&file).args(["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/UPDATE"]).creation_flags(0x0800_0000).status().is_ok_and(|s| s.success());
    drop(hold);
    let _ = std::fs::remove_file(&file);
    if ok && super::lueur::exe().is_some() { Ok(()) } else { Err("Installation pas terminée") }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn brands() {
        let b = |n: &str| ids(n).and_then(|x| brand(x.0, x.1));
        assert_eq!(b(r"\\?\HID#VID_1B1C&PID_1B3D&MI_00#7&1"), Some("Corsair"));
        assert_eq!(b(r"\\?\HID#VID_046D&PID_C08B&MI_00#7&1"), Some("Logitech G"));
        assert_eq!((b(r"\\?\HID#VID_046D&PID_C31C#7"), b(r"\\?\ACPI#PNP0303#4"), b("")), (None, None, None), "clavier de bureau : rien à proposer");
    }
    #[test]
    fn release() {
        let a = |n: &str, u: &str| serde_json::json!({ "assets": [{ "name": n, "browser_download_url": u, "digest": "sha256:AB" }] });
        assert_eq!(setup(&a("Lueur-Setup-2.0.0.exe", &format!("{FROM}v2.0.0/x.exe"))).map(|x| x.1), Some("ab".into()));
        assert!(setup(&a("Lueur-Setup-2.0.0.exe", "https://ailleurs.fr/x.exe")).is_none() && setup(&a("SHA256SUMS.txt", FROM)).is_none());
    }
}
