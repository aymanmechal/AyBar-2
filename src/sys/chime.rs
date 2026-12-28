//! Carillon des alarmes : trois notes douces, fabriquées au premier appel.
use std::sync::OnceLock;
use windows::core::PCWSTR;
use windows::Win32::Media::Audio::*;

const RATE: u32 = 44100;
fn wav() -> Vec<u8> {
    let n = RATE as usize * 22 / 10;
    let data: Vec<u8> = (0..n).flat_map(|i| {
        let t = i as f32 / RATE as f32;
        let v: f32 = [(523.25, 0.), (659.25, 0.32), (783.99, 0.64)].iter().map(|(f, at)| { let x = t - at; if x < 0. { 0. } else { (x / 0.03).min(1.) * (-x * 3.6).exp() * (x * f * std::f32::consts::TAU).sin() } }).sum();
        ((v * 0.3).clamp(-1., 1.) * 32767.) as i16
    }.to_le_bytes()).collect();
    let mut o = b"RIFF".to_vec();
    o.extend((36 + data.len() as u32).to_le_bytes());
    o.extend(b"WAVEfmt ");
    for v in [16u32, 1 | 1 << 16, RATE, RATE * 2, 2 | 16 << 16] { o.extend(v.to_le_bytes()); }
    o.extend(b"data");
    o.extend((data.len() as u32).to_le_bytes());
    o.extend(data);
    o
}
pub fn play() {
    static W: OnceLock<Vec<u8>> = OnceLock::new();
    let w = W.get_or_init(wav);
    unsafe { let _ = PlaySoundW(PCWSTR(w.as_ptr() as _), None, SND_MEMORY | SND_ASYNC | SND_NODEFAULT); }
}
pub fn stop() { unsafe { let _ = PlaySoundW(PCWSTR::null(), None, SND_ASYNC); } }
