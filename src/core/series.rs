//! Séries et animes suivis : réponses de TVmaze (gratuit, sans compte) → prochain épisode et dernier sorti.
use super::time::iso;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Ep { pub id: i64, pub season: i64, pub number: i64, /// Sortie, en secondes Unix.
    pub at: i64 }
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Show { pub id: i64, pub name: String, pub image: String, pub year: String, /// Terminée : plus rien n'est attendu.
    pub over: bool, pub last: Option<Ep>, pub next: Option<Ep>, /// Dernier épisode vu, et dernier annoncé.
    pub seen: i64, pub told: i64 }
impl Ep {
    /// « S2 É5 ». Les animes sans saison sont rangés par année chez TVmaze : « Épisode 25 ».
    pub fn label(&self) -> String { if self.season > 1000 { format!("Épisode {}", self.number) } else { format!("S{} É{}", self.season, self.number) } }
}
impl Show {
    /// Dernier épisode sorti : le prochain compte dès que son heure est passée, sans attendre la relecture.
    pub fn out(&self, now: i64) -> Option<&Ep> { [&self.next, &self.last].into_iter().flatten().find(|e| e.at <= now) }
    pub fn fresh(&self, now: i64) -> Option<&Ep> { self.out(now).filter(|e| e.id != self.seen) }
    pub fn coming(&self, now: i64) -> Option<&Ep> { self.next.as_ref().filter(|e| e.at > now) }
    /// Suivie à partir de maintenant : ce qui est déjà sorti n'est pas une nouveauté.
    pub fn follow(mut self, now: i64) -> Show { let id = self.out(now).map_or(0, |e| e.id); (self.seen, self.told) = (id, id); self }
    /// Relue : garde ce qui a été vu et annoncé.
    pub fn renew(&mut self, new: Show) { let (seen, told) = (self.seen, self.told); *self = Show { seen, told, ..new }; }
}
fn ep(v: &Value) -> Option<Ep> { Some(Ep { id: v["id"].as_i64()?, season: v["season"].as_i64()?, number: v["number"].as_i64()?, at: iso(v["airstamp"].as_str()?)? }) }
pub fn show(v: &Value) -> Option<Show> {
    let e = &v["_embedded"];
    Some(Show { id: v["id"].as_i64()?, name: v["name"].as_str()?.into(), image: v["image"]["medium"].as_str().unwrap_or("").into(), year: v["premiered"].as_str().and_then(|s| s.get(..4)).unwrap_or("").into(), over: v["status"] == "Ended", last: ep(&e["previousepisode"]), next: ep(&e["nextepisode"]), ..Default::default() })
}
pub fn found(v: &Value) -> Vec<Show> { v.as_array().into_iter().flatten().filter_map(|x| show(&x["show"])).take(5).collect() }
/// Ce qui vient de sortir, puis ce qui arrive le plus tôt, puis le reste.
pub fn sort(l: &mut [Show], now: i64) { l.sort_by_key(|s| (s.fresh(now).is_none(), s.coming(now).map_or(i64::MAX, |e| e.at), s.name.to_lowercase())); }

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn suivi() {
        let e = |id: i64, n: i64, at: &str| json!({ "id": id, "season": 2, "number": n, "airstamp": at });
        let v = json!({ "id": 7, "name": "Severance", "status": "Running", "premiered": "2022-02-18", "image": null, "_embedded": { "previousepisode": e(1, 4, "2026-12-20T08:00:00+00:00"), "nextepisode": e(2, 5, "2026-12-29T18:00:00+00:00") } });
        let at = iso("2026-12-29T18:00:00Z").unwrap();
        let mut s = show(&v).unwrap().follow(at - 60);
        assert_eq!((s.year.as_str(), s.fresh(at - 60), s.coming(at - 60).unwrap().label().as_str()), ("2022", None, "S2 É5"), "déjà sorti : pas une nouveauté");
        assert_eq!((s.fresh(at).unwrap().id, s.coming(at)), (2, None), "sorti à l'heure, sans relire");
        s.seen = 2;
        s.renew(show(&json!({ "id": 7, "name": "Severance", "_embedded": { "previousepisode": e(2, 5, "2026-12-29T18:00:00+00:00") } })).unwrap());
        assert_eq!((s.seen, s.fresh(at + 9)), (2, None));
        assert_eq!(Ep { season: 2026, number: 25, ..Default::default() }.label(), "Épisode 25");
        assert_eq!(found(&json!([{ "show": v }, { "show": { "id": 1 } }])).len(), 1);
    }
}
