//! Tâches d'AyBar 1. Elles sont dans le stockage local de Chromium (LevelDB), qui est seulement lu, au premier lancement.
use super::time::Day;
use std::path::Path;

const KEY: &[u8] = b"_file://\0\x01ay.todos";
fn num(b: &[u8], p: &mut usize) -> Option<usize> { let (mut n, mut s) = (0usize, 0); loop { let x = *b.get(*p)?; *p += 1; n |= ((x & 127) as usize) << s; if x < 128 { return Some(n); } s += 7; if s > 35 { return None; } } }
fn take<'a>(b: &'a [u8], p: &mut usize, n: usize) -> Option<&'a [u8]> { let o = b.get(*p..p.checked_add(n)?)?; *p += n; Some(o) }
fn unsnap(b: &[u8]) -> Option<Vec<u8>> {
    let mut p = 0;
    let len = num(b, &mut p)?;
    let mut o: Vec<u8> = Vec::with_capacity(len.min(1 << 24));
    while p < b.len() {
        let t = b[p] as usize;
        p += 1;
        let le = |p: &mut usize, n: usize| Some(take(b, p, n)?.iter().rev().fold(0usize, |a, x| a << 8 | *x as usize));
        let (n, back) = match t & 3 {
            0 => { let n = t >> 2; let n = if n < 60 { n } else { le(&mut p, n - 59)? } + 1; o.extend(take(b, &mut p, n)?); continue; }
            1 => ((t >> 2 & 7) + 4, (t >> 5) << 8 | le(&mut p, 1)?),
            2 => ((t >> 2) + 1, le(&mut p, 2)?),
            _ => ((t >> 2) + 1, le(&mut p, 4)?),
        };
        if back == 0 || back > o.len() { return None; }
        for _ in 0..n { o.push(o[o.len() - back]); }
    }
    Some(o)
}
/// Entrées d'un bloc : clé reconstruite et valeur.
fn block(f: &[u8], at: usize, n: usize) -> Option<Vec<(Vec<u8>, Vec<u8>)>> {
    let raw = f.get(at..at + n)?;
    let b = if *f.get(at + n)? == 1 { unsnap(raw)? } else { raw.to_vec() };
    let end = b.len().checked_sub(4)?;
    let marks = u32::from_le_bytes(b[end..].try_into().ok()?) as usize;
    let b = &b[..end.checked_sub(marks * 4)?];
    let (mut p, mut key, mut o) = (0, vec![], vec![]);
    while p < b.len() {
        let (same, more, len) = (num(b, &mut p)?, num(b, &mut p)?, num(b, &mut p)?);
        key.truncate(same);
        key.extend(take(b, &mut p, more)?);
        o.push((key.clone(), take(b, &mut p, len)?.to_vec()));
    }
    Some(o)
}
/// Dernière valeur dans un fichier trié, avec son numéro d'ordre.
fn table(f: &[u8]) -> Option<(u64, Vec<u8>)> {
    let foot = f.get(f.len().checked_sub(48)?..)?;
    let mut p = 0;
    num(foot, &mut p)?; num(foot, &mut p)?;
    let (at, n) = (num(foot, &mut p)?, num(foot, &mut p)?);
    let mut o = None;
    for (_, h) in block(f, at, n)? {
        let mut p = 0;
        let (at, n) = (num(&h, &mut p)?, num(&h, &mut p)?);
        for (k, v) in block(f, at, n).unwrap_or_default() {
            let Some((k, tail)) = k.split_last_chunk::<8>() else { continue };
            let s = u64::from_le_bytes(*tail);
            if k == KEY && s & 255 == 1 && o.as_ref().is_none_or(|x: &(u64, Vec<u8>)| s > x.0) { o = Some((s, v)); }
        }
    }
    o
}
/// Dernière valeur écrite dans le journal : plus récente que les fichiers triés.
fn journal(f: &[u8]) -> Option<Vec<u8>> {
    let (mut b, mut p) = (vec![], 0);
    while p + 7 <= f.len() {
        let rest = 32768 - p % 32768;
        let n = f[p + 4] as usize | (f[p + 5] as usize) << 8;
        if rest < 7 || f[p + 6] == 0 { p += rest; continue; }
        b.extend(f.get(p + 7..p + 7 + n)?);
        p += 7 + n;
    }
    let mut p = b.windows(KEY.len()).rposition(|w| w == KEY)? + KEY.len();
    let n = num(&b, &mut p)?;
    take(&b, &mut p, n).map(|v| v.to_vec())
}
/// Tâches pas encore faites : texte, jour, minute.
fn list(v: &[u8]) -> Vec<(String, Option<Day>, Option<u32>)> {
    let Some((kind, b)) = v.split_first() else { return vec![] };
    let t: String = if *kind == 1 { b.iter().map(|c| *c as char).collect() } else { String::from_utf16_lossy(&b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect::<Vec<_>>()) };
    let l: Vec<serde_json::Value> = serde_json::from_str(&t).unwrap_or_default();
    l.iter().filter(|t| t["done"] != true).filter_map(|t| {
        let n = |k: &str, c: char| -> Vec<u32> { t[k].as_str().unwrap_or("").split(c).filter_map(|x| x.parse().ok()).collect() };
        let (d, h) = (n("due", '-'), n("time", ':'));
        let due = (d.len() == 3).then(|| Day::new(d[0] as i32, d[1], d[2])).flatten();
        Some((t["text"].as_str().filter(|s| !s.trim().is_empty())?.trim().to_string(), due, (h.len() == 2 && due.is_some()).then(|| h[0] * 60 + h[1])))
    }).collect()
}
pub fn todos(dir: &Path) -> Vec<(String, Option<Day>, Option<u32>)> {
    let files: Vec<_> = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).collect();
    let of = |x: &str| { let mut l: Vec<_> = files.iter().filter(|p| p.extension().is_some_and(|e| e == x)).collect(); l.sort(); l };
    let v = of("log").iter().rev().find_map(|p| journal(&std::fs::read(p).ok()?)).or_else(|| of("ldb").iter().filter_map(|p| table(&std::fs::read(p).ok()?)).max_by_key(|x| x.0).map(|x| x.1));
    v.map(|v| list(&v)).unwrap_or_default()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lecture() {
        assert_eq!(unsnap(&[8, 0b0000_1000, b'a', b'b', b'c', 0b0000_0101, 3]).unwrap(), b"abcabcab");
        let v = "\x01[{\"text\":\"Pain \",\"done\":false,\"due\":\"2026-12-29\",\"time\":\"18:30\"},{\"text\":\"x\",\"done\":true},{\"text\":\"\u{e9}t\u{e9}\",\"done\":false,\"due\":null,\"time\":\"\"}]";
        let v: Vec<u8> = v.chars().map(|c| c as u8).collect();
        let want = vec![("Pain".to_string(), Day::new(2026, 12, 29), Some(1110)), ("été".into(), None, None)];
        assert_eq!(list(&v), want);
        let mut r = [b"\x01\x12", KEY, &[v.len() as u8 | 128, (v.len() >> 7) as u8], &v].concat();
        let n = r.len();
        r.splice(0..0, [0, 0, 0, 0, n as u8, (n >> 8) as u8, 1]);
        assert_eq!(list(&journal(&r).unwrap()), want);
    }
}
