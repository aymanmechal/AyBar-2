//! Barre à partager : son allure, ses tuiles, ses dossiers. Rien de personnel : ni compte, ni chemin, ni lien, ni commande.
use super::config::{on_bar, place_key, Config, Folder, Pin, PinApp, RELAY};
use super::setup::{plain, Found};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

type Bars = Option<BTreeMap<String, Vec<String>>>;
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Look { /// Version qui l'a écrite ; vide : ce n'est pas une barre.
    pub barre: String, pub mode: String, pub accent: String, pub size: String, pub fx: String, pub top: bool, pub stretch: bool, pub seconds: bool,
    pub tiles: Vec<String>, pub second: Vec<String>, pub relay: Vec<String>, small: Bars, large: Bars, gauges: Bars, pub apps: Vec<App> }
/// Une app par son nom, ou un dossier.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct App { pub name: String, pub color: String, pub apps: Option<Vec<App>> }

fn names(l: &[Pin]) -> Vec<App> { l.iter().map(|p| match p { Pin::App(a) => App { name: a.name.clone(), ..Default::default() }, Pin::Folder(f) => App { name: f.name.clone(), color: f.color.clone(), apps: Some(names(&f.apps)) } }).collect() }
/// `side` : position de l'autre écran. Elle n'est pas écrite : chez quelqu'un d'autre, elle n'a pas de sens.
pub fn of(c: &Config, side: Option<(i32, i32)>) -> Look {
    let per = |m: &Bars| m.as_ref().map(|m| {
        let mut o = BTreeMap::new();
        if let Some(l) = m.get("") { o.insert(String::new(), l.clone()); }
        if let Some(l) = side.and_then(|s| on_bar(&Some(m.clone()), s).cloned()) { o.insert("*".into(), l); }
        if let Some(l) = m.get(&place_key(RELAY)) { o.insert(place_key(RELAY), l.clone()); }
        o
    });
    Look { barre: env!("CARGO_PKG_VERSION").into(), mode: c.mode.clone(), accent: c.accent.clone(), size: c.size.clone(), fx: c.fx.clone(), top: c.top, stretch: c.stretch, seconds: c.seconds,
        tiles: c.tiles.clone(), second: side.map_or(&c.second, |s| c.tiles_at(s)).clone(), relay: c.bars.get(&place_key(RELAY)).cloned().unwrap_or_default(), small: per(&c.small), large: per(&c.large), gauges: per(&c.gauges), apps: names(&c.pins) }
}
/// Les apps de cette barre qui existent ici. Une app absente est passée, un dossier vide aussi.
pub fn pins(l: &[App], have: &[Found]) -> Vec<Pin> { find(l, have, &mut vec![], 0) }
fn find(l: &[App], have: &[Found], used: &mut Vec<String>, deep: usize) -> Vec<Pin> {
    l.iter().enumerate().filter_map(|(i, a)| {
        if let Some(k) = &a.apps {
            let apps = if deep < 2 { find(k, have, used, deep + 1) } else { vec![] };
            return (!apps.is_empty()).then(|| Pin::Folder(Folder { id: format!("p{deep}{i}"), name: a.name.chars().take(40).collect(), color: a.color.clone(), apps }));
        }
        let n = plain(&a.name);
        if n.is_empty() { return None; }
        let near = |x: &str, y: &str| x.strip_prefix(y).is_some_and(|r| r.starts_with(' '));
        let free = |f: &&Found| !used.contains(&f.key);
        let f = have.iter().filter(free).find(|f| plain(&f.name) == n).or_else(|| have.iter().filter(free).find(|f| { let m = plain(&f.name); near(&m, &n) || near(&n, &m) }))?;
        used.push(f.key.clone());
        Some(Pin::App(PinApp { path: f.path.clone(), name: f.name.clone() }))
    }).collect()
}
/// Met cette barre. Comptes, tâches, raccourcis et réglages de Windows restent ceux d'ici.
pub fn wear(c: &mut Config, l: Look, pins: Vec<Pin>) {
    (c.mode, c.accent, c.size, c.fx, c.top, c.stretch, c.seconds) = (l.mode, l.accent, l.size, l.fx, l.top, l.stretch, l.seconds);
    if !l.tiles.is_empty() { c.tiles = l.tiles; }
    (c.second, c.small, c.large, c.gauges) = (l.second, l.small, l.large, l.gauges);
    c.bars.clear();
    if !l.relay.is_empty() { c.bars.insert(place_key(RELAY), l.relay); }
    if !pins.is_empty() { c.pins = pins; }
    *c = std::mem::take(c).clean();
}

#[cfg(test)]
mod tests {
    use super::*;
    fn app(n: &str) -> Pin { Pin::App(PinApp { path: format!("C:\\Users\\Ayman\\{n}.exe"), name: n.into() }) }
    fn have(n: &str) -> Found { Found { name: n.into(), path: format!("D:\\{n}.lnk"), key: n.into(), game: false } }
    #[test]
    fn rien_de_personnel() {
        let mut c = Config { pins: vec![app("Chrome")], ..Default::default() };
        c.shelf = vec!["C:\\Users\\Ayman\\secret.pdf".into()];
        c.clips = Some(vec!["mot de passe".into()]);
        c.feeds = vec![super::super::config::Feed { url: "https://prive".into(), color: String::new() }];
        c.bars.insert("-1920,0".into(), vec!["start".into(), "clock".into()]);
        let l = of(&c, Some((-1920, 0)));
        let s = serde_json::to_string(&l).unwrap();
        for w in ["Ayman", "secret", "passe", "prive", "1920"] { assert!(!s.contains(w), "{w}"); }
        assert_eq!(l.second, ["start", "clock"]);
        assert_eq!(serde_json::from_str::<Look>(&s).unwrap(), l);
    }
    #[test]
    fn chez_quelqu_un_d_autre() {
        let l = names(&[app("Google Chrome"), Pin::Folder(Folder { id: "x".into(), name: "Jeux".into(), color: "#123456".into(), apps: vec![app("Steam"), app("Blender")] }), Pin::Folder(Folder { id: "y".into(), name: "Vide".into(), color: String::new(), apps: vec![app("Absente")] })]);
        let p = pins(&l, &[have("Steam"), have("Google Chrome"), have("Blender 4.2")]);
        assert_eq!(p.len(), 2);
        let Pin::Folder(f) = &p[1] else { panic!() };
        assert_eq!((f.name.as_str(), f.apps.len()), ("Jeux", 2));
        let mut c = Config { pins: vec![app("Mienne")], ..Default::default() };
        wear(&mut c, Look { barre: "2".into(), mode: "n'importe quoi".into(), tiles: vec!["start".into(), "inconnue".into()], ..Default::default() }, vec![]);
        assert_eq!((c.mode.as_str(), c.tiles.len(), c.pins.len()), ("auto", 1, 1));
    }
}
