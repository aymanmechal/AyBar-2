//! Notes : de simples fichiers .md dans le dossier choisi, et des dessins .png dans le leur. Lus et écrits hors du fil de l'interface.
use crate::core::config;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::SystemTime;
use windows::core::*;
use windows::Win32::System::Com::*;
use windows::Win32::UI::Shell::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Note { pub path: PathBuf, pub title: String, /// Première ligne utile.
    pub start: String, pub at: SystemTime }
/// Note ouverte : texte avec des « \n », fins de ligne d'origine et date du fichier lu.
#[derive(Clone, Debug, PartialEq)]
pub struct Open { pub path: PathBuf, pub text: String, pub crlf: bool, pub at: Option<SystemTime>, /// Dessin : largeur, hauteur, pixels BGRA.
    pub art: Option<Arc<Art>> }
pub type Art = (u32, u32, Vec<u8>);
pub enum Ask { /// Dossiers des notes et des dessins.
    List(PathBuf, PathBuf), /// Nouvelle note avec ce texte, nommée d'après sa première ligne.
    Keep(PathBuf, String), Read(PathBuf), Save(Open), New(PathBuf), Draw(PathBuf, String), Rename(PathBuf, String), Delete(PathBuf), Pick(PathBuf, bool) }
pub enum Out { List(Vec<Note>), Open(Open), /// Écrite : ancien chemin et note à jour (le chemin change si le fichier a été modifié ailleurs).
    Saved(PathBuf, Open), Dir(PathBuf, bool), Error(String), /// Texte gardé, et nom de sa note.
    Kept(String, String), /// Note relue par Claude.
    Clear(PathBuf, String, std::result::Result<String, String>) }

fn when(p: &Path) -> Option<SystemTime> { std::fs::metadata(p).and_then(|m| m.modified()).ok() }
fn title(p: &Path) -> String { p.file_stem().map(|s| s.to_string_lossy().into()).unwrap_or_default() }
/// Nom de fichier accepté par Windows.
pub fn clean(s: &str) -> String {
    let t: String = s.chars().map(|c| if c.is_control() || "<>:\"/\\|?*".contains(c) { ' ' } else { c }).take(80).collect();
    let t = t.split_whitespace().collect::<Vec<_>>().join(" ").trim_end_matches(['.', ' ']).to_string();
    let low = t.to_lowercase();
    if ["con", "prn", "aux", "nul"].contains(&low.as_str()) || (low.len() == 4 && (low.starts_with("com") || low.starts_with("lpt"))) { format!("_{t}") } else { t }
}
fn is(p: &Path, x: &str) -> bool { p.extension().is_some_and(|e| e.eq_ignore_ascii_case(x)) }
pub fn drawn(p: &Path) -> bool { is(p, "png") }
fn free(dir: &Path, name: &str, x: &str) -> PathBuf { (1..).map(|i| dir.join(if i == 1 { format!("{name}.{x}") } else { format!("{name} ({i}).{x}") })).find(|p| !p.exists()).unwrap_or_default() }
pub fn list(dir: &Path, art: &Path) -> Vec<Note> {
    // les brouillons repris d'AyBar 1 sont dans le dossier des réglages
    let mut o: Vec<Note> = [(dir, "md"), (&config::dir(), "md"), (art, "png"), (&config::dir(), "png")].iter().filter_map(|(d, x)| Some(std::fs::read_dir(d).ok()?.flatten().map(|e| e.path()).filter(|p| is(p, x)).collect::<Vec<_>>())).flatten()
        .filter_map(|p| Some(Note { title: title(&p), at: when(&p)?, start: if drawn(&p) { "Dessin".into() } else { start(&p) }, path: p })).collect();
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
    if drawn(p) {
        // réduit à l'ouverture, il serait abîmé en l'enregistrant
        if b.get(16..24).is_none_or(|x| [&x[..4], &x[4..]].iter().any(|n| u32::from_be_bytes((*n).try_into().unwrap_or_default()) > 4096)) { return Err("Ce dessin est trop grand pour AyBar.".into()); }
        let (w, h, px) = super::wall::decode(&b, 4096).ok_or("Ce dessin est illisible.")?;
        return Ok(Open { path: p.into(), text: String::new(), crlf: false, at: when(p), art: Some(Arc::new((w, h, px))) });
    }
    if b.len() > 400_000 { return Err("Cette note est trop longue pour AyBar.".into()); }
    // autre encodage : on n'y touche pas, l'enregistrer l'abîmerait
    let t = String::from_utf8(b).map_err(|_| "Cette note n'est pas en UTF-8 : ouvre-la dans le Bloc-notes.".to_string())?;
    Ok(Open { path: p.into(), crlf: t.contains("\r\n"), text: t.trim_start_matches('\u{feff}').replace("\r\n", "\n"), at: when(p), art: None })
}
/// Si le fichier a changé ailleurs depuis sa lecture, les deux versions sont gardées.
pub fn save(mut o: Open) -> std::result::Result<Open, String> {
    if o.at.is_some() && when(&o.path).is_some_and(|t| Some(t) != o.at) { o.path = free(o.path.parent().unwrap_or(Path::new(".")), &title(&o.path), if o.art.is_some() { "png" } else { "md" }); }
    let tmp = o.path.with_extension("tmp");
    let t = if o.crlf { o.text.replace('\n', "\r\n") } else { o.text.clone() };
    let done = match &o.art { Some(a) => crate::snapshot::png(&tmp, a.0, a.1, &a.2).map_err(std::io::Error::from), None => std::fs::write(&tmp, t) };
    done.and_then(|_| std::fs::rename(&tmp, &o.path)).map_err(|e| { let _ = std::fs::remove_file(&tmp); format!("Impossible d'enregistrer ({e}).") })?;
    o.at = when(&o.path);
    Ok(o)
}
/// Copie dans le dossier des réglages, quand le vrai ne répond plus : `list` y regarde aussi. Rend son nom.
pub fn aside(o: Open) -> Option<String> {
    let d = crate::core::config::dir();
    let p = free(&d, &title(&o.path), if o.art.is_some() { "png" } else { "md" });
    save(Open { path: p, at: None, ..o }).map_err(|e| super::log(&format!("note perdue : {e}"))).ok().map(|o| { super::log("note mise de côté dans le dossier des réglages"); title(&o.path) })
}
fn recycle(p: &Path) -> bool {
    let from: Vec<u16> = p.to_string_lossy().encode_utf16().chain([0, 0]).collect();
    let mut s = SHFILEOPSTRUCTW { wFunc: FO_DELETE, pFrom: PCWSTR(from.as_ptr()), fFlags: (FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_SILENT | FOF_NOERRORUI).0 as u16, ..Default::default() };
    unsafe { SHFileOperationW(&mut s) == 0 }
}
fn pick(from: &Path, art: bool) -> Option<PathBuf> {
    unsafe {
        let d: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
        d.SetOptions(FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM).ok()?;
        let _ = d.SetTitle(if art { w!("Où mettre tes dessins ?") } else { w!("Où mettre tes notes ?") });
        if let Ok(i) = SHCreateItemFromParsingName::<_, _, IShellItem>(&HSTRING::from(from), None) { let _ = d.SetFolder(&i); }
        d.Show(None).ok()?;
        let n = d.GetResult().ok()?.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        let s = n.to_string().ok();
        CoTaskMemFree(Some(n.0 as _));
        s.map(PathBuf::from)
    }
}
/// Corrige et met en forme une note. Elle ne part chez Anthropic qu'au clic, avec le compte de Claude Code.
pub fn clarify(t: &str, account: &Path) -> std::result::Result<String, String> {
    use std::io::Write;
    const ASK: &str = "Tu reçois une note personnelle écrite rapidement. Réécris-la au propre : corrige l'orthographe et la ponctuation, rends les phrases plus claires sans changer le sens ni la langue, garde une mise en page Markdown simple (titres ## seulement si la note a plusieurs parties, listes à puces). N'invente rien, n'enlève rien, ne réponds pas aux questions de la note. Réponds uniquement avec la note.\n\n<note>\n";
    let mut p = super::claude::command(account, "haiku")?.args(["--output-format", "json"]).spawn().map_err(|e| format!("Claude Code ne démarre pas ({e})."))?;
    if let Some(mut i) = p.stdin.take() { let _ = i.write_all(format!("{ASK}{t}\n</note>\n").as_bytes()); }
    let o = p.wait_with_output().map_err(|e| e.to_string())?;
    answer(&String::from_utf8_lossy(&o.stdout))
}
fn answer(o: &str) -> std::result::Result<String, String> {
    let v = o.lines().rev().find_map(|l| serde_json::from_str::<serde_json::Value>(l.trim()).ok()).unwrap_or_default();
    let s = v["result"].as_str().unwrap_or("").trim();
    if v["is_error"] != false || s.is_empty() { return Err(super::claude::trouble(s).into()); }
    // parfois tout est entouré de ``` ou des balises
    let s = s.strip_prefix("```").and_then(|x| x.strip_suffix("```")).and_then(|x| x.split_once('\n')).map_or(s, |x| x.1);
    Ok(s.trim().trim_start_matches("<note>").trim_end_matches("</note>").trim().to_string())
}
pub fn run(rx: std::sync::mpsc::Receiver<Ask>, out: impl Fn(Out)) {
    let show = |r: std::result::Result<Open, String>| out(match r { Ok(o) => Out::Open(o), Err(e) => Out::Error(e) });
    for a in rx {
        match a {
            Ask::List(d, a) => out(Out::List(list(&d, &a))),
            Ask::Read(p) => show(read(&p)),
            Ask::Save(o) => { let was = o.path.clone(); match save(o) { Ok(o) => out(Out::Saved(was, o)), Err(e) => out(Out::Error(e)) } }
            Ask::New(d) => { let _ = std::fs::create_dir_all(&d); let p = free(&d, "Nouvelle note", "md"); show(save(Open { path: p, text: String::new(), crlf: true, at: None, art: None })); }
            Ask::Keep(d, t) => {
                let _ = std::fs::create_dir_all(&d);
                let name: String = clean(t.trim().lines().next().unwrap_or("").trim_start_matches(['#', '-', ' '])).chars().take(40).collect();
                let p = free(&d, if name.trim().is_empty() { "Note" } else { name.trim() }, "md");
                match save(Open { path: p, text: t.clone(), crlf: true, at: None, art: None }) { Ok(o) => out(Out::Kept(t, title(&o.path))), Err(e) => out(Out::Error(e)) }
            }
            Ask::Draw(d, n) => { let _ = std::fs::create_dir_all(&d); let b = crate::core::paint::Paint::blank(); show(save(Open { path: free(&d, &n, "png"), text: String::new(), crlf: false, at: None, art: Some(Arc::new((b.w as u32, b.h as u32, b.bgra()))) })); }
            Ask::Rename(p, n) => {
                let to = free(p.parent().unwrap_or(Path::new(".")), &n, if drawn(&p) { "png" } else { "md" });
                match std::fs::rename(&p, &to) { Ok(_) => { if let Ok(o) = read(&to) { out(Out::Saved(p, o)); } } Err(e) => out(Out::Error(format!("Impossible de renommer ({e})."))) }
            }
            Ask::Delete(p) => { if !recycle(&p) { out(Out::Error("Impossible de mettre ce fichier à la corbeille.".into())); } }
            Ask::Pick(d, art) => { if let Some(d) = pick(&d, art) { out(Out::Dir(d, art)); } }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reponse_de_claude() {
        assert_eq!(answer("x\n{\"is_error\":false,\"result\":\"```markdown\\n# A\\n```\"}").unwrap(), "# A");
        assert!(answer("{\"is_error\":true,\"result\":\"usage limit\"}").unwrap_err().contains("Limite"));
        assert!(answer("").is_err());
    }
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
