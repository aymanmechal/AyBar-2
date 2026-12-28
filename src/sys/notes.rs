//! Notes : de simples fichiers .md dans le dossier choisi. Lus et écrits hors du fil de l'interface.
use crate::core::config;
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use windows::core::*;
use windows::Win32::System::Com::*;
use windows::Win32::UI::Shell::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Note { pub path: PathBuf, pub title: String, /// Première ligne utile.
    pub start: String, pub at: SystemTime }
/// Note ouverte : texte avec des « \n », fins de ligne d'origine et date du fichier lu.
#[derive(Clone, Debug, PartialEq)]
pub struct Open { pub path: PathBuf, pub text: String, pub crlf: bool, pub at: Option<SystemTime> }
pub enum Ask { List(PathBuf), Read(PathBuf), Save(Open), New(PathBuf), Rename(PathBuf, String), Delete(PathBuf), Pick(PathBuf) }
pub enum Out { List(Vec<Note>), Open(Open), /// Écrite : ancien chemin et note à jour (le chemin change si le fichier a été modifié ailleurs).
    Saved(PathBuf, Open), Dir(PathBuf), Error(String) }

fn when(p: &Path) -> Option<SystemTime> { std::fs::metadata(p).and_then(|m| m.modified()).ok() }
fn title(p: &Path) -> String { p.file_stem().map(|s| s.to_string_lossy().into()).unwrap_or_default() }
/// Nom de fichier accepté par Windows.
pub fn clean(s: &str) -> String {
    let t: String = s.chars().map(|c| if c.is_control() || "<>:\"/\\|?*".contains(c) { ' ' } else { c }).take(80).collect();
    let t = t.split_whitespace().collect::<Vec<_>>().join(" ").trim_end_matches(['.', ' ']).to_string();
    let low = t.to_lowercase();
    if ["con", "prn", "aux", "nul"].contains(&low.as_str()) || (low.len() == 4 && (low.starts_with("com") || low.starts_with("lpt"))) { format!("_{t}") } else { t }
}
fn free(dir: &Path, name: &str) -> PathBuf { (1..).map(|i| dir.join(if i == 1 { format!("{name}.md") } else { format!("{name} ({i}).md") })).find(|p| !p.exists()).unwrap_or_default() }
pub fn list(dir: &Path) -> Vec<Note> {
    // les brouillons repris d'AyBar 1 sont dans le dossier des réglages
    let mut o: Vec<Note> = [dir.to_path_buf(), config::dir()].iter().filter_map(|d| std::fs::read_dir(d).ok()).flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("md")))
        .filter_map(|p| Some(Note { title: title(&p), at: when(&p)?, start: start(&p), path: p })).collect();
    o.sort_by_key(|n| std::cmp::Reverse(n.at));
    o.truncate(200);
    o
}
fn start(p: &Path) -> String {
    use std::io::Read;
    let mut b = vec![];
    let _ = std::fs::File::open(p).map(|f| f.take(400).read_to_end(&mut b));
    String::from_utf8_lossy(&b).trim_start_matches('\u{feff}').lines().map(|l| l.trim_start_matches(['#', '-', '*', '>', ' ']).trim()).find(|l| !l.is_empty()).unwrap_or("Vide").chars().take(90).collect()
}
pub fn read(p: &Path) -> std::result::Result<Open, String> {
    let b = std::fs::read(p).map_err(|_| "Cette note n'est plus là.".to_string())?;
    if b.len() > 400_000 { return Err("Cette note est trop longue pour AyBar.".into()); }
    // autre encodage : on n'y touche pas, l'enregistrer l'abîmerait
    let t = String::from_utf8(b).map_err(|_| "Cette note n'est pas en UTF-8 : ouvre-la dans le Bloc-notes.".to_string())?;
    Ok(Open { path: p.into(), crlf: t.contains("\r\n"), text: t.trim_start_matches('\u{feff}').replace("\r\n", "\n"), at: when(p) })
}
/// Si le fichier a changé ailleurs depuis sa lecture, les deux versions sont gardées.
pub fn save(mut o: Open) -> std::result::Result<Open, String> {
    if o.at.is_some() && when(&o.path).is_some_and(|t| Some(t) != o.at) { o.path = free(o.path.parent().unwrap_or(Path::new(".")), &title(&o.path)); }
    let t = if o.crlf { o.text.replace('\n', "\r\n") } else { o.text.clone() };
    let tmp = o.path.with_extension("md.tmp");
    std::fs::write(&tmp, t).and_then(|_| std::fs::rename(&tmp, &o.path)).map_err(|e| { let _ = std::fs::remove_file(&tmp); format!("Impossible d'enregistrer la note ({e}).") })?;
    o.at = when(&o.path);
    Ok(o)
}
fn recycle(p: &Path) -> bool {
    let from: Vec<u16> = p.to_string_lossy().encode_utf16().chain([0, 0]).collect();
    let mut s = SHFILEOPSTRUCTW { wFunc: FO_DELETE, pFrom: PCWSTR(from.as_ptr()), fFlags: (FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_SILENT | FOF_NOERRORUI).0 as u16, ..Default::default() };
    unsafe { SHFileOperationW(&mut s) == 0 }
}
fn pick(from: &Path) -> Option<PathBuf> {
    unsafe {
        let d: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
        d.SetOptions(FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM).ok()?;
        let _ = d.SetTitle(w!("Dossier de tes notes"));
        if let Ok(i) = SHCreateItemFromParsingName::<_, _, IShellItem>(&HSTRING::from(from), None) { let _ = d.SetFolder(&i); }
        d.Show(None).ok()?;
        let n = d.GetResult().ok()?.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        let s = n.to_string().ok();
        CoTaskMemFree(Some(n.0 as _));
        s.map(PathBuf::from)
    }
}
pub fn run(rx: std::sync::mpsc::Receiver<Ask>, out: impl Fn(Out)) {
    let show = |r: std::result::Result<Open, String>| out(match r { Ok(o) => Out::Open(o), Err(e) => Out::Error(e) });
    for a in rx {
        match a {
            Ask::List(d) => out(Out::List(list(&d))),
            Ask::Read(p) => show(read(&p)),
            Ask::Save(o) => { let was = o.path.clone(); match save(o) { Ok(o) => out(Out::Saved(was, o)), Err(e) => out(Out::Error(e)) } }
            Ask::New(d) => { let _ = std::fs::create_dir_all(&d); let p = free(&d, "Nouvelle note"); show(save(Open { path: p, text: String::new(), crlf: true, at: None })); }
            Ask::Rename(p, n) => {
                let to = free(p.parent().unwrap_or(Path::new(".")), &n);
                match std::fs::rename(&p, &to) { Ok(_) => { if let Ok(o) = read(&to) { out(Out::Saved(p, o)); } } Err(e) => out(Out::Error(format!("Impossible de renommer la note ({e})."))) }
            }
            Ask::Delete(p) => { if !recycle(&p) { out(Out::Error("Impossible de supprimer cette note.".into())); }
                if let Some(d) = p.parent() { out(Out::List(list(d))); } }
            Ask::Pick(d) => { if let Some(d) = pick(&d) { out(Out::Dir(d)); } }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn noms() { assert_eq!((clean("Courses : samedi ?. "), clean("nul"), clean("a/b\\c")), ("Courses samedi".into(), "_nul".into(), "a b c".into())); }
    #[test]
    fn fichiers() {
        let d = std::env::temp_dir().join(format!("aybar-notes-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join("a.md");
        std::fs::write(&p, "\u{feff}# Été\r\n\r\nfin").unwrap();
        let mut o = read(&p).unwrap();
        assert_eq!((o.text.as_str(), o.crlf), ("# Été\n\nfin", true));
        o.text.push_str("\nplus");
        let o = save(o).unwrap();
        assert_eq!(std::fs::read(&p).unwrap(), "# Été\r\n\r\nfin\r\nplus".as_bytes());
        // modifié ailleurs entre-temps : l'autre version reste intacte
        std::fs::write(&p, "ailleurs").unwrap();
        let _ = std::fs::File::options().write(true).open(&p).unwrap().set_modified(SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000));
        let k = save(o).unwrap();
        assert_eq!((k.path.file_name().unwrap().to_str(), std::fs::read_to_string(&p).unwrap().as_str()), (Some("a (2).md"), "ailleurs"));
        std::fs::write(&p, [0xE9, 0x20]).unwrap();
        assert!(read(&p).is_err(), "autre encodage refusé");
        assert_eq!(start(&k.path), "Été");
        std::fs::remove_dir_all(&d).unwrap();
    }
}
