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
        Ok(Net { on: true, wifi, bars, name: p.ProfileName()?.to_string(), down, up })
    }
}
