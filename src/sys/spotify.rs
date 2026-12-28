//! Spotify sans compte développeur : la page s'ouvre dans l'app, puis son bouton « Lire … » est actionné par l'accessibilité.
use super::{apps, http, windows as wins};
use crate::core::config::Playlist;
use std::time::{Duration, Instant};
use windows::core::Interface;
use windows::Win32::System::Com::*;
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Accessibility::*;

/// Lien copié depuis Spotify : `spotify:type:id`.
pub fn link(s: &str) -> Option<String> {
    let s = s.trim();
    let (kind, id) = match s.split_once("open.spotify.com/") {
        Some((_, p)) => { let mut p = p.split(['?', '#']).next()?.split('/').filter(|x| !x.starts_with("intl-")); (p.next()?, p.next()?) }
        None => s.strip_prefix("spotify:")?.split_once(':')?,
    };
    (matches!(kind, "playlist" | "album" | "artist" | "track" | "show" | "episode") && (10..=40).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_alphanumeric())).then(|| format!("spotify:{kind}:{id}"))
}
/// Nom d'une playlist, demandé à Spotify une seule fois, quand on l'épingle.
pub fn named(uri: String) -> Playlist {
    let u = format!("https://open.spotify.com/{}", uri.trim_start_matches("spotify:").replace(':', "/"));
    let name = http::json("open.spotify.com", &format!("/oembed?url={}", http::enc(&u))).and_then(|v| v["title"].as_str().map(str::to_string)).unwrap_or("Spotify".into());
    Playlist { name, uri }
}
/// Version classique (« …\\Spotify.exe ») ou du Microsoft Store (« shell:AppsFolder\\SpotifyAB.SpotifyMusic_…!Spotify »).
fn ours(exe: &str) -> bool { let e = exe.to_lowercase(); e.ends_with("\\spotify.exe") || e.contains("\\spotifyab.") }
fn verb(label: &str, name: &str) -> bool {
    let l = label.to_lowercase();
    ["lire ", "lecture ", "play ", "reproducir ", "riproduci ", "reproduzir ", "tocar ", "abspielen ", "wiedergeben "].iter().any(|v| l.starts_with(v)) && l.contains(&name.to_lowercase())
}
/// Spotify construit l'arbre de sa page à la première demande : les premiers essais ne voient que le cadre.
fn press(h: isize, name: &str) -> windows::core::Result<bool> {
    unsafe {
        let ui: IUIAutomation = CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER)?;
        let cache = ui.CreateCacheRequest()?;
        cache.AddProperty(UIA_NamePropertyId)?;
        let l = ui.ElementFromHandle(wins::hw(h))?.FindAllBuildCache(TreeScope_Descendants, &ui.CreatePropertyCondition(UIA_ControlTypePropertyId, &VARIANT::from(UIA_ButtonControlTypeId.0))?, &cache)?;
        for i in 0..l.Length()? {
            let e = l.GetElement(i)?;
            if e.CachedName().is_ok_and(|n| verb(&n.to_string(), name)) { e.GetCurrentPattern(UIA_InvokePatternId)?.cast::<IUIAutomationInvokePattern>()?.Invoke()?; return Ok(true); }
        }
        Ok(false)
    }
}
pub fn play(p: &Playlist) {
    if !apps::run(&p.uri, false) { return; }
    let t = Instant::now();
    while t.elapsed() < Duration::from_secs(12) {
        std::thread::sleep(Duration::from_millis(400));
        let w = wins::list().into_iter().find(|w| ours(&w.exe));
        if w.is_some_and(|w| press(w.hwnd, &p.name).unwrap_or(false)) { return; }
    }
    super::log("Spotify : page ouverte, bouton de lecture introuvable");
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn liens() {
        let u = Some("spotify:playlist:71Mkd9dYKJv7Dc25aZnzNc".to_string());
        assert_eq!((link("https://open.spotify.com/intl-fr/playlist/71Mkd9dYKJv7Dc25aZnzNc?si=ab"), link(" spotify:playlist:71Mkd9dYKJv7Dc25aZnzNc")), (u.clone(), u));
        assert_eq!((link("https://a.fr/playlist/71Mkd9dYKJv7Dc25aZnzNc"), link("spotify:playlist:../../x"), link("spotify:run:71Mkd9dYKJv7Dc25aZnzNc")), (None, None, None));
        assert!(ours("C:\\X\\Spotify.exe") && ours("shell:AppsFolder\\SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify") && !ours("C:\\X\\chrome.exe"));
        assert!(verb("Lire oui", "Oui") && verb("Play Liked Songs", "liked songs") && !verb("Télécharger oui", "oui") && !verb("Lire non", "oui"));
    }
}
