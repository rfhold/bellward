//! Finding a way on foot. On the field `step` is all of it. In the world `map` knows where feet can
//! go, `search` finds ways on it, and `trip` walks them.
use super::view::{BODY, Solid};
use crate::sim::land::{POND, depth, depth_at};
use glam::Vec2;

mod cursor;
mod map;
mod search;
mod trip;
mod walk;

pub use cursor::pointed;
pub(crate) use search::Ways;
pub(crate) use trip::Trail;
pub(super) use trip::{Goal, Guide, Leg, Trip};
pub use walk::Walk;

/// Makes the map of the world, which takes a moment. Else the first tick with a bot does it.
pub fn prepare() {
    std::sync::LazyLock::force(&map::MAP);
}

/// How far ahead a walker looks.
const AHEAD: f32 = 2.4;
const GAP: f32 = 0.1;
/// Turns tried on each side, in radians.
const TURN: f32 = 0.26;
pub(crate) const EDGE: f32 = 20.6;

/// The direction to walk from `from` to reach `goal` around trees, rocks, people and water.
/// `side` remembers which way round was taken, so the walker does not waver.
pub fn step(from: Vec2, goal: Vec2, solids: &[Solid], side: &mut f32) -> Vec2 {
    turned(from, goal, side, |dir, reach| {
        free(from, dir, reach, solids)
    })
}
/// The same with any rule for what is free in a direction for so many metres.
fn turned(from: Vec2, goal: Vec2, side: &mut f32, free: impl Fn(Vec2, f32) -> bool) -> Vec2 {
    let to = goal - from;
    let Some(straight) = to.try_normalize() else {
        return Vec2::ZERO;
    };
    let reach = to.length().min(AHEAD);
    if free(straight, reach) {
        *side = 0.;
        return straight;
    }
    let open = |side: f32| {
        (1..=11).find(|&k| {
            let dir = Vec2::from_angle(side * TURN * k as f32).rotate(straight);
            free(dir, reach.max(0.8))
        })
    };
    let (left, right) = (open(-1.), open(1.));
    if *side == 0. || if *side < 0. { left } else { right }.is_none() {
        *side = if left.unwrap_or(99) <= right.unwrap_or(99) {
            -1.
        } else {
            1.
        };
    }
    match if *side < 0. { left } else { right } {
        Some(k) => Vec2::from_angle(*side * TURN * k as f32).rotate(straight),
        None => straight,
    }
}
fn free(from: Vec2, dir: Vec2, reach: f32, solids: &[Solid]) -> bool {
    let end = from + dir * reach;
    if end.abs().max_element() > EDGE && end.abs().max_element() > from.abs().max_element() {
        return false;
    }
    // Keep a step off the bank. Somebody in the water may only go where it gets shallower.
    let wet = |at: Vec2| depth(at + (POND - at).normalize_or_zero() * 0.4);
    let here = wet(from);
    if (1..=6).any(|k| {
        let there = wet(from + dir * (reach * k as f32 / 6.));
        there > 0. && there >= here
    }) {
        return false;
    }
    past(from, dir, reach, solids)
}
/// Whether nobody and nothing stands in this direction.
fn past(from: Vec2, dir: Vec2, reach: f32, solids: &[Solid]) -> bool {
    solids.iter().all(|s| {
        let to = s.at - from;
        let along = to.dot(dir);
        let room = s.radius + BODY + GAP;
        along <= 0. || along - room > reach || to.perp_dot(dir).abs() > room
    })
}
/// Whether nothing solid stands on the line between two places.
pub fn clear(from: Vec2, to: Vec2, solids: &[Solid], room: f32) -> bool {
    let axis = to - from;
    let dir = axis.normalize_or_zero();
    solids.iter().all(|s| {
        let rel = s.at - from;
        let along = rel.dot(dir);
        along <= 0. || along > axis.length() || rel.perp_dot(dir).abs() > s.radius + room
    })
}
/// Whether a place at this height lies in water where nobody can stand.
pub(super) fn deep(at: Vec2, height: f32) -> bool {
    depth_at(at, height) >= map::DEEP
}
/// The nearest place on dry ground inside the world, on the line to the middle.
pub fn dry(at: Vec2) -> Vec2 {
    let mut at = at.clamp(Vec2::splat(-EDGE), Vec2::splat(EDGE));
    let out = (at - POND).normalize_or(Vec2::Y);
    while depth(at) > 0. {
        at += out * 0.5;
    }
    at
}

#[cfg(test)]
mod tests;
