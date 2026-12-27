//! A cut through the rock at the same places as the underground walls.
use crate::{
    draw::*,
    sim::Snapshot,
    terrain::cave::{self, FLOOR, HALF, HALL, MINE, PLAN, POOL},
};
use glam::{Vec2, Vec3, vec2, vec3};
use std::f32::consts::TAU;

const STONE: f32 = 180.;
const WATER: f32 = 181.;
const LIGHT: f32 = 182.;
const FLAT: f32 = 179.;

fn seed(p: Vec2) -> usize {
    let c = cave::cell(p);
    ((c.x + 2048) * 4096 + c.y + 2048) as usize
}

impl Frame {
    fn cut_stone(&mut self, a: Vec3, b: Vec3, tint: Vec3, kind: f32) {
        let base = [a, a.with_x(b.x), b.with_y(a.y), a.with_z(b.z)];
        let lid = base.map(|v| v.with_y(b.y));
        self.face([lid[0], lid[2], lid[1]], tint, kind);
        self.face([lid[0], lid[3], lid[2]], tint, kind);
        if a.y == b.y {
            return;
        }
        for j in 0..4 {
            let k = (j + 1) % 4;
            self.face([base[j], lid[j], lid[k]], tint * 0.76, kind);
            self.face([base[j], lid[k], base[k]], tint * 0.76, kind);
        }
    }
    fn steps_below(&mut self, door: Vec2) {
        let top = cave::top(door);
        for i in 0..16 {
            let z = 0.25 * i as f32;
            let h = cave::tread(door, z + 0.125);
            let tint = rgb(0x978c85) * (0.86 + 0.24 * rand(i + 752));
            let shade = if self.underground {
                1.
            } else {
                1. - (z / 4.).powi(2) * 0.95
            };
            let split = (rand(173 + i) - 0.5) * 1.38;
            for (x, end, light) in [(-HALF, split, 1.), (split, HALF, 0.86)] {
                self.cut_stone(
                    pos(top + vec2(x, -z - 0.25), FLOOR - 0.03),
                    pos(top + vec2(end, -z), h),
                    tint * (shade * light),
                    STONE,
                );
            }
            self.cut_stone(
                pos(top - vec2(HALF, z + 0.253), h - 0.038),
                pos(top + vec2(HALF, -z - 0.218), h + 0.005),
                tint * (shade * 0.42),
                STONE,
            );
        }
        for sign in [-1., 1.] {
            let side = top + Vec2::X * sign * (HALF + 0.15);
            for i in 0..5 {
                let z = 0.8 * i as f32;
                let a = side - vec2(0.15, z + 0.8);
                let b = side + vec2(0.15, -z);
                self.cut_stone(
                    pos(a, FLOOR),
                    pos(b, cave::tread(door, z) + 0.24),
                    rgb(0x776b69),
                    STONE,
                );
            }
        }
        if self.underground {
            let crest = cave::tread(door, 0.);
            // The masonry is visible from the other side of the stairs.
            let stone = rgb(0x706371);
            for row in 0..8 {
                let low = FLOOR + (crest - FLOOR) * row as f32 / 8.;
                let high = FLOOR + (crest - FLOOR) * (row + 1) as f32 / 8.;
                let mut x = -HALF;
                for i in 0..6 {
                    let k = seed(top) + row * 79 + i * 7;
                    let mut end = x + 0.54 + 0.57 * rand(k);
                    if end > HALF - 0.32 {
                        end = HALF;
                    }
                    self.cut_stone(
                        pos(top + vec2(x, 0.), low + 0.014),
                        pos(top + vec2(end - 0.018, 0.23 + 0.10 * rand(k + 1)), high),
                        stone * (0.76 + 0.42 * rand(k + 2)),
                        STONE,
                    );
                    if end == HALF {
                        break;
                    }
                    x = end;
                }
            }
            for sign in [-1., 1.] {
                let end = top + vec2(sign * (HALF + 0.13), 0.15);
                let key = seed(end);
                self.outcrop(end, 0.52, crest - FLOOR + 0.42, key, stone);
                self.outcrop(
                    end + vec2(-sign * 0.33, 0.16),
                    0.46,
                    1.23,
                    key + 7,
                    stone * 0.84,
                );
                for i in 0..5 {
                    let k = key + i * 113;
                    let a = end - vec2(sign * 1.63 * rand(k), -0.26);
                    self.outcrop(a, 0.09 + 0.26 * rand(k + 4), 0.48 * rand(k + 2), k, stone);
                }
                let toe = end - Vec2::Y * 3.89;
                self.outcrop(toe, 0.35, 1.1, key + 21, stone);
                let lamp = pos(toe, FLOOR + 1.11);
                self.mote(lamp, 0.112, rgb(0xffda72), 1.);
                self.halo(lamp, 0.73, vec3(1., 0.46, 0.12).extend(0.48));
                self.glow(toe, toe, vec3(0.77, 0.34, 0.11), 2.6);
            }
            self.glow(top - Vec2::X, top + Vec2::X, vec3(0.74, 0.44, 0.19), 3.4);
        }
    }
    pub(super) fn mine(&mut self) {
        for door in cave::mouths() {
            if !self.shows(door, 6., 5.) {
                continue;
            }
            self.steps_below(door);
            if door != MINE {
                continue;
            }
            let p = |x, y, z| pos(MINE + vec2(x, z), y);
            self.cut_stone(p(-2., 0., -3.), p(2., 3.2, -2.5), rgb(0x1a171c), 1.);
            self.cut_stone(p(-2., 2.66, -2.5), p(2., 3.2, 1.5), rgb(0x4c433f), 1.);
            for sign in [-1., 1.] {
                let x = sign * 1.78;
                self.cut_stone(
                    p(x - 0.23, 0., -2.5),
                    p(x + 0.23, 2.7, 1.49),
                    rgb(0x655451),
                    1.,
                );
                for i in 0..3 {
                    let z = 1.45 - i as f32 * 1.85;
                    let c = rgb(0x85583c);
                    self.log(p(x, 0., z), p(x, 2.8, z), 0.26, 0.22, c);
                    self.log(p(x, 1.68, z), p(x * 0.50, 2.72, z), 0.14, 0.15, c * 0.85);
                    if sign > 0. {
                        self.log(p(-2.2, 2.84, z), p(2.2, 2.84, z), 0.28, 0.26, c * 1.12);
                    }
                }
                for i in 0..11 {
                    let k = 573 + 19 * i;
                    let a = p(
                        sign * (2. + rand(k) * 0.22),
                        2.5 * rand(k + 1) - 0.4,
                        1.1 - rand(k + 2) * 3.7,
                    );
                    self.cobble(a, 0.72, 1.16, k, rgb(0x72675b));
                }
            }
            for i in 0..5 {
                self.cobble(
                    p(i as f32 - 2., 2.79, -0.7),
                    1.42,
                    0.7 + rand(i) * 0.4,
                    237 + i,
                    rgb(0x686368),
                );
            }
        }
    }

    pub(super) fn cavern(&mut self, state: &Snapshot, extent: f32) {
        let me = state.self_of(state.you()).at;
        let far = extent + 5.;
        let close = |a: Vec2, b: Vec2| me.distance_squared(me.clamp(a, b)) <= far * far;
        self.cut_stone(
            pos(me - far, FLOOR - 0.14),
            pos(me + far, FLOOR - 0.14),
            rgb(0x100e1a),
            STONE,
        );
        for &(a, b) in &PLAN.ground {
            if !close(a, b) {
                continue;
            }
            self.cut_stone(pos(a, FLOOR), pos(b, FLOOR), Vec3::ONE, FLAT);
        }
        self.glow(me, me, vec3(0.195, 0.137, 0.097), 5.8);
        let mut lights = vec![];
        for &(a, b) in &PLAN.walls {
            if !close(a, b) {
                continue;
            }
            let mut p = a + 0.25;
            while p.x < b.x {
                if p.distance_squared(me) <= far * far {
                    let k = seed(p);
                    let height = 0.61 + 1.65 * rand(k);
                    let r = 0.58 + 0.35 * rand(k + 1);
                    let tint = rgb(0x514559).lerp(rgb(0x586477), rand(k + 2));
                    self.outcrop(p, r, height, k, tint);
                    if rand(k + 3) < 0.14 {
                        let p = p + circle(6.28 * rand(k + 4)) * r * 0.76;
                        self.outcrop(p, 0.3, 0.48, k + 6, tint * 0.64);
                    }
                    if rand(k + 7) < 0.066 {
                        let places = [Vec2::Y, Vec2::X, -Vec2::Y, -Vec2::X];
                        if let Some(foot) = places
                            .into_iter()
                            .map(|d| p + d * r)
                            .find(|&q| PLAN.under(q))
                        {
                            self.fungi(foot, k);
                            lights.push(foot);
                        }
                    }
                }
                p.x += 0.5;
            }
        }
        if me.distance(POOL) < far + 7. {
            self.pool_below();
        }
        for door in cave::mouths().filter(|m| m.distance(me) < far + 4.) {
            self.steps_below(door);
        }
        if me.distance(HALL) < far + 32. {
            self.silk(me, far);
        }
        if let Some(play) = &state.play {
            lights.extend(
                play.plants
                    .iter()
                    .filter(|p| p.lift < 0. && p.gone.is_none() && p.at.distance(me) < far)
                    .map(|p| p.at),
            );
        }
        lights.sort_by(|a, b| a.distance_squared(me).total_cmp(&b.distance_squared(me)));
        for p in lights.into_iter().take(6) {
            self.glow(p, p, vec3(0.095, 0.59, 0.51), 3.55);
        }
    }
    fn outcrop(&mut self, at: Vec2, size: f32, height: f32, k: usize, color: Vec3) {
        let tilt = circle(rand(k + 89) * TAU) * size * 0.42;
        let top = pos(at + tilt, FLOOR + height);
        let ring = |i: usize| {
            let i = i % 6;
            let turn = (i as f32 + rand(k + 10) * 0.8) * TAU / 6.;
            let d = circle(turn) * size * (0.88 + 0.22 * rand(k + i * 31));
            [
                pos(at + d, FLOOR - 0.2),
                pos(
                    at + 0.78 * d + tilt * 0.4,
                    FLOOR + height * (0.48 + rand(k + 11 + i) * 0.37),
                ),
            ]
        };
        for j in 0..6 {
            let ([a, b], [c, d]) = (ring(j), ring(j + 1));
            self.face([a, b, c], color * 0.59, STONE);
            self.face([c, b, d], color * 0.72, STONE);
            self.face([b, top, d], color, STONE);
        }
    }
    fn fungi(&mut self, p: Vec2, k: usize) {
        for i in 0..5 {
            let j = k + i * 13;
            let root = pos(
                p + circle(i as f32 * 2.4) * (0.36 * rand(j + 9)),
                FLOOR - 0.025,
            );
            let s = 0.07 + 0.117 * rand(j);
            let hat = root + vec3(0.04, s * 2.2, -0.05);
            let rim = |n: usize| hat + pos(circle(n as f32 * TAU / 6.) * s, 0.);
            for n in 0..6 {
                let (a, b) = (rim(n), rim(n + 1));
                self.face(
                    [a, b, hat + UP * s * 0.74],
                    rgb(0x7af2cd) * (0.66 + 0.34 * rand(j + n)),
                    LIGHT,
                );
                self.face([a, b, hat - UP * s * 0.25], rgb(0x2c9680), LIGHT);
                self.face(
                    [root, hat + (a - hat) * 0.27, hat + (b - hat) * 0.27],
                    rgb(0x91b0a9),
                    STONE,
                );
            }
        }
        self.halo(
            pos(p, FLOOR + 0.2),
            0.84,
            vec3(0.1, 0.68, 0.56).extend(0.17),
        );
    }
    fn pool_below(&mut self) {
        let point = |p| {
            Vertex::new(
                pos(p, FLOOR + 0.018),
                Vec3::ONE.extend(1.),
                WATER,
                cave::edge(p),
                0.,
                0.,
            )
        };
        for z in -10..10 {
            for x in -13..13 {
                let a = POOL + vec2(x as f32, z as f32) * 0.5;
                let q = [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y].map(|d| point(a + d * 0.5));
                if q.iter().any(|v| v.ink[0] > 0.) {
                    self.solid.extend([0, 1, 2, 2, 3, 0].map(|i| q[i]));
                }
            }
        }
        for i in 0..54 {
            let k = i * 127 + 236;
            let unit = circle(rand(k) * TAU);
            let p = POOL + unit * vec2(1.3, 1.) * (4.33 + 0.48 * rand(k + 1));
            let size = 0.046 + 0.23 * rand(k + 2).powi(2);
            self.outcrop(p, size * 1.36, size, k, rgb(0x5f747c));
        }
        self.glow(
            POOL - Vec2::X * 2.,
            POOL + Vec2::X * 2.,
            vec3(0.035, 0.26, 0.42),
            6.,
        );
    }
    fn silk(&mut self, me: Vec2, far: f32) {
        for i in 0..25 {
            let d = circle(i as f32 * TAU / 25.);
            let key = i * 91 + 4371;
            let center = HALL + d * (26.7 + rand(key) * 2.23);
            if me.distance(center) > far + 6. {
                continue;
            }
            let up = pos(
                center + d.perp() * (rand(key + 2) - 0.5),
                FLOOR + 0.47 + 0.52 * rand(key + 1),
            );
            let c = vec3(0.46, 0.57, 0.82).extend(0.22 + 0.21 * rand(key + 7));
            let strand = |n: usize| {
                let n = n % 11;
                let v = circle(n as f32 * TAU / 11. + rand(key + n) * 0.17)
                    * (0.71 + 0.43 * rand(key + n * 11));
                pos(
                    center + d.perp() * v.x * 3.7 + d * v.y * 2.6,
                    FLOOR + 0.05 + (0.5 + v.y * 0.5) * 1.9,
                )
            };
            for n in 0..11 {
                let (a, b) = (strand(n), strand(n + 1));
                self.line(up, a, 0.013, c);
                for j in 1..=5 {
                    if j > 2 && rand(key + n * 37 + j) < 0.17 {
                        continue;
                    }
                    let f = j as f32 * 0.15;
                    let mid = up.lerp((a + b) * 0.5, f * 0.91) - UP * f * 0.09;
                    self.line(up.lerp(a, f), mid, 0.008, c);
                    self.line(up.lerp(b, f), mid, 0.008, c);
                }
            }
        }
    }
}
