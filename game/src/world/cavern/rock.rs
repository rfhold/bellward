//! The rock round the caves: the edge of the plan, drawn as closed blocks. Those before the eye stay
//! low, so that nobody disappears behind them.
use crate::terrain::cave::{self, FLOOR, Look, PITCH, PLAN};
use glam::{IVec2, Vec2, Vec3, ivec2, vec2};
use std::{collections::HashMap, f32::consts::TAU, sync::LazyLock};

/// Metres to a side of a tile of rock or floor.
pub(super) const TILE: f32 = 16.;
/// How many directions of the eye have a form of their own.
const SIDES: i32 = 8;
/// Rock with less ground than this stands alone and has one height.
const STUMP: f32 = 45.;

pub(super) struct Block {
    pub a: Vec2,
    pub b: Vec2,
    /// Into the rock: straight, and at both ends.
    pub into: Vec2,
    pub ends: [Vec2; 2],
    /// Metres of rock from both ends to its middle.
    pub deep: [f32; 2],
    pub next: [usize; 2],
    pub crag: super::crag::Crag,
    pub key: usize,
    /// The middle of a rock that stands alone.
    pub stump: Option<Vec2>,
}
pub(super) struct Rock {
    pub blocks: Vec<Block>,
    pub tiles: HashMap<(i32, i32), Vec<usize>>,
}

/// Cut by people, with straight walls of one height.
fn built(look: Look) -> bool {
    matches!(look, Look::Mine | Look::Quarry | Look::Yard | Look::Tomb)
}
pub(super) fn tile(p: Vec2) -> (i32, i32) {
    (p / TILE).floor().as_ivec2().into()
}
/// Metres of rock from here on in this direction, up to `most`.
pub(super) fn thick(from: Vec2, way: Vec2, most: f32) -> f32 {
    let mut far = 0.4;
    while far < most && !PLAN.under(from + way * far) {
        far += 0.25;
    }
    far
}
/// Leaves out the points that lie nearly on a line between others.
fn thin(line: &[Vec2], out: &mut Vec<Vec2>) {
    let (a, b) = (line[0], line[line.len() - 1]);
    let far = |p: Vec2| crate::terrain::to_segment(p, a, b).0;
    let most = (1..line.len() - 1).max_by(|&i, &j| far(line[i]).total_cmp(&far(line[j])));
    match most {
        Some(i) if far(line[i]) > 0.3 => {
            thin(&line[..=i], out);
            thin(&line[i..], out);
        }
        _ => out.push(a),
    }
}
/// The closed lines between floor and rock, with the rock on the side of `perp`.
fn edges() -> Vec<Vec<Vec2>> {
    let mut from: HashMap<IVec2, Vec<IVec2>> = HashMap::new();
    for &(a, b) in &PLAN.ground {
        let (low, high) = (cave::cell(a + 0.1), cave::cell(b - 0.1));
        for x in low.x..=high.x {
            let c = ivec2(x, low.y);
            for (by, start, end) in [
                (IVec2::X, IVec2::ONE, IVec2::X),
                (IVec2::NEG_X, IVec2::ZERO, IVec2::Y),
                (IVec2::Y, IVec2::Y, IVec2::ONE),
                (IVec2::NEG_Y, IVec2::X, IVec2::ZERO),
            ] {
                if !PLAN.contains(c + by) {
                    from.entry(c + start).or_default().push(c + end);
                }
            }
        }
    }
    let mut starts: Vec<IVec2> = from.keys().copied().collect();
    starts.sort_by_key(|c| (c.y, c.x));
    let mut out = vec![];
    for start in starts {
        while let Some(mut to) = from.get_mut(&start).and_then(Vec::pop) {
            let mut line = vec![(start + to).as_vec2() * PITCH / 2.];
            while to != start {
                let next = from.get_mut(&to).and_then(Vec::pop).unwrap();
                line.push((to + next).as_vec2() * PITCH / 2.);
                to = next;
            }
            out.push(line);
        }
    }
    out
}
pub(super) static ROCK: LazyLock<Rock> = LazyLock::new(|| {
    let mut blocks: Vec<Block> = vec![];
    for line in edges() {
        if line.len() < 4 {
            continue;
        }
        // Begin at a corner, not in the middle of a straight wall.
        let first = (0..line.len())
            .max_by(|&i, &j| (line[i].x + line[i].y).total_cmp(&(line[j].x + line[j].y)))
            .unwrap();
        let mut line: Vec<Vec2> = (0..=line.len())
            .map(|i| line[(first + i) % line.len()])
            .collect();
        let half = (0..line.len())
            .max_by(|&i, &j| {
                line[i]
                    .distance(line[0])
                    .total_cmp(&line[j].distance(line[0]))
            })
            .unwrap();
        let mut points = vec![];
        thin(&line[..=half], &mut points);
        thin(&line[half..], &mut points);
        line.clear();
        for (i, &a) in points.iter().enumerate() {
            let b = points[(i + 1) % points.len()];
            let look = cave::look((a + b) / 2.);
            let n = (a.distance(b) / if built(look) { 4.5 } else { 3.2 })
                .ceil()
                .max(1.) as usize;
            line.extend((0..n).map(|k| a.lerp(b, k as f32 / n as f32)));
        }
        if line.len() < 3 {
            continue;
        }
        let n = line.len();
        let at = |i: usize| line[i % n];
        // Round a rock that stands alone the line runs the other way.
        let area = (0..n).map(|i| at(i).perp_dot(at(i + 1))).sum::<f32>() / 2.;
        let stump = (area > 0. && area < STUMP).then(|| line.iter().sum::<Vec2>() / n as f32);
        let into = |i: usize| (at(i + 1) - at(i)).normalize_or_zero().perp();
        let ends: Vec<(Vec2, f32)> = (0..n)
            .map(|i| {
                let (one, two) = (into(i + n - 1), into(i));
                let way = (one + two).normalize_or(two);
                let way = way / way.dot(two).max(0.66);
                (way, thick(at(i), way, 13.) / 2. - 0.1)
            })
            .collect();
        // Lines into the rock that meet end where they do, or its top would fold over itself.
        let mut ends = ends;
        for i in 0..n {
            let j = (i + 1) % n;
            let along = at(j) - at(i);
            let closing = (ends[i].0 - ends[j].0).dot(along.normalize_or_zero());
            if closing > 0.01 {
                let most = 0.92 * along.length() / closing;
                ends[i].1 = ends[i].1.min(most);
                ends[j].1 = ends[j].1.min(most);
            }
        }
        let start = blocks.len();
        for i in 0..n {
            let j = (i + 1) % n;
            let middle = (at(i) + at(j)) / 2.;
            let c = cave::cell(middle);
            blocks.push(Block {
                a: at(i),
                b: at(j),
                into: into(i),
                ends: [ends[i].0, ends[j].0],
                deep: [ends[i].1, ends[j].1],
                next: [start + (i + n - 1) % n, start + j],
                crag: super::crag::crag(middle),
                key: ((c.x + 2048) * 4096 + c.y + 2048) as usize,
                stump,
            });
        }
    }
    let mut tiles: HashMap<(i32, i32), Vec<usize>> = HashMap::new();
    for (i, b) in blocks.iter().enumerate() {
        tiles.entry(tile((b.a + b.b) / 2.)).or_default().push(i);
    }
    Rock { blocks, tiles }
});

/// Which of the directions the eye has, and the middle of that direction.
pub(super) fn side(eye: Vec2) -> (i32, Vec2) {
    let step = TAU / SIDES as f32;
    let k = (eye.to_angle() / step).round();
    ((k as i32).rem_euclid(SIDES), Vec2::from_angle(k * step))
}
impl Block {
    /// The floor before it, for the walls of the gorge begin further down.
    pub(super) fn foot(&self) -> f32 {
        let before = (self.a + self.b) / 2. - self.into * 0.5;
        FLOOR - cave::drop(before) - 0.05
    }
}

/// What shines in a region.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Source {
    /// Something that stands there anyway.
    Thing,
    Embers,
    Ice,
    Fungi,
    /// Day that falls through the rock or down the stairs.
    Day,
}
const LAMP: Vec3 = Vec3::new(0.86, 0.45, 0.16);
const EGG: Vec3 = Vec3::new(0.88, 0.46, 0.13);
const COLD: Vec3 = Vec3::new(0.24, 0.50, 0.70);
const LAKE: Vec3 = Vec3::new(0.05, 0.32, 0.46);
/// From here to there, with its color and reach.
pub(super) type Light = (Vec2, Vec2, Vec3, f32, Source);
/// One main light for each region. Where a way goes on a lesser one stands at its mouth.
pub(super) const LIGHTS: &[Light] = &[
    // The eggs in the skin over the gate.
    (
        vec2(-293.2, -214.),
        vec2(-291.4, -208.6),
        EGG,
        8.,
        Source::Thing,
    ),
    // From there it falls along the way that comes from the well.
    (
        vec2(-290., -207.5),
        vec2(-275.5, -204.),
        Vec3::new(1.35, 0.56, 0.10),
        7.5,
        Source::Thing,
    ),
    // What the funnel sends out of the hall as far as the gate.
    (
        vec2(-330., -204.5),
        vec2(-298., -204.5),
        Vec3::new(0.80, 0.36, 0.08),
        10.,
        Source::Thing,
    ),
    // Eggs between what she caught.
    (
        vec2(-286.5, -178.),
        vec2(-279., -178.),
        Vec3::new(1.35, 0.56, 0.10),
        5.5,
        Source::Thing,
    ),
    // The way from the Larder, and from the cold crack.
    (
        vec2(-354., -168.),
        vec2(-347., -174.),
        Vec3::new(1.20, 0.51, 0.10),
        6.,
        Source::Thing,
    ),
    (
        vec2(-316., -228.),
        vec2(-315., -220.),
        Vec3::new(1.20, 0.51, 0.10),
        5.5,
        Source::Thing,
    ),
    // The lamp at the ore bin.
    (
        vec2(-163.0, -59.5),
        vec2(-169.0, -60.0),
        LAMP,
        9.0,
        Source::Thing,
    ),
    // Hot slag in the bucket of the hoist.
    (
        vec2(-226.5, -109.5),
        vec2(-222.5, -108.5),
        Vec3::new(1.0, 0.36, 0.12),
        8.5,
        Source::Thing,
    ),
    // The vent between the pillars.
    (
        vec2(-244.0, -141.5),
        vec2(-246.5, -139.0),
        Vec3::new(1.15, 0.32, 0.08),
        11.0,
        Source::Thing,
    ),
    (
        vec2(-266.0, -157.0),
        vec2(-270.0, -148.0),
        Vec3::new(0.8, 0.22, 0.06),
        6.0,
        Source::Embers,
    ),
    (
        vec2(-284., -165.),
        vec2(-286., -167.),
        EGG,
        7.,
        Source::Thing,
    ),
    (
        vec2(-264., -198.),
        vec2(-264., -198.),
        LAKE,
        5.,
        Source::Thing,
    ),
    (
        vec2(-335., -205.),
        vec2(-339., -209.),
        Vec3::new(1.10, 0.55, 0.16),
        17.,
        Source::Thing,
    ),
    (
        vec2(-318., -192.),
        vec2(-324., -196.),
        Vec3::new(0.10, 0.10, 0.14),
        12.,
        Source::Thing,
    ),
    (
        vec2(-363., -159.),
        vec2(-363., -159.),
        Vec3::new(1.20, 0.55, 0.13),
        7.5,
        Source::Thing,
    ),
    // Light in the frozen web.
    (
        vec2(-299.0, -263.0),
        vec2(-300.0, -258.0),
        Vec3::new(0.22, 0.40, 0.52),
        8.0,
        Source::Thing,
    ),
    (
        vec2(-316.0, -235.0),
        vec2(-316.0, -235.0),
        COLD,
        4.0,
        Source::Ice,
    ),
    // The cold fire of the beacon.
    (
        vec2(-268.4, -329.6),
        vec2(-265.0, -330.0),
        Vec3::new(0.36, 0.62, 1.0),
        10.5,
        Source::Thing,
    ),
    (
        vec2(-236.0, -374.0),
        vec2(-240.0, -380.0),
        Vec3::new(0.36, 0.5, 0.6),
        9.0,
        Source::Thing,
    ),
    (
        vec2(-250.0, -388.0),
        vec2(-250.0, -385.0),
        Vec3::new(0.46, 0.48, 0.46),
        6.0,
        Source::Day,
    ),
    (
        vec2(-391.0, -215.5),
        vec2(-386.0, -216.5),
        Vec3::new(0.1, 0.42, 0.56),
        9.5,
        Source::Thing,
    ),
    // The bowls of the wardens.
    (
        vec2(-425.0, -231.5),
        vec2(-415.0, -231.5),
        Vec3::new(0.74, 0.4, 0.17),
        6.0,
        Source::Thing,
    ),
    (
        vec2(-505.0, -251.0),
        vec2(-505.0, -248.0),
        Vec3::new(0.4, 0.43, 0.42),
        6.0,
        Source::Day,
    ),
    // Work lamps before the head.
    (
        vec2(-503.5, -230.5),
        vec2(-507.5, -230.0),
        Vec3::new(1.02, 0.68, 0.34),
        8.0,
        Source::Thing,
    ),
    // Before the hand.
    (
        vec2(-450.0, -225.5),
        vec2(-452.0, -224.0),
        Vec3::new(0.95, 0.6, 0.28),
        7.5,
        Source::Thing,
    ),
    (
        vec2(-359.5, -120.0),
        vec2(-357.5, -118.0),
        Vec3::new(0.12, 0.66, 0.54),
        8.0,
        Source::Fungi,
    ),
    (
        vec2(-387.0, -86.0),
        vec2(-387.0, -83.0),
        Vec3::new(0.12, 0.68, 0.56),
        8.5,
        Source::Thing,
    ),
    // The torches of the idol.
    (
        vec2(-415.8, -63.4),
        vec2(-412.8, -63.4),
        Vec3::new(1.05, 0.46, 0.14),
        9.0,
        Source::Thing,
    ),
    // Sun on the tree.
    (
        vec2(-461.0, -20.0),
        vec2(-458.0, -21.0),
        Vec3::new(0.60, 0.58, 0.42),
        10.0,
        Source::Day,
    ),
    (
        vec2(-452.0, -8.0),
        vec2(-452.0, -8.0),
        Vec3::new(0.42, 0.44, 0.38),
        6.0,
        Source::Day,
    ),
    (
        vec2(-446.0, -32.0),
        vec2(-446.0, -32.0),
        Vec3::new(0.1, 0.44, 0.34),
        5.0,
        Source::Fungi,
    ),
    // The lamp of the lookout.
    (
        vec2(-235.0, -40.0),
        vec2(-237.0, -41.0),
        Vec3::new(1.0, 0.52, 0.18),
        8.0,
        Source::Thing,
    ),
    (
        vec2(-272.0, -72.0),
        vec2(-268.0, -71.0),
        Vec3::new(0.46, 0.48, 0.5),
        8.5,
        Source::Day,
    ),
    // The golden sun.
    (
        vec2(-255.5, 30.0),
        vec2(-260.0, 30.0),
        Vec3::new(1.05, 0.66, 0.26),
        9.0,
        Source::Thing,
    ),
    // Before the king.
    (
        vec2(-267.5, 88.0),
        vec2(-276.0, 82.0),
        Vec3::new(1.0, 0.6, 0.24),
        10.0,
        Source::Thing,
    ),
    // Where sand falls light falls too.
    (
        vec2(-331.5, 115.0),
        vec2(-327.0, 112.0),
        Vec3::new(1.0, 0.7, 0.36),
        10.0,
        Source::Day,
    ),
    (
        vec2(-297.0, 47.0),
        vec2(-297.0, 47.0),
        Vec3::new(1.0, 0.62, 0.22),
        5.0,
        Source::Thing,
    ),
    // The fire below the pot.
    (
        vec2(56.5, -184.0),
        vec2(58.5, -182.0),
        Vec3::new(0.95, 0.56, 0.18),
        9.0,
        Source::Thing,
    ),
    // The lamp at the bow.
    (
        vec2(-122.4, 139.0),
        vec2(-118.0, 141.0),
        Vec3::new(0.92, 0.56, 0.24),
        9.0,
        Source::Thing,
    ),
    // The spring.
    (
        vec2(206.6, -188.0),
        vec2(206.6, -187.0),
        Vec3::new(0.2, 0.56, 0.44),
        8.0,
        Source::Thing,
    ),
    // Snow gives back the day.
    (
        vec2(-152.0, -370.0),
        vec2(-147.0, -368.0),
        Vec3::new(0.48, 0.58, 0.66),
        8.0,
        Source::Day,
    ),
];
