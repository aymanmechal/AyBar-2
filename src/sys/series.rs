//! Séries et animes. TVmaze (gratuit, sans compte) : dates, épisodes, affiches. AniList (idem) : titres français des animes,
//! seulement si TVmaze ne trouve rien, et animes du moment quand la liste est vide.
use super::{http, wall};
use crate::core::series::{episodes, found, show, titles, Ep, Show};
use serde_json::{json, Value};

/// Clé de l'affiche dans `App::crests`.
pub fn poster(id: i64) -> String { format!("serie:{id}") }
/// `AYBAR_SERIES` remplace les deux sites pendant les essais.
fn fake() -> Option<String> { std::env::var("AYBAR_SERIES").ok().filter(|u| u.starts_with("http://127.0.0.1:")) }
fn ask(path: &str) -> Option<Value> {
    http::url("GET", &format!("{}{path}", fake().unwrap_or("https://api.tvmaze.com".into())), "", None).filter(|r| r.0 == 200).and_then(|r| serde_json::from_slice(&r.1).ok())
}
fn anilist(query: &str, vars: Value) -> Vec<String> {
    let url = fake().map_or("https://graphql.anilist.co".into(), |u| format!("{u}/anilist"));
    http::url("POST", &url, "Content-Type: application/json\r\nAccept: application/json", Some(&json!({ "query": query, "variables": vars }).to_string())).filter(|r| r.0 == 200).and_then(|r| serde_json::from_slice(&r.1).ok()).map(|v| titles(&v)).unwrap_or_default()
}
fn look(q: &str) -> Option<Vec<Show>> { ask(&format!("/search/shows?q={}", http::enc(q))).map(|v| found(&v)) }
pub fn search(q: &str) -> Vec<Show> {
    let l = look(q).unwrap_or_default();
    if !l.is_empty() { return l; }
    let mut o: Vec<Show> = vec![];
    for t in anilist("query($s:String){Page(perPage:6){media(search:$s,type:ANIME,sort:SEARCH_MATCH){title{romaji english}}}}", json!({ "s": q })).iter().take(3) {
        // le premier résultat suffit : le titre est exact
        if let Some(s) = look(t).and_then(|l| l.into_iter().next()) { if !o.iter().any(|x| x.id == s.id) { o.push(s); } }
    }
    o
}
pub fn trending() -> Vec<String> { let mut l = anilist("query{Page(perPage:12){media(type:ANIME,status:RELEASING,sort:TRENDING_DESC){title{romaji english}}}}", json!({})); l.retain(|t| t.chars().count() < 28); l.truncate(6); l }
pub fn read(id: i64) -> Option<(Show, Vec<Ep>)> { let v = ask(&format!("/shows/{id}?embed[]=nextepisode&embed[]=previousepisode&embed[]=episodes"))?; Some((show(&v)?, episodes(&v))) }
pub fn image(url: &str) -> Option<(u32, u32, Vec<u8>)> { http::get("static.tvmaze.com", url.strip_prefix("https://static.tvmaze.com")?, "").filter(|r| r.0 == 200).and_then(|r| wall::decode(&r.1, 200)) }
