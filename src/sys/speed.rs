//! Test de débit, lancé à la main : latence, puis descendant et montant, chez speed.cloudflare.com, sans compte.
use super::http::Conn;
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::time::{Duration, Instant};

const HOST: &str = "speed.cloudflare.com";
const SPAN: f64 = 6.;
/// Début ignoré : la connexion prend de la vitesse.
const RAMP: f64 = 1.;
const STREAMS: usize = 6;

/// Bits par seconde, millisecondes ; `at` : millisecondes Unix.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Test { pub down: f64, pub up: f64, pub ping: f64, #[serde(default)] pub jitter: f64, pub at: i64 }
/// Test en cours : étape (0 latence, 1 descendant, 2 montant), valeur du moment, avancée de 0 à 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Step { pub phase: u8, pub value: f64, pub part: f32 }
pub enum Event { Step(Step), Done(Option<Test>) }

static STOP: AtomicBool = AtomicBool::new(false);
pub fn stop() { STOP.store(true, Relaxed); }
fn median(l: &[f64]) -> f64 { let mut s = l.to_vec(); s.sort_by(f64::total_cmp); s.get(s.len() / 2).copied().unwrap_or(0.) }

fn ping(say: &dyn Fn(Step)) -> Option<(f64, f64)> {
    let c = Conn::open(HOST, 443)?;
    let mut l = vec![];
    // la première demande ouvre la connexion : elle ne compte pas
    for i in 0..=10 {
        if STOP.load(Relaxed) { return None; }
        let t = Instant::now();
        let (code, spent) = c.ask("GET", "/__down?bytes=0", "", None, |_| true)?;
        if code != 200 { return None; }
        if i > 0 { l.push((t.elapsed().as_secs_f64() * 1000. - spent).max(0.1)); say(Step { phase: 0, value: median(&l), part: i as f32 / 10. }); }
    }
    Some((median(&l), l.windows(2).map(|w| (w[1] - w[0]).abs()).sum::<f64>() / (l.len() - 1) as f64))
}
fn measure(up: bool, say: &dyn Fn(Step)) -> Option<f64> {
    let (bytes, end) = (AtomicU64::new(0), AtomicBool::new(false));
    let t = Instant::now();
    std::thread::scope(|s| {
        for _ in 0..STREAMS {
            let _ = std::thread::Builder::new().stack_size(256 << 10).spawn_scoped(s, || {
                let Some(c) = Conn::open(HOST, 443) else { return };
                let mut size = 256_000;
                while !end.load(Relaxed) {
                    let at = Instant::now();
                    let r = if up { c.ask("POST", "/__up", "Content-Type: application/octet-stream", Some(&vec![0; size]), |_| true) } else { c.ask("GET", "/__down?bytes=25000000", "", None, |b| { bytes.fetch_add(b.len() as u64, Relaxed); !end.load(Relaxed) }) };
                    if r.is_none_or(|r| r.0 != 200) { return; }
                    if up { bytes.fetch_add(size as u64, Relaxed); if at.elapsed().as_millis() < 400 && size < 4_000_000 { size *= 2; } }
                }
            });
        }
        let (mut base, mut rate) = (None, 0.);
        loop {
            std::thread::sleep(Duration::from_millis(250));
            let (x, b) = (t.elapsed().as_secs_f64(), bytes.load(Relaxed) as f64);
            match base { None if x >= RAMP => base = Some((x, b)), Some((x0, b0)) => rate = (b - b0) * 8. / (x - x0), _ => {} }
            say(Step { phase: 1 + up as u8, value: rate, part: (x / SPAN).min(1.) as f32 });
            if x >= SPAN || STOP.load(Relaxed) { break; }
        }
        end.store(true, Relaxed);
        (rate > 0. && !STOP.load(Relaxed)).then_some(rate)
    })
}
/// Une quinzaine de secondes. `None` : arrêté, ou pas de réponse.
pub fn run(out: impl Fn(Event)) {
    STOP.store(false, Relaxed);
    let say = |s| out(Event::Step(s));
    let t = (|| { let (ping, jitter) = ping(&say)?; Some(Test { ping, jitter, down: measure(false, &say)?, up: measure(true, &say)?, at: super::ai::unix() * 1000 }) })();
    out(Event::Done(t));
}
/// 938 Mb/s, 7,4 Mb/s.
pub fn mbps(v: f64) -> String { let m = v / 1e6; if m < 10. { format!("{m:.1}").replace('.', ",") } else { format!("{m:.0}") } }
#[cfg(test)]
mod tests {
    #[test]
    fn chiffres() { assert_eq!((super::mbps(938.4e6), super::mbps(7.42e6), super::median(&[3., 1., 9.])), ("938".into(), "7,4".into(), 3.)); }
}
