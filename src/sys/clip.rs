//! Historique du presse-papiers de Windows (Win+V). Lu seulement quand son panneau est ouvert.
use windows::core::*;
use windows::ApplicationModel::DataTransfer::*;

pub enum Raw { Text(String), Image(u32, u32, Vec<u8>) }
pub fn enabled() -> bool { Clipboard::IsHistoryEnabled().unwrap_or(false) }
fn items() -> Result<Vec<ClipboardHistoryItem>> { Ok(Clipboard::GetHistoryItemsAsync()?.join()?.Items()?.into_iter().collect()) }
/// (identifiant, contenu), du plus récent au plus ancien.
pub fn list() -> Vec<(String, Raw)> {
    items().unwrap_or_default().into_iter().filter_map(|i| {
        let c = i.Content().ok()?;
        let id = i.Id().ok()?.to_string();
        if c.Contains(&StandardDataFormats::Text().ok()?).ok()? { return Some((id, Raw::Text(c.GetTextAsync().ok()?.join().ok()?.to_string()))); }
        if c.Contains(&StandardDataFormats::Bitmap().ok()?).ok()? {
            let b = super::media::bytes(&c.GetBitmapAsync().ok()?.join().ok()?.cast().ok()?).ok()?;
            let (w, h, px) = super::wall::decode(&b, 480)?;
            return Some((id, Raw::Image(w, h, px)));
        }
        None
    }).take(25).collect()
}
pub fn restore(id: &str) -> bool { items().unwrap_or_default().iter().find(|i| i.Id().is_ok_and(|x| x == id)).is_some_and(|i| Clipboard::SetHistoryItemAsContent(i).is_ok_and(|s| s == SetHistoryItemAsContentStatus::Success)) }
pub fn delete(id: &str) { if let Some(i) = items().unwrap_or_default().iter().find(|i| i.Id().is_ok_and(|x| x == id)) { let _ = Clipboard::DeleteItemFromHistory(i); } }
pub fn clear() { let _ = Clipboard::ClearHistory(); }
