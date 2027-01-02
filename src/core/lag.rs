//! « Pourquoi ça rame ? » : des mesures vers une cause dite simplement.
/// Programme qui pèse. `sys` : de Windows, il ne se ferme pas.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Heavy { pub name: String, pub pid: u32, pub cpu: f32, pub ram: f64, pub sys: bool, pub game: bool }
/// Quelques secondes de mesure. Parts de 0 à 1 ; rien si le PC ne donne pas la valeur.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sample { pub at: i64, pub cpu: f32, pub ram: f32, pub gpu: Option<f32>, pub vram: Option<f32>, /// Degrés de la carte graphique.
    pub heat: Option<f32>, pub disk: Option<f32>, /// Vitesse du processeur par rapport à sa vitesse normale.
    pub speed: Option<f32>, pub unplugged: bool, pub wifi: bool, /// Aller-retour vers Internet et vers la box, en ms ; écart entre deux paquets.
    pub ping: Option<f32>, pub near: Option<f32>, pub jitter: f32, /// Part des paquets perdus.
    pub lost: f32, pub apps: Vec<Heavy>, /// Images par seconde d'un écran qui sait faire mieux, et son maximum.
    pub screen: Option<(u32, u32)> }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind { Memory, App, Cpu, Slowed, Heat, Disk, Video, Card, Wifi, Line, Screen }
#[derive(Clone, Debug, PartialEq)]
pub struct Cause { pub kind: Kind, pub title: String, pub help: String, pub app: Option<Heavy> }

fn go(b: f64) -> String { if b >= 1e9 { format!("{:.1} Go", b / 1e9).replace('.', ",") } else { format!("{:.0} Mo", b / 1e6) } }
fn pc(v: f32) -> i32 { (v * 100.).round() as i32 }
fn one(s: &Sample) -> Vec<Cause> {
    let mut l = vec![];
    let mut add = |kind, title: String, help: String, app: Option<&Heavy>| l.push(Cause { kind, title, help, app: app.cloned() });
    let other = || s.apps.iter().filter(|a| !a.game);
    let game = s.apps.iter().any(|a| a.game);
    if s.ram > 0.9 {
        let a = other().filter(|a| !a.sys && a.ram > 5e8).max_by(|a, b| a.ram.total_cmp(&b.ram));
        add(Kind::Memory, format!("La mémoire est pleine à {} %", pc(s.ram)), a.map_or("Ferme ce dont tu ne te sers pas".into(), |a| format!("{} en prend {}", a.name, go(a.ram))), a);
    }
    let busy = other().filter(|a| a.cpu > 0.2).max_by(|a, b| a.cpu.total_cmp(&b.cpu));
    if let Some(a) = busy { add(Kind::App, format!("{} occupe le processeur", a.name), format!("{} % à lui seul{}", pc(a.cpu), if a.sys { ", ça passe tout seul" } else { "" }), Some(a)); }
    if s.speed.is_some_and(|v| v < 0.7) && s.cpu > 0.5 { add(Kind::Slowed, "Ton PC se retient".into(), if s.unplugged { "Il est sur batterie : branche-le" } else { "Il chauffe sans doute : dégage ses aérations" }.into(), None); }
    else if s.cpu > 0.92 && busy.is_none() { add(Kind::Cpu, "Le processeur est à fond".into(), if game { "Le jeu demande beaucoup : baisse un peu ses réglages" } else { "Trop de choses à la fois" }.into(), None); }
    if let Some(v) = s.heat.filter(|v| *v >= 88.) { add(Kind::Heat, format!("La carte graphique chauffe : {v:.0}°"), "Dégage les aérations, ou limite les images par seconde".into(), None); }
    if s.disk.is_some_and(|v| v > 0.9) { add(Kind::Disk, "Le disque travaille sans arrêt".into(), "Un téléchargement ou une mise à jour, peut-être".into(), None); }
    if s.vram.is_some_and(|v| v > 0.95) { add(Kind::Video, "La mémoire de la carte graphique est pleine".into(), "Baisse la qualité des textures du jeu".into(), None); }
    // normal pendant un jeu, sauf si rien d'autre ne l'explique
    if game && s.gpu.is_some_and(|v| v > 0.97) { add(Kind::Card, "La carte graphique est à fond".into(), "Baisse un peu les graphismes si les images sautent".into(), None); }
    if let Some((n, best)) = s.screen { add(Kind::Screen, format!("Ton écran est réglé sur {n} Hz"), format!("Il sait faire {best} : tout sera plus fluide"), None); }
    // la box répond mal : c'est chez toi ; elle répond bien, c'est derrière
    if s.near.is_some_and(|v| v > 25.) { add(Kind::Wifi, "La liaison avec ta box est mauvaise".into(), if s.wifi { "Rapproche-toi, ou branche un câble" } else { "Vérifie le câble" }.into(), None); }
    else if s.lost >= 0.15 || s.jitter > 40. || s.ping.is_some_and(|v| v > 120.) {
        add(Kind::Line, "La connexion est instable".into(), if s.lost >= 0.15 { format!("{} % des paquets se perdent", pc(s.lost)) } else { format!("{:.0} ms de délai{}", s.ping.unwrap_or(0.), if s.jitter > 40. { ", et il varie beaucoup" } else { "" }) }, None);
    }
    l
}
/// Trois causes au plus, la plus gênante d'abord. Sur plusieurs mesures, il en faut une sur trois : un pic ne prouve rien.
pub fn causes(l: &[Sample]) -> Vec<Cause> {
    let mut o: Vec<(usize, Cause)> = vec![];
    for c in l.iter().rev().flat_map(one) { match o.iter_mut().find(|x| x.1.kind == c.kind) { Some(x) => x.0 += 1, None => o.push((1, c)) } }
    o.retain(|x| x.0 * 3 >= l.len());
    // la carte à fond n'est une cause que faute de mieux
    if o.len() > 1 { o.retain(|x| x.1.kind != Kind::Card); }
    o.sort_by_key(|x| [Kind::Memory, Kind::Wifi, Kind::Line, Kind::App, Kind::Slowed, Kind::Heat, Kind::Disk, Kind::Cpu, Kind::Screen, Kind::Video, Kind::Card].iter().position(|k| *k == x.1.kind));
    o.into_iter().map(|x| x.1).take(3).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    fn app(name: &str, cpu: f32, ram: f64, game: bool) -> Heavy { Heavy { name: name.into(), cpu, ram, game, ..Default::default() } }
    fn kinds(l: &[Sample]) -> Vec<Kind> { causes(l).into_iter().map(|c| c.kind).collect() }
    #[test]
    fn une_cause_claire() {
        let calm = Sample { cpu: 0.3, ram: 0.6, ping: Some(18.), near: Some(2.), ..Default::default() };
        assert!(causes(std::slice::from_ref(&calm)).is_empty());
        let full = Sample { ram: 0.95, apps: vec![app("LoL", 0.5, 6e9, true), app("Chrome", 0.02, 4.2e9, false)], ..calm.clone() };
        assert_eq!(causes(std::slice::from_ref(&full))[0].help, "Chrome en prend 4,2 Go", "jamais le jeu lui-même");
        // la box répond mal : le délai vers Internet n'accuse pas l'opérateur
        assert_eq!(kinds(&[Sample { near: Some(60.), ping: Some(200.), ..calm.clone() }]), [Kind::Wifi]);
        assert_eq!(kinds(&[Sample { lost: 0.3, ..calm.clone() }]), [Kind::Line]);
        let hard = Sample { gpu: Some(1.), apps: vec![app("LoL", 0.5, 6e9, true)], ..calm.clone() };
        assert_eq!((kinds(std::slice::from_ref(&hard)), kinds(&[Sample { ram: 0.95, ..hard.clone() }])), (vec![Kind::Card], vec![Kind::Memory]));
        assert_eq!(kinds(&[Sample { screen: Some((60, 165)), ..hard.clone() }]), [Kind::Screen], "plus utile que « la carte est à fond »");
        // un seul pic sur six mesures ne compte pas
        let mut l = vec![calm.clone(); 5];
        l.push(full);
        assert!(causes(&l).is_empty());
    }
}
