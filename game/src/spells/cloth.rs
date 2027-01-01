//! The cloth of Heal: thin sheets of light that fold, roll over, tear and dissolve while they are carried from
//! a hand to a patient. Every picture works out the whole surface anew from the age of its parts.
use crate::{
    draw::*,
    plume::{Plume, Show},
    spells::beam::smooth,
};
use glam::{Vec2, Vec3, vec3};
use std::f32::consts::TAU;

/// Seconds of one calm beat.
const BEAT: f32 = 1.15;
/// Strips side by side in one sheet.
const COLS: usize = 14;
/// Seconds that it winds round a patient before it is gone.
const WOUND: f32 = 0.30;
/// Width of a tuft of loose grains, as a share of a sheet. Shared with `plume.wgsl`.
const TUFT: f32 = 0.19;
/// How far before the hand it gathers, in shares of its way.
const GATHER: f32 = 0.30;
/// Casts that `Plume::show` can tell apart while a picture is painted.
const CASTS: f32 = 4096.;
/// Width of a cell in which cloth of several casts is counted.
const CELL: f32 = 0.35;
/// What `Plume::show` has beyond the whole number where others cover all of it. Shared with `plume.wgsl`.
const SHARED: f32 = 0.4;

/// Even noise from -1 to 1.
pub(super) fn wander(x: f32, y: f32, z: f32) -> f32 {
    let cell = |x: f32, y: f32, z: f32| {
        let k = (x as i32 as u32).wrapping_mul(0x9E37_79B1)
            ^ (y as i32 as u32).wrapping_mul(0x85EB_CA77)
            ^ (z as i32 as u32).wrapping_mul(0xC2B2_AE3D);
        let k = (k ^ (k >> 15)).wrapping_mul(0x2C1B_3C6D);
        let k = (k ^ (k >> 12)).wrapping_mul(0x297A_2D39);
        (k ^ (k >> 15)) as f32 / 2147483648. - 1.
    };
    let (i, j, k) = (x.floor(), y.floor(), z.floor());
    let ease = |t: f32| t * t * t * (t * (t * 6. - 15.) + 10.);
    let (u, v, w) = (ease(x - i), ease(y - j), ease(z - k));
    let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let line = |j, k| mix(cell(i, j, k), cell(i + 1., j, k), u);
    let face = |k| mix(line(j, k), line(j + 1., k), v);
    mix(face(k), face(k + 1.), w)
}
/// How strong the surge is in what left the hand at this second. One in a beat, never two alike.
pub(super) fn surge(tau: f32, seed: usize) -> f32 {
    let one = |k: f32| {
        let key = k.rem_euclid(4096.) as usize * 17 + seed * 131;
        let peak = (k + 0.5 + 0.22 * (rand(key) - 0.5)) * BEAT;
        let off = tau - peak;
        // It comes up quickly and dies away slowly.
        let wide = if off < 0. { 0.10 } else { 0.21 };
        (0.72 + 0.4 * rand(key + 5)) * (-(off / wide).powi(2)).exp()
    };
    let k = (tau / BEAT).floor();
    one(k - 1.) + one(k) + one(k + 1.)
}

/// Where hand and patient were some ticks ago, newest first.
pub(super) struct Trail(pub Vec<(f32, Vec3, Vec3)>);
impl Trail {
    fn at(&self, ago: f32) -> (Vec3, Vec3) {
        let i = self.0.partition_point(|p| p.0 < ago);
        if i == 0 {
            return (self.0[0].1, self.0[0].2);
        }
        let Some(b) = self.0.get(i) else {
            let last = self.0[self.0.len() - 1];
            return (last.1, last.2);
        };
        let a = self.0[i - 1];
        let t = (ago - a.0) / (b.0 - a.0).max(0.001);
        (a.1.lerp(b.1, t), a.2.lerp(b.2, t))
    }
}

/// One stream of Heal, as it is now.
pub(super) struct Stream {
    pub trail: Trail,
    /// The chest it goes into. Without one it thins out.
    pub chest: Option<Vec3>,
    /// Seconds since it began, exact below 0.9.
    pub age: f32,
    /// 0 while it is held, up to 1 as its tail runs into the patient.
    pub gone: f32,
    /// How far it has fallen apart, 0 to 1.
    pub torn: f32,
    pub power: f32,
    pub bold: f32,
    /// Runes beyond the first. Each adds a sheet, deeper folds and a longer way round the patient.
    pub extra: usize,
    /// Toward the eye.
    pub eye: Vec3,
    pub now: f32,
    pub seed: usize,
}
/// A row across a sheet.
pub(super) struct Row {
    pub points: Vec<Vec3>,
    pub tau: f32,
    pub power: f32,
    pub gold: f32,
}

impl Stream {
    fn run(&self) -> f32 {
        let (a, b) = self.trail.at(0.);
        a.distance(b)
    }
    /// Seconds from the hand to the patient.
    fn way(&self) -> f32 {
        (self.run() / 4.6).clamp(0.40, 0.62)
    }
    /// Where the way ends, if the patient stands at 1.
    fn end(&self) -> f32 {
        if self.chest.is_some() {
            1. + (WOUND + 0.07 * self.extra as f32) / self.way()
        } else {
            1.
        }
    }
    /// How far its front and its tail have come, and how much faster than usual it runs.
    fn span(&self) -> (f32, f32, f32) {
        let (way, end) = (self.way(), self.end());
        let over = end + 0.45;
        let x = (self.age / 0.52).min(1.);
        let head = over * x.powf(1.6);
        let fast = if self.age > 0.02 {
            (head * way / self.age).clamp(1., 4.)
        } else {
            1.
        };
        if self.gone <= 0. {
            return (-GATHER, head, fast);
        }
        let from = self.loose(fast).1 - GATHER * (1. - smooth(4. * self.gone));
        (from, over, fast)
    }
    /// Seconds since it was let go, and how far all of it has run on since then.
    fn loose(&self, fast: f32) -> (f32, f32) {
        let ago = self.gone / 3.;
        let even = ago * fast / self.way();
        let rest = (self.end() + 0.45 - even).max(0.);
        (ago, even + rest * smooth(1.05 * self.gone))
    }
    /// When what is at `y` now left the hand.
    fn left(&self, y: f32, fast: f32) -> f32 {
        let (ago, on) = self.loose(fast);
        self.now - ago - (y - on) * self.way() / fast
    }
    /// The middle of the whole stream.
    fn middle(&self, y: f32, fast: f32) -> Vec3 {
        let y = y.clamp(0., 1.);
        // It gathers, leaps and lands softly.
        let u = 0.5 * y + 0.5 * y * y * (3. - 2. * y);
        let (a0, b0) = self.trail.at(0.);
        let ago = 60. * y * self.way() / fast;
        let (a, _) = self.trail.at(ago);
        let (_, b) = self.trail.at(20. * (1. - u));
        let still = a0.lerp(b0, u);
        let swing = 1.5 * ((a - a0) * (1. - u) + (b - b0) * u);
        let swing = swing.clamp_length_max(0.12 + 0.30 * self.run());
        let high = 0.07 + 0.03 * self.extra as f32;
        let high = high * self.run().min(4.) * (3.1416 * u).sin();
        still + swing + UP * high
    }
    /// The strongest one has a second veil. It leaves the hand with the first, runs beside it and comes back to
    /// it at the patient, with bare ground between them.
    fn beside(&self, i: usize, y: f32) -> Vec3 {
        if i < 4 {
            return Vec3::ZERO;
        }
        let (a, b) = self.trail.at(0.);
        let way = flat(b - a);
        let side = way.normalize_or(Vec2::X).perp();
        // The first one rises in the picture. On its far side this one needs more room.
        let behind = smooth(0.5 - 1.5 * pos(side, 0.).dot(self.eye));
        let far = (0.34 * way.length()).min(1.35) * (1. + 0.45 * behind);
        let far = far * if self.chest.is_some() { 1. } else { 0.30 };
        let u = y.clamp(0., 1.);
        pos(side, -0.10) * (far * (3.1416 * u.powf(0.85)).sin().max(0.))
    }
    /// The middle of one of its sheets.
    fn sheet(&self, i: usize, y: f32, fast: f32) -> Vec3 {
        let p = self.middle(y, fast) + self.beside(i, y);
        let Some(chest) = self.chest else {
            return p;
        };
        if i == 2 || i == 6 {
            return p.lerp(chest, smooth((y - 0.6) / 0.4));
        }
        let hand = if i == 0 || i == 4 { 1. } else { -1. };
        let more = self.extra as f32;
        let (a, b) = self.trail.at(0.);
        let from = flat(a - b).normalize_or(Vec2::X).to_angle();
        let q = ((y - 1.) / (self.end() - 1.)).clamp(0., 1.);
        let turn = from + hand * (0.95 + (2.7 + 0.3 * more) * q);
        let wide = 0.40 + 0.05 * more - (0.30 + 0.05 * more) * smooth(1.2 * q - 0.2);
        // What more power adds goes in below the others.
        let high = if i > 2 { -0.22 } else { 0.16 };
        let round = chest + pos(circle(turn) * wide, high * (1. - q) - 0.02);
        p.lerp(round, smooth((y - 0.55) / 0.45))
    }
    fn rows(&self, i: usize, eye: Vec3, right: Vec3) -> Vec<Row> {
        let (from, to, fast) = self.span();
        let end = self.end();
        let (from, last) = (from.max(-GATHER), end.min(to));
        if last - from < 0.02 {
            return vec![];
        }
        let n = (((last - from) * self.run().max(1.) / 0.085) as usize).clamp(10, 54);
        let key = (self.seed * 7 + i) as f32 * 19.7;
        let short = smooth(self.run() / 1.7);
        let free = self.extra > 0 && self.chest.is_none();
        // Round a body it hangs from its upper side, whichever way the stream runs.
        let (a, b) = self.trail.at(0.);
        let hang = UP * (4. * eye.cross((b - a).normalize_or(right)).y).clamp(-1., 1.);
        let row = |j: usize| {
            let y = from + (last - from) * j as f32 / n as f32;
            let tau = self.left(y, fast);
            let beat = surge(tau, self.seed);
            let q = ((y - 1.) / (end - 1.).max(0.01)).clamp(0., 1.);
            let near = smooth(y / 0.42);
            let mut c = self.sheet(i, y, fast);
            let h = 0.03;
            let dir = self.sheet(i, y + h, fast) - self.sheet(i, y - h, fast);
            let dir = dir.normalize_or(right);
            // `up` lies in the picture, `out` points at the eye. Round a body it hangs like a shawl.
            let up = eye.cross(dir).normalize_or(right);
            let up = up.lerp(hang, 0.8 * smooth((y - 0.85) / 0.25));
            let up = up.reject_from(dir).normalize_or(right);
            let out = dir.cross(up);
            let open = near * (1. - 0.55 * smooth((y - 0.72) / 0.28));
            // The sheets change places round the middle, each at its own speed.
            let place = [0., 1., 2., 0.5, 0.2, 1.3, 2.2][i];
            let turn = TAU * place / 3. + 2.6 * y - self.now * (1.1 + 0.35 * place)
                + 2.0 * wander(1.5 * tau, key, 1.5);
            let far =
                (0.17 + 0.07 * beat) * open * self.bold * [1., 1., 1., 1.35, 0.8, 0.8, 0.8][i];
            c += (up * turn.cos() + out * turn.sin()) * far;
            c += up * (0.27 * open * self.bold * wander(3.4 * tau, 1.8 * y, key + 40.));
            if y < 0. {
                // What gathers comes in from the side, in a curl.
                let u = -y / GATHER;
                let a = TAU * (place / 3. + 0.55 * u) + self.now * 2.2;
                c += (up * a.cos() + dir * (0.7 * a.sin() - 0.4)) * (0.34 * u * self.bold);
            }
            let wide = (0.16 + 0.94 * near) * (1. - 0.45 * smooth((y - 0.65) / 0.35));
            let wide = wide * (1. - 0.62 * q) * (1.02 + 0.44 * beat) * (0.55 + 0.45 * short);
            let wide = wide
                * [1., 0.88, 0.72, 0.84, 0.86, 0.76, 0.62][i]
                * (1. + 0.20 * wander(2.8 * tau, key, 9.5));
            let wide = wide * self.bold;
            // Without a patient a strong one runs together where it ends.
            let wide = if free {
                wide * (1. - 0.60 * smooth((y - 0.45) / 0.5))
            } else {
                wide
            };
            let calm = 1. - 0.75 * smooth((y - 0.8) / 0.35);

            let deep = 2.1 + if free { -0.4 } else { 0.30 * self.extra as f32 };
            let fold = (0.5 + deep * smooth(y / 0.5) + 0.5 * beat) * calm;
            let roll =
                1.15 * wander(2.3 * tau, 1.2 * y, key + 3.) * calm + 0.5 * (place - 1.) * calm;
            let step = wide / COLS as f32;
            let mut points = Vec::with_capacity(COLS + 1);
            let (mut at, mut sum) = (Vec3::ZERO, Vec3::ZERO);
            let bends: [f32; COLS + 1] = std::array::from_fn(|k| {
                let b = k as f32 / COLS as f32;
                wander(2.1 * b + key, 3.9 * tau, 2.6 * y + 0.5 * self.now)
                    + 0.40 * wander(4.2 * b + key, 7.1 * tau, 3.8 * y + 7.)
            });
            // As a whole it shows its broad side.
            let even = 0.65 * bends.iter().sum::<f32>() / bends.len() as f32;
            for (k, bend) in bends.iter().enumerate() {
                let b = k as f32 / COLS as f32;
                let a = roll + fold * (bend - even);
                if k > 0 {
                    at += (up * a.cos() + out * a.sin()) * step;
                }
                sum += at;
                // Parts of it run ahead of others, so it also folds along its way.
                let ahead = 0.34 * open * wander(1.8 * b + key, 4.6 * tau, 2.8 * y + 21.);
                points.push(at + dir * ahead);
            }
            let shift = c - sum / (COLS + 1) as f32;
            for p in &mut points {
                *p += shift;
                p.y = p.y.max(0.05);
            }
            let grown = if y < 0. {
                0.75 * smooth(1. + y / GATHER)
            } else {
                0.75 + 0.25 * near
            };
            let ends = if self.chest.is_some() {
                [1.04, 1.04, 1.10, 0.95, 0.95, 0.95, 1.10][i]
                    - [0.9, 0.9, 0.9, 1.5, 1.6, 1.6, 0.9][i] * q
            } else {
                1.05 * smooth((1. - y) / 0.5)
            };
            let ends = if i == 2 || i == 6 {
                ends * smooth((1.03 - y) / 0.16)
            } else {
                ends
            };
            let head = smooth((to - y) / 0.42);
            let tail = if self.gone > 0. {
                smooth((y - from) / 0.35)
            } else {
                1.
            };
            let whole = 1. - 0.16 * smooth((y - 0.3) / 0.7) + 0.2 * beat;
            Row {
                points,
                tau,
                power: (grown
                    * ends.clamp(0., 1.)
                    * head
                    * tail
                    * whole
                    * (1. - self.torn)
                    * self.power)
                    .clamp(0., 1.),
                gold: beat.min(1.),
            }
        };
        (0..=n).map(row).collect()
    }
}

impl Frame {
    /// `loose` cloth is only the grains that have left a sheet. `gold` cloth raises the dead, `calm`
    /// cloth lies over the ground.
    /// Only the light of `strong` cloth gives way to that of others.
    pub(super) fn sew(
        &mut self,
        rows: &[Row],
        key: usize,
        [loose, gold, calm]: [bool; 3],
        strong: bool,
    ) {
        let (right, up, eye) = (self.cam.right, self.cam.up, self.cam.eye);
        let (n, m) = (rows.len(), rows.first().map_or(0, |r| r.points.len()));
        if n < 2 || m < 2 {
            return;
        }
        // One strip more on each side, for the grains that come loose there.
        let m = m + 2;
        let at = |i: usize, k: usize| {
            let p = &rows[i].points;
            match k {
                0 => p[0] + (p[0] - p[1]).clamp_length_max(0.06),
                k if k == m - 1 => p[m - 3] + (p[m - 3] - p[m - 4]).clamp_length_max(0.06),
                k => p[k - 1],
            }
        };
        // Which way the surface looks, as one number.
        let face = |i: usize, k: usize| {
            let x = at((i + 1).min(n - 1), k) - at(i.saturating_sub(1), k);
            let y = at(i, (k + 1).min(m - 1)) - at(i, k.saturating_sub(1));
            let n = x.cross(y).normalize_or(eye);
            let step = |x: f32| ((0.5 + 0.5 * x) * 1023.).round().clamp(0., 1023.);
            (step(n.dot(right)) * 1024. + step(n.dot(up))) * 2.
                + f32::from(u8::from(n.dot(eye) > 0.))
        };
        let faces: Vec<f32> = (0..n * m).map(|j| face(j / m, j % m)).collect();
        let warm = |r: &Row| (r.gold * 63.).round();
        let whose = if strong {
            (self.by + 1) as f32 / CASTS
        } else {
            0.
        };
        // Weaker calm cloth than this leaves no trace in the picture.
        let least = if strong && calm { 0.045 } else { 0.005 };
        for i in 0..n - 1 {
            let (a, b) = (&rows[i], &rows[i + 1]);
            if a.power.max(b.power) <= least {
                continue;
            }
            for k in 0..m - 1 {
                let c = [at(i, k), at(i, k + 1), at(i + 1, k), at(i + 1, k + 1)];
                let f = |i: usize, k: usize| faces[i * m + k];
                let mut p = Plume::new(
                    Show::Cloth,
                    0,
                    0.25 * (c[0] + c[1] + c[2] + c[3]),
                    0.25 * (c[2] + c[3] - c[0] - c[1]),
                    0.25 * (c[1] + c[3] - c[0] - c[2]),
                    0.,
                );
                p.hollow = 0.25 * (c[0] + c[3] - c[1] - c[2]);
                p.show += whose;
                p.tint = vec3(f(i, k), f(i, k + 1), f(i + 1, k));
                p.worn = f(i + 1, k + 1);
                p.deep = if loose { TUFT } else { 1. } / (m - 3) as f32;
                p.age = (k as f32 - 1.) * p.deep;
                (p.heat, p.lit) = (a.tau, b.tau);
                (p.cover, p.open) = (a.power.max(0.005), b.power);
                p.seed = warm(a) + 64. * warm(b) + 4096. * (key % 64) as f32;
                p.seed += if loose { 262144. } else { 0. };
                p.seed += if gold { 524288. } else { 0. };
                p.seed += if calm { 1048576. } else { 0. };
                self.gas(p);
            }
        }
    }

    /// Where strong cloth of several casts lies over each other, each gives way to the others, or their light
    /// adds up until no fold is left. It works by place. What lies alone keeps all of its light, and so does
    /// the cloth of a single rune.
    pub(crate) fn share_silk(&mut self) {
        let plain = f32::from(Show::Cloth as u8);
        let whose = |p: &Plume| ((p.show - plain) * CASTS) as usize;
        let mut casts: Vec<usize> = vec![];
        let (mut low, mut high) = (Vec2::MAX, Vec2::MIN);
        let (right, up, eye) = (self.cam.right, self.cam.up, self.cam.eye);
        let place = |p: &Plume| Vec2::new(p.at.dot(right), p.at.dot(up)) / CELL;
        for p in self.plumes.iter().filter(|p| p.woven()) {
            (low, high) = (low.min(place(p)), high.max(place(p)));
            if !casts.contains(&whose(p)) {
                casts.push(whose(p));
            }
        }
        if casts.iter().all(|c| *c == 0) {
            return;
        }
        let low = low.floor() - 1.;
        let size = (high - low).as_uvec2() + 3;
        let (wide, all) = (size.x as usize, (size.x * size.y) as usize);
        // The four cells round a place, and how near each is.
        let near = |p: &Plume| {
            let q = place(p) - low;
            let (cell, f) = (q.floor(), q.fract());
            let first = cell.y as usize * wide + cell.x as usize;
            [
                (first, (1. - f.x) * (1. - f.y)),
                (first + 1, f.x * (1. - f.y)),
                (first + wide, (1. - f.x) * f.y),
                (first + wide + 1, f.x * f.y),
            ]
        };
        let mut layers = vec![vec![0f32; all]; if casts.len() > 1 { casts.len() } else { 0 }];
        if casts.len() > 1 {
            for p in self.plumes.iter().filter(|p| p.woven()) {
                let c = casts.iter().position(|c| *c == whose(p)).unwrap();
                let covers = 4. * p.x.cross(p.y).dot(eye).abs() / (CELL * CELL);
                for (i, share) in near(p) {
                    layers[c][i] += 0.5 * (p.cover + p.open) * covers * share;
                }
            }
        }
        for p in self.plumes.iter_mut().filter(|p| p.woven()) {
            let own = whose(p);
            p.show = plain;
            if own == 0 || casts.len() < 2 {
                continue;
            }
            let others = casts.iter().zip(&layers).filter(|(c, _)| **c != own);
            let over: f32 = others
                .map(|(_, l)| near(p).iter().map(|&(i, share)| l[i] * share).sum::<f32>())
                .sum();
            p.show += SHARED * (1. - (-0.60 * (over - 0.25).max(0.)).exp());
        }
    }

    /// The whole stream: its sheets, what comes loose from them, and the light it throws.
    pub(super) fn cloth(&mut self, s: &Stream) {
        if s.power <= 0.01 || s.run() < 0.08 {
            return;
        }
        let (eye, right) = (self.cam.eye, self.cam.right);
        for i in 0..[3, 4, 7][s.extra.min(2)] {
            let rows = s.rows(i, eye, right);
            self.sew(&rows, s.seed * 3 + i + 7 * (i / 3), [false; 3], s.extra > 0);
            self.tufts(s, i, &rows);
        }
        self.shreds(s);
        self.cloth_light(s);
    }

    /// Grains that leave the rims of a sheet, stay behind it and go out within half a second.
    fn tufts(&mut self, s: &Stream, i: usize, sheet: &[Row]) {
        let (Some(first), Some(last)) = (sheet.first(), sheet.last()) else {
            return;
        };
        let (eye, right) = (self.cam.eye, self.cam.right);
        for j in 0..(7. * s.bold) as usize {
            let k = s.seed * 977 + i * 389 + j * 53 + 11;
            let life = 0.42 + 0.14 * rand(k);
            let clock = s.now / life + rand(k + 1);
            let k = k + (clock.floor().rem_euclid(512.)) as usize * 7919;
            let u = clock.fract();
            if s.age < 0.88 && u * life > s.age - 0.10 || u * life < s.gone / 3. {
                continue;
            }
            // Where it was born, and how far the sheet has run on since then.
            let tau = first.tau + (last.tau - first.tau) * (0.22 + 0.76 * rand(k + 2));
            let n = sheet
                .partition_point(|r| r.tau > tau)
                .clamp(1, sheet.len() - 2);
            let (row, next) = (&sheet[n], &sheet[n + 1]);
            let m = row.points.len();
            let (rim, inner) = if rand(k + 3) < 0.5 {
                (0, 2)
            } else {
                (m - 1, m - 3)
            };
            let away = (row.points[rim] - row.points[inner]).normalize_or(UP);
            let dir = (next.points[rim] - row.points[rim]).normalize_or(right);
            // None at a kink of the rim, it would stand off the sheet.
            let flow = (next.points[m / 2] - row.points[m / 2]).normalize_or(right);
            let calm = smooth((dir.dot(flow) - 0.70) / 0.22);
            let dir = (dir + flow).normalize_or(right);
            let slow = 1. - (-3. * u).exp();
            let c = row.points[rim] + away * (0.09 * slow - 0.05) - dir * (0.18 * slow)
                + UP * (0.05 * u * u);
            let across = eye.cross(dir).normalize_or(right);
            let wide = 1.05 * TUFT * (0.62 + 0.35 * slow);
            let long = wide * (2.6 + 1.6 * rand(k + 4));
            let power =
                0.46 * calm * row.power * smooth(6. * u) * (1. - u) * (0.6 + 0.6 * row.gold);
            const N: usize = 4;
            let rows: Vec<Row> = (0..=N)
                .map(|a| {
                    let v = a as f32 / N as f32;
                    Row {
                        points: (0..=2)
                            .map(|b| {
                                c + dir * (long * (v - 0.5))
                                    + across * (wide * (0.5 * b as f32 - 0.5))
                            })
                            .collect(),
                        tau: k as f32 % 61. + long * v / 4.8,
                        power: power * (3.1416 * v).sin().max(0.),
                        gold: row.gold,
                    }
                })
                .collect();
            self.sew(&rows, k % 64, [true, false, false], s.extra > 0);
        }
    }

    /// Small pieces that come loose, drift, rise and go out. Most of them at the patient.
    fn shreds(&mut self, s: &Stream) {
        let (_, _, fast) = s.span();
        let (eye, right) = (self.cam.eye, self.cam.right);
        for i in 0..(8. * s.bold) as usize {
            let k = s.seed * 977 + i * 61;
            let life = 0.80 + 0.45 * rand(k);
            let clock = s.now / life + rand(k + 1);
            let k = k + (clock.floor().rem_euclid(512.)) as usize * 7919;
            let t = clock.fract() * life;
            // None is older than the stream, and none is born once it is let go.
            if s.age < 0.88 && t > s.age - 0.25 || t < s.gone / 3. {
                continue;
            }
            let u = t / life;
            let y = if i % 3 == 0 {
                0.30 + 0.5 * rand(k + 2)
            } else {
                0.86 + 0.25 * rand(k + 2)
            };
            let c = s.sheet(i % 2, y, fast);
            let dir = (s.sheet(i % 2, y + 0.04, fast) - c).normalize_or(right);
            let up = eye.cross(dir).normalize_or(right);
            let side = if rand(k + 3) < 0.35 { -1. } else { 1. };
            let slow = 1. - (-2.6 * t).exp();
            let c = c
                + up * ((4. * up.y).clamp(-1., 1.) * side * (0.18 + 0.12 * rand(k + 4)) * s.bold)
                + dir * (0.40 * slow * rand(k + 5))
                + UP * (0.20 * t + 0.62 * t * t)
                + right * (0.13 * slow * (4. * t + TAU * rand(k + 6)).sin());
            let turn = TAU * rand(k + 7) + (rand(k + 8) - 0.5) * 5. * t;
            let along = dir * turn.cos() + up * turn.sin();
            let across = up * turn.cos() - dir * turn.sin();
            let long = (0.34 + 0.22 * rand(k + 9)) * s.bold.sqrt() * (1. + 0.6 * slow);
            let wide = long * (0.50 + 0.30 * rand(k + 10));
            let power = 0.55 * s.power * smooth(5. * u) * (1. - u).powf(0.8) * (1. - s.torn);
            let power = power * (1. - smooth(1.6 * s.gone));
            let gold = 0.35 * rand(k + 11);
            const N: usize = 5;
            let rows: Vec<Row> = (0..=N)
                .map(|a| {
                    let v = a as f32 / N as f32;
                    let mut at = Vec3::ZERO;
                    let w = 0.75 + 0.45 * wander(2.3 * v, k as f32 % 83., 0.5);
                    let points: Vec<Vec3> = (0..=N)
                        .map(|b| {
                            let b = b as f32 / N as f32;
                            let bend = 1.5 * wander(1.7 * b + k as f32 % 97., 1.6 * v, 2.6 * t)
                                + 2.4 * (rand(k + 12) - 0.5) * t;
                            if b > 0. {
                                at += (across * bend.cos() + eye * bend.sin())
                                    * (wide * w / N as f32);
                            }
                            let lift = eye * (0.06 * wander(2. * v, 3. * t, k as f32 % 89.));
                            c + along * (long * (v - 0.5)) + at - across * (0.4 * wide * w) + lift
                        })
                        .collect();
                    let ends = (3.1416 * (0.08 + 0.84 * v)).sin();
                    Row {
                        points,
                        tau: k as f32 % 61. + long * v / 4.8,
                        power: power * ends,
                        gold,
                    }
                })
                .collect();
            self.sew(&rows, k % 64, [true, false, false], s.extra > 0);
        }
    }

    /// Green light under all of it, and a warmer one that runs along with each surge.
    fn cloth_light(&mut self, s: &Stream) {
        use super::healing::{HONEY, LIGHT};
        let (from, to, fast) = s.span();
        let (from, to) = (from.clamp(0., 1.), to.clamp(0., 1.));
        let left = s.power * (1. - s.torn);
        if to - from > 0.03 {
            let (a, b) = (flat(s.middle(from, fast)), flat(s.middle(to, fast)));
            let c = LIGHT * (0.36 * left * self.dim(b).sqrt() * smooth((to - from) * 4.));
            self.glow(a, b, c, 1.10 * s.bold);
        }
        let way = s.way() / fast;
        let first = ((s.now - 1.3 * way) / BEAT).floor();
        for k in 0..3 {
            let mid = (first + k as f32 + 0.5) * BEAT;
            let (ago, on) = s.loose(fast);
            let y = on + (s.now - ago - mid) / way;
            let seen = smooth((y + 0.15) / 0.3) * smooth((1.45 - y) / 0.45);
            if seen <= 0.01 || y < from - 0.2 || y > to + 0.6 {
                continue;
            }
            let (a, b) = (s.middle(y - 0.16, fast), s.middle(y + 0.16, fast));
            let c = LIGHT.lerp(HONEY, 0.45) * (0.85 * seen * left * surge(mid, s.seed));
            let c = c * self.dim(flat(a)).sqrt();
            self.glow(flat(a), flat(b), c, 1.25 * s.bold);
        }
        // What has gathered in the palm.
        if s.gone < 1. {
            let beat = surge(s.now + 0.05, s.seed);
            let hold = smooth(s.age / 0.15) * smooth(1. - 3.5 * s.gone) * left;
            let hand = s.trail.at(0.).0;
            self.blush(
                hand,
                0.20 * s.bold,
                vec3(0.42, 0.76, 0.24),
                (0.22 + 0.40 * beat) * hold,
            );
        }
    }
}

impl Stream {
    /// How strong the surge is that reaches the patient now.
    pub(super) fn lands(&self) -> f32 {
        let (_, _, fast) = self.span();
        surge(self.left(1.05, fast), self.seed)
    }
}
