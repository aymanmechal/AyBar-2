//! OBS sans rien régler dedans : son journal dit si le tampon de relecture tourne et confirme chaque clip, et le raccourci choisi
//! par la personne est dans son profil.
use serde_json::Value;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct State { /// Une première lecture a été faite.
    pub read: bool, /// OBS est lancé ; le tampon tourne ; il a déjà tourné cette fois-ci ; OBS s'est fermé normalement.
    pub on: bool, pub live: bool, pub used: bool, pub closed: bool, /// Dernier clip de cette session.
    pub last: Option<String>, /// Touches qui sauvent un clip, et sa durée en secondes.
    pub keys: Vec<u16>, pub secs: u32, pub profile: String }
impl State {
    /// Son journal est terminé, mais le programme tourne encore : il occupe le PC et ne garde plus rien.
    pub fn stuck(&self) -> bool { self.on && self.closed }
}
/// Ce que dit le journal, du plus vieux au plus récent.
pub fn journal(s: &str, o: &mut State) {
    for l in s.lines() {
        if l.contains("==== Replay Buffer Start") { (o.live, o.used) = (true, true); }
        else if l.contains("==== Replay Buffer Stop") { o.live = false; }
        else if l.contains("==== Shutting down") { (o.live, o.closed) = (false, true); }
        else if let Some((_, p)) = l.split_once("Wrote replay buffer to '") { o.last = p.rsplit_once('\'').map(|x| x.0.to_string()); }
    }
}
fn vk(k: &str) -> Option<u16> {
    let k = k.strip_prefix("OBS_KEY_")?;
    let b = k.as_bytes();
    if b.len() == 1 && b[0].is_ascii_alphanumeric() { return Some(b[0] as u16); }
    if let Some(n) = k.strip_prefix('F').and_then(|n| n.parse::<u16>().ok()).filter(|n| (1..=24).contains(n)) { return Some(0x6f + n); }
    if let Some(n) = k.strip_prefix("NUM").and_then(|n| n.parse::<u16>().ok()).filter(|n| *n < 10) { return Some(0x60 + n); }
    Some(match k {
        "APOSTROPHE" => 0xde, "ASCIITILDE" => 0xc0, "SEMICOLON" => 0xba, "EQUAL" => 0xbb, "COMMA" => 0xbc, "MINUS" => 0xbd, "PERIOD" => 0xbe, "SLASH" => 0xbf, "BRACKETLEFT" => 0xdb, "BACKSLASH" => 0xdc, "BRACKETRIGHT" => 0xdd,
        "SPACE" => 0x20, "TAB" => 9, "RETURN" => 13, "BACKSPACE" => 8, "INSERT" => 0x2d, "DELETE" => 0x2e, "HOME" => 0x24, "END" => 0x23, "PAGEUP" => 0x21, "PAGEDOWN" => 0x22, "UP" => 0x26, "DOWN" => 0x28, "LEFT" => 0x25, "RIGHT" => 0x27, "PRINT" => 0x2c, "PAUSE" => 0x13, "SCROLLLOCK" => 0x91,
        "NUMASTERISK" => 0x6a, "NUMPLUS" => 0x6b, "NUMMINUS" => 0x6d, "NUMPERIOD" => 0x6e, "NUMSLASH" => 0x6f, _ => return None,
    })
}
/// Profil d'OBS : raccourci de « Sauver la relecture », et durée gardée. Faux : ce profil ne garde rien.
pub fn profile(ini: &str, o: &mut State) -> bool {
    let get = |k: &str| ini.lines().find_map(|l| l.trim().strip_prefix(k)?.strip_prefix('='));
    o.secs = get("RecRBTime").and_then(|v| v.trim().parse().ok()).unwrap_or(20);
    o.keys = get("ReplayBuffer").and_then(|v| serde_json::from_str::<Value>(v).ok()).and_then(|v| {
        let v = &v["ReplayBuffer.Save"];
        let b = v.as_array().or(v["bindings"].as_array())?.first()?.clone();
        let mut l: Vec<u16> = [("control", 0x11), ("alt", 0x12), ("shift", 0x10), ("command", 0x5b)].iter().filter(|m| b[m.0] == true).map(|m| m.1).collect();
        l.push(vk(b["key"].as_str()?)?);
        Some(l)
    }).unwrap_or_default();
    get("RecRB") == Some("true") || !o.keys.is_empty()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clips() {
        let mut o = State::default();
        assert!(profile("[General]\nName=Clips\n[SimpleOutput]\nRecRB=true\nRecRBTime=60\n[Hotkeys]\nReplayBuffer={\"ReplayBuffer.Save\": [{\"alt\": true, \"key\": \"OBS_KEY_APOSTROPHE\"}]}", &mut o));
        assert_eq!((o.keys.as_slice(), o.secs), (&[0x12, 0xde][..], 60));
        assert!(!profile("[SimpleOutput]\nRecRB=false\nRecRBTime=20", &mut State::default()));
        journal("1: ==== Replay Buffer Start ====\n2: [ffmpeg muxer: 'Tampon'] Wrote replay buffer to 'D:/Clips/L'essai 1.mp4'", &mut o);
        assert_eq!((o.live, o.used, o.last.as_deref()), (true, true, Some("D:/Clips/L'essai 1.mp4")));
        journal("==== Shutting down ====", &mut o);
        assert_eq!((o.live, o.closed, o.stuck()), (false, true, false));
        o.on = true;
        assert!(o.stuck());
        assert_eq!(["OBS_KEY_9", "OBS_KEY_F10", "OBS_KEY_NUM4", "OBS_KEY_TRUC"].map(vk), [Some(0x39), Some(0x79), Some(0x64), None]);
    }
}
