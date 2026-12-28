//! Limites Claude, avec la connexion de Claude Code. Si AyBar 1 vient de les lire, reprend ses chiffres pour ne pas interroger
//! Anthropic deux fois, et lui laisse le renouvellement des connexions.
use super::http;
use crate::app::{Account, Limit};
use crate::core::config::Claude;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

fn env(k: &str) -> PathBuf { PathBuf::from(std::env::var_os(k).unwrap_or_default()) }
pub fn unix() -> i64 { SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0) }
fn read(p: &Path) -> Option<Value> { serde_json::from_slice(&std::fs::read(p).ok()?).ok() }

/// Dans l'ordre choisi : le premier est le compte principal.
/// `renew` : la connexion d'un compte peut être renouvelée si besoin.
pub fn load(list: &[Claude], renew: bool) -> Vec<Account> {
    let v1 = super::shell::v1_running();
    let cache = env("APPDATA").join("AyBar").join("claude-cache.json");
    let fresh = std::fs::metadata(&cache).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|d| d.as_secs() < 900);
    let known: Vec<Value> = if fresh { read(&cache).and_then(|v| v["accounts"].as_array().cloned()).unwrap_or_default() } else { vec![] };
    list.iter().filter(|c| !c.hidden).enumerate().filter_map(|(i, c)| {
        let name = if !c.name.is_empty() { c.name.clone() } else if i == 0 { "Claude".into() } else { format!("Compte {}", i + 1) };
        let mut a = match known.iter().find(|a| !a["error"].is_string() && a["dir"].as_str().is_some_and(|d| Path::new(d) == c.dir)) { Some(a) => from_v1(a), None => account(&c.dir, renew && !v1)? };
        (a.name, a.dir) = (name, c.dir.clone());
        Some(a)
    }).collect()
}
const CLIENT: &str = "9d1c250a-e61b-44d9-88ed-5944d1962f5e";
/// Renouvelle la connexion d'un compte, comme le fait Claude Code, dans son fichier. Ses autres clés ne bougent pas.
fn renew(dir: &Path) -> Option<Value> {
    let file = dir.join(".credentials.json");
    let old = read(&file)?["claudeAiOauth"].clone();
    let key = old["refreshToken"].as_str()?;
    let body = json!({ "grant_type": "refresh_token", "refresh_token": key, "client_id": CLIENT }).to_string();
    let r: Value = ["https://console.anthropic.com/v1/oauth/token", "https://platform.claude.com/v1/oauth/token"].iter().find_map(|u| http::url("POST", u, "Content-Type: application/json", Some(&body)).filter(|r| r.0 == 200).and_then(|r| serde_json::from_slice::<Value>(&r.1).ok()).filter(|v| v["access_token"].is_string()))?;
    let mut new = old.clone();
    new["accessToken"] = r["access_token"].clone();
    if r["refresh_token"].is_string() { new["refreshToken"] = r["refresh_token"].clone(); }
    new["expiresAt"] = json!((unix() + r["expires_in"].as_i64().unwrap_or(3600)) * 1000);
    let mut now = read(&file)?;
    // Claude Code l'a fait entre-temps : le sien est le bon
    if now["claudeAiOauth"]["refreshToken"] != old["refreshToken"] { return Some(now["claudeAiOauth"].clone()); }
    now["claudeAiOauth"] = new.clone();
    let tmp = file.with_extension("aybar-tmp");
    if std::fs::write(&tmp, now.to_string()).and_then(|_| std::fs::rename(&tmp, &file)).is_err() { super::log("Claude : connexion renouvelée mais pas enregistrée"); }
    Some(new)
}
fn plan(tier: &str, sub: &str) -> String {
    if let Some(m) = tier.split("max_").nth(1) { return format!("Max {m}"); }
    crate::core::time::cap(sub)
}
/// `None` : aucun compte dans ce dossier. `renews` : AyBar 1 ne tourne pas, c'est à nous de renouveler.
fn account(dir: &Path, renews: bool) -> Option<Account> {
    let mut c = read(&dir.join(".credentials.json"))?["claudeAiOauth"].clone();
    let mut a = Account { plan: plan(c["rateLimitTier"].as_str().unwrap_or(""), c["subscriptionType"].as_str().unwrap_or("")), ..Default::default() };
    let late = |c: &Value| c["expiresAt"].as_i64().is_some_and(|e| e / 1000 < unix() + 60);
    let mut tried = false;
    if late(&c) && renews { tried = true; if let Some(n) = renew(dir) { c = n; } }
    for _ in 0..2 {
        if late(&c) || !c["accessToken"].is_string() { a.error = LOST.into(); return Some(a); }
        match http::get("api.anthropic.com", "/api/oauth/usage", &format!("Authorization: Bearer {}\r\nanthropic-beta: oauth-2025-04-20\r\n", c["accessToken"].as_str().unwrap_or(""))) {
            Some((200, b)) => { let v: Value = serde_json::from_slice(&b).unwrap_or_default(); a.limits = limits(&v, |o| Some((o["utilization"].as_f64()?, crate::core::time::iso(o["resets_at"].as_str().unwrap_or("")))), ["five_hour", "seven_day", "seven_day_opus", "seven_day_sonnet"]); }
            Some((401, _)) => { if renews && !std::mem::replace(&mut tried, true) { if let Some(n) = renew(dir) { c = n; continue; } } a.error = LOST.into(); }
            Some((429, _)) => a.error = "Anthropic demande d'attendre un peu".into(),
            _ => a.error = "Pas de réponse d'Anthropic".into(),
        }
        break;
    }
    Some(a)
}
/// Le compte doit être reconnecté.
pub const LOST: &str = "Connexion expirée";
fn from_v1(a: &Value) -> Account {
    Account { plan: a["plan"].as_str().unwrap_or("").into(), limits: limits(a, |o| Some((o["pct"].as_f64()?, o["resetsAt"].as_i64().map(|t| t / 1000))), ["session", "weekly", "opus", "sonnet"]), error: if a["error"].is_string() { LOST.into() } else { String::new() }, ..Default::default() }
}
fn limits(v: &Value, get: impl Fn(&Value) -> Option<(f64, Option<i64>)>, keys: [&str; 4]) -> Vec<Limit> {
    keys.iter().zip([("Session", 18000), ("Semaine", 604800), ("Semaine, Opus", 604800), ("Semaine, Sonnet", 604800)]).filter_map(|(k, (l, span))| {
        let (pct, at) = get(&v[*k])?;
        Some(Limit { label: l.into(), used: (pct / 100.) as f32, reset: at.map(|t| (t - unix()).max(0)).unwrap_or(span), span, idle: at.is_none_or(|t| t <= unix()) })
    }).collect()
}
#[cfg(test)]
mod tests {
    #[test]
    fn plans() {
        assert_eq!(super::plan("default_claude_max_5x", "max"), "Max 5x");
        assert_eq!(super::plan("", "pro"), "Pro");
    }
}
