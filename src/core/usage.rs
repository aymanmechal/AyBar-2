//! Temps d'écran : secondes par app et par heure, rangées par journée.
use super::time::Day;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct DayUse { #[serde(default)] pub apps: BTreeMap<String, u32>, /// 24 cases ; la première est l'heure où la journée commence.
    #[serde(default)] pub hours: Vec<u32> }
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Usage { #[serde(default)] pub days: BTreeMap<String, DayUse> }
fn key(d: Day) -> String { format!("{:04}-{:02}-{:02}", d.y, d.m, d.d) }
/// Journée en cours : avant `end` heures, c'est encore la veille.
pub fn today(day: Day, min: u32, end: u32) -> Day { if min / 60 < end { day.add(-1) } else { day } }
impl Usage {
    pub fn add(&mut self, day: Day, min: u32, end: u32, app: &str, secs: u32) {
        let d = self.days.entry(key(today(day, min, end))).or_default();
        d.hours.resize(24, 0);
        d.hours[((min / 60 + 24 - end) % 24) as usize] += secs;
        *d.apps.entry(app.to_lowercase()).or_default() += secs;
        while self.days.len() > 90 { self.days.pop_first(); }
    }
    /// Historique d'AyBar 1 : jours civils, avec les apps de minuit à 6 h à part (`night`).
    pub fn from_v1(v: &serde_json::Value, end: u32) -> Usage {
        let mut u = Usage::default();
        let n = |v: &serde_json::Value| v.as_u64().unwrap_or(0) as u32;
        for (k, d) in v["days"].as_object().into_iter().flatten() {
            let p: Vec<i32> = k.split('-').filter_map(|x| x.parse().ok()).collect();
            let Some(day) = (p.len() == 3).then(|| Day::new(p[0], p[1] as u32, p[2] as u32)).flatten() else { continue };
            let end = if d["night"].is_array() { end.min(6) } else { 0 };
            let mut apps: BTreeMap<String, u32> = d["apps"].as_object().into_iter().flatten().map(|(a, s)| (a.clone(), n(s))).collect();
            let mut put = |day: Day, i: u32, secs: u32| { let x = u.days.entry(key(day)).or_default(); x.hours.resize(24, 0); x.hours[i as usize % 24] += secs; };
            for h in 0..24 { let s = n(&d["hours"][h as usize]); if s > 0 { put(if h < end { day.add(-1) } else { day }, h + 24 - end, s); } }
            for h in 0..end as usize { for (a, s) in d["night"][h].as_object().into_iter().flatten() { let s = n(s); if let Some(x) = apps.get_mut(a) { *x = x.saturating_sub(s); } *u.days.entry(key(day.add(-1))).or_default().apps.entry(a.clone()).or_default() += s; } }
            for (a, s) in apps { if s > 0 { *u.days.entry(key(day)).or_default().apps.entry(a).or_default() += s; } }
        }
        u
    }
    pub fn day(&self, d: Day) -> Option<&DayUse> { self.days.get(&key(d)) }
    pub fn total(&self, d: Day) -> u32 { self.day(d).map_or(0, |d| d.hours.iter().sum()) }
    /// Apps regroupées par nom, de la plus utilisée à la moins utilisée : (chemin, secondes).
    pub fn top(&self, d: Day) -> Vec<(String, u32)> {
        let mut l: Vec<(String, u32)> = vec![];
        let file = |p: &str| p.rsplit('\\').next().unwrap_or(p).to_string();
        // Discord change de dossier à chaque version : même fichier, même app
        for (p, s) in self.day(d).into_iter().flat_map(|d| &d.apps) { match l.iter_mut().find(|x| file(&x.0) == file(p)) { Some(x) => { x.1 += s; x.0 = p.clone(); } None => l.push((p.clone(), *s)) } }
        l.sort_by_key(|x| std::cmp::Reverse(x.1));
        l
    }
    /// Moyenne des journées comptées parmi les 7 qui finissent à `d`.
    pub fn mean(&self, d: Day) -> u32 { let l: Vec<u32> = (0..7).map(|i| self.total(d.add(-i))).filter(|t| *t > 0).collect(); if l.is_empty() { 0 } else { l.iter().sum::<u32>() / l.len() as u32 } }
}
/// Bilan d'une semaine, du lundi au dimanche.
#[derive(Debug, Default, PartialEq)]
pub struct Week { pub total: u32, pub before: u32, pub days: [u32; 7], pub top: Vec<(String, u32)>, /// Journée finie le plus tard, et à quelle heure.
    pub late: Option<(Day, u32)> }
impl Usage {
    pub fn week(&self, monday: Day, end: u32) -> Week {
        let mut w = Week::default();
        let mut last = 0;
        for i in 0..7 {
            let d = monday.add(i);
            w.days[i as usize] = self.total(d);
            w.before += self.total(d.add(-7));
            for (p, s) in self.top(d) { let f = |p: &str| p.rsplit('\\').next().unwrap_or(p).to_string(); match w.top.iter_mut().find(|x| f(&x.0) == f(&p)) { Some(x) => { x.1 += s; x.0 = p; } None => w.top.push((p, s)) } }
            // cinq minutes au moins : un clic isolé ne compte pas
            if let Some(h) = self.day(d).and_then(|x| x.hours.iter().rposition(|s| *s >= 300)).filter(|h| *h >= last) { last = h; w.late = Some((d, (h as u32 + end + 1) % 24)); }
        }
        w.total = w.days.iter().sum();
        w.top.sort_by_key(|x| std::cmp::Reverse(x.1));
        w
    }
}
pub fn dur(s: u32) -> String { let m = s / 60; if s > 0 && m == 0 { "< 1 min".into() } else if m < 60 { format!("{m} min") } else { format!("{} h {:02}", m / 60, m % 60) } }
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn journee() {
        let d = Day { y: 2026, m: 12, d: 28 };
        let mut u = Usage::default();
        u.add(d, 60, 4, "C:\\App-1\\Discord.exe", 30);
        u.add(d, 23 * 60, 4, "C:\\App-2\\Discord.exe", 60);
        assert_eq!((u.total(d.add(-1)), u.total(d)), (30, 60), "1 h du matin compte pour la veille");
        assert_eq!(u.day(d).unwrap().hours[19], 60);
        u.add(d, 300, 4, "c:\\app-1\\discord.exe", 5);
        assert_eq!(u.top(d), [("c:\\app-2\\discord.exe".to_string(), 65)]);
        assert_eq!((u.mean(d), dur(3900), dur(30)), (47, "1 h 05".into(), "< 1 min".into()));
        let mut u2 = Usage::default();
        u2.add(d, 60, 4, "a\\lol.exe", 600); // lundi 1 h : encore dimanche
        u2.add(d.add(1), 150, 4, "a\\lol.exe", 900);
        u2.add(d.add(2), 1200, 4, "b\\lol.exe", 300);
        let w = u2.week(d, 4);
        assert_eq!((w.total, w.before, w.days[0], w.days[2], w.top.len(), w.late), (1200, 600, 900, 300, 1, Some((d, 3))));
        let v = serde_json::json!({ "days": { "2026-12-28": { "apps": { "a.exe": 15, "b.exe": 10 }, "hours": [10, 0, 0, 0, 0, 15], "night": [{ "a.exe": 10 }, {}, {}, {}, {}, {}] } } });
        let u = Usage::from_v1(&v, 4);
        assert_eq!((u.total(d.add(-1)), u.total(d), u.top(d), u.top(d.add(-1))), (10, 15, vec![("b.exe".into(), 10), ("a.exe".into(), 5)], vec![("a.exe".into(), 10)]));
        assert_eq!((u.day(d).unwrap().hours[1], u.day(d.add(-1)).unwrap().hours[20]), (15, 10));
    }
}
