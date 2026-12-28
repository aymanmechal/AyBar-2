//! Casques et enceintes Bluetooth déjà appairés : relier et couper, comme les réglages son de Windows.
use windows::core::*;
use windows::Win32::Devices::FunctionDiscovery::{PKEY_DeviceInterface_FriendlyName, PKEY_Device_ContainerId};
use windows::Win32::Media::{Audio::*, KernelStreaming::*};
use windows::Win32::System::Com::*;

/// `id` : conteneur de l'appareil, commun à sa sortie et à son micro.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Device { pub id: String, pub name: String, pub on: bool }

/// Propriétés du pilote audio Bluetooth : 0 relie, 1 coupe.
const BTAUDIO: GUID = GUID::from_u128(0x7fa06c40_b8f6_4c7e_8556_e8c33a12e54d);

fn take(p: PWSTR) -> String { unsafe { let s = p.to_string().unwrap_or_default(); CoTaskMemFree(Some(p.0 as _)); s } }
/// Filtres du pilote Bluetooth derrière une sortie ou un micro.
fn filters(d: &IMMDevice) -> Result<Vec<String>> {
    unsafe {
        let t: IDeviceTopology = d.Activate(CLSCTX_ALL, None)?;
        Ok((0..t.GetConnectorCount()?).filter_map(|i| t.GetConnector(i).ok()?.GetDeviceIdConnectedTo().ok().map(take)).filter(|f| f.to_lowercase().starts_with("{2}.\\\\?\\bth")).collect())
    }
}
fn all() -> Result<Vec<(Device, Vec<String>)>> {
    let mut o: Vec<(Device, Vec<String>)> = vec![];
    unsafe {
        let e: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let l = e.EnumAudioEndpoints(eAll, DEVICE_STATE(DEVICE_STATEMASK_ALL))?;
        for i in 0..l.GetCount()? {
            let d = l.Item(i)?;
            let Some(f) = filters(&d).ok().filter(|f| !f.is_empty()) else { continue };
            let p = d.OpenPropertyStore(STGM_READ)?;
            let (id, name) = (p.GetValue(&PKEY_Device_ContainerId)?.to_string(), p.GetValue(&PKEY_DeviceInterface_FriendlyName)?.to_string());
            let on = d.GetState()? == DEVICE_STATE_ACTIVE;
            match o.iter_mut().find(|x| x.0.id == id) { Some(x) => { x.0.on |= on; x.1.extend(f); } None => o.push((Device { id, name, on }, f)) }
        }
    }
    o.sort_by_key(|x| (!x.0.on, x.0.name.to_lowercase()));
    Ok(o)
}
pub fn list() -> Vec<Device> { all().unwrap_or_default().into_iter().map(|x| x.0).collect() }
/// Demande à Windows de relier ou de couper. L'appareil met quelques secondes à répondre.
pub fn link(id: &str, on: bool) -> bool {
    let Some((_, mut f)) = all().unwrap_or_default().into_iter().find(|x| x.0.id == id) else { return false };
    f.sort();
    f.dedup();
    let one = |f: &str| -> Result<()> {
        unsafe {
            let e: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
            let k: IKsControl = e.GetDevice(&HSTRING::from(f))?.Activate(CLSCTX_ALL, None)?;
            let p = KSIDENTIFIER { Anonymous: KSIDENTIFIER_0 { Anonymous: KSIDENTIFIER_0_0 { Set: BTAUDIO, Id: !on as u32, Flags: 1 } } };
            k.KsProperty(&p, size_of::<KSIDENTIFIER>() as u32, std::ptr::null_mut(), 0, &mut 0)
        }
    };
    f.iter().filter(|x| one(x).is_ok()).count() > 0
}
