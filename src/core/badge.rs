//! Pastilles de Discord : lesquelles montrer, et comment.
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Badges {
    /// Mentions et messages privés : montrés, avec leur nombre ou un point.
    pub mentions: bool, pub number: bool, pub color: String,
    /// Messages de tes serveurs sans mention : montrés, en anneau ou en point.
    pub unread: bool, pub ring: bool, pub dot: String,
    /// En vocal.
    pub voice: bool, pub vocal: String,
    /// s | m | l
    pub size: String,
    /// Reste jusqu'à ce que Discord soit ouvert, même s'il la retire avant.
    pub keep: bool,
}
impl Default for Badges { fn default() -> Self { Badges { mentions: true, number: true, color: "#f23f43".into(), unread: false, ring: false, dot: "#f0b232".into(), voice: true, vocal: "#23a55a".into(), size: "m".into(), keep: true } } }
/// Couleurs proposées ; `auto` : celle du texte.
pub const COLORS: [(&str, &str); 8] = [("#f23f43", "Rouge"), ("#ff6b45", "Corail"), ("#f0b232", "Jaune"), ("#23a55a", "Vert"), ("#00a8fc", "Bleu"), ("#5865f2", "Indigo"), ("#eb459e", "Rose"), ("auto", "Comme le texte")];

impl Badges {
    /// `n` : 0 = sans mention, 1 à 9, 10 = « 9+ ». Rend ce qui doit être montré.
    pub fn shown(&self, n: Option<u8>) -> Option<u8> { n.filter(|n| if *n > 0 { self.mentions } else { self.unread }) }
    pub fn zoom(&self) -> f32 { match self.size.as_str() { "s" => 0.82, "l" => 1.22, _ => 1. } }
    pub fn set(&mut self, k: &str, v: String) {
        let on = v == "oui";
        match k { "mentions" => self.mentions = on, "number" => self.number = on, "color" => self.color = v, "unread" => self.unread = on, "ring" => self.ring = on, "dot" => self.dot = v, "voice" => self.voice = on, "vocal" => self.vocal = v, "size" => self.size = v, "keep" => self.keep = on, "reset" => *self = Badges::default(), _ => {} }
    }
}
pub fn label(n: u8) -> String { match n { 0 => String::new(), 10.. => "9+".into(), n => n.to_string() } }
pub fn text(n: u8) -> String { match n { 0 => "Messages dans tes serveurs, sans mention".into(), 1 => "1 mention ou message privé".into(), n => format!("{} mentions ou messages privés", label(n)) } }
/// Nombre écrit par Discord dans la description de sa pastille (« 3 notifications ») ; sans nombre, un point.
pub fn from_text(s: &str) -> u8 { s.split(|c: char| !c.is_ascii_digit()).find(|x| !x.is_empty()).map_or(0, |x| x.parse::<u32>().unwrap_or(99).clamp(1, 10) as u8) }
/// Conversation non lue, lue dans la fenêtre de Discord : personne ou serveur, et combien.
#[derive(Clone, Debug, PartialEq)]
pub struct Sender { pub who: String, pub n: u32, pub server: bool, /// Dossier de serveurs fermé : Discord ne dit pas lequel.
    pub folder: bool }
fn number(s: &str) -> Option<u32> { s.split_whitespace().next()?.parse().ok().filter(|n| *n > 0) }
/// « Léa , 2 messages non lus ». Un groupe : « Les potes, message de groupe , 2 messages non lus ».
pub fn dm(s: &str) -> Option<Sender> {
    let (who, n) = s.rsplit_once(',')?;
    let who = [", message de groupe", ", Group Message"].iter().find_map(|x| who.trim().strip_suffix(x)).unwrap_or(who);
    Some(Sender { who: Some(who.trim()).filter(|w| !w.is_empty())?.into(), n: number(n)?, server: false, folder: false })
}
/// « 2 mentions, Les potes », dans un sens ou dans l'autre. Un dossier sans nom s'appelle comme ses serveurs : « A, B, ..., dossier , 1 mention non lue, réduit ».
pub fn server(s: &str) -> Option<Sender> {
    let l: Vec<&str> = s.split(',').map(str::trim).collect();
    let i = l.iter().position(|x| x.to_lowercase().contains("mention") && number(x).is_some())?;
    let is = |x: &str, w: &[&str]| w.contains(&x.to_lowercase().as_str());
    // après « dossier » : ses mentions et son état, jamais un nom
    let end = l.iter().rposition(|x| is(x, &["dossier", "folder"])).filter(|k| *k > 0 && (*k + 1 == l.len() || *k + 1 == i));
    let folder = end.is_some();
    let end = end.unwrap_or(l.len());
    let who: Vec<&str> = l[..end].iter().enumerate().filter(|(j, x)| *j != i && !x.is_empty() && !is(x, &["non lu", "non lus", "unread"])).map(|x| if *x.1 == "..." { "…" } else { *x.1 }).collect();
    Some(Sender { who: Some(who.join(", ")).filter(|w| !w.is_empty())?, n: number(l[i])?, server: true, folder })
}
/// Photo carrée de côté `n`, telle que Discord la dessine pour un message non lu : sa pastille rouge en bas à droite. Sans elle, l'image est ancienne.
/// Rend de quoi reconnaître la photo : seize couleurs moyennes, prises hors de la pastille.
pub fn face(px: &[u8], n: usize) -> Option<Vec<u8>> {
    if n < 16 || px.len() < n * n * 4 { return None; }
    let at = |x: usize, y: usize| { let i = (y * n + x) * 4; (px[i + 2], px[i + 1], px[i]) };
    let h = n / 2;
    let red = (h..n).flat_map(|y| (h..n).map(move |x| (x, y))).filter(|p| { let (r, g, b) = at(p.0, p.1); r > 190 && g < 95 && b < 105 }).count();
    // au moins un vingtième du quart, et pas toute la photo
    if red * 20 < h * h || (0..h).filter(|i| { let (r, g, b) = at(h / 2 + i / 2, h / 2); r > 190 && g < 95 && b < 105 }).count() * 2 > h { return None; }
    let k = n / 6;
    Some((0..4).flat_map(|j| (0..4).map(move |i| (i, j))).filter(|(i, j)| i + j < 5).flat_map(|(i, j)| {
        let (x0, y0) = (k + i * k, k + j * k);
        let mut s = [0u32; 3];
        for y in y0..y0 + k { for x in x0..x0 + k { let c = at(x, y); s[0] += c.0 as u32; s[1] += c.1 as u32; s[2] += c.2 as u32; } }
        s.map(|v| (v / (k * k) as u32) as u8)
    }).collect())
}
/// Deux fois la même photo, au lissage près.
pub fn same(a: &[u8], b: &[u8]) -> bool { a.len() == b.len() && a.iter().zip(b).map(|(a, b)| a.abs_diff(*b) as u32).sum::<u32>() < 4 * a.len() as u32 }
/// « (3) Discord | #général » : ancien titre de sa fenêtre.
pub fn from_title(s: &str) -> Option<u8> { s.strip_prefix('(')?.split_once(')')?.0.parse::<u32>().ok().map(|n| n.clamp(1, 10) as u8) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn expediteurs() {
        let s = |w: &str, n, server| Some(Sender { who: w.into(), n, server, folder: false });
        assert_eq!((dm("Léa , 1 message non lu"), dm("Tom, le vrai, 12 unread messages"), dm("Messages privés"), dm(", 3 messages")), (s("Léa", 1, false), s("Tom, le vrai", 12, false), None, None));
        assert_eq!((server("2 mentions, Les potes"), server("non lu, Les potes, 1 mention"), server("non lu, Les potes"), server("mention, 3 amis")), (s("Les potes", 2, true), s("Les potes", 1, true), None, None));
        let f = |w: &str, n| Some(Sender { who: w.into(), n, server: true, folder: true });
        assert_eq!((server("1 mention, Zenkai , Les potes , ... , dossier"), server("non lu, Jeux, 3 mentions, dossier"), server("Zenkai , Les potes , dossier")), (f("Zenkai, Les potes, …", 1), f("Jeux", 3), None));
        // textes relevés dans Discord
        assert_eq!((server("Zenkai , Les potes , ... , dossier , 1\u{a0}mention non lue, réduit"), server("Jeux, folder , 3 unread mentions"), server("2\u{a0}mentions, Les potes")), (f("Zenkai, Les potes, …", 1), f("Jeux", 3), s("Les potes", 2, true)));
        assert_eq!((dm("Les potes, message de groupe , 4 messages non lus"), dm("Léa , 3 messages non lus")), (s("Les potes", 4, false), s("Léa", 3, false)));
    }
    #[test]
    fn photo_du_bon_expediteur() {
        let pic = |tint: u8, badge: bool| (0..48 * 48).flat_map(|i| { let (x, y) = (i % 48, i / 48); if badge && x > 31 && y > 31 { [60, 63, 242, 255] } else { [tint, (x * 4) as u8, (y * 4) as u8, 255] } }).collect::<Vec<u8>>();
        let (a, b) = (face(&pic(40, true), 48).unwrap(), face(&pic(160, true), 48).unwrap());
        assert!(same(&a, &a) && !same(&a, &b));
        assert!(face(&pic(40, false), 48).is_none(), "sans pastille, l'image date d'avant le message");
        assert!(face(&[60, 63, 242, 255].repeat(48 * 48), 48).is_none());
    }
    #[test]
    fn numbers() {
        assert_eq!((from_text("3 notifications"), from_text("Unread messages"), from_text("120 notifications")), (3, 0, 10));
        assert_eq!((from_title("(4) Discord | #général"), from_title("#salon | Serveur - Discord")), (Some(4), None));
        assert_eq!((label(10), text(1)), ("9+".into(), "1 mention ou message privé".into()));
    }
    #[test]
    fn choices() {
        let mut b = Badges::default();
        assert_eq!((b.shown(Some(3)), b.shown(Some(0)), b.shown(None)), (Some(3), None, None));
        b.set("unread", "oui".into());
        b.set("mentions", "non".into());
        assert_eq!((b.shown(Some(3)), b.shown(Some(0))), (None, Some(0)));
        b.set("reset", String::new());
        assert_eq!(b, Badges::default());
    }
}
