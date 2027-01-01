//! More forms of rock, one for each region that is not in `form`.
use super::{
    super::super::draw::*,
    PLAIN, STONE,
    crag::{Crag, Mass},
    form::Form,
    rock::{Block, ROCK},
};
use crate::terrain::cave::FLOOR;
use glam::{Vec2, Vec3, vec2, vec3};
use std::f32::consts::TAU;

/// Metres to a course of the desert kings.
const COURSE: f32 = 0.8;

impl Block {
    /// A point of a wall along this block: how far along, how deep in the rock, how high.
    pub(super) fn on(&self, t: f32, far: f32, h: f32) -> Vec3 {
        let ends = [self.a, self.b];
        let [p, q] = [0, 1].map(|j| ends[j] + self.ends[j] * far.min(self.deep[j].max(0.1)));
        pos(p.lerp(q, t), h)
    }
    fn strip(&self, t: [f32; 2], far: [f32; 2], h: [f32; 2]) -> [Vec3; 4] {
        [
            self.on(t[0], far[0], h[0]),
            self.on(t[1], far[0], h[0]),
            self.on(t[1], far[1], h[1]),
            self.on(t[0], far[1], h[1]),
        ]
    }
    /// The height of a wall of the kings here.
    fn courses(&self, eye: Vec2) -> f32 {
        let own = self.rise(&self.crag, eye);
        (own / COURSE).round().clamp(1., 4.) * COURSE
    }
}

impl Frame {
    /// A square beam that stays with its tile.
    fn bar(&mut self, a: Vec3, b: Vec3, up: Vec3, wide: f32, c: Vec3) {
        let way = (b - a).normalize_or(Vec3::X);
        let side = way.cross(up).normalize_or(Vec3::Z) * wide / 2.;
        let up = side.cross(way);
        let ring = [-side - up, side - up, side + up, up - side];
        for k in 0..4 {
            let (m, n) = (ring[k], ring[(k + 1) % 4]);
            let c = c * [0.80, 0.94, 1.12, 0.90][k];
            self.plane([a + m, b + m, b + n, a + n], [c; 4], m + n, STONE);
        }
        for (end, way) in [(a, -way), (b, way)] {
            self.plane(ring.map(|r| end + r), [c * 1.2; 4], way, STONE);
        }
    }
    /// A face that picks cut: many small planes, with a seam of ore here and there.
    pub(super) fn hewn(&mut self, m: &Mass, (dark, pale): (Vec3, Vec3), key: usize) {
        let front = m.foot < FLOOR + 0.06;
        let (x, y) = (m.along, m.along.perp());
        let high = m.top - m.foot;
        let at = |u: f32, v: f32, h: f32| {
            let d = vec2(u, v) * m.half;
            pos(m.at + x * d.x + y * d.y, h)
        };
        // Its top corners differ.
        let lid = |i: usize| m.top - 0.16 * high.min(1.8) * rand(key + i * 3 + 40);
        let own = dark.lerp(pale, 0.2 + 0.6 * rand(key + 2));
        let corner = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)];
        let (n, rows) = if front {
            (4, ((high / 0.6).round() as usize).clamp(1, 5))
        } else {
            (1, 1)
        };
        let ore = front && rand(key + 5) < 0.2;
        for side in 0..if front { 4 } else { 0 } {
            let ((u0, v0), (u1, v1)) = (corner[side], corner[(side + 1) % 4]);
            let (h0, h1) = (lid(side), lid((side + 1) % 4));
            let out = pos(x * (u0 + u1) + y * (v0 + v1), 0.).normalize_or(UP);
            let (n, rows) = if side == 2 { (1, 1) } else { (n, rows) };
            let point = |i: usize, j: usize| {
                let (s, t) = (i as f32 / n as f32, j as f32 / rows as f32);
                let edge = i == 0 || i == n;
                let push = if edge { 0. } else { 0.17 };
                let k = key + side * 400 + i * 19 + j * 7;
                let top = h0 + (h1 - h0) * s;
                let h = m.foot + (top - m.foot) * t;
                at(u0 + (u1 - u0) * s, v0 + (v1 - v0) * s, h) + out * push * (rand(k + 60) - 0.35)
            };
            for i in 0..n {
                for j in 0..rows {
                    let k = key + side * 600 + i * 23 + j * 11;
                    let q = [
                        point(i, j),
                        point(i + 1, j),
                        point(i + 1, j + 1),
                        point(i, j + 1),
                    ];
                    // One plane is lit from above, the next looks down.
                    let c = own * (0.62 + 0.46 * rand(k + 80)) * if j == 0 { 0.8 } else { 1. };
                    let c = if ore && (i + j + key) % 4 == 0 {
                        vec3(0.62, 0.27, 0.11) * (0.8 + 0.5 * rand(k))
                    } else {
                        c
                    };
                    self.plane(q, [c, c, c * 1.08, c * 1.08], out, STONE);
                }
            }
        }
        if !front {
            for side in 0..4 {
                let ((u0, v0), (u1, v1)) = (corner[side], corner[(side + 1) % 4]);
                let q = [
                    at(u0, v0, m.foot),
                    at(u1, v1, m.foot),
                    at(u1, v1, lid((side + 1) % 4)),
                    at(u0, v0, lid(side)),
                ];
                let out = pos(x * (u0 + u1) + y * (v0 + v1), 0.);
                let c = own * [0.86, 0.7, 0.6, 0.76][side];
                self.plane(q, [c; 4], out, STONE);
            }
        }
        let rim = |i: usize, s: f32| at(corner[i % 4].0 * s, corner[i % 4].1 * s, lid(i % 4));
        for i in 0..4 {
            let q = [rim(i, 1.), rim(i + 1, 1.), rim(i + 1, 0.9), rim(i, 0.9)];
            self.plane(q, [own * 1.55; 4], UP, STONE);
        }
        let q = [0, 1, 2, 3].map(|i| rim(i, 0.9));
        let c = own * 1.06;
        self.plane(q, [c, c, c * 0.8, c * 0.8], UP, STONE);
    }
    /// Boards behind posts keep loose rock out of the mine.
    pub(super) fn timber(&mut self, b: &Block, high: f32) {
        let long = b.a.distance(b.b);
        if long < 1.8 || rand(b.key + 31) > 0.42 {
            return;
        }
        let high = high.min(2.3);
        let wood = |k: usize| rgb(0x6b4a34).lerp(rgb(0x9c7350), rand(k)) * 0.95;
        let front = pos(-b.into, 0.1);
        let rows = (high / 0.42) as usize;
        for j in 0..rows {
            let k = b.key + j * 5;
            if rand(k + 33) < 0.16 {
                continue;
            }
            let (low, up) = (0.42 * j as f32 + 0.05, 0.42 * j as f32 + 0.41);
            let t = [0.06 + 0.05 * rand(k + 1), 0.94 - 0.05 * rand(k + 2)];
            let h = [FLOOR + low, FLOOR + up];
            let c = wood(k + 3);
            self.plane(
                b.strip(t, [-0.19; 2], h),
                [c * 0.7, c * 0.7, c, c],
                front,
                STONE,
            );
            self.plane(
                b.strip(t, [-0.19, 0.1], [h[1]; 2]),
                [c * 1.35; 4],
                UP,
                STONE,
            );
        }
        for t in [0.12, 0.5, 0.88] {
            let k = b.key + (t * 100.) as usize;
            let foot = b.on(t, -0.30, FLOOR - 0.05);
            let top = b.on(t, -0.26, FLOOR + high + 0.12 + 0.2 * rand(k + 4));
            self.bar(foot, top, pos(b.into, 0.), 0.17, wood(k + 6) * 1.1);
        }
    }
    /// Pillars of basalt with six sides that broke off at different heights.
    pub(super) fn six_sided(&mut self, m: &Mass, (dark, pale): (Vec3, Vec3), key: usize) {
        let high = m.top - m.foot;
        let r = (m.half.x * 0.36).clamp(0.36, 1.3);
        let step = vec2(r * 1.74, r * 1.5);
        let n = (m.half * 2. / step).ceil().as_ivec2().max(glam::IVec2::ONE);
        let lean = circle(rand(key / 7 + 1) * TAU) * 0.10 * high.min(2.);
        for i in 0..n.x * n.y {
            let c = glam::ivec2(i % n.x, i / n.x);
            let k = key + i as usize * 29;
            let shift = 0.5 * (c.y & 1) as f32;
            let d = (c.as_vec2() + 0.5 + vec2(shift - 0.25, 0.)) * step - m.half;
            let at = m.at + m.along * d.x + m.along.perp() * d.y;
            // The outer ones are the shortest.
            let low = (0.55 * (1. - c.y as f32 / n.y as f32) + 0.4 * rand(k + 3)) * high * 0.55;
            let top = m.top - (low / 0.17).round() * 0.17;
            let top = top.max(m.foot + 0.35);
            let ring = |j: usize, h: f32, size: f32| {
                let p = at + circle((j % 6) as f32 * TAU / 6. + 0.2) * r * size;
                pos(p + lean * ((h - m.foot) / high), h)
            };
            let own = dark.lerp(pale, 0.1 + 0.8 * rand(k + 5));
            for j in 0..6 {
                let q = [
                    ring(j, m.foot, 1.),
                    ring(j + 1, m.foot, 1.),
                    ring(j + 1, top - 0.05, 0.98),
                    ring(j, top - 0.05, 0.98),
                ];
                let out = (q[0] + q[1]) / 2. - pos(at, m.foot);
                let tone = own * [1., 0.72, 0.56, 0.62, 0.84, 1.1][j];
                self.plane(q, [tone * 0.55, tone * 0.55, tone, tone], out, STONE);
                let rim = [q[3], q[2], ring(j + 1, top, 0.86), ring(j, top, 0.86)];
                self.plane(rim, [own * 1.7; 4], out + UP, STONE);
            }
            let q =
                |a: usize, b: usize, c: usize, d: usize| [a, b, c, d].map(|j| ring(j, top, 0.86));
            let c = own * 1.12;
            self.plane(q(0, 1, 2, 3), [c, c, c * 0.9, c * 0.9], UP, STONE);
            self.plane(q(3, 4, 5, 0), [c * 0.9, c, c, c * 0.9], UP, STONE);
        }
    }
    /// Fire shows in cracks at the foot of the rock.
    pub(super) fn cracks(&mut self, b: &Block, often: f32) {
        if rand(b.key + 77) > often {
            return;
        }
        let long = b.a.distance(b.b).max(0.5);
        for i in 0..3 {
            let k = b.key + 1300 + i * 17;
            let t = 0.12 + 0.76 * rand(k);
            let wide = (0.10 + 0.14 * rand(k + 1)) / long;
            let up = 0.12 + 0.34 * rand(k + 2);
            let side = 0.5 * (rand(k + 3) - 0.5) / long;
            let q = [
                b.on(t - wide, -0.24, FLOOR + 0.02),
                b.on(t + wide, -0.24, FLOOR + 0.02),
                b.on(t + side, -0.16, FLOOR + up),
                b.on(t + side, -0.16, FLOOR + up),
            ];
            let c = rgb(0xff6a22).lerp(rgb(0xffb04a), rand(k + 4));
            self.plane(q, [c, c, c * 0.5, c * 0.5], pos(-b.into, 0.4), PLAIN);
        }
    }
    /// Slag that ran down and set: black lumps with sharp folds.
    pub(super) fn slag(&mut self, m: &Mass, (dark, pale): (Vec3, Vec3), key: usize) {
        let own = dark.lerp(pale, 0.3 * rand(key + 2));
        let rows = [
            (0., 1.16, own * 0.5),
            (0.26, 1.02, own * 0.95),
            (0.34, 0.86, own * 0.6),
            (0.66, 0.92, own * 1.25),
            (0.74, 0.74, own * 0.75),
            (0.94, 0.62, pale * 1.1),
        ];
        self.turned(m, &rows, 7, 0.15, key);
    }
    /// Rock that water has worn round, with a wet shine on top.
    pub(super) fn wet(&mut self, m: &Mass, (dark, pale): (Vec3, Vec3), key: usize) {
        let own = dark.lerp(pale, 0.15 + 0.7 * rand(key + 2));
        let rows = [
            (0., 0.90, own * 0.45),
            (0.16, 1.05, own * 0.78),
            (0.40, 1.12, own * 1.05),
            (0.58, 0.98, own * 0.66),
            (0.78, 1.04, own * 1.12),
            (0.95, 0.76, pale * 1.32),
        ];
        self.turned(m, &rows, 10, 0.035, key);
    }
    /// Dripstone at the foot of the wall.
    pub(super) fn drips(&mut self, b: &Block, pale: Vec3) {
        for i in 0..4 {
            let k = b.key + 1500 + i * 19;
            if rand(k) > 0.42 {
                continue;
            }
            let at = b.a.lerp(b.b, rand(k + 1)) + b.into * (0.05 + 0.2 * rand(k + 2));
            let high = 0.35 + 1.0 * rand(k + 3).powi(2);
            let m = Mass {
                at,
                along: Vec2::X,
                half: Vec2::splat(0.13 + 0.13 * high),
                foot: FLOOR - 0.05,
                top: FLOOR + high,
            };
            let c = pale * vec3(1.35, 1.32, 1.15);
            let rows = [
                (0., 1.2, c * 0.55),
                (0.3, 0.72, c * 0.8),
                (0.42, 0.78, c),
                (0.7, 0.42, c * 0.9),
                (0.95, 0.14, c * 1.3),
            ];
            self.turned(&m, &rows, 7, 0.03, k);
        }
    }
    /// Beds of an old river: pale and dark bands, one on the other.
    pub(super) fn strata(&mut self, m: &Mass, (dark, pale): (Vec3, Vec3), key: usize) {
        let high = m.top - m.foot;
        let bands = ((high / 0.30) as usize).clamp(2, 11);
        let mut rows = vec![(0., 1.08, dark * 0.5)];
        for j in 0..bands {
            // The same bed runs on through the whole wall.
            let h = (m.foot - FLOOR) / 0.30 + j as f32;
            let k = (h.round().max(0.) as usize) * 7 + 901;
            let c = dark.lerp(pale, [0.05, 1.05, 0.45, 0.85][k / 7 % 4]);
            let size = 0.92 + 0.13 * rand(k + 1) + 0.03 * rand(key + j);
            let (low, up) = (j as f32 / bands as f32, (j + 1) as f32 / bands as f32);
            rows.push((low + 0.02, size, c * 0.86));
            rows.push((up - 0.02, size * 0.985, c * 1.05));
        }
        let last = rows.last().unwrap().2;
        rows.push((1., 0.86, last * 1.5));
        self.turned(m, &rows, 8, 0.018, key);
    }
    /// Dark damp rock with brackets of fungus on it, whose rims shine.
    pub(super) fn bracket(&mut self, m: &Mass, (dark, pale): (Vec3, Vec3), key: usize) {
        let own = dark.lerp(pale, rand(key + 2));
        let rows = [
            (0., 1.12, own * 0.45),
            (0.30, 1.04, own * 0.80),
            (0.62, 1.0, own * 1.0),
            (0.88, 0.84, own * 1.2),
            (1.0, 0.50, own * vec3(1.15, 1.5, 1.15)),
        ];
        self.turned(m, &rows, 8, 0.09, key);
        if m.foot > FLOOR + 0.06 || rand(key + 7) > 0.62 {
            return;
        }
        let high = m.top - m.foot;
        let x = (rand(key + 8) - 0.5) * 1.1;
        for i in 0..2 + key % 3 {
            let k = key + 500 + i * 13;
            let up = (0.26 + 0.27 * i as f32) * high.min(2.4) / high;
            if up > 0.93 {
                break;
            }
            let u = x + 0.35 * (rand(k) - 0.5);
            let at = m.at + m.along * u * m.half.x - m.along.perp() * m.half.y * 0.82;
            let r = (0.62 - 0.10 * i as f32) * (0.75 + 0.5 * rand(k + 1));
            let h = m.foot + high * up;
            let c = rgb(0x7c4fa0).lerp(rgb(0xc08ad0), rand(k + 2));
            let point = |j: usize, s: f32, h: f32| {
                let a = -0.12 + (std::f32::consts::PI + 0.24) * j as f32 / 6.;
                let d = vec2(a.cos() * 1.15, -a.sin()) * r * s;
                pos(at + m.along * d.x + m.along.perp() * d.y, h)
            };
            let back = pos(at + m.along.perp() * 0.25, h + 0.10);
            for j in 0..6 {
                let q = [
                    point(j, 0.8, h + 0.05),
                    point(j + 1, 0.8, h + 0.05),
                    back,
                    back,
                ];
                self.plane(q, [c, c, c * 0.6, c * 0.6], UP, STONE);
                let q = [
                    point(j, 0.8, h + 0.05),
                    point(j + 1, 0.8, h + 0.05),
                    point(j + 1, 1., h),
                    point(j, 1., h),
                ];
                self.plane(q, [c * 1.7; 4], UP, STONE);
                let q = [
                    point(j, 1., h),
                    point(j + 1, 1., h),
                    point(j + 1, 0.93, h - 0.09),
                    point(j, 0.93, h - 0.09),
                ];
                let out = (q[0] + q[1]) / 2. - back;
                self.plane(q, [vec3(0.06, 0.52, 0.42); 4], out.with_y(0.), PLAIN);
            }
        }
    }
    /// Rock below a thick cover of green, with vines that hang from its edge.
    pub(super) fn green(&mut self, m: &Mass, c: &Crag, (dark, pale): (Vec3, Vec3), key: usize) {
        let front = m.foot < FLOOR + 0.06;
        let high = m.top - m.foot;
        let lip = 0.50 + 0.16 * rand(key + 2);
        let leaf = vec3(0.060, 0.105, 0.050).lerp(vec3(0.115, 0.165, 0.068), rand(key + 3));
        // What lies deeper in the rock is darker.
        let leaf = leaf * (pale.y / 0.18).min(1.2);
        if front {
            let rock = Mass {
                half: m.half * 0.97,
                top: m.foot + high * (lip + 0.1),
                ..*m
            };
            let c = Crag {
                form: Form::Slab,
                ..*c
            };
            self.rock_mass(&rock, &c, (dark, pale), key + 3);
        }
        let rows = [
            (lip, 0.88, leaf * 0.3),
            (lip + 0.06, 1.10, leaf * 0.6),
            (lip + 0.22, 1.12, leaf * 0.95),
            (0.90, 0.88, leaf * 1.35),
            (0.98, 0.52, leaf * 1.7),
        ];
        self.turned(m, &rows, 9, 0.10, key);
        if !front {
            return;
        }
        for i in 0..6 {
            let k = key + 800 + i * 11;
            let x = (i as f32 + 0.2 + 0.6 * rand(k)) / 3. - 1.;
            let d = vec2(x * 0.94, -1.10 * (1. - 0.45 * x.powi(4))) * m.half;
            let at = m.at + m.along * d.x + m.along.perp() * d.y;
            let from = m.foot + high * (lip + 0.08);
            let to = from - (0.25 + 0.75 * rand(k + 1)) * (from - FLOOR);
            let side = pos(m.along * (0.045 + 0.05 * rand(k + 2)), 0.);
            let sway = pos(m.along * 0.16 * (rand(k + 3) - 0.5), 0.);
            let (top, foot) = (pos(at, from), pos(at, to.max(FLOOR + 0.05)) + sway);
            let q = [top - side, top + side, foot + side * 0.4, foot - side * 0.4];
            let c = leaf * (0.8 + 0.7 * rand(k + 4));
            self.plane(
                q,
                [c * 0.7, c * 0.7, c * 1.3, c * 1.3],
                pos(-m.along.perp(), 0.2),
                STONE,
            );
        }
    }
    /// Pointed stakes that goblins drove in before the rock, with hides between them.
    pub(super) fn stakes(&mut self, i: usize, eye: Vec2) {
        let b = &ROCK.blocks[i];
        let high = (b.rise(&b.crag, eye) * 1.02).min(2.7);
        let long = b.a.distance(b.b);
        let n = ((long / 0.37).round() as usize).max(1);
        let foot = b.foot();
        for s in 0..n {
            let k = b.key + 1700 + s * 13;
            let r = 0.15 + 0.05 * rand(k);
            let t = (s as f32 + 0.5) / n as f32;
            let base = b.on(t, 0.02 + 0.10 * rand(k + 1), foot);
            let up = high * (0.80 + 0.34 * rand(k + 2));
            let tip = b.on(t, 0.05, FLOOR + up) + pos(circle(rand(k + 3) * TAU) * 0.10, 0.);
            let own = rgb(0x5a3e2c).lerp(rgb(0x94694a), rand(k + 4));
            let ring = |j: usize, p: Vec3| p + pos(circle((j % 5) as f32 * TAU / 5. + 0.3) * r, 0.);
            let neck = base.lerp(tip, 1. - 0.30 / up.max(0.5));
            for j in 0..5 {
                let q = [
                    ring(j, base),
                    ring(j + 1, base),
                    ring(j + 1, neck),
                    ring(j, neck),
                ];
                let out = (q[0] + q[1]) / 2. - base;
                let c = own * [1.0, 0.8, 0.66, 0.78, 1.1][j];
                self.plane(q, [c * 0.55, c * 0.55, c, c], out, STONE);
                // The cut point is pale.
                let c = rgb(0xc39a6c) * [1.0, 0.85, 0.75, 0.9, 1.15][j];
                self.plane([q[3], q[2], tip, tip], [c; 4], out + UP * 0.1, STONE);
            }
        }
        if long < 1.2 {
            return;
        }
        for h in if high > 1.4 {
            vec![0.34, 0.72]
        } else {
            vec![0.55]
        } {
            let h = FLOOR + high * h;
            let c = rgb(0x7a563c);
            let (a, z) = (b.on(0.0, -0.17, h - 0.04), b.on(1.0, -0.17, h + 0.05));
            self.bar(a, z, UP, 0.13, c);
        }
        let k = b.key + 1900;
        if high > 1.4 && rand(k) < 0.42 {
            // A hide stretched to dry, or a round shield with a painted mark.
            let t = 0.3 + 0.4 * rand(k + 1);
            let wide = 0.62 / long;
            let front = pos(-b.into, 0.1);
            if rand(k + 2) < 0.6 {
                let c = [0x9a6b48, 0x7c5a48, 0xb08a62][k % 3];
                let c = rgb(c);
                let h = |s: f32| FLOOR + high * s;
                let q = [
                    b.on(t - wide * 0.8, -0.25, h(0.22)),
                    b.on(t + wide * 0.7, -0.25, h(0.26)),
                    b.on(t + wide, -0.25, h(0.80)),
                    b.on(t - wide * 0.9, -0.25, h(0.76)),
                ];
                self.plane(q, [c * 0.7, c * 0.7, c * 1.15, c * 1.15], front, STONE);
                let m = (q[0] + q[1] + q[2] + q[3]) / 4.;
                let inner = q.map(|p| m + (p - m) * 0.45 - pos(b.into, 0.) * 0.01);
                self.plane(inner, [c * 1.4; 4], front, STONE);
            } else {
                let m = b.on(t, -0.27, FLOOR + high * 0.55);
                let along = pos((b.b - b.a).normalize_or_zero(), 0.);
                for (r, off, c) in [
                    (0.46, 0., rgb(0x5c4032)),
                    (0.38, 0.012, rgb(0xa23c30)),
                    (0.15, 0.024, rgb(0xd6c69c)),
                ] {
                    let on = |j: usize| {
                        let d = circle((j % 8) as f32 * TAU / 8.) * r;
                        m + along * d.x + UP * d.y - pos(b.into, 0.) * off
                    };
                    for j in 0..4 {
                        let q = [
                            on(2 * j),
                            on(2 * j + 1),
                            on(2 * j + 2),
                            m - pos(b.into, 0.) * off,
                        ];
                        self.plane(q, [c; 4], front, STONE);
                    }
                }
            }
        }
    }
    /// A wall of the desert kings: great smooth blocks, painted signs, and a cornice that swings out.
    pub(super) fn royal(&mut self, i: usize, eye: Vec2, (dark, pale): (Vec3, Vec3)) {
        let b = &ROCK.blocks[i];
        let high = b.courses(eye);
        let (foot, top) = (b.foot(), FLOOR + high);
        let front = pos(-b.into, 0.1);
        let long = b.a.distance(b.b);
        let all = [0., 1.];
        self.plane(
            b.strip(all, [0.05; 2], [foot, top]),
            [dark * 0.3; 4],
            front,
            STONE,
        );
        // The wall leans back a little.
        let lean = |h: f32| -0.12 + 0.12 * (h - FLOOR) / high;
        let painted = high > 1.5;
        let count = (high / COURSE).round() as usize;
        let n = ((long / 1.55).round() as usize).max(1);
        for j in 0..count {
            let (low, up) = (FLOOR + COURSE * j as f32, FLOOR + COURSE * (j + 1) as f32);
            let shift = if j % 2 == 0 { 0. } else { 0.5 };
            for s in 0..=n {
                let k = b.key + j * 41 + s * 17 + 2300;
                let t = [s as f32 - shift, s as f32 + 1. - shift].map(|t| t / n as f32);
                let gap = 0.010 / long.max(0.2);
                let t = [t[0].max(0.) + gap, t[1].min(1.) - gap];
                if t[1] - t[0] < 0.02 {
                    continue;
                }
                let c = dark.lerp(pale, 0.35 + 0.6 * rand(k));
                let q = b.strip(t, [lean(low), lean(up)], [low + 0.012, up - 0.012]);
                self.plane(q, [c * 0.78, c * 0.78, c, c], front, STONE);
            }
        }
        if painted {
            // A band with signs of the dead kings below the cornice.
            let (low, up) = (top - 0.62, top - 0.06);
            let off = lean(low) - 0.012;
            let plaster = pale * vec3(1.12, 1.08, 1.0);
            self.plane(
                b.strip(all, [off; 2], [low, up]),
                [plaster; 4],
                front,
                STONE,
            );
            let lines = [(low, 0x2c5f92), (up - 0.07, 0xb0483a)];
            for (h, c) in lines {
                let q = b.strip(all, [off - 0.01; 2], [h, h + 0.07]);
                self.plane(q, [rgb(c); 4], front, STONE);
            }
            let signs = ((long / 0.46) as usize).max(1);
            for s in 0..signs {
                let k = b.key + 2500 + s * 7;
                let t = (s as f32 + 0.5) / signs as f32;
                let c = rgb([0x2c5f92, 0xb0483a, 0x3c6f5a, 0x5a4030][(rand(k) * 4.) as usize % 4]);
                let mid = low + 0.29;
                let (w, h) =
                    [(0.13, 0.10), (0.05, 0.15), (0.11, 0.13)][(rand(k + 1) * 3.) as usize % 3];
                let w = w / long.max(0.4);
                let q = if rand(k + 2) < 0.4 {
                    [(-w, 0.), (0., -h), (w, 0.), (0., h)]
                } else {
                    [(-w, -h), (w, -h), (w, h), (-w, h)]
                };
                let q = q.map(|(x, y)| b.on(t + x, off - 0.012, mid + y));
                self.plane(q, [c; 4], front, STONE);
            }
        } else {
            let q = b.strip(all, [lean(top) - 0.02; 2], [top - 0.20, top - 0.10]);
            self.plane(q, [rgb(0x2c5f92) * 0.9; 4], front, STONE);
        }
        let crown = pale * 0.86;
        for (far, h, c) in [
            ([0., -0.09], [top, top + 0.10], crown * 0.62),
            ([-0.09, -0.26], [top + 0.10, top + 0.22], crown * 0.85),
            ([-0.26, -0.26], [top + 0.22, top + 0.31], crown * 1.05),
            ([-0.26, -0.17], [top + 0.31, top + 0.33], crown * 1.6),
        ] {
            let way = if far[0] > far[1] { front } else { front + UP };
            self.plane(b.strip(all, far, h), [c; 4], way, STONE);
        }
        let roof = b.strip(all, [-0.17, 1.4], [top + 0.33; 2]);
        self.plane(roof, [crown, crown, crown * 0.8, crown * 0.8], UP, STONE);
        let back = b.strip(all, [1.4; 2], [top - 0.5, top + 0.33]);
        self.plane(back, [dark * 0.5; 4], -front, STONE);
        // Where one part stands higher than the next its end shows.
        for j in 0..2 {
            let beside = ROCK.blocks[b.next[j]].courses(eye);
            if beside < high - 0.05 {
                let t = j as f32;
                let h = FLOOR + beside;
                let q = [
                    b.on(t, -0.1, h),
                    b.on(t, 1.4, h),
                    b.on(t, 1.4, top + 0.33),
                    b.on(t, -0.2, top + 0.33),
                ];
                let way = [b.a - b.b, b.b - b.a][j].normalize_or_zero();
                self.plane(q, [pale * 0.7; 4], pos(way, 0.), STONE);
            }
        }
    }
}
