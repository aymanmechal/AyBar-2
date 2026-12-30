//! Son : sortie et micro par défaut, et volume de chaque app.
use super::windows::exe_of;
use crate::app::{Audio, Mix};
use windows::core::*;
use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
use windows::Win32::Media::Audio::{Endpoints::*, *};
use windows::Win32::System::Com::*;

pub struct Sound { e: IMMDeviceEnumerator }
impl Sound {
    pub fn new() -> Option<Sound> { unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok().map(|e| Sound { e }) } }
    fn dev(&self, mic: bool) -> Result<IMMDevice> { unsafe { self.e.GetDefaultAudioEndpoint(if mic { eCapture } else { eRender }, eConsole) } }
    fn vol(&self, mic: bool) -> Result<IAudioEndpointVolume> { unsafe { self.dev(mic)?.Activate(CLSCTX_ALL, None) } }
    fn sessions(&self) -> Vec<(u32, ISimpleAudioVolume)> {
        let mut o = vec![];
        let _ = (|| -> Result<()> {
            unsafe {
                let m: IAudioSessionManager2 = self.dev(false)?.Activate(CLSCTX_ALL, None)?;
                let l = m.GetSessionEnumerator()?;
                for i in 0..l.GetCount()? {
                    let s: IAudioSessionControl2 = l.GetSession(i)?.cast()?;
                    if s.GetState()? == AudioSessionStateExpired || s.IsSystemSoundsSession() == windows::Win32::Foundation::S_OK { continue; }
                    let pid = s.GetProcessId()?;
                    if pid != 0 { o.push((pid, s.cast()?)); }
                }
            }
            Ok(())
        })();
        o
    }
    /// `mix` : lit aussi le volume de chaque app (panneau ouvert seulement).
    pub fn read(&self, mix: bool) -> Audio {
        let mut a = Audio::default();
        unsafe {
            let get = |mic| -> Result<(f32, bool, String)> {
                let v = self.vol(mic)?;
                let n = self.dev(mic)?.OpenPropertyStore(STGM_READ)?.GetValue(&PKEY_Device_FriendlyName)?.to_string();
                Ok((v.GetMasterVolumeLevelScalar()?, v.GetMute()?.as_bool(), n))
            };
            if let Ok((v, m, n)) = get(false) { (a.vol, a.mute, a.name) = (v, m, n); }
            if let Ok((v, m, n)) = get(true) { (a.mic, a.mic_mute, a.mic_name) = (v, m, n); }
            if mix {
                (a.outs, a.mics) = (self.list(false), self.list(true));
                for (pid, s) in self.sessions() {
                    let path = exe_of(pid);
                    if path.is_empty() || a.mix.iter().any(|x| x.path == path) { continue; }
                    a.mix.push(Mix { pid, name: super::stats::nice(&path), path, vol: s.GetMasterVolume().unwrap_or(1.), mute: s.GetMute().is_ok_and(|m| m.as_bool()) });
                }
                a.mix.sort_by(|x, y| x.name.cmp(&y.name));
            }
        }
        a
    }
    fn list(&self, mic: bool) -> Vec<(String, String, bool)> {
        unsafe {
            let id = |d: &IMMDevice| d.GetId().ok().map(|p| { let s = p.to_string().unwrap_or_default(); CoTaskMemFree(Some(p.0 as _)); s }).unwrap_or_default();
            let cur = self.dev(mic).map(|d| id(&d)).unwrap_or_default();
            let Ok(l) = self.e.EnumAudioEndpoints(if mic { eCapture } else { eRender }, DEVICE_STATE_ACTIVE) else { return vec![] };
            (0..l.GetCount().unwrap_or(0)).filter_map(|i| { let d = l.Item(i).ok()?; let n = d.OpenPropertyStore(STGM_READ).ok()?.GetValue(&PKEY_Device_FriendlyName).ok()?.to_string(); let k = id(&d); Some((k.clone(), n, k == cur)) }).collect()
        }
    }
    /// Choisit la sortie ou le micro pour tout Windows. Interface non documentée, la même que celle des Paramètres.
    pub fn choose(&self, id: &str) {
        const POLICY: GUID = GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);
        const IPOLICY: GUID = GUID::from_u128(0xf8679f50_850a_41cf_9c72_430f290290c8);
        unsafe {
            let Ok(u) = CoCreateInstance::<_, IUnknown>(&POLICY, None, CLSCTX_ALL) else { return };
            let mut p = std::ptr::null_mut();
            if u.query(&IPOLICY, &mut p).is_err() || p.is_null() { return; }
            let p = IUnknown::from_raw(p);
            // SetDefaultEndpoint : après les 3 méthodes d'IUnknown et 10 autres
            let table = *(p.as_raw() as *const *const usize);
            let f: unsafe extern "system" fn(*mut std::ffi::c_void, PCWSTR, i32) -> HRESULT = std::mem::transmute(*table.add(13));
            let id = HSTRING::from(id);
            for role in 0..3 { let _ = f(p.as_raw(), PCWSTR(id.as_ptr()), role); }
        }
    }
    pub fn set(&self, mic: bool, v: f32) { if let Ok(e) = self.vol(mic) { unsafe { let _ = e.SetMasterVolumeLevelScalar(v.clamp(0., 1.), std::ptr::null()); if v > 0. && !mic { let _ = e.SetMute(false, std::ptr::null()); } } } }
    pub fn mute(&self, mic: bool) { if let Ok(e) = self.vol(mic) { unsafe { if let Ok(m) = e.GetMute() { let _ = e.SetMute(!m.as_bool(), std::ptr::null()); } } } }
    /// Coupe toutes les apps sauf Discord. Rend celles qui viennent de l'être : une app déjà muette le reste.
    pub fn solo(&self) -> Option<Vec<String>> {
        let l: Vec<_> = self.sessions().into_iter().map(|(p, s)| (exe_of(p), s)).collect();
        if !l.iter().any(|x| super::badge::ours(&x.0)) { return None; }
        let mut o = vec![];
        for (p, s) in l { unsafe { if !p.is_empty() && !super::badge::ours(&p) && !s.GetMute().is_ok_and(|m| m.as_bool()) && s.SetMute(true, std::ptr::null()).is_ok() && !o.contains(&p) { o.push(p); } } }
        Some(o)
    }
    /// Volume de ce qui joue, changé de `d`. Rend sa nouvelle valeur ; rien si le lecteur n'est pas dans le mélangeur.
    pub fn turn(&self, app: &str, d: f32) -> Option<f32> {
        let l: Vec<_> = self.sessions().into_iter().filter(|(p, _)| crate::app::plays(app, &exe_of(*p))).collect();
        let v = (unsafe { l.first()?.1.GetMasterVolume().ok()? } + d).clamp(0., 1.);
        for (_, s) in l { unsafe { let _ = s.SetMasterVolume(v, std::ptr::null()); if d > 0. { let _ = s.SetMute(false, std::ptr::null()); } } }
        Some(v)
    }
    /// Coupe ou rend le son de ce qui joue. Rend le nouvel état ; rien si le lecteur n'est pas dans le mélangeur.
    pub fn hush(&self, app: &str) -> Option<bool> {
        let l: Vec<_> = self.sessions().into_iter().filter(|(p, _)| crate::app::plays(app, &exe_of(*p))).collect();
        let on = unsafe { !l.first()?.1.GetMute().ok()?.as_bool() };
        for (_, s) in l { unsafe { let _ = s.SetMute(on, std::ptr::null()); } }
        Some(on)
    }
    pub fn unsolo(&self, l: &[String]) { for (p, s) in self.sessions() { if l.contains(&exe_of(p)) { unsafe { let _ = s.SetMute(false, std::ptr::null()); } } } }
    /// Toutes les sessions du même programme (Chrome en a plusieurs).
    pub fn app(&self, path: &str, v: Option<f32>) {
        for (pid, s) in self.sessions() {
            if exe_of(pid) != path { continue; }
            unsafe { match v { Some(v) => { let _ = s.SetMasterVolume(v.clamp(0., 1.), std::ptr::null()); } None => { let m = s.GetMute().is_ok_and(|m| m.as_bool()); let _ = s.SetMute(!m, std::ptr::null()); } } }
        }
    }
}
