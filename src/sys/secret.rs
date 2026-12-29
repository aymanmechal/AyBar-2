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
pub fn hash(b: &[u8]) -> Option<[u8; 32]> { let mut o = [0u8; 32]; unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, None, b, &mut o) }.is_ok().then_some(o) }
/// Connexion sans code secret (PKCE) : un mot tiré au sort, et son empreinte à montrer d'abord.
pub fn pkce() -> Option<(String, String)> {
    let mut b = [0u8; 32];
    unsafe { BCryptGenRandom(None, &mut b, BCRYPT_USE_SYSTEM_PREFERRED_RNG) }.is_ok().then_some(())?;
    let word: String = b.iter().map(|x| format!("{x:02x}")).collect();
    let mark = super::cal::b64(&hash(word.as_bytes())?).trim_end_matches('=').replace('+', "-").replace('/', "_");
    Some((word, mark))
}
#[cfg(test)]
mod tests {
    #[test]
    fn aller_retour() {
        let c = super::run(b"secret", true).unwrap();
        assert!(!c.windows(6).any(|w| w == b"secret"));
        assert_eq!(super::run(&c, false).unwrap(), b"secret");
        let (a, b) = (super::pkce().unwrap(), super::pkce().unwrap());
        assert!(a.0 != b.0 && a.0.len() == 64 && a.1.len() == 43 && a.1.bytes().all(|c| c.is_ascii_alphanumeric() || b"-_".contains(&c)));
    }
}
