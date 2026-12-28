//! Lecture d'ESPN pour les équipes suivies : calendrier toutes les 10 min, direct chaque minute pendant un match.
use super::{ai::unix, http};
use crate::core::foot::*;
use std::collections::{HashMap, HashSet};

const API: &str = "site.api.espn.com";
const Q: &str = "region=fr&lang=fr";
#[derive(Default)]
pub struct Foot { seen: HashMap<String, (i64, i64, Follow)>, had: HashSet<String>, /// Blasons lus depuis la dernière fois.
    pub logos: HashMap<String, Option<(u32, u32, Vec<u8>)>> }
impl Foot {
    pub fn read(&mut self, teams: &[Team]) -> Vec<Follow> {
        let now = unix();
        teams.iter().map(|t| {
            let (mut at, mut deep, mut f) = self.seen.remove(&t.id).unwrap_or_default();
            let ended = f.next.iter().any(|m| m.state == State::Done);
            if now - at >= 600 || ended {
                at = now;
                if let Some(v) = http::json(API, &format!("/apis/site/v2/sports/soccer/all/teams/{}/schedule?fixture=true&{Q}", t.id)) {
                    let old = std::mem::take(&mut f.next);
                    f.next = schedule(&v, &t.id).into_iter().map(|m| old.iter().find(|o| o.id == m.id && o.state == State::Live && m.state != State::Done).cloned().unwrap_or(m)).filter(|m| m.state != State::Done).collect();
                    f.next.sort_by_key(|m| m.start);
                }
                if ended || now - deep >= 6 * 3600 {
                    if let Some(v) = http::json(API, &format!("/apis/site/v2/sports/soccer/all/teams/{}/schedule?{Q}", t.id)) { f.past = schedule(&v, &t.id).into_iter().filter(|m| m.state == State::Done).collect(); f.past.sort_by_key(|m| -m.start); deep = now; }
                    if !t.league.is_empty() { if let Some(v) = http::json(API, &format!("/apis/v2/sports/soccer/{}/standings?{Q}", t.league)) { f.table = table(&v, &t.id); } }
                }
            }
            for m in &mut f.next {
                if !m.timed || m.start > now || now > m.start + 3 * 3600 || matches!(m.state, State::Done | State::Off) { continue; }
                // ESPN compte les jours à l'heure de New York
                let d = crate::core::time::Day::from_num((m.start - 5 * 3600).div_euclid(86400));
                if let Some(x) = http::json(API, &format!("/apis/site/v2/sports/soccer/{}/scoreboard?dates={:04}{:02}{:02}&{Q}", m.league, d.y, d.m, d.d)).and_then(|v| live(&v, &m.id, &t.id)) { *m = x; }
            }
            if !self.had.contains(&t.id) {
                if let Some(p) = t.logo.strip_prefix("https://a.espncdn.com") { if let Some(px) = http::get("a.espncdn.com", &format!("/combiner/i?img={p}&w=96&h=96"), "").filter(|r| r.0 == 200).and_then(|r| super::wall::decode(&r.1, 96)) { self.had.insert(t.id.clone()); self.logos.insert(t.id.clone(), Some(px)); } }
            }
            f.team = t.clone();
            self.seen.insert(t.id.clone(), (at, deep, f.clone()));
            f
        }).collect()
    }
}
pub fn search(q: &str) -> Option<Vec<Team>> { http::json("site.web.api.espn.com", &format!("/apis/common/v3/search?query={}&type=team&limit=20&{Q}", http::enc(q))).map(|v| found(&v)) }
