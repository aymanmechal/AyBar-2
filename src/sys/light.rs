//! Alléger ce PC : apps du démarrage, effets de Windows, apps de fond pendant un jeu. Rien n'est supprimé ; hors du fil de l'interface.
use super::{apps, stats, wide};
use crate::core::light::*;
use std::path::PathBuf;
use std::sync::Mutex;
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::System::{Registry::*, SystemInformation::GetSystemTimeAsFileTime, Threading::*};
use windows::Win32::UI::WindowsAndMessaging::*;

const RUN: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const RUN32: &str = "Software\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\Run";
const OK: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\";
const STORE: &str = "Software\\Classes\\Local Settings\\Software\\Microsoft\\Windows\\CurrentVersion\\AppModel\\SystemAppData";
const PERSO: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize";

fn open<T>(root: HKEY, key: &str, f: impl FnOnce(HKEY) -> T) -> Option<T> {
    let (key, mut k) = (wide(key), HKEY::default());
    unsafe { RegOpenKeyExW(root, PCWSTR(key.as_ptr()), None, KEY_READ, &mut k).ok().ok()?; let o = f(k); let _ = RegCloseKey(k); Some(o) }
}
fn values(root: HKEY, key: &str) -> Vec<(String, Vec<u8>)> {
    open(root, key, |k| (0..).map_while(|i| {
        let (mut n, mut nl) = ([0u16; 512], 512u32);
        let (mut b, mut bl) = (vec![0u8; 4096], 4096u32);
        unsafe { RegEnumValueW(k, i, Some(PWSTR(n.as_mut_ptr())), &mut nl, None, None, Some(b.as_mut_ptr()), Some(&mut bl)) }.is_ok().then(|| { b.truncate(bl as usize); (super::text(&n), b) })
    }).collect()).unwrap_or_default()
}
fn keys(root: HKEY, key: &str) -> Vec<String> {
    open(root, key, |k| (0..).map_while(|i| {
        let (mut n, mut nl) = ([0u16; 256], 256u32);
        unsafe { RegEnumKeyExW(k, i, Some(PWSTR(n.as_mut_ptr())), &mut nl, None, None, None, None) }.is_ok().then(|| super::text(&n))
    }).collect()).unwrap_or_default()
}
fn string(b: &[u8]) -> String { super::text(&b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect::<Vec<_>>()) }
fn number(key: &str, name: &str) -> Option<u32> {
    let (key, name, mut v, mut n) = (wide(key), wide(name), 0u32, 4u32);
    unsafe { RegGetValueW(HKEY_CURRENT_USER, PCWSTR(key.as_ptr()), PCWSTR(name.as_ptr()), RRF_RT_REG_DWORD, None, Some(&mut v as *mut _ as _), Some(&mut n)) }.is_ok().then_some(v)
}
fn write(key: &str, name: &str, kind: REG_VALUE_TYPE, b: &[u8]) { let (key, name) = (wide(key), wide(name)); unsafe { let _ = RegSetKeyValueW(HKEY_CURRENT_USER, PCWSTR(key.as_ptr()), PCWSTR(name.as_ptr()), kind.0, Some(b.as_ptr() as _), b.len() as u32); } }
/// « %LOCALAPPDATA%\\x » : chemin complet.
fn full(p: &str) -> String {
    if !p.contains('%') { return p.into(); }
    let (p, mut b) = (wide(p), [0u16; 1024]);
    unsafe { windows::Win32::System::Environment::ExpandEnvironmentStringsW(PCWSTR(p.as_ptr()), Some(&mut b)); }
    super::text(&b)
}
fn folder() -> PathBuf { PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join("Microsoft\\Windows\\Start Menu\\Programs\\Startup") }
fn on(list: &[(String, Vec<u8>)], name: &str) -> bool { allowed(list.iter().find(|x| x.0.eq_ignore_ascii_case(name)).map(|x| x.1.as_slice())) }

pub fn read() -> State {
    let win = std::env::var("WINDIR").unwrap_or_default();
    let procs = stats::all();
    let ram = |path: &str| { let (p, d) = (path.to_lowercase(), home(path)); procs.iter().filter(|x| x.1 == p || d.as_ref().is_some_and(|d| x.1.starts_with(d))).fold(0., |n, x| n + x.2) };
    let mut s = State { clear: number(PERSO, "EnableTransparency") != Some(0), moves: moves(), ..Default::default() };
    // (repère, nom, programme, allumée)
    let mut l = vec![];
    let ok = values(HKEY_CURRENT_USER, &format!("{OK}Run"));
    for (n, v) in values(HKEY_CURRENT_USER, RUN) { l.push((format!("run:{n}"), n.clone(), full(&program(&string(&v))), on(&ok, &n))); }
    let ok = values(HKEY_CURRENT_USER, &format!("{OK}StartupFolder"));
    for f in std::fs::read_dir(folder()).into_iter().flatten().flatten() {
        let n = f.file_name().to_string_lossy().to_string();
        let Some(p) = n.to_lowercase().ends_with(".lnk").then(|| apps::target(&f.path().to_string_lossy())).flatten() else { continue };
        l.push((format!("dir:{n}"), n[..n.len() - 4].into(), p, on(&ok, &n)));
    }
    for (id, name, path, on) in l {
        if name.to_lowercase().starts_with("aybar") || path.to_lowercase().rsplit('\\').next().is_some_and(|f| f.starts_with("aybar")) || !std::path::Path::new(&path).is_file() { continue; }
        let own = stats::nice(&path);
        let about = format!("{name} {own} {path}");
        if keep(&about, &path, &win) { s.kept += on as usize; continue; }
        s.items.push(Item { id, name: title(&name).unwrap_or(own), advised: advised(&about), ram: ram(&path), path, on });
    }
    // apps du Store : 2 lancée au démarrage, 0 et 1 coupée. Plusieurs tâches, une seule ligne
    let store: Vec<_> = keys(HKEY_CURRENT_USER, STORE).into_iter().filter_map(|p| {
        let l: Vec<_> = keys(HKEY_CURRENT_USER, &format!("{STORE}\\{p}")).into_iter().filter_map(|t| Some((number(&format!("{STORE}\\{p}\\{t}"), "State")?, t))).collect();
        (!l.is_empty()).then_some((p, l))
    }).collect();
    if !store.is_empty() {
        let known = apps::installed();
        for (p, l) in store {
            let at = format!("\\{}!", p.to_lowercase());
            let Some((name, path)) = known.iter().filter(|x| x.1.to_lowercase().contains(&at)).min_by_key(|x| x.0.chars().count()) else { continue };
            let on = l.iter().any(|t| t.0 >= 2);
            if keep(&format!("{name} {p}"), "", "") || l.iter().any(|t| t.0 > 2) { s.kept += on as usize; continue; }
            let tasks: Vec<_> = l.iter().filter(|t| !on || t.0 == 2).map(|t| t.1.as_str()).collect();
            let dir = format!("\\windowsapps\\{}_", p.split('_').next().unwrap_or("").to_lowercase());
            s.items.push(Item { id: format!("app:{p}\\{}", tasks.join("|")), name: name.clone(), path: path.clone(), on, advised: advised(&format!("{name} {p}")), ram: procs.iter().filter(|x| x.1.contains(&dir)).fold(0., |n, x| n + x.2) });
        }
    }
    for (key, ok) in [(RUN, "Run"), (RUN32, "Run32")] {
        let ok = values(HKEY_LOCAL_MACHINE, &format!("{OK}{ok}"));
        for (n, v) in values(HKEY_LOCAL_MACHINE, key) {
            let p = full(&program(&string(&v)));
            if !on(&ok, &n) || !std::path::Path::new(&p).is_file() { continue; }
            if keep(&format!("{n} {} {p}", stats::nice(&p)), &p, &win) { s.kept += 1; } else { s.shared += 1; }
        }
    }
    s.items.sort_by(|a, b| b.on.cmp(&a.on).then(b.advised.cmp(&a.advised)).then(b.ram.total_cmp(&a.ram)).then(a.name.cmp(&b.name)));
    s
}
/// Coupe ou rend une app du démarrage, comme le Gestionnaire des tâches. L'app elle-même n'est pas touchée.
pub fn set(id: &str, on: bool) {
    let mut b = [0u8; 12];
    b[0] = if on { 2 } else { 3 };
    if !on { let t = unsafe { GetSystemTimeAsFileTime() }; b[4..8].copy_from_slice(&t.dwLowDateTime.to_le_bytes()); b[8..].copy_from_slice(&t.dwHighDateTime.to_le_bytes()); }
    match id.split_once(':') {
        Some(("run", n)) => write(&format!("{OK}Run"), n, REG_BINARY, &b),
        Some(("dir", n)) => write(&format!("{OK}StartupFolder"), n, REG_BINARY, &b),
        Some(("app", n)) => if let Some((p, l)) = n.split_once('\\') { for t in l.split('|') { write(&format!("{STORE}\\{p}\\{t}"), "State", REG_DWORD, &(if on { 2u32 } else { 1 }).to_le_bytes()); } },
        _ => {}
    }
}

fn moves() -> bool { let mut v = BOOL(1); unsafe { let _ = SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some(&mut v as *mut _ as _), Default::default()); } v.as_bool() }
pub fn set_clear(on: bool) {
    write(PERSO, "EnableTransparency", REG_DWORD, &(on as u32).to_le_bytes());
    let s = wide("ImmersiveColorSet");
    unsafe { SendMessageTimeoutW(HWND_BROADCAST, WM_SETTINGCHANGE, WPARAM(0), LPARAM(s.as_ptr() as isize), SMTO_ABORTIFHUNG, 200, None); }
}
pub fn set_moves(on: bool) {
    let mut a = ANIMATIONINFO { cbSize: size_of::<ANIMATIONINFO>() as u32, iMinAnimate: on as i32 };
    unsafe {
        let _ = SystemParametersInfoW(SPI_SETCLIENTAREAANIMATION, 0, Some(on as usize as _), SPIF_UPDATEINIFILE | SPIF_SENDCHANGE);
        let _ = SystemParametersInfoW(SPI_SETANIMATION, a.cbSize, Some(&mut a as *mut _ as _), SPIF_UPDATEINIFILE | SPIF_SENDCHANGE);
    }
}

/// Programmes ralentis par AyBar, à rendre.
static SLOW: Mutex<Vec<u32>> = Mutex::new(vec![]);
fn throttle(pid: u32, on: bool) -> bool {
    unsafe {
        let Ok(p) = OpenProcess(PROCESS_SET_INFORMATION | PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else { return false };
        let n = size_of::<PROCESS_POWER_THROTTLING_STATE>() as u32;
        let mut s = PROCESS_POWER_THROTTLING_STATE { Version: PROCESS_POWER_THROTTLING_CURRENT_VERSION, ..Default::default() };
        let own = GetProcessInformation(p, ProcessPowerThrottling, &mut s as *mut _ as _, n).is_ok() && s.ControlMask != 0;
        // une app qui se règle elle-même garde son choix
        let ok = !(on && own) && { let m = if on { PROCESS_POWER_THROTTLING_EXECUTION_SPEED } else { 0 }; (s.ControlMask, s.StateMask) = (m, m); SetProcessInformation(p, ProcessPowerThrottling, &s as *const _ as _, n).is_ok() };
        let _ = CloseHandle(p);
        ok
    }
}
/// Mode économe de Windows pour les apps de fond connues, pendant un jeu.
pub fn slow() -> usize { let mut l = SLOW.lock().unwrap(); for x in stats::all() { if eco(&x.1) && !l.contains(&x.0) && throttle(x.0, true) { l.push(x.0); } } l.len() }
pub fn rest() { for p in SLOW.lock().unwrap().drain(..) { throttle(p, false); } }
