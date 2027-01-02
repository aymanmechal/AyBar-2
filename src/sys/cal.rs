//! Calendriers en ligne : iCloud (CalDAV, avec un mot de passe pour app) et liens .ics. Rien n'est gardé hors de ce PC.
use super::{http, secret, shell::local};
use crate::core::{config::{self, Feed}, ical::{self, Birth, Event}, time::Day};
use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Debug, Serialize, Deserialize, PartialEq)]
pub struct Cal { pub url: String, pub name: String, pub color: String, pub on: bool }
#[derive(Clone, Default, Serialize, Deserialize)]
struct Login { user: String, pass: String, cals: Vec<Cal> }
/// Ce que voit l'interface : jamais le mot de passe.
#[derive(Clone, Default, Debug, PartialEq)]
pub struct State { pub user: String, pub cals: Vec<Cal>, pub events: Vec<Event>, pub error: String, /// L'événement demandé n'est pas écrit. Une relecture ratée, elle, ne dit rien de lui.
    pub refused: bool, pub feeds: Vec<(String, String)> }
pub enum Ask { Read(Vec<Feed>), Login(String, String), Logout, Toggle(String), /// Identifiant, titre, jour, minute, règle de répétition.
    Add(String, String, Day, Option<u32>, String), /// Adresse, puis de même ; règle : `None` si elle ne change pas.
    Edit(String, String, Day, Option<u32>, Option<String>), /// Un seul jour d'une série.
    Skip(String, Day), Delete(String) }

const NS: &str = r#"xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav" xmlns:k="urn:ietf:params:xml:ns:carddav" xmlns:a="http://apple.com/ns/ical/""#;
/// Contenu de la première balise `name`, quel que soit son préfixe.
fn inner<'a>(x: &'a str, name: &str) -> Option<&'a str> {
    let mut at = 0;
    while let Some(i) = x[at..].find('<').map(|i| i + at) {
        let end = i + x[i..].find('>')?;
        let tag = x[i + 1..end].split([' ', '\n', '\r', '\t', '/']).next().unwrap_or("");
        if tag.rsplit(':').next() == Some(name) && !tag.is_empty() {
            if x[..end].ends_with('/') { return Some(""); }
            let close = format!("</{tag}>");
            return x[end + 1..].find(&close).map(|j| &x[end + 1..end + 1 + j]);
        }
        at = end + 1;
    }
    None
}
fn plain(s: &str) -> String { s.trim().trim_start_matches("<![CDATA[").trim_end_matches("]]>").replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'").replace("&#13;", "\r").replace("&amp;", "&") }
fn responses(x: &str) -> Vec<&str> {
    let (mut o, mut at) = (vec![], x);
    while let Some(r) = inner(at, "response") { o.push(r); let i = r.as_ptr() as usize - at.as_ptr() as usize + r.len(); at = &at[i..]; let j = at.find('>').map(|j| j + 1).unwrap_or(at.len()); at = &at[j..]; }
    o
}
fn join(base: &str, href: &str) -> String {
    if href.starts_with("http") { return href.into(); }
    if let Some((h, _)) = http::split(base) { return format!("https://{h}{href}"); }
    let host = base.find("://").and_then(|i| base[i + 3..].find('/').map(|j| i + 3 + j)).unwrap_or(base.len());
    format!("{}{href}", &base[..host])
}
/// Adresse d'iCloud ; `AYBAR_ICLOUD` la remplace pendant les essais.
fn server(name: &str) -> String { std::env::var("AYBAR_ICLOUD").unwrap_or_else(|_| format!("https://{name}.icloud.com/")) }
/// Agenda de ce PC : (adresse, texte iCal), dans `agenda.json`.
const HERE: &str = "pc:";
fn file() -> std::path::PathBuf { config::dir().join("agenda.json") }
fn here() -> Vec<(String, String)> { config::recover(&file()).unwrap_or_default() }
pub fn keep(l: &[(String, String)]) { config::write(&file(), &l); }
/// Les anniversaires des contacts, montrés comme un calendrier.
pub const BIRTHS: &str = "contacts:";
pub fn b64(b: &[u8]) -> String {
    const T: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    b.chunks(3).flat_map(|c| { let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32; (0..4).map(move |i| if i > c.len() { '=' } else { T[(n >> (18 - 6 * i) & 63) as usize] as char }) }).collect()
}
fn why(code: u32) -> String {
    match code { 401 | 403 => "Apple a refusé : il faut un mot de passe pour app, pas ton mot de passe Apple.".into(), 0 => "Pas de connexion à iCloud.".into(), c => format!("iCloud répond « erreur {c} ». Réessaie plus tard.") }
}
impl Login {
    fn dav(&self, method: &str, url: &str, depth: &str, kind: &str, body: Option<&str>) -> Result<String, String> {
        let h = format!("Authorization: Basic {}\r\nDepth: {depth}\r\nContent-Type: {kind}; charset=utf-8", b64(format!("{}:{}", self.user, self.pass).as_bytes()));
        match http::url(method, url, &h, body) { Some((c, b)) if c < 300 => Ok(String::from_utf8_lossy(&b).into()), Some((c, _)) => Err(why(c)), None => Err(why(0)) }
    }
    fn find(&self, url: &str, depth: &str, props: &str) -> Result<String, String> { self.dav("PROPFIND", url, depth, "application/xml", Some(&format!(r#"<?xml version="1.0" encoding="utf-8"?><d:propfind {NS}><d:prop>{props}</d:prop></d:propfind>"#))) }
    /// Dossier des calendriers ou des carnets d'adresses.
    fn home(&self, base: &str, set: &str) -> Result<String, String> {
        let lost = || "Introuvable sur iCloud.".to_string();
        let x = self.find(base, "0", "<d:current-user-principal/>")?;
        let p = join(base, &plain(inner(&x, "current-user-principal").and_then(|x| inner(x, "href")).ok_or_else(lost)?));
        let x = self.find(&p, "0", &format!("<{set}/>"))?;
        Ok(join(&p, &plain(inner(&x, set.split(':').next_back().unwrap_or("")).and_then(|x| inner(x, "href")).ok_or_else(lost)?)))
    }
    fn births(&self) -> Result<Vec<Birth>, String> {
        let home = self.home(&server("contacts"), "k:addressbook-home-set")?;
        let mut o = vec![];
        for book in responses(&self.find(&home, "1", "<d:resourcetype/>")?).into_iter().filter(|r| inner(r, "resourcetype").is_some_and(|t| inner(t, "addressbook").is_some())).filter_map(|r| inner(r, "href")).map(|h| join(&home, &plain(h))) {
            let x = self.find(&book, "1", "<d:getetag/>")?;
            let cards: Vec<&str> = responses(&x).into_iter().filter_map(|r| inner(r, "href")).filter(|h| join(&book, &plain(h)) != book).collect();
            // par paquets : une fiche peut contenir une photo
            for l in cards.chunks(40) {
                let hrefs: String = l.iter().map(|h| format!("<d:href>{h}</d:href>")).collect();
                let x = self.dav("REPORT", &book, "1", "application/xml", Some(&format!(r#"<?xml version="1.0" encoding="utf-8"?><k:addressbook-multiget {NS}><d:prop><k:address-data/></d:prop>{hrefs}</k:addressbook-multiget>"#)))?;
                for r in responses(&x) { o.extend(ical::births(&plain(inner(r, "address-data").unwrap_or("")))); }
            }
        }
        Ok(o)
    }
    fn discover(&mut self) -> Result<(), String> {
        let home = self.home(&server("caldav"), "c:calendar-home-set")?;
        let x = self.find(&home, "1", "<d:displayname/><d:resourcetype/><a:calendar-color/><c:supported-calendar-component-set/>")?;
        let mut l = calendars(&x, &home, &self.cals);
        if l.is_empty() { return Err("Aucun calendrier sur ce compte iCloud.".into()); }
        l.push(self.cals.iter().find(|c| c.url == BIRTHS).cloned().unwrap_or(Cal { url: BIRTHS.into(), name: "Anniversaires des contacts".into(), color: "#FF7D9C".into(), on: true }));
        self.cals = l;
        Ok(())
    }
    fn events(&self, c: &Cal, from: Day, to: Day) -> Result<Vec<Event>, String> {
        let d = |d: Day| format!("{:04}{:02}{:02}T000000Z", d.y, d.m, d.d);
        let q = format!(r#"<?xml version="1.0" encoding="utf-8"?><c:calendar-query {NS}><d:prop><c:calendar-data/></d:prop><c:filter><c:comp-filter name="VCALENDAR"><c:comp-filter name="VEVENT"><c:time-range start="{}" end="{}"/></c:comp-filter></c:comp-filter></c:filter></c:calendar-query>"#, d(from), d(to));
        let x = self.dav("REPORT", &c.url, "1", "application/xml", Some(&q))?;
        Ok(responses(&x).into_iter().flat_map(|r| {
            let href = join(&c.url, &plain(inner(r, "href").unwrap_or("")));
            ical::parse(&plain(inner(r, "calendar-data").unwrap_or("")), from, to, &local).into_iter().map(move |e| Event { cal: c.name.clone(), color: c.color.clone(), href: href.clone(), ..e })
        }).collect())
    }
}
fn calendars(x: &str, home: &str, old: &[Cal]) -> Vec<Cal> {
    responses(x).into_iter().filter(|r| inner(r, "resourcetype").is_some_and(|t| inner(t, "calendar").is_some()) && inner(r, "supported-calendar-component-set").is_none_or(|s| s.is_empty() || s.contains("VEVENT"))).map(|r| {
        let url = join(home, &plain(inner(r, "href").unwrap_or("")));
        let name = Some(plain(inner(r, "displayname").unwrap_or(""))).filter(|n| !n.is_empty()).unwrap_or("Calendrier".into());
        // un calendrier apparu depuis la première connexion est proposé, sans être coché d'office
        let on = if old.is_empty() { true } else { old.iter().any(|c| c.url == url && c.on) };
        Cal { on, name, color: plain(inner(r, "calendar-color").unwrap_or("")).chars().take(7).collect(), url }
    }).collect()
}

pub struct Cals { l: Option<Login>, pub s: State, feeds: Vec<Feed>, turn: u32, /// Contacts, relus une fois par jour ; dix minutes plus tard après une erreur.
    births: Vec<Birth>, births_at: Option<std::time::Instant> }
impl Cals {
    pub fn new() -> Cals { Cals { l: secret::read("icloud"), s: State::default(), feeds: vec![], turn: 0, births: vec![], births_at: None } }
    fn save(&self) { if let Some(l) = &self.l { secret::write("icloud", l); } }
    pub fn ask(&mut self, a: Ask) {
        self.s.error.clear();
        self.s.refused = false;
        match a {
            Ask::Read(f) => { self.feeds = f; if self.turn % 12 == 11 { if let Some(l) = &mut self.l { let _ = l.discover(); } self.save(); } self.turn += 1; }
            Ask::Login(user, pass) => {
                let mut l = Login { user: user.trim().into(), pass: pass.split_whitespace().collect(), cals: vec![] };
                if let Err(e) = l.discover() { self.s.error = e; return; }
                self.l = Some(l);
                self.save();
            }
            Ask::Logout => { self.l = None; (self.births, self.births_at) = (vec![], None); secret::forget("icloud"); }
            Ask::Toggle(u) => { if let Some(c) = self.l.as_mut().and_then(|l| l.cals.iter_mut().find(|c| c.url == u)) { c.on = !c.on; } self.save(); }
            Ask::Add(id, t, d, m, rule) => {
                // iCloud s'il est relié et coché, sinon ce PC
                let to = self.l.as_ref().and_then(|l| l.cals.iter().find(|c| c.on && c.url != BIRTHS)).map_or(format!("{HERE}{id}"), |c| format!("{}{id}.ics", c.url));
                if let Err(e) = self.put(&to, &ical::write(&id, &t, d, m, 60, &rule)) { (self.s.error, self.s.refused) = (e, true); return; }
            }
            Ask::Edit(h, t, d, m, rule) => if let Err(e) = self.rewrite(&h, |x| { let x = ical::change(x, &t, d, m, &local)?; match &rule { Some(r) => ical::rule(&x, r), None => Some(x) } }) { (self.s.error, self.s.refused) = (e, true); return; },
            Ask::Skip(h, d) => if let Err(e) = self.rewrite(&h, |x| ical::skip(x, d, &local)) { self.s.error = e; return; },
            Ask::Delete(h) => if let Err(e) = self.delete(&h) { self.s.error = e; return; },
        }
        self.read();
    }
    /// Relit le fichier de l'événement, le change et le renvoie.
    fn rewrite(&self, href: &str, f: impl Fn(&str) -> Option<String>) -> Result<(), String> {
        self.put(href, &f(&self.get(href)?).ok_or("Événement illisible : modifie-le dans Calendrier.")?)
    }
    fn login(&self, href: &str) -> Result<&Login, String> { self.l.as_ref().filter(|l| l.cals.iter().any(|c| href.starts_with(&c.url))).ok_or("Ce calendrier est en lecture seule.".into()) }
    fn get(&self, href: &str) -> Result<String, String> {
        if href.starts_with(HERE) { return here().into_iter().find(|x| x.0 == href).map(|x| x.1).ok_or("Événement introuvable.".into()); }
        self.login(href)?.dav("GET", href, "0", "text/calendar", None)
    }
    fn put(&self, href: &str, t: &str) -> Result<(), String> {
        if href.starts_with(HERE) { let mut l = here(); l.retain(|x| x.0 != href); l.push((href.into(), t.into())); keep(&l); return Ok(()); }
        self.login(href)?.dav("PUT", href, "0", "text/calendar", Some(t)).map(|_| ())
    }
    fn delete(&self, href: &str) -> Result<(), String> {
        if href.starts_with(HERE) { let mut l = here(); l.retain(|x| x.0 != href); keep(&l); return Ok(()); }
        self.login(href)?.dav("DELETE", href, "0", "text/calendar", None).map(|_| ())
    }
    fn read(&mut self) {
        if let Some(l) = self.l.as_ref().filter(|l| l.cals.iter().any(|c| c.on && c.url == BIRTHS) && self.births_at.is_none_or(|t| t <= std::time::Instant::now())) {
            let wait = match l.births() { Ok(b) => { self.births = b; 86400 } Err(e) => { super::log(&format!("contacts iCloud : {e}")); 600 } };
            self.births_at = Some(std::time::Instant::now() + std::time::Duration::from_secs(wait));
        }
        let today = super::shell::now().day;
        let (from, to) = (today.add(-45), today.add(400));
        let mut o: Vec<Event> = here().into_iter().flat_map(|(h, t)| ical::parse(&t, from, to, &local).into_iter().map(move |e| Event { cal: "Sur ce PC".into(), color: "#FF6B45".into(), href: h.clone(), ..e })).collect();
        if let Some(l) = &self.l {
            for c in l.cals.iter().filter(|c| c.on) {
                if c.url == BIRTHS { o.extend(ical::parties(&self.births, from, to).into_iter().map(|e| Event { cal: c.name.clone(), color: c.color.clone(), ..e })); continue; }
                match l.events(c, from, to) { Ok(l) => o.extend(l), Err(e) => { self.s.error = e; o.extend(self.s.events.iter().filter(|e| e.href.starts_with(&c.url)).cloned()); } }
            }
        }
        let mut names = vec![];
        for f in &self.feeds {
            match http::url("GET", &f.url, "", None).filter(|r| r.0 == 200).map(|r| String::from_utf8_lossy(&r.1).to_string()).filter(|t| t.contains("BEGIN:VCALENDAR")) {
                Some(t) => { let n = Some(ical::name(&t)).filter(|n| !n.is_empty()).unwrap_or("Calendrier".into()); o.extend(ical::parse(&t, from, to, &local).into_iter().map(|e| Event { cal: n.clone(), color: f.color.clone(), ..e })); names.push((f.url.clone(), n)); }
                None => { let n = self.s.feeds.iter().find(|x| x.0 == f.url).map(|x| x.1.clone()).unwrap_or("Lien illisible".into()); o.extend(self.s.events.iter().filter(|e| e.href.is_empty() && e.cal == n).cloned()); names.push((f.url.clone(), n)); }
            }
        }
        o.sort_by_key(|e| (e.day, e.min));
        self.s = State { refused: false, user: self.l.as_ref().map(|l| l.user.clone()).unwrap_or_default(), cals: self.l.as_ref().map(|l| l.cals.clone()).unwrap_or_default(), events: o, error: std::mem::take(&mut self.s.error), feeds: names };
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reponse_dav() {
        let x = r##"<?xml version="1.0"?><multistatus xmlns="DAV:"><response><href>/1/</href><propstat><prop><resourcetype><collection/></resourcetype></prop></propstat></response>
          <response><href>/1/a/</href><propstat><prop><displayname>Perso &amp; pro</displayname><resourcetype><collection/><calendar xmlns="urn:ietf:params:xml:ns:caldav"/></resourcetype><calendar-color xmlns="x">#FF2968FF</calendar-color><supported-calendar-component-set><comp name="VEVENT"/></supported-calendar-component-set></prop></propstat></response>
          <response><href>/1/b/</href><propstat><prop><displayname>Rappels</displayname><resourcetype><c:calendar xmlns:c="y"/></resourcetype><supported-calendar-component-set><comp name="VTODO"/></supported-calendar-component-set></prop></propstat></response></multistatus>"##;
        let l = calendars(x, "https://p1.icloud.com:443/1/", &[]);
        assert_eq!(l, [Cal { url: "https://p1.icloud.com/1/a/".into(), name: "Perso & pro".into(), color: "#FF2968".into(), on: true }]);
        assert!(!calendars(x, "https://p1.icloud.com/1/", &[Cal::default()])[0].on, "nouveau calendrier : proposé, pas coché");
    }
    #[test]
    fn base64() { assert_eq!((b64(b"a:b"), b64(b"ab"), b64(b"a")), ("YTpi".into(), "YWI=".into(), "YQ==".into())); }
}
