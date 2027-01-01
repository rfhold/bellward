//! The walls of the pit: closed basalt columns in two rows, with a few tall groups on the rim.
use crate::{
    draw::*,
    terrain::{
        TERRAIN,
        pit::{LEAST, PIECES, Pit, WALL},
    },
    world::{
        features::{Place, What},
        ground::noise,
    },
};
use glam::{Vec2, Vec3, vec2};
use std::f32::consts::TAU;

/// Pieces of a wall drawn and kept together.
const RUN: usize = 4;

pub(crate) fn places() -> Vec<Place> {
    let Some(pit) = &TERRAIN.pit else {
        return vec![];
    };
    let mut out = vec![];
    for (i, [a, b]) in TERRAIN.claws.iter().enumerate() {
        out.push(Place {
            what: What::Claw(i),
            at: a.midpoint(*b),
            reach: a.distance(*b) / 2. + 3.,
            tall: 1.,
        });
    }
    for (i, (wide, line)) in TERRAIN.cooling.iter().enumerate() {
        let at = line.iter().sum::<Vec2>() / line.len() as f32;
        let far = line.iter().map(|p| p.distance(at)).fold(0., f32::max);
        out.push(Place {
            what: What::Cooling(i),
            at,
            reach: far + wide + 1.,
            tall: 0.3,
        });
    }
    for from in (0..PIECES).step_by(RUN) {
        for wall in 0..2 {
            let turn = Pit::turn(from + RUN / 2);
            let (foot, _, high) = pit.spoke(turn).walls()[wall];
            out.push(Place {
                what: What::Bowl(wall, from),
                at: pit.place(turn, foot + WALL / 2.),
                reach: 6.,
                tall: high + 4.6,
            });
        }
    }
    out
}

/// Stone by its height over the floor: baked red at the bottom, then layers of dark and ash. All of
/// it is warm enough that the shader does not take it for cold stone.
fn layer(y: f32, key: usize) -> Vec3 {
    let dark = rgb(0x4a3130).lerp(rgb(0x553a35), rand(key));
    let bed = noise(vec2(y * 0.9 + 4., 2.5));
    let stone = dark.lerp(rgb(0x7d5a4c), ((bed - 0.52) * 5.).clamp(0., 1.));
    let baked = rgb(0xb5502a);
    stone.lerp(baked, (1. - y / 3.4).clamp(0., 1.).powf(1.4))
}

impl Frame {
    fn basalt(&mut self, p: [Vec3; 3], c: Vec3) {
        for v in p {
            self.solid
                .push(Vertex::new(v, c.extend(1.), 152., 0.8, 0., 0.));
        }
    }
    /// A column with a bevelled head. `half` is its half width along the wall and across it, `low`
    /// is under the ground at its foot.
    fn basalt_column(
        &mut self,
        (at, along): (Vec2, Vec2),
        half: Vec2,
        (low, high): (f32, f32),
        pale: f32,
        key: usize,
    ) {
        // No two outlines are the same: the corners are neither even in number nor in place.
        let n = 5 + (rand(key + 71) * 2.99) as usize;
        let turn = rand(key) * TAU;
        let ring = |k: usize| {
            let k = k % n;
            let d = circle(turn + (k as f32 + 0.55 * (rand(key + k * 5) - 0.5)) * TAU / n as f32)
                * (0.96 + 0.16 * rand(key + k * 3 + 1));
            along * (d.x * half.x) + along.perp() * (d.y * half.y)
        };
        // The head tips a little.
        let tip = circle(rand(key + 60) * TAU) * 0.045;
        let head = |d: Vec2, y: f32| pos(at + d, y + d.dot(tip));
        let bevel = 0.13;
        let mut rows = vec![low];
        let mut y = (low / 1.3).floor() * 1.3 + 1.3;
        while y < high - 0.5 {
            if y > low + 0.4 {
                rows.push(y);
            }
            y += 1.3;
        }
        rows.push(high - bevel);
        for k in 0..n {
            let (a, b) = (ring(k), ring(k + 1));
            let tone = 0.84 + 0.26 * rand(key + k * 11 + 2);
            for (i, w) in rows.windows(2).enumerate() {
                let c = layer((w[0] + w[1]) / 2., key) * tone;
                let last = i + 2 == rows.len();
                let [p, q] = [pos(at + a, w[0]), pos(at + b, w[0])];
                let [s, t] = if last {
                    [head(a, w[1]), head(b, w[1])]
                } else {
                    [pos(at + a, w[1]), pos(at + b, w[1])]
                };
                self.basalt([p, s, q], c);
                self.basalt([q, s, t], c * 0.96);
            }
            // Soot lies on the heads, and their edges are chipped pale.
            let soot = rgb(0x3d2c2c).lerp(rgb(0x5b443e), rand(key + 90));
            let [s, t] = [head(a, high - bevel), head(b, high - bevel)];
            let [u, v] = [head(a * 0.86, high), head(b * 0.86, high)];
            let edge = layer(high, key) * 1.5;
            self.basalt([s, u, t], edge);
            self.basalt([t, u, v], edge);
            // What stands out of the soot is swept clean.
            let cap = soot.lerp(rgb(0x9c7a68), pale) * (0.92 + 0.12 * rand(key + 91));
            self.basalt([u, head(Vec2::ZERO, high + 0.02), v], cap);
        }
    }
    /// Shadow of a wall on the ground behind its foot, which lies at another height than the top.
    fn wall_shadow(&mut self, quad: [Vec3; 4], ground: f32) {
        let [a, b, c, d] = quad.map(|v| v - UP * ground);
        let first = self.solid.len();
        self.shadow([a, b, c]);
        self.shadow([c, b, d]);
        for v in &mut self.solid[first..] {
            v.position[1] += ground + 0.015;
        }
    }
    pub(crate) fn bowl(&mut self, wall: usize, from: usize) {
        let pit = TERRAIN.pit.as_ref().unwrap();
        self.columns(pit, wall, from);
        for i in from..from + RUN {
            let ends = [i, i + 1].map(|i| {
                let turn = Pit::turn(i);
                (turn, pit.spoke(turn).walls()[wall])
            });
            let [(a, (f, low, high)), (b, (g, low2, high2))] = ends;
            let tall = (high - low).min(high2 - low2);
            if tall < LEAST {
                continue;
            }
            let key = 7001 + wall * 40_009 + i * 131;
            // The dark behind the columns.
            let back = |turn: f32, foot: f32, low: f32, high: f32| {
                [
                    (-0.05, low - 0.3),
                    (0.7, low + (high - low) * 0.6),
                    (1.35, high - 0.12),
                    (WALL + 0.1, high - 0.02),
                ]
                .map(|(d, y)| pos(pit.place(turn, foot + d), y))
            };
            let (p, q) = (back(a, f, low, high), back(b, g, low2, high2));
            // One looks down over a low wall and sees it, where it should not be a black slit.
            let deep = 0.70 - 0.36 * ((tall - 1.4) / 1.6).clamp(0., 1.);
            for k in 0..3 {
                let c = if k == 2 {
                    rgb(0x3b2a28)
                } else {
                    layer(p[k].y + 1.2, key) * deep
                };
                self.basalt([p[k], p[k + 1], q[k]], c);
                self.basalt([q[k], p[k + 1], q[k + 1]], c);
            }
            let crown = Pit::crown(wall, i);
            let ground = low.min(low2);
            let [s, t] = [
                pos(pit.place(a, f + 1.2), high + crown + 0.2),
                pos(pit.place(b, g + 1.2), high2 + crown + 0.2),
            ];
            let [u, v] = [
                pos(pit.place(a, f + 1.2), ground),
                pos(pit.place(b, g + 1.2), ground),
            ];
            // Only where it falls to the inside.
            let inward = -Vec2::from_angle((a + b) / 2.);
            if crate::world::ground::shadow_slope().dot(inward) > 0. {
                self.wall_shadow([u, s, v, t], ground);
            }
        }
    }
    /// Columns that stand shoulder to shoulder from the foot to the rim, in two rows. Each has a
    /// width and a height of its own.
    fn columns(&mut self, pit: &Pit, wall: usize, from: usize) {
        let piece = |t: f32| {
            let i = from + (t as usize).min(RUN - 1);
            let part = t - (i - from) as f32;
            let [(f, low, high), (g, low2, high2)] =
                [i, i + 1].map(|i| pit.spoke(Pit::turn(i)).walls()[wall]);
            let mix = |a: f32, b: f32| a + (b - a) * part;
            let stands = (high - low).min(high2 - low2) >= LEAST;
            (i, mix(f, g), mix(low, low2), mix(high, high2), stands)
        };
        for row in 0..2 {
            let key = 7001 + wall * 40_009 + from * 131 + row * 2003;
            // The front has more and narrower ones than what stands behind it.
            let many = [[3, 4, 5], [2, 3, 4]][row][(rand(key + 1) * 2.99) as usize];
            let parts: Vec<f32> = (0..many)
                .map(|n| 0.45 + 1.6 * rand(key + n * 17 + 2).powi(2))
                .collect();
            let all: f32 = parts.iter().sum();
            let mut t = 0.;
            for (n, part) in parts.into_iter().enumerate() {
                let k = key + n * 37 + 11;
                let wide = part / all * RUN as f32;
                let middle = t + wide / 2.;
                t += wide;
                let (i, foot, low, high, stands) = piece(middle);
                if !stands {
                    continue;
                }
                let angle = Pit::turn(from) + middle * TAU / PIECES as f32;
                let deep = [0.88 + 0.22 * rand(k + 3), 1.02][row];
                let far = foot + [deep - 0.12 + 0.3 * rand(k + 4), WALL - 0.95][row];
                // Neighbours step up and down, the front a little lower than the rim.
                let step = [-0.95, -0.15][row] + [0.95, 0.6][row] * rand(k + 6);
                let tall = high - low;
                let crown = Pit::crown(wall, i);
                let over = if crown > 0. {
                    crown * [0.25 + 0.4 * rand(k + 7), 0.86 + 0.14 * rand(k + 7)][row]
                } else {
                    step * (tall / 2.4).min(1.)
                };
                // Where a wall runs out it ends in small stones, not in a slab.
                let most = 0.22 + 0.42 * tall;
                let half = vec2(
                    (wide / 2. * TAU / PIECES as f32 * far * 1.2).min(most),
                    deep.min(most),
                );
                let at = pit.place(angle, far);
                self.basalt_column(
                    (at, Vec2::from_angle(angle).perp()),
                    half,
                    (low - 0.35, high + over),
                    (0.10 + 0.14 * rand(k + 8) + over.max(0.) / 3.4).min(0.8),
                    k,
                );
            }
        }
    }
    /// Four furrows side by side, each longer than a person. The ground cannot be cut, so each is
    /// drawn as one sees a cut: dark, with light on the side that the sun reaches.
    pub(crate) fn claw(&mut self, [from, to]: [Vec2; 2], key: usize) {
        const PARTS: usize = 12;
        let way = (to - from).normalize_or(Vec2::X);
        // Toward the side that faces the sun.
        let side = way.perp();
        let side = side * -side.dot(-crate::world::ground::shadow_slope()).signum();
        let long = from.distance(to);
        for n in 0..4 {
            let k = key * 401 + n * 59 + 11;
            let off = (n as f32 - 1.5) * 1.25;
            let start = long * (0.10 * rand(k) + 0.06 * (off / 1.9).abs());
            let end = long * (1. - 0.12 * rand(k + 1) - 0.10 * (off / 1.9).abs());
            let middle = |t: f32| {
                let bend = 1.5 * (t - 0.5).powi(2);
                from + way * (start + (end - start) * t) + side * (off * (1. - 0.22 * t) + bend)
            };
            let up = |p: Vec2, y: f32| pos(p, TERRAIN.soil(p).height + y);
            let row = |i: usize| {
                let t = i as f32 / PARTS as f32;
                // A point where it came down, widest and deepest just before it let go.
                let wide = 0.52 * t.powf(0.7) * (1. - t.powi(9) * 0.45) + 0.01;
                let rough = |s: usize| 1. + 0.22 * (rand(k + i * 7 + s) - 0.5);
                [
                    (-wide * 1.35 * rough(0), 0.022),
                    (-wide * rough(1), 0.03),
                    (wide * 0.62 * rough(2), 0.03),
                    (wide * rough(3), 0.03),
                    (wide * 1.3 * rough(4), 0.022),
                ]
                .map(|(s, y)| up(middle(t) + side * s, y))
            };
            for i in 0..PARTS {
                let (a, b) = (row(i), row(i + 1));
                for m in 0..4 {
                    let c = [0x3a2c30, 0x140c0f, 0x7a5a4e, 0x4a393b][m];
                    let c = rgb(c) * (0.94 + 0.12 * rand(k + i * 13 + m));
                    self.basalt([a[m], b[m], a[m + 1]], c);
                    self.basalt([a[m + 1], b[m], b[m + 1]], c);
                }
            }
            // What it tore out lies heaped up at the end.
            for j in 0..5 {
                let q = k + j * 23 + 300;
                let across = (j as f32 - 2.) * 0.24;
                let far = 1. + (0.25 + 0.35 * rand(q) - 0.10 * (j as f32 - 2.).abs()) / long;
                self.clod(middle(far) + side * across, 0.24 + 0.17 * rand(q + 1), q);
            }
        }
    }
    /// A tongue of lava under a crust. It is hot in the middle, and its rim is cold.
    pub(crate) fn cooling(&mut self, (wide, line): &(f32, Vec<Vec2>), key: usize) {
        const CELL: f32 = 0.62;
        let ways = |p: Vec2| {
            let near = TERRAIN.trails.iter().flat_map(|(half, line)| {
                let half = *half;
                (line.windows(2))
                    .map(move |w| crate::terrain::to_segment(p, w[0], w[1]).0 - half - 0.5)
            });
            near.fold(f32::MAX, f32::min)
        };
        // Metres from the rim into the tongue.
        let deep = |p: Vec2| {
            let d = (line.windows(2))
                .map(|w| crate::terrain::to_segment(p, w[0], w[1]).0)
                .fold(f32::MAX, f32::min);
            let rough = 1.5 * (noise(p * 0.55 + key as f32 * 9.) - 0.5);
            (wide + rough - d).min(ways(p) + 0.6 * rough)
        };
        let low = line.iter().fold(Vec2::MAX, |a, p| a.min(*p)) - wide - 1.;
        let high = line.iter().fold(Vec2::MIN, |a, p| a.max(*p)) + wide + 1.;
        let n = ((high - low) / CELL).ceil().as_ivec2();
        let seed = |x: i32, y: i32| {
            let k = key * 977 + ((x + 40) * 131 + y + 40) as usize * 3;
            let off = vec2(rand(k), rand(k + 1)) - 0.5;
            (
                low + (vec2(x as f32, y as f32) + 0.5 + off * 0.85) * CELL,
                k,
            )
        };
        for i in 0..n.x * n.y {
            let (x, y) = (i % n.x, i / n.x);
            let (at, k) = seed(x, y);
            let inside = deep(at);
            if inside < 0. {
                continue;
            }
            let r = 2. * CELL;
            let mut ring = vec![at - r, at + vec2(r, -r), at + r, at + vec2(-r, r)];
            for j in (0..25).filter(|j| *j != 12) {
                let (other, _) = seed(x + j % 5 - 2, y + j / 5 - 2);
                let way = other - at;
                let over = |p: Vec2| (p - (at + other) / 2.).dot(way);
                let mut cut = vec![];
                for (m, a) in ring.iter().enumerate() {
                    let b = ring[(m + 1) % ring.len()];
                    let (u, v) = (over(*a), over(b));
                    if u <= 0. {
                        cut.push(*a);
                    }
                    if (u < 0.) != (v < 0.) {
                        cut.push(a.lerp(b, u / (u - v)));
                    }
                }
                ring = cut;
            }
            // Broad places are hot, others are nearly out.
            let fire = noise(at * 0.38 + 7.) - 0.32;
            let heat = (inside / 1.5).clamp(0., 1.) * (fire * 3.2).clamp(0.06, 1.);
            let on = |p: Vec2, y: f32| pos(p, TERRAIN.soil(p).height + y);
            let glow = rgb(0x6e1708).lerp(rgb(0xe8531a), heat) * (0.16 + 0.50 * heat);
            let crust = rgb(0x2c2126).lerp(rgb(0x4b3a3d), rand(k + 2) * (1. - 0.6 * heat));
            let gap = 1. - 0.10 - 0.16 * heat;
            // Some plates sank, and one sees the fire on them.
            let c = if heat > 0.5 && rand(k + 3) < 0.13 {
                glow * 0.55
            } else {
                crust
            };
            let up = 0.035 + 0.03 * rand(k + 4);
            for (m, a) in ring.iter().enumerate() {
                let b = ring[(m + 1) % ring.len()];
                let [s, t] = [*a, b].map(|p| at + (p - at) * gap);
                let [u, v] = [*a, b].map(|p| at + (p - at) * gap * 0.80);
                let bare = [on(*a, 0.016), on(b, 0.016), on(s, 0.016), on(t, 0.016)];
                for q in [[0, 2, 1], [1, 2, 3]] {
                    let q = q.map(|i: usize| bare[i]);
                    self.solid
                        .extend(q.map(|v| Vertex::new(v, glow.extend(1.), 184., 0., 0., 0.)));
                }
                let edge = c * 1.45 + glow * 0.10;
                self.basalt([on(s, 0.016), on(u, up), on(t, 0.016)], edge);
                self.basalt([on(t, 0.016), on(u, up), on(v, up)], edge);
                self.basalt([on(u, up), on(at, up + 0.012), on(v, up)], c);
            }
        }
    }
    /// A broken piece of the crust.
    fn clod(&mut self, at: Vec2, r: f32, key: usize) {
        let low = TERRAIN.soil(at).height - 0.05;
        let turn = rand(key) * TAU;
        let ring = |k: usize, s: f32, y: f32| {
            let way = circle(turn + (k % 5) as f32 * TAU / 5.);
            pos(at + way * r * s * (0.8 + 0.4 * rand(key + k % 5)), low + y)
        };
        let top = r * (0.9 + 0.5 * rand(key + 9));
        let c = rgb(0x5d4542).lerp(rgb(0x836257), rand(key + 11));
        for k in 0..5 {
            let [a, b, d, e] = [
                ring(k, 1.15, 0.),
                ring(k + 1, 1.15, 0.),
                ring(k, 0.6, top),
                ring(k + 1, 0.6, top * 0.86),
            ];
            self.basalt([a, d, b], c * 0.8);
            self.basalt([b, d, e], c * 0.9);
            self.basalt([d, pos(at, low + top), e], c * 1.2);
        }
    }
}
