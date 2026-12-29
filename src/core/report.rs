//! Rapport « Ça bug » : ce qu'il faut pour comprendre, sans rien de personnel.
/// Ligne de journal à montrer : chemins, nom et adresses mail remplacés. `None` : elle parle des fichiers de la personne.
pub fn clean(l: &str, home: &str, user: &str) -> Option<String> {
    let body = l.get(20..).unwrap_or(l);
    if ["ménage", "texte", "rangement", "grand", "sauvegarde"].iter().any(|w| body.starts_with(w)) { return None; }
    let mut s = swap(l, home, "~");
    if user.chars().count() > 2 { s = swap(&s, user, "moi"); }
    Some(s.split(' ').map(|w| if w.contains('@') && w.contains('.') { "<mail>" } else { w }).collect::<Vec<_>>().join(" "))
}
/// Remplace sans tenir compte des majuscules.
fn swap(s: &str, what: &str, by: &str) -> String {
    if what.is_empty() { return s.into(); }
    let (low, what) = (s.to_lowercase(), what.to_lowercase());
    // une lettre dont la minuscule n'a pas la même taille décalerait tout
    if low.len() != s.len() { return s.replace(&what, by); }
    let (mut o, mut at) = (String::new(), 0);
    while let Some(i) = low[at..].find(&what) { o += &s[at..at + i]; o += by; at += i + what.len(); }
    o + &s[at..]
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rien_de_perso() {
        let c = |s: &str| clean(s, "C:\\Users\\Zoé", "Zoé");
        assert_eq!(c("2026-12-30 00:04:05 erreur : c:\\users\\zoé\\x.txt").as_deref(), Some("2026-12-30 00:04:05 erreur : ~\\x.txt"));
        assert_eq!(c("2026-12-30 00:04:05 iCloud : zoe@exemple.fr refusé").as_deref(), Some("2026-12-30 00:04:05 iCloud : <mail> refusé"));
        assert_eq!(c("2026-12-30 00:04:05 ménage : 3 fichiers rangés"), None);
        assert_eq!(c("Discord de ZOÉ relié").as_deref(), Some("Discord de moi relié"));
    }
}
