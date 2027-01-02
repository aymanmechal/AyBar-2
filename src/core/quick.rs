//! « Dentiste demain 15h » : texte, jour et heure.
use super::time::{Day, Now, DAYS};

#[derive(Debug, PartialEq, Clone)]
pub struct Quick { pub text: String, pub due: Option<Day>, pub min: Option<u32> }

/// « ! » : importante, « !! » : urgente. Rend le texte sans ces marques.
pub fn prio(s: &str) -> (String, u8) {
    let mark = |w: &&str| w.chars().all(|c| c == '!');
    let n = s.split_whitespace().filter(mark).map(str::len).max().unwrap_or(0).min(2) as u8;
    (s.split_whitespace().filter(|w| !mark(w)).collect::<Vec<_>>().join(" "), n)
}
/// Priorité suivante du texte : normale, importante, urgente, puis normale.
pub fn mark(s: &str) -> String { let (s, n) = prio(s); format!("{}{s}", ["! ", "!! ", ""][n as usize]) }
fn hour(w: &str) -> Option<u32> {
    if w == "midi" { return Some(720); }
    if w == "minuit" { return Some(0); }
    let (h, m) = w.split_once('h').or_else(|| w.split_once(':'))?;
    let h: u32 = (h.len() <= 2).then(|| h.parse().ok())??;
    let m: u32 = if m.is_empty() { 0 } else if m.len() == 2 { m.parse().ok()? } else { return None };
    (h < 24 && m < 60).then_some(h * 60 + m)
}

pub fn quick(src: &str, now: Now) -> Quick {
    let words: Vec<&str> = src.split_whitespace().collect();
    let low: Vec<String> = words.iter().map(|w| w.to_lowercase().trim_end_matches([',', '.', ';', '!']).replace('’', "'")).collect();
    let mut used = vec![false; words.len()];
    let (mut due, mut min) = (None, None);
    let at = |i: usize| low.get(i).map(String::as_str).unwrap_or("");
    let mut i = 0;
    while i < words.len() {
        let mut take = 0;
        // durée : « dans 20 min », « dans 2h », « dans 3 jours »
        if at(i) == "dans" && due.is_none() && min.is_none() {
            let digits: String = at(i + 1).chars().take_while(|c| c.is_ascii_digit()).collect();
            let glued = &at(i + 1)[digits.len()..];
            let (unit, n) = if glued.is_empty() { (at(i + 2), 3) } else { (glued, 2) };
            if let Ok(k) = digits.parse::<u32>() {
                let add = match unit { "min" | "minute" | "minutes" | "mn" => Some(k), "h" | "heure" | "heures" => Some(k * 60), _ => None };
                if let Some(a) = add {
                    let t = now.min + a;
                    due = Some(now.day.add((t / 1440) as i64));
                    min = Some(t % 1440);
                    take = n;
                } else if matches!(unit, "j" | "jour" | "jours") { due = Some(now.day.add(k as i64)); take = n; }
                else if matches!(unit, "semaine" | "semaines") { due = Some(now.day.add(7 * k as i64)); take = n; }
            }
        }
        if take == 0 && due.is_none() {
            let skip = matches!(at(i), "le" | "ce") as usize;
            let w = at(i + skip);
            if skip == 0 && w == "demain" { due = Some(now.day.add(1)); take = 1; }
            else if skip == 0 && (w == "après-demain" || w == "apres-demain") { due = Some(now.day.add(2)); take = 1; }
            else if skip == 0 && w == "après" && at(i + 1) == "demain" { due = Some(now.day.add(2)); take = 2; }
            else if skip == 0 && w == "aujourd'hui" { due = Some(now.day); take = 1; }
            else if at(i) == "ce" && w == "soir" { due = Some(now.day); min = min.or(Some(1200)); take = 2; }
            else if let Some(d) = DAYS.iter().position(|x| *x == w) {
                let n = (d as i64 - now.day.weekday() as i64).rem_euclid(7);
                due = Some(now.day.add(if n == 0 { 7 } else { n }));
                take = 1 + skip + (at(i + skip + 1) == "prochain") as usize;
            } else if let Some((d, m)) = w.split_once('/') {
                if let (Ok(d), Ok(m)) = (d.parse(), m.parse()) {
                    if let Some(x) = Day::new(now.day.y, m, d) { due = Some(if x < now.day { Day { y: x.y + 1, ..x } } else { x }); take = 1 + skip; }
                }
            } else if let (Ok(d), Some(m)) = (w.replace("1er", "1").parse(), super::time::MONTHS.iter().position(|x| *x == at(i + skip + 1))) {
                if let Some(x) = Day::new(now.day.y, m as u32 + 1, d) { due = Some(if x < now.day { Day { y: x.y + 1, ..x } } else { x }); take = 2 + skip; }
            }
        }
        if take == 0 && (min.is_none() || min == Some(1200)) {
            let skip = matches!(at(i), "à" | "a" | "vers") as usize;
            if let Some(m) = hour(at(i + skip)) { min = Some(m); take = 1 + skip; }
        }
        for k in used.iter_mut().skip(i).take(take) { *k = true; }
        i += take.max(1);
    }
    if let (Some(m), None) = (min, due) { due = Some(if m > now.min { now.day } else { now.day.add(1) }); }
    let text = words.iter().zip(&used).filter(|(_, u)| !**u).map(|(w, _)| *w).collect::<Vec<_>>().join(" ");
    if text.is_empty() { Quick { text: src.trim().into(), due: None, min: None } } else { Quick { text, due, min } }
}

/// « Foot tous les mardis 20h » → la phrase sans la répétition, et sa règle iCal (vide : une seule fois).
pub fn every(src: &str, now: Now) -> (Quick, String) {
    let words: Vec<&str> = src.split_whitespace().collect();
    let low: Vec<String> = words.iter().map(|w| w.to_lowercase()).collect();
    let once = || (quick(src, now), String::new());
    for i in 0..low.len() {
        let n = match (low[i].as_str(), low.get(i + 1).map(String::as_str)) { ("chaque", Some(_)) => 1, ("tous", Some("les")) | ("toutes", Some("les")) => 2, _ => continue };
        let Some(w) = low.get(i + n) else { return once() };
        let w = w.trim_end_matches('s');
        let day = DAYS.iter().position(|d| *d == w);
        let rule = match (w, day) { (_, Some(d)) => format!("FREQ=WEEKLY;BYDAY={}", ["MO", "TU", "WE", "TH", "FR", "SA", "SU"][d]), ("jour", _) => "FREQ=DAILY".into(), ("semaine", _) => "FREQ=WEEKLY".into(), ("moi" | "mois", _) => "FREQ=MONTHLY".into(), ("an" | "année", _) => "FREQ=YEARLY".into(), _ => continue };
        let rest: Vec<&str> = words[..i].iter().chain(&words[i + n + 1..]).copied().collect();
        if rest.is_empty() { return once(); }
        let mut q = quick(&rest.join(" "), now);
        if let Some(d) = day { let k = (d as i64 - now.day.weekday() as i64).rem_euclid(7); q.due = Some(now.day.add(if k == 0 && q.min.is_some_and(|m| m <= now.min) { 7 } else { k })); }
        else if q.due.is_none() { q.due = Some(now.day); }
        return (q, rule);
    }
    once()
}

/// Date relue après une modification. « 31/12 » est écrit sans l'année : le même jour reste celui d'avant, même passé.
pub fn kept(old: Option<Day>, new: Option<Day>) -> Option<Day> { match (old, new) { (Some(o), Some(n)) if (o.m, o.d) == (n.m, n.d) => Some(o), _ => new } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn date_gardee() {
        let d = |y, m, d| Day { y, m, d };
        let q = quick("Loyer 31/12 9h", Now { day: d(2027, 1, 2), min: 600, sec: 0 });
        assert_eq!((q.due, kept(Some(d(2026, 12, 31)), q.due)), (Some(d(2027, 12, 31)), Some(d(2026, 12, 31))), "en retard : pas repoussée d'un an");
        assert_eq!((kept(Some(d(2026, 12, 31)), Some(d(2027, 1, 5))), kept(Some(d(2026, 12, 31)), None), kept(None, q.due)), (Some(d(2027, 1, 5)), None, q.due));
    }
    #[test]
    fn marks() { assert_eq!(["", "Pain demain", "! Pain", "Pain !!"].map(mark), ["! ", "! Pain demain", "!! Pain", "Pain"]); }
    #[test]
    fn priorities() { assert_eq!((prio("Loyer !! demain"), prio("Pain !"), prio("Super!")), (("Loyer demain".into(), 2), ("Pain".into(), 1), ("Super!".into(), 0))); }
    #[test]
    fn phrases() {
        let now = Now { day: Day { y: 2026, m: 12, d: 28 }, min: 14 * 60 + 30, sec: 0 };
        let q = |s| { let r = quick(s, now); format!("{}|{}|{}", r.text, r.due.map(|d| format!("{:02}/{:02}/{}", d.d, d.m, d.y)).unwrap_or_default(), r.min.map(|m| format!("{:02}:{:02}", m / 60, m % 60)).unwrap_or_default()) };
        assert_eq!(q("Dentiste demain 15h"), "Dentiste|29/12/2026|15:00");
        assert_eq!(q("Appeler maman après-demain à 9h30"), "Appeler maman|30/12/2026|09:30");
        assert_eq!(q("Foot vendredi 20:45"), "Foot|01/01/2027|20:45");
        assert_eq!(q("réunion lundi prochain"), "réunion|04/01/2027|");
        assert_eq!(q("Sortir le plat dans 20 min"), "Sortir le plat|28/12/2026|14:50");
        assert_eq!(q("Lessive dans 2h"), "Lessive|28/12/2026|16:30");
        assert_eq!(q("Loyer le 05/01"), "Loyer|05/01/2027|");
        assert_eq!(q("Anniversaire de Sam le 3 février"), "Anniversaire de Sam|03/02/2027|");
        assert_eq!(q("Poubelles ce soir"), "Poubelles|28/12/2026|20:00");
        assert_eq!(q("Ciné ce soir à 21h"), "Ciné|28/12/2026|21:00");
        assert_eq!(q("Café 8h"), "Café|29/12/2026|08:00");
        assert_eq!(q("Lire 1984"), "Lire 1984||");
        assert_eq!(q("Payer 31/02"), "Payer 31/02||");
        assert_eq!(q("demain"), "demain||");
        let e = |s| { let (r, k) = every(s, now); format!("{}|{}|{}|{k}", r.text, r.due.map(|d| d.d).unwrap_or(0), r.min.unwrap_or(0)) };
        assert_eq!(e("Foot tous les mardis 20h"), "Foot|29|1200|FREQ=WEEKLY;BYDAY=TU");
        assert_eq!(e("Point chaque lundi 9h"), "Point|4|540|FREQ=WEEKLY;BYDAY=MO");
        assert_eq!(e("Loyer le 05/01 tous les mois"), "Loyer|5|0|FREQ=MONTHLY");
        assert_eq!(e("Plantes chaque jour"), "Plantes|28|0|FREQ=DAILY");
        assert_eq!(e("Voir tous les papiers"), "Voir tous les papiers|0|0|");
        assert_eq!(e("chaque jour"), "chaque jour|0|0|");
    }
}
