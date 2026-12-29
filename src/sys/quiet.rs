//! « Ne pas déranger » de Windows. Interface non documentée, la même que celle des Paramètres.
use windows::core::*;
use windows::Win32::System::Com::*;

const ALARMS: &str = "Microsoft.QuietHoursProfile.AlarmsOnly";
fn with<T>(f: impl FnOnce(*mut std::ffi::c_void, *const usize) -> Option<T>) -> Option<T> {
    const SETTINGS: GUID = GUID::from_u128(0xf53321fa_34f8_4b7f_b9a3_361877cb94cf);
    const ISETTINGS: GUID = GUID::from_u128(0x6bff4732_81ec_4ffb_ae67_b6c1bc29631f);
    unsafe {
        let u = CoCreateInstance::<_, IUnknown>(&SETTINGS, None, CLSCTX_LOCAL_SERVER).ok()?;
        let mut p = std::ptr::null_mut();
        if u.query(&ISETTINGS, &mut p).is_err() || p.is_null() { return None; }
        let p = IUnknown::from_raw(p);
        f(p.as_raw(), *(p.as_raw() as *const *const usize))
    }
}
/// Profil choisi : sans restriction, prioritaires, ou alarmes seulement.
pub fn get() -> Option<String> {
    with(|p, table| unsafe {
        let f: unsafe extern "system" fn(*mut std::ffi::c_void, *mut PWSTR) -> HRESULT = std::mem::transmute(*table.add(3));
        let mut s = PWSTR::null();
        if f(p, &mut s).is_err() || s.is_null() { return None; }
        let r = s.to_string().ok();
        CoTaskMemFree(Some(s.0 as _));
        r
    })
}
fn set(v: &str) -> bool {
    with(|p, table| unsafe {
        let f: unsafe extern "system" fn(*mut std::ffi::c_void, PCWSTR) -> HRESULT = std::mem::transmute(*table.add(4));
        f(p, PCWSTR(HSTRING::from(v).as_ptr())).is_ok().then_some(())
    }).is_some()
}
/// Coupe les notifications. Renvoie le profil d'avant, ou rien si Windows a refusé.
pub fn hush() -> Option<String> { let old = get()?; (set(ALARMS) && get()? == ALARMS).then_some(old) }
/// Rend le profil d'avant, sauf si la personne l'a changé entre-temps.
pub fn back(old: &str) { if get().is_some_and(|p| p == ALARMS) && !set(old) { super::log("notifications : profil pas rendu"); } }
