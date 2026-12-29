//! The underground plan. Navigation, walls and the picture use the same half-metre cells.
use super::{to_segment, wave};
use crate::build::STOREY;
use glam::{IVec2, Vec2, ivec2, vec2};
use std::sync::LazyLock;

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
pub const WAYS: &[&[Vec2]] = &[
    &[
        vec2(-132., -12.),
        vec2(-165., -60.),
        vec2(-215., -105.),
        vec2(-262., -150.),
        HALL,
    ],
    &[
        HALL,
        vec2(-300., -262.),
        vec2(-262., -330.),
        vec2(-250., -372.),
    ],
    &[
        HALL,
        vec2(-385., -212.),
        vec2(-452., -222.),
        vec2(-505., -236.),
    ],
    &[
        HALL,
        vec2(-352., -120.),
        vec2(-415., -60.),
        vec2(-452., -8.),
    ],
    &[
        vec2(-215., -105.),
        vec2(-238., -40.),
        vec2(-262., 30.),
        vec2(-276., 84.),
    ],
    &[vec2(-276., 84.), vec2(-300., 92.), vec2(-326., 112.)],
];
pub const HALLS: &[(Vec2, f32)] = &[
    (HALL, 30.),
    (vec2(-215., -105.), 15.),
    (vec2(-250., -372.), 22.),
    (vec2(-505., -236.), 15.),
    (vec2(-452., -8.), 15.),
    (vec2(-276., 84.), 14.),
    (vec2(-385., -212.), 12.),
    (vec2(-262., 30.), 10.),
    (GATE, 19.),
    (vec2(-326., 112.), 11.),
];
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
pub fn on_bridge(p: Vec2) -> bool {
    (p - GATE).abs().cmple(BRIDGE).all()
}
/// The floor for somebody whose feet get up to `y`: over the gorge the bridge, or what is under it.
pub fn ground(p: Vec2, y: f32) -> f32 {
    if y > FLOOR - 0.6 && on_bridge(p) {
        FLOOR
    } else {
        FLOOR - drop(p)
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
    Mine,
    Ember,
    Web,
    Deep,
    Ice,
    Crypt,
    Fungus,
    Tomb,
}
/// The nearest of these places decides.
pub const LOOKS: &[(Vec2, Look)] = &[
    (vec2(-132., -20.), Look::Mine),
    (vec2(-165., -60.), Look::Mine),
    (vec2(-205., -98.), Look::Mine),
    (vec2(-246., -136.), Look::Ember),
    (vec2(-268., -156.), Look::Ember),
    (HALL, Look::Web),
    (vec2(-310., -225.), Look::Web),
    (vec2(-300., -262.), Look::Web),
    (vec2(-345., -138.), Look::Web),
    (POOL, Look::Deep),
    (GATE, Look::Deep),
    (vec2(-268., -318.), Look::Ice),
    (vec2(-250., -372.), Look::Ice),
    (vec2(-150., -367.), Look::Ice),
    (vec2(-462., -224.), Look::Crypt),
    (vec2(-505., -236.), Look::Crypt),
    (vec2(-395., -78.), Look::Fungus),
    (vec2(-452., -8.), Look::Fungus),
    (vec2(-240., -36.), Look::Tomb),
    (vec2(-262., 30.), Look::Tomb),
    (vec2(-276., 84.), Look::Tomb),
    (vec2(-326., 112.), Look::Tomb),
    (SUNKEN, Look::Tomb),
    (vec2(62., -183.), Look::Burrow),
    (vec2(206., -187.), Look::Burrow),
    (vec2(-118., 143.), Look::Burrow),
];
/// The looks at a place with their shares, for one goes over into the next.
pub fn looks(p: Vec2) -> impl Iterator<Item = (Look, f32)> {
    let far = LOOKS.iter().map(|(at, _)| at.distance(p));
    let near = far.fold(f32::MAX, f32::min);
    let share = move |at: Vec2| (1. - (at.distance(p) - near) / 9.).max(0.);
    let all: f32 = LOOKS.iter().map(|(at, _)| share(*at)).sum();
    let shares = LOOKS
        .iter()
        .map(move |(at, look)| (*look, share(*at) / all));
    shares.filter(|(_, share)| *share > 0.)
}
pub fn look(p: Vec2) -> Look {
    let far = |a: &&(Vec2, Look)| a.0.distance_squared(p);
    LOOKS
        .iter()
        .min_by(|a, b| far(a).total_cmp(&far(b)))
        .unwrap()
        .1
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
    open: Vec<bool>,
    /// Opposite corners of horizontal strips. Each is either floor or the first row of rock.
    pub ground: Vec<(Vec2, Vec2)>,
    pub walls: Vec<(Vec2, Vec2)>,
    /// Cells at the rim of the gorge and beside its steps, with the height of their floor.
    pub rims: Vec<(Vec2, f32)>,
}
impl Plan {
    pub fn contains(&self, c: IVec2) -> bool {
        c.cmpge(LOW).all() && c.cmplt(LOW + SIZE).all() && self.open[index(c)]
    }
    pub fn under(&self, at: Vec2) -> bool {
        self.contains(cell(at))
    }
}
pub static PLAN: LazyLock<Plan> = LazyLock::new(|| {
    let mut plan = Plan {
        open: vec![false; (SIZE.x * SIZE.y) as usize],
        ground: vec![],
        walls: vec![],
        rims: vec![],
    };
    let mut cut = |a: Vec2, b: Vec2, r: f32| {
        let lo = cell(a.min(b) - r - 1.);
        let hi = cell(a.max(b) + r + 1.);
        assert!(lo.cmpge(LOW).all() && hi.cmplt(LOW + SIZE).all());
        for z in lo.y..=hi.y {
            for x in lo.x..=hi.x {
                let at = ivec2(x, z);
                let p = middle(at);
                let d = if a == b {
                    p.distance(a)
                } else {
                    to_segment(p, a, b).0
                };
                if d < r + wave(p * 0.25, 130) * 0.8 + wave(p * 0.8, 90) * 0.21 {
                    plan.open[index(at)] = true;
                }
            }
        }
    };
    for way in WAYS {
        for w in way.windows(2) {
            cut(w[0], w[1], 4.5);
        }
    }
    for &(at, r) in HALLS {
        cut(at, at, r);
    }
    // The Troll and the crypt face away from the hall beneath them.
    for (door, hall) in GREAT.into_iter().zip([
        vec2(-132., -12.),
        HALLS[2].0,
        HALLS[3].0,
        HALLS[4].0,
        HALLS[5].0,
        HALLS[1].0,
        HALLS[9].0,
    ]) {
        cut(foot(door) - Vec2::Y * 3., hall, 5.5);
    }
    for door in SMALL {
        let room = door - Vec2::Y * 15.;
        cut(foot(door), room, 4.3);
        cut(room, room, 11.5);
    }
    for door in mouths() {
        cut(foot(door), top(door), 4.);
    }
    let neighbors = [IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y];
    for z in LOW.y..(LOW + SIZE).y {
        let (mut previous, mut start) = (0, LOW.x);
        for x in LOW.x..=(LOW + SIZE).x {
            let c = ivec2(x, z);
            let kind = if plan.contains(c) {
                1
            } else if neighbors.iter().any(|by| plan.contains(c + by)) {
                2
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
                1 => plan.ground.push(run),
                2 => plan.walls.push(run),
                _ => {}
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
        let length = WAYS
            .iter()
            .flat_map(|w| w.windows(2))
            .map(|w| w[0].distance(w[1]))
            .sum::<f32>();
        assert_eq!(length.round(), 1134.);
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
        assert_eq!(all.len(), PLAN.open.iter().filter(|v| **v).count());
        println!(
            "{length:.1} m of passages, {} square metres underground",
            all.len() as f32 * PITCH * PITCH
        );
    }
}
