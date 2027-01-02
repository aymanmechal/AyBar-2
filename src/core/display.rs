//! Écrans branchés et façons de s'en servir : étendre, dupliquer, un seul.
/// Un écran branché. `key` : sa prise, la même tant qu'il y reste.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Display { pub key: (i64, u32), pub name: String, /// HDMI, DisplayPort, intégré…
    pub link: &'static str, pub on: bool, pub main: bool, pub at: (i32, i32), pub size: (i32, i32), pub hz: u32, /// Le mieux à cette taille.
    pub best: u32 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Displays { pub list: Vec<Display>, /// La même image sur au moins deux écrans.
    pub twin: bool }
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum View { Extend, Twin, Only(usize) }

impl Displays {
    /// Toujours dans le même ordre : les chiffres s'apprennent.
    pub fn views(&self) -> Vec<View> { if self.list.len() < 2 { return vec![]; } [View::Extend, View::Twin].into_iter().chain((0..self.list.len()).map(View::Only)).collect() }
    pub fn now(&self) -> Option<View> {
        let on: Vec<usize> = (0..self.list.len()).filter(|i| self.list[*i].on).collect();
        match on[..] { [] => None, [i] => Some(View::Only(i)), _ if self.twin => Some(View::Twin), _ => Some(View::Extend) }
    }
    /// Ne garder que l'écran principal est sûr. Un autre est peut-être éteint au bouton, ou sur une autre entrée, même si Windows le croit allumé.
    pub fn risky(&self, v: View) -> bool { matches!(v, View::Only(i) if self.twin || !self.list.get(i).is_some_and(|d| d.on && d.main)) }
    /// De gauche à droite, comme sur le bureau ; les écrans éteints à la fin.
    pub fn row(&self) -> Vec<usize> { let mut l: Vec<usize> = (0..self.list.len()).collect(); l.sort_by_key(|i| { let d = &self.list[*i]; (!d.on, if d.on { d.at.0 } else { 0 }) }); l }
    /// L'écran à cet endroit du bureau.
    pub fn at(&self, at: (i32, i32)) -> Option<usize> { self.list.iter().position(|d| d.on && d.at == at) }
}
impl Display {
    /// L'écran sait faire nettement mieux que son réglage.
    pub fn faster(&self) -> Option<u32> { (self.on && self.hz > 0 && self.best > self.hz + 5).then_some(self.best) }
}
/// Deux écrans du même modèle : numérotés.
pub fn name_all(l: &mut [Display]) {
    for d in l.iter_mut() { if d.name.trim().is_empty() { d.name = if d.link == "Intégré" { "Écran du PC".into() } else { "Écran".into() }; } }
    let all: Vec<String> = l.iter().map(|d| d.name.clone()).collect();
    for (i, d) in l.iter_mut().enumerate() { if all.iter().filter(|n| **n == all[i]).count() > 1 { d.name = format!("{} {}", all[i], all[..=i].iter().filter(|n| **n == all[i]).count()); } }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn d(name: &str, on: bool, x: i32) -> Display { Display { name: name.into(), on, main: on && x == 0, at: (x, 0), hz: 60, best: 144, ..Default::default() } }
    #[test]
    fn affichages() {
        let mut l = Displays { list: vec![d("A", true, 0), d("B", true, -1920)], twin: false };
        assert_eq!((l.views().len(), l.now(), l.row(), l.at((-1920, 0))), (4, Some(View::Extend), vec![1, 0], Some(1)));
        assert!(l.risky(View::Only(1)) && !l.risky(View::Only(0)), "allumé d'après Windows, éteint au bouton");
        l.twin = true;
        assert_eq!(l.now(), Some(View::Twin));
        (l.twin, l.list[1].on) = (false, false);
        assert_eq!((l.now(), l.risky(View::Only(1)), l.risky(View::Only(0)), l.risky(View::Extend)), (Some(View::Only(0)), true, false, false));
        l.list.pop();
        assert!(l.views().is_empty(), "un seul écran : rien à choisir");
    }
    #[test]
    fn noms_et_vitesse() {
        let mut l = vec![d("DELL", true, 0), d("", true, 0), d("DELL", true, 0)];
        name_all(&mut l);
        assert_eq!(l.iter().map(|d| d.name.as_str()).collect::<Vec<_>>(), ["DELL 1", "Écran", "DELL 2"]);
        assert_eq!((l[0].faster(), Display { best: 60, hz: 59, ..l[0].clone() }.faster()), (Some(144), None));
    }
}
