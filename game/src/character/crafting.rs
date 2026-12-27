//! The body at a station: a hammer on an anvil, a small tool on a table, a ladle at a furnace and
//! a stick in a brew.
use super::{
    stance::{FOOT, HIPS, POLE, Plan, TURN, UP, WRIST, shoulder},
    strokes::ease,
};
use crate::sim::{Fighter, Making, Station, items};
use glam::{Vec2, Vec3, Vec3Swizzles, vec3};
use std::f32::consts::{PI, TAU};

/// The part of a stroke at which the hammer meets the metal.
pub(crate) const HIT: f32 = 0.7;
/// How far the piece in work lies from the middle of the station toward whoever works it.
const NEAR: f32 = 0.2;

impl Making {
    /// How far the running stroke is, 0 to 1. A piece ends with a whole one.
    pub(crate) fn stroke(&self) -> f32 {
        let long = match self.station() {
            Station::Anvil => 42.,
            Station::Stove
            | Station::LogFire
            | Station::Millstones
            | Station::Workbench
            | Station::RuneTable => 46.,
            Station::Cauldron => 110.,
            Station::Furnace => return self.done(),
        };
        let span = self.span.max(1) as f32;
        let count = (span / long).round().max(1.);
        (self.age as f32 / span * count).fract()
    }
    /// Whether this side holds the tool of the work, and it is of this kind.
    #[cfg(feature = "native")]
    pub(crate) fn wields(&self, kind: items::Kind, side: usize) -> bool {
        let needed = self.tool.map(|place| items::BELT[place].1);
        needed == Some(kind) && (side == 0) == self.left
    }
    /// Where the piece in work lies.
    pub(crate) fn piece(&self) -> Vec3 {
        let work = crate::sim::BENCHES[self.bench].work;
        let way = self.stand - work.xz();
        let near = match self.station() {
            Station::Furnace | Station::Cauldron => 0.,
            _ => NEAR,
        };
        work + vec3(way.x, 0., way.y) * near
    }
}
impl Fighter {
    /// Their work at a station, once they stand at it.
    pub(crate) fn crafts(&self) -> Option<&Making> {
        self.making.as_ref().filter(|m| m.works())
    }
}
/// How high the hammer is, 1 at the top.
fn raised(u: f32) -> f32 {
    ease(0.12, 0.5, u) * (1. - ease(0.55, HIT, u).powi(2))
}
/// The tool of a table goes to and fro. A needle also comes up with its thread.
fn drawn(u: f32) -> f32 {
    ease(0.1, 0.5, u) * (1. - ease(0.6, 0.95, u))
}
/// Where the ladle is over the mold, 1 while it pours.
pub(crate) fn pour(u: f32) -> f32 {
    ease(0.4, 0.52, u) * (1. - ease(0.8, 0.92, u))
}
/// Direction of the tool: outward, up and forward.
#[cfg(feature = "native")]
pub(crate) fn tip(m: &Making) -> Vec3 {
    let u = m.stroke();
    match m.tool {
        Some(items::HAMMER) => vec3(-0.12, -0.12, 1.).lerp(vec3(0.15, 1., -0.1), raised(u)),
        Some(items::NEEDLE) => vec3(-0.5, -0.75, 0.5).lerp(vec3(-0.2, 0.9, 0.5), drawn(u)),
        Some(items::KNIFE) => vec3(-0.75, -0.12, 0.6).lerp(vec3(-0.6, -0.12, 0.9), drawn(u)),
        _ => vec3(-0.35, -0.75, 0.55),
    }
}
pub(crate) fn bend(p: &mut Plan, m: &Making, at: Vec2) {
    let u = m.stroke();
    let bench = &crate::sim::BENCHES[m.bench];
    let top = bench.work.y - bench.at.y;
    let piece = m.piece();
    let far = at.distance(piece.xz()).clamp(0.4, 0.95);
    let wave = (u * TAU).sin();
    // Outward, up and forward: first the hand that helps, then the one with the tool.
    let (lean, turn, nod, hips, hands);
    match m.station() {
        Station::Anvil => {
            let up = raised(u);
            (lean, turn, nod) = (0.3 - 0.12 * up, -0.05 - 0.3 * up, 0.38);
            hips = vec3(0., -0.05 + 0.02 * up, -0.02);
            hands = [
                vec3(0.24, top + 0.13, far - 0.24),
                vec3(0.04, top + 0.13, far - 0.34).lerp(vec3(0.2, top + 0.52, far - 0.46), up),
            ];
        }
        Station::Stove
        | Station::LogFire
        | Station::Millstones
        | Station::Workbench
        | Station::RuneTable => {
            let away = drawn(u);
            (lean, turn, nod) = (0.34, 0.05 * away, 0.45);
            hips = vec3(0., -0.04, -0.03);
            let from = vec3(0.05, top + 0.08, far - 0.05);
            let tool = match m.tool {
                Some(items::NEEDLE) => from + vec3(0.1, 0.24, -0.08) * away,
                Some(items::KNIFE) => from + vec3(0.13, 0.02, -0.02) * away,
                // A chisel goes forward in short pushes.
                _ => from + vec3(0.02, 0.035, -0.02) * (0.5 - 0.5 * (u * TAU * 3.).cos()),
            };
            hands = [vec3(0.13, top + 0.06, far - 0.03 + 0.02 * away), tool];
        }
        Station::Cauldron => {
            let round = Vec2::from_angle(u * TAU);
            (lean, turn, nod) = (0.2 + 0.05 * round.y, 0.12 * round.x, 0.36);
            hips = vec3(0.02 * round.x, -0.03, 0.);
            let hold = far - 0.4;
            hands = [
                vec3(
                    -0.02 - 0.05 * round.x,
                    top + 0.3,
                    hold + 0.03 + 0.05 * round.y,
                ),
                vec3(
                    0.05 + 0.09 * round.x,
                    top + 0.52,
                    hold - 0.05 + 0.08 * round.y,
                ),
            ];
        }
        Station::Furnace => {
            let tilt = pour(u);
            (lean, turn, nod) = (0.52, 0.1 - 0.2 * tilt, 0.32);
            hips = vec3(0., -0.14, -0.1);
            let sway = 0.01 * (u * PI * 6.).sin();
            hands = [
                vec3(0.06, 0.62 + 0.06 * tilt + sway, 0.5),
                vec3(0.14, 0.74 + 0.1 * tilt + sway, 0.22),
            ];
        }
    }
    p[HIPS] += hips + vec3(0.006 * wave, 0., 0.);
    p[UP] = vec3(0., 1., lean);
    p[TURN] = vec3(turn, turn * 0.3, nod);
    let lead = usize::from(!m.left);
    p[FOOT + lead] = vec3(p[FOOT + lead].x, 0.1, -0.16);
    p[FOOT + 1 - lead] = vec3(p[FOOT + 1 - lead].x, 0.1, 0.13);
    if m.left {
        p[TURN].x *= -1.;
        p[TURN].y *= -1.;
    }
    for (n, mut to) in hands.into_iter().enumerate() {
        let slot = if m.left { 1 - n } else { n };
        let s = if slot == 0 { 1. } else { -1. };
        to.x *= s;
        p[WRIST + slot] = to - shoulder(p, slot);
        p[POLE + slot] = vec3(0.75 * s, -0.7, -0.45);
    }
}
