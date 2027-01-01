//! Where mobs go by themselves.
use super::Beast;
use crate::{
    build::{
        STOREY, TOWN,
        land::{LAND, Shape, to_segment},
        town::Place,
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
use std::{collections::HashSet, sync::LazyLock};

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
/// Metres that whoever lives in a house keeps from its stairs.
const STAIRS: f32 = 0.35;
/// How high above its own floor it is lost, and how high a step can be on its way back.
const LOST: f32 = 0.5;
const STEEP: f32 = 0.7;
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
    if p.cmplt(LAND.low).any() || p.cmpgt(LAND.low + LAND.span()).any() {
        return false;
    }
    let mut houses = TOWN.iter().filter(|t| t.is_building());
    houses.any(|t| {
        let near = t.middle().distance(p) < t.reach + 1.;
        near && (t.inside(p, 0) || around(p, WALL).any(|q| t.inside(q, 0)))
    })
}
/// The building in which this kind lives, if its walls or eaves are here.
fn lair(kind: Beast, p: Vec2) -> bool {
    LAIRS.iter().any(|t| {
        t.site.plan.lair.contains(&kind)
            && t.middle().distance(p) < t.reach + EAVES
            && (0..t.site.plan.storeys.len()).any(|s| roofed(t, p, s))
    })
}
static LAIRS: LazyLock<Vec<&Place>> = LazyLock::new(|| {
    let all = TOWN.iter().filter(|t| t.is_building());
    all.filter(|t| !t.site.plan.lair.is_empty()).collect()
});
/// Under a room of this storey or its eaves.
fn roofed(t: &Place, p: Vec2, storey: usize) -> bool {
    t.inside(p, storey) || around(p, EAVES).any(|q| t.inside(q, storey))
}
/// A bit for each haunt, by cell. Four higher ones for the same ground in a lair, which is open only
/// to those who live there.
const INDOORS: u8 = 4;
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
            let housed = housed(p);
            // The map knows no storeys: whoever walked up there would not find down again.
            let lair = |t: &&Place| roofed(t, p, 0) && !t.on_stairs(p, 0, STAIRS);
            if !foot && !bank || housed && !LAIRS.iter().any(lair) {
                return 0;
            }
            let bits = Haunt::Meadow.bit(foot && !deck && !wet(p))
                | Haunt::Prowl.bit(foot && (deck || water < SHOAL))
                | Haunt::Bank.bit(bank);
            if housed { bits << INDOORS } else { bits }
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
    /// Who it is, if that matters: a lair is open to its own animals only.
    kind: Option<Beast>,
    world: bool,
    below: bool,
}
impl Ground {
    const MEADOW: Self = Self {
        haunt: Haunt::Meadow,
        kind: None,
        world: true,
        below: false,
    };
    pub fn of(kind: Beast, land: &Land) -> Self {
        Self {
            haunt: kind.row().haunt,
            kind: Some(kind),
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
            let bit = self.haunt.bit(true);
            return index(cell(p)).is_some_and(|i| {
                OPEN[i] & bit != 0 || OPEN[i] & bit << INDOORS != 0 && self.lives(p)
            });
        }
        p.abs().max_element() < EDGE - 0.5
            && match self.haunt {
                Haunt::Meadow => around(p, BANK).all(|q| land::depth(q) == 0.),
                Haunt::Prowl => land::depth(p) < SHOAL,
                Haunt::Bank => p.distance(POND) < POOL + BANKS,
            }
    }
    /// Whether a leap may end here, on land where it does not go else.
    pub fn beyond(self, p: Vec2) -> bool {
        let land = Self {
            haunt: Haunt::Prowl,
            ..self
        };
        self.free(p) || land.free(p)
    }
    /// Whether this is the house it lives in.
    fn lives(self, p: Vec2) -> bool {
        self.kind.is_some_and(|kind| lair(kind, p))
    }
    /// Whether it got onto the stairs or the upper floor of its own house, or onto something that
    /// stands there. It does not go there by itself, see `OPEN`.
    pub fn strays(self, p: Vec2, lift: f32) -> bool {
        self.world
            && !self.below
            && self.lives(p)
            && (!self.free(p) || lift - WORLD.stand(p, 0.) > LOST)
    }
    /// The next place on the way from there back to its own floor, down the stairs as somebody walks them. The
    /// nearest place as the crow flies may lie behind their wall.
    pub fn way_down(self, from: Vec2, lift: f32) -> Option<Vec2> {
        let mut seen = HashSet::from([(cell(from), foot::storey(lift))]);
        // Each place with the one before it on the way.
        let mut all = vec![(from, lift, 0)];
        let mut i = 0;
        while let Some(&(at, height, _)) = all.get(i) {
            if i > 0 && !self.strays(at, height) {
                let mut way = vec![i];
                while let Some(&k) = way.last().filter(|k| **k > 0) {
                    way.push(all[k].2);
                }
                // As far along it as a straight line leads.
                let near = way.iter().rev().skip(1).take(4).map(|k| all[*k].0);
                let free = |p: &Vec2| WORLD.slide(from, *p, lift).0.distance(*p) < 0.05;
                return near.clone().take_while(free).last().or(near.clone().next());
            }
            for way in (-1..=1).flat_map(|x| (-1..=1).map(move |y| ivec2(x, y))) {
                let there = cell(at) + way;
                // With the whole body, which finds room beside a wall only off the middle.
                let middle = WORLD.low + (there.as_vec2() + 0.5) * PACE;
                let to = WORLD.slide(at, middle, height).0;
                let y = WORLD.stand(to, height);
                if cell(to) == there
                    && (y - height).abs() < STEEP
                    && WORLD.room(to, y)
                    && seen.insert((there, foot::storey(y)))
                {
                    all.push((to, y, i));
                }
            }
            i += 1;
        }
        None
    }
    /// Whether whoever stands here is out of its reach, behind the walls of a house that is not its
    /// own.
    pub fn shelters(self, p: Vec2) -> bool {
        self.world && !self.below && !sky(p) && !self.lives(p)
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
                    if roofed(t, p, storey) {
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
/// Whether this is a place in the lair of a kind where it can stand.
pub fn den(kind: Beast, p: Vec2) -> bool {
    let bit = kind.row().haunt.bit(true) << INDOORS;
    index(cell(p)).is_some_and(|i| OPEN[i] & bit != 0) && lair(kind, p)
}
/// Where somebody who was thrown on the stairs or a wall of the house it lives in gets up: beside
/// it on its own floor, for it knows no way down. Nothing for everyone else.
pub(crate) fn back_down(kind: Beast, p: Vec2, lift: f32) -> Option<(Vec2, f32)> {
    let ground = Ground {
        haunt: kind.row().haunt,
        kind: Some(kind),
        world: true,
        below: false,
    };
    if lift < -1. || !ground.lives(p) || lift < 1. && ground.free(p) {
        return None;
    }
    foot::dry(p, 0., |q| ground.free(q))
}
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
