//! Limites Claude. Lit la connexion de Claude Code sans jamais la modifier ; si AyBar 1 tourne, reprend ses derniers chiffres
//! pour ne pas interroger Anthropic deux fois.
use super::http;
use crate::app::{Account, Limit};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

fn env(k: &str) -> PathBuf { PathBuf::from(std::env::var_os(k).unwrap_or_default()) }
pub fn unix() -> i64 { SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0) }
fn read(p: &Path) -> Option<Value> { serde_json::from_slice(&std::fs::read(p).ok()?).ok() }

pub fn load() -> Vec<Account> {
    let v1 = env("APPDATA").join("AyBar");
    let cache = v1.join("claude-cache.json");
    let fresh = std::fs::metadata(&cache).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|d| d.as_secs() < 900);
    if fresh { if let Some(l) = read(&cache).and_then(|v| v["accounts"].as_array().map(|l| l.iter().enumerate().map(|(i, a)| from_v1(a, i)).collect::<Vec<_>>())) { if !l.is_empty() { return l; } } }
    let cfg = read(&v1.join("config.json")).unwrap_or_default();
    let mut dirs = vec![env("USERPROFILE").join(".claude")];
    dirs.extend(cfg["claudeDirs"].as_array().into_iter().flatten().filter_map(|d| d.as_str().map(PathBuf::from)));
    dirs.into_iter().filter_map(|d| Some((read(&d.join(".credentials.json"))?, d))).enumerate().map(|(i, (c, d))| {
        let name = cfg["claudeNames"][d.to_string_lossy().as_ref()].as_str().filter(|s| !s.is_empty()).map(String::from).unwrap_or(if i == 0 { "Claude".into() } else { format!("Compte {}", i + 1) });
        account(&c["claudeAiOauth"], name)
    }).collect()
}
fn plan(tier: &str, sub: &str) -> String {
    if let Some(m) = tier.split("max_").nth(1) { return format!("Max {m}"); }
    crate::core::time::cap(sub)
}
fn account(c: &Value, name: String) -> Account {
    let mut a = Account { name, plan: plan(c["rateLimitTier"].as_str().unwrap_or(""), c["subscriptionType"].as_str().unwrap_or("")), ..Default::default() };
    let Some(t) = c["accessToken"].as_str() else { a.error = "Pas connecté".into(); return a };
    if c["expiresAt"].as_i64().is_some_and(|e| e / 1000 < unix()) { a.error = "Ouvre Claude Code pour te reconnecter".into(); return a; }
    match http::get("api.anthropic.com", "/api/oauth/usage", &format!("Authorization: Bearer {t}\r\nanthropic-beta: oauth-2025-04-20\r\n")) {
        Some((200, b)) => { let v: Value = serde_json::from_slice(&b).unwrap_or_default(); a.limits = limits(&v, |o| Some((o["utilization"].as_f64()?, iso(o["resets_at"].as_str().unwrap_or("")))), ["five_hour", "seven_day", "seven_day_opus", "seven_day_sonnet"]); }
        Some((401, _)) => a.error = "Ouvre Claude Code pour te reconnecter".into(),
        Some((429, _)) => a.error = "Anthropic demande d'attendre un peu".into(),
        _ => a.error = "Pas de réponse d'Anthropic".into(),
    }
    a
}
fn from_v1(a: &Value, i: usize) -> Account {
    let s = |k: &str| a[k].as_str().unwrap_or("").to_string();
    let name = [s("name"), s("displayName")].into_iter().find(|x| !x.is_empty()).unwrap_or(format!("Compte {}", i + 1));
    Account { name, plan: s("plan"), limits: limits(a, |o| Some((o["pct"].as_f64()?, o["resetsAt"].as_i64().map(|t| t / 1000))), ["session", "weekly", "opus", "sonnet"]), error: if a["error"].is_string() { "À reconnecter dans AyBar 1".into() } else { String::new() } }
}
fn limits(v: &Value, get: impl Fn(&Value) -> Option<(f64, Option<i64>)>, keys: [&str; 4]) -> Vec<Limit> {
    keys.iter().zip([("Session", 18000), ("Semaine", 604800), ("Semaine, Opus", 604800), ("Semaine, Sonnet", 604800)]).filter_map(|(k, (l, span))| {
        let (pct, at) = get(&v[*k])?;
        Some(Limit { label: l.into(), used: (pct / 100.) as f32, reset: at.map(|t| (t - unix()).max(0)).unwrap_or(span), span })
    }).collect()
}
/// « 2026-12-28T18:00:00.123+00:00 » → secondes Unix.
fn iso(s: &str) -> Option<i64> {
    let n = |a: usize, b: usize| s.get(a..b)?.parse::<i64>().ok();
    let d = crate::core::time::Day::new(n(0, 4)? as i32, n(5, 7)? as u32, n(8, 10)? as u32)?;
    let off = s.rfind(['+', '-']).filter(|i| *i > 10).and_then(|i| Some((if s.as_bytes()[i] == b'-' { -1 } else { 1 }) * (n(i + 1, i + 3)? * 3600 + n(i + 4, i + 6)? * 60))).unwrap_or(0);
    Some(d.num() * 86400 + n(11, 13)? * 3600 + n(14, 16)? * 60 + n(17, 19)? - off)
}
#[cfg(test)]
mod tests {
    #[test]
    fn dates_et_plans() {
        assert_eq!(super::iso("1970-01-02T01:00:00Z"), Some(90000));
        assert_eq!(super::iso("1970-01-02T01:00:00.5+01:00"), Some(86400));
        assert_eq!(super::plan("default_claude_max_5x", "max"), "Max 5x");
        assert_eq!(super::plan("", "pro"), "Pro");
    }
}
