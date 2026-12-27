//! Where mobs go by themselves.
use super::Beast;
use crate::{
    build::{
        STOREY, TOWN,
        land::{LAND, Shape, to_segment},
    },
    sim::{
        WORLD, foot,
        land::{self, Land, POND},
        motion::EDGE,
        start::{GROWN, START},
    },
    terrain::{TERRAIN, cave},
};
use glam::{IVec2, Vec2, ivec2};
use std::sync::LazyLock;

/// The ground on which a kind goes of its own will.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Haunt {
    /// Dry ground under the open sky.
    Meadow,
    /// The same, bridges, and water in which it can stand.
    Prowl,
    /// Rivers and their banks.
    Bank,
}
/// Metres from one looked at place to the next.
const PACE: f32 = 0.5;
/// Metres to the water, to a room, to the middle of a trunk, and around the start without animals.
const BANK: f32 = 0.6;
const WALL: f32 = 0.4;
const TRUNK: f32 = 0.6;
const CLEAR: f32 = 12.;
/// Depth of the water through which hunters go, and metres from the water that belong to its bank.
const SHOAL: f32 = 0.3;
const BANKS: f32 = 6.;
/// The pond of the small field, with a step around it.
const POOL: f32 = 5.;

fn size() -> IVec2 {
    ((WORLD.high - WORLD.low) / PACE).ceil().as_ivec2()
}
fn index(cell: IVec2) -> Option<usize> {
    let inside = cell.cmpge(IVec2::ZERO).all() && cell.cmplt(size()).all();
    inside.then(|| (cell.y * size().x + cell.x) as usize)
}
fn cell(p: Vec2) -> IVec2 {
    ((p - WORLD.low) / PACE).floor().as_ivec2()
}
fn around(p: Vec2, reach: f32) -> impl Iterator<Item = Vec2> {
    (0..8).map(move |k| p + Vec2::from_angle(k as f32 * std::f32::consts::FRAC_PI_4) * reach)
}
/// Water here or a step away: river, sea or pond.
fn wet(p: Vec2) -> bool {
    let shore = TERRAIN.shore(p);
    shore > -BANK
        || (shore > -BANK - 0.5 || p.distance_squared(POND) < 100.)
            && around(p, BANK).any(|q| land::depth(q) > 0.)
}
/// In a house, or a step from going through its door.
fn housed(p: Vec2) -> bool {
    let [a, b] = TERRAIN.grove;
    if p.cmplt(a - 8.).any() || p.cmpgt(b + 8.).any() {
        return false;
    }
    let mut houses = TOWN.iter().filter(|t| t.is_building());
    houses.any(|t| {
        let near = t.middle().distance(p) < t.reach + 1.;
        near && (t.inside(p, 0) || around(p, WALL).any(|q| t.inside(q, 0)))
    })
}
/// A bit for each haunt, by cell.
static OPEN: LazyLock<Vec<u8>> = LazyLock::new(|| {
    let n = size();
    let cells = (0..n.y).flat_map(|z| (0..n.x).map(move |x| ivec2(x, z)));
    let mut open: Vec<_> = cells
        .map(|c| {
            let p = WORLD.low + (c.as_vec2() + 0.5) * PACE;
            if TERRAIN.ocean(p) > BANKS {
                return 0;
            }
            let foot = foot::walkable(p);
            let deck = TERRAIN.shore(p) > -12. && TERRAIN.deck(p).is_some();
            let water = land::depth(p);
            let edge = p.cmplt(WORLD.low + 2.).any() || p.cmpgt(WORLD.high - 2.).any();
            let bank = !edge && TERRAIN.shore(p) > -BANKS && !deck && (foot || water > 0.);
            if !foot && !bank || housed(p) {
                return 0;
            }
            Haunt::Meadow.bit(foot && !deck && !wet(p))
                | Haunt::Prowl.bit(foot && (deck || water < SHOAL))
                | Haunt::Bank.bit(bank)
        })
        .collect();
    for (at, _) in GROWN.iter() {
        for x in -2..=2 {
            for z in -2..=2 {
                let c = cell(*at) + ivec2(x, z);
                let p = WORLD.low + (c.as_vec2() + 0.5) * PACE;
                if p.distance(*at) < TRUNK
                    && let Some(i) = index(c)
                {
                    open[i] = 0;
                }
            }
        }
    }
    open
});
impl Haunt {
    fn bit(self, there: bool) -> u8 {
        u8::from(there) << self as u8
    }
}
/// Dry ground under the open sky.
pub fn open(p: Vec2) -> bool {
    Ground::MEADOW.free(p)
}
/// The ground of a kind, in the world or on the small field.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Ground {
    haunt: Haunt,
    world: bool,
    below: bool,
}
impl Ground {
    const MEADOW: Self = Self {
        haunt: Haunt::Meadow,
        world: true,
        below: false,
    };
    pub fn of(kind: Beast, land: &Land) -> Self {
        Self {
            haunt: kind.row().haunt,
            world: land.solid.is_some(),
            below: false,
        }
    }
    pub fn at_lift(mut self, lift: f32) -> Self {
        self.below = self.world && lift < -1.75;
        self
    }
    /// Whether it goes here of its own will.
    pub fn free(self, p: Vec2) -> bool {
        if self.below {
            return underground(p);
        }
        if self.world {
            return index(cell(p)).is_some_and(|i| OPEN[i] & self.haunt.bit(true) != 0);
        }
        p.abs().max_element() < EDGE - 0.5
            && match self.haunt {
                Haunt::Meadow => around(p, BANK).all(|q| land::depth(q) == 0.),
                Haunt::Prowl => land::depth(p) < SHOAL,
                Haunt::Bank => p.distance(POND) < POOL + BANKS,
            }
    }
    /// Whether whoever stands here is out of its reach, behind the walls of a house.
    pub fn shelters(self, p: Vec2) -> bool {
        self.world && !self.below && !sky(p)
    }
}
pub(super) fn underground(p: Vec2) -> bool {
    cave::PLAN.under(p)
        && cave::depth(p) == 0.
        && WORLD.stand(p, cave::FLOOR) == cave::FLOOR
        && WORLD.room(p, cave::FLOOR)
        && foot::reached(p, foot::storey(cave::FLOOR))
}
/// Metres of a roof over the storey under it, and past its walls.
const ROOF: f32 = 3.5;
const EAVES: f32 = 1.;
/// How high the houses are, by cell.
static ROOFS: LazyLock<Vec<f32>> = LazyLock::new(|| {
    let n = size();
    let mut out = vec![0f32; (n.x * n.y) as usize];
    for t in TOWN.iter().filter(|t| t.is_building()) {
        let by = t.reach + EAVES;
        let (low, high) = (cell(t.middle() - by), cell(t.middle() + by));
        for z in low.y..=high.y {
            for x in low.x..=high.x {
                let c = ivec2(x, z);
                let Some(i) = index(c) else { continue };
                let p = WORLD.low + (c.as_vec2() + 0.5) * PACE;
                for storey in 0..t.site.plan.storeys.len() {
                    let there = |q: Vec2| t.inside(q, storey);
                    if there(p) || around(p, EAVES).any(there) {
                        out[i] = out[i].max((storey + 1) as f32 * STOREY + ROOF);
                    }
                }
            }
        }
    }
    out
});
/// How high something has to fly to get over what stands here. 0 under the open sky.
pub(crate) fn clear(p: Vec2) -> f32 {
    index(cell(p)).map_or(0., |i| ROOFS[i])
}
pub(crate) fn sky(p: Vec2) -> bool {
    clear(p) == 0.
}
/// The way of something that flies: over all that is lower, and along the rest.
pub(crate) fn glide(from: Vec2, to: Vec2, lift: f32) -> Vec2 {
    let to = to.clamp(WORLD.low + 1., WORLD.high - 1.);
    let free = |p: &Vec2| clear(*p) <= lift.max(clear(from));
    let ways = [to, Vec2::new(to.x, from.y), Vec2::new(from.x, to.y)];
    ways.into_iter().find(free).unwrap_or(from)
}
/// The middle of every path, and half its width.
static PATHS: LazyLock<Vec<([Vec2; 2], f32)>> = LazyLock::new(|| {
    let mut out = vec![];
    for place in TOWN.iter() {
        for cover in &place.site.plan.covers {
            if let Shape::Line(points, half) = &cover.shape {
                let ends = |w: &[Vec2]| [w[0], w[1]].map(|p| place.site.to_world(p));
                out.extend(points.windows(2).map(|w| (ends(w), *half)));
            }
        }
    }
    out
});
/// Whether a kind with this haunt can live here: no road, no field and not close to the start. A
/// yard is fine.
pub fn pasture(haunt: Haunt, p: Vec2) -> bool {
    if haunt == Haunt::Bank {
        // Half in the water, half out of it.
        let there = Ground {
            haunt,
            ..Ground::MEADOW
        }
        .free(p)
            && TERRAIN.shore(p).abs() < 2.;
        return there && START.distance(p) > CLEAR;
    }
    open(p)
        && TERRAIN.shore(p) < -1.
        && TERRAIN.field(p).is_none()
        && LAND.at(p)[3] > 0.7
        && START.distance(p) > CLEAR
        && (PATHS.iter()).all(|([a, b], half)| to_segment(p, *a, *b) > half + 0.5)
}
