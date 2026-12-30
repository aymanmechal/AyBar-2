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
    // un paquet perdu ne prouve rien
    let ping = |to| (0..3).any(|_| rtt(to, 1200).is_some());
    if ping(FAR) { return Fault::Names; }
    if router().is_some_and(ping) { Fault::Line } else { Fault::Router }
}
pub const FAR: u32 = u32::from_ne_bytes([1, 1, 1, 1]);
/// Adresse de la box.
pub fn router() -> Option<u32> { let mut row = MIB_IPFORWARDROW::default(); (unsafe { GetBestRoute(FAR, None, &mut row) } == 0 && row.dwForwardNextHop != 0).then_some(row.dwForwardNextHop) }
/// Aller-retour, en ms.
pub fn rtt(to: u32, wait: u32) -> Option<f32> {
    unsafe {
        let h = IcmpCreateFile().ok()?;
        let mut b = [0u64; 32];
        let ok = IcmpSendEcho(h, to, [0u8; 8].as_ptr() as _, 8, None, b.as_mut_ptr() as _, 256, wait) > 0;
        let _ = IcmpCloseHandle(h);
        let r = &*(b.as_ptr() as *const ICMP_ECHO_REPLY);
        (ok && r.Status == 0).then_some(r.RoundTripTime as f32)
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
