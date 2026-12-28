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
    pub fn set(&self, mic: bool, v: f32) { if let Ok(e) = self.vol(mic) { unsafe { let _ = e.SetMasterVolumeLevelScalar(v.clamp(0., 1.), std::ptr::null()); if v > 0. && !mic { let _ = e.SetMute(false, std::ptr::null()); } } } }
    pub fn mute(&self, mic: bool) { if let Ok(e) = self.vol(mic) { unsafe { if let Ok(m) = e.GetMute() { let _ = e.SetMute(!m.as_bool(), std::ptr::null()); } } } }
    /// Toutes les sessions du même programme (Chrome en a plusieurs).
    pub fn app(&self, path: &str, v: Option<f32>) {
        for (pid, s) in self.sessions() {
            if exe_of(pid) != path { continue; }
            unsafe { match v { Some(v) => { let _ = s.SetMasterVolume(v.clamp(0., 1.), std::ptr::null()); } None => { let m = s.GetMute().is_ok_and(|m| m.as_bool()); let _ = s.SetMute(!m, std::ptr::null()); } } }
        }
    }
}
