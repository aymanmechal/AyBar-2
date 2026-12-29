//! Panneau d'un dossier : déplacer une app à la souris, la ranger dans un sous-dossier, la sortir. Et Everything, gardé prêt pour la recherche.
use super::*;
use crate::app::Lift;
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
        let p = f.apps.remove(l.from);
        if let Some(Pin::Folder(t)) = f.apps.get_mut(i - (i > l.from) as usize) { t.apps.push(p); return true; }
        f.apps.insert(l.from, p);
        return false;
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
        if let Some(from) = cell_at(m, w, n) { self.a.lift = Some(Lift { folder: id, from, to: from, start: m, at: m, ..Default::default() }); }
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
        let i = cell_at(p, w, f.apps.len());
        // au milieu d'un sous-dossier : dedans ; sinon les autres se poussent
        l.into = i.filter(|i| *i != l.from && matches!(f.apps[*i], Pin::Folder(_)) && matches!(f.apps[l.from], Pin::App(_)) && { let b = cell_in(*i, w); b.pad(b.w * 0.22, b.h * 0.22).has(p) });
        l.to = if l.out || l.into.is_some() { l.from } else { i.unwrap_or(l.to) };
    }
    /// Vrai : c'était un déplacement, pas un clic.
    pub(super) fn landed(&mut self) -> bool {
        let Some(l) = self.a.lift.take() else { return false };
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
}
