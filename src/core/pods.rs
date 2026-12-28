//! AirPods : batterie lue dans leurs annonces radio (format décrit par les projets OpenPods et CAPod). Par pas de 10 %.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Pods { pub name: &'static str, /// Gauche, droite, boîtier. Un casque n'a que la première.
    pub level: [Option<u8>; 3], pub charging: [bool; 3], pub single: bool }
const MODELS: [(u16, &str, bool); 13] = [
    (0x2002, "AirPods 1", false), (0x200f, "AirPods 2", false), (0x2013, "AirPods 3", false), (0x2019, "AirPods 4", false), (0x201b, "AirPods 4", false), (0x200e, "AirPods Pro", false), (0x2014, "AirPods Pro 2", false),
    (0x2024, "AirPods Pro 2", false), (0x2027, "AirPods Pro 3", false), (0x200a, "AirPods Max", true), (0x201f, "AirPods Max", true), (0x2003, "Powerbeats Pro", false), (0x200b, "Powerbeats Pro", false),
];
/// Données du fabricant (Apple, 0x004C), sans l'identifiant de société.
pub fn decode(b: &[u8]) -> Option<Pods> {
    if b.len() < 8 || b[0] != 7 || b[1] != 0x19 { return None; }
    let id = b[3] as u16 | (b[4] as u16) << 8;
    let (_, name, single) = *MODELS.iter().find(|m| m.0 == id)?;
    let lv = |n: u8| (n != 15).then(|| n.min(10) * 10);
    let (lo, hi, ch) = (b[6] & 15, b[6] >> 4, b[7] >> 4);
    if single { return Some(Pods { name, level: [lv(lo), None, None], charging: [ch & 1 != 0, false, false], single }); }
    // rangés « écouteur principal » puis « l'autre » : bit 5 = le gauche est le principal
    let swap = b[5] & 0x20 == 0;
    let (l, r, cl, cr) = if swap { (hi, lo, ch & 2, ch & 1) } else { (lo, hi, ch & 1, ch & 2) };
    let case = lv(b[7] & 15);
    Some(Pods { name, level: [lv(l), lv(r), case], charging: [cl != 0, cr != 0, case.is_some() && ch & 4 != 0], single })
}
impl Pods {
    /// L'écouteur le plus vide : celui qui s'arrêtera le premier.
    pub fn low(&self) -> Option<u8> { self.level[..2].iter().flatten().min().copied() }
}
#[cfg(test)]
mod tests {
    use super::decode;
    #[test]
    fn annonce() {
        // AirPods Pro 2, gauche principal à 90 %, droite à 70 %, boîtier à 50 % en charge
        let p = decode(&[7, 0x19, 1, 0x14, 0x20, 0x2b, 0x79, 0x45, 0, 0]).unwrap();
        assert_eq!((p.name, p.level, p.charging, p.low()), ("AirPods Pro 2", [Some(90), Some(70), Some(50)], [false, false, true], Some(70)));
        assert!(decode(&[7, 0x19, 1, 0x99, 0x99, 0, 0, 0]).is_none());
        assert_eq!(decode(&[7, 0x19, 1, 0x14, 0x20, 0x0b, 0xf9, 0x4f]).unwrap().level, [None, Some(90), None], "boîtier fermé");
    }
}
