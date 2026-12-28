//! Nouveautés de chaque version, AyBar 1 compris : lues dans `docs/NOUVEAUTES.md`, aussi la source des notes de publication.
use std::sync::LazyLock;

pub struct Version { pub name: &'static str, pub date: &'static str, pub items: Vec<&'static str> }
pub struct News { pub two: Vec<Version>, pub one: Vec<Version> }
pub static NEWS: LazyLock<News> = LazyLock::new(|| {
    let (two, one) = include_str!("../../docs/NOUVEAUTES.md").split_once("# AyBar 1").unwrap_or_default();
    News { two: read(two), one: read(one) }
});
fn read(s: &'static str) -> Vec<Version> {
    let mut l: Vec<Version> = vec![];
    for x in s.lines() {
        if let Some((name, date)) = x.strip_prefix("## ").and_then(|h| h.split_once(" · ")) { l.push(Version { name, date, items: vec![] }); }
        else if let (Some(i), Some(v)) = (x.strip_prefix("- "), l.last_mut()) { v.items.push(i); }
    }
    l
}
#[cfg(test)]
mod tests {
    #[test]
    fn versions() {
        let n = &*super::NEWS;
        assert_eq!(n.two[0].name, env!("CARGO_PKG_VERSION"));
        assert_eq!((n.two.last().unwrap().name, n.one.last().unwrap().name), ("2.0.0-alpha.1", "1.0.14"));
        assert!(n.two.iter().chain(&n.one).all(|v| !v.items.is_empty() && !v.date.is_empty()));
    }
}
