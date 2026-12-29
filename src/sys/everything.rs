//! Everything (voidtools) : l'installer une fois, puis le garder lancé. La recherche elle-même est dans `files.rs`.
use super::{http, text, wide};
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Security::{Cryptography::*, WinTrust::*};
use windows::Win32::System::{Registry::*, Threading::*};
use windows::Win32::UI::{Shell::*, WindowsAndMessaging::*};

const SITE: &str = "https://www.voidtools.com/";
const SIGNER: &str = "voidtools PTY LTD";

pub fn running() -> bool { unsafe { FindWindowW(w!("EVERYTHING_TASKBAR_NOTIFICATION"), None).is_ok() } }
pub fn exe() -> Option<PathBuf> {
    let dir = |k: &str, sub: &str| Some(PathBuf::from(std::env::var_os(k)?).join(sub).join("Everything\\Everything.exe"));
    [dir("ProgramFiles", ""), dir("ProgramFiles(x86)", ""), dir("LOCALAPPDATA", "Programs")].into_iter().flatten().find(|p| p.is_file())
}
/// Avec son service, Everything se lance sans jamais redemander l'accord de Windows.
pub fn service() -> bool {
    let mut k = HKEY::default();
    unsafe { let ok = RegOpenKeyExW(HKEY_LOCAL_MACHINE, w!("SYSTEM\\CurrentControlSet\\Services\\Everything"), None, KEY_READ, &mut k).is_ok(); if ok { let _ = RegCloseKey(k); } ok }
}
/// Lancé près de l'horloge, sans ouvrir sa fenêtre.
pub fn start() { if let Some(e) = exe() { unsafe { ShellExecuteW(None, w!("open"), &HSTRING::from(e.as_path()), w!("-startup"), None, SW_HIDE); } } }

/// Dernier installeur stable cité par la page des téléchargements.
fn setup(page: &str) -> Option<&str> {
    page.split("href=\"/").skip(1).filter_map(|s| s.split('"').next()).find(|f| f.starts_with("Everything-1.4.") && f.ends_with(".x64-Setup.exe") && !f.contains("Lite") && f.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-'))
}
/// Signature valide : le nom de celui qui a signé.
fn signer(file: &Path) -> Option<String> {
    unsafe {
        let p = HSTRING::from(file);
        let mut f = WINTRUST_FILE_INFO { cbStruct: size_of::<WINTRUST_FILE_INFO>() as u32, pcwszFilePath: PCWSTR(p.as_ptr()), ..Default::default() };
        let mut d = WINTRUST_DATA { cbStruct: size_of::<WINTRUST_DATA>() as u32, dwUIChoice: WTD_UI_NONE, fdwRevocationChecks: WTD_REVOKE_NONE, dwUnionChoice: WTD_CHOICE_FILE, dwStateAction: WTD_STATEACTION_VERIFY, Anonymous: WINTRUST_DATA_0 { pFile: &mut f }, ..Default::default() };
        let mut g = WINTRUST_ACTION_GENERIC_VERIFY_V2;
        let none = HWND(INVALID_HANDLE_VALUE.0);
        let ok = WinVerifyTrust(none, &mut g, &mut d as *mut _ as _) == 0;
        let name = ok.then(|| {
            let c = WTHelperGetProvCertFromChain(WTHelperGetProvSignerFromChain(WTHelperProvDataFromStateData(d.hWVTStateData), 0, false, 0), 0);
            let mut b = [0u16; 256];
            if !c.is_null() { CertGetNameStringW((*c).pCert, CERT_NAME_SIMPLE_DISPLAY_TYPE, 0, None, Some(&mut b)); }
            text(&b)
        });
        d.dwStateAction = WTD_STATEACTION_CLOSE;
        WinVerifyTrust(none, &mut g, &mut d as *mut _ as _);
        name
    }
}
/// Télécharge l'installeur officiel, vérifie sa signature, l'installe avec son service et lance Everything. Windows demande l'accord une fois.
pub fn install() -> std::result::Result<(), &'static str> {
    let get = |u: &str| http::url("GET", u, "", None).filter(|r| r.0 == 200).map(|r| r.1).ok_or("Téléchargement impossible");
    let page = get(&format!("{SITE}downloads/"))?;
    let page = String::from_utf8_lossy(&page);
    let name = setup(&page).ok_or("Installeur introuvable")?;
    let file = std::env::temp_dir().join(name);
    std::fs::write(&file, get(&format!("{SITE}{name}"))?).map_err(|_| "Téléchargement impossible")?;
    // gardé ouvert en lecture seule : personne ne peut le changer entre la vérification et l'installation
    let hold = std::fs::OpenOptions::new().read(true).share_mode(1).open(&file).map_err(|_| "Téléchargement impossible")?;
    let r = if signer(&file).as_deref() == Some(SIGNER) { run(&file) } else { Err("Fichier refusé : signature inconnue") };
    drop(hold);
    let _ = std::fs::remove_file(&file);
    r?;
    start();
    Ok(())
}
fn run(setup: &Path) -> std::result::Result<(), &'static str> {
    let to = PathBuf::from(std::env::var_os("ProgramFiles").unwrap_or_default()).join("Everything\\Everything.exe");
    let args = wide(&format!("/d /s /c \"\"{}\" /S & \"{}\" -install-service\"", setup.display(), to.display()));
    let cmd = wide(&format!("{}\\System32\\cmd.exe", std::env::var("WINDIR").unwrap_or_default()));
    unsafe {
        let mut i = SHELLEXECUTEINFOW { cbSize: size_of::<SHELLEXECUTEINFOW>() as u32, fMask: SEE_MASK_NOCLOSEPROCESS, lpVerb: w!("runas"), lpFile: PCWSTR(cmd.as_ptr()), lpParameters: PCWSTR(args.as_ptr()), nShow: SW_HIDE.0, ..Default::default() };
        ShellExecuteExW(&mut i).map_err(|_| "Accord de Windows refusé")?;
        WaitForSingleObject(i.hProcess, 180_000);
        let _ = CloseHandle(i.hProcess);
    }
    if to.is_file() { Ok(()) } else { Err("Installation pas terminée") }
}
#[cfg(test)]
mod tests {
    #[test]
    fn stable_64_bits() {
        let p = r#"<a href="/Everything-1.5.0.1427b.x64-Setup.exe"> <a href="/Everything-1.4.1.1032.x64.Lite-Setup.exe"> <a href="/Everything-1.4.1.1032.x86-Setup.exe"> <a href="/Everything-1.4.1.1032.x64-Setup.exe">"#;
        assert_eq!(super::setup(p), Some("Everything-1.4.1.1032.x64-Setup.exe"));
        assert_eq!(super::setup("<a href=\"/Everything-1.4.1&calc.x64-Setup.exe\">"), None);
    }
    #[test]
    fn signature() {
        let w = std::path::PathBuf::from(std::env::var("WINDIR").unwrap());
        assert!(super::signer(&w.join("explorer.exe")).is_some_and(|n| n.starts_with("Microsoft")));
        assert_eq!(super::signer(&std::env::current_exe().unwrap()), None);
    }
}
