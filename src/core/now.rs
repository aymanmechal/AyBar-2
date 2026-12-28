//! « En ce moment » : ce qui mérite d'être montré, le plus important d'abord.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Topic { Ring, Undo, Volume, Notice, Timer, Next, Media, Late, Idle }

#[derive(Default)]
pub struct Facts {
    pub ringing: bool,
    /// Quelque chose vient d'être supprimé.
    pub undo: bool,
    pub volume: bool,
    pub notice: bool,
    /// Secondes restantes, en marche.
    pub timer: Option<(u32, bool)>,
    /// Minutes avant la prochaine tâche datée.
    pub next: Option<i64>,
    pub playing: bool,
    pub late: bool,
}
pub fn rank(f: &Facts) -> Vec<Topic> {
    let mut l = vec![(Topic::Idle, 0)];
    if f.ringing { l.push((Topic::Ring, 100)); }
    if f.undo { l.push((Topic::Undo, 95)); }
    if f.volume { l.push((Topic::Volume, 90)); }
    if let Some((left, on)) = f.timer { l.push((Topic::Timer, if !on { 35 } else if left <= 60 { 80 } else { 60 })); }
    if let Some(m) = f.next.filter(|m| (-5..=60).contains(m)) { l.push((Topic::Next, if m <= 10 { 70 } else { 40 })); }
    if f.notice { l.push((Topic::Notice, 75)); }
    if f.playing { l.push((Topic::Media, 50)); }
    if f.late { l.push((Topic::Late, 30)); }
    l.sort_by_key(|x| -x.1);
    l.into_iter().map(|x| x.0).collect()
}
#[cfg(test)]
mod tests {
    use super::{Topic::*, *};
    #[test]
    fn ordre() {
        assert_eq!(rank(&Facts::default()), [Idle]);
        assert_eq!(rank(&Facts { timer: Some((300, true)), playing: true, late: true, ..Default::default() }), [Timer, Media, Late, Idle]);
        assert_eq!(rank(&Facts { timer: Some((300, true)), next: Some(5), ..Default::default() }), [Next, Timer, Idle]);
        assert_eq!(rank(&Facts { timer: Some((40, true)), next: Some(5), ringing: true, ..Default::default() }), [Ring, Timer, Next, Idle]);
        assert_eq!(rank(&Facts { timer: Some((40, false)), next: Some(300), volume: true, notice: true, undo: true, ..Default::default() }), [Undo, Volume, Notice, Timer, Idle]);
    }
}
