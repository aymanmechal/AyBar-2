//! Dates locales simples (jours civils), sans dépendance.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Day { pub y: i32, pub m: u32, pub d: u32 }
pub const DAYS: [&str; 7] = ["lundi", "mardi", "mercredi", "jeudi", "vendredi", "samedi", "dimanche"];
pub const MONTHS: [&str; 12] = ["janvier", "février", "mars", "avril", "mai", "juin", "juillet", "août", "septembre", "octobre", "novembre", "décembre"];

impl Day {
    pub fn new(y: i32, m: u32, d: u32) -> Option<Day> { let x = Day { y, m, d }; ((1..=12).contains(&m) && d >= 1 && d <= x.month_len()).then_some(x) }
    pub fn month_len(self) -> u32 {
        match self.m { 2 => if (self.y % 4 == 0 && self.y % 100 != 0) || self.y % 400 == 0 { 29 } else { 28 }, 4 | 6 | 9 | 11 => 30, _ => 31 }
    }
    /// Nombre de jours depuis le 1er janvier 1970.
    pub fn num(self) -> i64 {
        let y = if self.m <= 2 { self.y - 1 } else { self.y } as i64;
        let era = y.div_euclid(400);
        let yoe = y - era * 400;
        let doy = (153 * ((self.m as i64 + 9) % 12) + 2) / 5 + self.d as i64 - 1;
        era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719468
    }
    pub fn from_num(n: i64) -> Day {
        let z = n + 719468;
        let era = z.div_euclid(146097);
        let doe = z - era * 146097;
        let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
        Day { y: (yoe + era * 400 + (m <= 2) as i64) as i32, m, d: (doy - (153 * mp + 2) / 5 + 1) as u32 }
    }
    pub fn add(self, n: i64) -> Day { Day::from_num(self.num() + n) }
    /// 0 = lundi.
    pub fn weekday(self) -> usize { (self.num() + 3).rem_euclid(7) as usize }
    pub fn add_months(self, n: i32) -> Day {
        let k = self.y * 12 + self.m as i32 - 1 + n;
        let mut x = Day { y: k.div_euclid(12), m: k.rem_euclid(12) as u32 + 1, d: 1 };
        x.d = self.d.min(x.month_len());
        x
    }
    pub fn long(self) -> String { format!("{} {} {}", DAYS[self.weekday()], if self.d == 1 { "1er".into() } else { self.d.to_string() }, MONTHS[self.m as usize - 1]) }
    /// « aujourd'hui », « demain », « jeudi », « 5 janv. »
    pub fn near(self, today: Day) -> String {
        match self.num() - today.num() {
            -1 => "hier".into(), 0 => "aujourd'hui".into(), 1 => "demain".into(),
            2..=6 => DAYS[self.weekday()].into(),
            _ => { let m = MONTHS[self.m as usize - 1]; format!("{} {}", self.d, if m.chars().count() > 5 { format!("{}.", m.chars().take(4).collect::<String>()) } else { m.into() }) }
        }
    }
    /// Numéro de semaine ISO.
    pub fn week(self) -> i64 { let th = self.add(3 - self.weekday() as i64); (th.num() - Day { y: th.y, m: 1, d: 1 }.num()) / 7 + 1 }
}
pub fn cap(s: &str) -> String { let mut c = s.chars(); c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default() }

/// Instant local : jour et minutes depuis minuit.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Now { pub day: Day, pub min: u32, pub sec: u32 }
impl Now { pub fn hm(&self) -> String { format!("{:02}:{:02}", self.min / 60, self.min % 60) } }

/// « 2026-12-28T18:00:00.123+00:00 » → secondes Unix.
pub fn iso(s: &str) -> Option<i64> {
    let n = |a: usize, b: usize| s.get(a..b)?.parse::<i64>().ok();
    let d = Day::new(n(0, 4)? as i32, n(5, 7)? as u32, n(8, 10)? as u32)?;
    let off = s.rfind(['+', '-']).filter(|i| *i > 10).and_then(|i| Some((if s.as_bytes()[i] == b'-' { -1 } else { 1 }) * (n(i + 1, i + 3)? * 3600 + n(i + 4, i + 6)? * 60))).unwrap_or(0);
    Some(d.num() * 86400 + n(11, 13)? * 3600 + n(14, 16)? * 60 + n(17, 19).unwrap_or(0) - off)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dates_iso() {
        assert_eq!(iso("1970-01-02T01:00:00Z"), Some(90000));
        assert_eq!(iso("1970-01-02T01:00Z"), Some(90000));
        assert_eq!(iso("1970-01-02T01:00:00.5+01:00"), Some(86400));
    }
    #[test]
    fn jours() {
        let d = Day::new(2026, 12, 28).unwrap();
        assert_eq!((d.weekday(), d.week()), (0, 53));
        assert_eq!(d.add(5), Day { y: 2027, m: 1, d: 2 });
        assert_eq!(Day { y: 2024, m: 1, d: 31 }.add_months(1), Day { y: 2024, m: 2, d: 29 });
        assert_eq!(d.add(1).near(d), "demain");
        assert_eq!(d.add(8).near(d), "5 janv.");
        for n in (-200000..200000).step_by(37) { assert_eq!(Day::from_num(n).num(), n); }
        assert!(Day::new(2026, 2, 30).is_none());
    }
}
