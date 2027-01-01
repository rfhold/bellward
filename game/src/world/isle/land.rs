//! The rock, turf and things of the island in the sky, built once. It is day up there, so the light of the
//! low sun is part of the colors and no lamp changes them.
use super::PLAIN;
use crate::{
    build::land::wave,
    draw::*,
    models::Facet,
    terrain::{
        Site, TERRAIN,
        isle::{Bridge, Piece, ROOT, Way},
        to_rim, to_segment,
    },
};
use glam::{Quat, Vec2, Vec3, vec2, vec3};
use std::{f32::consts::TAU, sync::LazyLock};

/// Toward the sun, which is low in the south-west.
pub(super) const SUN: Vec3 = vec3(-0.55, 0.62, 0.56);
const SKYLIGHT: Vec3 = vec3(0.50, 0.55, 0.72);
const SUNLIGHT: Vec3 = vec3(0.98, 0.78, 0.48);
/// What far things fade into.
pub(super) const HAZE: u32 = 0xb4bfe2;

pub(super) struct Land {
    /// Rock, turf and things.
    pub core: Vec<Vertex>,
    /// Grass and small marks, which a fall leaves out.
    pub fine: Vec<Vertex>,
    /// Loose rocks that float, with their places.
    pub lumps: Vec<(Vec3, Vec<Vertex>)>,
}
pub(super) static LAND: LazyLock<Land> = LazyLock::new(Land::new);

/// Shadows on the turf.
struct Shade {
    low: Vec2,
    wide: usize,
    dark: Vec<f32>,
}
const FINE: f32 = 6.;
impl Shade {
    fn new(low: Vec2, high: Vec2) -> Self {
        let n = ((high - low) * FINE).ceil();
        Self {
            low,
            wide: n.x as usize,
            dark: vec![0.; n.x as usize * n.y as usize],
        }
    }
    fn cast(&mut self, p: [Vec3; 3]) {
        let q = p.map(|v| (flat(v) - vec2(SUN.x, SUN.z) * (v.y.max(0.) / SUN.y) - self.low) * FINE);
        let area = (q[1] - q[0]).perp_dot(q[2] - q[0]);
        if area.abs() < 1e-3 {
            return;
        }
        let low = q[0].min(q[1]).min(q[2]).floor().max(Vec2::ZERO);
        let high = q[0].max(q[1]).max(q[2]).ceil();
        let rows = self.dark.len() / self.wide;
        for z in low.y as usize..(high.y.max(0.) as usize + 1).min(rows) {
            for x in low.x as usize..(high.x.max(0.) as usize + 1).min(self.wide) {
                let c = vec2(x as f32, z as f32);
                let side = |a: Vec2, b: Vec2| (b - a).perp_dot(c - a) / area;
                if side(q[0], q[1]) >= 0. && side(q[1], q[2]) >= 0. && side(q[2], q[0]) >= 0. {
                    self.dark[z * self.wide + x] = 1.;
                }
            }
        }
    }
    fn soften(&mut self) {
        let old = self.dark.clone();
        let rows = old.len() / self.wide;
        for z in 1..rows - 1 {
            for x in 1..self.wide - 1 {
                let round = (0..9).map(|k| old[(z + k / 3 - 1) * self.wide + x + k % 3 - 1]);
                self.dark[z * self.wide + x] = round.sum::<f32>() / 9.;
            }
        }
    }
    fn at(&self, p: Vec2) -> f32 {
        let q = ((p - self.low) * FINE).round();
        if q.cmplt(Vec2::ZERO).any() || q.x as usize >= self.wide {
            return 0.;
        }
        let i = q.y as usize * self.wide + q.x as usize;
        self.dark.get(i).copied().unwrap_or(0.)
    }
}
fn far(c: Vec3, y: f32) -> Vec3 {
    c.lerp(rgb(HAZE), 0.66 * (-y / 15.).clamp(0., 1.).powf(0.8))
}
fn plain(p: Vec3, c: Vec3) -> Vertex {
    Vertex::new(p, c.extend(1.), PLAIN, 0., 0., 0.)
}
/// The light on turf, with this much shadow.
fn day(c: Vec3, dark: f32) -> Vec3 {
    c * (SKYLIGHT + SUNLIGHT * (SUN.y * (1. - 0.62 * dark)))
}
fn lit(c: Vec3, n: Vec3) -> Vec3 {
    c * (SKYLIGHT * (0.80 + 0.20 * n.y) + SUNLIGHT * n.dot(SUN).max(0.))
}
/// A face of rock or wood. `out` points away from the inside.
fn face(to: &mut Vec<Vertex>, p: [Vec3; 3], out: Vec3, c: Vec3) {
    let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or(Vec3::Y);
    let n = if n.dot(out) < 0. { -n } else { n };
    let c = lit(c, n);
    to.extend(p.map(|v| plain(v, far(c, v.y))));
}
fn quad(to: &mut Vec<Vertex>, p: [Vec3; 4], out: Vec3, c: Vec3) {
    face(to, [p[0], p[1], p[2]], out, c);
    face(to, [p[0], p[2], p[3]], out, c);
}
/// Rings of corners, joined to one skin.
fn loft(to: &mut Vec<Vertex>, rings: &[Vec<Vec3>], tone: impl Fn(usize, usize) -> Vec3) {
    for (j, w) in rings.windows(2).enumerate() {
        let n = w[0].len();
        let middle = w[0].iter().chain(&w[1]).sum::<Vec3>() / (2 * n) as f32;
        for i in 0..n {
            let k = (i + 1) % n;
            let out = ((w[0][i] + w[1][k]) * 0.5 - middle).with_y(0.);
            let out =
                out + Vec3::Y * (w[0][i].distance(w[0][k]) - w[1][i].distance(w[1][k])) * -0.1;
            quad(to, [w[0][i], w[0][k], w[1][k], w[1][i]], out, tone(j, i));
        }
    }
}
fn stone(key: usize) -> Vec3 {
    let c = [0x8f7a72, 0xa28a78, 0xb39a80, 0x9a8580][(rand(key) * 3.99) as usize];
    rgb(c) * (0.90 + 0.22 * rand(key + 1))
}
/// A tapering piece of rock that hangs from `top`.
fn fang(to: &mut Vec<Vertex>, at: Vec2, top: f32, r: f32, deep: f32, key: usize) {
    const RINGS: [(f32, f32); 5] = [
        (0., 1.),
        (0.34, 0.86),
        (0.66, 0.54),
        (0.90, 0.22),
        (1., 0.02),
    ];
    let turn = rand(key) * TAU;
    let wide: [f32; 6] = std::array::from_fn(|i| 0.80 + 0.32 * rand(key + 3 + i));
    let lean = Vec2::from_angle(rand(key + 9) * TAU) * r * 0.30;
    let rings = RINGS.map(|(t, k)| {
        let ring = (0..6).map(|i| {
            let way = Vec2::from_angle(turn + i as f32 * TAU / 6.);
            // The corners do not lie level, so that the breaks are rough.
            let y = t + if t > 0. && t < 1. {
                0.09 * (rand(key + 20 + i) - 0.5)
            } else {
                0.
            };
            pos(at + lean * t + way * r * k * wide[i], top - deep * y)
        });
        ring.collect()
    });
    loft(to, &rings, |j, i| stone(key + i / 2 * 5 + j / 2 * 31));
}
fn tube(
    to: &mut Vec<Vertex>,
    line: &[Vec3],
    r: impl Fn(f32) -> f32,
    sides: usize,
    c: Vec3,
    key: usize,
) {
    let n = line.len();
    let rings: Vec<Vec<Vec3>> = (0..n)
        .map(|i| {
            let way = (line[(i + 1).min(n - 1)] - line[i.saturating_sub(1)]).normalize_or(Vec3::X);
            let side = way.any_orthonormal_vector();
            let up = way.cross(side);
            let r = r(i as f32 / (n - 1) as f32) * (0.88 + 0.24 * rand(key + i));
            (0..sides)
                .map(|k| {
                    let (s, c) = (k as f32 * TAU / sides as f32).sin_cos();
                    line[i] + (side * c + up * s) * r
                })
                .collect()
        })
        .collect();
    for w in rings.windows(2) {
        let middle = w[0].iter().chain(&w[1]).sum::<Vec3>() / (2 * sides) as f32;
        for i in 0..sides {
            let k = (i + 1) % sides;
            let q = [w[0][i], w[0][k], w[1][k], w[1][i]];
            let out = (q[0] + q[2]) * 0.5 - middle;
            quad(to, q, out, c * (0.90 + 0.2 * rand(key + i * 7)));
        }
    }
}
fn slab(to: &mut Vec<Vertex>, at: Vec3, size: Vec3, turn: f32, c: Vec3) {
    let turn = Quat::from_rotation_y(-turn);
    let corner = |x: f32, y: f32, z: f32| at + turn * (vec3(x, y, z) * size * 0.5);
    let ring = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)];
    for i in 0..4 {
        let ((x, z), (u, w)) = (ring[i], ring[(i + 1) % 4]);
        let q = [
            corner(x, -1., z),
            corner(u, -1., w),
            corner(u, 1., w),
            corner(x, 1., z),
        ];
        quad(to, q, turn * vec3(x + u, 0., z + w), c * 0.92);
    }
    let q = ring.map(|(x, z)| corner(x, 1., z));
    quad(to, q, Vec3::Y, c);
}
fn turf(p: Vec2) -> Vec3 {
    let a = 0.5 + 0.5 * wave(p * 0.21, 401);
    let b = 0.5 + 0.5 * wave(p * 0.72, 402);
    let c = rgb(0x688c42).lerp(rgb(0x92ad4e), a);
    c.lerp(rgb(0xc0c26a), 0.55 * (b - 0.35).max(0.))
}
/// A small bunch of blades.
fn tuft(to: &mut Vec<Vertex>, at: Vec2, tall: f32, n: usize, c: Vec3, key: usize) {
    for i in 0..n {
        let k = key + i * 7;
        let way = Vec2::from_angle(rand(k) * TAU);
        let foot = at + way * 0.10 * rand(k + 1);
        let tip = pos(foot + way * tall * 0.45, tall * (0.7 + 0.5 * rand(k + 2)));
        let side = way.perp() * 0.035 * (1. + tall);
        let c = c * (0.86 + 0.3 * rand(k + 3));
        to.extend([
            plain(pos(foot - side, 0.), c * 0.74),
            plain(pos(foot + side, 0.), c * 0.74),
            plain(tip, c * 1.16),
        ]);
    }
}
fn flower(to: &mut Vec<Vertex>, at: Vec2, key: usize) {
    let c = rgb([0xf4ead8, 0xf0c8b8, 0xe8c25a, 0xb9a6de][key % 4]);
    let y = 0.16 + 0.14 * rand(key);
    for i in 0..5 {
        let a = Vec2::from_angle(i as f32 * TAU / 5.) * 0.075;
        let b = Vec2::from_angle((i as f32 + 0.8) * TAU / 5.) * 0.075;
        let c = day(c, 0.) * (0.9 + 0.16 * rand(key + i));
        to.extend([pos(at, y), pos(at + a, y + 0.03), pos(at + b, y + 0.03)].map(|p| plain(p, c)));
    }
}
/// A line with short parts, and the way out of the piece at each point.
fn finer(rim: &[Vec2]) -> Vec<(Vec2, Vec2)> {
    let n = rim.len();
    let area: f32 = (0..n).map(|i| rim[i].perp_dot(rim[(i + 1) % n])).sum();
    let mut line = vec![];
    for i in 0..n {
        let (a, b) = (rim[i], rim[(i + 1) % n]);
        let k = (a.distance(b) / 0.5).ceil().max(1.) as usize;
        line.extend((0..k).map(|j| a.lerp(b, j as f32 / k as f32)));
    }
    let n = line.len();
    let out = |i: usize| {
        let way = line[(i + 2) % n] - line[(i + n - 2) % n];
        -way.perp().normalize_or_zero() * area.signum()
    };
    (0..n).map(|i| (line[i], out(i))).collect()
}
struct Maker {
    core: Vec<Vertex>,
    fine: Vec<Vertex>,
    shade: Shade,
    /// Trodden lines.
    paths: Vec<Vec<Vec2>>,
    /// The ends of all ways, where no edge is marked.
    ends: Vec<(Vec2, f32)>,
}
impl Maker {
    fn trodden(&self, p: Vec2) -> f32 {
        let far = self.paths.iter().flat_map(|l| l.windows(2));
        let far = far
            .map(|w| to_segment(p, w[0], w[1]).0)
            .fold(f32::MAX, f32::min);
        let wide = 0.78 + 0.30 * wave(p * 1.1, 405);
        ((wide + 0.24 - far + 0.10 * wave(p * 3.1, 410)) / 0.30).clamp(0., 1.)
    }
    /// Bare earth beside a brook.
    fn wet(&self, p: Vec2) -> f32 {
        let all = TERRAIN.isle.iter().flat_map(|i| &i.waters);
        let far = all.flat_map(|(half, l)| {
            l.windows(2)
                .map(move |w| to_segment(p, w[0], w[1]).0 - half)
        });
        let far = far.fold(f32::MAX, f32::min) + 0.10 * wave(p * 2.1, 409);
        ((0.34 - far) / 0.2).clamp(0., 1.)
    }
    fn open(&self, p: Vec2) -> bool {
        !self
            .ends
            .iter()
            .any(|(e, half)| e.distance(p) < half + 0.75)
    }
    fn ground(&self, p: Vec2, inside: f32) -> Vec3 {
        // The turf is longer and darker toward the edge.
        let c = turf(p) * (0.84 + 0.16 * (inside / 1.6).clamp(0., 1.));
        let c = c.lerp(rgb(0x7d6a4c), 0.8 * self.wet(p));
        let c = c.lerp(
            rgb(0xc4a878) * (0.92 + 0.12 * wave(p * 1.7, 406)),
            0.85 * self.trodden(p),
        );
        day(c, self.shade.at(p))
    }
    fn top(&mut self, piece: &Piece) {
        let step = if matches!(piece.name.as_str(), "bell" | "cradle") {
            0.2
        } else {
            0.36
        };
        let low = piece.rim.iter().copied().fold(Vec2::INFINITY, Vec2::min) - step;
        let high = piece
            .rim
            .iter()
            .copied()
            .fold(Vec2::NEG_INFINITY, Vec2::max)
            + step;
        let n = ((high - low) / step).ceil().as_uvec2() + 1;
        let place = |x: u32, z: u32| low + vec2(x as f32, z as f32) * step;
        let far: Vec<f32> = (0..n.x * n.y)
            .map(|i| to_rim(&piece.rim, place(i % n.x, i / n.x)))
            .collect();
        for z in 0..n.y - 1 {
            for x in 0..n.x - 1 {
                let at =
                    |a: u32, b: u32| (place(x + a, z + b), far[((z + b) * n.x + x + a) as usize]);
                let c = [at(0, 0), at(1, 0), at(1, 1), at(0, 1)];
                for t in [[c[0], c[1], c[2]], [c[0], c[2], c[3]]] {
                    // Only the part inside the rim.
                    let mut cut: Vec<(Vec2, f32)> = vec![];
                    for i in 0..3 {
                        let (a, b) = (t[i], t[(i + 1) % 3]);
                        if a.1 >= 0. {
                            cut.push(a);
                        }
                        if (a.1 >= 0.) != (b.1 >= 0.) {
                            cut.push((a.0.lerp(b.0, a.1 / (a.1 - b.1)), 0.));
                        }
                    }
                    let v: Vec<_> = (cut.iter())
                        .map(|(p, d)| plain(pos(*p, 0.), self.ground(*p, *d)))
                        .collect();
                    for i in 2..v.len() {
                        self.core.extend([v[0], v[i - 1], v[i]]);
                    }
                }
            }
        }
        // Strokes of other tones, tufts and flowers.
        let count = ((high - low).element_product() * 5.) as usize;
        for i in 0..count {
            let k = i * 13 + low.x as usize * 977;
            let p = low + (high - low) * vec2(rand(k), rand(k + 1));
            let d = to_rim(&piece.rim, p);
            if d < 0.25 {
                continue;
            }
            let wet = self.wet(p);
            if wet > 0.9 {
                continue;
            }
            let (dark, worn) = (self.shade.at(p), self.trodden(p).max(wet));
            if i % 5 < 3 {
                let way = Vec2::from_angle(rand(k + 2) * 0.9 - 0.45) * (0.16 + 0.26 * rand(k + 3));
                let side = way.perp() * (0.18 + 0.2 * rand(k + 4));
                let c = self.ground(p, d) * (0.90 + 0.21 * rand(k + 5));
                let q = [p - way, p + side, p + way, p - side].map(|q| plain(pos(q, 0.012), c));
                self.fine.extend([0, 1, 2, 0, 2, 3].map(|i| q[i]));
            } else if worn < 0.3 {
                let c = day(turf(p) * 1.05, dark);
                tuft(&mut self.fine, p, 0.13 + 0.14 * rand(k + 6), 3, c, k);
            }
            if i % 41 == 0 && worn < 0.1 && wave(p * 0.3, 407) > 0. {
                for j in 0..4 {
                    let off = Vec2::from_angle(rand(k + 30 + j) * TAU) * 0.5 * rand(k + 40 + j);
                    flower(&mut self.fine, p + off, k + j);
                }
            }
        }
    }
    /// Turf that hangs over, earth under it, and broken rock.
    fn edge(&mut self, piece: &Piece, key: usize) {
        let line = finer(&piece.rim);
        let n = line.len();
        let r = |i: usize, s: usize| rand(key * 7919 + (i % n) * 17 + s);
        // How far in and how low each ring of the side is.
        let ring = |i: usize, j: usize| {
            let (p, out) = line[i % n];
            let (by, y) = match j {
                0 => (0.0, -0.09),
                1 => (-0.12, -0.42 - 0.26 * r(i, 1)),
                2 => (0.02 + 0.14 * r(i, 2), -0.50 - 0.26 * r(i, 1)),
                3 => (0.10 * r(i, 3) - 0.12, -1.35 - 0.6 * r(i, 4)),
                4 => (-0.40 - 0.2 * r(i, 5), -2.4 - 1.3 * r(i, 6)),
                _ => (-1.0, -3.6 - 2. * r(i, 7)),
            };
            pos(p + out * by, y)
        };
        for i in 0..n {
            let out = pos(line[i].1, 0.);
            for j in 0..5 {
                let c = match j {
                    0 => rgb(0x5d4334) * (0.85 + 0.3 * r(i, 8)),
                    1 => rgb(0x74594a),
                    _ => stone(key * 31 + i / 3 * 11 + j * 7),
                };
                let q = [
                    ring(i, j),
                    ring(i + 1, j),
                    ring(i + 1, j + 1),
                    ring(i, j + 1),
                ];
                quad(&mut self.core, q, out - Vec3::Y * 0.2, c);
            }
            let ((a, oa), (b, ob)) = (line[i], line[(i + 1) % n]);
            let over = |s: usize| 0.10 + 0.12 * r(s, 9);
            let (p, q) = (a + oa * over(i), b + ob * over(i + 1));
            let c = self.ground(a, 0.);
            let top = [
                pos(a - oa * 0.25, -0.006),
                pos(b - ob * 0.25, -0.006),
                pos(q, -0.05),
                pos(p, -0.05),
            ];
            self.core
                .extend([0, 1, 2, 0, 2, 3].map(|i| plain(top[i], c)));
            // Its lower edge is torn.
            let sun = lit(turf(a), (out * 0.8 + Vec3::Y * 0.5).normalize());
            let way = (q - p) * 0.62;
            for s in 0..2 {
                let from = p.lerp(q, s as f32 * 0.5);
                let low =
                    0.20 + 0.55 * r(i, 11 + s).powi(2) + 0.25 * (0.5 + 0.5 * wave(a * 0.6, 408));
                let c = sun * (0.86 + 0.24 * r(i, 13 + s));
                let tip = pos(from + way * (0.3 + 0.4 * r(i, 15 + s)) - oa * 0.05, -low);
                self.core.extend([
                    plain(pos(from - way * 0.08, -0.04), c),
                    plain(pos(from + way * 1.08, -0.04), c),
                    plain(tip, c * 0.62),
                ]);
            }
            if i % 4 == (key % 4) && r(i, 20) < 0.6 {
                let long = 0.9 + 1.9 * r(i, 21);
                let bend = oa.perp() * (r(i, 22) - 0.5) * 1.2;
                let at = |t: f32| {
                    let out = oa * (0.18 * (t * 2.6).sin() - 0.1 + 0.05 * t);
                    pos(a + out + bend * t * t, -0.35 - long * t)
                };
                let root: Vec<Vec3> = (0..6).map(|i| at(i as f32 / 5.)).collect();
                let c = rgb(0x7a5a44) * (0.8 + 0.4 * r(i, 23));
                tube(
                    &mut self.core,
                    &root,
                    |t| 0.075 * (1. - 0.85 * t),
                    4,
                    c,
                    i * 3,
                );
            }
            // Taller grass, stones and flowers say where the ground ends.
            if self.open(a) && self.wet(a) < 0.5 {
                let p = a - oa * (0.10 + 0.28 * r(i, 24));
                let c = day(turf(a) * 1.08, self.shade.at(p));
                tuft(
                    &mut self.fine,
                    p,
                    0.30 + 0.26 * r(i, 25),
                    6,
                    c,
                    key * 311 + i * 19,
                );
                if r(i, 26) < 0.17 {
                    let p = a - oa * (0.30 + 0.3 * r(i, 27));
                    self.boulder(p, 0.14 + 0.20 * r(i, 28).powi(2), key * 53 + i * 23);
                }
                if r(i, 29) < 0.16 {
                    flower(&mut self.fine, a - oa * 0.45, key + i * 3);
                }
            }
        }
        // The rock below is a bundle of tapering pieces, longest under the middle.
        let low = piece.rim.iter().copied().fold(Vec2::INFINITY, Vec2::min);
        let high = piece
            .rim
            .iter()
            .copied()
            .fold(Vec2::NEG_INFINITY, Vec2::max);
        const GAP: f32 = 1.55;
        let n = ((high - low) / GAP).ceil().as_uvec2();
        for i in 0..n.x * n.y {
            let k = key * 6007 + i as usize * 41;
            let cell = vec2((i % n.x) as f32, (i / n.x) as f32);
            let p = low + (cell + 0.15 + 0.7 * vec2(rand(k), rand(k + 1))) * GAP;
            let d = to_rim(&piece.rim, p);
            if d < 0.6 {
                continue;
            }
            let deep = (2.6 + 1.45 * d.min(7.)) * (0.62 + 0.80 * rand(k + 2));
            let wide = (1.05 + 0.75 * rand(k + 3)).min(d * 0.95);
            fang(&mut self.core, p, -0.9, wide, deep, k + 5);
        }
    }
    fn boulder(&mut self, at: Vec2, r: f32, key: usize) {
        let ring = |y: f32, k: f32| -> Vec<Vec3> {
            (0..6)
                .map(|i| {
                    let way = Vec2::from_angle(i as f32 * TAU / 6. + rand(key));
                    pos(at + way * r * k * (0.78 + 0.4 * rand(key + i)), y * r)
                })
                .collect()
        };
        let rings = [
            ring(-0.1, 1.),
            ring(0.5, 0.92),
            ring(0.95, 0.5),
            ring(1.02, 0.02),
        ];
        loft(&mut self.core, &rings, |j, i| {
            stone(key + i / 2) * if j == 2 { 1.12 } else { 1. }
        });
    }
    fn way(&mut self, b: &Bridge, key: usize) {
        let along = |far: f32| {
            let mut left = far;
            for w in b.line.windows(2) {
                let d = w[0].distance(w[1]);
                if left <= d {
                    return (w[0].lerp(w[1], left / d), (w[1] - w[0]) / d);
                }
                left -= d;
            }
            let n = b.line.len();
            (b.line[n - 1], (b.line[n - 1] - b.line[n - 2]).normalize())
        };
        let long: f32 = b.line.windows(2).map(|w| w[0].distance(w[1])).sum();
        let sag = |t: f32| -0.10 - 0.28 * (4. * t * (1. - t));
        let wood =
            |k: usize| rgb(0xa9835a).lerp(rgb(0x8b7462), rand(k)) * (0.86 + 0.26 * rand(k + 1));
        match b.way {
            Way::Stones => {
                for (i, w) in b.line.windows(2).enumerate() {
                    let root: Vec<Vec3> = (0..=5)
                        .map(|j| {
                            let t = j as f32 / 5.;
                            pos(w[0].lerp(w[1], t), -0.42 - 0.14 * (t * TAU / 2.).sin())
                        })
                        .collect();
                    tube(
                        &mut self.core,
                        &root,
                        |_| ROOT * 0.62,
                        6,
                        rgb(0x7f5f48),
                        key + i * 9,
                    );
                    for s in [-1., 1.] {
                        let side = (w[1] - w[0]).normalize().perp() * s * 0.3;
                        let line: Vec<Vec3> = root.iter().map(|p| *p + pos(side, 0.06)).collect();
                        tube(
                            &mut self.core,
                            &line,
                            |_| 0.12,
                            5,
                            rgb(0x93704f),
                            key + i * 5,
                        );
                    }
                }
                for (i, p) in b.line.iter().enumerate() {
                    if inland(*p) < 0.4 {
                        self.stepping(*p, b.half, key + i * 71);
                    }
                    // A small one lies on the root between two large ones.
                    if let Some(q) = b.line.get(i + 1) {
                        let m = p.lerp(*q, 0.5) + (*q - *p).perp() * 0.05 * (rand(key + i) - 0.5);
                        if inland(m) < 0.1 {
                            self.stepping(m, b.half * 0.44, key + i * 71 + 33);
                        }
                    }
                }
            }
            Way::Root => {
                // One great root, worn flat on top by feet.
                let n = 22;
                let rings: Vec<Vec<Vec3>> = (0..=n)
                    .map(|j| {
                        let t = j as f32 / n as f32;
                        let (p, way) = along(long * t);
                        let thick = 1. + 0.10 * (t * 17. + 1.).sin();
                        let end = 1. - 0.75 * (2. * (t - 0.5).abs()).powi(6);
                        (0..10)
                            .map(|k| {
                                let (y, x) = (k as f32 * TAU / 10. + TAU / 20.).sin_cos();
                                let x = x * b.half * 1.06 * thick * (0.95 + 0.1 * rand(key + k));
                                let y = if y > 0. { y * 0.10 } else { y * 0.92 * end };
                                let low = 0.5 * sag(t) - 0.06 * (1. - end);
                                pos(p + way.perp() * x, y + low)
                            })
                            .collect()
                    })
                    .collect();
                loft(&mut self.core, &rings, |j, k| {
                    let worn = (1..4).contains(&k);
                    let c = if worn { rgb(0xb08a62) } else { rgb(0x7f5f48) };
                    c * (0.90 + 0.18 * rand(key + k * 3 + j / 3 * 31))
                });
                // Thin ones wind round it and hold on to both sides.
                for (s, from) in [(-1., 0.), (1., 2.1), (-1., 3.6), (1., 5.2)] {
                    let k = key + (from * 10.) as usize;
                    let line: Vec<Vec3> = (0..=18)
                        .map(|j| {
                            let t = j as f32 / 18.;
                            let (p, way) = along(long * t);
                            let turn = (t * 5. + from).sin();
                            let low = -0.32 - 0.24 * (t * 7. + from).cos();
                            let off = s * (b.half + 0.10 + 0.14 * turn);
                            pos(p + way.perp() * off, low + 0.5 * sag(t))
                        })
                        .collect();
                    let c = rgb(0x94704f) * (0.85 + 0.25 * rand(k));
                    tube(&mut self.core, &line, |_| 0.13, 6, c, k);
                }
            }
            Way::Planks | Way::Chain => {
                let n = (long / 0.36).round() as usize;
                for i in 0..n {
                    let t = (i as f32 + 0.5) / n as f32;
                    let (p, way) = along(long * t);
                    let k = key + i * 3;
                    let size = vec3(0.31, 0.10, b.half * (1.94 + 0.14 * rand(k + 5)));
                    let turn = way.to_angle() + 0.07 * (rand(k + 2) - 0.5);
                    slab(&mut self.core, pos(p, sag(t) + 0.01), size, turn, wood(k));
                }
                let (chain, c) = if b.way == Way::Chain {
                    (true, rgb(0x7d7683))
                } else {
                    (false, rgb(0xb59664))
                };
                // The rails begin where the ground ends, and hang from post to post.
                let bare: Vec<f32> = (0..=60)
                    .map(|i| i as f32 / 60.)
                    .filter(|t| inland(along(long * t).0) < 0.45)
                    .collect();
                let (Some(from), Some(to)) = (bare.first(), bare.last()) else {
                    return;
                };
                let spans = ((to - from) * long / 1.7).round().max(2.);
                for s in [-1., 1.] {
                    let rail = |u: f32| {
                        let t = from + (to - from) * u;
                        let (p, way) = along(long * t);
                        let hang = 4. * (u * spans).fract() * (1. - (u * spans).fract());
                        let out = b.half + 0.05 + 0.20 * hang;
                        pos(p + way.perp() * s * out, 0.86 + 0.5 * sag(t) - 0.34 * hang)
                    };
                    let steps = (spans * if chain { 9. } else { 7. }) as usize;
                    let line: Vec<Vec3> =
                        (0..=steps).map(|j| rail(j as f32 / steps as f32)).collect();
                    if chain {
                        // Links stand and lie in turns.
                        for (j, w) in line.windows(2).enumerate() {
                            let (r, tone) = if j % 2 == 0 {
                                (0.085, 0.8)
                            } else {
                                (0.04, 1.35)
                            };
                            tube(&mut self.core, w, |_| r, 4, c * tone, key);
                        }
                    } else {
                        tube(&mut self.core, &line, |_| 0.04, 4, c, key);
                    }
                    for j in 0..=spans as usize {
                        let top = rail((j as f32 / spans).min(0.9999));
                        let end = j == 0 || j == spans as usize;
                        let r = if end { 0.13 } else { 0.07 };
                        let post = [top.with_y(-0.45), top + Vec3::Y * 0.12];
                        tube(&mut self.core, &post, |_| r, 6, rgb(0x86644a), key + 4);
                    }
                }
            }
        }
    }
    /// A small rock that one can stand on.
    fn stepping(&mut self, at: Vec2, r: f32, key: usize) {
        let mut rough = rock(
            at,
            -0.10,
            r * 0.94,
            1.0 + 2.2 * r * rand(key + 40),
            key,
            true,
        );
        self.core.append(&mut rough);
        self.flag(at, r * 1.04, 0.012, key);
    }
    /// A flat stone, paler in the middle where feet have worn it.
    fn flag(&mut self, at: Vec2, r: f32, y: f32, key: usize) {
        const N: usize = 9;
        let ring = |k: f32, y: f32| -> Vec<Vec3> {
            let one = |i: usize| {
                let turn = (i as f32 + 0.5 * rand(key + i * 3)) * TAU / N as f32 + rand(key) * TAU;
                let wide = r * k * (0.84 + 0.24 * rand(key + 60 + i));
                pos(at + Vec2::from_angle(turn) * wide, y)
            };
            (0..N).map(one).collect()
        };
        let (worn, top, low) = (ring(0.62, y + 0.012), ring(1., y), ring(1.03, y - 0.16));
        let tone = 0.92 + 0.14 * rand(key + 80);
        for i in 0..N {
            let k = (i + 1) % N;
            let c = day(rgb(0xd2c1a0), 0.) * tone;
            self.core
                .extend([pos(at, y + 0.012), worn[i], worn[k]].map(|v| plain(v, c)));
            // Moss has some of the corners.
            let c = if rand(key + 90 + i) < 0.28 {
                turf(at) * 0.95
            } else {
                rgb(0xb5a184) * (0.90 + 0.16 * rand(key + 100 + i))
            };
            let c = day(c, 0.) * tone;
            let q = [worn[i], worn[k], top[k], top[i]].map(|v| plain(v, c));
            self.core.extend([0, 1, 2, 0, 2, 3].map(|i| q[i]));
        }
        loft(&mut self.core, &[top, low], |_, i| {
            rgb(0x94816c) * (0.84 + 0.2 * rand(key + i))
        });
    }
    /// Stones in the path before a way over the edge.
    fn flags(&mut self, from: Vec2, to: Vec2, half: f32) {
        let way = (to - from).normalize_or_zero();
        let key = (from.x.abs() * 31. + from.y.abs() * 17.) as usize * 13;
        for (i, (far, side, r)) in [
            (0.35, -0.42, 0.40),
            (0.55, 0.38, 0.46),
            (1.30, -0.12, 0.44),
            (2.05, 0.30, 0.34),
            (2.45, -0.36, 0.30),
        ]
        .into_iter()
        .enumerate()
        {
            let p = from + way * far + way.perp() * side * half;
            if inland(p) > r {
                self.flag(p, r, 0.016, key + i * 121);
            }
        }
    }
    /// Where a brook comes out of the ground, and the stones beside it.
    fn spring(&mut self, half: f32, line: &[Vec2], key: usize) {
        let [from, next, ..] = line else { return };
        let way = (*next - *from).normalize_or(Vec2::Y);
        for (i, turn) in [-2.05, -1.35, -0.62, 0.05, 0.75, 1.45, 2.1]
            .into_iter()
            .enumerate()
        {
            let k = key + i * 37;
            let far = half * 1.35 + 0.08 * rand(k);
            let p = *from + Vec2::from_angle(turn).rotate(-way) * far;
            self.boulder(p, 0.24 + 0.26 * rand(k + 1), k);
        }
        let mut run = 0.;
        for w in line.windows(2) {
            let (d, way) = (w[0].distance(w[1]), (w[1] - w[0]).normalize_or(way));
            while run < d {
                let k = key + 400 + (w[0].x.abs() * 9. + run * 40.) as usize * 7;
                for s in [-1., 1.] {
                    let k = k + if s > 0. { 3 } else { 0 };
                    let p = w[0] + way * run + way.perp() * s * (half + 0.10 + 0.16 * rand(k));
                    if rand(k + 1) < 0.62 && inland(p) > 0.15 {
                        self.boulder(p, 0.07 + 0.13 * rand(k + 2).powi(2), k);
                    }
                }
                run += 0.34;
            }
            run -= d;
        }
    }
}
/// Metres from the edge of the nearest piece, less than zero in the air.
fn inland(p: Vec2) -> f32 {
    let pieces = TERRAIN.isle.iter().flat_map(|i| &i.pieces);
    pieces
        .map(|q| to_rim(&q.rim, p))
        .fold(f32::NEG_INFINITY, f32::max)
}
/// A loose piece of the plate with its turf.
fn rock(at: Vec2, y: f32, r: f32, deep: f32, key: usize, step: bool) -> Vec<Vertex> {
    let mut out = vec![];
    let ring = |k: f32, y: f32| -> Vec<Vec3> {
        (0..8)
            .map(|i| {
                let way = Vec2::from_angle(i as f32 * TAU / 8. + rand(key));
                pos(at + way * r * k * (0.88 + 0.2 * rand(key + i)), y)
            })
            .collect()
    };
    let top = ring(1., y);
    // A stepping stone is bare and pale, so that one sees at once where the foot goes.
    let c = if step { rgb(0xc9b592) } else { turf(at) };
    let side = if step { rgb(0xa8947a) } else { turf(at) };
    for i in 0..8 {
        let p = [pos(at, y + 0.01), top[i], top[(i + 1) % 8]];
        let c = far(day(c, 0.) * (0.94 + 0.12 * rand(key + i * 3)), y);
        out.extend(p.map(|v| plain(v, c)));
    }
    let lip = ring(1.07, y - 0.10);
    let low = ring(0.98, y - 0.20 - 0.1 * rand(key));
    loft(&mut out, &[top, lip.clone(), low], |_, i| {
        side * (0.72 + 0.2 * rand(key + i))
    });
    for i in 0..if step { 3 } else { 8 } {
        // Torn turf here as well.
        let (a, b) = (lip[i], lip[(i + 1) % 8]);
        let tip = a.lerp(b, 0.3 + 0.4 * rand(key + i + 9)) - Vec3::Y * (0.18 + 0.3 * rand(key + i));
        face(&mut out, [a, b, tip], a - pos(at, a.y), turf(at) * 0.85);
    }
    fang(&mut out, at, y - 0.16, r * 0.98, deep, key + 7);
    for i in 0..2 {
        let off = Vec2::from_angle(rand(key + 50 + i) * TAU) * r * 0.42;
        fang(
            &mut out,
            at + off,
            y - 0.2,
            r * 0.5,
            deep * (0.5 + 0.6 * rand(key + 60 + i)),
            key + 70 * i,
        );
    }
    out
}
impl Land {
    fn new() -> Self {
        let Some(isle) = &TERRAIN.isle else {
            return Self {
                core: vec![],
                fine: vec![],
                lumps: vec![],
            };
        };
        let mut m = Maker {
            core: vec![],
            fine: vec![],
            shade: Shade::new(isle.low, isle.high),
            paths: vec![],
            ends: vec![],
        };
        let things = TERRAIN.landmarks.iter().filter(|l| TERRAIN.sky(l.at));
        for l in things {
            let turn = Quat::from_rotation_y(l.turn);
            let faces: &[Facet] = Frame::model(*l);
            let rick =
                matches!(l.site, Site::Local(i, _) if TERRAIN.models[i].name == "meadows-rick");
            for f in faces {
                let p = f.corners.map(|v| pos(l.at, 0.) + turn * v * l.size);
                let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or(Vec3::Y);
                // Gold belongs to the bell alone.
                let c = if rick {
                    f.color.lerp(rgb(0x8f8a5c), 0.62) * 0.9
                } else {
                    f.color
                };
                let c = if f.glow { c * 1.5 } else { lit(c, n) };
                m.core.extend(p.map(|v| plain(v, c)));
                if !f.glow {
                    m.shade.cast(p);
                }
            }
        }
        for _ in 0..4 {
            m.shade.soften();
        }
        // From each way to the place that it leads to.
        for b in &isle.bridges {
            let back: Vec<Vec2> = b.line.iter().rev().copied().collect();
            for line in [&b.line, &back] {
                let end = line[0];
                let Some(piece) = isle.pieces.iter().find(|p| to_rim(&p.rim, end) > -0.6) else {
                    continue;
                };
                let spots = isle.spots.iter().map(|s| s.1);
                let spots = spots.filter(|s| to_rim(&piece.rim, *s) > 0.);
                let to = spots.min_by(|a, b| a.distance(end).total_cmp(&b.distance(end)));
                let to = to.unwrap_or(piece.middle);
                // The part of the way that lies on the turf belongs to the path.
                let steps = line.windows(2).flat_map(|w| {
                    let n = (w[0].distance(w[1]) / 0.1).ceil().max(1.) as usize;
                    (0..n).map(move |i| w[0].lerp(w[1], i as f32 / n as f32))
                });
                let on: Vec<Vec2> = steps
                    .take_while(|p| to_rim(&piece.rim, *p) > 0.)
                    .step_by(4)
                    .collect();
                let edge = on.last().copied();
                m.ends.push((edge.unwrap_or(end), b.half));
                m.flags(edge.unwrap_or(end), to, b.half);
                let bend = (to - end).perp() * 0.12;
                let mid = (end + to) * 0.5 + bend;
                m.paths
                    .push(on.into_iter().rev().chain([end, mid, to]).collect());
            }
        }
        for (i, p) in isle.pieces.iter().enumerate() {
            m.top(p);
            m.edge(p, i + 1);
        }
        for (i, b) in isle.bridges.iter().enumerate() {
            m.way(b, 5000 + i * 700);
        }
        for (i, (half, line)) in isle.waters.iter().enumerate() {
            m.spring(*half, line, 7000 + i * 900);
        }
        let lumps = isle.lumps.iter().enumerate().map(|(i, (at, y, r))| {
            let deep = r * (1.7 + 1.3 * rand(i * 5 + 2));
            (pos(*at, *y), rock(*at, *y, *r, deep, 9000 + i * 97, false))
        });
        Self {
            core: m.core,
            fine: m.fine,
            lumps: lumps.collect(),
        }
    }
}
