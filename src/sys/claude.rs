//! Claude Code, déjà installé et connecté : le petit chat, « Mettre au clair » et la relance de session. AyBar ne touche à aucun jeton.
use crate::core::config::dir as config_dir;
use serde_json::Value;
use std::io::{BufRead, Write};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

const NO_WINDOW: u32 = 0x0800_0000;
pub enum Event { Session(String), Text(String), /// Fin ; un texte : ce qui n'a pas marché.
    End(Option<String>) }

pub fn exe() -> Option<PathBuf> {
    let env = |k: &str| PathBuf::from(std::env::var_os(k).unwrap_or_default());
    let dirs = std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()).chain([env("USERPROFILE").join(".local").join("bin"), env("APPDATA").join("npm")]).collect::<Vec<_>>();
    dirs.iter().flat_map(|d| ["claude.exe", "claude.cmd"].map(|f| d.join(f))).find(|p| p.is_file())
}
pub fn home() -> PathBuf { PathBuf::from(std::env::var_os("USERPROFILE").unwrap_or_default()).join(".claude") }
/// `account` : dossier du compte. Sans outils ni réglages : une réponse, rien d'autre.
pub fn command(account: &Path, model: &str) -> Result<Command, String> {
    let dir = config_dir().join("ia");
    let _ = std::fs::create_dir_all(&dir);
    let mut c = Command::new(exe().ok_or("Installe Claude Code : le chat passe par lui, avec ton abonnement.")?);
    c.args(["-p", "--tools", "", "--strict-mcp-config", "--disable-slash-commands", "--model", model]).current_dir(dir).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).creation_flags(NO_WINDOW);
    // le compte par défaut n'a pas besoin d'être nommé
    if account.as_os_str().is_empty() || account == home() { c.env_remove("CLAUDE_CONFIG_DIR"); } else { c.env("CLAUDE_CONFIG_DIR", account); }
    Ok(c)
}
pub fn trouble(s: &str) -> &'static str {
    let l = s.to_lowercase();
    if l.contains("limit") { "Limite de Claude atteinte : réessaie plus tard." } else if l.contains("log") || l.contains("auth") { "Ouvre Claude Code pour te reconnecter." } else { "Claude n'a pas pu répondre." }
}
/// Une ligne de la réponse en direct.
fn line(l: &str) -> Option<Event> {
    let v: Value = serde_json::from_str(l.trim()).ok()?;
    match v["type"].as_str()? {
        "system" => v["session_id"].as_str().map(|s| Event::Session(s.into())),
        "stream_event" => v["event"]["delta"]["text"].as_str().map(|s| Event::Text(s.into())),
        "result" => Some(Event::End((v["is_error"] != false).then(|| trouble(v["result"].as_str().unwrap_or("")).into()))),
        _ => None,
    }
}
static RUN: AtomicU32 = AtomicU32::new(0);
/// Arrête la réponse en cours, avec les processus qu'elle a lancés.
pub fn stop() { let p = RUN.swap(0, Relaxed); if p != 0 { let _ = Command::new("taskkill").args(["/pid", &p.to_string(), "/t", "/f"]).creation_flags(NO_WINDOW).status(); } }

/// Modèles du petit chat, du plus rapide au plus fort.
pub const MODELS: [(&str, &str); 3] = [("Haiku", "haiku"), ("Sonnet", "sonnet"), ("Opus", "opus")];
pub fn ask(account: &Path, model: &str, text: &str, session: &str, out: impl Fn(Event)) {
    let r = (|| -> Result<(), String> {
        let mut c = command(account, model)?;
        c.args(["--output-format", "stream-json", "--verbose", "--include-partial-messages", "--setting-sources", "", "--system-prompt", "Tu es Claude. Tu reponds dans le petit chat de la barre des taches AyBar : reponses courtes et directes, dans la langue de la question, sans titres."]);
        if !session.is_empty() { c.args(["--resume", session]); }
        let mut p = c.spawn().map_err(|e| format!("Claude Code ne démarre pas ({e})."))?;
        RUN.store(p.id(), Relaxed);
        if let Some(mut i) = p.stdin.take() { let _ = i.write_all(text.as_bytes()); }
        let mut end = None;
        for l in std::io::BufReader::new(p.stdout.take().ok_or("")?).lines().map_while(Result::ok) { match line(&l) { Some(Event::End(e)) => end = Some(e), Some(e) => out(e), None => {} } }
        let _ = p.wait();
        // plus dans RUN : arrêté à la main, ce n'est pas une panne
        if RUN.swap(0, Relaxed) == 0 { return Ok(()); }
        end.unwrap_or(Some("Claude n'a pas pu répondre.".into())).map_or(Ok(()), Err)
    })();
    out(Event::End(r.err()));
}
/// Connexion dans le navigateur ; rend la main une fois terminée.
pub fn login(account: &Path) -> bool {
    let Some(e) = exe() else { return false };
    let _ = std::fs::create_dir_all(account);
    let mut c = Command::new(e);
    if account == home() { c.env_remove("CLAUDE_CONFIG_DIR"); } else { c.env("CLAUDE_CONFIG_DIR", account); }
    c.args(["auth", "login"]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).creation_flags(NO_WINDOW).status().is_ok_and(|s| s.success())
}
/// Un mot à Haiku : la session de 5 h démarre maintenant, et repart donc plus tôt.
pub fn wake(account: &Path) -> bool {
    let Ok(mut p) = command(account, "haiku").and_then(|mut c| c.args(["--output-format", "json", "--setting-sources", "", "--system-prompt", "Reponds juste ok."]).spawn().map_err(|e| e.to_string())) else { return false };
    if let Some(mut i) = p.stdin.take() { let _ = i.write_all(b"ok"); }
    p.wait_with_output().is_ok_and(|o| o.status.success())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reponse_en_direct() {
        assert!(matches!(line(r#"{"type":"stream_event","event":{"type":"content_block_delta","delta":{"type":"text_delta","text":"Sal"}}}"#), Some(Event::Text(t)) if t == "Sal"));
        assert!(matches!(line(r#"{"type":"system","subtype":"init","session_id":"abc"}"#), Some(Event::Session(s)) if s == "abc"));
        assert!(matches!(line(r#"{"type":"result","is_error":false,"result":"Salut"}"#), Some(Event::End(None))));
        assert!(matches!(line(r#"{"type":"result","is_error":true,"result":"usage limit reached"}"#), Some(Event::End(Some(e))) if e.starts_with("Limite")));
        assert!(line("bruit").is_none());
    }
}
