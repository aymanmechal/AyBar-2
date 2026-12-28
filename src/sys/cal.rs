//! Calendriers en ligne : iCloud (CalDAV, avec un mot de passe pour app) et liens .ics. Rien n'est gardé hors de ce PC.
use super::{http, secret, shell::local};
use crate::core::{config::Feed, ical::{self, Event}, time::Day};
use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Debug, Serialize, Deserialize, PartialEq)]
pub struct Cal { pub url: String, pub name: String, pub color: String, pub on: bool }
#[derive(Clone, Default, Serialize, Deserialize)]
struct Login { user: String, pass: String, cals: Vec<Cal> }
/// Ce que voit l'interface : jamais le mot de passe.
#[derive(Clone, Default, Debug, PartialEq)]
pub struct State { pub user: String, pub cals: Vec<Cal>, pub events: Vec<Event>, pub error: String, pub feeds: Vec<(String, String)> }
pub enum Ask { Read(Vec<Feed>), Login(String, String), Logout, Toggle(String), Add(String, Day, Option<u32>), Delete(String) }

const NS: &str = r#"xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav" xmlns:a="http://apple.com/ns/ical/""#;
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
fn join(base: &str, href: &str) -> String { if href.starts_with("https://") { href.into() } else { format!("https://{}{href}", http::split(base).map(|x| x.0).unwrap_or("")) } }
fn b64(b: &[u8]) -> String {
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
    fn discover(&mut self) -> Result<(), String> {
        let lost = || "Calendriers iCloud introuvables.".to_string();
        let base = "https://caldav.icloud.com/";
        let x = self.find(base, "0", "<d:current-user-principal/>")?;
        let p = join(base, &plain(inner(&x, "current-user-principal").and_then(|x| inner(x, "href")).ok_or_else(lost)?));
        let x = self.find(&p, "0", "<c:calendar-home-set/>")?;
        let home = join(&p, &plain(inner(&x, "calendar-home-set").and_then(|x| inner(x, "href")).ok_or_else(lost)?));
        let x = self.find(&home, "1", "<d:displayname/><d:resourcetype/><a:calendar-color/><c:supported-calendar-component-set/>")?;
        let l = calendars(&x, &home, &self.cals);
        if l.is_empty() { return Err(lost()); }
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

pub struct Cals { l: Option<Login>, pub s: State, feeds: Vec<Feed>, turn: u32 }
impl Cals {
    pub fn new() -> Cals { Cals { l: secret::read("icloud"), s: State::default(), feeds: vec![], turn: 0 } }
    fn save(&self) { if let Some(l) = &self.l { secret::write("icloud", l); } }
    pub fn ask(&mut self, a: Ask) {
        self.s.error.clear();
        match a {
            Ask::Read(f) => { self.feeds = f; if self.turn % 12 == 11 { if let Some(l) = &mut self.l { let _ = l.discover(); } self.save(); } self.turn += 1; }
            Ask::Login(user, pass) => {
                let mut l = Login { user: user.trim().into(), pass: pass.split_whitespace().collect(), cals: vec![] };
                if let Err(e) = l.discover() { self.s.error = e; return; }
                self.l = Some(l);
                self.save();
            }
            Ask::Logout => { self.l = None; secret::forget("icloud"); }
            Ask::Toggle(u) => { if let Some(c) = self.l.as_mut().and_then(|l| l.cals.iter_mut().find(|c| c.url == u)) { c.on = !c.on; } self.save(); }
            Ask::Add(t, d, m) => {
                let r = self.l.as_ref().and_then(|l| Some((l, l.cals.iter().find(|c| c.on)?))).map(|(l, c)| { let id = format!("aybar-{}-{}", super::ai::unix(), std::process::id()); l.dav("PUT", &format!("{}{id}.ics", c.url), "0", "text/calendar", Some(&ical::write(&id, &t, d, m, 60))) });
                match r { Some(Err(e)) => { self.s.error = e; return; } None => { self.s.error = "Coche au moins un calendrier iCloud.".into(); return; } _ => {} }
            }
            Ask::Delete(h) => { if let Some(Err(e)) = self.l.as_ref().filter(|l| l.cals.iter().any(|c| h.starts_with(&c.url))).map(|l| l.dav("DELETE", &h, "0", "text/calendar", None)) { self.s.error = e; return; } }
        }
        self.read();
    }
    fn read(&mut self) {
        let today = super::shell::now().day;
        let (from, to) = (today.add(-45), today.add(400));
        let mut o = vec![];
        if let Some(l) = &self.l {
            for c in l.cals.iter().filter(|c| c.on) {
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
        self.s = State { user: self.l.as_ref().map(|l| l.user.clone()).unwrap_or_default(), cals: self.l.as_ref().map(|l| l.cals.clone()).unwrap_or_default(), events: o, error: std::mem::take(&mut self.s.error), feeds: names };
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
