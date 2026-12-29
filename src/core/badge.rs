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
/// « (3) Discord | #général » : ancien titre de sa fenêtre.
pub fn from_title(s: &str) -> Option<u8> { s.strip_prefix('(')?.split_once(')')?.0.parse::<u32>().ok().map(|n| n.clamp(1, 10) as u8) }

#[cfg(test)]
mod tests {
    use super::*;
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
