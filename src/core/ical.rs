//! Calendriers iCal : événements et répétitions courantes. Une heure avec un fuseau est lue comme une heure d'ici.
use super::time::Day;
use std::collections::HashMap;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Event { pub title: String, pub place: String, pub day: Day, /// Minutes depuis minuit ; rien : toute la journée.
    pub min: Option<u32>, /// Durée en minutes.
    pub len: i64, pub cal: String, pub color: String, /// Adresse sur le serveur, pour supprimer.
    pub href: String, pub repeats: bool }
impl Event {
    pub fn on(&self, d: Day) -> bool { let last = self.day.add((self.min.unwrap_or(0) as i64 + self.len - 1).max(0) / 1440); self.day <= d && d <= last }
}
type At = (Day, Option<u32>);
/// Secondes Unix → heure d'ici.
pub type Local<'a> = &'a dyn Fn(i64) -> (Day, u32);

fn date(v: &str, local: Local) -> Option<At> {
    let v = v.trim();
    let n = |a: usize, b: usize| v.get(a..b)?.parse::<u32>().ok();
    let d = Day::new(n(0, 4)? as i32, n(4, 6)?, n(6, 8)?)?;
    let (Some(h), Some(m)) = (n(9, 11), n(11, 13)) else { return Some((d, None)) };
    if v.ends_with('Z') { let (d, m) = local(d.num() * 86400 + h as i64 * 3600 + m as i64 * 60); return Some((d, Some(m))); }
    Some((d, Some(h * 60 + m)))
}
fn duration(v: &str) -> i64 {
    let (mut n, mut o) = (0, 0);
    for c in v.chars() { match c { '0'..='9' => n = n * 10 + c as i64 - 48, _ => { o += n * match c { 'W' => 10080, 'D' => 1440, 'H' => 60, 'M' => 1, _ => 0 }; n = 0; } } }
    o
}
fn plain(v: &str) -> String { v.replace("\\n", " ").replace("\\N", " ").replace("\\,", ",").replace("\\;", ";").replace("\\\\", "\\") }
fn lines(t: &str) -> Vec<String> { t.replace("\r\n", "\n").replace("\n ", "").replace("\n\t", "").lines().map(String::from).collect() }

pub fn name(t: &str) -> String { lines(t).iter().find_map(|l| l.strip_prefix("X-WR-CALNAME:")).map(|s| plain(s.trim())).unwrap_or_default() }
/// Événements entre deux jours compris, répétitions développées.
pub fn parse(t: &str, from: Day, to: Day, local: Local) -> Vec<Event> {
    let mut o = vec![];
    let mut cur: Option<HashMap<String, String>> = None;
    let mut skip: Vec<At> = vec![];
    let mut sub = 0;
    // occurrences déplacées une par une : (identifiant, date d'origine)
    let mut moved: Vec<(String, At)> = vec![];
    let mut base: Vec<(HashMap<String, String>, Vec<At>)> = vec![];
    for l in lines(t) {
        if l == "BEGIN:VEVENT" { cur = Some(HashMap::new()); skip = vec![]; sub = 0; continue; }
        let Some(m) = &mut cur else { continue };
        if l == "END:VEVENT" { if let Some(m) = cur.take() { if let Some(r) = m.get("RECURRENCE-ID").and_then(|r| date(r, local)) { moved.push((m.get("UID").cloned().unwrap_or_default(), r)); } base.push((m, std::mem::take(&mut skip))); } continue; }
        if l.starts_with("BEGIN:") { sub += 1; } else if l.starts_with("END:") { sub -= 1; continue; }
        if sub > 0 { continue; } // alarme
        let Some((h, v)) = l.split_once(':') else { continue };
        // paramètre entre guillemets qui contient « : » : rare, ignoré
        let k = h.split(';').next().unwrap_or("").to_uppercase();
        if k == "EXDATE" { skip.extend(v.split(',').filter_map(|d| date(d, local))); } else { m.entry(k).or_insert(v.into()); }
    }
    for (m, mut skip) in base {
        let g = |k: &str| m.get(k).map(String::as_str).unwrap_or("");
        if g("STATUS") == "CANCELLED" { continue; }
        let Some(start) = date(g("DTSTART"), local) else { continue };
        if g("RECURRENCE-ID").is_empty() { skip.extend(moved.iter().filter(|x| x.0 == g("UID")).map(|x| x.1)); }
        let len = match date(g("DTEND"), local) { Some(e) => (e.0.num() - start.0.num()) * 1440 + e.1.unwrap_or(0) as i64 - start.1.unwrap_or(0) as i64, None if !g("DURATION").is_empty() => duration(g("DURATION")), None => if start.1.is_none() { 1440 } else { 0 } }.max(0);
        let ev = |d: Day, repeats| Event { title: if g("SUMMARY").is_empty() { "Sans titre".into() } else { plain(g("SUMMARY")) }, place: plain(g("LOCATION")), day: d, min: start.1, len, repeats, ..Default::default() };
        let span = from.add(-len / 1440 - 1);
        let days = if g("RRULE").is_empty() { vec![start.0] } else { repeat(g("RRULE"), start.0, to, local) };
        o.extend(days.into_iter().filter(|d| *d >= span && *d <= to && !skip.contains(&(*d, start.1))).map(|d| ev(d, !g("RRULE").is_empty())).filter(|e| (0..=len / 1440 + 1).any(|i| { let d = e.day.add(i); d >= from && d <= to && e.on(d) })));
    }
    o.sort_by_key(|e| (e.day, e.min));
    o
}
fn repeat(rule: &str, start: Day, to: Day, local: Local) -> Vec<Day> {
    let r: HashMap<&str, &str> = rule.split(';').filter_map(|p| p.split_once('=')).collect();
    let step = r.get("INTERVAL").and_then(|s| s.parse::<i64>().ok()).unwrap_or(1).max(1);
    let count = r.get("COUNT").and_then(|s| s.parse::<usize>().ok()).unwrap_or(usize::MAX);
    let end = r.get("UNTIL").and_then(|u| date(u, local)).map(|x| x.0).unwrap_or(to).min(to);
    let by: Vec<(i64, i64)> = r.get("BYDAY").map(|b| b.split(',').filter_map(|x| { let i = x.len().checked_sub(2)?; Some((x[..i].parse().unwrap_or(0), ["MO", "TU", "WE", "TH", "FR", "SA", "SU"].iter().position(|d| *d == &x[i..])? as i64)) }).collect()).unwrap_or_default();
    let mdays: Vec<i64> = r.get("BYMONTHDAY").map(|b| b.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or_default();
    let freq = r.get("FREQ").copied().unwrap_or("");
    let mut o = vec![];
    for i in 0..4000i64 {
        let mut l = match freq {
            "DAILY" => { let d = start.add(i * step); if by.is_empty() || by.iter().any(|b| b.1 == d.weekday() as i64) { vec![d] } else if d > end { return o } else { vec![] } }
            "WEEKLY" => { let mon = start.add(-(start.weekday() as i64) + 7 * step * i); if mon > end { return o; }
                if by.is_empty() { vec![start.add(7 * step * i)] } else { by.iter().map(|b| mon.add(b.1)).collect() } }
            "MONTHLY" => {
                let m = Day { d: 1, ..start }.add_months((i * step) as i32);
                if m > end { return o; }
                let last = m.month_len() as i64;
                let mut l: Vec<i64> = if by.is_empty() && mdays.is_empty() { vec![start.d as i64] } else { mdays.iter().map(|d| if *d < 0 { last + 1 + d } else { *d }).collect() };
                for (n, wd) in &by {
                    let all: Vec<i64> = (1 + (wd - m.weekday() as i64).rem_euclid(7)..=last).step_by(7).collect();
                    if *n == 0 { l.extend(&all); } else if let Some(d) = if *n > 0 { all.get(*n as usize - 1) } else { all.len().checked_sub(-*n as usize).and_then(|k| all.get(k)) } { l.push(*d); }
                }
                l.into_iter().filter(|d| (1..=last).contains(d)).map(|d| Day { d: d as u32, ..m }).collect()
            }
            "YEARLY" => { let y = start.y + (i * step) as i32; if y > end.y { return o; } Day::new(y, start.m, start.d).into_iter().collect() }
            _ => return vec![start],
        };
        l.sort();
        l.dedup();
        for d in l { if d < start { continue; }
            if d > end || o.len() >= count { return o; } o.push(d); }
    }
    o
}
/// Fichier d'un nouvel événement. Heures d'ici, sans fuseau.
pub fn write(uid: &str, title: &str, d: Day, min: Option<u32>, len: u32) -> String {
    let esc = title.replace('\\', "\\\\").replace(';', "\\;").replace(',', "\\,");
    let ymd = |d: Day| format!("{:04}{:02}{:02}", d.y, d.m, d.d);
    let when = match min { Some(m) => format!("DTSTART:{}T{:02}{:02}00\r\nDURATION:PT{len}M", ymd(d), m / 60, m % 60), None => format!("DTSTART;VALUE=DATE:{}\r\nDTEND;VALUE=DATE:{}", ymd(d), ymd(d.add(1))) };
    format!("BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//AyBar//FR\r\nBEGIN:VEVENT\r\nUID:{uid}\r\nDTSTAMP:{}T000000Z\r\nSUMMARY:{esc}\r\n{when}\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n", ymd(d))
}
#[cfg(test)]
mod tests {
    use super::*;
    fn d(y: i32, m: u32, d: u32) -> Day { Day { y, m, d } }
    fn read(body: &str) -> Vec<Event> { parse(&format!("BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\n{body}\r\nEND:VEVENT\r\nEND:VCALENDAR"), d(2026, 12, 1), d(2027, 1, 31), &|u| (Day::from_num((u + 3600).div_euclid(86400)), ((u + 3600).rem_euclid(86400) / 60) as u32)) }
    fn days(body: &str) -> Vec<(u32, u32)> { read(body).iter().map(|e| (e.day.m, e.day.d)).collect() }
    #[test]
    fn simple() {
        let e = &read("SUMMARY:Dentiste\\, 2e\r\n  étage\r\nLOCATION:Lyon\r\nDTSTART:20261228T140000Z\r\nDTEND:20261228T150000Z\r\nBEGIN:VALARM\r\nSUMMARY:non\r\nEND:VALARM")[0];
        assert_eq!((e.title.as_str(), e.place.as_str(), e.day, e.min, e.len), ("Dentiste, 2e étage", "Lyon", d(2026, 12, 28), Some(900), 60));
        let v = &read("SUMMARY:Vacances\r\nDTSTART;VALUE=DATE:20261224\r\nDTEND;VALUE=DATE:20261227")[0];
        assert!(v.min.is_none() && v.on(d(2026, 12, 26)) && !v.on(d(2026, 12, 27)));
    }
    #[test]
    fn repetitions() {
        assert_eq!(days("DTSTART:20261201T090000\r\nRRULE:FREQ=WEEKLY;BYDAY=TU,TH;UNTIL=20261211T000000\r\nEXDATE:20261203T090000"), [(12, 1), (12, 8), (12, 10)]);
        assert_eq!(days("DTSTART:20261031T090000\r\nRRULE:FREQ=MONTHLY"), [(12, 31), (1, 31)]);
        assert_eq!(days("DTSTART:20261001T090000\r\nRRULE:FREQ=MONTHLY;BYDAY=-1FR"), [(12, 25), (1, 29)]);
        assert_eq!(days("DTSTART;VALUE=DATE:19900115\r\nRRULE:FREQ=YEARLY"), [(1, 15)]);
        assert_eq!(days("DTSTART:20261230T090000\r\nRRULE:FREQ=DAILY;COUNT=3"), [(12, 30), (12, 31), (1, 1)]);
        let l = days("UID:a\r\nDTSTART:20261207T090000\r\nRRULE:FREQ=WEEKLY;COUNT=2\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nUID:a\r\nRECURRENCE-ID:20261214T090000\r\nDTSTART:20261215T100000");
        assert_eq!(l, [(12, 7), (12, 15)], "occurrence déplacée");
    }
    #[test]
    fn aller_retour() {
        let t = write("u", "Café, thé", d(2026, 12, 29), Some(615), 60);
        let e = parse(&t, d(2026, 12, 29), d(2026, 12, 29), &|_| (d(2026, 1, 1), 0));
        assert_eq!((e[0].title.as_str(), e[0].min, e[0].len), ("Café, thé", Some(615), 60));
    }
}
