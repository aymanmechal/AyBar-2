//! Matériel : luminosité des écrans (DDC/CI), AirPods, langue du clavier, plan d'alimentation, carte graphique.
use super::windows::hw;
use crate::core::pods::{decode, Pods};
use std::sync::{atomic::{AtomicBool, Ordering}, mpsc::Receiver, Arc, Mutex};
use std::time::Duration;
use windows::core::*;
use windows::Win32::Devices::Display::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::{Dxgi::*, Gdi::HMONITOR};
use windows::Win32::System::{Performance::*, Power::*};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

// ---------- luminosité : environ 50 ms par écran, donc dans son propre fil ----------
pub enum Light { Read(Vec<isize>), Set(isize, f32) }
/// Écran physique : `f` reçoit sa poignée, sa valeur et ses bornes.
fn physical<T>(mon: isize, f: impl FnOnce(HANDLE, u32, u32, u32) -> T) -> Option<T> {
    unsafe {
        let m = HMONITOR(mon as _);
        let mut n = 0;
        GetNumberOfPhysicalMonitorsFromHMONITOR(m, &mut n).ok()?;
        let mut l = vec![PHYSICAL_MONITOR::default(); n as usize];
        GetPhysicalMonitorsFromHMONITOR(m, &mut l).ok()?;
        let (mut a, mut v, mut z) = (0, 0, 0);
        let h = l.first().map(|p| p.hPhysicalMonitor);
        // la liaison avec l'écran rate souvent un essai
        let ok = |h: &HANDLE| (0..4).any(|i| { if i > 0 { std::thread::sleep(std::time::Duration::from_millis(60)); } GetMonitorBrightness(*h, &mut a, &mut v, &mut z) != 0 && z > a });
        let o = h.filter(ok).map(|h| f(h, v, a, z));
        let _ = DestroyPhysicalMonitors(&l);
        o
    }
}
pub fn lights(rx: Receiver<Light>, out: impl Fn(Vec<(isize, f32)>)) {
    while let Ok(a) = rx.recv() {
        let mut q = vec![a];
        q.extend(rx.try_iter());
        for i in 0..q.len() {
            match &q[i] {
                Light::Read(l) => out(l.iter().filter_map(|m| physical(*m, |_, v, a, z| (*m, (v - a) as f32 / (z - a) as f32))).collect()),
                // pendant un glisser, seule la dernière valeur part
                Light::Set(m, v) => if !q[i + 1..].iter().any(|x| matches!(x, Light::Set(n, _) if n == m)) { physical(*m, |h, _, a, z| unsafe { SetMonitorBrightness(h, a + ((z - a) as f32 * v.clamp(0., 1.)).round() as u32) }); }
            }
        }
    }
}

// ---------- AirPods : leurs annonces radio ----------
/// Écoute jusqu'à la fin de `wait`. `f` reçoit la force du signal et ce qui est annoncé.
fn listen(f: impl Fn(i16, Pods) + Send + Sync + 'static, wait: impl FnOnce()) -> Result<()> {
    use windows::Devices::Bluetooth::Advertisement::*;
    let w = BluetoothLEAdvertisementWatcher::new()?;
    w.SetScanningMode(BluetoothLEScanningMode::Active)?;
    w.Received(&windows::Foundation::TypedEventHandler::new(move |_, e: Ref<BluetoothLEAdvertisementReceivedEventArgs>| {
        let e = e.ok()?;
        let rssi = e.RawSignalStrengthInDBm()?;
        for d in e.Advertisement()?.ManufacturerData()? {
            if d.CompanyId()? != 0x4c { continue; }
            let r = windows::Storage::Streams::DataReader::FromBuffer(&d.Data()?)?;
            let mut v = vec![0u8; r.UnconsumedBufferLength()? as usize];
            r.ReadBytes(&mut v)?;
            if let Some(p) = decode(&v) { f(rssi, p); }
        }
        Ok(())
    }))?;
    w.Start()?;
    wait();
    w.Stop()
}
/// Batterie : quelques secondes d'écoute, à la demande.
pub fn pods(out: impl FnOnce(Option<Pods>) + Send + 'static) {
    static ON: AtomicBool = AtomicBool::new(false);
    if ON.swap(true, Ordering::SeqCst) { return; }
    let _ = std::thread::Builder::new().stack_size(256 << 10).spawn(move || {
        let best: Arc<Mutex<Option<(i16, Pods)>>> = Default::default();
        let b = best.clone();
        // plusieurs paires autour : la plus proche ; le boîtier n'est annoncé que par moments
        let _ = listen(move |rssi, p| if let Ok(mut b) = b.lock() { if b.as_ref().is_none_or(|x| rssi >= x.0 || (x.1.name == p.name && x.1.level[2].is_none() && p.level[2].is_some() && rssi > x.0 - 8)) { *b = Some((rssi, p)); } }, || std::thread::sleep(Duration::from_secs(4)));
        let p = best.lock().ok().and_then(|mut b| b.take()).filter(|p| p.0 > -75).map(|p| p.1);
        ON.store(false, Ordering::SeqCst);
        out(p);
    });
}
/// Écouteurs à l'oreille, tant que `keep` reste vrai. Seulement les tiens : ceux qui sont tout près.
pub fn ears(keep: Arc<AtomicBool>, out: impl Fn([bool; 2]) + Send + Sync + 'static) {
    let _ = std::thread::Builder::new().stack_size(256 << 10).spawn(move || {
        let _ = listen(move |rssi, p| if rssi > -60 { out(p.ear) }, || while keep.load(Ordering::Relaxed) { std::thread::sleep(Duration::from_millis(500)); });
    });
}

// ---------- langue du clavier ----------
fn lang(k: HKL) -> String {
    let mut b = [0u16; 85];
    unsafe { windows::Win32::Globalization::GetLocaleInfoW(k.0 as u32 & 0xffff, windows::Win32::Globalization::LOCALE_SLOCALIZEDLANGUAGENAME, Some(&mut b)); }
    crate::core::time::cap(&super::text(&b))
}
/// Langue de la fenêtre `h`, et nombre de langues installées.
pub fn keyboard(h: isize) -> (String, usize) { unsafe { (lang(GetKeyboardLayout(GetWindowThreadProcessId(hw(h), None))), GetKeyboardLayoutList(None).max(0) as usize) } }
/// Passe la fenêtre `h` à la langue suivante. Renvoie son nom.
pub fn next_keyboard(h: isize) -> String {
    unsafe {
        let mut l = [HKL::default(); 16];
        let n = GetKeyboardLayoutList(Some(&mut l)).clamp(0, 16) as usize;
        let cur = GetKeyboardLayout(GetWindowThreadProcessId(hw(h), None));
        let i = l[..n].iter().position(|k| *k == cur).map_or(0, |i| (i + 1) % n.max(1));
        let _ = PostMessageW(Some(hw(h)), WM_INPUTLANGCHANGEREQUEST, WPARAM(0), LPARAM(l[i].0 as isize));
        lang(l[i])
    }
}

// ---------- plan d'alimentation ----------
const HIGH: GUID = GUID::from_u128(0x8c5e7fda_e8bf_4a96_9a85_a6e23a8c635c);
fn plan() -> Option<GUID> { unsafe { let mut p = std::ptr::null_mut(); PowerGetActiveScheme(None, &mut p).ok().ok()?; let g = *p; LocalFree(Some(HLOCAL(p as _))); Some(g) } }
/// Performances élevées. Renvoie le plan d'avant, à rendre ensuite.
pub fn boost() -> Option<String> { let was = plan()?; unsafe { PowerSetActiveScheme(None, Some(&HIGH)).ok().ok()?; } (plan()? == HIGH).then(|| format!("{:032x}", was.to_u128())) }
pub fn unboost(was: &str) { if let Ok(g) = u128::from_str_radix(was, 16) { unsafe { let _ = PowerSetActiveScheme(None, Some(&GUID::from_u128(g))); } } }

/// Secondes sans souris ni clavier.
pub fn idle() -> u32 { unsafe { let mut i = LASTINPUTINFO { cbSize: 8, dwTime: 0 }; let _ = GetLastInputInfo(&mut i); windows::Win32::System::SystemInformation::GetTickCount().wrapping_sub(i.dwTime) / 1000 } }

// ---------- carte graphique : lue seulement quand le panneau est ouvert ----------
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Gpu { pub name: String, pub load: f32, pub used: f64, pub total: f64 }
pub struct GpuMeter { q: PDH_HQUERY, engines: PDH_HCOUNTER, mem: PDH_HCOUNTER, name: String, luid: String, pub id: LUID, total: f64 }
impl GpuMeter {
    pub fn new() -> Option<GpuMeter> {
        unsafe {
            let f: IDXGIFactory1 = CreateDXGIFactory1().ok()?;
            // la vraie carte qui a le plus de mémoire, pas le rendu logiciel de Windows
            let d = (0..).map_while(|i| f.EnumAdapters1(i).ok()).filter_map(|a| a.GetDesc1().ok()).filter(|d| d.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 == 0).max_by_key(|d| d.DedicatedVideoMemory)?;
            let mut g = GpuMeter { q: PDH_HQUERY::default(), engines: PDH_HCOUNTER::default(), mem: PDH_HCOUNTER::default(), name: super::text(&d.Description).trim().into(), luid: format!("luid_0x{:08x}_0x{:08x}", d.AdapterLuid.HighPart, d.AdapterLuid.LowPart), id: d.AdapterLuid, total: d.DedicatedVideoMemory as f64 };
            if PdhOpenQueryW(None, 0, &mut g.q) != 0 { return None; }
            PdhAddEnglishCounterW(g.q, w!("\\GPU Engine(*)\\Utilization Percentage"), 0, &mut g.engines);
            PdhAddEnglishCounterW(g.q, w!("\\GPU Adapter Memory(*)\\Dedicated Usage"), 0, &mut g.mem);
            PdhCollectQueryData(g.q);
            Some(g)
        }
    }
    fn values(&self, c: PDH_HCOUNTER) -> Vec<(String, f64)> {
        unsafe {
            let (mut n, mut k) = (0, 0);
            PdhGetFormattedCounterArrayW(c, PDH_FMT_DOUBLE, &mut n, &mut k, None);
            if n == 0 { return vec![]; }
            let mut b = vec![0u64; n as usize / 8 + 1];
            let p = b.as_mut_ptr() as *mut PDH_FMT_COUNTERVALUE_ITEM_W;
            if PdhGetFormattedCounterArrayW(c, PDH_FMT_DOUBLE, &mut n, &mut k, Some(p)) != 0 { return vec![]; }
            (0..k as usize).map(|i| &*p.add(i)).filter(|x| x.FmtValue.CStatus <= 1).map(|x| (x.szName.to_string().unwrap_or_default().to_lowercase(), x.FmtValue.Anonymous.doubleValue)).filter(|x| x.0.contains(&self.luid)).collect()
        }
    }
    pub fn read(&self) -> Gpu {
        unsafe { PdhCollectQueryData(self.q); }
        // comme le Gestionnaire des tâches : le moteur le plus occupé
        let mut by = std::collections::HashMap::<String, f64>::new();
        for (n, v) in self.values(self.engines) { *by.entry(n.split("engtype_").nth(1).unwrap_or("").into()).or_default() += v; }
        Gpu { name: self.name.clone(), load: (by.values().cloned().fold(0., f64::max) / 100.).min(1.) as f32, used: self.values(self.mem).iter().map(|x| x.1).sum(), total: self.total }
    }
}
impl Drop for GpuMeter { fn drop(&mut self) { unsafe { PdhCloseQuery(self.q); } } }
