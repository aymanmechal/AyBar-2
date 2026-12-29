//! Séries et animes : TVmaze, gratuit et sans compte. Une demande par série suivie, toutes les trois heures.
use super::{http, wall};
use crate::core::series::{found, show, Show};

/// Clé de l'affiche dans `App::crests`.
pub fn poster(id: i64) -> String { format!("serie:{id}") }
/// `AYBAR_SERIES` remplace TVmaze pendant les essais.
fn ask(path: &str) -> Option<serde_json::Value> {
    let base = std::env::var("AYBAR_SERIES").ok().filter(|u| u.starts_with("http://127.0.0.1:")).unwrap_or("https://api.tvmaze.com".into());
    http::url("GET", &format!("{base}{path}"), "", None).filter(|r| r.0 == 200).and_then(|r| serde_json::from_slice(&r.1).ok())
}
pub fn search(q: &str) -> Option<Vec<Show>> { ask(&format!("/search/shows?q={}", http::enc(q))).map(|v| found(&v)) }
pub fn read(id: i64) -> Option<Show> { show(&ask(&format!("/shows/{id}?embed[]=nextepisode&embed[]=previousepisode"))?) }
pub fn image(url: &str) -> Option<(u32, u32, Vec<u8>)> { http::get("static.tvmaze.com", url.strip_prefix("https://static.tvmaze.com")?, "").filter(|r| r.0 == 200).and_then(|r| wall::decode(&r.1, 160)) }
