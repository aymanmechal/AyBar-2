//! Transports : arrêts, lignes et prochains passages, tels que Transitous les donne.
use super::time::iso;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Ligne suivie, dans un sens, à un arrêt.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Line { pub stop: String, pub place: String, pub mode: String, pub route: String, /// Ce qui est écrit sur le train : « D ».
    pub short: String, pub color: String, /// Sens : numéro donné par le réseau, sinon la destination.
    pub dir: String, pub to: String, /// Minutes à pied jusqu'à l'arrêt.
    pub walk: u32, /// Trajet habituel : départ de chez soi (minutes depuis minuit), et jours, lundi au premier bit.
    pub leave: Option<u32>, pub days: u8 }
/// Ce qui cloche avec le train visé.
#[derive(Clone, Debug, PartialEq)]
pub enum Snag { /// Supprimé ; heure du suivant.
    Off(Option<i64>), /// Retard, en minutes.
    Late(i64) }
/// Le train qu'on prend en partant à `leave` (heure Unix), s'il a un souci : son heure prévue, et lequel. Moins de cinq minutes de retard ne changent rien.
pub fn snag(l: &Line, p: &[Pass], leave: i64) -> Option<(i64, Snag)> {
    let from = leave + l.walk as i64 * 60;
    let x = p.iter().filter(|p| p.plan >= from).min_by_key(|p| p.plan)?;
    let late = (x.at - x.plan) / 60;
    if x.off { return Some((x.plan, Snag::Off(p.iter().filter(|p| !p.off && p.at >= from).map(|p| p.at).min()))); }
    (late >= 5).then_some((x.plan, Snag::Late(late)))
}
impl Line { pub fn key(&self) -> String { format!("{}|{}|{}", self.stop, self.route, self.dir) } }
#[derive(Clone, Debug, PartialEq)]
pub struct Stop { pub id: String, pub name: String, pub town: String, pub modes: Vec<String> }
/// Passage : heure annoncée et heure prévue. `live` : suivi en direct ; `off` : supprimé.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pass { pub at: i64, pub plan: i64, pub live: bool, pub to: String, pub track: String, pub off: bool }
#[derive(Clone, Default)]
pub struct State { pub passes: Vec<(String, Vec<Pass>)>, /// Dernière lecture réussie.
    pub at: i64, pub stops: Option<Vec<Stop>>, pub busy: bool, pub error: bool, /// Arrêt choisi et ses lignes.
    pub stop: Option<Stop>, pub lines: Option<Vec<Line>> }

pub const WALKS: [u32; 8] = [0, 3, 5, 8, 10, 15, 20, 30];
/// Une réponse plus vieille n'est plus « en direct ».
pub const OLD: i64 = 300;

fn s<'a>(v: &'a Value, k: &str) -> &'a str { v[k].as_str().unwrap_or("") }
/// Ordre d'affichage et nom d'un moyen de transport.
pub fn kind(mode: &str) -> (u8, &'static str) {
    match mode { "SUBWAY" => (1, "Métro"), "TRAM" => (2, "Tram"), "BUS" => (3, "Bus"), "COACH" => (4, "Car"), "FERRY" => (5, "Bateau"), m if m.contains("RAIL") || m == "SUBURBAN" || m == "LONG_DISTANCE" => (0, "Train"), _ => (6, "Autre") }
}
pub fn stops(v: &Value) -> Vec<Stop> {
    let mut l: Vec<Stop> = vec![];
    for x in v.as_array().into_iter().flatten().filter(|x| s(x, "type") == "STOP") {
        let modes: Vec<String> = x["modes"].as_array().into_iter().flatten().filter_map(|m| m.as_str()).filter(|m| kind(m).0 < 6).map(String::from).collect();
        let town = x["areas"].as_array().into_iter().flatten().find(|a| a["default"] == true).map_or("", |a| s(a, "name"));
        // la même gare vient parfois de plusieurs réseaux : la première est la mieux classée
        if modes.is_empty() || l.iter().any(|o| o.name.eq_ignore_ascii_case(s(x, "name")) && o.town == town) { continue; }
        l.push(Stop { id: s(x, "id").into(), name: s(x, "name").into(), town: town.into(), modes });
    }
    l
}
fn dir(x: &Value) -> &str { Some(s(x, "directionId")).filter(|d| !d.is_empty()).unwrap_or(s(x, "headsign")) }
fn end(x: &Value) -> &str { Some(s(&x["tripTo"], "name")).filter(|d| !d.is_empty()).unwrap_or(s(x, "headsign")) }
/// Un train qui finit ici n'emmène personne.
fn leaves(x: &Value) -> bool { s(&x["place"], "pickupType") != "NOT_ALLOWED" && end(x) != s(&x["place"], "name") }
fn times(v: &Value) -> impl Iterator<Item = &Value> { v["stopTimes"].as_array().into_iter().flatten().filter(|x| leaves(x)) }
/// Lignes qui partent d'ici, par sens, avec leurs destinations les plus fréquentes.
pub fn lines(l: &[Value], stop: &Stop) -> Vec<Line> {
    let mut o: Vec<(Line, Vec<(String, u32)>)> = vec![];
    for x in l.iter().flat_map(times) {
        let (route, d, to) = (s(x, "routeId"), dir(x), end(x).to_string());
        let i = o.iter().position(|(k, _)| k.route == route && k.dir == d).unwrap_or_else(|| {
            let short = [s(x, "routeShortName"), s(x, "displayName"), s(x, "routeLongName")].into_iter().find(|n| !n.is_empty()).unwrap_or("?");
            o.push((Line { stop: stop.id.clone(), place: stop.name.clone(), mode: s(x, "mode").into(), route: route.into(), short: short.into(), color: s(x, "routeColor").into(), dir: d.into(), ..Default::default() }, vec![]));
            o.len() - 1
        });
        match o[i].1.iter_mut().find(|t| t.0 == to) { Some(t) => t.1 += 1, None => o[i].1.push((to, 1)) }
    }
    let mut l: Vec<Line> = o.into_iter().map(|(mut k, mut to)| { to.sort_by_key(|t| std::cmp::Reverse(t.1)); k.to = to.into_iter().take(3).map(|t| t.0).collect::<Vec<_>>().join(", "); k }).collect();
    l.sort_by_key(|k| (kind(&k.mode).0, k.short.parse::<u32>().unwrap_or(0), k.short.clone(), k.dir.clone()));
    l
}
pub fn passes(v: &Value, l: &Line) -> Vec<Pass> {
    let mut o: Vec<Pass> = times(v).filter(|x| s(x, "routeId") == l.route && dir(x) == l.dir).filter_map(|x| {
        let p = &x["place"];
        let plan = iso(s(p, "scheduledDeparture"));
        let at = iso(s(p, "departure")).or(plan)?;
        let track = Some(s(p, "track")).filter(|t| !t.is_empty()).unwrap_or(s(p, "scheduledTrack"));
        Some(Pass { at, plan: plan.unwrap_or(at), live: x["realTime"] == true, to: end(x).into(), track: track.into(), off: x["cancelled"] == true || x["tripCancelled"] == true || p["cancelled"] == true })
    }).collect();
    o.sort_by_key(|p| p.at);
    o
}
/// Premier passage qu'on peut encore prendre en partant maintenant.
pub fn next<'a>(l: &Line, p: &'a [Pass], now: i64) -> Option<&'a Pass> { p.iter().find(|p| !p.off && p.at >= now + l.walk as i64 * 60) }
/// « maintenant », « 4 min » ; au-delà d'une heure, l'heure.
pub fn wait(at: i64, now: i64, hm: impl Fn(i64) -> String) -> String { match (at - now).div_euclid(60) { ..1 => "maintenant".into(), m @ 1..60 => format!("{m} min"), _ => hm(at) } }

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn t(route: &str, dir: &str, to: &str, plan: &str, at: &str, off: bool) -> Value {
        let h = |m: &str| format!("2026-12-30T17:{m}:00Z");
        json!({ "mode": "REGIONAL_RAIL", "routeId": route, "directionId": dir, "headsign": "ROPE", "routeShortName": route, "routeColor": "00643c", "tripTo": { "name": to }, "realTime": true, "cancelled": off, "place": { "name": "Ici", "scheduledDeparture": h(plan), "departure": h(at), "track": "3" } })
    }
    #[test]
    fn passages() {
        let v = json!({ "stopTimes": [t("D", "1", "Melun", "20", "24", false), t("D", "1", "Corbeil", "10", "10", true), t("D", "1", "Melun", "15", "15", false), t("D", "0", "Orry", "11", "11", false), t("R", "1", "Montereau", "12", "12", false), t("D", "1", "Ici", "13", "13", false)] });
        let l = lines(std::slice::from_ref(&v), &Stop { id: "x".into(), name: "Ici".into(), town: String::new(), modes: vec![] });
        assert_eq!(l.iter().map(|l| (l.short.as_str(), l.dir.as_str(), l.to.as_str())).collect::<Vec<_>>(), [("D", "0", "Orry"), ("D", "1", "Melun, Corbeil"), ("R", "1", "Montereau")]);
        let p = passes(&v, &l[1]);
        assert_eq!(p.iter().map(|p| ((p.at - p.plan) / 60, p.off)).collect::<Vec<_>>(), [(0, true), (0, false), (4, false)]);
        let now = iso("2026-12-30T17:09:30Z").unwrap();
        let hm = |_| "18:30".to_string();
        assert_eq!(wait(next(&l[1], &p, now).unwrap().at, now, hm), "5 min");
        // à dix minutes à pied, celui de 15 est manqué
        assert_eq!(wait(next(&Line { walk: 10, ..l[1].clone() }, &p, now).unwrap().at, now, hm), "14 min");
        assert_eq!((wait(now + 20, now, hm), wait(now + 4000, now, hm)), ("maintenant".into(), "18:30".into()));
    }
    #[test]
    fn trajet_habituel() {
        let p = |plan: i64, late: i64, off| Pass { plan, at: plan + late * 60, off, ..Default::default() };
        let l = Line { walk: 10, ..Default::default() };
        // parti à 0, au quai à 600 : celui de 500 est manqué, on vise celui de 900
        assert_eq!(snag(&l, &[p(500, 0, true), p(900, 0, true), p(1500, 1, false)], 0), Some((900, Snag::Off(Some(1560)))));
        assert_eq!(snag(&l, &[p(900, 7, false)], 0), Some((900, Snag::Late(7))));
        assert_eq!((snag(&l, &[p(900, 4, false), p(1500, 0, true)], 0), snag(&l, &[], 0)), (None, None));
    }
    #[test]
    fn arrets() {
        let g = |n: &str, m: Value| json!({ "type": "STOP", "id": n, "name": n, "modes": m, "areas": [{ "name": "France" }, { "name": "Paris", "default": true }] });
        let l = stops(&json!([g("Gare de Lyon", json!(["SUBWAY", "BUS"])), g("GARE DE LYON", json!(["BUS"])), g("Vide", json!([])), { "type": "PLACE", "name": "Rue" }]));
        assert_eq!(l.iter().map(|s| (s.name.as_str(), s.town.as_str(), s.modes.len())).collect::<Vec<_>>(), [("Gare de Lyon", "Paris", 2)]);
    }
}
