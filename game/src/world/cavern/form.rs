//! The forms that rock takes: each region has one of its own, so that it is known by its walls alone.
use super::{
    super::super::draw::*,
    STONE,
    crag::{Crag, Mass},
    rock::{Block, ROCK},
};
use crate::terrain::cave::FLOOR;
use glam::{Vec2, Vec3, vec2, vec3};
use std::f32::consts::TAU;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Form {
    /// Layers with ledges and chipped edges.
    Slab,
    /// Dark rock under a thick round hood of ice.
    Ice,
    /// Blocks that saws and wedges left, in even steps.
    Sawn,
    /// A dressed wall with piers before the raw rock.
    Cut,
    /// Soft earth with roots.
    Earth,
    /// Dark rock under white snow.
    Snow,
    /// What picks left, with boards before it.
    Hewn,
    /// Slag that ran down and set.
    Slag,
    /// Pillars with six sides.
    Basalt,
    /// Worn round by water, with dripstone.
    Wet,
    /// Beds of an old river.
    Strata,
    /// Brackets of fungus.
    Bracket,
    /// Leaves and vines over rock.
    Green,
    /// Pointed stakes of goblins before the rock.
    Stakes,
    /// Painted walls of the desert kings.
    Royal,
}
/// Metres to a course of the quarry, and of a dressed wall.
const COURSE: f32 = 0.62;
const DRESSED: f32 = 0.55;

/// A ring of a round body: how high as a share, how wide, and its color.
type Row = (f32, f32, Vec3);

impl Frame {
    /// A body in rings round the middle of a mass, closed at its top.
    pub(super) fn turned(&mut self, m: &Mass, rows: &[Row], n: usize, rough: f32, key: usize) {
        let high = m.top - m.foot;
        let turn = 0.7 * rand(key + 1);
        let at = |j: usize, i: usize| {
            let (up, size, _) = rows[j];
            let i = i % n;
            let d = circle((i as f32 + turn) * TAU / n as f32);
            // Between a circle and a box, so that neighbours close up.
            let d = d / (d.x.abs().powf(2.6) + d.y.abs().powf(2.6)).powf(1. / 2.6);
            let own = 1. + rough * 2. * (rand(key + i * 13 + j * 5 + 7) - 0.5);
            let d = d * m.half * size * own;
            let lift = rough * 0.8 * (rand(key + i * 17 + j * 3 + 11) - 0.5) * f32::from(j > 0);
            let y = m.foot + high * (up + lift * (1. - up)).max(0.);
            pos(m.at + m.along * d.x + m.along.perp() * d.y, y)
        };
        let middle = pos(m.at, m.foot + high * 0.35);
        for j in 1..rows.len() {
            for i in 0..n {
                let q = [at(j - 1, i), at(j - 1, i + 1), at(j, i + 1), at(j, i)];
                let own = 0.90 + 0.20 * rand(key + i * 7 + j * 31 + 3);
                let (low, up) = (rows[j - 1].2 * own, rows[j].2 * own);
                let out = (q[0] + q[1] + q[2] + q[3]) / 4. - middle;
                self.plane(q, [low, low, up, up], out, STONE);
            }
        }
        let last = rows.len() - 1;
        let peak = pos(m.at, m.top + 0.04);
        for i in 0..n {
            let c = rows[last].2 * (0.96 + 0.08 * rand(key + i + 91));
            self.plane(
                [at(last, i), at(last, i + 1), peak, peak],
                [c; 4],
                UP,
                STONE,
            );
        }
    }
    /// Ice hangs over the rock like a hood and ends in icicles.
    pub(super) fn iced(&mut self, m: &Mass, c: &Crag, (dark, pale): (Vec3, Vec3), key: usize) {
        let high = m.top - m.foot;
        let front = m.foot < FLOOR + 0.06;
        let snow = c.form == Form::Snow;
        let white = pale * vec3(1.42, 1.34, 1.24);
        let (mut blue, mut deep) = (
            dark.lerp(pale, 0.55) * vec3(0.74, 1.10, 1.22),
            dark * vec3(0.36, 0.74, 0.98),
        );
        if snow {
            blue = pale * vec3(1.05, 1.08, 1.10);
            deep = pale * vec3(0.42, 0.50, 0.62);
        }
        let lip = 0.30 + 0.24 * rand(key + 2);
        if front {
            let rock = Mass {
                half: m.half * 0.97,
                top: m.foot + high * (lip + 0.14),
                ..*m
            };
            let c = Crag {
                form: Form::Slab,
                layer: 0.6,
                ..*c
            };
            let raw = |v: Vec3| {
                v * if snow {
                    vec3(0.36, 0.32, 0.31)
                } else {
                    vec3(0.52, 0.46, 0.46)
                }
            };
            self.rock_mass(&rock, &c, (raw(dark), raw(pale)), key + 3);
        }
        let rows = [
            (lip, 0.92, deep),
            (lip + 0.09, 1.10, blue * 0.86),
            (lip + 0.30, 1.13, blue),
            (0.86, 0.90, blue.lerp(white, 0.6)),
            (0.97, 0.56, white),
        ];
        self.turned(m, &rows, 9, 0.07, key);
        if !front || snow {
            return;
        }
        // Icicles on the open side.
        for i in 0..7 {
            let k = key + i * 23 + 5;
            let x = (i as f32 + 0.2 + 0.6 * rand(k)) / 3.5 - 1.;
            let d = vec2(x * 0.94, -1.05 * (1. - 0.45 * x.powi(4))) * m.half;
            let at = m.at + m.along * d.x + m.along.perp() * d.y;
            let from = m.foot + high * (lip + 0.10);
            let long = (0.12 + 0.62 * rand(k + 1).powi(2)) * high.min(2.2);
            let r = 0.035 + 0.05 * rand(k + 2);
            let tip = pos(at, (from - long).max(FLOOR + 0.02));
            for j in 0..4 {
                let on = |j: usize| pos(at + circle(j as f32 * TAU / 4. + 0.4) * r, from);
                let (a, b) = (on(j), on(j + 1));
                let tone = [0.8, 1.15, 1., 0.7][j];
                let out = (a + b) / 2. - pos(at, from);
                self.plane(
                    [a, b, tip, tip],
                    [blue * tone, blue * tone, white, white],
                    out,
                    STONE,
                );
            }
        }
    }
    /// Long clear crystals that lean out of the wall together.
    pub(super) fn spears(&mut self, b: &Block, high: f32, room: f32, pale: Vec3) {
        let along = (b.b - b.a).normalize_or_zero();
        let seat = b.a.lerp(b.b, 0.3 + 0.4 * rand(b.key + 72));
        for i in 0..5 {
            let k = b.key + 700 + i * 31;
            let side = i as f32 - 2.;
            let at = seat + along * side * 0.30 + b.into * (0.25 + 0.5 * rand(k));
            let long = (2.5 - 0.45 * side.abs()) * (0.6 + 0.55 * rand(k + 1));
            let way = pos(
                along * side * 0.24 - b.into * (0.20 + 0.3 * rand(k + 2)),
                1.,
            );
            let foot = pos(at, FLOOR + high * 0.45);
            let long = long.min((FLOOR + room + 0.5 - foot.y).max(0.5));
            let r = 0.11 + 0.10 * rand(k + 3);
            self.ice_spear(foot, way.normalize() * long, r, pale, k);
        }
    }
    pub(super) fn ice_spear(&mut self, foot: Vec3, way: Vec3, r: f32, pale: Vec3, k: usize) {
        const N: usize = 5;
        let side = way.cross(Vec3::X).normalize_or(Vec3::Z);
        let up = side.cross(way).normalize_or(Vec3::X);
        let on = |i: usize, t: f32, size: f32| {
            let d = circle(((i % N) as f32 + rand(k + 7)) * TAU / N as f32) * r * size;
            foot + way * t + side * d.x + up * d.y
        };
        for i in 0..N {
            let tone = [1.35, 0.80, 1.10, 0.62, 0.96][(i + k) % N];
            let c = pale * vec3(0.80, 1.14, 1.26) * tone;
            let (a, b) = (on(i, 0., 0.85), on(i + 1, 0., 0.85));
            let (d, e) = (on(i + 1, 0.74, 1.), on(i, 0.74, 1.));
            let out = (d + e) / 2. - foot - way * 0.74;
            self.plane([a, b, d, e], [c * 0.55, c * 0.55, c, c], out, STONE);
            let tip = foot + way;
            self.plane([e, d, tip, tip], [c * 1.35; 4], out + way * 0.2, STONE);
        }
    }

    /// One sawn block, or a stack of them.
    pub(super) fn sawn(&mut self, m: &Mass, (dark, pale): (Vec3, Vec3), key: usize) {
        let front = m.foot < FLOOR + 0.06;
        let half = m.half * vec2(if front { 0.88 } else { 0.80 }, 1.);
        // Its height is a whole number of courses, and no two lids lie in one plane.
        let count = (((m.top - m.foot) / COURSE).floor() as usize).max(1);
        let top = m.foot + COURSE * count as f32 + 0.05 * rand(key + 8);
        let high = (top - m.foot) / count as f32;
        let (x, y) = (m.along, m.along.perp());
        let at = |i: usize, off: f32, h: f32| {
            let s = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)][i % 4];
            let d = vec2(s.0 * (half.x - off), s.1 * (half.y - off));
            pos(m.at + x * d.x + y * d.y, h)
        };
        let mut lid = Vec3::ZERO;
        for j in 0..count {
            let k = key + j * 37;
            let (low, up) = (m.foot + high * j as f32, m.foot + high * (j + 1) as f32);
            let off = 0.035 * rand(k + 3);
            let tone = dark.lerp(pale, 0.35 + 0.65 * rand(k + 4));
            lid = tone;
            for i in 0..4 {
                let out = (at(i, 0., 0.) + at(i + 1, 0., 0.)) / 2. - pos(m.at, 0.);
                let shade = [0.94, 0.80, 0.94, 0.72][i];
                let c = tone * shade;
                let q = [
                    at(i, off, low + 0.03),
                    at(i + 1, off, low + 0.03),
                    at(i + 1, off, up),
                    at(i, off, up),
                ];
                self.plane(q, [c * 0.84, c * 0.84, c, c], out, STONE);
                let joint = [
                    at(i, off + 0.03, low),
                    at(i + 1, off + 0.03, low),
                    at(i + 1, off + 0.03, low + 0.03),
                    at(i, off + 0.03, low + 0.03),
                ];
                self.plane(joint, [tone * 0.30; 4], out, STONE);
            }
            // Half of each hole that split it stays in the face.
            if front && rand(k + 5) < 0.5 {
                let n = (half.x * 2. / 0.27) as usize;
                for i in 1..n {
                    let t = i as f32 / n as f32;
                    let face =
                        |t: f32, h: f32| at(0, off - 0.006, h).lerp(at(1, off - 0.006, h), t);
                    let wide = 0.028 / half.x;
                    let down = up - high * (0.45 + 0.3 * rand(k + 6));
                    let q = [
                        face(t, down),
                        face(t + wide, down),
                        face(t + wide, up),
                        face(t, up),
                    ];
                    self.plane(q, [tone * 0.44; 4], pos(-y, 0.), STONE);
                }
            }
        }
        let rim = |i: usize, off: f32, h: f32| at(i, off, h);
        for i in 0..4 {
            let q = [
                rim(i, 0., top - 0.04),
                rim(i + 1, 0., top - 0.04),
                rim(i + 1, 0.07, top),
                rim(i, 0.07, top),
            ];
            let out = (q[0] + q[1]) / 2. - pos(m.at, top - 0.3);
            self.plane(q, [lid * 1.5; 4], out + UP, STONE);
        }
        let face = [0, 1, 2, 3].map(|i| rim(i, 0.07, top));
        self.plane(
            face,
            [lid * 1.10, lid * 1.10, lid * 0.86, lid * 0.86],
            UP,
            STONE,
        );
        // The saw left its lines on the top.
        let long = rand(key + 9) < 0.5;
        let lines = if rand(key + 10) < 0.22 { 4 } else { 1 };
        for i in 1..lines {
            let t = i as f32 / 4. + 0.07 * (rand(key + i + 60) - 0.5);
            let (a, b, c, d) = (face[0], face[1], face[2], face[3]);
            let ends = if long {
                [a.lerp(d, t), b.lerp(c, t)]
            } else {
                [a.lerp(b, t), d.lerp(c, t)]
            };
            let way = flat(ends[1] - ends[0]);
            let side = pos(way.perp().normalize_or_zero() * 0.011, 0.);
            let q = [
                ends[0] - side,
                ends[1] - side,
                ends[1] + side,
                ends[0] + side,
            ];
            self.plane(q.map(|p| p + UP * 0.005), [lid * 0.66; 4], UP, STONE);
        }
    }

    /// Soft earth that slumps at its foot.
    pub(super) fn earth(&mut self, m: &Mass, (dark, pale): (Vec3, Vec3), key: usize) {
        let own = dark.lerp(pale, 0.2 + 0.7 * rand(key + 2));
        // Roots hold the dark upper soil together, and it hangs over what crumbles below.
        let soil = own * vec3(0.50, 0.52, 0.50);
        let rows = [
            (0., 1.20, own * 0.70),
            (0.20, 1.02, own * 0.92),
            (0.58, 0.95, own * 1.12),
            (0.70, 1.08, soil * 0.9),
            (0.90, 0.90, soil * 1.25),
            (1.0, 0.52, soil * 1.45),
        ];
        self.turned(m, &rows, 9, 0.12, key);
    }
    /// Roots come over the edge, wind down the wall and run out over the floor.
    pub(super) fn roots(&mut self, b: &Block, high: f32) {
        let long = b.a.distance(b.b);
        let along = (b.b - b.a).normalize_or_zero();
        let count = (long / 1.9).ceil() as usize;
        for i in 0..count {
            let k = b.key + 900 + i * 43;
            if rand(k) > 0.62 {
                continue;
            }
            let at = b.a.lerp(b.b, (i as f32 + rand(k + 1)) / count as f32);
            let big = rand(k + 2);
            let r = 0.07 + 0.11 * big * big;
            let c = rgb(0x7a5a40).lerp(rgb(0xa07a54), rand(k + 3));
            let deep = (1.4 + 1.6 * big).min(b.deep[0].min(b.deep[1]).max(0.4));
            let out = 0.7 + 1.9 * big * rand(k + 5);
            let lean = if rand(k + 4) < 0.5 { 1. } else { -1. };
            let wind = |t: f32| along * lean * (1.1 * t + 0.26 * (t * 7. + rand(k + 6) * 6.).sin());
            let mut line = vec![];
            for s in 0..=12 {
                let t = s as f32 / 12.;
                // Over the top, down the wall, over the floor.
                let (into, up) = if t < 0.34 {
                    let u = t / 0.34;
                    (
                        deep + (0.30 - deep) * u,
                        high * (1.02 + 0.16 * u * (1. - u)) + 0.05,
                    )
                } else if t < 0.60 {
                    let u = (t - 0.34) / 0.26;
                    (0.30 - 0.62 * u.powf(0.6), high * (1. - u) + 0.05)
                } else {
                    let u = (t - 0.60) / 0.40;
                    (-0.32 - out * u, 0.05 * (1. - u))
                };
                line.push(pos(at + b.into * into + wind(t - 0.4), FLOOR + up));
            }
            self.tube(&line, |s| r * (1.1 - 0.85 * (s as f32 / 12.).powi(2)), c);
            for (from, sign) in [(5, -1.), (7, 1.)] {
                let way = along * lean * sign;
                let start = line[from];
                let fork: Vec<Vec3> = (0..=5)
                    .map(|s| {
                        let t = s as f32 / 5.;
                        let p = flat(start) + way * 1.3 * t - b.into * (0.25 + 0.6 * out) * t * t;
                        let up = (start.y - FLOOR) * (1. - t).powf(1.4) + 0.02;
                        pos(p, FLOOR + up)
                    })
                    .collect();
                self.tube(&fork, |s| r * (0.62 - 0.11 * s as f32), c * 0.9);
            }
        }
    }

    /// A dressed wall along one block of the edge, with a pier at every second corner.
    pub(super) fn dressed(&mut self, i: usize, eye: Vec2, (dark, pale): (Vec3, Vec3)) {
        let b = &ROCK.blocks[i];
        let high = b.dressed(eye);
        let foot = b.foot();
        let ends = [b.a, b.b];
        let deep = b.deep.map(|d| d.max(0.1));
        let on = |t: f32, far: f32, h: f32| {
            let [p, q] = [0, 1].map(|j| ends[j] + b.ends[j] * far.min(deep[j]));
            pos(p.lerp(q, t), h)
        };
        let across = |far: [f32; 2], h: [f32; 2]| {
            [
                on(0., far[0], h[0]),
                on(1., far[0], h[0]),
                on(1., far[1], h[1]),
                on(0., far[1], h[1]),
            ]
        };
        let front = pos(-b.into, 0.1);
        let top = FLOOR + high;
        self.plane(
            across([0.03; 2], [foot, top]),
            [dark * 0.32; 4],
            front,
            STONE,
        );
        let long = b.a.distance(b.b);
        let courses = ((high / DRESSED).round() as usize).max(1);
        let n = ((long / 1.15).round() as usize).max(1);
        for j in 0..courses {
            let step = high / courses as f32;
            let (low, up) = (FLOOR + step * j as f32, FLOOR + step * (j + 1) as f32);
            let shift = if j % 2 == 0 { 0. } else { 0.5 };
            let gap = 0.014 / long.max(0.2);
            for s in 0..=n {
                let k = b.key + j * 41 + s * 17 + 300;
                let t = [s as f32 - shift, s as f32 + 1. - shift].map(|t| t / n as f32);
                let (t, u) = (t[0].max(0.) + gap, t[1].min(1.) - gap);
                if u - t < 0.02 {
                    continue;
                }
                let c = dark.lerp(pale, 0.15 + 0.75 * rand(k)) * 0.95;
                let far = -0.03 * rand(k + 1);
                let q = [
                    on(t, far, low + 0.015),
                    on(u, far, low + 0.015),
                    on(u, far, up - 0.015),
                    on(t, far, up - 0.015),
                ];
                self.plane(q, [c * 0.80, c * 0.80, c, c], front, STONE);
            }
        }
        // A plinth, and the coping with bronze set into it.
        let c = dark.lerp(pale, 0.4);
        self.plane(
            across([-0.16; 2], [foot, FLOOR + 0.26]),
            [c * 0.6, c * 0.6, c, c],
            front,
            STONE,
        );
        self.plane(
            across([-0.16, 0.], [FLOOR + 0.26, FLOOR + 0.32]),
            [c * 1.35; 4],
            UP,
            STONE,
        );
        let crown = pale * 1.12;
        self.plane(
            across([-0.15; 2], [top, top + 0.17]),
            [crown * 0.8; 4],
            front,
            STONE,
        );
        self.plane(across([-0.15, 0.], [top, top]), [dark * 0.3; 4], -UP, STONE);
        self.plane(
            across([-0.15, -0.08], [top + 0.17, top + 0.23]),
            [crown * 1.45; 4],
            UP,
            STONE,
        );
        self.plane(
            across([-0.08, 1.25], [top + 0.23; 2]),
            [crown, crown, crown * 0.9, crown * 0.9],
            UP,
            STONE,
        );
        let back = across([1.25; 2], [top - 0.5, top + 0.23]);
        self.plane(back, [dark * 0.5; 4], -front, STONE);
        // A bronze stud here and there; most have fallen out.
        for s in 0..(long / 1.1) as usize {
            let k = b.key + 1100 + s * 7;
            if rand(k) > 0.30 {
                continue;
            }
            let t = ((s as f32 + 0.2 + 0.6 * rand(k + 1)) * 1.1 / long).min(0.95);
            let at = on(t, 0.42 + 0.3 * rand(k + 2), top + 0.236);
            let q = [Vec2::X, Vec2::Y, -Vec2::X, -Vec2::Y].map(|d| {
                at + pos(
                    (b.b - b.a).normalize_or_zero() * d.x * 0.17 + b.into * d.y * 0.17,
                    0.,
                )
            });
            self.plane(q, [rgb(0x8a6c4a); 4], UP, STONE);
        }
        // Where one part stands higher than the next its end shows.
        let beside = b.next.map(|n| &ROCK.blocks[n]).map(|o| o.dressed(eye));
        for j in 0..2 {
            if beside[j] < high - 0.05 {
                let t = j as f32;
                let h = FLOOR + beside[j];
                let q = [
                    on(t, -0.15, h),
                    on(t, 1.25, h),
                    on(t, 1.25, top + 0.23),
                    on(t, -0.15, top + 0.23),
                ];
                let way = (ends[j] - ends[1 - j]).normalize_or_zero();
                self.plane(q, [c * 0.7; 4], pos(way, 0.), STONE);
            }
        }
        if i % 2 == 0 || (beside[0] - high).abs() > 0.05 {
            let low = high.min(beside[0]) < 1.;
            let up = high.max(beside[0]) + if low { 0.30 } else { 0.62 };
            self.pier(
                b.a + b.ends[0] * 0.36,
                b.ends[0].normalize_or(b.into),
                foot,
                up,
                (dark, pale),
                b.key,
            );
        }
    }
    fn pier(
        &mut self,
        at: Vec2,
        into: Vec2,
        foot: f32,
        high: f32,
        (dark, pale): (Vec3, Vec3),
        key: usize,
    ) {
        let along = into.perp();
        let box_of = |f: &mut Frame, half: [f32; 2], h: [f32; 2], c: Vec3| {
            let on = |i: usize, half: f32, h: f32| {
                let s = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)][i % 4];
                pos(at + (along * s.0 + into * s.1) * half, h)
            };
            for i in 0..4 {
                let q = [
                    on(i, half[0], h[0]),
                    on(i + 1, half[0], h[0]),
                    on(i + 1, half[1], h[1]),
                    on(i, half[1], h[1]),
                ];
                let out = (q[0] + q[1]) / 2. - pos(at, h[0]);
                let tone = [1., 0.84, 0.76, 0.92][i];
                f.plane(
                    q,
                    [c * tone; 4],
                    out + UP * (half[0] - half[1]).max(0.) * 3.,
                    STONE,
                );
            }
            [0, 1, 2, 3].map(|i| on(i, half[1], h[1]))
        };
        let own = dark.lerp(pale, 0.55 + 0.3 * rand(key + 5));
        let top = FLOOR + high;
        box_of(self, [0.74, 0.74], [foot, FLOOR + 0.36], own * 0.9);
        box_of(self, [0.74, 0.62], [FLOOR + 0.36, FLOOR + 0.44], own * 1.3);
        box_of(self, [0.62, 0.58], [FLOOR + 0.44, top - 0.20], own);
        box_of(self, [0.76, 0.76], [top - 0.20, top - 0.04], own * 1.15);
        let lid = box_of(self, [0.76, 0.60], [top - 0.04, top + 0.06], own * 1.6);
        let peak = pos(at, top + 0.34);
        for i in 0..4 {
            let (a, b) = (lid[i], lid[(i + 1) % 4]);
            let c = own * [1.30, 1.05, 0.95, 1.18][i];
            self.plane([a, b, peak, peak], [c; 4], UP, STONE);
        }
    }
}
impl Block {
    /// The height of a dressed wall here, in whole courses.
    pub(super) fn dressed(&self, eye: Vec2) -> f32 {
        let high = self.rise(&self.crag, eye);
        (high / DRESSED).round().max(1.) * DRESSED
    }
}
