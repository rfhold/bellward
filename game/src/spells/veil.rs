//! The cloth of Mend and Revive: sheets of light that run out over the ground, fold, roll over and dissolve,
//! rise to whoever they heal and sink in at the chest. The same mist as in `cloth.rs`.
use crate::{
    draw::*,
    spells::{
        beam::smooth,
        cloth::{Row, surge, wander},
    },
};
use glam::{Vec2, Vec3, vec4};
use std::f32::consts::TAU;

/// Soft light under the sheets that shows the reach, see `spring_light` in `ink.wgsl`.
const POOL: f32 = 194.;
/// Seconds from the caster to the rim, once it flows calmly.
const WAY: f32 = 1.5;
/// Strips side by side.
pub(super) const COLS: usize = 14;
/// The same in strong ones. They have so many sheets that each does with fewer, larger pieces.
const FEW: usize = 10;

/// Ground under a spell of life.
#[derive(Clone, Copy)]
pub(super) struct Spring {
    pub at: Vec2,
    /// How far its front has come, and how far it may come.
    pub run: f32,
    pub reach: f32,
    pub power: f32,
    /// Whether it is gold.
    pub gold: bool,
    /// Runes beyond the first. They add sheets and deeper folds.
    pub extra: usize,
    /// How many others lie over it. Strong ones grow thin there, or all of it turns to fog.
    pub shared: f32,
    pub seed: usize,
}
/// Somebody in reach. It rises round them.
#[derive(Clone, Copy)]
pub(super) struct Guest {
    pub at: Vec2,
    pub chest: Vec3,
    /// How much of it they draw, 0 to 1.
    pub need: f32,
}
/// One length of cloth. All of it is given along its way, from 0 to 1.
pub(super) struct Length<'a> {
    pub path: &'a dyn Fn(f32) -> Vec3,
    pub wide: &'a dyn Fn(f32) -> f32,
    pub power: &'a dyn Fn(f32) -> f32,
    /// When what is there now was made.
    pub tau: &'a dyn Fn(f32) -> f32,
    /// 0 where it lies over the ground, 1 where it faces the eye.
    pub lean: &'a dyn Fn(f32) -> f32,
    pub span: (f32, f32),
    pub rows: usize,
    /// Strips side by side, at most COLS.
    pub cols: usize,
    pub fold: f32,
    pub key: usize,
}

impl Frame {
    fn veil_rows(&self, l: &Length) -> Vec<Row> {
        let (eye, right) = (self.cam.eye, self.cam.right);
        let key = (l.key % 512) as f32 * 19.7;
        (0..=l.rows)
            .map(|j| {
                let y = l.span.0 + (l.span.1 - l.span.0) * j as f32 / l.rows as f32;
                let tau = (l.tau)(y);
                let beat = surge(tau, l.key % 64);
                let c = (l.path)(y);
                let dir = (l.path)(y + 0.02) - (l.path)(y - 0.02);
                let dir = dir.normalize_or(right);
                let top = UP.lerp(eye, (l.lean)(y));
                let side = top.cross(dir).normalize_or(right);
                let out = dir.cross(side);
                let wide = (l.wide)(y) * (1. + 0.12 * beat + 0.20 * wander(2.2 * tau, key, 9.5));
                let step = wide / l.cols as f32;
                let mut bends = [0f32; COLS + 1];
                let bends = &mut bends[..=l.cols];
                for (k, bend) in bends.iter_mut().enumerate() {
                    let b = k as f32 / l.cols as f32;
                    *bend = wander(2.6 * b + key, 2.7 * tau, 2.2 * y + 0.45 * self.time)
                        + 0.35 * wander(5. * b + key, 5.4 * tau, 3. * y + 7.);
                }
                let even = 0.8 * bends.iter().sum::<f32>() / bends.len() as f32;
                let (mut at, mut sum) = (Vec3::ZERO, Vec3::ZERO);
                let mut points = Vec::with_capacity(l.cols + 1);
                for (k, bend) in bends.iter().enumerate() {
                    let b = k as f32 / l.cols as f32;
                    let a = l.fold * (1. + 0.25 * beat) * (bend - even);
                    if k > 0 {
                        at += (side * a.cos() + out * a.sin()) * step;
                    }
                    sum += at;
                    let ahead = 0.26 * wide * wander(1.8 * b + key, 3.2 * tau, 2.4 * y + 21.);
                    points.push(at + dir * ahead);
                }
                let shift = c - sum / (l.cols + 1) as f32;
                for p in &mut points {
                    *p += shift;
                    // It settles on the ground and never cuts it.
                    let low = p.y - 0.07;
                    p.y = 0.07 + 0.5 * (low + (low * low + 0.02).sqrt());
                }
                Row {
                    points,
                    tau,
                    power: (l.power)(y).clamp(0., 1.),
                    gold: beat.min(1.),
                }
            })
            .collect()
    }
    pub(super) fn length(&mut self, l: &Length, gold: bool, strong: bool) {
        let rows = self.veil_rows(l);
        self.sew(&rows, l.key, [false, gold, true], strong);
    }

    /// All the cloth of a Mend or Revive. `drawn` is how far it has turned from the ground to those in
    /// `goals`, and how far its tail has followed, both 0 to 1.
    pub(super) fn spread(
        &mut self,
        w: &Spring,
        guests: &[Guest],
        goals: &[Guest],
        drawn: (f32, f32),
    ) {
        if w.power <= 0.01 || w.run <= 0.05 {
            return;
        }
        let drawn = if goals.is_empty() { (0., 0.) } else { drawn };
        let mut w = *w;
        if w.extra > 0 {
            w.power /= 1. + 0.32 * w.extra as f32 * w.shared;
        }
        let w = &w;
        let k = w.reach / 4.1;
        let calm = w.power * (1. - drawn.0);
        let c = vec4(w.run, calm, f32::from(u8::from(w.gold)), 0.);
        let phase = (w.seed % 47) as f32;
        self.ice_card(
            POOL,
            pos(w.at, 0.035),
            Vec3::X,
            Vec3::Z,
            [-w.run, w.run],
            w.run,
            1.,
            c,
            phase,
        );

        let now = self.time;
        let front = w.run / w.reach;
        let raise = |q: Vec2| {
            let near = |g: &Guest| g.need * (-(q.distance(g.at) / 0.62).powi(2)).exp();
            guests.iter().map(near).fold(0f32, f32::max)
        };
        let more = w.extra as f32;
        let cols = if w.extra > 0 { FEW } else { COLS };
        let fewer = |rows: usize| if w.extra > 0 { rows * 7 / 10 } else { rows };
        let n = 6 + 2 * w.extra;
        for i in 0..n {
            let key = w.seed * 7 + i + 90 * (i / 6);
            let f = i as f32;
            // Strong ones lie less evenly, or they close to a wreath.
            let uneven = 0.10 + 0.05 * more;
            let first = TAU * (f / n as f32 + uneven * rand(key)) + rand(w.seed) * TAU;
            let hand = if rand(w.seed + 5) < 0.5 { 1. } else { -1. };
            // It lies across its way and rolls outward like a wave, some nearer, some farther. Folds that
            // point away from the caster look like petals.
            let arc = hand * (1.35 + 0.75 * rand(key + 5));
            let arc = arc * (1. - 0.17 * more);
            let middle = if w.extra == 0 {
                [0.60, 0.36, 0.55, 0.42, 0.63, 0.31][i]
            } else {
                [0.58, 0.30, 0.46, 0.62, 0.36, 0.55, 0.26, 0.50, 0.40, 0.60][i]
            };
            let middle = middle + 0.05 * (rand(key + 7) - 0.5);
            let slant = [
                0.30, -0.22, -0.34, 0.36, 0.20, 0.30, 0.34, -0.36, 0.40, -0.26,
            ][i];
            let slant = slant * (1. + 0.35 * more);
            // They let go of the ground one after the other.
            let late = [0.0, 0.8, 0.35, 1.0, 0.55, 0.15, 0.7, 0.25, 0.9, 0.45][i];
            let pull = smooth(1.6 * drawn.0 - 0.6 * late);
            let goal = goals.get(i % goals.len().max(1)).copied();
            let flow = |y: f32| now - y * WAY;
            let path = |y: f32| {
                let turn = first
                    + arc * (y - 0.5)
                    + 0.22 * hand * now
                    + 0.16 * wander(1.1 * flow(y), key as f32, 3.5);
                let far = middle
                    + slant * (y - 0.5)
                    + 0.07 * wander(1.3 * y + 0.6 * now, key as f32, 6.5);
                let far = if w.extra > 0 { far.min(0.76) } else { far };
                let q = w.at + circle(turn) * (w.run * far);
                let swell = surge(flow(y), key % 64);
                let high = 0.17
                    + (0.10 + 0.10 * more) * swell * (1. - 0.5 * y)
                    + 0.05 * wander(2. * flow(y), key as f32, 8.);
                let lies = pos(q, high + 0.42 * raise(q));
                let Some(g) = goal.filter(|_| pull > 0.) else {
                    return lies;
                };
                // Turned to somebody: it winds round them, low and calm, closes over them and sinks in at the
                // chest. Ends that point away from a body look like flames.
                // No two alike, or they make a wheel.
                // The same loose turn at every power. More arms look like a wheel, so what is added lies close.
                let start = if i < 6 {
                    TAU * (f / 6. + 0.10 * rand(key)) + rand(w.seed) * TAU
                } else {
                    first
                };
                let wound = start
                    + [0., -0.75, 0.45, 0.85, -0.35, 0.30, -0.5, 0.6, 0.2, -0.9][i]
                    + hand
                        * ([3.3, 1.5, 2.4, 1.9, 3.0, 1.2, 3.4, 3.9, 3.1, 3.6][i] * y
                            + 0.7 * drawn.1)
                    + 0.30 * wander(1.3 * flow(y), key as f32, 3.5);
                let round = [1.45, 1.90, 1.05, 1.60, 1.25, 1.75, 0.80, 0.62, 0.95, 0.72][i];
                let round = round * k.sqrt() * (1. + 0.08 * more);
                let round = round * (1. - 0.62 * drawn.1);
                let round = round * (1. - smooth((y - 0.15) / 0.85));
                let high = 0.16 + (g.chest.y + 0.10 - 0.16) * smooth((y - 0.45) / 0.4);
                // A strong one arches over the body before it sinks in.
                let high = high + 0.24 * more * hump(y.clamp(0., 1.)) * (1. - drawn.1);
                let q = flat(g.chest).lerp(g.at, 0.5 * (1. - y)) + circle(wound) * round;
                let runs = pos(q, high);
                lies.lerp(runs, pull)
            };
            let wide = |y: f32| {
                let lies = (0.55 + 1.35 * (3.1416 * (0.08 + 0.84 * y.clamp(0., 1.))).sin()) * k;
                let lies = lies * (0.80 + 0.40 * rand(key + 17)) * smooth(0.15 + front / 0.6);
                let lies = lies * (1. - 0.09 * more);
                let runs = [1.25, 0.75, 1.35, 0.85, 1.05, 0.70, 1.45, 1.30, 1.55, 1.35][i]
                    * (1. + 0.17 * more)
                    * (0.30 + 0.68 * (3.1416 * y.clamp(0., 1.)).sin())
                    * k.sqrt();
                let runs = runs * (1. - 0.35 * drawn.1);
                lies + (runs - lies) * pull
            };
            let power = |y: f32| {
                let ends = smooth((1. - y) / (0.42 - 0.26 * drawn.0));
                let head = smooth(front / 0.22);
                let near = smooth(y / (0.42 + 0.10 * drawn.0));
                (0.95 - 0.30 * drawn.0)
                    * w.power
                    * near
                    * ends
                    * head
                    * (1. - smooth((drawn.1 - 0.72) / 0.28))
            };
            // More of them lie over each other. Together they stay as clear as one.
            let thin = 1. - more * if w.gold { 0.17 } else { 0.05 };
            let power = |y: f32| power(y) * thin;
            let lean = |y: f32| 0.22 * drawn.0 * smooth((y - 0.3) / 0.5);
            let rows = fewer(((26. * k) as usize).clamp(12, 44));
            let l = Length {
                path: &path,
                wide: &wide,
                power: &power,
                tau: &flow,
                lean: &lean,
                span: (0., 1.),
                rows,
                cols,
                // The smaller the ring, the calmer, or it crumples.
                fold: (0.70 + 0.55 * front) * (1. - 0.28 * drawn.0) * (1. + 0.22 * more),
                key,
            };
            self.length(&l, w.gold, w.extra > 0);
        }
        // Folds that are born between them, run out to the rim and dissolve there.
        let m = 6 + w.extra;
        for i in 0..m {
            let life = 1.30 + 0.35 * rand(w.seed * 7 + i);
            let clock = now / life + i as f32 / m as f32;
            let key = w.seed * 7 + 20 + i + clock.floor().rem_euclid(512.) as usize * 31;
            let u = clock.fract();
            let hand = if rand(key) < 0.5 { 1. } else { -1. };
            let first = TAU * ((i as f32 + 0.5 * rand(key + 1)) / m as f32 + rand(w.seed + 9));
            let out = 0.18 * (1. - (1. - u).powi(2));
            let from = 0.38 + 0.16 * rand(key + 2) + 1.4 * out;
            let to = from + 0.22 * (rand(key + 3) - 0.4);
            let path = |y: f32| {
                let turn = first
                    + hand * 1.45 * (y - 0.5)
                    + 0.20 * wander(1.6 * y + 0.5 * now, key as f32, 4.5);
                let q = w.at + circle(turn) * (w.run * (from + (to - from) * y));
                pos(q, 0.13 + 0.07 * hump(u) + 0.42 * raise(q))
            };
            let l = Length {
                path: &path,
                wide: &|y| (0.50 + 1.10 * hump(0.1 + 0.8 * y)) * k * smooth(front / 0.5),
                power: &|y| {
                    let ends = smooth(y / 0.40) * smooth((1. - y) / 0.36);
                    0.85 * calm
                        * ends
                        * smooth(3.2 * u)
                        * smooth(2.2 * (1. - u))
                        * smooth(front / 0.3)
                },
                tau: &|y| (key % 41) as f32 - 0.55 * y + 0.5 * u,
                lean: &|_| 0.,
                span: (0., 1.),
                rows: fewer((16. * k.sqrt()) as usize),
                cols,
                fold: 0.65 + 0.50 * front,
                key,
            };
            self.length(&l, w.gold, w.extra > 0);
        }
        // From the ground up into whoever is wounded.
        for (n, g) in guests.iter().enumerate().filter(|(_, g)| g.need > 0.02) {
            let to = w.at - g.at;
            for i in 0..2 + w.extra {
                let key = w.seed * 7 + 40 + n * 2 + i + 60 * (i / 2);
                let hand = if i % 2 == 0 { 1. } else { -1. };
                let from = if to.length() > 0.8 {
                    to.to_angle() + hand * (0.35 + 0.4 * rand(key) + 1.1 * (i / 2) as f32)
                } else {
                    TAU * (0.5 * i as f32 + rand(key))
                };
                let far = (1.35 + 0.35 * rand(key + 1)) * k.sqrt();
                let flow = |y: f32| now - 0.75 * y;
                let path = |y: f32| {
                    let sway = 0.25 * y * (1. - y) * wander(1.4 * flow(y), key as f32, 2.5);
                    let turn = from + hand * 1.5 * y + sway;
                    let up = smooth((y - 0.15) / 0.75);
                    let q = g.at + circle(turn) * (far * (1. - y) + 0.10 * (1. - y));
                    let c = pos(
                        q,
                        0.16 + (g.chest.y - 0.16) * up + (0.16 + 0.08 * more) * hump(up),
                    );
                    c.lerp(g.chest, smooth((y - 0.6) / 0.4))
                };
                let l = Length {
                    path: &path,
                    wide: &|y| (0.26 + 0.62 * (3.1416 * (0.15 + 0.75 * y)).sin()) * k.sqrt(),
                    power: &|y| {
                        0.90 * w.power * g.need * smooth(y / 0.35) * smooth((1. - y) / 0.16)
                    },
                    tau: &flow,
                    lean: &|y| 0.85 * smooth((y - 0.15) / 0.4),
                    span: (0., 1.),
                    rows: fewer(18),
                    cols,
                    fold: 1.35,
                    key,
                };
                self.length(&l, w.gold, w.extra > 0);
            }
        }
    }
}
fn hump(u: f32) -> f32 {
    4. * u * (1. - u)
}
