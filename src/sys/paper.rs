//! Papiers de l'étagère : réunir photos et PDF en un seul PDF, ou les alléger. Les originaux ne sont jamais touchés.
//! Lancé dans un processus à part (`--papiers`) : un PDF abîmé ne peut pas emporter la barre avec lui.
use lopdf::{content::{Content, Operation}, dictionary, Document, Object, ObjectId, Stream};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use windows::core::*;
use windows::Win32::Foundation::GENERIC_READ;
use windows::Win32::Graphics::Imaging::*;
use windows::Win32::System::Com::{StructuredStorage::*, *};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind { Pdf, Picture }
pub fn kind(f: &str) -> Option<Kind> {
    match f.rsplit('.').next()?.to_lowercase().as_str() { "pdf" => Some(Kind::Pdf), "jpg" | "jpeg" | "jfif" | "png" | "webp" | "bmp" | "tif" | "tiff" | "heic" | "heif" => Some(Kind::Picture), _ => None }
}
/// Fichier de départ (le premier, pour un seul PDF), fichier créé, et leurs tailles.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Made { pub from: String, pub to: String, pub was: u64, pub now: u64, pub pages: usize }
pub type Done = std::result::Result<Vec<Made>, String>;

/// Lance le travail et attend sa réponse. Hors du fil de l'interface.
pub fn ask(join: bool, files: &[String]) -> Done {
    use std::os::windows::process::CommandExt;
    let bad = || "Ce fichier est abîmé ou trop spécial".to_string();
    let o = std::env::current_exe().and_then(|e| std::process::Command::new(e).arg("--papiers").arg(if join { "un" } else { "leger" }).args(files).creation_flags(0x0800_0000).output()).map_err(|_| bad())?;
    serde_json::from_slice(&o.stdout).unwrap_or_else(|_| Err(bad()))
}
/// Côté processus à part : la réponse part sur la sortie.
pub fn main(join: bool, files: Vec<String>) {
    // un PDF aux objets imbriqués demande une grande pile
    let r = std::thread::Builder::new().stack_size(32 << 20).spawn(move || { unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); } if join { self::join(&files).map(|m| vec![m]) } else { light(&files) } }).map(|t| t.join());
    if let Ok(Ok(r)) = r { let _ = std::io::Write::write_all(&mut std::io::stdout(), serde_json::to_string(&r).unwrap_or_default().as_bytes()); }
}

// ---------- images ----------
/// Rouge, vert, bleu sur fond blanc.
struct Pic { w: u32, h: u32, px: Vec<u8> }
fn wic() -> Result<IWICImagingFactory> { unsafe { CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER) } }
fn stream(b: &[u8]) -> Option<IStream> { unsafe { windows::Win32::UI::Shell::SHCreateMemStream(Some(b)) } }
/// `max` : plus grand côté gardé.
fn read(f: &IWICImagingFactory, d: &IWICBitmapDecoder, max: u32) -> Result<Pic> {
    unsafe {
        let fr = d.GetFrame(0)?;
        // photo de téléphone : tenue de côté, c'est noté à part. Une photo HEIC est déjà redressée.
        let turn = fr.GetMetadataQueryReader().ok().and_then(|q| { let mut v = PROPVARIANT::default(); q.GetMetadataByName(w!("/app1/ifd/{ushort=274}"), &mut v).ok()?; u16::try_from(&v).ok() });
        let (mut w, mut h) = (0, 0);
        fr.GetSize(&mut w, &mut h)?;
        let k = (max as f32 / w.max(h).max(1) as f32).min(1.);
        let (nw, nh) = (((w as f32 * k).round() as u32).max(1), ((h as f32 * k).round() as u32).max(1));
        let s = f.CreateBitmapScaler()?;
        s.Initialize(&fr, nw, nh, WICBitmapInterpolationModeFant)?;
        let c = f.CreateFormatConverter()?;
        c.Initialize(&s, &GUID_WICPixelFormat32bppBGRA, WICBitmapDitherTypeNone, None, 0., WICBitmapPaletteTypeCustom)?;
        let r = f.CreateBitmapFlipRotator()?;
        r.Initialize(&c, match turn { Some(2) => WICBitmapTransformFlipHorizontal, Some(3) => WICBitmapTransformRotate180, Some(4) => WICBitmapTransformFlipVertical, Some(5) => WICBitmapTransformOptions(WICBitmapTransformRotate90.0 | WICBitmapTransformFlipHorizontal.0), Some(6) => WICBitmapTransformRotate90, Some(7) => WICBitmapTransformOptions(WICBitmapTransformRotate270.0 | WICBitmapTransformFlipHorizontal.0), Some(8) => WICBitmapTransformRotate270, _ => WICBitmapTransformRotate0 })?;
        let (w, h) = if matches!(turn, Some(5..=8)) { (nh, nw) } else { (nw, nh) };
        // la rotation relit l'image dans tous les sens : une copie en mémoire évite de tout décoder à chaque ligne
        let m = f.CreateBitmapFromSource(&r, WICBitmapCacheOnLoad)?;
        let mut b = vec![0u8; (w * h * 4) as usize];
        m.CopyPixels(std::ptr::null(), w * 4, &mut b)?;
        let px = b.chunks_exact(4).flat_map(|p| { let a = p[3] as u32; [2, 1, 0].map(|i| ((p[i] as u32 * a + 255 * (255 - a)) / 255) as u8) }).collect();
        Ok(Pic { w, h, px })
    }
}
fn open(f: &IWICImagingFactory, p: &str, max: u32) -> std::result::Result<Pic, String> {
    unsafe { f.CreateDecoderFromFilename(&HSTRING::from(p), None, GENERIC_READ, WICDecodeMetadataCacheOnDemand) }.and_then(|d| read(f, &d, max)).map_err(|_| format!("« {} » : Windows ne sait pas lire cette photo", name(p)))
}
fn jpeg(f: &IWICImagingFactory, p: &Pic, q: f32) -> Result<Vec<u8>> {
    unsafe {
        let s = CreateStreamOnHGlobal(Default::default(), true)?;
        let e = f.CreateEncoder(&GUID_ContainerFormatJpeg, std::ptr::null())?;
        e.Initialize(&s, WICBitmapEncoderNoCache)?;
        let (mut fr, mut bag) = (None, None);
        e.CreateNewFrame(&mut fr, &mut bag)?;
        let fr = fr.ok_or(Error::empty())?;
        if let Some(b) = &bag { let o = PROPBAG2 { pstrName: PWSTR(w!("ImageQuality").as_ptr() as _), ..Default::default() }; b.Write(1, &o, &windows::Win32::System::Variant::VARIANT::from(q))?; }
        fr.Initialize(bag.as_ref())?;
        fr.SetSize(p.w, p.h)?;
        let mut k = GUID_WICPixelFormat24bppBGR;
        fr.SetPixelFormat(&mut k)?;
        let b: Vec<u8> = p.px.chunks_exact(3).flat_map(|c| [c[2], c[1], c[0]]).collect();
        let bm = f.CreateBitmapFromMemory(p.w, p.h, &GUID_WICPixelFormat24bppBGR, p.w * 3, &b)?;
        fr.WriteSource(&bm, std::ptr::null())?;
        fr.Commit()?;
        e.Commit()?;
        let mut st = STATSTG::default();
        s.Stat(&mut st, STATFLAG_NONAME)?;
        s.Seek(0, STREAM_SEEK_SET, None)?;
        let mut o = vec![0u8; st.cbSize as usize];
        s.Read(o.as_mut_ptr() as _, o.len() as u32, None).ok()?;
        Ok(o)
    }
}

// ---------- PDF ----------
fn name(p: &str) -> &str { p.rsplit('\\').next().unwrap_or(p) }
fn load(p: &str) -> std::result::Result<Document, String> {
    let d = Document::load(p).map_err(|_| format!("« {} » est protégé ou abîmé", name(p)))?;
    if d.is_encrypted() || d.get_pages().is_empty() { return Err(format!("« {} » est protégé par un mot de passe", name(p))); }
    Ok(d)
}
/// Photo centrée sur une page A4, debout ou couchée comme elle.
fn page(d: &mut Document, parent: ObjectId, p: &Pic, jpg: Vec<u8>) -> ObjectId {
    let (pw, ph) = if p.w > p.h { (842., 595.) } else { (595., 842.) };
    let k = ((pw - 34.) / p.w as f32).min((ph - 34.) / p.h as f32);
    let (w, h) = (p.w as f32 * k, p.h as f32 * k);
    let im = d.add_object(Stream::new(dictionary! { "Type" => "XObject", "Subtype" => "Image", "Width" => p.w as i64, "Height" => p.h as i64, "ColorSpace" => "DeviceRGB", "BitsPerComponent" => 8, "Filter" => "DCTDecode" }, jpg).with_compression(false));
    let c = Content { operations: vec![Operation::new("q", vec![]), Operation::new("cm", vec![w.into(), 0.into(), 0.into(), h.into(), ((pw - w) / 2.).into(), ((ph - h) / 2.).into()]), Operation::new("Do", vec!["Im".into()]), Operation::new("Q", vec![])] };
    let c = d.add_object(Stream::new(dictionary! {}, c.encode().unwrap_or_default()));
    d.add_object(dictionary! { "Type" => "Page", "Parent" => parent, "MediaBox" => vec![0.into(), 0.into(), pw.into(), ph.into()], "Resources" => dictionary! { "XObject" => dictionary! { "Im" => im } }, "Contents" => c })
}
/// Ce qu'une page tient de ses parents : perdu si on la change de document sans le recopier.
fn inherited(d: &Document, id: ObjectId, k: &[u8]) -> Option<Object> {
    let mut at = id;
    for _ in 0..32 { let x = d.get_dictionary(at).ok()?; if let Ok(v) = x.get(k) { return Some(v.clone()); } at = x.get(b"Parent").ok()?.as_reference().ok()?; }
    None
}
fn join(files: &[String]) -> std::result::Result<Made, String> {
    let f = wic().map_err(|e| e.message())?;
    let mut d = Document::with_version("1.7");
    let root = d.new_object_id();
    let (mut kids, mut fields, mut form) = (vec![], vec![], None);
    for p in files {
        match kind(p) {
            Some(Kind::Picture) => { let i = open(&f, p, 2200)?; let j = jpeg(&f, &i, 0.8).map_err(|e| e.message())?; kids.push(page(&mut d, root, &i, j)); }
            Some(Kind::Pdf) => {
                let mut o = load(p)?;
                o.renumber_objects_with(d.max_id + 1);
                for id in o.get_pages().into_values() {
                    let own: Vec<_> = [&b"Resources"[..], b"MediaBox", b"CropBox", b"Rotate"].into_iter().filter_map(|k| Some((k, inherited(&o, id, k)?))).collect();
                    let Ok(x) = o.get_dictionary_mut(id) else { continue };
                    for (k, v) in own { x.set(k, v); }
                    x.set("Parent", root);
                    kids.push(id);
                }
                // cases et champs déjà remplis d'un formulaire
                if let Some(x) = o.catalog().ok().and_then(|c| c.get_deref(b"AcroForm", &o).ok()?.as_dict().ok()).cloned() {
                    if let Ok(l) = x.get_deref(b"Fields", &o).and_then(|l| l.as_array()) { fields.extend(l.clone()); }
                    form.get_or_insert(x);
                }
                d.max_id = o.max_id;
                d.objects.extend(o.objects);
            }
            None => {}
        }
    }
    if kids.is_empty() { return Err("Rien à réunir".into()); }
    let pages = kids.len();
    d.objects.insert(root, dictionary! { "Type" => "Pages", "Count" => pages as i64, "Kids" => kids.into_iter().map(Object::from).collect::<Vec<_>>() }.into());
    let mut c = dictionary! { "Type" => "Catalog", "Pages" => root };
    if let Some(mut x) = form { x.set("Fields", fields); x.remove(b"XFA"); c.set("AcroForm", x); }
    let c = d.add_object(c);
    d.trailer.set("Root", c);
    d.prune_objects();
    let one = files.iter().filter(|p| kind(p).is_some()).count() == 1;
    let to = free(&files[0], if one { "" } else { " (réuni)" }, "pdf");
    keep(&mut d, &to, pages)?;
    Ok(Made { from: files[0].clone(), was: files.iter().map(|p| size(p)).sum(), now: size(&to), to, pages })
}
/// Écrit, puis relit : un PDF qui ne se rouvre pas n'est pas gardé.
fn keep(d: &mut Document, to: &str, pages: usize) -> std::result::Result<(), String> {
    d.compress();
    d.renumber_objects();
    let ok = d.save(to).is_ok() && Document::load(to).is_ok_and(|d| d.get_pages().len() == pages);
    if !ok { let _ = std::fs::remove_file(to); return Err("Impossible d'écrire le PDF dans ce dossier".into()); }
    Ok(())
}
/// Image d'un PDF, plus légère. `None` : elle l'est déjà, ou elle est d'un genre qu'on ne touche pas.
fn slim(f: &IWICImagingFactory, d: &Document, s: &Stream) -> Option<(Vec<u8>, u32, u32)> {
    if s.content.len() < 60_000 || s.dict.get(b"Subtype").ok()?.as_name().ok()? != b"Image" || s.dict.has(b"ImageMask") || s.dict.has(b"Mask") || s.dict.has(b"Decode") { return None; }
    let n = |k: &[u8]| s.dict.get_deref(k, d).ok()?.as_i64().ok().map(|x| x as u32);
    let (w, h) = (n(b"Width")?, n(b"Height")?);
    let space = s.dict.get_deref(b"ColorSpace", d).ok()?;
    // composantes par point ; une palette ou du noir pour l'imprimerie : laissés tels quels
    let comps = match space { Object::Name(x) if x == b"DeviceRGB" => 3, Object::Name(x) if x == b"DeviceGray" => 1, Object::Array(l) if l.first()?.as_name().ok()? == b"ICCBased" => d.dereference(l.get(1)?).ok()?.1.as_stream().ok()?.dict.get(b"N").ok()?.as_i64().ok()?, _ => return None };
    if !matches!(comps, 1 | 3) { return None; }
    let pic = match s.filters().ok()?.as_slice() {
        [b"DCTDecode"] => { let m = stream(&s.content)?; read(f, &unsafe { f.CreateDecoderFromStream(&m, std::ptr::null(), WICDecodeMetadataCacheOnDemand) }.ok()?, 1700).ok()? }
        [b"FlateDecode"] if n(b"BitsPerComponent")? == 8 => {
            let b = s.decompressed_content().ok()?;
            if b.len() < (w as usize) * (h as usize) * comps as usize { return None; }
            let px: Vec<u8> = b[..w as usize * h as usize * comps as usize].chunks_exact(comps as usize).flat_map(|p| if comps == 1 { [p[0]; 3] } else { [p[2], p[1], p[0]] }).collect();
            let m = unsafe { f.CreateBitmapFromMemory(w, h, &GUID_WICPixelFormat24bppBGR, w * 3, &px) }.ok()?;
            let k = (1700. / w.max(h) as f32).min(1.);
            let (nw, nh) = (((w as f32 * k) as u32).max(1), ((h as f32 * k) as u32).max(1));
            let mut o = vec![0u8; (nw * nh * 3) as usize];
            unsafe { let s = f.CreateBitmapScaler().ok()?; s.Initialize(&m, nw, nh, WICBitmapInterpolationModeFant).ok()?; let c = f.CreateFormatConverter().ok()?; c.Initialize(&s, &GUID_WICPixelFormat24bppRGB, WICBitmapDitherTypeNone, None, 0., WICBitmapPaletteTypeCustom).ok()?; c.CopyPixels(std::ptr::null(), nw * 3, &mut o).ok()?; }
            Pic { w: nw, h: nh, px: o }
        }
        _ => return None,
    };
    let j = jpeg(f, &pic, 0.6).ok()?;
    (j.len() < s.content.len() * 85 / 100).then_some((j, pic.w, pic.h))
}
fn light(files: &[String]) -> Done {
    let f = wic().map_err(|e| e.message())?;
    let mut l = vec![];
    for p in files {
        let was = size(p);
        let (to, pages) = match kind(p) {
            Some(Kind::Picture) => { let to = free(p, " (allégé)", "jpg"); let j = jpeg(&f, &open(&f, p, 2000)?, 0.72).map_err(|e| e.message())?; std::fs::write(&to, j).map_err(|_| "Impossible d'écrire dans ce dossier".to_string())?; (to, 1) }
            Some(Kind::Pdf) => {
                let mut d = load(p)?;
                let new: Vec<_> = d.objects.iter().filter_map(|(id, o)| Some((*id, slim(&f, &d, o.as_stream().ok()?)?))).collect();
                for (id, (j, w, h)) in new {
                    let Some(s) = d.objects.get_mut(&id).and_then(|o| o.as_stream_mut().ok()) else { continue };
                    for (k, v) in [("Width", Object::from(w as i64)), ("Height", (h as i64).into()), ("ColorSpace", "DeviceRGB".into()), ("BitsPerComponent", 8.into()), ("Filter", "DCTDecode".into())] { s.dict.set(k, v); }
                    s.dict.remove(b"DecodeParms");
                    s.set_content(j);
                    s.allows_compression = false;
                }
                let n = d.get_pages().len();
                let to = free(p, " (allégé)", "pdf");
                d.prune_objects();
                keep(&mut d, &to, n)?;
                (to, n)
            }
            None => continue,
        };
        let now = size(&to);
        // moins d'un dixième gagné : la copie n'apporte rien
        if now > was * 9 / 10 { let _ = std::fs::remove_file(&to); continue; }
        l.push(Made { from: p.clone(), to, was, now, pages });
    }
    if l.is_empty() { return Err("C'est déjà aussi léger que possible".into()); }
    Ok(l)
}
fn size(p: &str) -> u64 { std::fs::metadata(p).map_or(0, |m| m.len()) }
/// Nom libre à côté de l'original.
fn free(p: &str, more: &str, ext: &str) -> String {
    let p = Path::new(p);
    let (dir, stem) = (p.parent().unwrap_or(Path::new("")), p.file_stem().unwrap_or_default().to_string_lossy());
    let at = |n: u32| -> PathBuf { dir.join(if n == 1 { format!("{stem}{more}.{ext}") } else { format!("{stem}{more} {n}.{ext}") }) };
    (1..).map(at).find(|p| !p.exists()).unwrap_or_default().to_string_lossy().into()
}
#[cfg(test)]
mod tests {
    use super::*;
    fn noise(w: u32, h: u32) -> Pic { let mut s = 7u32; Pic { w, h, px: (0..w * h * 3).map(|i| { s = s.wrapping_mul(1664525).wrapping_add(1013904223); ((i / 3 % w) / 8 % 200) as u8 + (s >> 27) as u8 }).collect() } }
    #[test]
    fn reunir_et_alleger() {
        unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); }
        let dir = std::env::temp_dir().join(format!("aybar-essai-papiers-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let at = |n: &str| dir.join(n).to_string_lossy().to_string();
        let f = wic().unwrap();
        std::fs::write(at("recto.jpg"), jpeg(&f, &noise(3000, 2000), 0.95).unwrap()).unwrap();
        std::fs::write(at("verso.jpg"), jpeg(&f, &noise(1000, 1400), 0.95).unwrap()).unwrap();
        // deux photos, puis ce PDF avec une troisième
        let a = join(&[at("recto.jpg"), at("verso.jpg")]).unwrap();
        assert_eq!((name(&a.to), a.pages), ("recto (réuni).pdf", 2));
        let b = join(&[a.to.clone(), at("verso.jpg")]).unwrap();
        let d = Document::load(&b.to).unwrap();
        let boxes: Vec<i64> = d.get_pages().into_values().map(|p| d.get_dictionary(p).unwrap().get(b"MediaBox").unwrap().as_array().unwrap()[2].as_float().unwrap() as i64).collect();
        assert_eq!(boxes, [842, 595, 595], "une photo couchée garde une page couchée");
        let l = light(&[at("recto.jpg"), b.to.clone()]).unwrap();
        assert!(l.iter().all(|m| m.now < m.was) && l[1].pages == 3, "{l:?}");
        assert!(Path::new(&at("recto.jpg")).exists() && kind("a.docx").is_none());
        // un faux PDF : une phrase, pas un arrêt
        std::fs::write(at("faux.pdf"), "rien").unwrap();
        assert!(join(&[at("faux.pdf")]).is_err());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
