//! Météo : heures et jours à venir, et la phrase qui dit quand il va pleuvoir.
use super::time::Day;

#[derive(Clone, Debug, PartialEq)]
pub struct Hour { pub day: Day, pub h: u32, pub temp: f32, pub code: u32, pub light: bool, /// Risque de pluie, en %.
    pub rain: u32 }
#[derive(Clone, Debug)]
pub struct Sky { pub day: Day, pub min: f32, pub max: f32, pub code: u32, pub rain: u32, pub mm: f32, pub wind: f32, pub gust: f32, pub uv: f32, pub rise: String, pub set: String }
#[derive(Clone, Debug)]
pub struct Weather { pub temp: f32, pub feels: f32, pub code: u32, pub day: bool, /// À partir de l'heure suivante.
    pub hours: Vec<Hour>, pub days: Vec<Sky>, /// Pluie des deux heures à venir, en mm par quart d'heure ; le premier commence dans `first` minutes.
    pub near: Vec<f32>, pub first: u32 }

/// Un degré rond, sans « -0° ».
pub fn deg(t: f32) -> String { format!("{}°", t.round() as i32) }
fn wet(code: u32, rain: u32) -> bool { (code >= 51 && rain >= 30) || rain >= 60 }
fn snow(code: u32) -> bool { matches!(code, 71..=77 | 85 | 86) }
impl Weather {
    /// Minutes avant la pluie, s'il fait sec et qu'elle arrive dans l'heure.
    pub fn rain_in(&self) -> Option<u32> { let i = self.near.iter().take(4).position(|v| *v >= 0.1)?; (self.code < 51).then_some(self.first + i as u32 * 15) }
    /// Ce qu'on veut savoir avant de sortir, sur douze heures.
    pub fn note(&self) -> String {
        let l = &self.hours[..self.hours.len().min(12)];
        let what = |code| if snow(code) { "neige" } else { "pluie" };
        if self.code >= 51 { return match l.iter().find(|h| !wet(h.code, h.rain)) { Some(h) => format!("Fin de la {} vers {} h", what(self.code), h.h), None => format!("De la {} pour les 12 prochaines heures", what(self.code)) }; }
        if let Some(m) = self.rain_in() { return format!("Pluie dans {m} min environ"); }
        match l.iter().find(|h| wet(h.code, h.rain)) { Some(h) => format!("{} probable vers {} h", if snow(h.code) { "Neige" } else { "Pluie" }, h.h), None => "Pas de pluie dans les 12 heures".into() }
    }
    /// Heures à montrer : les 24 prochaines, ou celles du jour choisi.
    pub fn slice(&self, day: usize) -> &[Hour] {
        let from = match self.days.get(day) { Some(d) if day > 0 => self.hours.iter().position(|h| h.day == d.day).unwrap_or(0), _ => 0 };
        &self.hours[from..self.hours.len().min(from + 24)]
    }
}
pub fn uv(v: f32) -> &'static str { match v.round() as i32 { ..=2 => "faible", 3..=5 => "modéré", 6..=7 => "fort", 8..=10 => "très fort", _ => "extrême" } }
#[cfg(test)]
mod tests {
    use super::*;
    fn w(code: u32, l: &[(u32, u32)]) -> Weather {
        let d = Day { y: 2026, m: 12, d: 28 };
        let sky = |day| Sky { day, min: 0., max: 0., code: 0, rain: 0, mm: 0., wind: 0., gust: 0., uv: 0., rise: String::new(), set: String::new() };
        Weather { temp: 0., feels: 0., code, day: true, hours: l.iter().enumerate().map(|(i, x)| Hour { day: d.add((i as i64 + 20) / 24), h: (i as u32 + 20) % 24, temp: 5., code: x.0, light: true, rain: x.1 }).collect(), days: vec![sky(d), sky(d.add(1))], near: vec![], first: 0 }
    }
    #[test]
    fn avant_de_sortir() {
        assert_eq!(w(3, &[(3, 0), (61, 10), (61, 70)]).note(), "Pluie probable vers 22 h");
        assert_eq!(w(3, &[(3, 0), (73, 80)]).note(), "Neige probable vers 21 h");
        assert_eq!(w(61, &[(61, 90), (3, 10)]).note(), "Fin de la pluie vers 21 h");
        assert_eq!(w(0, &[(0, 0)]).note(), "Pas de pluie dans les 12 heures");
        let soon = Weather { near: vec![0., 0., 0.4], first: 10, ..w(3, &[(3, 0)]) };
        assert_eq!((soon.note().as_str(), Weather { code: 61, ..soon.clone() }.rain_in(), Weather { near: vec![0.; 8], ..soon.clone() }.rain_in()), ("Pluie dans 40 min environ", None, None));
        assert_eq!(deg(-0.4), "0°");
    }
    #[test]
    fn heures_du_jour_choisi() {
        let x = w(0, &[(0, 0); 28]);
        assert_eq!((x.slice(0)[0].h, x.slice(0).len()), (20, 24));
        assert_eq!((x.slice(1)[0].h, x.slice(1).len()), (0, 24));
    }
}
