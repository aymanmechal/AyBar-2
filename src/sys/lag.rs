//! Mesures de « Pourquoi ça rame ? » : environ trois secondes, hors du fil de l'interface.
use super::{devices::GpuMeter, net, stats};
use crate::core::lag::{Heavy, Sample};
use std::time::Duration;
use windows::core::*;
use windows::Wdk::Graphics::Direct3D::*;
use windows::Win32::{Foundation::LUID, System::Performance::*};

/// Compteurs de Windows : temps libre du disque, vitesse du processeur.
struct Counters { q: PDH_HQUERY, idle: PDH_HCOUNTER, speed: PDH_HCOUNTER }
impl Counters {
    fn new() -> Counters {
        let mut c = Counters { q: Default::default(), idle: Default::default(), speed: Default::default() };
        unsafe {
            PdhOpenQueryW(None, 0, &mut c.q);
            PdhAddEnglishCounterW(c.q, w!("\\PhysicalDisk(_Total)\\% Idle Time"), 0, &mut c.idle);
            PdhAddEnglishCounterW(c.q, w!("\\Processor Information(_Total)\\% Processor Performance"), 0, &mut c.speed);
            PdhCollectQueryData(c.q);
        }
        c
    }
    fn get(&self, c: PDH_HCOUNTER) -> Option<f32> { unsafe { let mut v = PDH_FMT_COUNTERVALUE::default(); (PdhGetFormattedCounterValue(c, PDH_FMT_DOUBLE, None, &mut v) == 0 && v.CStatus <= 1).then_some(v.Anonymous.doubleValue as f32 / 100.) } }
}
impl Drop for Counters { fn drop(&mut self) { unsafe { PdhCloseQuery(self.q); } } }
/// Température, comme le Gestionnaire des tâches.
fn heat(luid: LUID) -> Option<f32> {
    unsafe {
        let mut o = D3DKMT_OPENADAPTERFROMLUID { AdapterLuid: luid, ..Default::default() };
        if D3DKMTOpenAdapterFromLuid(&mut o).0 < 0 { return None; }
        let mut p = D3DKMT_ADAPTER_PERFDATA::default();
        let mut q = D3DKMT_QUERYADAPTERINFO { hAdapter: o.hAdapter, Type: KMTQAITYPE_ADAPTERPERFDATA, pPrivateDriverData: &mut p as *mut _ as _, PrivateDriverDataSize: size_of_val(&p) as u32 };
        let ok = D3DKMTQueryAdapterInfo(&mut q).0 >= 0;
        let _ = D3DKMTCloseAdapter(&D3DKMT_CLOSEADAPTER { hAdapter: o.hAdapter });
        (ok && p.Temperature > 0).then_some(p.Temperature as f32 / 10.)
    }
}
/// Ce que font les programmes de Windows, en français.
fn windows(exe: &str) -> Option<&'static str> {
    match exe.to_lowercase().as_str() {
        "msmpeng.exe" | "mpdefendercoreservice.exe" => Some("L'antivirus de Windows"),
        "tiworker.exe" | "trustedinstaller.exe" | "mousocoreworker.exe" | "wuauclt.exe" | "wuaucltcore.exe" => Some("Une mise à jour de Windows"),
        "searchindexer.exe" | "searchprotocolhost.exe" => Some("La recherche de Windows"),
        "compattelrunner.exe" => Some("La télémétrie de Windows"),
        _ => None,
    }
}
/// `game` : chemin du jeu en cours, s'il y en a un.
pub fn sample(at: i64, game: &str, wifi: bool) -> Sample {
    let (mut m, c, g) = (stats::Meter::default(), Counters::new(), GpuMeter::new());
    m.cpu();
    m.every();
    let (far, near) = (net::FAR, net::router());
    let (mut a, mut b) = (vec![], vec![]);
    const N: usize = 12;
    for i in 0..N {
        // un réseau qui bloque ces paquets : inutile d'attendre
        if i == 4 && a.iter().chain(&b).all(Option::is_none) { break; }
        a.push(net::rtt(far, 700));
        if let Some(r) = near { b.push(net::rtt(r, 300)); }
        std::thread::sleep(Duration::from_millis(180));
    }
    unsafe { PdhCollectQueryData(c.q); }
    let mean = |l: &[f32]| (!l.is_empty()).then(|| l.iter().sum::<f32>() / l.len() as f32);
    let (got, box_): (Vec<f32>, Vec<f32>) = (a.iter().flatten().copied().collect(), b.iter().flatten().copied().collect());
    let jitter = mean(&got.windows(2).map(|w| (w[0] - w[1]).abs()).collect::<Vec<_>>()).unwrap_or(0.);
    let gpu = g.as_ref().map(|g| g.read());
    let win = std::env::var("WINDIR").unwrap_or_default().to_lowercase();
    let mut apps: Vec<Heavy> = m.every().into_iter().filter(|p| p.cpu > 0.05 || p.ram > 3e8).filter_map(|p| {
        let exe = p.path.rsplit('\\').next().unwrap_or("");
        let known = windows(if exe.is_empty() { &p.name } else { exe });
        let sys = known.is_some() || p.path.is_empty() || p.path.to_lowercase().starts_with(&win);
        // un service sans nom clair n'aide personne
        let name = match known { Some(n) => n.into(), None if sys => return None, None => stats::nice(&p.path) };
        Some(Heavy { name, pid: p.pid, cpu: p.cpu, ram: p.ram, sys, game: !game.is_empty() && p.path.eq_ignore_ascii_case(game) })
    }).collect();
    apps.sort_by(|a, b| b.cpu.total_cmp(&a.cpu));
    let (used, total) = stats::ram();
    Sample {
        screen: None,
        at, cpu: m.cpu(), ram: (used / total.max(1.)) as f32, disk: c.get(c.idle).map(|v| 1. - v), speed: c.get(c.speed),
        vram: gpu.as_ref().filter(|g| g.total > 5e8).map(|g| (g.used / g.total) as f32), gpu: gpu.map(|g| g.load), heat: g.and_then(|g| heat(g.id)),
        unplugged: stats::battery().is_some_and(|b| !b.1), wifi, ping: mean(&got), near: mean(&box_), jitter,
        // sans Internet, tout est perdu : c'est une autre panne, dite dans Réseau
        lost: if got.is_empty() { 0. } else { 1. - got.len() as f32 / N as f32 }, apps,
    }
}
