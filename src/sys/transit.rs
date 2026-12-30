//! Transitous : horaires en direct, sans compte. Service bénévole pour les projets ouverts : peu de demandes, et on dit qui on est.
use super::http;
use crate::core::transit::*;
use serde_json::Value;
use std::sync::mpsc::Receiver;

pub enum Ask { Find(String), Lines(Stop), Read(Vec<Line>) }
pub enum Out { Stops(Option<Vec<Stop>>), Lines(String, Option<Vec<Line>>), /// Lignes dont l'arrêt a répondu.
    Passes(Vec<(String, Vec<Pass>)>) }

fn get(path: &str) -> Option<Value> {
    let who = concat!("User-Agent: AyBar/", env!("CARGO_PKG_VERSION"), " (+https://github.com/aymanmechal/AyBar-2)");
    let base = std::env::var("AYBAR_TRANSPORTS").unwrap_or("https://api.transitous.org".into());
    http::url("GET", &format!("{base}/api/v1/{path}"), who, None).filter(|r| r.0 == 200).and_then(|r| serde_json::from_slice(&r.1).ok())
}
fn times(stop: &str, mode: &str) -> Option<Value> { get(&format!("stoptimes?stopId={}&mode={mode}&n=120&withAlerts=false", http::enc(stop))) }

pub fn run(rx: Receiver<Ask>, out: impl Fn(Out)) {
    for a in rx {
        out(match a {
            Ask::Find(q) => Out::Stops(get(&format!("geocode?type=STOP&language=fr&text={}", http::enc(&q))).map(|v| stops(&v))),
            Ask::Lines(s) => {
                let l: Vec<Value> = s.modes.iter().take(5).filter_map(|m| times(&s.id, m)).collect();
                Out::Lines(s.id.clone(), (!l.is_empty()).then(|| lines(&l, &s)))
            }
            Ask::Read(l) => {
                // deux lignes du même arrêt : une seule demande
                let mut got: Vec<(&str, &str, Option<Value>)> = vec![];
                let mut o = vec![];
                for x in &l {
                    if !got.iter().any(|g| (g.0, g.1) == (&x.stop, &x.mode)) { got.push((&x.stop, &x.mode, times(&x.stop, &x.mode))); }
                    if let Some(v) = got.iter().find(|g| (g.0, g.1) == (&x.stop, &x.mode)).and_then(|g| g.2.as_ref()) { o.push((x.key(), passes(v, x))); }
                }
                Out::Passes(o)
            }
        });
    }
}
