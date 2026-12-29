//! Twitch : chaînes suivies en direct. La personne tape un code sur twitch.tv, AyBar ne voit jamais son mot de passe.
//! Jetons : voir `secret`. Une seule autorisation demandée : lire les chaînes suivies.
use super::{ai::unix, http, secret, wall};
use crate::core::twitch::{chans, lives, Chan, Live};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::mpsc::*;
use std::time::Duration;

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum Status { #[default] Off, /// Le code est affiché, on attend qu'il soit tapé.
    Code, Ready }
#[derive(Clone, Default, PartialEq, Debug)]
pub struct State { pub status: Status, pub code: String, pub page: String, pub user: String, pub error: String, /// Une première liste a été lue.
    pub read: bool, pub live: Vec<Live>, /// Toutes les chaînes suivies, relues toutes les six heures.
    pub all: Vec<Chan> }
pub enum Ask { Login, Logout, /// Relire ; les chaînes prioritaires, pour leur image même hors ligne.
    Read(Vec<String>) }
type Px = Option<(u32, u32, Vec<u8>)>;
pub enum Out { State(State), Face(String, Px) }

#[derive(Clone, Default, Serialize, Deserialize)]
struct Keys { access: String, refresh: String, #[serde(default)] id: String, #[serde(default)] user: String }
struct Wait { device: String, until: i64, every: u64 }
/// Clé de l'image d'une chaîne dans `App::crests`.
pub fn face(id: &str) -> String { format!("twitch:{id}") }
/// `AYBAR_TWITCH` remplace Twitch pendant les essais.
fn at(host: &str, path: &str) -> String { std::env::var("AYBAR_TWITCH").ok().filter(|u| u.starts_with("http://127.0.0.1:")).map(|u| format!("{u}{path}")).unwrap_or(format!("https://{host}{path}")) }
fn post(path: &str, body: &str) -> Option<(u32, Value)> { http::url("POST", &at("id.twitch.tv", path), "Content-Type: application/x-www-form-urlencoded", Some(body)).map(|(c, b)| (c, serde_json::from_slice(&b).unwrap_or_default())) }

struct Link { client: String, k: Option<Keys>, s: State, wait: Option<Wait>, checked: i64, had: Vec<String>, listed: i64, top: Vec<String> }
impl Link {
    fn off(&mut self, error: &str) { (self.k, self.wait) = (None, None); secret::forget("twitch"); self.s = State { error: error.into(), ..Default::default() }; }
    fn login(&mut self) {
        let Some((200, v)) = post("/oauth2/device", &format!("client_id={}&scopes=user%3Aread%3Afollows", self.client)) else { self.s.error = "Twitch ne répond pas. Réessaie dans un instant.".into(); return };
        let s = |k: &str| v[k].as_str().unwrap_or("").to_string();
        let page = s("verification_uri");
        // seule une page de Twitch est ouverte dans le navigateur
        if !page.starts_with("https://www.twitch.tv/") { self.s.error = "Réponse inattendue de Twitch.".into(); return; }
        self.wait = Some(Wait { device: s("device_code"), until: unix() + v["expires_in"].as_i64().unwrap_or(1800), every: v["interval"].as_u64().unwrap_or(5).max(1) });
        self.s = State { status: Status::Code, code: s("user_code"), page, ..Default::default() };
    }
    fn tokens(&mut self, v: &Value) -> bool {
        let (Some(a), Some(r)) = (v["access_token"].as_str(), v["refresh_token"].as_str()) else { return false };
        let k = self.k.get_or_insert_default();
        (k.access, k.refresh) = (a.into(), r.into());
        secret::write("twitch", k);
        true
    }
    /// Le code a-t-il été tapé ?
    fn poll(&mut self) {
        let Some(w) = &self.wait else { return };
        if unix() > w.until { self.off("Le code a expiré."); return; }
        let Some((c, v)) = post("/oauth2/token", &format!("client_id={}&scopes=user%3Aread%3Afollows&device_code={}&grant_type=urn%3Aietf%3Aparams%3Aoauth%3Agrant-type%3Adevice_code", self.client, http::enc(&w.device))) else { return };
        if c == 200 && self.tokens(&v) { self.wait = None; self.listed = 0; self.read(); }
        else if !v["message"].as_str().is_some_and(|m| m.contains("pending")) { self.off("Twitch a refusé la connexion."); }
    }
    /// Un jeton ne sert qu'une fois : le nouveau est gardé tout de suite. Faux : la personne doit se reconnecter.
    fn renew(&mut self) -> bool {
        let Some(k) = &self.k else { return false };
        match post("/oauth2/token", &format!("client_id={}&grant_type=refresh_token&refresh_token={}", self.client, http::enc(&k.refresh))) {
            Some((200, v)) => self.tokens(&v),
            Some((400 | 401, _)) => { self.off("Twitch te demande de te reconnecter."); false }
            _ => false,
        }
    }
    /// Twitch exige cette vérification au démarrage, puis chaque heure.
    fn check(&mut self) -> bool {
        for turn in 0..2 {
            let Some(k) = &mut self.k else { return false };
            match http::url("GET", &at("id.twitch.tv", "/oauth2/validate"), &format!("Authorization: OAuth {}", k.access), None) {
                Some((200, b)) => {
                    let v: Value = serde_json::from_slice(&b).unwrap_or_default();
                    (k.id, k.user) = (v["user_id"].as_str().unwrap_or("").into(), v["login"].as_str().unwrap_or("").into());
                    self.checked = unix();
                    return !k.id.is_empty();
                }
                Some((401, _)) if turn == 0 => if !self.renew() { return false; },
                _ => return false,
            }
        }
        false
    }
    fn get(&self, path: &str) -> Option<(u32, Value)> {
        let k = self.k.as_ref()?;
        http::url("GET", &at("api.twitch.tv", path), &format!("Authorization: Bearer {}\r\nClient-Id: {}", k.access, self.client), None).map(|(c, b)| (c, serde_json::from_slice(&b).unwrap_or_default()))
    }
    fn read(&mut self) {
        if self.k.is_none() || self.wait.is_some() { return; }
        if unix() - self.checked > 3600 && !self.check() { return; }
        let path = format!("/helix/streams/followed?first=100&user_id={}", self.k.as_ref().map_or("", |k| &k.id));
        let mut a = self.get(&path);
        if a.as_ref().is_some_and(|a| a.0 == 401) { if !self.renew() { return; } a = self.get(&path); }
        // pas de réseau : la dernière liste reste
        if let Some((200, v)) = a { self.s = State { status: Status::Ready, user: self.k.as_ref().map(|k| k.user.clone()).unwrap_or_default(), read: true, live: lives(&v), all: std::mem::take(&mut self.s.all), ..Default::default() }; }
        self.list();
    }
    /// Cent chaînes par demande.
    fn list(&mut self) {
        if !self.s.read || unix() - self.listed < 6 * 3600 { return; }
        let (mut l, mut after) = (vec![], String::new());
        for _ in 0..20 {
            let Some((200, v)) = self.get(&format!("/helix/channels/followed?first=100&user_id={}{after}", self.k.as_ref().map_or("", |k| &k.id))) else { return };
            l.extend(chans(&v));
            match v["pagination"]["cursor"].as_str().filter(|c| !c.is_empty()) { Some(c) => after = format!("&after={}", http::enc(c)), None => break }
        }
        (self.s.all, self.listed) = (l, unix());
    }
    /// Images des chaînes en direct pas encore lues.
    fn faces(&mut self, out: &dyn Fn(Out)) {
        let mut l: Vec<String> = self.top.iter().filter(|_| self.s.read).cloned().chain(self.s.live.iter().map(|x| x.id.clone())).filter(|i| !self.had.contains(i)).take(60).collect();
        l.sort();
        l.dedup();
        if l.is_empty() { return; }
        self.had.extend(l.iter().cloned());
        let Some((200, v)) = self.get(&format!("/helix/users?{}", l.iter().map(|i| format!("id={}", http::enc(i))).collect::<Vec<_>>().join("&"))) else { return };
        for u in v["data"].as_array().into_iter().flatten() {
            let (Some(id), Some(p)) = (u["id"].as_str(), u["profile_image_url"].as_str()) else { continue };
            out(Out::Face(face(id), http::url("GET", p, "", None).filter(|r| r.0 == 200).and_then(|r| wall::decode(&r.1, 64))));
        }
    }
}
/// Fil à part. N'interroge Twitch que si on le lui demande, ou pendant l'attente du code.
pub fn run(client: String, rx: Receiver<Ask>, out: impl Fn(Out)) {
    if client.is_empty() { return; }
    let k: Option<Keys> = secret::read("twitch");
    let s = State { status: if k.is_some() { Status::Ready } else { Status::Off }, user: k.as_ref().map(|k| k.user.clone()).unwrap_or_default(), ..Default::default() };
    let mut l = Link { client, k, s, wait: None, checked: 0, had: vec![], listed: 0, top: vec![] };
    out(Out::State(l.s.clone()));
    loop {
        let was = l.s.clone();
        let next = match &l.wait { Some(w) => rx.recv_timeout(Duration::from_secs(w.every)), None => rx.recv().map_err(|_| RecvTimeoutError::Disconnected) };
        match next {
            Ok(Ask::Login) => l.login(),
            Ok(Ask::Logout) => l.off(""),
            Ok(Ask::Read(top)) => { l.top = top; l.read(); }
            Err(RecvTimeoutError::Timeout) => l.poll(),
            Err(RecvTimeoutError::Disconnected) => return,
        }
        if l.s != was { out(Out::State(l.s.clone())); }
        l.faces(&out);
    }
}
