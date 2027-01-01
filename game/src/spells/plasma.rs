//! Raw arcane energy: plasma under pressure. It is driven, strains outward and is pulled back, and it
//! thins to violet vapor instead of smoke. Gas from `art/effects/gas.rs`, shaded in `plume.wgsl`.
use crate::{
    draw::*,
    plume::{Plume, Show},
    spells::{
        beam::{PINK, smooth},
        stream::Path,
        weft::round,
    },
};
use glam::{Vec2, Vec3, vec3};
use std::f32::consts::{PI, TAU};

/// What is left of it once it has cooled.
const VAPOR: Vec3 = vec3(0.105, 0.052, 0.20);
/// Half the height of the jet's card at size 1. The visible body fills about half of it.
const JET: f32 = 0.53;
/// Light of its hottest places.
pub(super) const HOT: Vec3 = vec3(1., 0.34, 0.86);
/// Share of its card that the held ball fills.
const BALL: f32 = 0.60;

/// The body of a beam along its path.
pub(crate) struct Jet<'a> {
    pub path: &'a Path,
    pub size: f32,
    /// How much of it is there, and how far it has come apart since it left the hand.
    pub whole: f32,
    pub loose: f32,
    /// Whether it leaves a hand, and whether it ends at something.
    pub root: bool,
    pub stopped: bool,
    /// Strength of the dense, fast inside.
    pub core: f32,
    pub seed: usize,
}

impl Frame {
    /// A mass that faces the camera, turned its own way.
    pub(super) fn mass(&self, show: Show, key: usize, at: Vec3, half: f32, age: f32) -> Plume {
        let turn = circle(TAU * rand(key + 77)) * half;
        let (right, up) = (self.cam.right, self.cam.up);
        Plume {
            seed: rand(key + 78),
            tint: VAPOR,
            ..Plume::new(
                show,
                key,
                at,
                right * turn.x + up * turn.y,
                up * turn.x - right * turn.y,
                age,
            )
        }
    }
    /// A torn piece that flies along `way`. `long` stretches it.
    pub(super) fn shred(
        &self,
        key: usize,
        at: Vec3,
        way: Vec3,
        half: f32,
        long: f32,
        age: f32,
    ) -> Plume {
        let eye = self.cam.eye;
        let x = (way - eye * way.dot(eye)).normalize_or(self.cam.right);
        let y = eye.cross(x) * if rand(key + 76) < 0.5 { 1. } else { -1. };
        let wide = half / long.sqrt();
        Plume {
            seed: rand(key + 78),
            tint: VAPOR,
            ..Plume::new(Show::Shred, key, at, x * (half * long), y * wide, age)
        }
    }
    pub(crate) fn blush(&mut self, at: Vec3, r: f32, color: Vec3, power: f32) {
        let mut p = Plume::new(Show::Shine, 0, at, self.cam.right * r, self.cam.up * r, 0.);
        (p.heat, p.tint, p.deep) = (power, color, 0.5 * r);
        self.gas(p);
    }
    /// A glowing drop, thrown and dragged down like anything molten.
    pub(crate) fn droplet(&mut self, from: Vec3, v: Vec3, age: f32, life: f32, size: f32) {
        let t = age / life;
        if !(0. ..1.).contains(&t) {
            return;
        }
        let (p, landed) = Self::thrown(from, v, age, 0.03);
        let now = v * (-2.6 * age).exp() - UP * (9.2 * age);
        let now = if landed { Vec3::ZERO } else { now };
        let eye = self.cam.eye;
        let now = now - eye * now.dot(eye);
        let way = now.normalize_or(self.cam.up);
        let size = size * (1. - 0.6 * t);
        let long = (now.length() * 0.017).clamp(size * 1.3, 0.36);
        let at = p - way * (long * 0.8);
        let mut s = Plume::new(Show::Drop, 0, at, way * long, eye.cross(way) * size, 0.);
        (s.heat, s.cover, s.deep) = (1.6 - 1.2 * t, 1. - t.powi(4), 0.06);
        // The shader reads this only of gas that opens; it tells drops apart in the tests.
        s.hollow = from + v;
        self.gas(s);
    }
    /// A filament that snaps from `a` to `b`, bent toward `bow`.
    pub(crate) fn snap(&mut self, a: Vec3, b: Vec3, bow: Vec3, key: usize, power: f32) {
        let eye = self.cam.eye;
        let x = (b - a) * 0.5;
        let y = eye.cross(x).normalize_or(self.cam.up);
        let high = (0.55 * x.length()).max(0.05) + 1.3 * bow.dot(y).abs();
        let mut p = Plume::new(Show::Arc, 0, (a + b) * 0.5, x, y * high, 0.);
        p.worn = bow.dot(y) / high;
        (p.heat, p.seed, p.deep) = (power, rand(key), 0.25);
        self.gas(p);
    }
    /// One filament of a few that take turns. Each lives for three or four pictures.
    pub(super) fn flicker(&self, i: usize, seed: usize) -> Option<(usize, f32)> {
        let clock = self.time * 6.5 + rand(seed + i * 19) * 7.;
        let k = seed + i * 131 + (clock as usize % 512) * 37;
        let u = clock.fract() / 0.42;
        (u < 1. && rand(k + 9) < 0.7).then(|| (k, (1. - u * u) * (0.6 + 0.4 * rand(k + 8))))
    }

    /// Gas that rushes along a path. The graphics card moves it.
    pub(super) fn ribbon(&mut self, b: &Jet) {
        let len = b.path.length();
        if len < 0.05 || b.whole <= 0. {
            return;
        }
        let (eye, right) = (self.cam.eye, self.cam.right);
        let half = JET * b.size;
        let straight = b.path.dir(0.).dot(b.path.dir(len)) > 0.9998;
        let n = if straight {
            1
        } else {
            (len * 1.6).ceil() as usize
        };
        let side = |d: f32| eye.cross(b.path.dir(d)).normalize_or(right) * half;
        for i in 0..n {
            let (d0, d1) = (len * i as f32 / n as f32, len * (i + 1) as f32 / n as f32);
            let (a, c) = (b.path.at(d0), b.path.at(d1));
            let x = (c - a) * 0.5;
            let mut p = Plume::new(Show::Flow, 0, a + x, x, side(d0), rand(b.seed + 3));
            // The far side of the card is its own, so that bent beams have no gaps.
            p.hollow = c + side(d1);
            (p.seed, p.open) = (d0, d1);
            p.tint = vec3(
                half,
                len,
                f32::from(b.root as u8) + 2. * f32::from(b.stopped as u8),
            );
            (p.heat, p.cover, p.worn) = (1. - 0.5 * b.loose, b.whole, b.loose);
            (p.deep, p.lit) = (0.16 * b.size, b.core);
            self.gas(p);
        }
    }
    /// The driven body of a beam, with what jumps and tears off it.
    pub(crate) fn jet_body(&mut self, b: &Jet) {
        let len = b.path.length();
        if len < 0.05 || b.whole <= 0. {
            return;
        }
        self.ribbon(b);
        // Filaments jump out of it and are pulled back in.
        let bold = b.size.sqrt();
        for i in 0..2 {
            let Some((k, a)) = self.flicker(i, b.seed) else {
                continue;
            };
            let long = (0.20 + 0.42 * rand(k).powi(2)) * bold;
            let d = 0.4 + (len - long - 0.5).max(0.) * rand(k + 1);
            if d + long > len {
                continue;
            }
            let out = round(b.path.dir(d), TAU * rand(k + 2));
            let from = b.path.at(d) + out * (0.10 * b.size);
            let to = b.path.at(d + long) + out * (0.10 * b.size);
            self.snap(
                from,
                to,
                out * ((0.06 + 0.30 * rand(k + 3)) * long),
                k,
                a * b.whole,
            );
        }
        // Drops and shreds that the pressure throws off its sides.
        let count = (len * 1.1) as usize + 1;
        for i in 0..count {
            let life = 0.24 + 0.16 * rand(i + b.seed);
            let clock = self.time / life + rand(i * 7 + b.seed);
            let k = b.seed + i * 53 + (clock as usize % 512) * 29;
            let (u, d) = (clock.fract(), len * (i as f32 + rand(k)) / count as f32);
            let dir = b.path.dir(d);
            let out = round(dir, TAU * rand(k + 1));
            let from = b.path.at(d) + out * (0.15 * b.size);
            if i % 2 == 0 {
                let push = dir * (9. + 7. * rand(k + 2)) + out * (1.2 + 1.6 * rand(k + 3));
                self.droplet(
                    from,
                    push,
                    u * life,
                    life,
                    (0.018 + 0.022 * rand(k + 4)) * bold,
                );
            } else {
                let at = from + (dir * 2.7 + out * 0.34) * (u * b.size);
                let half = (0.17 + 0.13 * rand(k + 5)) * b.size;
                let mut p = self.shred(k, at, dir + out * 0.2, half, 2.4, 0.15 + 0.8 * u);
                (p.cover, p.worn) = (0.8 * b.whole * smooth(5. * u), 0.15 + 0.5 * u);
                self.gas(p);
            }
        }
        // Without pressure behind it the rest comes apart in pieces.
        if b.loose > 0. {
            let count = (len * 2.2) as usize + 2;
            for i in 0..count {
                let k = b.seed + i * 47 + 911;
                let d = len * (i as f32 + rand(k)) / count as f32;
                let dir = b.path.dir(d);
                let out = round(dir, TAU * rand(k + 1));
                let far = b.loose * (0.15 + 0.5 * rand(k + 2)) * b.size;
                let at = b.path.at(d) + out * far + dir * (0.5 * b.loose);
                let half = (0.26 + 0.22 * rand(k + 3)) * b.size * (1. - 0.4 * b.loose);
                let mut p = self.shred(k, at, dir + out * 0.4, half, 1.6, 0.1 + 0.8 * b.loose);
                p.heat = 1.15 - 0.5 * b.loose;
                p.cover = smooth(b.loose * 4.) * (0.3 + 0.7 * b.whole);
                p.worn = 0.2 + 0.6 * b.loose;
                self.gas(p);
            }
        }
    }
    /// The hot knot it bursts out of.
    pub(crate) fn knot(&mut self, at: Vec3, dir: Vec3, s: f32, power: f32, seed: usize) {
        if power <= 0.01 {
            return;
        }
        let r = 0.10 * s * (0.6 + 0.4 * power);
        self.churn(at, 1.9 * r, 7., power, seed);
        for i in 0..3 {
            let clock = self.time * 7. + i as f32 / 3.;
            let k = seed + i * 41 + (clock as usize % 512) * 23;
            let u = clock.fract();
            let out = (dir * 0.9 + round(dir, TAU * rand(k))).normalize();
            let mut p = self.shred(
                k,
                at + out * (0.32 * s * u),
                out,
                0.20 * s,
                1.5,
                0.1 + 0.7 * u,
            );
            (p.cover, p.worn) = (power * smooth(4. * u), 0.2 + 0.4 * u);
            self.gas(p);
        }
        self.blush(at, 0.20 * s, HOT, 0.34 * power);
    }
    /// Hot masses that roll over each other in one place and never form a rim.
    pub(super) fn churn(&mut self, at: Vec3, half: f32, rate: f32, a: f32, seed: usize) {
        for i in 0..3 {
            let beat = self.time * rate + i as f32 / 3.;
            let (u, k) = (beat.fract(), seed + i * 71 + (beat as usize % 512) * 13);
            let d = circle(TAU * rand(k)) * (0.35 * half * rand(k + 1));
            let at = at + self.cam.right * d.x + self.cam.up * d.y;
            let mut m = self.mass(Show::Burst, k, at, half * (0.75 + 0.5 * u), 0.03 + 0.26 * u);
            m.heat = 1.45 - 0.45 * u;
            m.cover = a * smooth(4. * u) * smooth(2.4 * (1. - u));
            m.deep = 0.3 * half;
            self.gas(m);
        }
    }
    /// The front of a beam that is still on its way: a clot that sheds what is behind it.
    pub(crate) fn front(&mut self, p: Vec3, dir: Vec3, s: f32, seed: usize) {
        self.churn(p - dir * (0.10 * s), 0.44 * s, 9., 1., seed);
        for i in 0..4 {
            let k = seed + i * 61 + self.tick_key();
            let out = round(dir, TAU * rand(k));
            let way = out * 0.8 - dir * 0.6;
            let at = p + out * (0.16 * s) - dir * (0.15 + 0.4 * rand(k + 1)) * s;
            let mut q = self.shred(k, at, way, 0.30 * s, 1.5, 0.15 + 0.4 * rand(k + 2));
            q.cover = 0.85;
            self.gas(q);
        }
        self.blush(p, 0.34 * s, HOT, 0.26);
    }
    /// Pictures of a jet in full flight differ from tick to tick.
    fn tick_key(&self) -> usize {
        (self.time * 30.) as usize % 1024 * 17
    }

    /// Plasma that breaks against a surface. On a body (`bulk`) it runs round both sides.
    pub(crate) fn breaks(&mut self, p: Vec3, out: Vec3, s: f32, bulk: f32, a: f32, seed: usize) {
        let across = out.cross(UP).normalize_or(self.cam.right);
        // What piles up in front keeps bursting.
        let beat = self.time * 6. + rand(seed);
        for j in 0..2 {
            let beat = beat + 0.5 * j as f32;
            let (u, k) = (beat.fract(), seed + (beat as usize % 512) * 7 + j);
            let live = smooth(u * 4.) * smooth((1. - u) * 2.5);
            let half = (0.40 + 0.38 * u) * s;
            let mut m = self.mass(Show::Burst, k, p + out * (0.10 * s), half, 0.03 + 0.30 * u);
            (m.heat, m.cover, m.worn) = (1.35 - 0.35 * u, live * a, 0.25 * u);
            self.gas(m);
        }
        if bulk > 0. {
            // The jet parts and rushes round both sides; one arm goes over a shoulder.
            let middle = p - out * (0.40 * bulk);
            for i in 0..3 {
                let k = seed + i * 97;
                let sign = if i % 2 == 0 { 1. } else { -1. };
                let wave = |f: f32| (self.time * f + TAU * rand(k)).sin();
                let far = 1.25 + 0.25 * wave(7.3) + 0.3 * rand(k + 1);
                // The arm on the near side would lie over the body it runs round.
                let near = (across * sign).dot(self.cam.eye) > 0.15;
                let far = if near { 0.45 * far } else { far };
                let (low, high) = [(0.02, -0.22), (-0.10, 0.12), (0.10, 0.42)][i];
                let r = bulk * (0.40 + 0.03 * wave(11.));
                let points = (0..=8)
                    .map(|j| {
                        let u = j as f32 / 8.;
                        let (sin, cos) = (0.15 + far * u).sin_cos();
                        let up = low + (high + 0.08 * wave(9.) - low) * u;
                        middle
                            + (out * cos + across * (sign * sin)) * (r * (1. + 0.25 * u))
                            + UP * (up * bulk)
                    })
                    .collect();
                self.ribbon(&Jet {
                    path: &Path::new(points),
                    size: s * [0.62, 0.52, 0.40][i],
                    whole: a,
                    loose: 0.22,
                    root: true,
                    stopped: false,
                    core: 0.,
                    seed: k,
                });
            }
        }
        let n = if bulk > 0. { 4 } else { 9 };
        for i in 0..n {
            let clock = self.time * (4.6 + 2. * rand(i + seed)) + rand(i * 3 + seed);
            let k = seed + i * 97 + (clock as usize % 512) * 389;
            let u = clock.fract();
            let run = 1. - (1. - u).powf(1.8);
            let d = round(out, TAU * (i as f32 * 0.618 + 0.3 * rand(k)));
            let long = s * (0.40 + 0.65 * rand(k + 1));
            let at = p + d * (long * run) + out * (0.10 + 0.4 * long * run * run);
            let half = (0.20 + 0.20 * rand(k + 2)) * s * (0.7 + 0.6 * run);
            let mut m = self.mass(Show::Burst, k, at, half, 0.05 + 0.42 * u);
            m.heat = 1.30 - 0.50 * u;
            // Gone while it still glows, or it would hang there like something cut out.
            (m.cover, m.worn) = (a * smooth(6. * u) * smooth(1.9 * (0.86 - u)), 0.1 + 0.9 * u);
            m.deep = 0.10;
            self.gas(m);
        }
        for i in 0..9 {
            let life = 0.26 + 0.24 * rand(i + seed);
            let clock = self.time / life + rand(i * 5 + seed);
            let k = seed + i * 61 + (clock as usize % 512) * 271;
            let d = round(out, TAU * rand(k)) * (0.5 + 0.9 * rand(k + 1)) + out * rand(k + 2);
            let size = (0.018 + 0.030 * rand(k + 3).powi(2)) * a;
            let push = d * (6.2 * s) + UP * 1.4;
            self.droplet(p, push, clock.fract() * life, life, size);
        }
        if let Some((k, b)) = self.flicker(0, seed + 5) {
            let d = round(out, TAU * rand(k + 3));
            let end = p + d * ((0.35 + 0.4 * rand(k + 4)) * s) + out * 0.1;
            self.snap(p + out * 0.08, end, out * 0.22, k, a * b);
        }
        // The core arrives first and hardest: the hottest spot sits where it bites.
        let bite = 0.75 + 0.5 * self.throb(seed + 9);
        for j in 0..2 {
            let beat = self.time * 13. + 0.5 * j as f32;
            let (u, k) = (beat.fract(), seed + 1301 + (beat as usize % 512) * 11 + j);
            let half = (0.24 + 0.26 * u) * s * bite;
            let mut m = self.mass(
                Show::Burst,
                k,
                p + out * (0.13 * s) + self.cam.eye * (0.3 * s),
                half,
                0.02 + 0.14 * u,
            );
            (m.heat, m.cover) = (1.9 - 0.5 * u, a * smooth(u * 5.) * smooth((1. - u) * 2.));
            self.gas(m);
        }
        self.blush(p + out * 0.08, 0.30 * s, HOT, 0.9 * a * bite);
    }

    /// A small star, barely held together. `r` is the radius of its body.
    pub(crate) fn star(&mut self, at: Vec3, dir: Vec3, r: f32, long: f32, a: f32, seed: usize) {
        if r < 0.01 || a <= 0. {
            return;
        }
        let eye = self.cam.eye;
        let x = (dir - eye * dir.dot(eye)).normalize_or(self.cam.right);
        let half = r / BALL;
        let (x, y) = (x * (half * long), eye.cross(x) * (half / long.sqrt()));
        let mut p = Plume::new(Show::Star, 0, at, x, y, 0.);
        p.age = (self.time * 0.8 + rand(seed)).fract();
        (p.seed, p.tint) = (rand(seed + 1), VAPOR);
        (p.heat, p.cover, p.deep) = (0.88, a, 1.2 * r);
        self.gas(p);
    }
    /// The orb itself: a boiling star, the filaments that jump off it and gas that breaks out of it.
    pub(crate) fn orb_body(&mut self, at: Vec3, dir: Vec3, r: f32, long: f32, a: f32, seed: usize) {
        self.blush(at, 2.3 * r, PINK * vec3(0.8, 1., 1.3), 0.30 * a);
        let (right, up) = (self.cam.right, self.cam.up);
        // Flares that leave the surface on all sides, so it has no clean outline.
        for i in 0..9 {
            let clock = self.time * (5. + 3. * rand(i + seed)) + rand(i * 3 + seed);
            let k = seed + i * 71 + (clock as usize % 512) * 37;
            let u = clock.fract();
            let d = circle(TAU * (0.618 * i as f32 + 0.3 * rand(k)));
            let out = right * d.x + up * d.y;
            // They curl along the surface before they come off it.
            let curl = self.cam.eye.cross(out) * (1.5 - 1.1 * u);
            let way = curl + out * 0.7 - dir * (0.9 * (long - 1.));
            let half = r * (0.46 + 0.36 * rand(k + 2));
            let mut p = self.shred(
                k,
                at + out * (r * (0.72 + 0.30 * u)),
                way,
                half,
                1.15,
                0.1 + 0.7 * u,
            );
            (p.heat, p.cover) = (1.25 - 0.5 * u, a * smooth(5. * u) * smooth(2.5 * (1. - u)));
            (p.worn, p.deep) = (0.15 + 0.5 * u, 0.4 * r);
            self.gas(p);
        }
        self.star(at, dir, r, long, a, seed);
        // Hot masses roll up over its face, one after the other, and sink back.
        for i in 0..3 {
            let clock = self.time * 3.4 + i as f32 / 3. + rand(seed + 5);
            let k = seed + i * 97 + (clock as usize % 512) * 61 + 13;
            let u = clock.fract();
            let d = circle(TAU * (i as f32 / 3. + 0.4 * rand(k)));
            let spot = (right * d.x + up * d.y) * (r * (0.18 + 0.34 * u));
            let half = r * (0.95 + 0.35 * rand(k + 1));
            let mut m = self.mass(Show::Burst, k, at + spot, half, 0.10 + 0.40 * u);
            (m.heat, m.cover) = (
                0.80 + 0.55 * smooth(3. * u) - 0.65 * u,
                0.9 * a * smooth(3.5 * u) * smooth(2.6 * (1. - u)),
            );
            (m.worn, m.deep) = (0.10 + 0.40 * u, 1.35 * r);
            self.gas(m);
        }
        for i in 0..3 {
            let Some((k, b)) = self.flicker(i, seed + 40) else {
                continue;
            };
            let turn = TAU * rand(k);
            let spot = |a: f32| {
                let d = circle(a) * (0.86 * r);
                at + right * d.x + up * d.y + self.cam.eye * (0.9 * r)
            };
            let wide = 0.5 + 0.8 * rand(k + 1);
            let mid = circle(turn + 0.5 * wide);
            let bow = (right * mid.x + up * mid.y) * (r * (0.16 + 0.42 * rand(k + 2)));
            self.snap(spot(turn), spot(turn + wide), bow, k, a * b);
        }
    }
    /// Many fine streams that run into what grows at `at`. `clock` counts their rounds.
    pub(crate) fn inflow(&mut self, at: Vec3, r: f32, far: f32, clock: f32, q: f32, seed: usize) {
        let (right, up, eye) = (self.cam.right, self.cam.up, self.cam.eye);
        // Loose gas from all round is dragged in. It winds round the ball, ever closer and faster,
        // and is drawn out thin before it goes under.
        let n = 30 + (22. * q) as usize;
        for i in 0..n {
            let clock = clock * (0.8 + 0.4 * rand(i + seed)) + rand(i * 5 + seed);
            let k = seed + i * 53 + (clock as usize % 512) * 719;
            let u = clock.fract();
            let first = TAU * (0.618 * i as f32 + 0.35 * rand(k));
            let far = r + far * (0.25 + 0.75 * rand(k + 2));
            let tilt = 0.8 * (rand(k + 1) - 0.4);
            let bend = 2.0 + 1.3 * rand(k + 4);
            let place = |w: f32| {
                let d = circle(first + bend * w * w);
                at + (right * d.x + up * d.y + eye * tilt)
                    * (0.45 * r + (far - 0.45 * r) * (1. - w.powf(1.7)))
            };
            let (p, next) = (place(u), place(u + 0.02));
            let way = (next - p).normalize_or(up);
            let seen = smooth(3. * u) * smooth(6. * (1. - u));
            if i % 5 == 4 {
                let size = 0.012 + 0.016 * rand(k + 8);
                let mut d = Plume::new(
                    Show::Drop,
                    0,
                    p,
                    way * (0.04 + 0.12 * u),
                    eye.cross(way) * size,
                    0.,
                );
                (d.heat, d.cover, d.deep) = (0.8 + 0.8 * u, seen, 0.06);
                self.gas(d);
                continue;
            }
            let half = (0.17 + 0.17 * rand(k + 3).powi(2)) * (r / 0.3).max(0.6).sqrt();
            let long = 0.9 + 1.5 * u * u;
            let mut m = self.shred(k, p, way, half * (1. - 0.35 * u), long, 0.55 - 0.45 * u);
            m.heat = 0.75 + 0.70 * u * u;
            (m.cover, m.worn) = (seen * (0.45 + 0.45 * u), 0.62 - 0.42 * u);
            m.deep = 0.10;
            self.gas(m);
        }
    }
    /// What a heavy thing tears out of itself as it flies. `age` is the time since it went by here.
    pub(crate) fn torn_after(&mut self, at: Vec3, dir: Vec3, s: f32, age: f32, key: usize) {
        let life = 0.060 + 0.13 * rand(key + 1).powi(3);
        let u = age / life;
        if !(0. ..1.).contains(&u) {
            return;
        }
        let out = round(dir, TAU * rand(key + 2));
        let at = at + out * (s * (0.10 + 0.20 * u) * rand(key + 3).sqrt()) + dir * (0.5 * u * s);
        let half = s * (0.22 + 0.16 * rand(key + 4)) * (1. - 0.62 * smooth(u));
        let mut p = self.shred(
            key,
            at,
            dir + out * (0.12 + 0.3 * u),
            half,
            2.0,
            0.12 + 0.75 * u,
        );
        p.heat = 0.98 - 0.62 * u;
        (p.cover, p.worn) = (0.9 * (1. - 0.5 * u), 0.12 + 0.75 * u);
        self.gas(p);
    }
    /// One clot that breaks open while it is dragged along. `u` runs from 0 to 1.
    pub(crate) fn puff_after(&mut self, at: Vec3, half: f32, u: f32, key: usize) {
        if !(0. ..1.).contains(&u) {
            return;
        }
        let mut p = self.mass(Show::Burst, key, at, half * (0.6 + 0.6 * u), 0.08 + 0.8 * u);
        (p.heat, p.cover, p.worn) = (1.05 - 0.5 * u, 1. - smooth(2. * u - 1.), 0.1 + 0.6 * u);
        self.gas(p);
    }

    /// Torn plasma and vapor that hang where something flew past. `age` in seconds.
    pub(crate) fn torn_off(&mut self, at: Vec3, dir: Vec3, s: f32, age: f32, key: usize) {
        let life = 0.20 + 0.20 * rand(key + 1);
        let u = age / life;
        if !(0. ..1.).contains(&u) {
            return;
        }
        let out = round(dir, TAU * rand(key + 2));
        let run = 1. - (1. - u).powi(2);
        let at = at + out * (s * (0.08 + 0.26 * run * rand(key + 3))) + dir * (0.45 * run);
        let half = s * (0.30 + 0.20 * rand(key + 4)) * (1. - 0.35 * u);
        let mut p = self.shred(key, at, dir + out * 0.25, half, 1.8, 0.12 + 0.85 * u);
        p.heat = 1.15 - 0.45 * u;
        (p.cover, p.worn) = (0.9 * smooth(age * 50.), 0.15 + 0.55 * u);
        self.gas(p);
    }

    /// A star that lost its hold: it breaks open on all sides and is gone. `reach` is where it ends.
    /// The gas opens round whoever stands at `struck` (middle and size), so they stay in sight.
    pub(crate) fn bursts(
        &mut self,
        at: Vec3,
        out: Vec3,
        reach: f32,
        t: f32,
        struck: Option<(Vec3, f32)>,
        seed: usize,
    ) {
        let grow = 1. - (-11. * t).exp();
        let open = |p: &mut Plume| {
            if let Some((middle, bulk)) = struck {
                p.hollow = middle;
                p.open = 1.25 * bulk * smooth((t - 0.015) / 0.075);
            }
        };
        // Masses of unlike size, each with its own clock, so it is never one round cloud.
        for (i, (size, last, off)) in [
            (1., 0.32, 0.10),
            (0.74, 0.36, 0.42),
            (0.58, 0.22, 0.55),
            (0.42, 0.42, 0.62),
            (0.50, 0.33, 0.70),
            (0.34, 0.46, 0.80),
        ]
        .into_iter()
        .enumerate()
        {
            let k = seed + i * 67;
            let u = (t - 0.010 * i as f32) / last;
            if !(0. ..1.).contains(&u) {
                continue;
            }
            let d = round(out, TAU * (0.38 * i as f32 + rand(seed))) + out * 0.6;
            let half = reach * size * 1.5;
            let at = at + d * (off * reach * grow);
            let mut m = self.mass(Show::Burst, k + i, at, half, 0.02 + 0.74 * u.powf(0.62));
            // All of them lose their white together, however long they last.
            m.heat = 1.30 - 0.55 * u.powf(0.7) - 0.38 * smooth((t - 0.035) / 0.07);
            (m.cover, m.worn) = (1. - smooth(1.7 * u - 0.7), 0.04 + 0.9 * u.powf(1.5));
            m.deep = 0.35 * reach;
            open(&mut m);
            self.gas(m);
        }
        // Shreds that fly on when the rest has thinned out.
        for i in 0..11 {
            let k = seed + i * 83 + 7;
            let life = 0.18 + 0.30 * rand(k).powi(2);
            let u = t / life;
            if u >= 1. {
                continue;
            }
            let d = (round(out, TAU * (0.618 * i as f32 + 0.4 * rand(k + 1)))
                + out * (1.3 * rand(k + 2) - 0.2))
                .normalize_or(out);
            let far = reach * (0.35 + 0.80 * rand(k + 3)) * (1. - (1. - u).powf(2.6));
            let half = reach * (0.14 + 0.30 * rand(k + 4).powi(2)) * (1. - 0.35 * u);
            let mut p = self.shred(k, at + d * far, d, half, 1.9, 0.08 + 0.8 * u);
            p.heat = 1.15 - 0.95 * u.sqrt();
            (p.cover, p.worn) = (1. - smooth(2. * u - 1.), 0.1 + 0.65 * u);
            open(&mut p);
            self.gas(p);
        }
        for i in 0..26 {
            let k = seed + i * 29 + 3;
            let d = round(out, TAU * rand(k)) * (0.5 + 0.8 * rand(k + 1)) + out * rand(k + 2);
            let push = d * ((5. + 7. * rand(k + 4)) * reach) + UP * 1.5;
            let size = 0.018 + 0.034 * rand(k + 3).powi(3);
            self.droplet(at, push, t, 0.24 + 0.30 * rand(k + 5), size);
        }
        if t < 0.06 {
            for i in 0..3 {
                let k = seed + i * 113 + (t * 30.) as usize * 7;
                let d = round(out, TAU * (i as f32 + rand(k)) / 3.) + out * (rand(k + 1) - 0.3);
                let end = at + d * (reach * (0.5 + 0.6 * rand(k + 2)));
                let bow = d.cross(self.cam.eye) * (0.3 * (rand(k + 3) - 0.5));
                self.snap(at + d * (0.2 * reach), end, bow, k, 1. - t / 0.08);
            }
        }
        let flash = (1. - t / 0.06).max(0.);
        self.blush(at, reach * 0.7, HOT, 1.0 * flash);
        self.blush(at, reach * 1.0, PINK, 0.35 * (1. - t / 0.2).max(0.).powi(2));
        let mut ring = self.mass(Show::Shock, seed, at, reach * (0.3 + 1.1 * grow), 0.);
        ring.cover = 0.45 * (1. - t / 0.16).max(0.);
        self.gas(ring);
    }
    /// The moment before: everything falls back into one spot. `u` runs from 0 to 1.
    pub(crate) fn collapses(&mut self, at: Vec3, dir: Vec3, r: f32, u: f32, seed: usize) {
        for i in 0..2 {
            let half = r * (3.0 - 0.7 * i as f32) * (1. - 0.62 * u);
            let mut p = self.mass(Show::Burst, seed + i * 41, at, half, 0.62 - 0.48 * u);
            (p.heat, p.cover, p.worn) = (0.8 + 0.5 * u, 0.9, 0.5 - 0.45 * u);
            self.gas(p);
        }
        self.star(at, dir, r * (1. - 0.5 * u), 1., 1., seed);
        self.blush(at, r * 1.4, HOT, 0.35 + 0.6 * u);
    }
    /// Light of plasma on the ground close to it.
    pub(crate) fn plasma_glow(&mut self, a: Vec2, b: Vec2, power: f32, r: f32) {
        self.glow(a, b, vec3(0.92, 0.03, 0.62) * power, r);
    }
    /// A slow throb between 0 and 1, never even.
    pub(crate) fn throb(&self, seed: usize) -> f32 {
        let t = self.time + 7. * rand(seed);
        0.5 + 0.28 * (t * 9.1).sin() + 0.22 * (t * 4.3 * PI).sin()
    }
}
