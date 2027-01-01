//! Wind in the training grounds: Push, Gust and Vortex, gathered, let go and held.
//!
//! Air itself is hardly seen. It shows by what it moves: dust, leaves, spray and bent grass.
use crate::{
    draw::*,
    sim::{DT, Lull, Snapshot, Spell::*, Stage, land::depth_at, size},
    spells::beam::smooth,
    world::ground::wear,
};
use glam::{Vec2, Vec3, vec3};

pub(crate) const STREAK: f32 = 112.;
const DUST: f32 = 114.;

/// Reach of a level 1 Gust and the seconds it takes to get there, as in `Effect::radius`.
pub(super) const RING: (f32, f32) = (4.25, 0.78);

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Soil {
    Grass,
    Path,
    Water,
}
impl Soil {
    /// `base` is the height of the floor.
    pub(crate) fn at(base: f32, p: Vec2) -> Self {
        if depth_at(p, base) > 0. {
            Self::Water
        } else if base > 0.03 && crate::terrain::TERRAIN.hill(p) == 0. || wear(p) < 1. {
            Self::Path
        } else {
            Self::Grass
        }
    }
    pub(crate) fn tint(self) -> Vec3 {
        match self {
            Self::Grass => vec3(0.64, 0.62, 0.41),
            Self::Path => vec3(0.80, 0.62, 0.46),
            Self::Water => vec3(0.58, 0.86, 1.02),
        }
    }
}
/// Seconds since something started, and since it ended.
fn clock(f: &Frame, l: &Lull, tick: u32) -> (f32, f32) {
    let ended = l.ended.unwrap_or(tick);
    let gone = if l.ended.is_some() {
        f.ticks(tick - ended) * DT
    } else {
        0.
    };
    (f.ticks(tick - l.start) * DT - gone, gone)
}

/// How far from its middle a lull moves the grass at most.
pub(crate) fn reach(l: &Lull) -> f32 {
    match l.stage {
        Stage::Gather => 1.3 + 2.1 * size(l.stack),
        Stage::Hold => l.radius + 0.1,
        Stage::Whirl => 0.,
    }
}
/// Lean of the grass toward gathering air and away from a held Gust.
pub(crate) fn draft(state: &Snapshot, at: Vec2) -> Vec2 {
    let mut sum = Vec2::ZERO;
    for l in state.lulls.iter().filter(|l| l.spell != Spark) {
        let to = at - l.at;
        let d = to.length();
        let end = l.ended.unwrap_or(state.tick);
        let gone = 1. - smooth((state.tick - end) as f32 / 18.);
        let t = (end - l.start) as f32;
        let way = to / d.max(0.1);
        match l.stage {
            Stage::Gather => {
                let q = (t / l.full.max(1) as f32).min(1.);
                let reach = 1.3 + (1. + 1.1 * q) * size(l.stack);
                let near = smooth((reach - d) / 0.9) * smooth(d / 0.35);
                let shake = 1. + 0.10 * (state.tick as f32 * 0.07 + d * 0.8).sin();
                let grown = smooth(t / 30.) * (0.09 + 0.11 * q);
                sum -= (way + way.perp() * 0.45) * (near * gone * shake * grown);
            }
            Stage::Hold => {
                let near = smooth((l.radius + 0.1 - d) / 0.5) * smooth(t / 20.);
                let shake = 0.36 + 0.06 * (state.tick as f32 * 0.07 - d * 0.9).sin();
                sum += way * (near * gone * shake);
            }
            Stage::Whirl => {}
        }
    }
    sum.clamp_length_max(1.)
}

impl Frame {
    /// One soft lump of dust or spray, lit from above. `way` is the direction it rolls in.
    pub(crate) fn dust(&mut self, p: Vec3, way: Vec3, r: f32, tint: Vec3, alpha: f32, key: usize) {
        if alpha < 0.012 || r < 0.02 {
            return;
        }
        let flat = way - self.cam.eye * way.dot(self.cam.eye);
        let x = (self.cam.right + flat.clamp_length_max(1.) * 0.4) * (r * 1.25);
        let phase = rand(key) * 60.;
        self.card(p, x, self.cam.up * r, tint.extend(alpha), DUST, phase);
    }

    pub(crate) fn lulls(&mut self, state: &Snapshot) {
        for l in &state.lulls {
            let mut l = *l;
            if l.ended.is_none() && l.stage != Stage::Whirl {
                if !self.posed(l.owner) {
                    continue;
                }
                l.at = state.actors[l.owner].at;
                l.lift = state.actors[l.owner].lift;
                l.dir = state.play.as_ref().unwrap().fighters[l.owner].aim;
            }
            let (t, gone) = clock(self, &l, state.tick);
            if !self.show_cast(l.at, l.lift) {
                continue;
            }
            match (l.stage, l.spell) {
                (Stage::Gather, Push | Gust) => self.inhale(&l, t, gone, state),
                // The grass shows it, see `draft`.
                (Stage::Hold, _) => {}
                (Stage::Whirl, _) => self.turning(&l, t, gone, state),
                (Stage::Gather, _) => self.bolt_in_hand(&l, t, gone),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{Action::Cast, Kind::*, Pad, Server, items};
    use std::f32::consts::TAU;

    const HOME: Vec2 = glam::vec2(-4.2, 4.1);
    fn field() -> Server {
        let mut s = Server::grounds(35);
        let (actors, play) = s.stage();
        actors.truncate(6);
        play.items.clear();
        for (i, a) in actors.iter_mut().enumerate() {
            a.at = glam::vec2(16., 10. + i as f32);
        }
        actors[0].at = HOME;
        let gear = &mut play.fighters[0].gear;
        gear.equip(items::index("G02").unwrap());
        gear.book = items::PAGES.map(items::Page::new).to_vec();
        s
    }
    fn hold(s: &mut Server, spell: crate::sim::Spell, power: u8, ticks: u32) {
        for t in 0..ticks {
            let aim = HOME + Vec2::X * 6.;
            let pad = Pad {
                aim,
                ground: HOME + Vec2::X * 3.,
                action: (t + 1 < ticks || spell != Push).then_some(Cast(spell)),
                power,
                ..Pad::default()
            };
            s.play_step([pad, Pad::default()]);
        }
    }
    #[allow(clippy::field_reassign_with_default)]
    fn frame(s: &Snapshot) -> Frame {
        let mut f = Frame::default();
        f.time = s.tick as f32 * DT;
        f.cam.update(crate::LIVE, s);
        f
    }
    /// The grass shows how far held wind reaches: it lies or shivers inside and stands outside.
    #[test]
    fn held_wind_moves_the_grass_as_far_as_it_reaches() {
        for spell in [Gust, Vortex] {
            for power in 1..=3 {
                let mut s = field();
                hold(&mut s, spell, power, 150);
                let mut far = [0f32; 12];
                let mut reach = 0.;
                for _ in 0..60 {
                    hold(&mut s, spell, power, 1);
                    let v = s.snapshot();
                    let l = v.lulls.iter().find(|l| l.stage != Stage::Gather).unwrap();
                    reach = l.radius;
                    for (i, far) in far.iter_mut().enumerate() {
                        let way = circle(TAU * i as f32 / 12.);
                        for n in 0..100 {
                            let d = 0.08 * n as f32;
                            if crate::world::ground::wind(v, l.at + way * d).length() > 0.12 {
                                *far = far.max(d);
                            }
                        }
                    }
                }
                println!("{spell:?} {power}: reach {reach:.2}, moved {far:.2?}");
                let near = |d: &f32| (d - reach).abs() < 0.5;
                assert!(far.iter().all(near), "{spell:?} {power}");
            }
        }
    }

    #[test]
    fn the_drawn_push_is_as_long_as_its_charge() {
        for power in 1..=3 {
            for ticks in [2, 14, 28, 41, 60] {
                let mut s = field();
                hold(&mut s, Push, power, ticks);
                let (mut long, mut want) = (0f32, 0.);
                for _ in 0..40 {
                    s.play_step([Pad::default(); 2]);
                    let v = s.snapshot();
                    let Some(&e) = v.effects.iter().find(|e| e.kind == Ray(Push)) else {
                        continue;
                    };
                    want = 8.85 * e.thrust;
                    let mut f = frame(v);
                    f.gusts.resize(v.actors.len(), [0.; 4]);
                    f.pushes(v);
                    for q in
                        f.fx.iter()
                            .filter(|q| q.ink[2] == crate::spells::gale::SWEPT)
                    {
                        let way = (e.original_end - e.a).normalize();
                        long = long.max((flat(Vec3::from_array(q.position)) - e.a).dot(way));
                    }
                }
                println!("Push {power} after {ticks} ticks: drawn {long:.2}, reach {want:.2}");
                assert!((long - want).abs() < 0.3, "{power} {ticks}");
            }
        }
    }

    /// The fire in the hand ends where the shot starts, at the core size of the shot.
    #[test]
    fn a_bolt_leaves_from_where_it_grew() {
        for power in 1..=3 {
            let mut s = field();
            let cast = crate::sim::Numbers::default().cast_ticks(Lance, power);
            let mut last = None;
            for _ in 0..cast + 10 {
                hold(&mut s, Spark, power, 1);
                let v = s.snapshot();
                let shot = v.effects.iter().find(|e| e.kind == Shot(Spark));
                if let Some(e) = shot {
                    let l: Lull = last.unwrap();
                    let muzzle = l.at + l.dir * 0.68 + l.dir.perp() * 0.145;
                    let start = e.a - e.b * e.flight;
                    let gap = muzzle.distance(start);
                    println!(
                        "Bolt {power}: gap {gap:.3}, held {} of {cast} ticks",
                        v.tick - l.start
                    );
                    assert!(gap < 0.03, "{power}: {gap}");
                    last = None;
                    break;
                }
                last = v.lulls.iter().find(|l| l.stage == Stage::Gather).copied();
            }
            assert!(last.is_none());
        }
    }

    /// Loose matter of a gathering that was broken off is gone soon after, and a fired one at once.
    #[test]
    fn a_broken_off_gathering_drops_what_it_held() {
        for spell in [Push, Gust, Spark] {
            let mut s = field();
            hold(&mut s, spell, 2, 21);
            assert!(s.snapshot().lulls.iter().any(|l| l.ended.is_none()));
            let roll = Pad {
                roll: true,
                movement: Vec2::Y,
                ..Pad::default()
            };
            s.play_step([roll, Pad::default()]);
            let ended = |s: &Server| {
                s.snapshot()
                    .lulls
                    .iter()
                    .filter(|l| l.ended.is_some())
                    .count()
            };
            assert_eq!(ended(&s), 1, "{spell:?}");
            for _ in 0..46 {
                s.play_step([Pad::default(); 2]);
            }
            assert!(s.snapshot().lulls.is_empty(), "{spell:?}");
            let mut s = field();
            hold(&mut s, spell, 1, 70);
            for _ in 0..6 {
                s.play_step([Pad::default(); 2]);
            }
            let left = s
                .snapshot()
                .lulls
                .iter()
                .any(|l| l.stage == Stage::Gather && l.ended.is_some());
            assert!(
                spell == Spark || !left,
                "{spell:?} went off and still dropped something"
            );
        }
    }
}
