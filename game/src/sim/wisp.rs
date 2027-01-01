//! The wisp. Whoever has the mark of the world and a Wisp lantern flies about as a small light,
//! through walls and over the sea. Nothing touches it, and it touches nothing.
//!
//! Its body is not in the world meanwhile: the `Actor` is `Body::Gone`, and its place is that of the
//! light. `Fighter::wisp` keeps what comes back.
use super::{
    items::{self, Pick},
    land::depth_at,
    *,
};
use crate::terrain::TERRAIN;

/// Metres a second.
pub const PACE: f32 = 25.;
/// Share of the missing speed that it gets in a tick.
const EASE: f32 = 0.12;
/// How fast it follows the floor below it, in metres a second.
const FOLLOW: f32 = 15.;

pub(crate) fn steer(to: Vec2, w: Wisp) -> Vec2 {
    let coast = w.way * (DT * (1. - EASE) / EASE);
    ((to - coast) / (PACE * DT * 4.)).clamp_length_max(1.)
}

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Wisp {
    /// Health of the body that comes back.
    pub health: f32,
    /// Metres a second.
    pub way: Vec2,
    /// Ticks since it began to fly.
    pub age: u32,
    /// Others do not even see its light.
    pub dark: bool,
}

impl Server {
    /// Wisps fly, begin and end. `pads` are the wishes of everybody.
    pub(super) fn wisps(&mut self, pads: &[Pad]) {
        if self.state.tick.is_multiple_of(60) {
            // What found no room in the pack comes as soon as there is some.
            let play = self.state.play.as_mut().unwrap();
            for id in 0..play.fighters.len() {
                if play.fighters[id].admin {
                    play.mark(id, true);
                }
            }
        }
        for (id, pad) in pads.iter().enumerate() {
            let play = self.state.play.as_mut().unwrap();
            let wish = match pad.pick {
                Some(Pick::Wisp { dark }) => Some(dark),
                _ => None,
            };
            match (wish, play.fighters[id].wisp.is_some()) {
                (Some(_), true) => self.alight(id),
                (None, true) => self.hover(id, pad),
                (Some(dark), false) => match play.may(id, items::LANTERN, &self.state.actors) {
                    Ok(()) => self.soar(id, dark),
                    Err(why) => {
                        let why = Event::Refused(Refusal::Wisp(why));
                        play.fighters[id].events.push(why);
                    }
                },
                (None, false) => {}
            }
        }
    }
    fn soar(&mut self, id: usize, dark: bool) {
        if let Some(physics) = &mut self.physics {
            physics.remove(id);
        }
        let s = &mut self.state;
        let play = s.play.as_mut().unwrap();
        play.halt(id, &s.actors[id], teleport::Why::Acted);
        play.rest(id, None);
        let p = s.actors[id];
        let f = &mut play.fighters[id];
        f.let_go();
        (f.ails, f.wet, f.roll, f.dash) = (Default::default(), 0., 0, 0);
        f.wisp = Some(Wisp {
            health: p.hp,
            way: p.locomotion,
            age: 0,
            dark,
        });
        s.actors[id] = Actor {
            hp: 0.,
            lift: p.lift,
            ..Actor::new(p.at, p.dir, Body::Gone)
        };
        if !dark {
            play.cues
                .push(Cue::new(CueKind::Blink, id, p.at, p.at).on(p.lift));
        }
    }
    pub(super) fn hover(&mut self, id: usize, pad: &Pad) {
        let s = &mut self.state;
        let play = s.play.as_mut().unwrap();
        let (p, f) = (&mut s.actors[id], &mut play.fighters[id]);
        let w = f.wisp.as_mut().unwrap();
        w.age = w.age.saturating_add(1);
        if f.trance.is_some() {
            w.way = Vec2::ZERO;
            return;
        }
        w.way += (pad.movement.clamp_length_max(1.) * PACE - w.way) * EASE;
        let to = p.at + w.way * DT;
        f.previous_at = p.at;
        if let Some(solid) = play.land.solid {
            let to = to.clamp(solid.low, solid.high);
            // Nobody flies up to the island in the sky, or down from it.
            if TERRAIN.sky(to) == TERRAIN.sky(p.at) {
                p.at = to;
            } else {
                w.way = Vec2::ZERO;
            }
            let floor = solid.stand(p.at, p.lift);
            p.lift += (floor - p.lift).clamp(-FOLLOW * DT, FOLLOW * DT);
        } else {
            p.at = to.clamp(Vec2::splat(-motion::EDGE), Vec2::splat(motion::EDGE));
        }
        p.dir = (pad.aim - p.at).normalize_or(p.dir);
    }
    /// The body stands on the nearest free ground again.
    fn alight(&mut self, id: usize) {
        let s = &mut self.state;
        let play = s.play.as_mut().unwrap();
        let Some(a) = play.landing(id, &s.actors) else {
            return;
        };
        s.actors[id] = a;
        let f = &mut play.fighters[id];
        let wisp = f.wisp.take().unwrap();
        (f.previous_at, f.depth) = (a.at, depth_at(a.at, a.lift));
        play.land.stray(id);
        if !wisp.dark {
            let cue = Cue::new(CueKind::Blink, id, a.at, a.at).on(a.lift);
            play.cues.push(cue);
        }
    }
}
impl Play {
    /// The body of a wisp as it would come back now: on the nearest free ground, with the health
    /// that it had.
    pub(crate) fn landing(&self, id: usize, actors: &[Actor]) -> Option<Actor> {
        let (w, p) = (self.fighters[id].wisp?, actors[id]);
        let (at, lift) = if let Some(solid) = self.land.solid {
            let start = (start::START, solid.stand(start::START, 0.));
            let floor = if crate::terrain::cave::below(p.at, p.lift) {
                crate::terrain::cave::ground(p.at, p.lift + 0.5)
            } else {
                0.
            };
            foot::dry(p.at, p.lift, |at| {
                stay::room(at, solid.stand(at, floor), self, actors)
            })
            .unwrap_or(start)
        } else {
            let edge = motion::EDGE - 0.5;
            let dry = |at: &Vec2| at.abs().max_element() < edge && depth_at(*at, 0.) == 0.;
            let mut round = (0..20_000)
                .map(|i| p.at + Vec2::from_angle(i as f32 * 2.4) * (0.1 * (i as f32).sqrt()));
            (
                round
                    .find(|at| dry(at) && stay::room(*at, 0., self, actors))
                    .unwrap_or(p.at),
                0.,
            )
        };
        Some(Actor {
            hp: w.health,
            lift,
            ..Actor::new(at, p.dir, Body::Person)
        })
    }
}

#[cfg(test)]
mod tests;
