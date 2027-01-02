//! Vocal Discord par la connexion officielle : l'app Discord ouverte écoute sur un tube nommé de ce PC. Avec l'app d'AyBar
//! (`core::ids`), un clic suffit, sans code secret ; sinon la personne crée la sienne et colle ses deux codes. Discord demande
//! « Autoriser » une fois. Codes et jetons : voir `secret`.
use super::{http, secret, wall};
use crate::core::config::Room;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::fs::File;
use std::io::{Read, Write};
use std::os::windows::io::AsRawHandle;
use std::sync::mpsc::*;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::HANDLE;
use windows::Win32::System::Pipes::PeekNamedPipe;

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum Status { /// Aucun code enregistré.
    #[default] Off, /// Discord est fermé : nouvel essai toutes les 10 s.
    Closed, Connecting, /// « Autoriser » est affiché dans Discord.
    Authorizing, Ready, Error }
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Member { pub id: String, pub name: String, /// Clé de son image dans `App::crests`.
    pub face: String, pub mute: bool, pub deaf: bool, pub talks: bool, /// 0 à 200, réglé pour soi seulement.
    pub volume: f32, pub me: bool }
#[derive(Clone, Default, PartialEq, Debug)]
pub struct State { pub status: Status, pub error: String, pub user: String, /// Salon et serveur.
    pub channel: Option<(String, String)>, pub members: Vec<Member>, pub mute: bool, pub deaf: bool, /// Salon d'un serveur où on est : à retenir.
    pub room: Option<Room>, /// Personnes dans le salon retenu quand on n'y est pas. `None` : pas encore lu.
    pub there: Option<Vec<Member>>, /// Messages reçus depuis qu'AyBar tourne, gardés en mémoire seulement ; lecture permise, demandée, ou refusée.
    pub inbox: Vec<Note>, pub notes: bool, pub asking: bool, pub refused: bool }
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Note { pub channel: String, pub who: String, /// Salon ; vide : message privé.
    pub place: String, pub guild: String, pub text: String, pub face: String, pub at: i64 }
/// Une notification de Discord : « Messi (#général) » et son texte.
fn note(d: &Value, now: i64) -> Option<(Note, Option<String>)> {
    let title = d["title"].as_str().unwrap_or("");
    let (who, place) = title.rsplit_once(" (").map_or((title, ""), |(a, b)| (a, b.trim_end_matches(')')));
    let u = &d["message"]["author"];
    let face = u["id"].as_str().zip(u["avatar"].as_str()).map(|(i, a)| format!("{i}/{a}"));
    let who = if who.is_empty() { u["global_name"].as_str().or(u["username"].as_str()).unwrap_or("?") } else { who };
    let text = d["body"].as_str().filter(|s| !s.trim().is_empty()).or(d["message"]["content"].as_str()).unwrap_or("").trim();
    Some((Note { channel: d["channel_id"].as_str()?.into(), who: who.into(), place: place.into(), guild: String::new(), text: if text.is_empty() { "Image ou fichier".into() } else { text.chars().take(600).collect() }, face: face.clone().unwrap_or_default(), at: now }, face))
}
#[derive(Clone, PartialEq, Debug)]
pub enum Ask { /// Numéro de l'app et son code secret ; vide : app d'AyBar.
    Login(String, String), Logout, Retry, Mute(bool), Deaf(bool), Leave, Volume(String, f32), /// Salon à surveiller de loin ; y entrer.
    Follow(String), Join(String), /// Demander à lire les notifications ; ouvrir ce salon dans Discord ; messages lus (vide : tous).
    Notes, Show(String), Read(String) }
pub enum Out { State(State), Face(String, Option<(u32, u32, Vec<u8>)>) }

#[derive(Clone, Default, Serialize, Deserialize)]
struct Creds { id: String, secret: String, #[serde(default)] access: String, #[serde(default)] refresh: String, #[serde(default)] expires: i64, /// La personne a accepté que ses notifications soient lues.
    #[serde(default)] notes: bool }
enum Fail { /// Discord s'est fermé.
    Gone, Code(i64, String) }

/// Trame : opération, longueur, JSON. Jamais bloquant : on regarde s'il y a quelque chose avant de lire.
struct Rpc { f: File, buf: Vec<u8>, n: u64, events: Vec<(String, Value)> }
fn frame(op: u32, v: &Value) -> Vec<u8> { let b = v.to_string().into_bytes(); [&op.to_le_bytes()[..], &(b.len() as u32).to_le_bytes(), &b].concat() }
/// Première trame complète du tampon.
fn unframe(b: &mut Vec<u8>) -> Option<(u32, Value)> {
    let n = |i: usize| b.get(i..i + 4).map(|x| u32::from_le_bytes([x[0], x[1], x[2], x[3]]));
    let (op, len) = (n(0)?, n(4)? as usize);
    let v = serde_json::from_slice(b.get(8..8 + len)?).unwrap_or_default();
    b.drain(..8 + len);
    Some((op, v))
}
impl Rpc {
    fn open(id: &str) -> Result<Rpc, Fail> {
        // Discord, PTB et Canary ouverts ensemble prennent 0, 1, 2…
        let f = (0..10).find_map(|i| File::options().read(true).write(true).open(format!(r"\\.\pipe\discord-ipc-{i}")).ok()).ok_or(Fail::Gone)?;
        let mut r = Rpc { f, buf: vec![], n: 0, events: vec![] };
        r.send(0, &json!({ "v": 1, "client_id": id }))?;
        Ok(r)
    }
    /// Discord fait attendre la troisième connexion en trente secondes : couper avant ne ferait que rallonger l'attente.
    fn ready(&mut self) -> Result<(), Fail> { self.wait(45, |r| r.events.iter().position(|e| e.0 == "READY").map(|i| { r.events.remove(i); })) }
    fn send(&mut self, op: u32, v: &Value) -> Result<(), Fail> { self.f.write_all(&frame(op, v)).map_err(|_| Fail::Gone) }
    fn poll(&mut self) -> Result<Option<Value>, Fail> {
        let mut n = 0;
        unsafe { PeekNamedPipe(HANDLE(self.f.as_raw_handle()), None, 0, None, Some(&mut n), None) }.map_err(|_| Fail::Gone)?;
        if n > 0 { let at = self.buf.len(); self.buf.resize(at + n as usize, 0); let k = self.f.read(&mut self.buf[at..]).map_err(|_| Fail::Gone)?; self.buf.truncate(at + k); }
        while let Some((op, v)) = unframe(&mut self.buf) {
            match op {
                3 => self.send(4, &v)?,
                2 => return Err(Fail::Code(v["code"].as_i64().unwrap_or(0), v["message"].as_str().unwrap_or("").into())),
                _ if v["cmd"] == "DISPATCH" => self.events.push((v["evt"].as_str().unwrap_or("").into(), v["data"].clone())),
                _ => return Ok(Some(v)),
            }
        }
        Ok(None)
    }
    fn wait<T>(&mut self, secs: u64, mut done: impl FnMut(&mut Rpc) -> Option<T>) -> Result<T, Fail> {
        let end = Instant::now() + Duration::from_secs(secs);
        loop {
            self.poll()?;
            if let Some(t) = done(self) { return Ok(t); }
            if Instant::now() > end { return Err(mute("READY")); }
            std::thread::sleep(Duration::from_millis(15));
        }
    }
    fn ask(&mut self, cmd: &str, args: Value, evt: Option<&str>) -> Result<Value, Fail> {
        self.n += 1;
        let nonce = self.n.to_string();
        let mut v = json!({ "cmd": cmd, "args": args, "nonce": nonce });
        if let Some(e) = evt { v["evt"] = e.into(); }
        self.send(1, &v)?;
        let end = Instant::now() + Duration::from_secs(if cmd == "AUTHORIZE" { 120 } else { 10 });
        while Instant::now() < end {
            match self.poll()? {
                Some(v) if v["nonce"] == nonce.as_str() => return if v["evt"] == "ERROR" { Err(Fail::Code(v["data"]["code"].as_i64().unwrap_or(0), v["data"]["message"].as_str().unwrap_or("erreur").into())) } else { Ok(v["data"].clone()) },
                Some(_) => {}
                None => std::thread::sleep(Duration::from_millis(15)),
            }
        }
        Err(mute(cmd))
    }
}
/// Discord ne répond plus : comme s'il était fermé, AyBar se reconnecte tout seul.
fn mute(cmd: &str) -> Fail { super::log(&format!("Discord : pas de réponse à {cmd}")); Fail::Gone }
/// Un refus laisse essayer autrement ; un silence, non.
fn heard(r: Result<Value, Fail>) -> Result<Option<Value>, Fail> { match r { Ok(v) => Ok(Some(v)), Err(Fail::Gone) => Err(Fail::Gone), Err(_) => Ok(None) } }

const CHANNEL: [&str; 5] = ["VOICE_STATE_CREATE", "VOICE_STATE_UPDATE", "VOICE_STATE_DELETE", "SPEAKING_START", "SPEAKING_STOP"];
const NO_ACCESS: &str = "Discord doit être connecté avec le compte qui a créé l'app.";
const NOT_INVITED: &str = "Ton compte Discord n'est pas encore invité. Demande à la personne qui t'a donné AyBar.";
fn why(f: Fail) -> (Status, String) {
    match f {
        Fail::Gone => (Status::Closed, String::new()),
        Fail::Code(4000, _) => (Status::Error, "Client ID invalide : recopie-le.".into()),
        Fail::Code(4006 | 4008, _) => (Status::Error, NO_ACCESS.into()),
        Fail::Code(_, m) => { let l = m.to_lowercase(); (Status::Error, if ["denied", "cancel", "reject"].iter().any(|w| l.contains(w)) { "Refusé dans Discord. Réessaie, puis clique sur « Autoriser ».".into() } else if ["scope", "whitelist", "not allowed"].iter().any(|w| l.contains(w)) { NO_ACCESS.into() } else { format!("Discord : {m}") }) }
    }
}
fn member(v: &Value, me: &str, old: &[Member]) -> Option<(Member, Option<String>)> {
    let (u, s) = (&v["user"], &v["voice_state"]);
    let id = u["id"].as_str()?;
    let on = |a: &str, b: &str| s[a] == true || s[b] == true;
    let face = u["avatar"].as_str().map(|a| format!("{id}/{a}"));
    Some((Member { id: id.into(), name: [&v["nick"], &u["global_name"], &u["username"]].iter().find_map(|x| x.as_str().filter(|s| !s.is_empty())).unwrap_or("?").into(), face: face.clone().unwrap_or_default(),
        mute: on("mute", "self_mute"), deaf: on("deaf", "self_deaf"), talks: old.iter().any(|m| m.id == id && m.talks), volume: v["volume"].as_f64().unwrap_or(100.) as f32, me: id == me }, face))
}

struct Link { c: Option<Creds>, rpc: Option<Rpc>, s: State, me: String, chan: String, faces: Vec<String>, had: Vec<String>, follow: String, look: Instant, guilds: std::collections::HashMap<String, String> }
impl Link {
    /// `AYBAR_DISCORD` remplace le site de Discord pendant les essais.
    fn token(&mut self, form: &str) -> Result<(), Fail> {
        let c = self.c.as_mut().ok_or(Fail::Gone)?;
        let body = format!("client_id={}{}&{form}", http::enc(&c.id), if c.secret.is_empty() { String::new() } else { format!("&client_secret={}", http::enc(&c.secret)) });
        let (code, b) = http::url("POST", &std::env::var("AYBAR_DISCORD").ok().filter(|u| u.starts_with("http://127.0.0.1:")).unwrap_or("https://discord.com/api/oauth2/token".into()), "Content-Type: application/x-www-form-urlencoded\r\nUser-Agent: AyBar", Some(&body)).ok_or(Fail::Code(0, "pas de connexion à discord.com".into()))?;
        let v: Value = serde_json::from_slice(&b).unwrap_or_default();
        let Some(t) = v["access_token"].as_str() else { return Err(Fail::Code(0, if code == 401 || v["error"] == "invalid_client" { "Client Secret invalide, recopie-le (OAuth2, puis Reset Secret)".into() } else { v["error_description"].as_str().or(v["error"].as_str()).unwrap_or("connexion refusée").into() })); };
        c.access = t.into();
        if let Some(r) = v["refresh_token"].as_str() { c.refresh = r.into(); }
        c.expires = super::ai::unix() + v["expires_in"].as_i64().unwrap_or(3600);
        secret::write("discord", c);
        Ok(())
    }
    /// « Autoriser » dans Discord, puis les jetons. `notes` : lire aussi les notifications.
    fn authorize(&mut self, r: &mut Rpc, notes: bool) -> Result<(), Fail> {
        let c = self.c.clone().ok_or(Fail::Gone)?;
        let mut q = json!({ "client_id": c.id, "scopes": ["rpc", "rpc.voice.read", "rpc.voice.write", "identify"] });
        if notes { q["scopes"].as_array_mut().unwrap().push("rpc.notifications.read".into()); }
        let word = if c.secret.is_empty() { super::secret::pkce() } else { None };
        if let Some((_, mark)) = &word { q["code_challenge"] = mark.as_str().into(); q["code_challenge_method"] = "S256".into(); }
        let v = r.ask("AUTHORIZE", q, None)?;
        let code = format!("grant_type=authorization_code&code={}{}", http::enc(v["code"].as_str().unwrap_or("")), word.map(|w| format!("&code_verifier={}", w.0)).unwrap_or_default());
        // l'adresse de retour n'est exigée que pour certaines apps
        if self.token(&code).is_err() { self.token(&format!("{code}&redirect_uri=http%3A%2F%2Flocalhost"))?; }
        Ok(())
    }
    fn connect(&mut self, ask: bool, show: &dyn Fn(&State)) -> Result<(), Fail> {
        let c = self.c.clone().ok_or(Fail::Gone)?;
        let mut r = Rpc::open(&c.id)?;
        self.s.status = Status::Connecting;
        show(&self.s);
        r.ready()?;
        let mut auth = None;
        if c.expires > super::ai::unix() + 60 { auth = heard(self.sign(&mut r))?; }
        if auth.is_none() && !c.refresh.is_empty() && self.token(&format!("grant_type=refresh_token&refresh_token={}", http::enc(&c.refresh))).is_ok() {
            auth = heard(self.sign(&mut r))?;
        }
        if auth.is_none() {
            if !ask { return Err(Fail::Code(0, "la connexion a expiré, clique sur Réessayer".into())); }
            self.s.status = Status::Authorizing;
            show(&self.s);
            self.authorize(&mut r, c.notes)?;
            auth = Some(self.sign(&mut r)?);
        }
        self.enter(r, auth.unwrap_or_default())
    }
    fn sign(&self, r: &mut Rpc) -> Result<Value, Fail> { r.ask("AUTHENTICATE", json!({ "access_token": self.c.as_ref().map(|c| c.access.clone()) }), None) }
    /// Connexion acceptée : le vocal, et les notifications si elles sont permises.
    fn enter(&mut self, mut r: Rpc, auth: Value) -> Result<(), Fail> {
        let u = auth["user"].clone();
        self.me = u["id"].as_str().unwrap_or("").into();
        self.s.user = u["global_name"].as_str().or(u["username"].as_str()).unwrap_or("").into();
        for e in ["VOICE_CHANNEL_SELECT", "VOICE_SETTINGS_UPDATE"] { r.ask("SUBSCRIBE", json!({}), Some(e))?; }
        // refusé, ou permission retirée depuis : le vocal marche quand même
        self.s.notes = false;
        if self.c.as_ref().is_some_and(|c| c.notes) {
            match r.ask("SUBSCRIBE", json!({}), Some("NOTIFICATION_CREATE")) { Ok(_) => self.s.notes = true, Err(Fail::Gone) => return Err(Fail::Gone), Err(Fail::Code(c, m)) => super::log(&format!("Discord : lecture des messages refusée ({c} {m})")) }
        }
        let v = r.ask("GET_VOICE_SETTINGS", json!({}), None)?;
        (self.s.mute, self.s.deaf) = (v["mute"] == true, v["deaf"] == true);
        let ch = r.ask("GET_SELECTED_VOICE_CHANNEL", json!({}), None)?;
        self.rpc = Some(r);
        self.channel(&ch)?;
        (self.s.status, self.s.error) = (Status::Ready, String::new());
        super::log("Discord : vocal relié");
        Ok(())
    }
    fn ask(&mut self, cmd: &str, args: Value, evt: Option<&str>) -> Result<Value, Fail> { self.rpc.as_mut().ok_or(Fail::Gone)?.ask(cmd, args, evt) }
    fn channel(&mut self, ch: &Value) -> Result<(), Fail> {
        let old = std::mem::take(&mut self.chan);
        if !old.is_empty() { for e in CHANNEL { let _ = self.ask("UNSUBSCRIBE", json!({ "channel_id": old }), Some(e)); } }
        (self.s.channel, self.s.members, self.s.room, self.s.there) = (None, vec![], None, None);
        self.look = Instant::now();
        let Some(id) = ch["id"].as_str() else { return Ok(()) };
        let guild = match ch["guild_id"].as_str() { Some(g) => self.ask("GET_GUILD", json!({ "guild_id": g }), None).ok().and_then(|g| g["name"].as_str().map(String::from)).unwrap_or_default(), None => String::new() };
        for e in CHANNEL { self.ask("SUBSCRIBE", json!({ "channel_id": id }), Some(e))?; }
        self.chan = id.into();
        self.s.channel = Some((ch["name"].as_str().filter(|n| !n.is_empty()).unwrap_or("Appel privé").into(), guild));
        if let (true, Some((name, guild))) = (ch["guild_id"].is_string(), &self.s.channel) { self.s.room = Some(Room { id: id.into(), name: name.clone(), guild: guild.clone() }); self.follow = id.into(); }
        for v in ch["voice_states"].as_array().into_iter().flatten() { self.upsert(v); }
        Ok(())
    }
    fn upsert(&mut self, v: &Value) {
        let Some((m, face)) = member(v, &self.me, &self.s.members) else { return };
        if let Some(f) = face { if !self.had.contains(&f) { self.had.push(f.clone()); self.faces.push(f); } }
        match self.s.members.iter_mut().find(|x| x.id == m.id) { Some(x) => *x = m, None => self.s.members.push(m) }
    }
    /// Serveur d'un salon, demandé une fois par salon. Vide si Discord ne répond pas.
    fn guild_of(&mut self, channel: &str) -> String {
        if let Some(g) = self.guilds.get(channel) { return g.clone(); }
        let id = self.ask("GET_CHANNEL", json!({ "channel_id": channel }), None).ok().and_then(|c| c["guild_id"].as_str().map(String::from));
        let name = id.and_then(|g| self.ask("GET_GUILD", json!({ "guild_id": g }), None).ok()).and_then(|g| g["name"].as_str().map(String::from));
        if let Some(n) = &name { self.guilds.insert(channel.into(), n.clone()); }
        name.unwrap_or_default()
    }
    fn events(&mut self) -> Result<(), Fail> {
        let Some(r) = &mut self.rpc else { return Ok(()) };
        r.poll()?;
        for (e, d) in std::mem::take(&mut r.events) {
            match e.as_str() {
                "VOICE_SETTINGS_UPDATE" => (self.s.mute, self.s.deaf) = (d["mute"] == true, d["deaf"] == true),
                "VOICE_CHANNEL_SELECT" => match d["channel_id"].as_str() {
                    Some(c) if c == self.chan => {}
                    Some(c) => { let v = self.ask("GET_CHANNEL", json!({ "channel_id": c }), None)?; self.channel(&v)?; }
                    None => self.channel(&Value::Null)?,
                },
                "NOTIFICATION_CREATE" => if let Some((mut n, face)) = note(&d, super::ai::unix()) {
                    if !n.place.is_empty() { n.guild = self.guild_of(&n.channel); }
                    if let Some(f) = face { if !self.had.contains(&f) { self.had.push(f.clone()); self.faces.push(f); } }
                    self.s.inbox.push(n);
                    let k = self.s.inbox.len().saturating_sub(40);
                    self.s.inbox.drain(..k);
                },
                _ if self.chan.is_empty() => {}
                "VOICE_STATE_CREATE" | "VOICE_STATE_UPDATE" => self.upsert(&d),
                "VOICE_STATE_DELETE" => self.s.members.retain(|m| d["user"]["id"] != m.id.as_str()),
                "SPEAKING_START" | "SPEAKING_STOP" => { if let Some(m) = self.s.members.iter_mut().find(|m| d["user_id"] == m.id.as_str()) { m.talks = e == "SPEAKING_START"; } }
                _ => {}
            }
        }
        Ok(())
    }
    /// Qui est dans le salon retenu, sans y entrer : relu toutes les dix secondes.
    fn there(&mut self) -> Result<(), Fail> {
        if self.follow.is_empty() || !self.chan.is_empty() || self.look > Instant::now() { return Ok(()); }
        self.look = Instant::now() + Duration::from_secs(10);
        let v = match self.ask("GET_CHANNEL", json!({ "channel_id": self.follow }), None) {
            Ok(v) => v,
            Err(Fail::Gone) => return Err(Fail::Gone),
            // salon supprimé, ou serveur quitté
            Err(Fail::Code(c, m)) => { super::log(&format!("Discord : salon retenu illisible ({c} {m})")); self.follow.clear(); self.s.there = None; return Ok(()); }
        };
        let l: Vec<_> = v["voice_states"].as_array().into_iter().flatten().filter_map(|v| member(v, &self.me, &[])).collect();
        for f in l.iter().filter_map(|x| x.1.clone()) { if !self.had.contains(&f) { self.had.push(f.clone()); self.faces.push(f); } }
        self.s.there = Some(l.into_iter().map(|x| x.0).filter(|m| !m.me).collect());
        Ok(())
    }
    fn drop(&mut self, (status, error): (Status, String)) { self.rpc = None; self.chan.clear(); self.s = State { status, error, inbox: std::mem::take(&mut self.s.inbox), ..Default::default() }; }
    fn act(&mut self, a: Ask, show: &dyn Fn(&State)) -> Result<(), Fail> {
        match a {
            Ask::Login(id, secret) => { self.drop((Status::Connecting, String::new())); let c = Creds { id, secret, ..Default::default() }; secret::write("discord", &c); self.c = Some(c); self.connect(true, show)?; }
            // clics empilés pendant l'attente : une connexion qui marche n'est pas coupée
            Ask::Retry if self.rpc.is_some() => {}
            Ask::Retry => { self.drop((Status::Connecting, String::new())); self.connect(true, show)?; }
            Ask::Logout => { self.c = None; secret::forget("discord"); self.drop((Status::Off, String::new())); self.s.inbox.clear(); }
            Ask::Mute(m) => { let v = self.ask("SET_VOICE_SETTINGS", if m { json!({ "mute": true }) } else { json!({ "mute": false, "deaf": false }) }, None)?; (self.s.mute, self.s.deaf) = (v["mute"] == true, v["deaf"] == true); }
            Ask::Deaf(d) => { let v = self.ask("SET_VOICE_SETTINGS", json!({ "deaf": d }), None)?; (self.s.mute, self.s.deaf) = (v["mute"] == true, v["deaf"] == true); }
            Ask::Leave => { self.ask("SELECT_VOICE_CHANNEL", json!({ "channel_id": null }), None)?; self.channel(&Value::Null)?; }
            Ask::Notes => {
                let Some(c) = self.c.clone().filter(|_| self.rpc.is_some() && !self.s.notes) else { return Ok(()) };
                (self.s.asking, self.s.refused) = (true, false);
                show(&self.s);
                // cette demande n'est acceptée que sur une connexion neuve ; le vocal reprend sur la même
                self.rpc = None;
                self.chan.clear();
                let mut r = Rpc::open(&c.id)?;
                r.ready()?;
                let got = self.authorize(&mut r, true);
                self.s.asking = false;
                match got {
                    Ok(()) => if let Some(c) = &mut self.c { c.notes = true; secret::write("discord", c); },
                    Err(f) => {
                        super::log(&format!("Discord : notifications refusées ({})", if let Fail::Code(c, m) = &f { format!("{c} {m}") } else { "fermé".into() }));
                        secret::write("discord", &c);
                        self.c = Some(c);
                        self.s.refused = true;
                    }
                }
                let auth = self.sign(&mut r)?;
                self.enter(r, auth)?;
            }
            Ask::Show(id) => { self.s.inbox.retain(|n| n.channel != id); self.ask("SELECT_TEXT_CHANNEL", json!({ "channel_id": id, "timeout": 5 }), None)?; }
            Ask::Read(id) => self.s.inbox.retain(|n| !id.is_empty() && n.channel != id),
            Ask::Follow(id) => { self.follow = id; self.look = Instant::now(); }
            Ask::Join(id) => { let v = self.ask("SELECT_VOICE_CHANNEL", json!({ "channel_id": id, "timeout": 8 }), None)?; if v["id"] != self.chan.as_str() { self.channel(&v)?; } }
            Ask::Volume(id, v) => { self.ask("SET_USER_VOICE_SETTINGS", json!({ "user_id": id, "volume": v.round() }), None)?; if let Some(m) = self.s.members.iter_mut().find(|m| m.id == id) { m.volume = v; } }
        }
        Ok(())
    }
}
/// Fil à part. S'arrête d'interroger dès que rien n'est relié.
pub fn run(rx: Receiver<Ask>, out: impl Fn(Out)) {
    let c: Option<Creds> = secret::read("discord");
    let mut l = Link { s: State { status: if c.is_some() { Status::Closed } else { Status::Off }, ..Default::default() }, c, rpc: None, me: String::new(), chan: String::new(), faces: vec![], had: vec![], follow: String::new(), look: Instant::now(), guilds: Default::default() };
    let show = |s: &State| out(Out::State(s.clone()));
    show(&l.s);
    let mut first = true;
    loop {
        let was = l.s.clone();
        let wait = if std::mem::take(&mut first) { 1500 } else if !l.chan.is_empty() { 120 } else if l.rpc.is_some() { 500 } else if l.s.status == Status::Closed { 10_000 } else if l.s.status == Status::Error && l.c.is_some() { 120_000 } else { 3_600_000 };
        let r = match rx.recv_timeout(Duration::from_millis(wait)) {
            Ok(a) => {
                let mut q = vec![a];
                q.extend(rx.try_iter());
                // curseur de volume : seule la dernière valeur compte
                let last = q.iter().rposition(|a| matches!(a, Ask::Volume(..)));
                let mut r = Ok(());
                for (i, a) in q.into_iter().enumerate() { if matches!(a, Ask::Volume(..)) && Some(i) != last { continue; } r = l.act(a, &show); if r.is_err() { break; } }
                r
            }
            Err(RecvTimeoutError::Disconnected) => return,
            Err(_) if l.rpc.is_some() => l.events().and_then(|_| l.there()),
            Err(_) if l.s.status == Status::Closed => l.connect(false, &show),
            // compte déconnecté puis reconnecté, ou PC allumé avant le Wi-Fi : nouvel essai, sans rien demander
            Err(_) if l.s.status == Status::Error && l.c.is_some() => l.connect(false, &|_| {}),
            Err(_) => Ok(()),
        };
        if let Err(f) = r { let mut w = if l.c.is_none() { (Status::Off, String::new()) } else { why(f) }; if w.1 == NO_ACCESS && l.c.as_ref().is_some_and(|c| c.secret.is_empty()) { w.1 = NOT_INVITED.into(); }
            if !w.1.is_empty() && w.1 != was.error { super::log(&format!("Discord : {}", w.1)); } l.drop(w); }
        if l.s != was { show(&l.s); }
        if let Some(f) = l.faces.pop() {
            let px = http::get("cdn.discordapp.com", &format!("/avatars/{f}.png?size=64"), "").filter(|r| r.0 == 200).and_then(|r| wall::decode(&r.1, 64));
            // pas reçue : redemandée au prochain message
            if px.is_none() { l.had.retain(|x| *x != f); }
            out(Out::Face(f, px));
        }
    }
}
/// Client ID : 15 à 22 chiffres.
pub fn valid(id: &str) -> bool { (15..=22).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_digit()) }
/// Faut-il annoncer qu'il y a du monde ? Une fois par rassemblement, jamais en quittant soi-même le salon.
pub fn gather(told: &mut bool, inside: bool, there: Option<&[Member]>) -> bool {
    if inside { *told = true; return false; }
    match there { None => false, Some([]) => { *told = false; false } Some(_) => !std::mem::replace(told, true) }
}
/// « Messi », « Messi et Xavi », « Messi, Xavi et 2 autres ».
pub fn names(l: &[Member]) -> String {
    match l { [] => String::new(), [a] => a.name.clone(), [a, b] => format!("{} et {}", a.name, b.name), [a, b, c] => format!("{}, {} et {}", a.name, b.name, c.name), [a, b, ..] => format!("{}, {} et {} autres", a.name, b.name, l.len() - 2) }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn trames() {
        let mut b = frame(1, &json!({ "a": "é" }));
        b.extend(&frame(3, &json!({}))[..6]);
        assert_eq!(unframe(&mut b), Some((1, json!({ "a": "é" }))));
        assert_eq!((unframe(&mut b), b.len()), (None, 6), "trame incomplète gardée");
    }
    #[test]
    fn notifications() {
        let n = note(&json!({ "channel_id": "5", "title": "Messi (#général)", "body": "on joue ?", "message": { "content": "x", "author": { "id": "7", "username": "leo", "avatar": "ab" } } }), 9).unwrap();
        assert_eq!((n.0.who.as_str(), n.0.place.as_str(), n.0.text.as_str(), n.1.as_deref()), ("Messi", "#général", "on joue ?", Some("7/ab")));
        let n = note(&json!({ "channel_id": "5", "title": "", "body": "", "message": { "content": "", "author": { "id": "7", "username": "leo", "avatar": null } } }), 9).unwrap().0;
        assert_eq!((n.who.as_str(), n.place.as_str(), n.text.as_str()), ("leo", "", "Image ou fichier"));
    }
    #[test]
    fn rassemblement() {
        let m = |n: &str| Member { name: n.into(), ..Default::default() };
        let (l, mut told) = ([m("Messi"), m("Xavi")], false);
        assert!(!gather(&mut told, false, None) && gather(&mut told, false, Some(&l)) && !gather(&mut told, false, Some(&l)), "une seule fois");
        assert!(!gather(&mut told, false, Some(&[])) && gather(&mut told, false, Some(&l[..1])), "le salon s'est vidé entre-temps");
        assert!(!gather(&mut told, true, None) && !gather(&mut told, false, None) && !gather(&mut told, false, Some(&l)), "on vient d'en sortir");
        assert_eq!((names(&l), names(&[m("a"), m("b"), m("c"), m("d")])), ("Messi et Xavi".into(), "a, b et 2 autres".into()));
    }
    #[test]
    fn personne() {
        let v = json!({ "nick": "", "user": { "id": "1", "global_name": "Léa", "username": "lea", "avatar": "x" }, "voice_state": { "self_mute": true }, "volume": 80 });
        let (m, f) = member(&v, "2", &[]).unwrap();
        assert_eq!((m.name.as_str(), m.mute, m.deaf, m.me, m.volume, f.as_deref()), ("Léa", true, false, false, 80., Some("1/x")));
    }
}
