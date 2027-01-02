//! Réveils : heure, jours, et une aube sur les LED de Lueur avant l'heure.
use super::time::{Day, Now};
use crate::ui::{hex, parse};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub enum Repeat { Once, Daily, Week }
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Alarm {
    pub min: u32, pub repeat: Repeat, pub on: bool,
    /// Durée de l'aube en minutes ; 0 : aucune.
    pub dawn: u32,
    pub from: u32, pub to: u32, /// Luminosité du début et de la fin, en %.
    pub low: u32, pub high: u32, /// Minutes d'éclairage après l'arrêt.
    pub hold: u32,
    /// Arrêt en deux temps : il sonne jusqu'à « Je suis levé ».
    #[serde(default)] pub sure: bool, /// Sort le PC de veille.
    #[serde(default)] pub wake: bool,
    /// Dernier jour où il a sonné.
    #[serde(default)] pub rung: Option<Day>,
}
/// Durées d'aube proposées, en minutes.
pub const DAWN: [u32; 4] = [0, 10, 20, 40];
/// Couleurs de l'aube : nom, début, fin.
pub const SKIES: [(&str, u32, u32); 4] = [("Soleil", 0xFF4500, 0xFFD4C2), ("Blanc doux", 0xFF8A3D, 0xFFF1E0), ("Ciel", 0x2040C0, 0xDDEBFF), ("Rose", 0xC2185B, 0xFFD6E7)];
impl Alarm {
    pub fn new(min: u32, repeat: Repeat) -> Alarm { Alarm { min, repeat, on: true, dawn: 0, from: 0xFF4500, to: 0xFFD4C2, low: 5, high: 100, hold: 15, sure: false, wake: false, rung: None } }
    fn day(&self, d: Day) -> bool { self.repeat != Repeat::Week || d.weekday() < 5 }
    /// Minutes avant la prochaine sonnerie.
    pub fn left(&self, n: Now) -> Option<i64> {
        if !self.on { return None; }
        (0..8).find_map(|i| { let d = n.day.add(i); let m = i * 1440 + self.min as i64 - n.min as i64; (m >= 0 && self.day(d) && self.rung != Some(d)).then_some(m) })
    }
    /// C'est l'heure. Cinq minutes de marge : le PC sort peut-être de veille.
    pub fn due(&self, n: Now) -> bool { self.on && self.day(n.day) && self.rung != Some(n.day) && (self.min..self.min + 5).contains(&n.min) }
    /// Son heure est passée aujourd'hui : rallumé, il attend son prochain jour au lieu de sonner aussitôt.
    pub fn passed(&self, n: Now) -> bool { self.on && self.min <= n.min }
    /// Jour où il aurait dû sonner pendant que le PC dormait.
    pub fn missed(&self, from: Now, to: Now) -> Option<Day> {
        (0..=(to.day.num() - from.day.num()).clamp(-1, 7)).map(|i| from.day.add(i)).find(|d| self.on && self.day(*d) && self.rung != Some(*d) && slept(*d, self.min, from, to))
    }
    pub fn ring(&mut self, d: Day) { self.rung = Some(d); if self.repeat == Repeat::Once { self.on = false; } }
    /// Couleur et luminosité (0 à 1) de l'aube en ce moment.
    pub fn light(&self, n: Now) -> Option<(u32, f32)> {
        let left = self.left(n)? as f32 - n.sec as f32 / 60.;
        if self.dawn == 0 || left > self.dawn as f32 { return None; }
        Some(self.glow((1. - left / self.dawn as f32).clamp(0., 1.)))
    }
    pub fn glow(&self, u: f32) -> (u32, f32) {
        let u = u * u * (3. - 2. * u);
        let c = hex(self.from).mix(hex(self.to), u).to_hex();
        (u32::from_str_radix(&c[1..], 16).unwrap_or(self.to), (self.low as f32 + (self.high as f32 - self.low as f32) * u) / 100.)
    }
    pub fn label(&self) -> String {
        let r = match self.repeat { Repeat::Once => "Une fois", Repeat::Daily => "Chaque jour", Repeat::Week => "En semaine" };
        if self.dawn > 0 { format!("{r} · aube de {} min", self.dawn) } else { r.into() }
    }
}
/// Cette heure est tombée dans un trou de plus de cinq minutes. Les cinq dernières sonnent encore à temps.
pub fn slept(d: Day, min: u32, from: Now, to: Now) -> bool {
    let at = |d: Day, m: u32| d.num() * 1440 + m as i64;
    let (t, a, b) = (at(d, min), at(from.day, from.min), at(to.day, to.min));
    t > a && t + 5 <= b
}
/// Une sonnerie, et le réveil dont elle vient. Même `topic` (un match) : la dernière remplace l'autre.
#[derive(Clone, Debug, PartialEq)]
pub struct Bell { pub text: String, pub topic: String, pub wake: Option<Alarm> }
/// Celle qu'on entend, puis celles qui attendent « Arrêter ». Un réveil passe toujours devant.
#[derive(Default)]
pub struct Bells { pub now: Option<Bell>, wait: Vec<Bell> }
impl Bells {
    pub fn add(&mut self, mut b: Bell) {
        let same = (b.text.clone(), b.topic.clone());
        let like = |x: &Bell| x.text == same.0 || !same.1.is_empty() && x.topic == same.1;
        // deux réveils à la même minute : « Je suis levé » reste demandé
        if self.now.iter().chain(&self.wait).any(|x| like(x) && x.wake.as_ref().is_some_and(|w| w.sure)) { if let Some(w) = &mut b.wake { w.sure = true; } }
        self.wait.retain(|x| !like(x));
        match self.now.take() {
            Some(n) if !like(&n) && b.wake.is_some() && n.wake.is_none() => { self.wait.insert(0, n); self.now = Some(b); }
            Some(n) if !like(&n) => { self.now = Some(n); self.wait.push(b); }
            _ => self.now = Some(b),
        }
    }
    /// Arrêtée : la suivante.
    pub fn next(&mut self) -> Option<&Bell> {
        let i = self.wait.iter().position(|b| b.wake.is_some()).unwrap_or(0);
        self.now = (i < self.wait.len()).then(|| self.wait.remove(i));
        self.now.as_ref()
    }
    pub fn waking(&self) -> bool { self.now.as_ref().is_some_and(|b| b.wake.is_some()) }
}
pub enum Typed { Timer(u32), Alarm(Alarm) }
/// Tapé dans le panneau du minuteur : « 12 », « 12 min », « 1h30 » : minuteur ; « réveil 7h » : réveil.
pub fn typed(s: &str, n: Now) -> Option<Typed> {
    if let Some(a) = parse_alarm(s, n) { return Some(Typed::Alarm(a)); }
    let s: String = s.to_lowercase().split_whitespace().collect();
    let m = match s.split_once('h') { Some((h, m)) => h.parse::<u32>().ok()? * 60 + if m.is_empty() { 0 } else { m.trim_end_matches("min").parse().ok()? }, None => s.trim_end_matches("minutes").trim_end_matches("min").trim_end_matches('m').parse().ok()? };
    (1..=1440).contains(&m).then_some(Typed::Timer(m))
}
/// « réveil 6h50 en semaine » ; « tous les jours » : chaque jour ; sinon une fois.
pub fn parse_alarm(s: &str, n: Now) -> Option<Alarm> {
    let low = s.trim().to_lowercase();
    let rest = ["réveil", "reveil", "alarme"].iter().find_map(|w| low.strip_prefix(w)).filter(|r| !r.starts_with(char::is_alphabetic))?;
    let min = super::quick::quick(&format!("x {rest}"), n).min?;
    Some(Alarm::new(min, if rest.contains("semaine") { Repeat::Week } else if rest.contains("jours") || rest.contains("chaque") { Repeat::Daily } else { Repeat::Once }))
}
/// Réveils d'AyBar 1.
pub fn from_v1(v: &serde_json::Value) -> Vec<Alarm> {
    v.as_array().into_iter().flatten().filter_map(|a| {
        let (h, m) = a["time"].as_str()?.split_once(':')?;
        let mut x = Alarm::new(h.parse::<u32>().ok()? * 60 + m.parse::<u32>().ok()?, match a["repeat"].as_str() { Some("weekdays") => Repeat::Week, Some("daily") => Repeat::Daily, _ => Repeat::Once });
        x.on = a["on"] == true;
        let w = &a["wake"];
        let n = |k: &str, d: u32| w[k].as_u64().map_or(d, |v| v as u32);
        let c = |k: &str, d: u32| w[k].as_str().and_then(parse).and_then(|c| u32::from_str_radix(&c.to_hex()[1..], 16).ok()).unwrap_or(d);
        x.sure = w["challenge"] == true;
        if w["light"] == true { (x.dawn, x.from, x.to, x.low, x.high, x.hold) = (n("minutes", 20), c("from", x.from), c("to", x.to), n("low", 5), n("high", 100), n("hold", 15)); }
        Some(x)
    }).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sonneries_en_file() {
        let b = |t: &str, topic: &str| Bell { text: t.into(), topic: topic.into(), wake: None };
        let wake = Bell { wake: Some(Alarm::new(420, Repeat::Daily)), ..b("Réveil", "") };
        let now = |l: &Bells| l.now.as_ref().map(|b| b.text.clone()).unwrap_or_default();
        let mut l = Bells::default();
        for x in [b("But 1-0", "m"), b("Pain", ""), b("But 2-0", "m"), b("Pain", "")] { l.add(x); }
        assert_eq!((now(&l), l.wait.len()), ("But 2-0".into(), 1), "un seul but par match, une seule fois le pain");
        l.add(wake.clone());
        assert_eq!((now(&l), l.waking(), l.wait.len()), ("Réveil".into(), true, 2), "un vieux rappel ne cache pas un réveil");
        l.add(b("Loyer", ""));
        l.next();
        assert_eq!((now(&l), l.waking()), ("But 2-0".into(), false));
        l.next(); l.next();
        assert_eq!(now(&l), "Loyer");
        assert!(l.next().is_none() && l.now.is_none());
    }
    #[test]
    fn manques() {
        let n = |d, h: u32, m: u32| Now { day: Day { y: 2026, m: 12, d }, min: h * 60 + m, sec: 0 };
        let mut a = parse_alarm("réveil 19:00", n(28, 14, 0)).unwrap();
        assert_eq!((a.missed(n(28, 18, 50), n(28, 19, 10)), a.missed(n(28, 18, 50), n(28, 19, 3)), a.missed(n(28, 19, 1), n(28, 19, 2))), (Some(n(28, 0, 0).day), None, None), "à 19 h 03, il sonne encore");
        assert_eq!(a.missed(n(28, 23, 0), n(30, 8, 0)), Some(n(29, 0, 0).day), "deux nuits");
        a.ring(n(28, 0, 0).day);
        assert!(!a.on && a.missed(n(28, 18, 50), n(28, 19, 10)).is_none());
        a.on = true;
        assert!(a.passed(n(28, 19, 2)) && !a.passed(n(28, 18, 0)));
    }
    #[test]
    fn reveils() {
        let n = |d, h: u32, m: u32| Now { day: Day { y: 2026, m: 12, d }, min: h * 60 + m, sec: 0 };
        let mut a = parse_alarm("Réveil 6h50 en semaine", n(28, 14, 30)).unwrap();
        assert_eq!((a.min, a.repeat, a.left(n(28, 6, 0)), a.left(n(28, 14, 50))), (410, Repeat::Week, Some(50), Some(960)));
        assert_eq!(a.left(n(1, 6, 50)).map(|_| 0), Some(0));
        // vendredi 1er janvier 2027 au soir : lundi
        assert_eq!(a.left(Now { day: Day { y: 2027, m: 1, d: 1 }, min: 410 + 60, sec: 0 }), Some(3 * 1440 - 60));
        assert!(a.due(n(28, 6, 52)) && !a.due(n(28, 6, 49)) && !a.due(n(27, 6, 50)), "dimanche : non");
        a.dawn = 20;
        assert_eq!((a.light(n(28, 6, 20)), a.light(n(28, 6, 30)), a.light(n(28, 6, 50))), (None, Some((0xFF4500, 0.05)), Some((0xFFD4C2, 1.))));
        a.ring(n(28, 6, 50).day);
        assert!(!a.due(n(28, 6, 51)) && a.on && a.light(n(28, 6, 51)).is_none());
        let mut o = parse_alarm("réveil 19:00", n(28, 14, 0)).unwrap();
        o.ring(n(28, 19, 0).day);
        assert!(!o.on);
        assert_eq!((parse_alarm("Réveiller Paul 9h", n(28, 14, 0)).is_some(), parse_alarm("pain 9h", n(28, 14, 0))), (false, None));
        let v = from_v1(&serde_json::json!([{ "time": "06:50", "repeat": "weekdays", "on": false, "wake": { "light": true, "minutes": 20, "from": "#ff4500", "to": "#ffd4c2", "low": 5, "high": 100, "hold": 30 } }, { "time": "x" }]));
        assert_eq!((v.len(), v[0].dawn, v[0].hold, v[0].to, v[0].on), (1, 20, 30, 0xFFD4C2, false));
    }
}
