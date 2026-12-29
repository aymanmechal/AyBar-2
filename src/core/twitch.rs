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
/// Les chaînes à cloche d'abord, puis les plus regardées.
pub fn sort(l: &mut [Live], bells: &[String]) { l.sort_by_key(|x| (!bells.contains(&x.id), std::cmp::Reverse(x.viewers))); }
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
        assert_eq!([842, 1000, 12_430, 250_900].map(count), ["842", "1 k", "12,4 k", "250 k"]);
    }
}
