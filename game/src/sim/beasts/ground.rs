//! Where animals go by themselves: dry ground under the open sky.
use crate::{
    build::{
        TOWN,
        land::{LAND, Shape, to_segment},
    },
    sim::{
        WORLD, foot, land,
        start::{GROWN, START},
    },
    terrain::TERRAIN,
};
use glam::{IVec2, Vec2, ivec2};
use std::sync::LazyLock;

/// Metres from one looked at place to the next.
const PACE: f32 = 0.5;
/// Metres to the water, to a room, to the middle of a trunk, and around the start without animals.
const BANK: f32 = 0.6;
const WALL: f32 = 0.4;
const TRUNK: f32 = 0.6;
const CLEAR: f32 = 12.;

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
    TERRAIN.shore(p) > -BANK || around(p, BANK).any(|q| land::depth(q) > 0.)
}
/// In a house, or a step from going through its door.
fn housed(p: Vec2) -> bool {
    let mut houses = TOWN.iter().filter(|t| t.is_building());
    houses.any(|t| {
        let near = t.middle().distance(p) < t.reach + 1.;
        near && (t.inside(p, 0) || around(p, WALL).any(|q| t.inside(q, 0)))
    })
}
static OPEN: LazyLock<Vec<bool>> = LazyLock::new(|| {
    let n = size();
    let cells = (0..n.y).flat_map(|z| (0..n.x).map(move |x| ivec2(x, z)));
    let mut open: Vec<_> = cells
        .map(|c| {
            let p = WORLD.low + (c.as_vec2() + 0.5) * PACE;
            foot::walkable(p) && !wet(p) && TERRAIN.deck(p).is_none() && !housed(p)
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
                    open[i] = false;
                }
            }
        }
    }
    open
});
/// Whether an animal goes here of its own will.
pub fn open(p: Vec2) -> bool {
    index(cell(p)).is_some_and(|i| OPEN[i])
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
/// Whether an animal can live here: no road, no field and not close to the start. A yard is fine.
pub fn pasture(p: Vec2) -> bool {
    open(p)
        && TERRAIN.shore(p) < -1.
        && TERRAIN.field(p).is_none()
        && LAND.at(p)[3] > 0.7
        && START.distance(p) > CLEAR
        && (PATHS.iter()).all(|([a, b], half)| to_segment(p, *a, *b) > half + 0.5)
}
