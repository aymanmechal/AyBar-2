//! Calculs tapés dans la recherche : opérations, pourcentages, puissances, fonctions, unités. `None` : ce n'est pas un calcul.
const UNITS: &[(&str, u8, f64)] = &[
    ("mm", 0, 0.001), ("cm", 0, 0.01), ("m", 0, 1.), ("km", 0, 1000.), ("po", 0, 0.0254), ("pouce", 0, 0.0254), ("pouces", 0, 0.0254), ("pied", 0, 0.3048), ("pieds", 0, 0.3048), ("ft", 0, 0.3048), ("mi", 0, 1609.344), ("miles", 0, 1609.344),
    ("mg", 1, 0.001), ("g", 1, 1.), ("kg", 1, 1000.), ("t", 1, 1e6), ("lb", 1, 453.59237), ("oz", 1, 28.349523),
    ("ml", 2, 0.001), ("cl", 2, 0.01), ("l", 2, 1.), ("m3", 2, 1000.),
    ("s", 3, 1.), ("min", 3, 60.), ("h", 3, 3600.), ("j", 3, 86400.), ("jours", 3, 86400.),
    ("ko", 4, 1e3), ("mo", 4, 1e6), ("go", 4, 1e9), ("to", 4, 1e12), ("kio", 4, 1024.), ("mio", 4, 1048576.), ("gio", 4, 1073741824.),
    ("km/h", 5, 1. / 3.6), ("m/s", 5, 1.), ("mph", 5, 0.44704),
];
struct P<'a> { s: &'a [char], i: usize, ops: usize }
impl P<'_> {
    fn ws(&mut self) { while self.s.get(self.i).is_some_and(|c| c.is_whitespace()) { self.i += 1; } }
    fn eat(&mut self, c: char) -> bool { self.ws(); if self.s.get(self.i) == Some(&c) { self.i += 1; true } else { false } }
    /// Valeur, et vrai si elle est écrite en pourcentage.
    fn sum(&mut self) -> Option<f64> {
        let (mut a, p) = self.mul()?;
        if p { a /= 100.; }
        loop {
            let neg = if self.eat('+') { 1. } else if self.eat('-') { -1. } else { return Some(a) };
            self.ops += 1;
            let (b, p) = self.mul()?;
            a += neg * if p { a * b / 100. } else { b }; // 80 + 20 % = 96
        }
    }
    fn mul(&mut self) -> Option<(f64, bool)> {
        let (mut a, mut p) = self.pow()?;
        loop {
            let div = if self.eat('*') { false } else if self.eat('/') { true } else { return Some((a, p)) };
            self.ops += 1;
            let (b, q) = self.pow()?;
            if p { a /= 100.; p = false; }
            let b = if q { b / 100. } else { b };
            a = if div { if b == 0. { return None; } a / b } else { a * b };
        }
    }
    fn pow(&mut self) -> Option<(f64, bool)> {
        if self.eat('-') { return self.pow().map(|(v, p)| (-v, p)); }
        let a = self.atom()?;
        if self.eat('^') { self.ops += 1; let (b, _) = self.pow()?; return Some((a.powf(b), false)); }
        if self.eat('%') { self.ops += 1; return Some((a, true)); }
        Some((a, false))
    }
    fn atom(&mut self) -> Option<f64> {
        if self.eat('(') { let v = self.sum()?; self.eat(')'); return Some(v); }
        self.ws();
        let st = self.i;
        if self.s.get(st)?.is_alphabetic() {
            while self.s.get(self.i).is_some_and(|c| c.is_alphabetic()) { self.i += 1; }
            let n: String = self.s[st..self.i].iter().collect();
            self.ops += 1;
            if n == "pi" { return Some(std::f64::consts::PI); }
            if !self.eat('(') { return None; }
            let v = self.sum()?;
            self.eat(')');
            return Some(match n.as_str() { "racine" | "sqrt" => v.sqrt(), "sin" => v.to_radians().sin(), "cos" => v.to_radians().cos(), "tan" => v.to_radians().tan(), "ln" => v.ln(), "log" => v.log10(), "abs" => v.abs(), _ => return None });
        }
        let mut t = String::new();
        while let Some(&c) = self.s.get(self.i) {
            if c.is_ascii_digit() { t.push(c) } else if c == ',' || c == '.' { t.push('.') }
            else if (c == ' ' || c == '\u{202f}' || c == '\u{a0}') && self.s[self.i + 1..].iter().take_while(|x| x.is_ascii_digit()).count() == 3 && !t.is_empty() {}
            else { break }
            self.i += 1;
        }
        t.parse().ok()
    }
}
pub fn eval(src: &str) -> Option<f64> {
    let s: Vec<char> = src.to_lowercase().replace(['×', '·'], "*").replace(['÷', ':'], "/").replace('−', "-").replace("**", "^").chars().collect();
    let mut p = P { s: &s, i: 0, ops: 0 };
    let v = p.sum()?;
    p.ws();
    (p.i == s.len() && p.ops > 0 && v.is_finite()).then_some(v)
}
pub fn fmt(v: f64) -> String {
    if v != 0. && (v.abs() >= 1e15 || v.abs() < 1e-6) { return format!("{v:.6e}").replace('.', ","); }
    let s = format!("{:.6}", v);
    let s = s.trim_end_matches('0').trim_end_matches('.');
    let (i, d) = s.split_once('.').unwrap_or((s, ""));
    let neg = i.starts_with('-');
    let i = i.trim_start_matches('-');
    let mut o = String::new();
    for (k, c) in i.chars().enumerate() { if k > 0 && (i.len() - k) % 3 == 0 { o.push('\u{202f}'); } o.push(c); }
    format!("{}{}{}{}", if neg && (i != "0" || !d.is_empty()) { "-" } else { "" }, o, if d.is_empty() { "" } else { "," }, d)
}
/// Résultat prêt à afficher : « 12*3 », « 15% de 80 », « 5 km en m », « 20 °c en °f ».
pub fn answer(src: &str) -> Option<String> {
    let s = src.trim().trim_end_matches('=').trim().to_lowercase();
    if let Some((a, b)) = s.split_once("% de ") { return Some(fmt(eval(&format!("({a})/100*({b})"))?)); }
    for sep in [" en ", " vers ", " to "] {
        let Some((a, to)) = s.split_once(sep) else { continue };
        let cut = a.find(|c: char| c.is_alphabetic() || c == '°')?;
        let n = eval(&format!("({})+0", a[..cut].trim()))?;
        let (from, to) = (a[cut..].trim(), to.trim());
        let deg = |x: &str| x.trim_start_matches('°').to_string();
        match (deg(from).as_str(), deg(to).as_str()) { ("c", "f") => return Some(format!("{} °F", fmt(n * 1.8 + 32.))), ("f", "c") => return Some(format!("{} °C", fmt(((n - 32.) / 1.8 * 100.).round() / 100.))), _ => {} }
        let find = |u: &str| UNITS.iter().find(|x| x.0 == u);
        let (f, t) = (find(from)?, find(to)?);
        return (f.1 == t.1).then(|| format!("{} {}", fmt(n * f.2 / t.2), to));
    }
    eval(&s).map(fmt)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn calculs() {
        let a = |s: &str| answer(s).unwrap_or_default().replace('\u{202f}', " ");
        assert_eq!(a("2+3*4"), "14");
        assert_eq!(a("(2+3)*4 ="), "20");
        assert_eq!(a("80 + 20%"), "96");
        assert_eq!(a("15% de 80"), "12");
        assert_eq!(a("1 250,5 * 2"), "2 501");
        assert_eq!(a("2^10"), "1 024");
        assert_eq!(a("racine(16)"), "4");
        assert_eq!(a("5 km en m"), "5 000 m");
        assert_eq!(a("20 °c en °f"), "68 °F");
        assert_eq!(a("0,1+0,2"), "0,3");
        assert_eq!(a("-3+3"), "0");
        for no in ["", "42", "chrome", "1/0", "2+", "7 zip", "a+b", "e-mail", "2 kg en m"] { assert_eq!(a(no), "", "{no}"); }
    }
}
