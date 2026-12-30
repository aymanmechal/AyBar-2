//! Réseau : nom, signal et débit de la connexion à Internet.
use crate::app::Net;
use std::time::Instant;
use windows::core::*;
use windows::Networking::Connectivity::*;
use windows::Win32::NetworkManagement::IpHelper::*;

#[derive(Default)]
pub struct Meter { last: Option<(Instant, u64, u64)> }
impl Meter {
    pub fn read(&mut self) -> Net { self.get().unwrap_or_default() }
    fn get(&mut self) -> Result<Net> {
        let p = NetworkInformation::GetInternetConnectionProfile()?;
        let wifi = p.IsWlanConnectionProfile()?;
        let bars = if wifi { p.GetSignalBars().and_then(|b| b.Value()).unwrap_or(0) } else { 0 };
        let id = p.NetworkAdapter()?.NetworkAdapterId()?;
        let mut r = MIB_IF_ROW2::default();
        let (mut down, mut up) = (0., 0.);
        unsafe {
            if ConvertInterfaceGuidToLuid(&id, &mut r.InterfaceLuid).0 == 0 && GetIfEntry2(&mut r).0 == 0 {
                let now = Instant::now();
                if let Some((t, i, o)) = self.last { let s = now.duration_since(t).as_secs_f64().max(0.2); down = r.InOctets.saturating_sub(i) as f64 / s; up = r.OutOctets.saturating_sub(o) as f64 / s; }
                self.last = Some((now, r.InOctets, r.OutOctets));
            }
        }
        let level = p.GetNetworkConnectivityLevel()?;
        Ok(Net { on: true, web: level == NetworkConnectivityLevel::InternetAccess, gate: level == NetworkConnectivityLevel::ConstrainedInternetAccess, wifi, bars, name: p.ProfileName()?.to_string(), down, up })
    }
}

/// Où ça coince, quand Windows dit « sans Internet ». `Fine` : Windows se trompe.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Fault { Fine, Router, Line, Names }
/// La box répond-elle, et Internet derrière ? Quelques secondes : hors du fil de l'interface.
pub fn check() -> Fault {
    if super::http::get("speed.cloudflare.com", "/cdn-cgi/trace", "").is_some_and(|r| r.0 == 200) { return Fault::Fine; }
    const FAR: u32 = u32::from_ne_bytes([1, 1, 1, 1]);
    if ping(FAR) { return Fault::Names; }
    let mut row = MIB_IPFORWARDROW::default();
    let near = unsafe { GetBestRoute(FAR, None, &mut row) } == 0 && row.dwForwardNextHop != 0 && ping(row.dwForwardNextHop);
    if near { Fault::Line } else { Fault::Router }
}
fn ping(to: u32) -> bool {
    unsafe {
        let Ok(h) = IcmpCreateFile() else { return false };
        let mut b = [0u64; 32];
        // un paquet perdu ne prouve rien
        let ok = (0..3).any(|_| IcmpSendEcho(h, to, [0u8; 8].as_ptr() as _, 8, None, b.as_mut_ptr() as _, 256, 1200) > 0 && (*(b.as_ptr() as *const ICMP_ECHO_REPLY)).Status == 0);
        let _ = IcmpCloseHandle(h);
        ok
    }
}
/// Quitte le Wi-Fi et le reprend.
pub fn again(name: &str) {
    use std::os::windows::process::CommandExt;
    let run = |l: &[&str]| { let _ = std::process::Command::new("netsh").args(l).creation_flags(0x0800_0000).status(); };
    run(&["wlan", "disconnect"]);
    std::thread::sleep(std::time::Duration::from_secs(2));
    run(&["wlan", "connect", &format!("name={name}")]);
}
