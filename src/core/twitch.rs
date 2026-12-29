//! Twitch : réponse de « chaînes suivies en direct » → liste à montrer.
use serde_json::Value;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Live { pub id: String, pub login: String, pub name: String, pub game: String, pub title: String, pub viewers: u32, /// Début, en secondes Unix.
    pub since: i64 }

pub fn lives(v: &Value) -> Vec<Live> {
    let s = |x: &Value| x.as_str().unwrap_or("").to_string();
    v["data"].as_array().into_iter().flatten().filter(|x| x["type"] == "live").map(|x| Live {
        id: s(&x["user_id"]), login: s(&x["user_login"]), name: s(&x["user_name"]), game: s(&x["game_name"]), title: s(&x["title"]).trim().into(),
        viewers: x["viewer_count"].as_u64().unwrap_or(0) as u32, since: x["started_at"].as_str().and_then(super::time::iso).unwrap_or(0),
    }).filter(|l| !l.id.is_empty() && !l.login.is_empty()).collect()
}
/// Chaîne suivie, en direct ou non.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Chan { pub id: String, pub login: String, pub name: String }
pub fn chans(v: &Value) -> Vec<Chan> {
    let s = |x: &Value| x.as_str().unwrap_or("").to_string();
    v["data"].as_array().into_iter().flatten().map(|x| Chan { id: s(&x["broadcaster_id"]), login: s(&x["broadcaster_login"]), name: s(&x["broadcaster_name"]) }).filter(|c| !c.id.is_empty() && !c.login.is_empty()).collect()
}
/// Les chaînes prioritaires d'abord, dans l'ordre choisi, puis les plus regardées.
pub fn sort(l: &mut [Live], top: &[String]) { l.sort_by_key(|x| (top.iter().position(|t| *t == x.id).unwrap_or(usize::MAX), std::cmp::Reverse(x.viewers))); }
/// Chaînes suivies dont le nom contient `q`, celles qui commencent par lui d'abord.
pub fn find<'a>(l: &'a [Chan], q: &str) -> Vec<&'a Chan> {
    let q = q.trim().to_lowercase();
    if q.is_empty() { return vec![]; }
    let mut o: Vec<&Chan> = l.iter().filter(|c| c.name.to_lowercase().contains(&q) || c.login.contains(&q)).collect();
    o.sort_by_key(|c| (!c.name.to_lowercase().starts_with(&q) && !c.login.starts_with(&q), c.name.to_lowercase()));
    o.truncate(5);
    o
}
/// Chaînes à cloche qui viennent de commencer.
pub fn fresh<'a>(old: &[Live], new: &'a [Live], bells: &[String]) -> Vec<&'a Live> { new.iter().filter(|l| bells.contains(&l.id) && !old.iter().any(|o| o.id == l.id)).collect() }
/// « 842 », « 12,4 k ».
pub fn count(n: u32) -> String { if n < 1000 { n.to_string() } else if n < 100_000 { format!("{:.1} k", n as f32 / 1000.).replace('.', ",").replace(",0 ", " ") } else { format!("{} k", n / 1000) } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn directs() {
        let x = |id: &str, n: u32, t: &str| serde_json::json!({ "user_id": id, "user_login": format!("l{id}"), "user_name": "N", "game_name": "League of Legends", "type": t, "title": " Salut ", "viewer_count": n, "started_at": "2026-12-29T18:00:00Z" });
        let mut l = lives(&serde_json::json!({ "data": [x("1", 50, "live"), x("2", 900, "live"), x("3", 5, "live"), x("4", 1, "")] }));
        let bells = ["3".to_string()];
        sort(&mut l, &bells);
        assert_eq!(l.iter().map(|x| x.id.as_str()).collect::<Vec<_>>(), ["3", "2", "1"]);
        assert_eq!((l[0].title.as_str(), l[0].since), ("Salut", 1798567200));
        assert_eq!((fresh(&l[1..], &l, &bells).len(), fresh(&l, &l, &bells).len(), fresh(&[], &l, &[]).len()), (1, 0, 0));
        let c = chans(&serde_json::json!({ "data": [{ "broadcaster_id": "1", "broadcaster_login": "zerator", "broadcaster_name": "ZeratoR" }, { "broadcaster_id": "2", "broadcaster_login": "lazer", "broadcaster_name": "Lazer" }, { "broadcaster_id": "", "broadcaster_login": "x" }] }));
        assert_eq!((c.len(), find(&c, " ZER").iter().map(|x| x.id.as_str()).collect::<Vec<_>>(), find(&c, "").len()), (2, vec!["1", "2"], 0));
        assert_eq!([842, 1000, 12_430, 250_900].map(count), ["842", "1 k", "12,4 k", "250 k"]);
    }
}
