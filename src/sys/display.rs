//! Étendre, dupliquer ou n'allumer qu'un écran, sans passer par le panneau de Windows. Hors du fil de l'interface : une à trois secondes.
use crate::core::display::{name_all, Display, Displays};
use std::sync::Mutex;
use windows::core::PCWSTR;
use windows::Win32::Devices::Display::*;
use windows::Win32::Graphics::Gdi::*;

#[derive(Clone, Debug, PartialEq)]
pub enum Do { Read, Extend, Twin, Only((i64, u32)), /// Revenir à l'affichage d'avant.
    Back, Main((i64, u32)), /// Images par seconde de cet écran.
    Hz((i64, u32), u32) }
type Setup = (Vec<DISPLAYCONFIG_PATH_INFO>, Vec<DISPLAYCONFIG_MODE_INFO>);
/// Affichage d'avant le dernier changement.
static BEFORE: Mutex<Option<Setup>> = Mutex::new(None);
/// Un seul changement à la fois.
static TURN: Mutex<()> = Mutex::new(());
const LIT: u32 = 1; // DISPLAYCONFIG_PATH_ACTIVE
const NO_MODE: u32 = u32::MAX; // DISPLAYCONFIG_PATH_MODE_IDX_INVALID

fn key(p: &DISPLAYCONFIG_PATH_INFO) -> (i64, u32) { let a = p.targetInfo.adapterId; (((a.HighPart as i64) << 32) | a.LowPart as i64, p.targetInfo.id) }
fn setup(what: QUERY_DISPLAY_CONFIG_FLAGS) -> Option<Setup> {
    // les écrans peuvent changer entre les deux appels
    for _ in 0..4 {
        let (mut p, mut m) = (0, 0);
        unsafe {
            if GetDisplayConfigBufferSizes(what, &mut p, &mut m).is_err() { return None; }
            let (mut l, mut k) = (vec![DISPLAYCONFIG_PATH_INFO::default(); p as usize], vec![DISPLAYCONFIG_MODE_INFO::default(); m as usize]);
            if QueryDisplayConfig(what, &mut p, l.as_mut_ptr(), &mut m, k.as_mut_ptr(), None).is_ok() { l.truncate(p as usize); k.truncate(m as usize); return Some((l, k)); }
        }
    }
    None
}
fn text(s: &[u16]) -> String { String::from_utf16_lossy(&s[..s.iter().position(|c| *c == 0).unwrap_or(s.len())]).trim().to_string() }
fn link(t: DISPLAYCONFIG_VIDEO_OUTPUT_TECHNOLOGY) -> &'static str {
    match t {
        DISPLAYCONFIG_OUTPUT_TECHNOLOGY_HDMI => "HDMI", DISPLAYCONFIG_OUTPUT_TECHNOLOGY_DISPLAYPORT_EXTERNAL => "DisplayPort", DISPLAYCONFIG_OUTPUT_TECHNOLOGY_DVI => "DVI", DISPLAYCONFIG_OUTPUT_TECHNOLOGY_HD15 => "VGA",
        DISPLAYCONFIG_OUTPUT_TECHNOLOGY_INTERNAL | DISPLAYCONFIG_OUTPUT_TECHNOLOGY_DISPLAYPORT_EMBEDDED | DISPLAYCONFIG_OUTPUT_TECHNOLOGY_LVDS => "Intégré", DISPLAYCONFIG_OUTPUT_TECHNOLOGY_MIRACAST => "Sans fil", _ => "",
    }
}
/// « \\\\.\\DISPLAY1 », le nom que demande le réglage des images par seconde.
fn port(p: &DISPLAYCONFIG_PATH_INFO) -> Option<Vec<u16>> {
    let mut s = DISPLAYCONFIG_SOURCE_DEVICE_NAME { header: DISPLAYCONFIG_DEVICE_INFO_HEADER { r#type: DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME, size: size_of::<DISPLAYCONFIG_SOURCE_DEVICE_NAME>() as u32, adapterId: p.sourceInfo.adapterId, id: p.sourceInfo.id }, ..Default::default() };
    (unsafe { DisplayConfigGetDeviceInfo(&mut s.header) } == 0).then(|| s.viewGdiDeviceName.to_vec())
}
fn blank() -> DEVMODEW { DEVMODEW { dmSize: size_of::<DEVMODEW>() as u16, ..Default::default() } }
/// Réglage actuel de cette sortie, et le plus d'images par seconde à la même taille.
fn rate(port: &[u16]) -> Option<(DEVMODEW, u32)> {
    let n = PCWSTR(port.as_ptr());
    let mut now = blank();
    unsafe { EnumDisplaySettingsW(n, ENUM_CURRENT_SETTINGS, &mut now) }.ok().ok()?;
    let (mut best, mut i, mut m) = (now.dmDisplayFrequency, 0, blank());
    while unsafe { EnumDisplaySettingsW(n, ENUM_DISPLAY_SETTINGS_MODE(i), &mut m) }.as_bool() {
        if (m.dmPelsWidth, m.dmPelsHeight, m.dmBitsPerPel) == (now.dmPelsWidth, now.dmPelsHeight, now.dmBitsPerPel) { best = best.max(m.dmDisplayFrequency); }
        i += 1;
    }
    Some((now, best))
}
pub fn read() -> Displays {
    let (Some((lit, modes)), Some((all, _))) = (setup(QDC_ONLY_ACTIVE_PATHS), setup(QDC_ALL_PATHS)) else { return Displays::default() };
    let mut l: Vec<Display> = vec![];
    for p in lit.iter().chain(all.iter().filter(|p| p.targetInfo.targetAvailable.as_bool())) {
        if l.iter().any(|d| d.key == key(p)) { continue; }
        let mut t = DISPLAYCONFIG_TARGET_DEVICE_NAME { header: DISPLAYCONFIG_DEVICE_INFO_HEADER { r#type: DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME, size: size_of::<DISPLAYCONFIG_TARGET_DEVICE_NAME>() as u32, adapterId: p.targetInfo.adapterId, id: p.targetInfo.id }, ..Default::default() };
        if unsafe { DisplayConfigGetDeviceInfo(&mut t.header) } != 0 { continue; }
        let mut d = Display { key: key(p), name: text(&t.monitorFriendlyDeviceName), link: link(t.outputTechnology), ..Default::default() };
        if p.flags & LIT != 0 {
            d.on = true;
            if let Some(m) = modes.get(unsafe { p.sourceInfo.Anonymous.modeInfoIdx } as usize).filter(|m| m.infoType == DISPLAYCONFIG_MODE_INFO_TYPE_SOURCE) { let s = unsafe { m.Anonymous.sourceMode }; (d.at, d.size) = ((s.position.x, s.position.y), (s.width as i32, s.height as i32)); d.main = d.at == (0, 0); }
            if let Some((now, best)) = port(p).and_then(|n| rate(&n)) { (d.hz, d.best) = (now.dmDisplayFrequency, best); }
        }
        l.push(d);
    }
    l.sort_by_key(|d| (d.link != "Intégré", d.key));
    name_all(&mut l);
    let from = |p: &DISPLAYCONFIG_PATH_INFO| (p.sourceInfo.adapterId.LowPart, p.sourceInfo.adapterId.HighPart, p.sourceInfo.id);
    Displays { twin: lit.iter().enumerate().any(|(i, p)| lit[..i].iter().any(|q| from(q) == from(p))), list: l }
}
fn set(s: Option<&Setup>, how: SET_DISPLAY_CONFIG_FLAGS) -> Result<(), i32> {
    let (p, m) = s.map_or((None, None), |s| (Some(&s.0[..]), (!s.1.is_empty()).then_some(&s.1[..])));
    match unsafe { SetDisplayConfig(p, m, how | SDC_APPLY) } { 0 => Ok(()), e => Err(e) }
}
/// Un affichage complet, gardé par Windows pour la prochaine fois.
fn put(s: &Setup) -> Result<(), i32> { set(Some(s), SDC_USE_SUPPLIED_DISPLAY_CONFIG | SDC_ALLOW_CHANGES | SDC_SAVE_TO_DATABASE) }
fn only(k: (i64, u32)) -> Result<(), i32> {
    let (all, _) = setup(QDC_ALL_PATHS).ok_or(-1)?;
    let mut p = *all.iter().filter(|p| key(p) == k).max_by_key(|p| p.flags & LIT).ok_or(-2)?;
    p.flags |= LIT;
    p.sourceInfo.Anonymous.modeInfoIdx = NO_MODE;
    p.targetInfo.Anonymous.modeInfoIdx = NO_MODE;
    let s = (vec![p], vec![]);
    // le réglage que Windows connaît déjà pour cet écran seul ; sinon il en choisit un
    set(Some(&s), SDC_TOPOLOGY_SUPPLIED).or_else(|_| put(&s))
}
fn main(k: (i64, u32)) -> Result<(), i32> {
    let (l, mut m) = setup(QDC_ONLY_ACTIVE_PATHS).ok_or(-1)?;
    let i = l.iter().find(|p| key(p) == k).map(|p| unsafe { p.sourceInfo.Anonymous.modeInfoIdx } as usize).ok_or(-2)?;
    let o = m.get(i).filter(|m| m.infoType == DISPLAYCONFIG_MODE_INFO_TYPE_SOURCE).map(|m| unsafe { m.Anonymous.sourceMode.position }).ok_or(-3)?;
    // l'écran principal est celui qui commence à 0, 0 : tout le bureau glisse
    for s in m.iter_mut().filter(|m| m.infoType == DISPLAYCONFIG_MODE_INFO_TYPE_SOURCE) { unsafe { s.Anonymous.sourceMode.position.x -= o.x; s.Anonymous.sourceMode.position.y -= o.y; } }
    put(&(l, m))
}
fn hz(k: (i64, u32), n: u32) -> Result<(), i32> {
    let (l, _) = setup(QDC_ONLY_ACTIVE_PATHS).ok_or(-1)?;
    let n_ = l.iter().find(|p| key(p) == k).and_then(port).ok_or(-2)?;
    let (mut d, _) = rate(&n_).ok_or(-3)?;
    d.dmDisplayFrequency = n;
    d.dmFields = DM_PELSWIDTH | DM_PELSHEIGHT | DM_BITSPERPEL | DM_DISPLAYFREQUENCY;
    match unsafe { ChangeDisplaySettingsExW(PCWSTR(n_.as_ptr()), Some(&d), None, CDS_UPDATEREGISTRY, None) } { DISP_CHANGE_SUCCESSFUL => Ok(()), e => Err(e.0) }
}
/// Fait, puis relit. `None` : rien n'était demandé ; sinon, si Windows a accepté.
pub fn run(a: Do) -> (Displays, Option<bool>) {
    let _one = TURN.lock();
    if a == Do::Read { return (read(), None); }
    let was = setup(QDC_ONLY_ACTIVE_PATHS);
    let r = match &a {
        Do::Read => Ok(()),
        Do::Extend => set(None, SDC_TOPOLOGY_EXTEND), Do::Twin => set(None, SDC_TOPOLOGY_CLONE),
        Do::Only(k) => only(*k), Do::Main(k) => main(*k), Do::Hz(k, n) => hz(*k, *n),
        Do::Back => BEFORE.lock().ok().and_then(|mut b| b.take()).map_or(Err(-4), |s| put(&s)),
    };
    if let Err(e) = r { super::log(&format!("écrans : refusé ({e})")); } else if a != Do::Back { if let Ok(mut b) = BEFORE.lock() { *b = was; } }
    (read(), Some(r.is_ok()))
}
