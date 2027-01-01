//! The round map: shapes in world space, moved and turned as one stiff picture.
//!
//! A `Chart` holds the land as a list of features with bounds. It is made once per
//! layout. Each frame only picks the features in view and moves their points.
use super::{
    Motion,
    atlas::Icon,
    layout::{self, Spot},
    page::*,
};
use crate::grounds::Session;
use bellward_effects::{
    Camera, Range,
    build::{
        Place, TOWN,
        land::{self as ground, Soil},
        plan::{Cells, border},
    },
    sim::{
        Body, Snapshot, land, stakes,
        teleport::{CIRCLES, rings},
    },
    terrain::{CRATER, Crop, Site, Span, TERRAIN, cave},
};
use bevy::math::{Vec2, Vec3};

/// Metres from the middle of the map to its rim, per zoom step.
pub const REACH: [f32; 4] = [8., 13., 21., 44.];
/// Metres between two points of a road.
const PATH_STEP: f32 = 0.75;
/// Narrower patches of ground, in metres, are not on the map.
const SMALLEST: f32 = 1.6;
/// Points in one feature of a long line.
const PIECE: usize = 16;
/// From the middle of a teleport circle to its stones, in metres.
const RING: f32 = 3.1;
/// The river and the sea come in square pieces of this many cells, each this many metres wide.
const BLOCK: i32 = 16;
const CELL: f32 = 1.;
/// Page units.
const SHORE_WIDTH: f32 = 2.2;
const SYMBOL: f32 = 12.8;
const SIGIL: f32 = 23.;
const RING_WIDTH: f32 = 2.4;
const DOT: f32 = 1.5;
const TRIANGLE: Vec2 = Vec2::new(5.8, 8.8);

const LAND: u32 = 0x2d3c39;
const WATER: u32 = 0x294864;
/// Between the pieces of the island in the sky, and as far round it as this map reaches from there.
const SKY: u32 = 0x8398bb;
const SHORE: u32 = 0x74958e;
const PATH: u32 = 0x655757;
const PAVED: u32 = 0x777278;
const BOARDS: u32 = 0x8b7058;
const HOUSE: u32 = 0x9b8672;
const WALLS: u32 = 0x3a2f30;
const ROCK: u32 = 0x55585c;
const CLIFF: u32 = 0x85868a;
const STONES: u32 = 0xa3a4a6;
const ITEM: u32 = 0xdfc091;
const FALLEN: u32 = 0x9a928a;
const PLAYER: u32 = 0xfff0cf;
/// The player's own grave.
const GRAVE: u32 = 0xc3dbe6;
/// Muted coat colors, in the order of `grounds::HUMANS`.
const TONES: [u32; 7] = [
    0x8fc0b4, 0xd59e75, 0xd6c97b, 0x99b3d4, 0xbe9fbe, 0xcd8879, 0x8fa45c,
];

/// How the map lies: the ground directions of its right and its lower side.
#[derive(Clone, Copy)]
pub struct Lie {
    right: Vec2,
    down: Vec2,
}
impl Lie {
    pub fn new(turning: bool, cam: &Camera) -> Self {
        let [right, down] = if turning {
            [cam.walk(Vec2::X), cam.walk(Vec2::Y)]
        } else {
            [Vec2::X, Vec2::Y]
        };
        Self { right, down }
    }
    /// A step on the ground as a step on the map: x to the right, y down.
    pub fn on(self, step: Vec2) -> Vec2 {
        Vec2::new(step.dot(self.right), step.dot(self.down))
    }
    pub fn north(self) -> Vec2 {
        self.on(Vec2::NEG_Y)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mark {
    /// A teleport circle in which the player has never stood, and one that it knows.
    Ring(usize),
    Sigil(usize),
    Tree,
    Rock,
    Lantern,
    Item,
    /// Someone else. On the rim when out of reach.
    Person(usize),
    /// Whose grave. A ghost's own is on the rim when out of reach.
    Grave(usize),
}
impl Mark {
    fn picture(self) -> Option<&'static str> {
        match self {
            Self::Tree => Some("map-tree"),
            Self::Rock => Some("map-rock"),
            Self::Lantern => Some("map-lantern"),
            _ => None,
        }
    }
}
/// A corner of a triangle on the ground. It may stick out along `normal` by a
/// width on the page, plus physical pixels for a soft edge.
#[derive(Clone, Copy)]
struct Corner {
    at: Vec2,
    normal: Vec2,
    out: f32,
    soft: f32,
    color: Vec3,
    a: f32,
}
enum Shape {
    Area(Vec<Corner>),
    /// An upright symbol, and the actor that must still stand.
    Symbol(Mark, Option<usize>),
}
struct Feature {
    low: Vec2,
    high: Vec2,
    shape: Shape,
}
impl Feature {
    fn symbol(mark: Mark, at: Vec2, actor: Option<usize>) -> Self {
        Self {
            low: at,
            high: at,
            shape: Shape::Symbol(mark, actor),
        }
    }
    fn area(corners: Vec<Corner>) -> Self {
        let ends = |f: fn(Vec2, Vec2) -> Vec2| corners.iter().map(|c| c.at).reduce(f).unwrap();
        Self {
            low: ends(Vec2::min),
            high: ends(Vec2::max),
            shape: Shape::Area(corners),
        }
    }
    fn distance(&self, at: Vec2) -> f32 {
        at.distance(at.clamp(self.low, self.high))
    }
}

/// The land of one layout.
pub struct Chart {
    /// Areas from the lowest up, then symbols.
    features: Vec<Feature>,
    scenery: Vec<(Body, Vec2)>,
    /// The symbols name their things by number, and those begin after the people.
    people: usize,
    pub large: bool,
}
fn scenery(s: &Snapshot) -> impl Iterator<Item = (Body, Vec2)> {
    let people = s.play.as_ref().unwrap().fighters.len();
    s.actors.iter().skip(people).map(|a| (a.kind, a.at))
}
impl Chart {
    pub fn new(s: &Snapshot) -> Self {
        let outline: Vec<_> = (0..72)
            .map(|i| land::contour(i as f32 * std::f32::consts::TAU / 72., 1.))
            .collect();
        let mut features = vec![];
        if !TERRAIN.coast.is_empty() {
            let color = bellward_effects::terrain::Area::Hills.color();
            features.push(plot(&TERRAIN.coast, color, color));
            for (kind, rim) in &TERRAIN.districts {
                let border = rim.iter().step_by(5).copied().collect::<Vec<_>>();
                features.push(plot(&border, kind.color(), kind.color()));
            }
            let [a, b] = TERRAIN.grove;
            let color = bellward_effects::terrain::Area::Road.color();
            features.push(plot(
                &[a, Vec2::new(b.x, a.y), b, Vec2::new(a.x, b.y)],
                color,
                color,
            ));
        }
        for piece in TERRAIN.isle.iter().flat_map(|i| &i.pieces) {
            let color = bellward_effects::terrain::Area::Hills.color();
            features.push(plot(&piece.rim, color, color));
        }
        features.extend(open_water());
        for b in TERRAIN.isle.iter().flat_map(|i| &i.bridges) {
            features.extend(road(&steps(&b.line), b.half, BOARDS));
        }
        features.push(water(&outline));
        for c in &TERRAIN.cliffs {
            features.push(plot(&c.rim, ROCK, CLIFF));
        }
        for f in &TERRAIN.fields {
            let (x, z) = (f.size.x * 0.5, f.size.y * 0.5);
            let turn = Vec2::from_angle(-f.turn.to_radians());
            let rim =
                [(-x, -z), (x, -z), (x, z), (-x, z)].map(|p| f.at + turn.rotate(Vec2::from(p)));
            let tone = match f.crop {
                Crop::Wheat => 0x857248,
                Crop::Soil => 0x5b483f,
                _ => 0x4c6241,
            };
            features.push(plot(&rim, tone, tone));
        }
        for (half, path) in &TERRAIN.trails {
            features.extend(road(path, *half, 0xb29064));
        }
        features.extend(road(
            &steps(&bellward_effects::terrain::LAVA),
            1.65,
            0xe16431,
        ));
        for &m in &TERRAIN.landmarks {
            let (x, z, color) = match m.site {
                Site::Tomb => (6., 2.4, 0xdec090),
                Site::Caravan => (2., 1.5, 0xaf6141),
                Site::SunRock => (2.3, 1.56, 0xa67854),
                Site::Local(id, r) => {
                    let Some(color) = TERRAIN.models[id].color else {
                        continue;
                    };
                    (r * 0.74, r * 0.52, color)
                }
                Site::Urn => continue,
            };
            let corners = [(-x, -z), (x, -z), (x, z), (-x, z)].map(|p| m.place(Vec2::from(p)));
            features.push(plot(&corners, color, 0x4c3634));
        }
        let ways = TOWN.iter().flat_map(|p| &p.patches).filter(|p| !p.foot);
        for p in ways {
            let (low, high) = p.shape.bounds();
            if (high - low).min_element() < SMALLEST {
                // The ground at the foot of a post.
                continue;
            }
            let tone = match p.soil {
                Soil::Dirt | Soil::Gravel | Soil::Steps => PATH,
                Soil::Flags | Soil::Cobbles => PAVED,
                Soil::Planks => BOARDS,
                Soil::Grass | Soil::Mulch | Soil::Tilled | Soil::Water => continue,
            };
            match &p.shape {
                ground::Shape::Line(points, half) => {
                    features.extend(road(&steps(points), *half, tone));
                }
                ground::Shape::Area(points) => features.push(plot(points, tone, tone)),
            }
        }
        for d in &TERRAIN.decks {
            let tone = if matches!(d.span, Span::Stone) {
                PAVED
            } else {
                BOARDS
            };
            features.extend(road(&steps(&[d.a, d.b]), d.width * 0.5, tone));
        }
        features.extend(TOWN.iter().filter(|p| p.is_building()).filter_map(house));
        let people = s.play.as_ref().unwrap().fighters.len();
        for (i, (kind, at)) in scenery(s).enumerate() {
            let mark = match kind {
                Body::Post => Mark::Tree,
                Body::Rock => Mark::Rock,
                Body::Person | Body::Beast(_) | Body::Gone => continue,
            };
            features.push(Feature::symbol(mark, at, Some(people + i)));
        }
        features.extend(
            TERRAIN
                .lanterns
                .iter()
                .map(|at| Feature::symbol(Mark::Lantern, *at, None)),
        );
        Self {
            features,
            scenery: scenery(s).collect(),
            people: s.play.as_ref().unwrap().fighters.len(),
            large: false,
        }
    }
    pub fn fits(&self, s: &Snapshot) -> bool {
        self.people == s.play.as_ref().unwrap().fighters.len()
            && self.scenery.iter().copied().eq(scenery(s))
    }
    /// A made-up world of 500 by 500 m with 5,000 features, for timing.
    pub fn large(s: &Snapshot) -> Self {
        let mut seed = 7u32;
        let mut roll = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 8) as f32 / 16777216.
        };
        let mut place = || (Vec2::new(roll(), roll()) - 0.5) * 500.;
        let mut features = vec![];
        for _ in 0..40 {
            let shift = place() - land::contour(0., 0.);
            let outline: Vec<_> = (0..72)
                .map(|i| shift + land::contour(i as f32 * std::f32::consts::TAU / 72., 1.))
                .collect();
            features.push(water(&outline));
        }
        for k in 0..8 {
            let y = (k as f32 - 3.5) * 60. + 30.;
            let line: Vec<_> = (0..=666)
                .map(|i| -250. + i as f32 * PATH_STEP)
                .map(|x| Vec2::new(x, y + 9. * (x * 0.05 + y).sin()))
                .collect();
            features.extend(road(&line, 0.78, PATH));
        }
        while features.len() < 5000 {
            let mark = match features.len() % 25 {
                0 => Mark::Lantern,
                1..=5 => Mark::Rock,
                _ => Mark::Tree,
            };
            features.push(Feature::symbol(mark, place(), None));
        }
        Self {
            features,
            scenery: scenery(s).collect(),
            people: s.play.as_ref().unwrap().fighters.len(),
            large: true,
        }
    }
    /// The features that reach into a circle, in drawing order.
    fn seen(&self, at: Vec2, reach: f32) -> impl Iterator<Item = &Feature> {
        self.features
            .iter()
            .filter(move |f| f.distance(at) <= reach)
    }
}

fn corner(at: Vec2, rgb: u32) -> Corner {
    Corner {
        at,
        normal: Vec2::ZERO,
        out: 0.,
        soft: 0.,
        color: linear(rgb),
        a: 1.,
    }
}
/// Two triangles between two pairs of corners.
fn join(all: &mut Vec<Corner>, a: [Corner; 2], b: [Corner; 2]) {
    all.extend([a[0], a[1], b[1], b[1], b[0], a[0]]);
}
/// A closed shape with a shore line around it.
fn water(outline: &[Vec2]) -> Feature {
    let mut all: Vec<_> = triangles(outline)
        .into_iter()
        .map(|i| corner(outline[i], WATER))
        .collect();
    let n = outline.len();
    let ring = |i: usize| {
        let along = outline[(i + 1) % n] - outline[(i + n - 1) % n];
        let normal = along.perp().normalize_or_zero();
        edge(outline[i % n], normal, SHORE_WIDTH, SHORE)
    };
    for i in 0..n {
        let (a, b) = (ring(i), ring(i + 1));
        for k in 0..3 {
            join(&mut all, [a[k], a[k + 1]], [b[k], b[k + 1]]);
        }
    }
    Feature::area(all)
}
fn aloft(p: Vec2) -> bool {
    let near = |i: &bellward_effects::terrain::Isle| {
        p.cmpge(i.low - 44.).all() && p.cmplt(i.high + 44.).all()
    };
    TERRAIN.isle.as_ref().is_some_and(near)
}
/// The water of the river and the sea, from the same map as the game's.
fn open_water() -> Vec<Feature> {
    let n = ((TERRAIN.high - TERRAIN.low) / CELL).ceil().as_ivec2() + 24;
    let from = TERRAIN.low - 12. * CELL;
    let place = |i: i32, j: i32| from + Vec2::new(i as f32, j as f32) * CELL;
    // Away from the water.
    let out = |p: Vec2| {
        let d = |step: Vec2| TERRAIN.shore(p - step) - TERRAIN.shore(p + step);
        Vec2::new(d(Vec2::X * 0.5), d(Vec2::Y * 0.5)).normalize_or_zero()
    };
    let mut features = vec![];
    for block in 0..(n.x / BLOCK + 1) * (n.y / BLOCK + 1) {
        let (bx, by) = (block % (n.x / BLOCK + 1), block / (n.x / BLOCK + 1));
        let (mut fill, mut rim) = (vec![], vec![]);
        for j in by * BLOCK..(by + 1) * BLOCK {
            // Whole cells of a row go together.
            let mut whole: Option<(i32, u32)> = None;
            for i in bx * BLOCK..=(bx + 1) * BLOCK {
                let ring = [(0, 0), (1, 0), (1, 1), (0, 1)].map(|(x, y)| place(i + x, j + y));
                let deep = ring.map(|p| TERRAIN.shore(p));
                let wet = deep.iter().filter(|d| **d > 0.).count();
                let tone = if aloft(ring[0]) { SKY } else { WATER };
                let goes_on = wet == 4 && i < (bx + 1) * BLOCK;
                if let Some((first, was)) = whole.filter(|w| !goes_on || w.1 != tone) {
                    let [a, b] = [first, i].map(|i| [place(i, j), place(i, j + 1)]);
                    let tint = |p| corner(p, was);
                    join(&mut fill, a.map(tint), b.map(tint));
                    whole = None;
                }
                if goes_on {
                    whole.get_or_insert((i, tone));
                    continue;
                }
                if wet == 0 || i == (bx + 1) * BLOCK {
                    continue;
                }
                let (mut wetted, mut cuts) = (vec![], vec![]);
                for k in 0..4 {
                    let l = (k + 1) % 4;
                    if deep[k] > 0. {
                        wetted.push(ring[k]);
                    }
                    if (deep[k] > 0.) != (deep[l] > 0.) {
                        // The bank may bend in the middle of the metre. Use its half-metre sample.
                        let mid = ring[k].lerp(ring[l], 0.5);
                        let d = TERRAIN.shore(mid);
                        let p = if (deep[k] > 0.) == (d > 0.) {
                            mid.lerp(ring[l], d / (d - deep[l]))
                        } else {
                            ring[k].lerp(mid, deep[k] / (deep[k] - d))
                        };
                        wetted.push(p);
                        cuts.push(p);
                    }
                }
                for k in 1..wetted.len() - 1 {
                    let points = [wetted[0], wetted[k], wetted[k + 1]];
                    fill.extend(points.map(|p| corner(p, tone)));
                }
                for pair in cuts.chunks_exact(2) {
                    let [a, b] = [pair[0], pair[1]].map(|p| edge(p, out(p), SHORE_WIDTH, SHORE));
                    for k in 0..3 {
                        join(&mut rim, [a[k], a[k + 1]], [b[k], b[k + 1]]);
                    }
                }
            }
        }
        fill.extend(rim);
        if !fill.is_empty() {
            features.push(Feature::area(fill));
        }
    }
    features
}
/// Across a line on the map: soft, full, full, soft.
fn edge(at: Vec2, normal: Vec2, width: f32, rgb: u32) -> [Corner; 4] {
    [(-1., 1.), (-1., 0.), (1., 0.), (1., 1.)].map(|(side, soft)| Corner {
        normal,
        out: side * width * 0.5,
        soft: side * soft,
        a: 1. - soft,
        ..corner(at, rgb)
    })
}
/// The stones of a teleport circle.
fn ring(at: Vec2) -> Vec<Corner> {
    let cut = |i: usize| {
        let out = Vec2::from_angle(i as f32 * std::f32::consts::TAU / 40.);
        edge(at + out * RING, out, RING_WIDTH, STONES)
    };
    let mut all = vec![];
    for i in 0..40 {
        let (a, b) = (cut(i), cut(i + 1));
        for k in 0..3 {
            join(&mut all, [a[k], a[k + 1]], [b[k], b[k + 1]]);
        }
    }
    all
}
fn stroke(all: &mut Vec<Corner>, a: Vec2, b: Vec2, width: f32, rgb: u32) {
    let normal = (b - a).perp().normalize_or_zero();
    let [a, b] = [a, b].map(|p| edge(p, normal, width, rgb));
    for k in 0..3 {
        join(all, [a[k], a[k + 1]], [b[k], b[k + 1]]);
    }
}
/// An outline filled with one tone and drawn round with another.
fn plot(outline: &[Vec2], fill: u32, rim: u32) -> Feature {
    let mut all: Vec<_> = triangles(outline)
        .into_iter()
        .map(|i| corner(outline[i], fill))
        .collect();
    for (i, &a) in outline.iter().enumerate() {
        stroke(&mut all, a, outline[(i + 1) % outline.len()], 1.4, rim);
    }
    Feature::area(all)
}
/// All floors and walls of a building seen from above.
fn house(p: &Place) -> Option<Feature> {
    let mut rooms = Cells::new();
    let mut decks = Cells::new();
    for s in &p.site.plan.storeys {
        for (from, to) in [(&s.rooms, &mut rooms), (&s.decks, &mut decks)] {
            for (at, c) in from {
                to.entry(*at).and_modify(|a| a.0 |= c.0).or_insert(*c);
            }
        }
    }
    let mut all = vec![];
    for (cells, tone, width) in [(&decks, BOARDS, 0.8), (&rooms, HOUSE, 1.6)] {
        for piece in ground::pieces(cells) {
            let points: Vec<_> = piece.iter().map(|q| p.site.to_world(*q)).collect();
            all.extend(
                triangles(&points)
                    .into_iter()
                    .map(|i| corner(points[i], tone)),
            );
        }
        for (e, _) in border(cells) {
            let [a, b] = [e.0, e.1].map(|q| p.site.to_world(ground::metres(q)));
            stroke(&mut all, a, b, width, WALLS);
        }
    }
    // A ruin may have nothing but walls.
    for e in p.site.plan.storeys.iter().flat_map(|s| s.walls.keys()) {
        let [a, b] = [e.0, e.1].map(|q| p.site.to_world(ground::metres(q)));
        stroke(&mut all, a, b, 1.6, WALLS);
    }
    (!all.is_empty()).then(|| Feature::area(all))
}
/// A line with a point at least every `PATH_STEP` metres.
fn steps(points: &[Vec2]) -> Vec<Vec2> {
    let mut line = vec![points[0]];
    for w in points.windows(2) {
        let n = (w[0].distance(w[1]) / PATH_STEP).ceil().max(1.);
        line.extend((1..=n as usize).map(|i| w[0].lerp(w[1], i as f32 / n)));
    }
    line
}
/// A line of even width, cut into short features so that only the near ones are drawn.
fn road(line: &[Vec2], half: f32, rgb: u32) -> Vec<Feature> {
    let last = line.len() - 1;
    let cut = |i: usize| {
        let along = line[(i + 1).min(last)] - line[i.saturating_sub(1)];
        let normal = along.perp().normalize_or_zero();
        [(-1., 1.), (-1., 0.), (1., 0.), (1., 1.)].map(|(side, soft)| Corner {
            normal,
            soft: side * soft,
            a: 1. - soft,
            ..corner(line[i] + normal * (side * half), rgb)
        })
    };
    let piece = |first: usize| {
        let mut all = vec![];
        for i in first..(first + PIECE).min(last) {
            let (a, b) = (cut(i), cut(i + 1));
            for k in 0..3 {
                join(&mut all, [a[k], a[k + 1]], [b[k], b[k + 1]]);
            }
        }
        Feature::area(all)
    };
    (0..last).step_by(PIECE).map(piece).collect()
}
/// Cut a simple outline into triangles, as indices.
fn triangles(outline: &[Vec2]) -> Vec<usize> {
    let turn = |a: Vec2, b: Vec2, c: Vec2| (b - a).perp_dot(c - b);
    let area: f32 = (0..outline.len())
        .map(|i| outline[i].perp_dot(outline[(i + 1) % outline.len()]))
        .sum();
    let mut left: Vec<usize> = (0..outline.len()).collect();
    if area < 0. {
        left.reverse();
    }
    let mut all = vec![];
    while left.len() > 2 {
        let n = left.len();
        let ear = (0..n).find(|&i| {
            let ids = [left[(i + n - 1) % n], left[i], left[(i + 1) % n]];
            let [a, b, c] = ids.map(|i| outline[i]);
            turn(a, b, c) > 0.
                && left.iter().filter(|i| !ids.contains(i)).all(|&i| {
                    let p = outline[i];
                    turn(a, b, p) < 0. || turn(b, c, p) < 0. || turn(c, a, p) < 0.
                })
        });
        // Only a line that crosses itself has no ear.
        let i = ear.unwrap_or(0);
        all.extend([left[(i + n - 1) % n], left[i], left[(i + 1) % n]]);
        left.remove(i);
    }
    all
}

/// Every mark in view, as a share of the map radius from the middle, in drawing order.
fn marks(s: &Snapshot, chart: &Chart, lie: Lie, reach: f32) -> Vec<(Mark, Vec2)> {
    let play = s.play.as_ref().unwrap();
    let (me, lift) = (s.self_of(s.you()).at, s.self_of(s.you()).lift);
    let under = cave::below(me, lift);
    let same = |i: usize| cave::below(s.actors[i].at, s.actors[i].lift) == under;
    let near = |at: Vec2| lie.on(at - me) / reach;
    // Symbols at the rim are cut by it, so take those just outside as well.
    let slack = SYMBOL * 0.5 / layout::MAP;
    let mut all: Vec<_> = chart
        .seen(me, reach * (1. + slack))
        .filter_map(|f| match f.shape {
            Shape::Symbol(mark, actor)
                if actor.map_or(!under, |i| s.actors[i].hp > 0. && same(i)) =>
            {
                Some((mark, near(f.low)))
            }
            _ => None,
        })
        .collect();
    // The nearer to the lower side, the further in front.
    all.sort_by(|a, b| a.1.y.total_cmp(&b.1.y));
    let circles = rings().iter().enumerate().filter(|_| !under);
    let seen = circles.filter(|(_, c)| c.at.distance(me) < reach * (1. + 2. * slack) + RING);
    for (i, c) in seen {
        if play.fighters[s.you()].knows(i) {
            all.push((Mark::Sigil(i), near(c.at)));
        } else {
            // It lies flat, below all that stands.
            all.insert(0, (Mark::Ring(i), near(c.at)));
        }
    }
    all.extend(
        s.item_marks(s.you(), reach)
            .map(|at| (Mark::Item, near(at))),
    );
    all.extend(play.graves.iter().filter(|_| !under).filter_map(|g| {
        let at = near(g.at);
        let own = g.owner == s.you();
        (own || at.length() < 1.).then_some((Mark::Grave(g.owner), at.clamp_length_max(1.)))
    }));
    let bodies = (0..play.fighters.len())
        .filter(|&j| j != s.you() && same(j))
        .filter(|&j| s.actors[j].kind != Body::Gone && play.fighters[j].beast.is_none());
    all.extend(bodies.map(|j| {
        let at = near(s.actors[j].at);
        (Mark::Person(j), at.clamp_length_max(1.))
    }));
    all
}

pub fn paint(o: &mut Page, p: &Session, g: &Range, m: &Motion) {
    let Some(chart) = &m.chart else { return };
    let size = Vec2::new(o.w, o.h);
    let (c, r) = layout::map(size);
    let s = super::state(g);
    let me = s.self_of(s.you());
    let lie = Lie::new(p.turning, &g.frame.cam);
    // The zoom glides between steps.
    let reach = m.reach;
    let k = r / reach;
    let underground = cave::below(me.at, me.lift);
    o.disc(c, r, if underground { 0x171524 } else { LAND }, 1.);
    let first = o.dots.len();
    let pixel = 1. / o.scale;
    let area = |o: &mut Page, corners: &[Corner]| {
        for q in corners {
            let at = c + lie.on(q.at - me.at) * k + lie.on(q.normal) * (q.out + q.soft * pixel);
            o.flat(at, q.color, q.a);
        }
    };
    if underground {
        let mut strip = |a: Vec2, b: Vec2, tint| {
            if me.at.distance(me.at.clamp(a, b)) > reach {
                return;
            }
            let quad = [a, Vec2::new(b.x, a.y), b, Vec2::new(a.x, b.y)];
            for i in [0, 1, 2, 2, 3, 0] {
                o.flat(c + lie.on(quad[i] - me.at) * k, linear(tint), 1.);
            }
        };
        for &(a, b) in &cave::PLAN.walls {
            strip(a, b, 0x52475c);
        }
        for &(a, b) in &cave::PLAN.ground {
            // A raised floor is paler.
            let high = cave::shelf(a + cave::PITCH / 2.);
            let tint = [0x6b6977, 0x7b7886, 0x8a8793][(high / 0.35).round() as usize];
            strip(a, b, tint);
        }
        if me.at.distance(cave::GATE) < reach + 22. {
            for z in -34..32 {
                for x in -18..18 {
                    let at = cave::GATE + Vec2::new(x as f32, z as f32) * 0.5;
                    let middle = at + 0.25;
                    let drop = cave::drop(middle);
                    if drop <= 0. {
                        continue;
                    }
                    let tint = if cave::on_bridge(middle) {
                        0x9a8f86
                    } else if cave::lake(middle) > 0. {
                        0x36767e
                    } else if drop < cave::DROP {
                        0x85808c
                    } else {
                        0x43424f
                    };
                    strip(at, at + 0.5, tint);
                }
            }
        }
        if me.at.distance(cave::POOL) < reach + 7. {
            for z in -10..10 {
                for x in -13..13 {
                    let at = cave::POOL + Vec2::new(x as f32, z as f32) * 0.5;
                    if cave::depth(at + 0.25) > 0. {
                        strip(at, at + 0.5, 0x36767e);
                    }
                }
            }
        }
        for m in cave::mouths() {
            strip(
                cave::foot(m) - Vec2::X * cave::HALF,
                cave::top(m) + Vec2::X * cave::HALF,
                0xdcb683,
            );
        }
    } else {
        for f in chart.seen(me.at, reach) {
            let Shape::Area(corners) = &f.shape else {
                break;
            };
            area(o, corners);
        }
        let distance = CRATER.distance(me.at);
        for radius in stakes::RINGS {
            if (radius - distance).abs() > reach + 1. {
                continue;
            }
            let count = (std::f32::consts::TAU * radius * k / 6.).ceil();
            for i in 0..count as usize {
                let q =
                    CRATER + Vec2::from_angle(std::f32::consts::TAU * i as f32 / count) * radius;
                if q.distance_squared(me.at) <= reach * reach {
                    o.disc(c + lie.on(q - me.at) * k, 1.3, BAD, 0.95);
                }
            }
        }
    }
    let all = marks(s, chart, lie, reach);
    // Far out, whole woods are in view.
    let symbol = SYMBOL * (REACH[2] / reach.max(REACH[2])).powf(0.75);
    for &(mark, at) in &all {
        if let Some(name) = mark.picture() {
            o.sharp(Icon::named(name), c + at * r, symbol, 1.);
        } else if let Mark::Ring(i) = mark {
            area(o, &ring(CIRCLES[i].at));
        } else if let Mark::Sigil(i) = mark {
            o.sharp(Icon::sigil(i), c + at * r, SIGIL, 1.);
        }
    }
    o.cut(first, c, r);
    for (mark, at) in all {
        let q = c + at * r;
        match mark {
            Mark::Item => o.disc(q, DOT, ITEM, 1.),
            Mark::Grave(owner) => {
                let tone = if owner == s.you() { GRAVE } else { FALLEN };
                if at.length() > 0.96 {
                    let dir = at.normalize();
                    o.triangle(c + dir * (r - 8.5), dir, TRIANGLE * 1.5, tone);
                } else {
                    let stone = Rect::new(q.x - 3., q.y - 5., 6., 8.);
                    o.fill(stone.grow(1.), 3., INK, 0.9);
                    o.fill(stone, 2.5, tone, 1.);
                    o.fill(Rect::new(q.x - 5., q.y + 3., 10., 2.), 0., tone, 1.);
                }
            }
            Mark::Person(j) => {
                let tone = TONES[s.play.as_ref().unwrap().fighters[j].human];
                if at.length() > 0.96 {
                    let dir = at.normalize();
                    o.triangle(c + dir * (r - 5.5), dir, TRIANGLE * 0.9, tone);
                } else if s.actors[j].hp > 0. {
                    let dir = lie.on(s.actors[j].dir).normalize_or(Vec2::NEG_Y);
                    o.triangle(q, dir, TRIANGLE, tone);
                } else {
                    for side in [Vec2::ONE, Vec2::new(1., -1.)] {
                        o.line(q - side * 2.6, q + side * 2.6, 1.5, FALLEN);
                    }
                }
            }
            _ => {}
        }
    }
    let dir = lie.on(me.dir).normalize_or(Vec2::NEG_Y);
    o.triangle(c, dir, TRIANGLE * 1.1, PLAYER);
    o.rim(c, r + layout::RIM, layout::RIM + 0.5);

    let north = layout::north(size, lie.north());
    let over = p.hover == Some(Spot::North);
    if over {
        o.slot(north.grow(-1.), None, true);
    }
    let q = north.middle();
    o.rimmed(q.x, q.y + 4.8, "N", SMALL, CREAM);
    for (spot, last) in [(Spot::ZoomIn, 0), (Spot::ZoomOut, REACH.len() - 1)] {
        let b = layout::zoom_button(size, spot == Spot::ZoomIn);
        let end = p.zoom == last;
        o.slot(b, None, p.hover == Some(spot) && !end);
        let tone = if end { GHOST } else { CREAM };
        let q = b.middle();
        o.fill(Rect::new(q.x - 4., q.y - 1., 8., 2.), 0., tone, 1.);
        if spot == Spot::ZoomIn {
            o.fill(Rect::new(q.x - 1., q.y - 4., 2., 8.), 0., tone, 1.);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bellward_effects::sim::{LIVE, Pad, Server, items};

    const YAWS: [f32; 5] = [0., 0.7, 1.9, -2.4, 4.];
    fn cam(yaw: f32, s: &Snapshot) -> Camera {
        let mut cam = Camera {
            yaw,
            ..Default::default()
        };
        cam.update(LIVE, s);
        cam
    }
    fn lies(s: &Snapshot) -> Vec<Lie> {
        YAWS.iter()
            .flat_map(|&yaw| [false, true].map(|turning| Lie::new(turning, &cam(yaw, s))))
            .collect()
    }
    #[test]
    fn a_felled_tree_and_a_taken_item_leave_the_map() {
        let mut server = Server::sandbox(35);
        let chart = Chart::new(server.snapshot());
        let count = |server: &Server, mark: Mark| {
            let s = server.snapshot();
            assert!(chart.fits(s));
            let all = marks(s, &chart, Lie::new(true, &cam(0.3, s)), 21.);
            all.iter().filter(|(m, _)| *m == mark).count()
        };
        let trees = count(&server, Mark::Tree);
        assert!(trees > 3);
        // The real beam fells the pine beside the start.
        let aim = server.snapshot().actors[6].at;
        for _ in 0..400 {
            if server.snapshot().actors[6].hp <= 0. {
                break;
            }
            let pad = Pad {
                aim,
                ground: aim,
                action: Some(bellward_effects::sim::Action::Cast(
                    bellward_effects::sim::Spell::Beam,
                )),
                power: 3,
                ..Default::default()
            };
            server.play_step([pad, Pad::default()]);
        }
        assert!(server.snapshot().actors[6].hp <= 0.);
        assert_eq!(count(&server, Mark::Tree), trees - 1);
        server.stand_on(items::index("A01").unwrap());
        server.play_step([Pad::default(); 2]);
        let near = count(&server, Mark::Item);
        let all = server.snapshot().play.as_ref().unwrap().items.len();
        assert!(near > 0 && near < all, "{near} of {all}");
        let pickup = true;
        let pad = Pad {
            pickup,
            ..Default::default()
        };
        server.play_step([pad, Pad::default()]);
        assert_eq!(count(&server, Mark::Item), near - 1);
        // Another layout needs another chart.
        assert!(!chart.fits(Server::grounds(36).snapshot()));
    }
    #[test]
    fn distances_are_the_same_in_every_direction_and_at_every_angle() {
        let server = Server::grounds(35);
        let s = server.snapshot();
        for lie in lies(s) {
            for i in 0..24 {
                let step = Vec2::from_angle(i as f32 * 0.2618) * 7.;
                assert!((lie.on(step).length() - 7.).abs() < 0.001);
                // Right angles stay right, so nothing is bent or mirrored.
                let turned = lie.on(step.perp()) - lie.on(step).perp();
                assert!(turned.length() < 0.001);
            }
        }
    }
    #[test]
    fn a_turning_map_matches_the_screen_and_a_still_one_keeps_north_up() {
        let server = Server::sandbox(35);
        let s = server.snapshot();
        for yaw in YAWS {
            let cam = cam(yaw, s);
            assert_eq!(Lie::new(false, &cam).north(), Vec2::NEG_Y);
            let lie = Lie::new(true, &cam);
            for uv in [
                Vec2::new(0.4, 0.),
                Vec2::new(0., -0.5),
                Vec2::new(-0.3, 0.3),
            ] {
                let step = cam.mouse(uv, 0.) - cam.mouse(Vec2::ZERO, 0.);
                let at = lie.on(step);
                assert!(at.x.signum() == uv.x.signum() || uv.x == 0. && at.x.abs() < 0.001);
                assert!(at.y.signum() == uv.y.signum() || uv.y == 0. && at.y.abs() < 0.001);
            }
        }
    }
    #[test]
    fn a_triangle_points_where_its_person_looks() {
        let mut page = Page::sized(1280., 720.);
        let server = Server::grounds(35);
        let s = server.snapshot();
        for yaw in YAWS {
            let cam = cam(yaw, s);
            for turning in [false, true] {
                let lie = Lie::new(turning, &cam);
                // Toward the upper side of the screen.
                let away = cam.walk(Vec2::NEG_Y);
                let dir = lie.on(away);
                let up = if turning { Vec2::NEG_Y } else { away };
                assert!(dir.distance(up) < 0.001);
                page.dots.clear();
                page.triangle(Vec2::ZERO, dir, TRIANGLE, PLAYER);
                // The tip is where the drawing's own y is -1.
                let place = |d: &Dot| {
                    let [x, y, _] = d.position;
                    Vec2::new((x + 1.) * 640., (1. - y) * 360.)
                };
                let ends = |tip: bool| {
                    let side: Vec<_> = [0, 1, 2, 4]
                        .into_iter()
                        .map(|i| &page.dots[i])
                        .filter(|d| (d.uv[1] < 0.) == tip)
                        .map(place)
                        .collect();
                    side.iter().sum::<Vec2>() / side.len() as f32
                };
                assert!((ends(true) - ends(false)).normalize().dot(dir) > 0.99);
            }
        }
    }
    #[test]
    fn people_outside_the_map_stay_on_its_rim() {
        let server = Server::grounds(35);
        let s = server.snapshot();
        let chart = Chart::new(s);
        let mut out = 0;
        for lie in lies(s) {
            for (mark, at) in marks(s, &chart, lie, 5.) {
                let Mark::Person(j) = mark else { continue };
                let away = s.actors[j].at - s.actors[0].at;
                assert!(lie.on(away).normalize().dot(at.normalize()) > 0.999);
                let far = away.length() > 5.;
                assert_eq!(at.length() > 0.999, far);
                assert!(at.length() < 1.001);
                out += usize::from(far);
            }
        }
        assert!(out > 0);
    }
    #[test]
    fn the_map_shows_the_water_and_the_buildings_of_the_game() {
        let server = Server::world();
        let chart = Chart::new(server.snapshot());
        let of = |rgb: u32| {
            let color = linear(rgb);
            let areas = chart.features.iter().filter_map(|f| match &f.shape {
                Shape::Area(all) => Some(all),
                _ => None,
            });
            areas
                .flatten()
                .filter(move |c| c.color == color)
                .collect::<Vec<_>>()
        };
        for c in of(SHORE) {
            assert!(land::depth(c.at) < 0.08, "{} {}", c.at, land::depth(c.at));
        }
        // Nobody takes the gaps in the island in the sky for water.
        assert!(of(SKY).len() > 100 && of(WATER).iter().all(|c| !TERRAIN.sky(c.at)));
        // The triangles of the water cover it once.
        let within = |p: Vec2| p.cmpge(TERRAIN.low).all() && p.cmplt(TERRAIN.high).all();
        let area: f32 = (of(WATER).chunks(3))
            .filter(|t| within((t[0].at + t[1].at + t[2].at) / 3.))
            .map(|t| ((t[1].at - t[0].at).perp_dot(t[2].at - t[0].at) * 0.5).abs())
            .sum();
        let size = (TERRAIN.high - TERRAIN.low) * 2.;
        let cells = (0..size.x as usize * size.y as usize)
            .map(|i| Vec2::new((i % size.x as usize) as f32, (i / size.x as usize) as f32))
            .map(|p| TERRAIN.low + (p + 0.5) * 0.5)
            .filter(|p| land::depth(*p) > 0. && !aloft(*p));
        let real = cells.count() as f32 * 0.25;
        assert!((area - real).abs() < 0.01 * real, "{area} {real}");
        assert!(of(PATH).len() > 1000 && of(BOARDS).len() > 100);
        // Every building lies where the game has it.
        let floors = |p: &&Place| {
            let mut all = p.site.plan.storeys.iter();
            p.is_building() && all.any(|s| !s.rooms.is_empty() || !s.decks.is_empty())
        };
        for p in TOWN.iter().filter(floors) {
            let all = of(HOUSE);
            assert!(
                all.iter().any(|c| c.at.distance(p.middle()) < p.reach),
                "{}",
                p.label
            );
        }
    }
    #[test]
    fn a_circle_is_a_ring_until_somebody_has_stood_in_it() {
        let mut server = Server::world();
        for (i, circle) in rings().iter().enumerate() {
            server.stage().0[0].at = circle.at + Vec2::new(6., 0.);
            for (known, reach) in [(0, 8.), (1 << i, 8.), (0, 44.), (1 << i, 44.), (0, 2.)] {
                server.stage().1.fighters[0].circles = known;
                let s = server.snapshot();
                let chart = Chart::new(s);
                for lie in lies(s) {
                    let all = marks(s, &chart, lie, reach);
                    let mut here = all.iter().filter(|(_, at)| at.length() < 1.);
                    let own = [Mark::Ring(i), Mark::Sigil(i)];
                    let found = here.find(|(m, _)| own.contains(m)).map(|m| m.0);
                    let hope = (reach > 6.).then_some(own[usize::from(known > 0)]);
                    assert_eq!(found, hope, "{}", circle.name);
                }
            }
        }
    }
    #[test]
    fn a_bent_outline_is_cut_into_triangles() {
        // An L, both ways round.
        let mut shape =
            [(0., 0.), (4., 0.), (4., 1.), (1., 1.), (1., 3.), (0., 3.)].map(Vec2::from);
        for _ in 0..2 {
            let ids = triangles(&shape);
            assert_eq!(ids.len(), 12);
            let area: f32 = (ids.chunks(3))
                .map(|t| {
                    let [a, b, c] = [t[0], t[1], t[2]].map(|i| shape[i]);
                    (b - a).perp_dot(c - a) * 0.5
                })
                .sum();
            assert!((area - 6.).abs() < 0.001);
            shape.reverse();
        }
    }
    #[test]
    fn a_large_world_only_draws_what_is_in_view() {
        let server = Server::grounds(35);
        let chart = Chart::large(server.snapshot());
        assert_eq!(chart.features.len(), 5000);
        let mut most = 0;
        for i in 0..100 {
            let at = Vec2::new((i % 10) as f32 - 4.5, (i / 10) as f32 - 4.5) * 50.;
            most = most.max(chart.seen(at, 21.).count());
            for f in chart.seen(at, 21.) {
                assert!(f.distance(at) <= 21.);
            }
        }
        assert!(most > 5 && most < 80, "{most}");
    }
}
