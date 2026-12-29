//! Spider webs and camel spit share the same flight. A web that meets
//! nobody lies there for a while and holds the next who steps into it.
use super::{
    ails::{Ail, Bout},
    beasts::Beast,
    play::{Action, Cue, CueKind, Natural},
    *,
};
use glam::Vec2;

/// Metres a second, and the most metres that it flies.
pub(super) const PACE: f32 = 14.;
pub(super) const RANGE: f32 = 7.5;
/// Metres around its middle, in the air and once it lies open on the ground.
const BALL: f32 = 0.3;
pub const WIDE: f32 = 0.9;
/// Ticks for which it lies there.
const LIES: u32 = 900;
/// Whoever weighs more than this tears it sooner.
const STRONG: f32 = 120.;

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Web {
    pub owner: usize,
    pub at: Vec2,
    pub lift: f32,
    pub way: Vec2,
    /// Metres that it still flies. With none left it lies on the ground.
    pub left: f32,
    /// Ticks since it was thrown, or since it lies.
    pub age: u32,
    /// For spit, muzzle height and distance at launch. Only webs lie on the ground.
    pub spit: Option<(f32, f32)>,
    pub leaves: (Ail, u32, f32),
}
/// Fire that touches it.
fn burns(e: &Effect, w: &Web) -> bool {
    let wide = match e.kind {
        Ray(Fire | Breath) => WIDE,
        Hit(Inferno) => WIDE + e.radius(),
        _ => return false,
    };
    let (axis, to) = (e.b - e.a, w.at - e.a);
    let along = (to.dot(axis) / axis.length_squared().max(1e-6)).clamp(0., 1.);
    level(
        crate::terrain::TERRAIN.over(e.a, e.lift),
        crate::terrain::TERRAIN.over(w.at, w.lift),
    ) && to.distance(axis * along) < wide
}

impl Server {
    pub(super) fn webs(&mut self) {
        let s = &mut self.state;
        let play = s.play.as_mut().unwrap();
        let mut all = std::mem::take(&mut play.webs);
        all.retain_mut(|w| {
            w.age += 1;
            if w.age > LIES || s.effects.iter().any(|e| burns(e, w)) {
                return false;
            }
            let (from, flies) = (w.at, w.left > 0.);
            if flies {
                let step = w.left.min(PACE * DT);
                let warded = s.effects.iter().any(|e| {
                    matches!(e.kind, Ward(_))
                        && e.owner != w.owner
                        && ward_hit(from, w.way, w.lift, *e).is_some_and(|(t, _)| t < step)
                });
                if warded {
                    return false;
                }
                let solid = play.land.solid;
                let wall = solid.and_then(|s| s.reach(from, w.way, step + BALL, w.lift));
                let to = from + w.way * step;
                let near = land::around(Some(&play.land), s.actors.len(), from, to, BALL + 1.5);
                let trunk = near.into_iter().any(|j| {
                    let q = &s.actors[j];
                    let gap = q.closest(to).distance(to) - q.radius();
                    let stands = q.kind.rooted()
                        && q.hp > 0.
                        && solid::even(solid, q.at, q.lift, from, w.lift);
                    stands && gap < BALL * 0.5 && (q.at - from).dot(w.way) > 0.
                });
                let (step, left) = match wall {
                    Some((t, _)) => ((t - BALL).max(0.), 0.),
                    None if trunk => (0., 0.),
                    None => (step, w.left - step),
                };
                (w.at, w.left) = (from + w.way * step, left);
                w.lift = crate::terrain::TERRAIN.follow(from, w.lift, w.at);
                if left <= 0. {
                    w.age = 0;
                }
            }
            let reach = if flies { BALL } else { WIDE * 0.7 };
            let (low, high) = (from.min(w.at), from.max(w.at));
            let near = land::around(Some(&play.land), s.actors.len(), low, high, reach + 1.5);
            let caught = near.into_iter().find(|&j| {
                let q = &s.actors[j];
                let f = play.fighters.get(j);
                j != w.owner
                    && q.kind.living()
                    && (w.spit.is_some()
                        || q.kind != Body::Beast(Beast::Spider) && !f.is_some_and(Fighter::silk))
                    && q.hp > 0.
                    && solid::even(play.land.solid, q.at, q.lift, w.at, w.lift)
                    && q.closest(w.at).distance(w.at) < reach + q.radius()
                    && (w.spit.is_none() && s.actors[w.owner].kind != Body::Person
                        || solid::reaches(
                            play.land.solid,
                            from,
                            crate::terrain::TERRAIN.follow(w.at, w.lift, from),
                            q.at,
                            q.lift,
                        ))
                    && f.is_some_and(|f| f.doll.is_none() && !f.evading())
            });
            let Some(j) = caught else {
                return w.left > 0. || w.spit.is_none();
            };
            let q = &s.actors[j];
            if flies && play.fighters[j].guards(q, from) {
                let cue = Cue::new(CueKind::Block, j, q.at - w.way * 0.45, from);
                play.cues.push(cue.on(q.lift));
                return false;
            }
            let mass = q.kind.beast().map_or(75., |b| b.model().mass);
            let (ail, ticks, takes) = w.leaves;
            let (with, left) = if w.spit.is_some() {
                (Natural::Spit, ticks)
            } else {
                (
                    Natural::Web,
                    (ticks as f32 * (STRONG / mass).min(1.)).max(1.) as u32,
                )
            };
            let bout = Bout::new(left, w.owner, Action::Natural(with), takes);
            play.fighters[j].ails.give(ail, bout);
            false
        });
        play.webs = all;
    }
}
