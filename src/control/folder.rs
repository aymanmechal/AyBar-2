//! Panneau d'un dossier : déplacer une app à la souris, la ranger dans un sous-dossier, la sortir. Et Everything, gardé prêt pour la recherche.
use super::*;
use crate::app::{Lift, PUSH};
use crate::panels::{cell_at, cell_in};
use crate::sys::{everything, worker};

/// Remet l'élément `from` d'un dossier à sa nouvelle place.
fn put(pins: &mut Vec<Pin>, l: &Lift) -> bool {
    let Some(f) = config::find(pins, &l.folder) else { return false };
    if l.from >= f.apps.len() { return false; }
    if l.out {
        let p = f.apps.remove(l.from);
        return after(pins, &l.folder, p).is_none();
    }
    if let Some(i) = l.into {
        if i == l.from || !matches!(f.apps.get(i), Some(Pin::Folder(_))) { return false; }
        let p = f.apps.remove(l.from);
        if let Some(Pin::Folder(t)) = f.apps.get_mut(i - (i > l.from) as usize) { t.apps.push(p); }
        return true;
    }
    if l.to == l.from { return false; }
    let p = f.apps.remove(l.from);
    f.apps.insert(l.to.min(f.apps.len()), p);
    true
}
/// Pose `p` juste après le dossier `id`, là où il est. Rend `p` si le dossier est introuvable.
fn after(l: &mut Vec<Pin>, id: &str, mut p: Pin) -> Option<Pin> {
    if let Some(i) = l.iter().position(|x| matches!(x, Pin::Folder(f) if f.id == id)) { l.insert(i + 1, p); return None; }
    for x in l { if let Pin::Folder(f) = x { p = after(&mut f.apps, id, p)?; } }
    Some(p)
}
/// Met l'app `key` dans ce nouveau dossier, qui prend sa place, où qu'elle soit. Faux : elle n'est pas épinglée.
fn wrap(l: &mut [Pin], key: &str, new: &mut Option<Folder>) -> bool {
    for x in l {
        match x {
            Pin::App(a) if apps::key_of(&a.path) == key => {
                let Some(mut f) = new.take() else { return false };
                f.apps.insert(0, x.clone());
                *x = Pin::Folder(f);
                return true;
            }
            Pin::Folder(f) => if wrap(&mut f.apps, key, new) { return true; }
            _ => {}
        }
    }
    false
}
/// Défait un dossier : son contenu prend sa place.
fn unwrap(l: &mut Vec<Pin>, id: &str) -> bool {
    if let Some(i) = l.iter().position(|x| matches!(x, Pin::Folder(f) if f.id == id)) {
        if let Pin::Folder(f) = l.remove(i) { l.splice(i..i, f.apps); }
        return true;
    }
    l.iter_mut().any(|x| if let Pin::Folder(f) = x { unwrap(&mut f.apps, id) } else { false })
}
/// Ce que vise la souris : l'app ou le dossier sous elle, ou la place libre voulue. Le milieu d'une case range, ses bords écartent.
fn aim(l: &Lift, apps: &[Pin], p: (f32, f32), w: f32) -> (Option<usize>, usize) {
    let Some(s) = cell_at(p, w, apps.len()).filter(|s| *s != l.to) else { return (None, l.to) };
    let k = s - (s > l.to) as usize;
    let i = k + (k >= l.from) as usize;
    let b = cell_in(s, w);
    if matches!(apps[l.from], Pin::App(_)) && b.pad(b.w * 0.18, b.h * 0.08).has(p) { return (Some(i), l.to); }
    let past = p.0 > b.cx() || p.1 > b.bottom() + 4.;
    (None, if past { s + (s < l.to) as usize } else { s - (s > l.to) as usize })
}

impl Core {
    /// Appui sur une case du dossier ouvert : elle suivra la souris si elle bouge.
    pub(super) fn lift(&mut self, h: isize, act: &Act, m: (f32, f32)) {
        self.a.lift = None;
        if !matches!(act, Act::Run(_) | Act::Open(Panel::Folder(_))) { return; }
        let Some(Pop { p: Panel::Folder(id), v, .. }) = &self.pop else { return };
        if v.h.0 as isize != h { return; }
        let (id, m) = (id.clone(), (m.0 - M, m.1 - M));
        let w = crate::panels::width(&Panel::Folder(id.clone()), &self.a);
        let n = config::find(&mut self.a.cfg.pins, &id).map_or(0, |f| f.apps.len());
        if let Some(from) = cell_at(m, w, n) { self.a.lift = Some(Lift { folder: id, from, to: from, want: from, start: m, at: m, ..Default::default() }); }
    }
    pub(super) fn lifting(&mut self, p: (f32, f32)) {
        let Some(l) = &mut self.a.lift else { return };
        let p = (p.0 - M, p.1 - M);
        if !l.on && (p.0 - l.start.0).hypot(p.1 - l.start.1) < 6. { return; }
        (l.on, l.at) = (true, p);
        let w = crate::panels::width(&Panel::Folder(l.folder.clone()), &self.a);
        let l = self.a.lift.as_mut().unwrap();
        let Some(f) = config::find(&mut self.a.cfg.pins, &l.folder) else { return };
        let h = self.pop.as_ref().map_or(0., |q| q.height);
        l.out = p.0 < -24. || p.1 < -24. || p.0 > w + 24. || p.1 > h + 24.;
        let (into, want) = if l.out { (None, l.to) } else { aim(l, &f.apps, p, w) };
        if want != l.want { l.since = self.a.clock; }
        (l.into, l.want) = (into, want);
    }
    /// La souris reste entre deux apps : elles s'écartent.
    pub(super) fn part(&mut self) {
        let t = self.a.clock;
        if let Some(l) = self.a.lift.as_mut().filter(|l| l.want != l.to && t - l.since >= PUSH) { l.to = l.want; self.dirty(); }
    }
    /// Nouveau dossier à la place de l'app `path`, avec `with` en plus, prêt à être nommé.
    pub(super) fn new_folder(&mut self, path: &str, with: Option<Pin>, x: i32, bar: usize) {
        let id = format!("d{}", crate::sys::ai::unix());
        let used = self.a.cfg.pins.iter().filter(|p| matches!(p, Pin::Folder(_))).count();
        let color = hex(FOLDERS[(used * 7 + 7) % FOLDERS.len()].0).to_hex(); // une couleur différente à chaque nouveau dossier
        let name = self.name_of(path);
        let mut f = Some(Folder { id: id.clone(), name: "Dossier".into(), color, apps: with.into_iter().collect() });
        if !wrap(&mut self.a.cfg.pins, &apps::key_of(path), &mut f) {
            // ouverte sans être épinglée
            if let Some(mut f) = f { f.apps.insert(0, Pin::App(PinApp { path: path.into(), name })); self.a.cfg.pins.push(Pin::Folder(f)); }
        }
        self.pins_changed();
        self.act(Act::Rename(id), x, bar);
    }
    pub(super) fn drop_folder(&mut self, id: &str) { unwrap(&mut self.a.cfg.pins, id); self.pins_changed(); self.close(); }
    /// Vrai : c'était un déplacement, pas un clic.
    pub(super) fn landed(&mut self) -> bool {
        let Some(mut l) = self.a.lift.take() else { return false };
        l.to = l.want;
        // une app posée sur une autre : un dossier avec les deux, au même endroit
        let on = l.into.filter(|_| l.on).and_then(|i| match config::find(&mut self.a.cfg.pins, &l.folder)?.apps.get(i)? { Pin::App(a) => Some(a.path.clone()), _ => None });
        if let Some(path) = on {
            let Some(f) = config::find(&mut self.a.cfg.pins, &l.folder) else { return true };
            let p = f.apps.remove(l.from);
            let (x, bar) = self.pop.as_ref().map_or((0, 0), |p| (p.x, p.bar));
            self.new_folder(&path, Some(p), x, bar);
            return true;
        }
        if l.on && put(&mut self.a.cfg.pins, &l) { self.pins_changed(); }
        l.on
    }

    /// Réglages, liste des tuiles : la ligne glissée prend tout de suite la place de celle qu'elle survole, ou change de bloc.
    pub(super) fn tile_drag(&mut self, p: (f32, f32)) {
        let (Some(i), Some(q)) = (self.a.tile_drag, &mut self.pop) else { return };
        let over = q.v.hits.iter().find(|h| h.r.has(p) && matches!(h.act, Act::TileRow(_) | Act::TileHead(_))).map(|h| (h.act.clone(), h.r));
        // au bord de la liste : elle défile
        if let Some(l) = q.v.hits.iter().find(|h| h.act == Act::Scroll(key("tiles", 0))).map(|h| h.r) {
            let d = if p.1 < l.y + 26. { -9. } else if p.1 > l.bottom() - 26. { 9. } else { 0. };
            if d != 0. { let s = q.v.m.scroll.entry(key("tiles", 0)).or_default(); s.0 = (s.0 + d).clamp(0., s.1); }
        }
        let at = self.tile_edit();
        let id = TILES[i].0;
        let l = self.a.cfg.edit_tiles(at);
        let b = config::blocks(l);
        let find = |id: &str| b.iter().enumerate().find_map(|(g, b)| Some((g, b.iter().position(|t| t == id)?)));
        let Some(from) = find(id) else { return };
        let to = match over {
            Some((Act::TileRow(j), _)) if j != i => match find(TILES[j].0) { Some(t) => t, None => return },
            // sur un titre : fin du bloc d'avant en montant, début de celui-ci en descendant
            Some((Act::TileHead(g), _)) => if g > from.0 { (g, 0) } else if g > 0 { (g - 1, usize::MAX) } else { return },
            _ => return,
        };
        config::place(l, id, to.0, to.1);
        self.save();
    }
    /// Une fois par minute : Everything est installé (une seule demande) et reste lancé.
    pub(super) fn keep_everything(&mut self, now: Instant) {
        if !self.a.cfg.everything || self.a.every_busy || now < self.every_at { return; }
        self.every_at = now + Duration::from_secs(60);
        if everything::running() { return; }
        if everything::exe().is_some() {
            // sans son service, chaque lancement demande l'accord de Windows : une fois suffit
            if everything::service() || !std::mem::replace(&mut self.every_once, true) { worker::everything(&self.work, false); }
        } else if !self.a.cfg.everything_asked && self.pop.is_none() && !self.desk.in_front() && crate::sys::devices::idle() < 60 { self.get_everything(); }
    }
    pub(super) fn get_everything(&mut self) {
        if self.a.every_busy { return; }
        let missing = everything::exe().is_none();
        if missing {
            self.a.cfg.everything_asked = true;
            self.save();
            self.a.notice = Some(("J'installe Everything".into(), "Windows demande ton accord".into(), self.a.clock + 20.));
        }
        self.a.every_busy = true;
        worker::everything(&self.work, missing);
    }
    pub(super) fn got_everything(&mut self, r: Option<std::result::Result<(), &'static str>>) {
        self.a.every_busy = false;
        match r {
            Some(Ok(())) => self.a.notice = Some(("Everything est prêt".into(), "Cherche tes fichiers dans Démarrer".into(), self.a.clock + 8.)),
            Some(Err(e)) => { crate::sys::log(&format!("Everything : {e}")); self.a.notice = Some(("Everything pas installé".into(), e.into(), self.a.clock + 10.)); }
            None => {}
        }
        if !self.a.search.text.trim().is_empty() { self.typed(); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn app(n: &str) -> Pin { Pin::App(PinApp { path: n.into(), name: n.into() }) }
    fn folder(n: &str, apps: Vec<Pin>) -> Pin { Pin::Folder(Folder { id: n.into(), name: n.into(), color: String::new(), apps }) }
    fn show(l: &[Pin]) -> String { l.iter().map(|p| match p { Pin::App(a) => a.name.clone(), Pin::Folder(f) => format!("{}({})", f.name, show(&f.apps)) }).collect::<Vec<_>>().join(" ") }
    #[test]
    fn moves_inside_a_folder() {
        let go = |l: Lift| { let mut p = vec![app("x"), folder("d", vec![app("a"), folder("s", vec![app("z")]), app("b"), app("c")]), app("y")]; let ok = put(&mut p, &Lift { folder: "d".into(), ..l }); (ok, show(&p)) };
        assert_eq!(go(Lift { from: 0, to: 3, ..Default::default() }), (true, "x d(s(z) b c a) y".into()));
        assert_eq!(go(Lift { from: 3, to: 0, ..Default::default() }), (true, "x d(c a s(z) b) y".into()));
        assert_eq!(go(Lift { from: 2, to: 2, ..Default::default() }).0, false);
        assert_eq!(go(Lift { from: 0, into: Some(1), ..Default::default() }), (true, "x d(s(z a) b c) y".into()));
        assert_eq!(go(Lift { from: 3, into: Some(1), ..Default::default() }), (true, "x d(a s(z c) b) y".into()));
        assert_eq!(go(Lift { from: 0, out: true, ..Default::default() }), (true, "x d(s(z) b c) a y".into()));
        assert_eq!(go(Lift { from: 9, to: 0, ..Default::default() }).0, false);
        let mut p = vec![folder("d", vec![folder("s", vec![app("z")])])];
        assert!(put(&mut p, &Lift { folder: "s".into(), out: true, ..Default::default() }));
        assert_eq!(show(&p), "d(s() z)");
    }
    #[test]
    fn le_milieu_range_les_bords_ecartent() {
        let l = [app("a"), app("b"), app("c"), app("d"), app("e")];
        let w = 340.;
        let at = |i: usize, x: f32| { let b = cell_in(i, w); (b.x + b.w * x, b.cy()) };
        let go = |from, to, p| aim(&Lift { from, to, ..Default::default() }, &l, p, w);
        // sur sa place libre, puis au milieu, à gauche et à droite de la voisine
        assert_eq!((go(0, 0, at(0, 0.5)), go(0, 0, at(1, 0.5)), go(0, 0, at(1, 0.05)), go(0, 0, at(1, 0.95))), ((None, 0), (Some(1), 0), (None, 0), (None, 1)));
        // en remontant, et une fois les autres écartées
        assert_eq!((go(3, 3, at(1, 0.05)), go(3, 3, at(1, 0.95)), go(0, 2, at(1, 0.5)), go(0, 2, at(3, 0.5))), ((None, 1), (None, 2), (Some(2), 2), (Some(3), 2)));
        // après la dernière
        assert_eq!(go(0, 0, (300., 600.)), (None, 4));
    }
    #[test]
    fn dossier_dans_un_dossier() {
        let new = || Some(Folder { id: "n".into(), name: "n".into(), color: String::new(), apps: vec![app("c")] });
        let mut p = vec![folder("d", vec![app("a"), app("b")])];
        assert!(wrap(&mut p, &apps::key_of("a"), &mut new()) && !wrap(&mut p, "absente", &mut new()));
        assert_eq!(show(&p), "d(n(a c) b)");
        assert!(unwrap(&mut p, "n"));
        assert_eq!(show(&p), "d(a c b)");
    }
}
