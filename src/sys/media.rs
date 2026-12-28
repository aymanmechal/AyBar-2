//! Lecture en cours : ce que les lecteurs annoncent à Windows (Spotify, navigateurs…).
use crate::app::Media;
use windows::core::*;
use windows::Media::{Control::*, MediaPlaybackAutoRepeatMode};
use windows::Storage::Streams::*;

pub struct Player { m: GlobalSystemMediaTransportControlsSessionManager, last: String }
/// Pochette décodée : largeur, hauteur, pixels.
pub type Art = Option<(u32, u32, Vec<u8>)>;
impl Player {
    pub fn new() -> Option<Player> { Some(Player { m: GlobalSystemMediaTransportControlsSessionManager::RequestAsync().ok()?.join().ok()?, last: String::new() }) }
    /// Lecture, et pochette si le morceau a changé.
    pub fn read(&mut self) -> (Option<Media>, Option<Art>) {
        let Ok((m, th)) = self.get() else { let had = !self.last.is_empty(); self.last.clear(); return (None, had.then_some(None)) };
        let k = format!("{}|{}", m.title, m.artist);
        if k == self.last { return (Some(m), None); }
        let art = th.and_then(|t| thumb(&t).ok()).and_then(|b| super::wall::decode(&b, 160));
        if art.is_some() || self.last.starts_with('~') { self.last = k } else { self.last = format!("~{k}") } // pochette pas encore prête : un second essai
        (Some(m), Some(art))
    }
    fn get(&self) -> Result<(Media, Option<IRandomAccessStreamReference>)> {
        let s = self.m.GetCurrentSession()?;
        let p = s.TryGetMediaPropertiesAsync()?.join()?;
        let i = s.GetPlaybackInfo()?;
        let c = i.Controls()?;
        let t = s.GetTimelineProperties()?;
        let playing = i.PlaybackStatus()? == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing;
        let sec = |d: windows::Foundation::TimeSpan| d.Duration as f32 / 1e7;
        let (pos, dur) = (sec(t.Position()?), sec(t.EndTime()?));
        // la position n'est donnée que de temps en temps : on ajoute le temps passé depuis
        let since = if playing { (super::ai::unix() as f64 + 11644473600. - t.LastUpdatedTime()?.UniversalTime as f64 / 1e7).clamp(0., 36000.) as f32 } else { 0. };
        let id = s.SourceAppUserModelId()?.to_string();
        let app = id.rsplit(['!', '\\']).next().unwrap_or("").trim_end_matches(".exe").to_string();
        let title = p.Title()?.to_string();
        if title.is_empty() { return Err(Error::empty()); }
        Ok((Media { title, artist: p.Artist()?.to_string(), app: crate::core::time::cap(&app), playing, pos: (pos + since).min(dur.max(0.)), dur, prev: c.IsPreviousEnabled()?, next: c.IsNextEnabled()?, seek: c.IsPlaybackPositionEnabled().unwrap_or(false),
            shuffle: c.IsShuffleEnabled().unwrap_or(false).then(|| i.IsShuffleActive().and_then(|v| v.Value()).unwrap_or(false)),
            repeat: c.IsRepeatEnabled().unwrap_or(false).then(|| i.AutoRepeatMode().and_then(|v| v.Value()).map_or(0, |v| match v { MediaPlaybackAutoRepeatMode::List => 1, MediaPlaybackAutoRepeatMode::Track => 2, _ => 0 })) }, p.Thumbnail().ok()))
    }
    /// Va à cette seconde du morceau.
    pub fn seek(&self, s: f32) { let _ = (|| self.m.GetCurrentSession()?.TryChangePlaybackPositionAsync((s as f64 * 1e7) as i64)?.join())(); }
    /// -1 précédent, 0 lecture ou pause, 1 suivant, 2 et 3 aléatoire (non, oui), 4 à 6 répéter (non, liste, morceau).
    pub fn act(&self, d: i32) {
        let _ = (|| -> Result<()> { let s = self.m.GetCurrentSession()?; match d { -1 => s.TrySkipPreviousAsync()?.join()?, 1 => s.TrySkipNextAsync()?.join()?, 2 | 3 => s.TryChangeShuffleActiveAsync(d == 3)?.join()?,
            4..=6 => s.TryChangeAutoRepeatModeAsync([MediaPlaybackAutoRepeatMode::None, MediaPlaybackAutoRepeatMode::List, MediaPlaybackAutoRepeatMode::Track][d as usize - 4])?.join()?, _ => s.TryTogglePlayPauseAsync()?.join()? }; Ok(()) })();
    }
}
pub fn bytes(s: &IRandomAccessStreamReference) -> Result<Vec<u8>> { thumb(s) }
fn thumb(t: &IRandomAccessStreamReference) -> Result<Vec<u8>> {
    let s = t.OpenReadAsync()?.join()?;
    let n = s.Size()?.min(12 << 20) as u32;
    let r = DataReader::CreateDataReader(&s)?;
    let got = r.LoadAsync(n)?.join()?;
    let mut b = vec![0u8; got as usize];
    r.ReadBytes(&mut b)?;
    Ok(b)
}
