//! Batterie des manettes et des appareils Bluetooth, quand ils la donnent à Windows.
use windows::core::*;
use windows::Win32::Devices::{DeviceAndDriverInstallation::*, Properties::*};
use windows::Win32::Foundation::DEVPROPKEY;
use windows::Win32::System::LibraryLoader::*;

/// `id` : conteneur de l'appareil, comme dans `bt`. `level` en % ; une manette Xbox ne donne que quatre paliers.
#[derive(Clone, Debug, PartialEq)]
pub struct Cell { pub id: String, pub name: String, pub level: u8, pub pad: bool, pub steps: bool }
impl Cell {
    pub fn low(&self) -> bool { self.level <= if self.steps { 33 } else { 15 } }
    pub fn said(&self) -> String { if self.steps { ["presque vide", "faible", "moyenne", "pleine"][(self.level / 33).min(3) as usize].into() } else { format!("{} %", self.level) } }
}
const fn k(g: u128, pid: u32) -> DEVPROPKEY { DEVPROPKEY { fmtid: GUID::from_u128(g), pid } }
const LEVEL: DEVPROPKEY = k(0x104ea319_6ee2_4701_bd47_8ddbf425bbe5, 2);
const LINKED: DEVPROPKEY = k(0x83da6326_97a6_4088_9453_a1923f573b29, 15);
const HOME: DEVPROPKEY = k(0x8c7ed206_3f8a_4827_b3ab_ae9e1faefc6c, 2);
const NAME: DEVPROPKEY = k(0xb725f130_47ef_101a_a5f1_02608c9eebac, 10);

fn get(n: u32, key: &DEVPROPKEY) -> Option<Vec<u8>> {
    unsafe {
        let (mut t, mut b, mut l) = (DEVPROPTYPE::default(), vec![0u8; 512], 512u32);
        (CM_Get_DevNode_PropertyW(n, key, &mut t, Some(b.as_mut_ptr()), &mut l, 0) == CR_SUCCESS).then(|| { b.truncate(l as usize); b })
    }
}
fn bluetooth() -> Vec<Cell> {
    let mut o: Vec<Cell> = vec![];
    for kind in [w!("BTHENUM"), w!("BTHLE"), w!("BTHLEDevice")] {
        unsafe {
            let f = CM_GETIDLIST_FILTER_ENUMERATOR | CM_GETIDLIST_FILTER_PRESENT;
            let mut n = 0;
            if CM_Get_Device_ID_List_SizeW(&mut n, kind, f) != CR_SUCCESS || n < 2 { continue; }
            let mut b = vec![0u16; n as usize];
            if CM_Get_Device_ID_ListW(kind, &mut b, f) != CR_SUCCESS { continue; }
            for id in b.split(|c| *c == 0).filter(|s| !s.is_empty()) {
                let id: Vec<u16> = id.iter().copied().chain([0]).collect();
                let mut d = 0;
                if CM_Locate_DevNodeW(&mut d, PCWSTR(id.as_ptr()), CM_LOCATE_DEVNODE_NORMAL) != CR_SUCCESS { continue; }
                let Some(level) = get(d, &LEVEL).and_then(|b| b.first().copied()).filter(|l| (1..=100).contains(l)) else { continue };
                // éteint, il garde la dernière valeur connue
                if get(d, &LINKED).is_some_and(|b| b.first() == Some(&0)) { continue; }
                let home = get(d, &HOME).filter(|b| b.len() == 16).map_or(String::new(), |b| format!("{{{:?}}}", GUID { data1: u32::from_le_bytes([b[0], b[1], b[2], b[3]]), data2: u16::from_le_bytes([b[4], b[5]]), data3: u16::from_le_bytes([b[6], b[7]]), data4: [b[8], b[9], b[10], b[11], b[12], b[13], b[14], b[15]] }));
                if o.iter().any(|c| !home.is_empty() && c.id == home) { continue; }
                let name = get(d, &NAME).map(|b| super::text(&b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect::<Vec<_>>())).unwrap_or_default().trim_end_matches(" Hands-Free AG").to_string();
                let low = name.to_lowercase();
                let pad = ["controller", "manette", "dualsense", "dualshock", "gamepad", "joy-con"].iter().any(|w| low.contains(w));
                o.push(Cell { id: home, name, level, pad, steps: false });
            }
        }
    }
    o
}
/// Manettes Xbox sans fil. La bibliothèque est cherchée au moment voulu : certaines éditions de Windows ne l'ont pas.
fn xbox() -> Vec<Cell> {
    type Get = unsafe extern "system" fn(u32, u8, *mut [u8; 2]) -> u32;
    unsafe {
        let Some(f) = LoadLibraryW(w!("xinput1_4.dll")).ok().and_then(|m| GetProcAddress(m, s!("XInputGetBatteryInformation"))) else { return vec![] };
        let f: Get = std::mem::transmute(f);
        // 2 et 3 : piles ou batterie ; le reste est branché ou absent
        (0..4).filter_map(|i| { let mut b = [0u8; 2]; (f(i, 0, &mut b) == 0 && matches!(b[0], 2 | 3)).then(|| Cell { id: format!("xbox{i}"), name: if i == 0 { "Manette Xbox".into() } else { format!("Manette Xbox {}", i + 1) }, level: b[1].min(3) * 33, pad: true, steps: true }) }).collect()
    }
}
pub fn list() -> Vec<Cell> {
    let mut l = bluetooth();
    // la même manette, reliée en Bluetooth, donne déjà son pourcentage
    if !l.iter().any(|c| c.pad) { l.extend(xbox()); }
    l
}
