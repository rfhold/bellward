//! What roofs and floors hide, by the same rule as the window of a player: it looks into the one
//! storey that the player is on, and all other buildings are closed.
use super::shown;
use crate::build::{STOREY, TOWN, plan::Top, storey_at};
use glam::{Vec2, vec2};
use std::sync::LazyLock;

/// A building by its place in `TOWN`, and a storey.
type Room = (usize, usize);
pub(super) const MAGPIE: f32 = 44.;

/// Which buildings may be at a place, in cells of this many metres.
const CELL: f32 = 8.;
struct Index {
    low: Vec2,
    wide: usize,
    cells: Vec<Vec<u16>>,
}
static NEAR: LazyLock<Index> = LazyLock::new(|| {
    let all = || TOWN.iter().enumerate().filter(|(_, b)| b.is_building());
    let low = (all().map(|(_, b)| b.middle() - b.reach)).fold(Vec2::MAX, Vec2::min);
    let high = (all().map(|(_, b)| b.middle() + b.reach)).fold(Vec2::MIN, Vec2::max);
    let size = ((high - low).max(Vec2::ZERO) / CELL).ceil();
    let wide = size.x as usize + 1;
    let mut cells = vec![vec![]; wide * (size.y as usize + 1)];
    for (cell, list) in cells.iter_mut().enumerate() {
        let a = low + vec2((cell % wide) as f32, (cell / wide) as f32) * CELL;
        let near = |b: &crate::build::Place| {
            let p = b.middle().clamp(a, a + CELL);
            p.distance(b.middle()) <= b.reach
        };
        list.extend(all().filter(|(_, b)| near(b)).map(|(i, _)| i as u16));
    }
    Index { low, wide, cells }
});
fn buildings(at: Vec2) -> impl Iterator<Item = usize> {
    let p = (at - NEAR.low) / CELL;
    let inside = p.min_element() >= 0. && (p.x as usize) < NEAR.wide;
    let cell = inside.then(|| p.y as usize * NEAR.wide + p.x as usize);
    let list = cell.and_then(|c| NEAR.cells.get(c));
    list.into_iter().flatten().map(|i| usize::from(*i))
}
/// The room with a roof that somebody at this height is in.
pub(super) fn room(at: Vec2, lift: f32) -> Option<Room> {
    let storey = usize::from(storey_at(lift));
    let covered = |i: &usize| {
        let b = &TOWN[*i];
        b.inside(at, storey)
            && (b.site.plan.storeys[storey].top != Top::None || b.inside(at, storey + 1))
    };
    buildings(at).find(covered).map(|i| (i, storey))
}

/// The eyes of one character.
#[derive(Clone, Copy)]
pub(super) struct Eyes {
    at: Vec2,
    underground: bool,
    /// None on the field, which has no buildings.
    room: Option<Option<Room>>,
}
impl Eyes {
    pub fn new(world: bool, at: Vec2, lift: f32) -> Self {
        Self {
            at,
            underground: world && crate::terrain::cave::below(at, lift),
            room: world.then(|| room(at, lift)),
        }
    }
    pub fn see(&self, at: Vec2, lift: f32) -> bool {
        shown(self.at, at) && self.uncovered(at, lift)
    }
    pub fn marked(&self, lift: f32, at: Vec2, height: f32, far: f32) -> bool {
        let distance = self.at.distance(at);
        distance < far
            && (crate::terrain::TERRAIN.over(at, height)
                - crate::terrain::TERRAIN.over(self.at, lift))
            .abs()
                < 1.5
            && (distance < 3. || self.uncovered(at, height))
    }
    pub(super) fn uncovered(&self, at: Vec2, lift: f32) -> bool {
        let Some(mine) = self.room else { return true };
        if self.underground != crate::terrain::cave::below(at, lift) {
            return false;
        }
        if self.underground {
            return true;
        }
        match (room(at, lift), mine) {
            (Some(theirs), mine) => mine == Some(theirs),
            // What is above my own storey is taken off with it.
            (None, Some((b, s))) => {
                lift <= s as f32 * STOREY + 2.2
                    || !(TOWN[b].inside(at, s) || TOWN[b].inside(at, s + 1))
            }
            _ => true,
        }
    }
}

impl crate::sim::Snapshot {
    #[cfg(feature = "minds")]
    pub(crate) fn visible_reputation(&self, view: usize, id: usize, reach: f32) -> i8 {
        let f = &self.play.as_ref().unwrap().fighters[id];
        if view == id || f.reputation == 0 {
            return f.reputation;
        }
        let me = self.self_of(view);
        let a = &self.actors[id];
        let eyes = Eyes::new(self.solid().is_some(), me.at, me.lift);
        if a.kind == crate::sim::Body::Person
            && f.wisp.is_none()
            && me.at.distance_squared(a.at) < reach * reach
            && eyes.uncovered(a.at, a.lift)
        {
            f.reputation
        } else {
            0
        }
    }

    /// Only equipment on the body whose eyes are here counts.
    pub fn item_marks(&self, id: usize, reach: f32) -> impl Iterator<Item = Vec2> + '_ {
        let p = self.self_of(id);
        let play = self.play.as_ref().unwrap();
        let eyes = Eyes::new(play.land.solid.is_some(), p.at, p.lift);
        let far = if self.actors[id].hp > 0. && play.fighters[id].magpie() {
            reach.min(MAGPIE)
        } else {
            3.
        };
        play.items
            .nearby(p.at, far)
            .filter_map(move |(_, l)| eyes.marked(p.lift, l.at, l.lift, far).then_some(l.at))
    }
}
