//! Classement des apps pendant la frappe.
pub fn fold(s: &str) -> String {
    s.chars().flat_map(|c| c.to_lowercase()).map(|c| match c {
        'à' | 'â' | 'ä' | 'á' | 'ã' => 'a', 'é' | 'è' | 'ê' | 'ë' => 'e', 'î' | 'ï' | 'í' => 'i', 'ô' | 'ö' | 'ó' => 'o', 'ù' | 'û' | 'ü' | 'ú' => 'u', 'ç' => 'c', 'ñ' => 'n', c => c,
    }).collect()
}
/// 0 : ne correspond pas. Début du nom, puis début d'un mot, puis initiales, puis morceau.
pub fn score(name: &str, q: &str) -> u32 {
    let (n, q) = (fold(name), fold(q.trim()));
    if q.is_empty() { return 0; }
    let short = 40u32.saturating_sub(n.chars().count() as u32);
    if n == q { return 1000; }
    if n.starts_with(&q) { return 800 + short; }
    let words: Vec<&str> = n.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    if words.iter().any(|w| w.starts_with(&q)) { return 600 + short; }
    if q.len() > 1 && words.iter().filter_map(|w| w.chars().next()).collect::<String>().starts_with(&q) { return 500 + short; }
    let parts: Vec<&str> = q.split_whitespace().collect();
    if parts.len() > 1 && parts.iter().all(|p| words.iter().any(|w| w.starts_with(p))) { return 450 + short; }
    if n.contains(&q) { return 300 + short; }
    0
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ordre() {
        let best = |q: &str| { let mut l = ["Visual Studio Code", "Google Chrome", "Paramètres", "Éditeur de code", "Discord"]; l.sort_by_key(|n| std::cmp::Reverse(score(n, q))); l[0] };
        assert_eq!(best("chr"), "Google Chrome");
        assert_eq!(best("vsc"), "Visual Studio Code");
        assert_eq!(best("parametres"), "Paramètres");
        assert_eq!(best("edit"), "Éditeur de code");
        assert_eq!(best("cord"), "Discord");
        assert_eq!(score("Discord", "zz"), 0);
    }
}
