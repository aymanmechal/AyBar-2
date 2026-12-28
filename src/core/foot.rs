//! Foot : réponses d'ESPN (sans compte) → matchs et classement, vus du côté de l'équipe suivie.
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Team { pub id: String, pub name: String, pub abbr: String, pub league: String, pub color: String, pub logo: String, /// Minutes avant le match, 0 : pas de rappel.
    pub remind: u32, pub goals: bool }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum State { #[default] Before, Live, Done, Off }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Match { pub id: String, pub league: String, pub comp: String, /// Coup d'envoi, en secondes Unix.
    pub start: i64, pub timed: bool, pub home: bool, pub opp: String, pub opp_abbr: String, pub state: State, pub clock: String, pub half: bool, pub score: Option<(i64, i64)>, pub venue: String }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rank { pub id: String, pub name: String, pub rank: i64, pub played: i64, pub points: i64 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Follow { pub team: Team, pub next: Vec<Match>, pub past: Vec<Match>, pub table: Vec<Rank> }
impl Follow {
    /// Match à montrer : celui en cours, sinon un résultat de moins de 12 h, sinon le prochain.
    pub fn main(&self, now: i64) -> Option<&Match> {
        self.next.iter().find(|m| m.state == State::Live).or_else(|| self.past.first().filter(|m| now - m.start < 12 * 3600)).or_else(|| self.next.iter().find(|m| m.state == State::Before))
    }
}
const COMPS: [(&str, &str); 17] = [("esp.1", "Liga"), ("esp.copa_del_rey", "Coupe du Roi"), ("esp.super_cup", "Supercoupe d'Espagne"), ("uefa.champions", "Ligue des champions"), ("uefa.europa", "Ligue Europa"), ("uefa.europa.conf", "Ligue Conférence"), ("uefa.super_cup", "Supercoupe d'Europe"),
    ("fra.1", "Ligue 1"), ("fra.2", "Ligue 2"), ("fra.coupe_de_france", "Coupe de France"), ("eng.1", "Premier League"), ("eng.fa", "FA Cup"), ("ita.1", "Serie A"), ("ger.1", "Bundesliga"), ("club.friendly", "Amical"), ("fifa.cwc", "Coupe du monde des clubs"), ("fra.w.1", "Première Ligue (féminines)")];
pub fn comp(l: &Value) -> String {
    let slug = l["slug"].as_str().unwrap_or("");
    COMPS.iter().find(|c| c.0 == slug).map(|c| c.1).or(l["shortName"].as_str()).or(l["name"].as_str()).unwrap_or(slug).into()
}
fn s(v: &Value) -> String { v.as_str().unwrap_or("").into() }
fn num(v: &Value) -> Option<i64> { v.as_f64().or_else(|| v.as_str()?.parse().ok()).map(|x| x as i64) }

fn event(ev: &Value, id: &str, league: &Value) -> Option<Match> {
    let c = &ev["competitions"][0];
    let l = c["competitors"].as_array()?;
    let who = |x: &Value| x["id"].as_str().or(x["team"]["id"].as_str()).unwrap_or("").to_string();
    let us = l.iter().find(|x| who(x) == id)?;
    let them = l.iter().find(|x| who(x) != id)?;
    let status = if c["status"].is_object() { &c["status"] } else { &ev["status"] };
    let ty = &status["type"];
    let name = ty["name"].as_str().unwrap_or("");
    let state = if ["STATUS_POSTPONED", "STATUS_CANCELED"].contains(&name) { State::Off } else { match ty["state"].as_str() { Some("in") => State::Live, Some("post") => State::Done, _ => State::Before } };
    let score = |x: &Value| { let v = &x["score"]; if v.is_object() { num(&v["value"]).or_else(|| num(&v["displayValue"])) } else { num(v) } };
    let lg = if ev["league"].is_object() { &ev["league"] } else { league };
    Some(Match {
        id: s(&ev["id"]), league: s(&lg["slug"]), comp: comp(lg), start: super::time::iso(ev["date"].as_str()?)?, timed: ev["timeValid"] != false, home: us["homeAway"] == "home",
        opp: s(if them["team"]["shortDisplayName"].is_string() { &them["team"]["shortDisplayName"] } else { &them["team"]["displayName"] }), opp_abbr: s(&them["team"]["abbreviation"]),
        state, clock: s(&status["displayClock"]), half: name == "STATUS_HALFTIME", score: if matches!(state, State::Live | State::Done) { score(us).zip(score(them)) } else { None }, venue: s(&c["venue"]["fullName"]),
    })
}
pub fn schedule(v: &Value, id: &str) -> Vec<Match> { v["events"].as_array().into_iter().flatten().filter_map(|e| event(e, id, &Value::Null)).collect() }
/// Le match dans le tableau du jour de sa compétition : score et minute en direct.
pub fn live(v: &Value, m: &str, id: &str) -> Option<Match> { v["events"].as_array()?.iter().find(|e| e["id"] == m).and_then(|e| event(e, id, &v["leagues"][0])) }
pub fn table(v: &Value, id: &str) -> Vec<Rank> {
    let groups: Vec<&Value> = v["children"].as_array().filter(|l| !l.is_empty()).map(|l| l.iter().collect()).unwrap_or(vec![v]);
    for g in groups {
        let Some(l) = g["standings"]["entries"].as_array().filter(|l| l.iter().any(|e| e["team"]["id"] == id)) else { continue };
        let mut o: Vec<Rank> = l.iter().map(|e| {
            let st = |n: &str| e["stats"].as_array().and_then(|l| l.iter().find(|x| x["name"] == n)).and_then(|x| num(&x["value"]).or_else(|| num(&x["displayValue"]))).unwrap_or(0);
            Rank { id: s(&e["team"]["id"]), name: s(if e["team"]["shortDisplayName"].is_string() { &e["team"]["shortDisplayName"] } else { &e["team"]["displayName"] }), rank: st("rank"), played: st("gamesPlayed"), points: st("points") }
        }).collect();
        o.sort_by_key(|r| r.rank);
        return o;
    }
    vec![]
}
pub fn found(v: &Value) -> Vec<Team> {
    v["items"].as_array().into_iter().flatten().filter(|x| x["type"] == "team" && x["sport"] == "soccer").map(|x| Team {
        id: x["id"].as_str().map(String::from).unwrap_or_else(|| x["id"].to_string()), name: s(&x["displayName"]), abbr: s(&x["abbreviation"]), league: s(if x["defaultLeagueSlug"].is_string() { &x["defaultLeagueSlug"] } else { &x["league"] }), color: s(&x["color"]),
        logo: s(if x["logos"][0]["href"].is_string() { &x["logos"][0]["href"] } else { &x["logo"] }), remind: 15, goals: false,
    }).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn ev(state: &str, a: Value, b: Value) -> Value {
        json!({ "id": "7", "date": "2026-12-28T20:00Z", "league": { "slug": "esp.1" }, "competitions": [{ "status": { "displayClock": "63'", "type": { "state": state, "name": "X" } },
            "competitors": [{ "id": "83", "homeAway": "home", "score": a, "team": { "id": "83" } }, { "id": "86", "homeAway": "away", "score": b, "team": { "id": "86", "displayName": "Real Madrid", "abbreviation": "RMA" } }] }] })
    }
    #[test]
    fn match_et_score() {
        let l = schedule(&json!({ "events": [ev("in", json!("2"), json!({ "value": 1.0 }))] }), "83");
        assert_eq!((l[0].score, l[0].state, l[0].comp.as_str(), l[0].opp.as_str(), l[0].home), (Some((2, 1)), State::Live, "Liga", "Real Madrid", true));
        assert_eq!(schedule(&json!({ "events": [ev("pre", json!("0"), json!("0"))] }), "83")[0].score, None);
        assert!(schedule(&json!({ "events": [ev("in", json!("2"), json!("1"))] }), "1").is_empty(), "équipe absente");
    }
    #[test]
    fn classement_trie() {
        let e = |id: &str, r: i64| json!({ "team": { "id": id, "displayName": id }, "stats": [{ "name": "rank", "value": r }, { "name": "points", "value": 40 - r }] });
        let t = table(&json!({ "children": [{ "standings": { "entries": [e("2", 2), e("83", 1)] } }] }), "83");
        assert_eq!((t[0].id.as_str(), t[0].points, t.len()), ("83", 39, 2));
    }
}
