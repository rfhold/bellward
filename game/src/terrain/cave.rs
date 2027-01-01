//! The underground plan. Navigation, walls and the picture use the same half-metre cells.
use super::{to_segment, wave};
use crate::build::STOREY;
use glam::{IVec2, Vec2, ivec2, vec2};
use std::sync::LazyLock;

mod shape;

pub const FLOOR: f32 = -STOREY;
pub const CEILING: f32 = -0.26;
pub const PITCH: f32 = 0.5;
pub const HALF: f32 = 1.5;
pub const LENGTH: f32 = 4.;
pub const MINE: Vec2 = vec2(-131., -8.);
pub const TOMB: Vec2 = vec2(-276., 98.);
/// The stairs in the yard of the Sunken Fort.
pub const SUNKEN: Vec2 = vec2(-328., 132.);
pub const POOL: Vec2 = vec2(-389., -215.);
pub const HALL: Vec2 = vec2(-318., -190.);
pub const GREAT: [Vec2; 7] = [
    MINE,
    vec2(-250., -392.),
    vec2(-505., -250.),
    vec2(-452., -8.),
    TOMB,
    vec2(-215., -88.),
    SUNKEN,
];
pub const SMALL: [Vec2; 4] = [
    vec2(62., -168.),
    vec2(-118., 158.),
    vec2(206., -172.),
    vec2(-150., -352.),
];
/// The middles of the great rooms, and about how far each reaches.
pub const HALLS: &[(Vec2, f32)] = &[
    (HALL, 22.),
    (vec2(-215., -105.), 13.),
    (vec2(-250., -372.), 20.),
    (vec2(-505., -236.), 18.),
    (vec2(-450., -26.), 15.),
    (vec2(-276., 84.), 13.),
    (vec2(-385., -212.), 14.),
    (vec2(-262., 30.), 10.),
    (GATE, 19.),
    (vec2(-326., 112.), 12.),
];
/// The legs of all passages: both ends, and half the width at each.
pub fn legs() -> impl Iterator<Item = (Vec2, Vec2, f32, f32)> {
    shape::WAYS.iter().flat_map(|way| {
        way.windows(2).map(|w| {
            let [[ax, az, ar], [bx, bz, br]] = [w[0], w[1]];
            (vec2(ax, az), vec2(bx, bz), ar, br)
        })
    })
}
/// The middle of the bridge at Deepgate. A gorge crosses the way under it.
pub const GATE: Vec2 = vec2(-420., -217.);
/// Half the length and half the width of that bridge.
pub const BRIDGE: Vec2 = vec2(8.4, 2.3);
/// How far below the other caves the bottom of the gorge lies.
pub const DROP: f32 = 2.8;
/// Metres of a flight of steps, and where the one in the west and the one in the east begin.
const FLIGHT: f32 = 5.;
const STARTS: [f32; 2] = [6.2, 5.2];
const LANDING: f32 = 2.2;
/// From here to the walls of the gorge lie the steps.
pub const STEPS: f32 = 4.1;

/// Metres from the rim of the gorge, more than zero inside.
fn gorge(p: Vec2) -> f32 {
    let q = p - GATE;
    if q.length_squared() > 484. {
        return -1.;
    }
    let side = 7. + wave(p * 0.31, 61) * 0.8 - q.x.abs();
    let ends = (q.y + 15.).min(14. - q.y) + wave(p * 0.27, 67) * 0.7;
    side.min(ends)
}
/// How far the rock lies below the common floor of the caves.
pub fn drop(p: Vec2) -> f32 {
    if gorge(p) <= 0. {
        return 0.;
    }
    let q = p - GATE;
    let along = q.y - STARTS[usize::from(q.x > 0.)];
    if q.x.abs() < STEPS || !(-LANDING..=FLIGHT).contains(&along) {
        return DROP;
    }
    DROP * (along / FLIGHT).clamp(0., 1.)
}
/// Is this square with sides of `size` metres one even floor, without water?
pub fn even(middle: Vec2, size: f32) -> bool {
    let corner = |i: i32| (vec2((i % 5) as f32, (i / 5) as f32) / 4. - 0.5) * size;
    middle.distance(POOL) > 9.
        && middle.distance(GATE) > 24.
        && (0..25).all(|i| shelf(middle + corner(i)) == 0.)
}
pub fn on_bridge(p: Vec2) -> bool {
    (p - GATE).abs().cmple(BRIDGE).all()
}
/// The highest shelf over the common floor of the caves.
pub const SHELF: f32 = 0.7;
/// How far a shelf lifts the floor here. Whoever walks steps over its edges.
pub fn shelf(p: Vec2) -> f32 {
    PLAN.shelf(cell(p))
}
/// The raised floors: how many steps of 0.35 m they have, and their corners.
pub fn shelves() -> impl Iterator<Item = (usize, Vec<Vec2>)> {
    let steps = |high: f32| if high > 0.5 { 2 } else { 1 };
    let all = shape::SHELVES.iter();
    all.map(move |(high, line)| (steps(*high), line.iter().map(|c| Vec2::from(*c)).collect()))
}
/// The floor for somebody whose feet get up to `y`: over the gorge the bridge, or what is under it.
pub fn ground(p: Vec2, y: f32) -> f32 {
    if y > FLOOR - 0.6 && on_bridge(p) {
        FLOOR
    } else {
        FLOOR - drop(p) + shelf(p)
    }
}
/// Metres from the shore of the lake in the gorge, more than zero in the water.
pub fn lake(p: Vec2) -> f32 {
    let shore = GATE.y - 4.4 + wave(p * 0.4, 71) * 0.6;
    if drop(p) < DROP { -1. } else { shore - p.y }
}
/// Depth of the water for feet at this height.
pub fn depth_at(p: Vec2, lift: f32) -> f32 {
    if lift < FLOOR - 1. {
        (lake(p) * 0.45).clamp(0., 2.)
    } else {
        depth(p)
    }
}

/// What a part of the caves looks like.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    Burrow,
    /// The smugglers' cave at the sea.
    Cove,
    Mine,
    /// The fork below the volcanic shaft.
    Cinder,
    Ember,
    Web,
    Pool,
    Deep,
    Ice,
    /// Trodden snow over dark rock.
    Snow,
    Yard,
    Quarry,
    River,
    Fungus,
    /// Where goblins live.
    Camp,
    /// The sinkhole, which has sun.
    Sink,
    Tomb,
}
/// The looks at a place with their shares, for one goes over into the next.
pub fn looks(p: Vec2) -> impl Iterator<Item = (Look, f32)> {
    let far = move |at: &[f32; 2]| Vec2::from(*at).distance(p);
    let near = shape::LOOKS.iter().map(|(at, _)| far(at));
    let near = near.fold(f32::MAX, f32::min);
    let share = move |at: &[f32; 2]| (1. - (far(at) - near) / 9.).max(0.);
    let all: f32 = shape::LOOKS.iter().map(|(at, _)| share(at)).sum();
    let shares = shape::LOOKS.iter();
    let shares = shares.map(move |(at, look)| (*look, share(at) / all));
    shares.filter(|(_, share)| *share > 0.)
}
/// The nearest of the known places decides.
pub fn look(p: Vec2) -> Look {
    let far = |at: &[f32; 2]| Vec2::from(*at).distance_squared(p);
    let near = |a: &&([f32; 2], Look), b: &&([f32; 2], Look)| far(&a.0).total_cmp(&far(&b.0));
    shape::LOOKS.iter().min_by(near).unwrap().1
}

pub fn mouths() -> impl Iterator<Item = Vec2> {
    GREAT.into_iter().chain(SMALL)
}
pub fn top(mouth: Vec2) -> Vec2 {
    mouth + Vec2::Y * if mouth == TOMB { 0.25 } else { 1.5 }
}
pub fn foot(mouth: Vec2) -> Vec2 {
    top(mouth) - Vec2::Y * LENGTH
}
pub fn tread(mouth: Vec2, distance: f32) -> f32 {
    let high = if mouth == TOMB { 0.4 } else { 0. };
    high + (FLOOR - high) * (distance / LENGTH)
}
pub fn ramp(p: Vec2) -> Option<f32> {
    mouths().find_map(|m| {
        let q = top(m) - p;
        (q.x.abs() <= HALF && (0. ..=LENGTH).contains(&q.y)).then(|| tread(m, q.y))
    })
}
pub fn below(at: Vec2, lift: f32) -> bool {
    lift < -1.75 || lift < -0.12 && ramp(at).is_some()
}
pub fn edge(p: Vec2) -> f32 {
    let q = (p - POOL) / vec2(1.3, 1.);
    4.2 - q.length() + wave(p * 0.41, 503) * 0.43
}
pub fn depth(p: Vec2) -> f32 {
    if (p - POOL).length_squared() > 49. {
        0.
    } else {
        (edge(p) * 0.8).clamp(0., 2.)
    }
}
const LOW: IVec2 = ivec2(-1060, -836);
const SIZE: IVec2 = ivec2(1520, 1176);
fn index(c: IVec2) -> usize {
    ((c.y - LOW.y) * SIZE.x + (c.x - LOW.x)) as usize
}
pub fn cell(p: Vec2) -> IVec2 {
    (p / PITCH).floor().as_ivec2()
}
pub fn middle(c: IVec2) -> Vec2 {
    (c.as_vec2() + 0.5) * PITCH
}
pub struct Plan {
    /// Nothing is rock. One is floor, and more is a shelf in steps of 0.35 m.
    open: Vec<u8>,
    /// Opposite corners of horizontal strips. Each is either floor or the first row of rock.
    pub ground: Vec<(Vec2, Vec2)>,
    pub walls: Vec<(Vec2, Vec2)>,
    /// Cells at the rim of the gorge and beside its steps, with the height of their floor.
    pub rims: Vec<(Vec2, f32)>,
}
impl Plan {
    pub fn contains(&self, c: IVec2) -> bool {
        c.cmpge(LOW).all() && c.cmplt(LOW + SIZE).all() && self.open[index(c)] > 0
    }
    fn shelf(&self, c: IVec2) -> f32 {
        if !self.contains(c) {
            return 0.;
        }
        (self.open[index(c)] - 1) as f32 * 0.35
    }
    pub fn under(&self, at: Vec2) -> bool {
        self.contains(cell(at))
    }
}
/// How uneven the edge of the rock is.
fn rough(p: Vec2) -> f32 {
    wave(p * 0.25, 130) * 0.8 + wave(p * 0.8, 90) * 0.21
}
/// Metres to the nearest side, more than zero inside these corners.
fn inside(p: Vec2, corners: &[[f32; 2]]) -> f32 {
    let (mut near, mut odd) = (f32::MAX, false);
    let mut a = Vec2::from(corners[corners.len() - 1]);
    for &b in corners {
        let b = Vec2::from(b);
        near = near.min(to_segment(p, a, b).0);
        if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x {
            odd = !odd;
        }
        a = b;
    }
    if odd { near } else { -near }
}
fn cells(lo: Vec2, hi: Vec2) -> impl Iterator<Item = (usize, Vec2)> {
    let (lo, hi) = (cell(lo - 1.1), cell(hi + 1.1));
    assert!(lo.cmpge(LOW).all() && hi.cmplt(LOW + SIZE).all());
    (lo.y..=hi.y)
        .flat_map(move |z| (lo.x..=hi.x).map(move |x| (index(ivec2(x, z)), middle(ivec2(x, z)))))
}
fn around(corners: &[[f32; 2]]) -> impl Iterator<Item = (usize, Vec2)> {
    let all = || corners.iter().map(|c| Vec2::from(*c));
    let lo = all().fold(Vec2::MAX, Vec2::min);
    cells(lo, all().fold(Vec2::MIN, Vec2::max))
}
pub static PLAN: LazyLock<Plan> = LazyLock::new(|| {
    let mut open = vec![0u8; (SIZE.x * SIZE.y) as usize];
    let mut cut = |a: Vec2, b: Vec2, ra: f32, rb: f32, k: f32| {
        let r = ra.max(rb);
        for (i, p) in cells(a.min(b) - r, a.max(b) + r) {
            let (far, t) = if a == b {
                (p.distance(a), 0.)
            } else {
                to_segment(p, a, b)
            };
            if far < ra + (rb - ra) * t + rough(p) * k {
                open[i] = 1;
            }
        }
    };
    for (a, b, ra, rb) in legs() {
        cut(a, b, ra, rb, 0.4);
    }
    for door in mouths() {
        let toe = foot(door) - Vec2::Y * 1.5;
        cut(toe, toe, 3.6, 3.6, 0.3);
        cut(foot(door), top(door), 2.6, 2.6, 0.3);
    }
    for (_, k, corners) in shape::ROOMS {
        for (i, p) in around(corners) {
            if inside(p, corners) + rough(p) * k > 0. {
                open[i] = 1;
            }
        }
    }
    for corners in shape::PILLARS {
        for (i, p) in around(corners) {
            if inside(p, corners) + rough(p) * 0.25 > 0. {
                open[i] = 0;
            }
        }
    }
    for (high, corners) in shape::SHELVES {
        for (i, p) in around(corners) {
            let far = inside(p, corners);
            if open[i] > 0 && far > 0. {
                open[i] = if *high > 0.5 && far > 0.9 { 3 } else { 2 };
            }
        }
    }
    let mut plan = Plan {
        open,
        ground: vec![],
        walls: vec![],
        rims: vec![],
    };
    let neighbors = [IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y];
    // The rough edge leaves a hole here and there that nobody can reach.
    let mut joined = vec![false; plan.open.len()];
    let mut next: Vec<IVec2> = mouths().map(|m| cell(foot(m))).collect();
    while let Some(c) = next.pop() {
        if plan.contains(c) && !std::mem::replace(&mut joined[index(c)], true) {
            next.extend(neighbors.map(|by| c + by));
        }
    }
    for (open, joined) in plan.open.iter_mut().zip(joined) {
        *open *= u8::from(joined);
    }
    for z in LOW.y..(LOW + SIZE).y {
        let (mut previous, mut start) = (0, LOW.x);
        for x in LOW.x..=(LOW + SIZE).x {
            let c = ivec2(x, z);
            // One strip of ground has one height.
            let kind = if plan.contains(c) {
                plan.open[index(c)] + 1
            } else if neighbors.iter().any(|by| plan.contains(c + by)) {
                1
            } else {
                0
            };
            if kind == previous {
                continue;
            }
            let run = (
                vec2(start as f32, z as f32) * PITCH,
                vec2(x as f32, (z + 1) as f32) * PITCH,
            );
            match previous {
                0 => {}
                1 => plan.walls.push(run),
                _ => plan.ground.push(run),
            }
            (previous, start) = (kind, x);
        }
    }
    let (low, high) = (cell(GATE - 22.), cell(GATE + 22.));
    for z in low.y..=high.y {
        for x in low.x..=high.x {
            let c = ivec2(x, z);
            let floor = |c| FLOOR - drop(middle(c));
            let lower = |by: &IVec2| plan.contains(c + by) && floor(c + by) < floor(c) - 0.5;
            if plan.contains(c) && neighbors.iter().any(lower) {
                plan.rims.push((middle(c), floor(c)));
            }
        }
    }
    plan
});

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{HashSet, VecDeque};
    #[test]
    fn the_ways_join_and_the_four_burrows_stand_alone() {
        let length: f32 = legs().map(|(a, b, ..)| a.distance(b)).sum();
        assert!((1290. ..1310.).contains(&length), "{length}");
        let mut all = HashSet::new();
        for door in [MINE].into_iter().chain(SMALL) {
            let mut queue = VecDeque::from([cell(foot(door))]);
            assert!(!all.contains(queue.front().unwrap()));
            while let Some(c) = queue.pop_front() {
                if !PLAN.contains(c) || !all.insert(c) {
                    continue;
                }
                for side in [IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y] {
                    queue.push_back(c + side);
                }
            }
            assert!(GREAT.iter().all(|d| all.contains(&cell(foot(*d)))));
        }
        assert_eq!(all.len(), PLAN.open.iter().filter(|v| **v > 0).count());
        println!(
            "{length:.1} m of passages, {} square metres underground",
            all.len() as f32 * PITCH * PITCH
        );
    }
}
