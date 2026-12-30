//! Processeur, mémoire, disques, batterie et apps gourmandes.
use super::{text, wide};
use crate::app::Proc;
use std::collections::HashMap;
use std::time::Instant;
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::{Diagnostics::ToolHelp::*, Power::*, ProcessStatus::*, SystemInformation::*, Threading::*};

fn t(f: FILETIME) -> u64 { (f.dwHighDateTime as u64) << 32 | f.dwLowDateTime as u64 }
#[derive(Default)]
pub struct Meter { cpu: (u64, u64), procs: HashMap<u32, u64>, at: Option<Instant> }
impl Meter {
    /// Part du processeur utilisée depuis le dernier appel.
    pub fn cpu(&mut self) -> f32 {
        let (mut i, mut k, mut u) = Default::default();
        if unsafe { GetSystemTimes(Some(&mut i), Some(&mut k), Some(&mut u)) }.is_err() { return 0.; }
        let (idle, all) = (t(i), t(k) + t(u));
        let (di, da) = (idle - self.cpu.0, all - self.cpu.1);
        let first = self.cpu.1 == 0;
        self.cpu = (idle, all);
        if first || da == 0 { 0. } else { 1. - di as f32 / da as f32 }
    }
    /// Les plus gourmands en mémoire. Seulement quand le panneau est ouvert.
    pub fn procs(&mut self) -> Vec<Proc> {
        let win = std::env::var("WINDIR").unwrap_or_default().to_lowercase();
        let mut l: Vec<Proc> = self.every().into_iter().filter(|p| !p.path.is_empty() && !p.path.to_lowercase().starts_with(&win)).collect(); // les programmes de Windows ne se ferment pas d'ici
        l.sort_by(|a, b| b.ram.total_cmp(&a.ram));
        l.truncate(6);
        for p in &mut l { p.name = nice(&p.path); }
        l
    }
    /// Tous les programmes, groupés par fichier ; processeur depuis le dernier appel.
    pub fn every(&mut self) -> Vec<Proc> {
        let mut m: HashMap<String, Proc> = HashMap::new();
        let mut seen = HashMap::new();
        let n = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1) as f32;
        let dt = self.at.map(|a| a.elapsed().as_secs_f32()).unwrap_or(0.);
        unsafe {
            let Ok(s) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return vec![] };
            let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
            let mut more = Process32FirstW(s, &mut e).is_ok();
            while more {
                if let Ok(p) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, e.th32ProcessID) {
                    let mut c = PROCESS_MEMORY_COUNTERS_EX::default();
                    let _ = GetProcessMemoryInfo(p, &mut c as *mut _ as _, size_of_val(&c) as u32);
                    let (mut a, mut b, mut k, mut u) = Default::default();
                    let _ = GetProcessTimes(p, &mut a, &mut b, &mut k, &mut u);
                    let used = t(k) + t(u);
                    let was = self.procs.get(&e.th32ProcessID).copied().unwrap_or(used);
                    seen.insert(e.th32ProcessID, used);
                    let cpu = if dt > 0. { used.saturating_sub(was) as f32 / 1e7 / dt / n } else { 0. };
                    let exe = text(&e.szExeFile);
                    let x = m.entry(exe.clone()).or_insert_with(|| Proc { name: exe, pid: e.th32ProcessID, path: super::windows::exe_of(e.th32ProcessID), ..Default::default() });
                    x.ram += c.PrivateUsage as f64;
                    x.cpu += cpu;
                    let _ = CloseHandle(p);
                }
                more = Process32NextW(s, &mut e).is_ok();
            }
            let _ = CloseHandle(s);
        }
        self.procs = seen;
        self.at = Some(Instant::now());
        m.into_values().collect()
    }
}
/// Noms de tous les programmes lancés.
pub fn names() -> Vec<String> { running().into_iter().map(|p| p.1).collect() }
pub fn pids(names: &[&str]) -> Vec<u32> { running().into_iter().filter(|p| names.contains(&p.1.to_lowercase().as_str())).map(|p| p.0).collect() }
fn running() -> Vec<(u32, String)> {
    let mut l = vec![];
    unsafe {
        let Ok(s) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return l };
        let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut more = Process32FirstW(s, &mut e).is_ok();
        while more { l.push((e.th32ProcessID, super::text(&e.szExeFile))); more = Process32NextW(s, &mut e).is_ok(); }
        let _ = CloseHandle(s);
    }
    l
}
/// Tous les programmes : numéro, chemin en minuscules, mémoire.
pub fn all() -> Vec<(u32, String, f64)> {
    let mut l = vec![];
    unsafe {
        let Ok(s) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return l };
        let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut more = Process32FirstW(s, &mut e).is_ok();
        while more {
            if let Ok(p) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, e.th32ProcessID) {
                let mut c = PROCESS_MEMORY_COUNTERS_EX::default();
                let _ = GetProcessMemoryInfo(p, &mut c as *mut _ as _, size_of_val(&c) as u32);
                let _ = CloseHandle(p);
                l.push((e.th32ProcessID, super::windows::exe_of(e.th32ProcessID).to_lowercase(), c.PrivateUsage as f64));
            }
            more = Process32NextW(s, &mut e).is_ok();
        }
        let _ = CloseHandle(s);
    }
    l
}
/// (utilisée, totale)
pub fn ram() -> (f64, f64) {
    let mut m = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    let _ = unsafe { GlobalMemoryStatusEx(&mut m) };
    ((m.ullTotalPhys - m.ullAvailPhys) as f64, m.ullTotalPhys as f64)
}
/// Disques fixes : (lettre, libre, total).
pub fn disks() -> Vec<(String, f64, f64)> {
    let mask = unsafe { GetLogicalDrives() };
    (0..26).filter(|i| mask >> i & 1 == 1).filter_map(|i| {
        let l = format!("{}:", (b'A' + i as u8) as char);
        let p = wide(&format!("{l}\\"));
        let (mut free, mut total) = (0u64, 0u64);
        unsafe {
            if GetDriveTypeW(PCWSTR(p.as_ptr())) != 3 { return None; }
            GetDiskFreeSpaceExW(PCWSTR(p.as_ptr()), None, Some(&mut total), Some(&mut free)).ok()?;
        }
        Some((l, free as f64, total as f64))
    }).collect()
}
pub fn battery() -> Option<(u8, bool)> {
    let mut s = SYSTEM_POWER_STATUS::default();
    unsafe { GetSystemPowerStatus(&mut s).ok()?; }
    (s.BatteryFlag & 128 == 0 && s.BatteryLifePercent <= 100).then_some((s.BatteryLifePercent, s.ACLineStatus == 1))
}
/// Nom lisible d'un programme : sa description, sinon le nom du fichier.
pub fn nice(path: &str) -> String {
    thread_local!(static C: std::cell::RefCell<HashMap<String, String>> = Default::default());
    if let Some(n) = C.with_borrow(|c| c.get(path).cloned()) { return n; }
    let n = describe(path).filter(|d| !d.trim().is_empty() && d.chars().count() < 40).unwrap_or_else(|| crate::core::time::cap(path.rsplit('\\').next().unwrap_or(path).trim_end_matches(".exe")));
    C.with_borrow_mut(|c| c.insert(path.into(), n.clone()));
    n
}
fn describe(path: &str) -> Option<String> {
    unsafe {
        let p = HSTRING::from(path);
        let n = GetFileVersionInfoSizeW(&p, None);
        if n == 0 { return None; }
        let mut b = vec![0u8; n as usize];
        GetFileVersionInfoW(&p, None, n, b.as_mut_ptr() as _).ok()?;
        let (mut v, mut l) = (std::ptr::null_mut(), 0u32);
        if !VerQueryValueW(b.as_ptr() as _, w!("\\VarFileInfo\\Translation"), &mut v, &mut l).as_bool() || l < 4 { return None; }
        let (a, c) = (*(v as *const u16), *(v as *const u16).add(1));
        let q = HSTRING::from(format!("\\StringFileInfo\\{a:04x}{c:04x}\\FileDescription"));
        if !VerQueryValueW(b.as_ptr() as _, &q, &mut v, &mut l).as_bool() || l == 0 { return None; }
        Some(text(std::slice::from_raw_parts(v as *const u16, l as usize)).trim().to_string())
    }
}
