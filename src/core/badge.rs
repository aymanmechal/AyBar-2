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
pub struct Sender { pub who: String, pub n: u32, pub server: bool }
fn number(s: &str) -> Option<u32> { s.split_whitespace().next()?.parse().ok().filter(|n| *n > 0) }
/// « Léa , 2 messages non lus ».
pub fn dm(s: &str) -> Option<Sender> { let (who, n) = s.rsplit_once(',')?; Some(Sender { who: Some(who.trim()).filter(|w| !w.is_empty())?.into(), n: number(n)?, server: false }) }
/// « 2 mentions, Les potes », dans un sens ou dans l'autre.
pub fn server(s: &str) -> Option<Sender> {
    let l: Vec<&str> = s.split(',').map(str::trim).collect();
    let i = l.iter().position(|x| x.to_lowercase().contains("mention") && number(x).is_some())?;
    let who = l.iter().enumerate().find(|(j, x)| *j != i && !x.is_empty() && !["non lu", "non lus", "unread"].contains(&x.to_lowercase().as_str()))?.1;
    Some(Sender { who: who.to_string(), n: number(l[i])?, server: true })
}
/// « (3) Discord | #général » : ancien titre de sa fenêtre.
pub fn from_title(s: &str) -> Option<u8> { s.strip_prefix('(')?.split_once(')')?.0.parse::<u32>().ok().map(|n| n.clamp(1, 10) as u8) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn expediteurs() {
        let s = |w: &str, n, server| Some(Sender { who: w.into(), n, server });
        assert_eq!((dm("Léa , 1 message non lu"), dm("Tom, le vrai, 12 unread messages"), dm("Messages privés"), dm(", 3 messages")), (s("Léa", 1, false), s("Tom, le vrai", 12, false), None, None));
        assert_eq!((server("2 mentions, Les potes"), server("non lu, Les potes, 1 mention"), server("non lu, Les potes"), server("mention, 3 amis")), (s("Les potes", 2, true), s("Les potes", 1, true), None, None));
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
