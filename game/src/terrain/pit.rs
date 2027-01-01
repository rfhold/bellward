//! A burnt bowl. Its floor lies level with the land, for heights below that belong to the caves, and
//! a rim stands round it: outside a slope, inside a wall in two steps with a shelf between them.
use super::wave;
use glam::{Vec2, vec2};
use std::f32::consts::TAU;

/// Metres from the foot of a wall to the ground above it. In the middle of this strip the land
/// jumps, so every square metre that reaches out of the strip is level.
pub const WALL: f32 = 2.9;
/// A lower step than this is a slope that one walks up, and has no wall.
pub const LEAST: f32 = 0.6;
/// Metres that the outside goes on for each metre that it falls.
const RUN: f32 = 3.5;
/// Pieces of wall all the way round.
pub const PIECES: usize = 132;

/// Groups of tall columns on the lower and the upper wall: degrees, half their width in degrees, and
/// metres over the wall. The south stays low, for there the wall stands before the eye.
const CROWNS: [&[(f32, f32, f32)]; 2] = [
    &[(30., 11., 2.9), (150., 12., 3.1)],
    &[(22., 9., 2.8), (249., 11., 3.2), (305., 10., 2.7)],
];

/// What the wall is in one direction.
#[derive(Clone, Copy, Debug, Default)]
pub struct Spoke {
    /// Degrees from east over south.
    pub turn: f32,
    /// From the middle to the foot of the lower wall.
    pub foot: f32,
    /// Height of the shelf over that wall, and how wide it is.
    pub shelf: f32,
    pub wide: f32,
    /// Height of the rim, and how wide it is before the land falls again.
    pub top: f32,
    pub brow: f32,
}
impl Spoke {
    fn values(self) -> [f32; 5] {
        [self.foot, self.shelf, self.wide, self.top, self.brow]
    }
    /// Foot of the upper wall.
    pub fn back(&self) -> f32 {
        self.foot + WALL + self.wide
    }
    /// Where the rim begins.
    pub fn rim(&self) -> f32 {
        self.back() + WALL
    }
    /// For both walls: where the foot is, how high the ground there lies, and that above it.
    pub fn walls(&self) -> [(f32, f32, f32); 2] {
        [
            (self.foot, 0., self.shelf),
            (self.back(), self.shelf, self.top),
        ]
    }
}

#[derive(Clone, Debug)]
pub struct Pit {
    pub at: Vec2,
    spokes: Vec<Spoke>,
    reach: f32,
}

fn ease(t: f32) -> f32 {
    // Straight in the middle and round at both ends.
    const E: f32 = 0.2;
    let t = t.clamp(0., 1.);
    let k = 1. / (1. - E);
    if t < E {
        k * t * t / (2. * E)
    } else if t > 1. - E {
        1. - k * (1. - t) * (1. - t) / (2. * E)
    } else {
        k * (t - E / 2.)
    }
}
/// A step that is a wall when it is high, and a slope when it is low.
fn step(d: f32, low: f32, high: f32) -> f32 {
    let t = if high - low < LEAST {
        (d / WALL).clamp(0., 1.)
    } else {
        f32::from(d >= WALL / 2.)
    };
    low + (high - low) * t
}

impl Pit {
    /// Six numbers for each direction, in the order of `Spoke`.
    pub(super) fn new(at: Vec2, rows: &[f32]) -> Option<Self> {
        let spokes: Vec<Spoke> = rows
            .chunks(6)
            .map(|r| {
                let [turn, foot, shelf, wide, top, brow] = *r else {
                    return None;
                };
                Some(Spoke {
                    turn,
                    foot,
                    shelf,
                    wide,
                    top,
                    brow,
                })
            })
            .collect::<Option<_>>()?;
        let rising = spokes.windows(2).all(|w| w[0].turn < w[1].turn);
        if spokes.len() < 4 || !rising || spokes.iter().any(|s| s.shelf > s.top || s.foot <= 0.) {
            return None;
        }
        let reach = spokes
            .iter()
            .map(|s| s.rim() + s.brow + s.top * RUN)
            .fold(0., f32::max);
        Some(Self {
            at,
            spokes,
            reach: reach + 2.,
        })
    }
    pub fn covers(&self, p: Vec2) -> bool {
        self.near(p, 0.)
    }
    /// On the floor, the shelf or in the walls.
    pub fn inside(&self, p: Vec2) -> bool {
        self.covers(p) && {
            let (s, far) = self.along(p);
            far < s.rim()
        }
    }
    /// The top of the wall that is here.
    pub fn cap(&self, p: Vec2) -> Option<f32> {
        if !self.covers(p) {
            return None;
        }
        let (s, far) = self.along(p);
        let here = |&(foot, low, high): &(f32, f32, f32)| {
            high - low >= LEAST && far > foot && far < foot + WALL
        };
        s.walls().into_iter().find(here).map(|w| w.2)
    }
    pub fn highest(&self) -> f32 {
        self.spokes.iter().map(|s| s.top).fold(0., f32::max)
    }
    pub fn near(&self, p: Vec2, by: f32) -> bool {
        p.distance_squared(self.at) < (self.reach + by).powi(2)
    }
    /// The wall in this direction, in radians. Between two spokes nothing goes past either.
    pub fn spoke(&self, angle: f32) -> Spoke {
        let turn = angle.to_degrees().rem_euclid(360.);
        let n = self.spokes.len();
        let get = |i: isize| {
            let s = self.spokes[i.rem_euclid(n as isize) as usize];
            (s.turn + 360. * i.div_euclid(n as isize) as f32, s.values())
        };
        let i = self.spokes.partition_point(|s| s.turn <= turn) as isize - 1;
        let [p, a, b, q] = [i - 1, i, i + 1, i + 2].map(get);
        let long = b.0 - a.0;
        let t = (turn - a.0) / long;
        let [foot, shelf, wide, top, brow] = std::array::from_fn(|k| {
            let rate = |x: (f32, [f32; 5]), y: (f32, [f32; 5])| (y.1[k] - x.1[k]) / (y.0 - x.0);
            let lean = |r: f32, s: f32| {
                if r * s <= 0. {
                    0.
                } else {
                    2. * r * s / (r + s)
                }
            };
            let middle = rate(a, b);
            let (from, to) = (lean(rate(p, a), middle), lean(middle, rate(b, q)));
            let (t2, t3) = (t * t, t * t * t);
            a.1[k] * (2. * t3 - 3. * t2 + 1.)
                + from * long * (t3 - 2. * t2 + t)
                + b.1[k] * (3. * t2 - 2. * t3)
                + to * long * (t3 - t2)
        });
        // No bowl in rock is round.
        let away = Vec2::from_angle(angle);
        let foot = foot + 0.9 * wave(away * 6., 83) + 0.45 * wave(away * 13., 29);
        Spoke {
            turn,
            foot,
            shelf,
            wide: wide + 0.35 * wave(away * 9., 51),
            top,
            brow,
        }
    }
    pub fn along(&self, p: Vec2) -> (Spoke, f32) {
        let d = p - self.at;
        (self.spoke(d.to_angle()), d.length())
    }
    pub(super) fn height(&self, p: Vec2) -> f32 {
        if !self.covers(p) {
            return 0.;
        }
        let (s, far) = self.along(p);
        if far < s.back() {
            return step(far - s.foot, 0., s.shelf);
        }
        let end = s.rim() + s.brow;
        if far < end || s.top <= 0. {
            return step(far - s.back(), s.shelf, s.top);
        }
        s.top * (1. - ease((far - end) / (s.top * RUN)))
    }
    /// One end of a piece of wall.
    pub fn turn(i: usize) -> f32 {
        (i % PIECES) as f32 * TAU / PIECES as f32
    }
    /// How far this piece of a wall stands over the land behind it, in steps of two pieces.
    pub fn crown(wall: usize, i: usize) -> f32 {
        let pair = i % PIECES / 2;
        let turn = Self::turn(pair * 2 + 1).to_degrees();
        let uneven = 0.86 + 0.28 * wave(Vec2::from_angle(turn.to_radians()) * 37., 61).abs();
        let over = CROWNS[wall].iter().map(|&(at, half, high)| {
            let off = (turn - at + 180.).rem_euclid(360.) - 180.;
            high * (1. - (off / half).powi(2)).max(0.).sqrt() * uneven
        });
        Some(over.fold(0., f32::max))
            .filter(|h| *h > 0.7)
            .unwrap_or(0.)
    }
    pub fn place(&self, angle: f32, far: f32) -> Vec2 {
        self.at + Vec2::from_angle(angle) * far
    }
    /// Whether this square metre lies wholly in a wall, which hides it.
    pub fn hides(&self, cell: Vec2) -> bool {
        if !self.covers(cell) {
            return false;
        }
        (0..2).any(|k| {
            [Vec2::ZERO, Vec2::X, Vec2::Y, Vec2::ONE, vec2(0.5, 0.5)]
                .into_iter()
                .all(|d| {
                    let (s, far) = self.along(cell + d);
                    let (foot, low, high) = s.walls()[k];
                    high - low >= LEAST + 0.1 && far > foot && far < foot + WALL
                })
        })
    }
    /// The outline of the walls: four corners, the ground at the foot and the lowest top.
    pub fn blocks(&self) -> impl Iterator<Item = ([Vec2; 4], f32, f32)> + '_ {
        (0..PIECES).flat_map(move |i| {
            let ends = [i, i + 1].map(|i| (Self::turn(i), self.spoke(Self::turn(i))));
            (0..2).filter_map(move |k| {
                let [(a, s), (b, t)] = ends;
                let ((f, low, high), (g, low2, high2)) = (s.walls()[k], t.walls()[k]);
                if (high - low).min(high2 - low2) < LEAST {
                    return None;
                }
                Some((
                    [
                        self.place(a, f),
                        self.place(b, g),
                        self.place(b, g + WALL),
                        self.place(a, f + WALL),
                    ],
                    low.min(low2),
                    high.min(high2) + Self::crown(k, i),
                ))
            })
        })
    }
}
