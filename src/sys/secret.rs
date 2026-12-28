//! Mots de passe et jetons : chiffrés par Windows pour cette session (DPAPI), dans leur propre fichier. Jamais dans le journal.
use windows::Win32::Foundation::{LocalFree, HLOCAL};
use windows::Win32::Security::Cryptography::*;

fn file(name: &str) -> std::path::PathBuf { crate::core::config::dir().join(format!("{name}.bin")) }
fn run(b: &[u8], lock: bool) -> Option<Vec<u8>> {
    let i = CRYPT_INTEGER_BLOB { cbData: b.len() as u32, pbData: b.as_ptr() as *mut u8 };
    let mut o = CRYPT_INTEGER_BLOB::default();
    unsafe {
        if lock { CryptProtectData(&i, None, None, None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut o) } else { CryptUnprotectData(&i, None, None, None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut o) }.ok()?;
        let v = std::slice::from_raw_parts(o.pbData, o.cbData as usize).to_vec();
        LocalFree(Some(HLOCAL(o.pbData as _)));
        Some(v)
    }
}
pub fn read<T: serde::de::DeserializeOwned>(name: &str) -> Option<T> { serde_json::from_slice(&run(&std::fs::read(file(name)).ok()?, false)?).ok() }
pub fn write<T: serde::Serialize>(name: &str, v: &T) -> bool { serde_json::to_vec(v).ok().and_then(|b| run(&b, true)).is_some_and(|b| { let _ = std::fs::create_dir_all(crate::core::config::dir()); std::fs::write(file(name), b).is_ok() }) }
pub fn forget(name: &str) { let _ = std::fs::remove_file(file(name)); }
#[cfg(test)]
mod tests {
    #[test]
    fn aller_retour() {
        let c = super::run(b"secret", true).unwrap();
        assert!(!c.windows(6).any(|w| w == b"secret"));
        assert_eq!(super::run(&c, false).unwrap(), b"secret");
    }
}
