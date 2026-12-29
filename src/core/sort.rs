//! Grand rangement : proposer un dossier à chaque fichier en vrac, d'après son nom et les dossiers déjà là.
//! Aucun fichier n'est ouvert, rien ne bouge ici. La personne change le plan, puis l'applique.
use super::search::fold;
use super::tidy::kind;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// Documents, images, vidéos, musique.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Roots { pub docs: PathBuf, pub images: PathBuf, pub videos: PathBuf, pub music: PathBuf }
#[derive(Clone, Debug, PartialEq)]
pub struct Dir { pub path: PathBuf, /// Pas encore créé : il peut être renommé.
    pub new: bool, pub on: bool }
#[derive(Clone, Debug, PartialEq)]
pub struct Item { pub path: PathBuf, /// Dossier proposé ; rien : le fichier reste où il est.
    pub to: Option<usize> }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plan { pub roots: Roots, pub dirs: Vec<Dir>, pub items: Vec<Item>, /// Dossiers déjà là, pour en choisir un autre.
    pub have: Vec<PathBuf> }
/// Un dossier déjà là, et les noms de ses fichiers.
pub struct Seen { pub path: PathBuf, pub files: Vec<String> }

/// Nom d'un dossier à créer, noms sous lesquels il existe peut-être, mots d'un fichier qui y va.
const THEMES: [(&str, &str, &str); 9] = [
    ("Stage et emploi", "stage alternance emploi travail candidatures", "cv curriculum motivation stage alternance candidature recruteur embauche recommandation"),
    ("Santé", "sante medical", "ordonnance medical medicale mutuelle vaccin vaccination dentiste kine doctolib hopital medecin"),
    ("Études", "etudes cours ecole scolarite fac lycee universite", "cours tp td exercice exercices examen bachelor licence master semestre devoir memoire corrige partiel scolarite revision revisions"),
    ("Logement", "logement appartement maison", "bail loyer quittance locataire locatif caution edf electricite habitation"),
    ("Banque et impôts", "banque impots finances", "rib iban releve impot impots imposition fiscal credit"),
    ("Papiers d'identité", "identite", "passeport identite permis cni naissance vitale"),
    ("Factures", "factures", "facture factures invoice devis recu receipt commande garantie"),
    ("Voyages", "voyages vacances", "boarding embarquement reservation hotel sncf airbnb itineraire"),
    ("Attestations et contrats", "attestations contrats papiers administratif", "attestation contrat certificat assurance"),
];
/// Mots qui ne disent rien du sujet.
const EMPTY: &str = "divers autres autre archives archive documents document images image photos photo videos video musique fichiers fichier dossier nouveau nouvelle trier telechargement telecharge sans titre copie copy final version projet projets test design capture ecran whatsapp avec pour dans from the and les des une est sur aux page ayant scan unnamed download trouve file files read me to of in on setup guide install tutorial readme";
/// Mots courts qui comptent quand même.
const SHORT: &str = "cv tp td";

fn words(s: &str) -> Vec<String> { fold(s).split(|c: char| !c.is_alphanumeric()).map(|w| w.trim_end_matches(|c: char| c.is_ascii_digit())).filter(|w| (w.chars().count() > 2 || has(SHORT, w)) && !w.chars().all(|c| c.is_ascii_digit()) && !EMPTY.split(' ').any(|e| e == *w)).map(String::from).collect() }
fn has(l: &str, w: &str) -> bool { l.split(' ').any(|x| x == w) }
fn stem(n: &str) -> &str { n.rsplit_once('.').map_or(n, |x| x.0) }
fn name(p: &Path) -> String { p.file_name().unwrap_or_default().to_string_lossy().into() }
/// Année écrite par un appareil photo ou un téléphone : IMG_20250714, PXL_2025…, VID-2025…, 2025-07-14.
fn shot_year(n: &str) -> Option<u32> {
    let low = n.to_lowercase();
    let rest = ["img", "vid", "pxl", "dsc", "mvimg", "photo", "video", "snapchat", "signal"].iter().find_map(|p| low.strip_prefix(p)).unwrap_or(&low).trim_start_matches(['_', '-', ' ']);
    let d: String = rest.chars().filter(|c| !"-_.".contains(*c)).take(8).collect();
    if d.len() != 8 || !d.bytes().all(|b| b.is_ascii_digit()) { return None; }
    let (y, m, j): (u32, u32, u32) = (d[..4].parse().ok()?, d[4..6].parse().ok()?, d[6..].parse().ok()?);
    ((2000..2100).contains(&y) && (1..=12).contains(&m) && (1..=31).contains(&j)).then_some(y)
}

impl Roots {
    /// Où va ce genre de fichier.
    pub fn of(&self, file: &str) -> &Path { match kind(file) { Some("images" | "captures") => &self.images, Some("videos") => &self.videos, Some("musique") => &self.music, _ => &self.docs } }
}
/// Sujet de chaque mot : dossiers qui portent ce nom (`true`), ou dont des fichiers le portent.
struct Index<'a> { seen: &'a [Seen], by: BTreeMap<String, BTreeMap<usize, (bool, usize)>> }
impl<'a> Index<'a> {
    fn new(seen: &'a [Seen]) -> Self {
        let mut by: BTreeMap<String, BTreeMap<usize, (bool, usize)>> = BTreeMap::new();
        for (i, s) in seen.iter().enumerate() {
            for w in words(&name(&s.path)) { by.entry(w).or_default().entry(i).or_default().0 = true; }
            for f in &s.files { for w in words(stem(f)).into_iter().collect::<BTreeSet<_>>() { by.entry(w).or_default().entry(i).or_default().1 += 1; } }
        }
        Index { seen, by }
    }
    /// Dossier le plus proche, et sa note : 3 pour un mot de son nom, moins pour un mot de ses fichiers.
    fn near(&self, file: &str, root: &Path) -> Option<(usize, f32)> {
        let mut score: BTreeMap<usize, f32> = BTreeMap::new();
        let all = words(stem(file)).into_iter().collect::<BTreeSet<_>>();
        // un nom très long finit toujours par ressembler à quelque chose
        let n = all.len().max(4) as f32 / 4.;
        for w in all {
            let Some(l) = self.by.get(&w) else { continue };
            let l: Vec<_> = l.iter().filter(|x| self.seen[*x.0].path.starts_with(root) && (x.1.0 || w.chars().count() > 3)).collect();
            // un mot présent partout ne prouve rien
            if l.len() > 4 { continue; }
            for (i, (own, n)) in &l { *score.entry(**i).or_default() += (if *own { 3. } else { 0.6 * (*n).min(4) as f32 }) / (l.len() as f32).sqrt(); }
        }
        score.into_iter().map(|(i, x)| (i, x / n)).max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)))
    }
}
/// Dossier déjà là pour ce thème, le moins enfoui d'abord.
fn home(seen: &[Seen], root: &Path, alias: &str) -> Option<PathBuf> {
    seen.iter().filter(|s| s.path.starts_with(root) && words(&name(&s.path)).iter().any(|w| has(alias, w))).min_by_key(|s| s.path.components().count()).map(|s| s.path.clone())
}
pub fn plan(roots: Roots, loose: Vec<PathBuf>, seen: &[Seen]) -> Plan {
    let ix = Index::new(seen);
    let mut p = Plan { have: seen.iter().map(|s| s.path.clone()).collect(), roots, ..Default::default() };
    for f in loose {
        let n = name(&f);
        let root = p.roots.of(&n).to_path_buf();
        let docs = root == p.roots.docs;
        let near = ix.near(&n, &root);
        let w = words(stem(&n));
        let theme = || if !docs || kind(&n) != Some("documents") { None } else { THEMES.iter().find(|t| w.iter().any(|w| has(t.2, w))).map(|t| home(seen, &root, t.1).unwrap_or_else(|| root.join(t.0))) };
        let year = || if docs { None } else { shot_year(&n).map(|y| root.join("Par année").join(y.to_string())) };
        let to = near.filter(|x| x.1 >= 2.).map(|x| seen[x.0].path.clone()).or_else(theme).or_else(year).or_else(|| near.filter(|x| x.1 >= 1.2).map(|x| seen[x.0].path.clone()));
        let to = to.filter(|d| f.parent() != Some(d)).map(|d| p.dir(d));
        p.items.push(Item { path: f, to });
    }
    p
}
impl Plan {
    /// Place de ce dossier dans le plan ; il y entre au besoin.
    pub fn dir(&mut self, d: PathBuf) -> usize {
        let low = |p: &Path| p.to_string_lossy().to_lowercase();
        if let Some(i) = self.dirs.iter().position(|x| low(&x.path) == low(&d)) { return i; }
        let new = !self.have.iter().any(|h| low(h) == low(&d));
        self.dirs.push(Dir { path: d, new, on: true });
        self.dirs.len() - 1
    }
    pub fn of(&self, d: Option<usize>) -> Vec<usize> { (0..self.items.len()).filter(|i| self.items[*i].to == d).collect() }
    /// Dossiers qui reçoivent au moins un fichier, les plus remplis d'abord.
    pub fn used(&self) -> Vec<(usize, usize)> { let mut l: Vec<_> = (0..self.dirs.len()).map(|d| (d, self.of(Some(d)).len())).filter(|x| x.1 > 0).collect(); l.sort_by(|a, b| b.1.cmp(&a.1).then(self.dirs[a.0].path.cmp(&self.dirs[b.0].path))); l }
    /// Renomme un dossier à créer. Un nom déjà pris : les deux n'en font plus qu'un.
    pub fn rename(&mut self, d: usize, n: &str) {
        let n: String = n.chars().filter(|c| !"<>:\"/\\|?*".contains(*c) && !c.is_control()).take(80).collect();
        let n = n.trim().trim_end_matches('.').trim_end();
        if n.is_empty() || !self.dirs.get(d).is_some_and(|x| x.new) { return; }
        let to = self.dirs[d].path.with_file_name(n);
        let low = to.to_string_lossy().to_lowercase();
        if low == self.dirs[d].path.to_string_lossy().to_lowercase() { self.dirs[d].path = to; return; }
        let i = self.dir(to);
        for x in &mut self.items { if x.to == Some(d) { x.to = Some(i); } }
    }
    pub fn put(&mut self, item: usize, d: Option<PathBuf>) { let d = d.map(|d| self.dir(d)); if let Some(x) = self.items.get_mut(item) { x.to = d; } }
    /// Nouveau dossier pour ce fichier, à nommer.
    pub fn fresh(&mut self, item: usize) -> Option<usize> {
        let root = self.roots.of(&name(&self.items.get(item)?.path)).to_path_buf();
        let d = (1..).map(|i| root.join(if i == 1 { "Nouveau dossier".into() } else { format!("Nouveau dossier {i}") })).find(|d| !self.have.contains(d) && !self.dirs.iter().any(|x| x.path == *d))?;
        self.put(item, Some(d));
        self.items[item].to
    }
    pub fn moves(&self) -> Vec<(PathBuf, PathBuf)> { self.items.iter().filter_map(|i| { let d = &self.dirs[i.to?]; d.on.then(|| (i.path.clone(), d.path.clone())) }).collect() }
    /// « Documents › Études » : le dossier, sans tout le chemin.
    pub fn short(&self, d: &Path) -> String {
        let r = &self.roots;
        for (root, n) in [(&r.docs, "Documents"), (&r.images, "Images"), (&r.videos, "Vidéos"), (&r.music, "Musique")] { if let Ok(x) = d.strip_prefix(root) { return std::iter::once(n.to_string()).chain(x.components().map(|c| c.as_os_str().to_string_lossy().into())).collect::<Vec<_>>().join(" › "); } }
        d.to_string_lossy().into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn roots() -> Roots { Roots { docs: "D".into(), images: "I".into(), videos: "V".into(), music: "M".into() } }
    fn seen(p: &str, f: &[&str]) -> Seen { Seen { path: p.split('/').collect(), files: f.iter().map(|x| x.to_string()).collect() } }
    fn to(names: &[&str], s: &[Seen]) -> Vec<String> {
        let p = plan(roots(), names.iter().map(|n| Path::new("T").join(n)).collect(), s);
        p.items.iter().map(|i| i.to.map_or("-".into(), |d| p.dirs[d].path.to_string_lossy().replace('\\', "/"))).collect()
    }
    #[test]
    fn pc_vide() {
        assert_eq!(to(&["CV Léa.pdf", "Facture 12.pdf", "IMG_20250714_1.jpg", "9b72e.jpg", "Ordonnance.pdf", "notes.txt", "VID-20240102-WA3.mp4"], &[]), ["D/Stage et emploi", "D/Factures", "I/Par année/2025", "-", "D/Santé", "-", "V/Par année/2024"]);
    }
    #[test]
    fn dossiers_deja_la() {
        let s = [seen("D/03 - Études", &[]), seen("D/04 - Stage et Alternance", &[]), seen("D/04 - Stage et Alternance/CV", &["CV Ayman.pdf"]), seen("I/Dragon Ball", &["Goku Black.jpeg", "Goku icon.jpeg"]), seen("D/06 - Jeux/Pokémon", &["Pokemon HeartGold.nds"]), seen("I/Fonds d'écran", &["wallhaven-1.png", "wallhaven-2.png", "wallhaven-3.png"])];
        assert_eq!(to(&["TP2 reseau.pdf", "Convention de stage.pdf", "CV v3.pdf", "Goku rose.png", "pokemon patch.txt", "wallhaven-zp.jpg", "photo de classe.png"], &s), ["D/03 - Études", "D/04 - Stage et Alternance", "D/04 - Stage et Alternance/CV", "I/Dragon Ball", "D/06 - Jeux/Pokémon", "I/Fonds d'écran", "-"]);
    }
    #[test]
    fn changer_le_plan() {
        let mut p = plan(roots(), ["CV.pdf", "Facture.pdf", "x.jpg"].iter().map(|n| Path::new("T").join(n)).collect(), &[]);
        let (a, b) = (p.items[0].to.unwrap(), p.items[1].to.unwrap());
        p.rename(a, "Boulot: 2026?");
        assert!(p.dirs.iter().any(|d| d.path == Path::new("D").join("Boulot 2026")));
        let a = p.items[0].to.unwrap();
        p.rename(a, "factures");
        assert_eq!(p.items[0].to, Some(b));
        assert_eq!(p.moves().len(), 2);
        let n = p.fresh(2).unwrap();
        assert!(p.dirs[n].path.starts_with("I") && p.dirs[n].new);
        p.dirs[b].on = false;
        assert_eq!(p.moves().len(), 1);
        p.put(2, None);
        assert!(p.moves().is_empty());
    }
}
