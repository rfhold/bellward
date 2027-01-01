//! Electricity: thin white wires with hard kinks at every scale, forks that end in hairlines, and dark
//! air between them. A wire is there at once, holds still while it burns, and jumps to a new way.
use crate::{
    draw::*,
    plume::{Plume, Show},
    spells::beam::smooth,
};
use glam::{Quat, Vec2, Vec3, vec3};
use std::f32::consts::TAU;

/// How a wire is drawn. Widths are half widths of the white core in metres.
#[derive(Clone, Copy)]
pub(super) struct Wire {
    pub wide: f32,
    pub tip: f32,
    /// Light of the core. Below a half it turns from white to blue.
    pub lit: f32,
    /// Reach of the glow round it, in metres.
    pub glow: f32,
    /// How much of it has broken away, 0 to 1.
    pub gone: f32,
    pub key: usize,
}
/// A way with everything that splits off it: joints, width at its root as a share, and how often it
/// has split.
pub(super) struct Limb {
    pub points: Vec<Vec3>,
    pub share: f32,
    /// Light against its bolt: less for what leans away from the camera.
    pub near: f32,
    pub age: usize,
}

/// A number from -1 to 1 that is mostly small and now and then large.
fn leap(k: usize) -> f32 {
    let r = 2. * rand(k) - 1.;
    r.signum() * (0.22 + 0.34 * r.abs() + 0.72 * r.abs().powi(5))
}
fn key(k: usize, i: usize) -> usize {
    (k.wrapping_mul(31) + i * 7919 + 17) % 1_000_000_007
}
/// The turn that the small thing `i` has after `turns` of them: its key and its light, if it shows.
pub(super) fn turn_of(turns: f32, i: usize, seed: usize, share: f32) -> Option<(usize, f32)> {
    let clock = turns * (0.8 + 0.4 * rand(seed + i * 23)) + rand(seed + i * 19) * 7.;
    let k = key(seed + i * 131, clock as usize % 4096);
    let u = clock.fract() / (share * (0.6 + 0.6 * rand(k + 7)));
    (u < 1.).then(|| (k, if u < 0.55 { 1. } else { 0.55 }))
}
/// Breaks a way in two again and again, each time further from the middle for long pieces. What is
/// longer than 0.9 m follows `seed`, finer kinks follow `fine`, so a second stroke can take nearly
/// the same way.
pub(super) fn crack(
    a: Vec3,
    b: Vec3,
    eye: Vec3,
    rough: f32,
    seed: usize,
    fine: usize,
) -> Vec<Vec3> {
    let least = (0.016 * a.distance(b)).clamp(0.045, 0.10);
    let mut points = vec![a];
    split(a, b, eye, rough, least, [seed, fine], &mut points);
    points
}
fn split(
    a: Vec3,
    b: Vec3,
    eye: Vec3,
    rough: f32,
    least: f32,
    seeds: [usize; 2],
    out: &mut Vec<Vec3>,
) {
    let long = a.distance(b);
    let k = seeds[usize::from(long < 0.9)];
    // Some stretches stay bare and straight.
    if long < least || long < 5. * least && rand(k + 3) < 0.17 {
        out.push(b);
        return;
    }
    let way = (b - a) / long;
    let side = eye.cross(way).normalize_or(Vec3::X);
    let up = way.cross(side);
    let off = side * leap(k) + up * (0.7 * leap(k + 1));
    let m = a.lerp(b, 0.34 + 0.32 * rand(k + 2)) + off * (rough * long);
    let next = |i: usize| seeds.map(|s| key(s, i));
    split(a, m, eye, rough, least, next(1), out);
    split(m, b, eye, rough, least, next(2), out);
}
/// The way with everything that splits off it. `n` forks leave the main way, thinner ones leave
/// those, `more` times over. Nothing dips below `floor`.
#[allow(clippy::too_many_arguments)]
pub(super) fn grow(
    points: Vec<Vec3>,
    eye: Vec3,
    n: usize,
    more: usize,
    reach: f32,
    floor: f32,
    seed: usize,
) -> Vec<Limb> {
    let mut all = vec![Limb {
        points,
        share: 1.,
        near: 1.,
        age: 0,
    }];
    let mut from = 0;
    for age in 1..=more {
        let end = all.len();
        for parent in from..end {
            let count = [n, 2, 1][(age - 1).min(2)];
            for i in 0..count {
                let k = key(seed + parent * 613, i + 40 * age);
                let Limb {
                    points: line,
                    share,
                    near,
                    ..
                } = &all[parent];
                let (share, near) = (*share, *near);
                if line.len() < 5 {
                    continue;
                }
                // Spread along the way at an uneven pace. None starts close to the end, where they
                // would only tangle.
                let spot = (i as f32 + 0.15 + 0.8 * rand(k)) / count as f32;
                let spot = 0.05 + 0.75 * spot.powf(0.8 + 0.5 * rand(seed + parent));
                let j = (spot * (line.len() - 1) as f32) as usize;
                let (root, last) = (line[j], line[line.len() - 1]);
                let way = (last - root).normalize_or(line[line.len() - 1] - line[0]);
                // Forks lean to both sides of the bolt, thinner ones on away from it.
                let side = if (i + usize::from(rand(seed + parent * 3) > 0.5)) % 2 == 0 {
                    1.
                } else {
                    -1.
                };
                let turn = (0.42 + 0.55 * rand(k + 1)) * side;
                let d = Quat::from_axis_angle(eye, turn) * way + eye * (1.3 * (rand(k + 3) - 0.5));
                let d = d.normalize_or(way);
                let long = reach
                    * 0.46f32.powi(age as i32 - 1)
                    * if age == 1 && (2..4).contains(&i) {
                        0.80 + 0.35 * rand(k + 4)
                    } else {
                        0.22 + 0.95 * rand(k + 4).powi(2)
                    }
                    * (1.1 - 0.6 * spot);
                // Whatever would run into the floor ends before it.
                let room = if d.y < -0.01 {
                    (root.y - floor).max(0.02) / -d.y
                } else {
                    long
                };
                if room < 0.3 * long {
                    continue;
                }
                let tip = root + d * long.min(room);
                let mut twig = crack(root, tip, eye, 0.23, k + 5, k + 6);
                for p in &mut twig {
                    p.y = p.y.max(floor);
                }
                all.push(Limb {
                    points: twig,
                    share: share * (0.32 + 0.24 * rand(k + 7)) * (1. + 0.5 * d.dot(eye)).min(1.15),
                    near: near * (1. + 0.45 * d.dot(eye)).clamp(0.55, 1.2),
                    age,
                });
            }
        }
        from = end;
    }
    all
}

impl Frame {
    pub(super) fn wire(&mut self, points: &[Vec3], w: Wire) {
        self.pieces(Show::Bolt, points, w);
    }
    /// A burnt line on the ground. `lit` is its heat: 1 white, a half orange, 0 black.
    pub(super) fn scar(
        &mut self,
        points: &[Vec3],
        wide: f32,
        tip: f32,
        heat: f32,
        cover: f32,
        key: usize,
    ) {
        let from = self.plumes.len();
        self.pieces(
            Show::Scar,
            points,
            Wire {
                wide,
                tip,
                lit: heat,
                glow: 0.02,
                gone: 0.,
                key,
            },
        );
        for p in &mut self.plumes[from..] {
            (p.cover, p.deep) = (cover, -0.5);
        }
    }
    fn pieces(&mut self, show: Show, points: &[Vec3], w: Wire) {
        if points.len() < 2 || w.lit < 0.01 && show == Show::Bolt || w.gone >= 1. {
            return;
        }
        let last = points.len() - 1;
        let thick = |i: usize| {
            let u = i as f32 / last as f32;
            // Uneven, as if some stretches carried more.
            let slow = 0.72 + 0.50 * rand(w.key + i / 9 * 29);
            (w.wide + (w.tip - w.wide) * u)
                * slow
                * (0.74 + 0.60 * rand(w.key + i / 2 * 13).powi(2))
        };
        // On the main path of a stroke a few hard kinks burn brightest, and some stretches are dimmer.
        let main = show == Show::Bolt && w.lit > 0.88;
        let knot = |i: usize| {
            main && i > 0 && i < last && rand(w.key + i * 17) < 0.30 && {
                let (a, b) = (points[i] - points[i - 1], points[i + 1] - points[i]);
                a.angle_between(b) > 0.75
            }
        };
        // White wires need a dark edge on snow and sand.
        let pale = 1. - smooth(3. * self.dim(flat(points[last])) - 0.3);
        let mut run = 0.;
        for i in 0..last {
            let (a, b) = (points[i], points[i + 1]);
            let at = (a + b) * 0.5;
            let mut p = Plume::new(
                show,
                0,
                at,
                (b - a) * 0.5,
                points[i.saturating_sub(1)] - at,
                0.,
            );
            p.tint = points[(i + 2).min(last)] - at;
            (p.age, p.worn) = (thick(i), thick(i + 1));
            (p.lit, p.heat, p.open, p.deep) = (w.lit, w.glow * (1. + 0.35 * pale), w.gone, 0.);
            if main {
                p.lit *= 0.80 + 0.28 * rand(w.key + 5 + i / 5 * 41);
                if knot(i) || knot(i + 1) {
                    p.lit = 1.7;
                    p.age *= if knot(i) { 1.6 } else { 1. };
                    p.worn *= if knot(i + 1) { 1.6 } else { 1. };
                }
            }
            p.seed = pale;
            let next = run + a.distance(b);
            p.hollow = vec3(run, next, rand(w.key) * 90.);
            run = next;
            self.gas(p);
        }
    }
    /// A way with all its forks. Each generation is dimmer by `fall`.
    pub(super) fn tree(&mut self, limbs: &[Limb], w: Wire, fall: f32) {
        for (i, limb) in limbs.iter().enumerate() {
            let fork = limb.age > 0;
            let w = Wire {
                wide: w.wide * limb.share,
                tip: if fork { 0.0012 } else { w.tip },
                lit: w.lit
                    * [1., 0.62, 0.44, 0.34][limb.age.min(3)]
                    * limb.near
                    * fall.powi(limb.age as i32),
                glow: w.glow * limb.share.powf(0.45),
                gone: w.gone,
                key: w.key + i * 97,
            };
            self.wire(&limb.points, w);
        }
    }
    /// A small arc from `a` to `b` that bows out by `bow`.
    pub(super) fn arc(&mut self, a: Vec3, b: Vec3, bow: Vec3, wide: f32, lit: f32, key: usize) {
        let m = a.lerp(b, 0.35 + 0.3 * rand(key + 1)) + bow;
        let eye = self.cam.eye;
        let mut line = crack(a, m, eye, 0.24, key + 2, key + 3);
        line.extend(&crack(m, b, eye, 0.24, key + 4, key + 5)[1..]);
        let w = Wire {
            wide,
            tip: 0.45 * wide,
            lit,
            glow: 0.030 + 1.1 * wide,
            gone: 0.,
            key,
        };
        self.wire(&line, w);
    }
    /// One of many small things that come and go in jumps, `rate` of them a second in this place. While
    /// it lasts it holds still. Gives its key and its light. `rate` must not change while it runs.
    pub(super) fn beat(
        &self,
        i: usize,
        seed: usize,
        rate: f32,
        share: f32,
    ) -> Option<(usize, f32)> {
        turn_of(self.time * rate, i, seed, share)
    }
    /// Arcs that crawl over the outline of a body and jump to the ground beside it.
    pub(super) fn crawls(&mut self, middle: Vec3, bulk: f32, power: f32, seed: usize) {
        if power < 0.02 {
            return;
        }
        let (x, y, eye) = (self.cam.right, self.cam.up, self.cam.eye);
        let spot = |turn: f32, out: f32| {
            let d = circle(turn);
            middle + (x * (0.40 * d.x) + y * (0.82 * d.y)) * (out * bulk) + eye * (0.5 * bulk)
        };
        let n = 2 + (3.4 * power) as usize;
        for i in 0..n {
            let Some((k, a)) = self.beat(i, seed, 7.5, 0.62) else {
                continue;
            };
            let lit = 0.72 * a * power.sqrt();
            let turn = TAU * rand(k);
            let wide = 0.0055 + 0.006 * rand(k + 11).powi(2);
            if i == 0 {
                // From the lower body to the ground.
                let d = circle(turn) * (0.45 + 0.55 * rand(k + 12)) * bulk;
                let foot = pos(flat(middle) + d, 0.04);
                let from = spot(-TAU * (0.12 + 0.26 * rand(k + 13)), 0.85);
                self.arc(from, foot, pos(d, 0.) * 0.25, wide, lit, k);
                continue;
            }
            // Along the outline, or right across the body.
            let span = (0.5 + 1.1 * rand(k + 14)) * if rand(k + 15) > 0.5 { 1. } else { -1. };
            let (from, to) = (spot(turn, 0.98), spot(turn + span, 0.98));
            let bow = (from + to - 2. * middle) * 0.14 * rand(k + 16);
            let bow = if i % 3 == 2 { bow * -4. } else { bow };
            self.arc(from, to, bow - eye * bow.dot(eye), wide, lit, k);
        }
    }
    /// Short torn wires that leap from a place where a bolt bites, turned toward `out`.
    pub(super) fn spikes(
        &mut self,
        at: Vec3,
        out: Vec3,
        size: f32,
        n: usize,
        lit: f32,
        seed: usize,
    ) {
        let (x, y) = (self.cam.right, self.cam.up);
        for i in 0..n {
            let k = key(seed, i);
            let d = circle(TAU * (i as f32 * 0.618 + 0.35 * rand(k)));
            let d = (x * d.x + y * d.y + out * 0.6).normalize_or(out);
            let long = size * (0.25 + 0.75 * rand(k + 1).powi(2));
            let line = crack(at, at + d * long, self.cam.eye, 0.24, k + 2, k + 3);
            let wide = 0.010 * size.sqrt();
            let w = Wire {
                wide,
                tip: 0.001,
                lit,
                glow: 0.04,
                gone: 0.,
                key: k,
            };
            self.wire(&line, w);
        }
    }
    /// The way of an arc that runs over the ground from `from` by `d`.
    pub(super) fn creep(
        &self,
        from: Vec2,
        d: Vec2,
        rough: f32,
        seed: usize,
        fine: usize,
    ) -> Vec<Vec3> {
        let mut line = crack(pos(from, 0.), pos(from + d, 0.), UP, rough, seed, fine);
        for (i, p) in line.iter_mut().enumerate() {
            p.y = 0.045 + 0.03 * rand(seed + i);
        }
        line
    }
}

#[test]
fn a_way_has_kinks_at_every_scale_and_ends_where_it_should() {
    let (a, b) = (vec3(0., 1.3, 0.), vec3(6., 1.2, 1.));
    let eye = vec3(0., 0.8, 0.6);
    for seed in 0..40 {
        let way = crack(a, b, eye, 0.2, seed * 977, seed * 977 + 1);
        assert_eq!((way[0], way[way.len() - 1]), (a, b));
        assert!(way.len() > 40, "{}", way.len());
        let turns = way
            .windows(3)
            .map(|w| (w[1] - w[0]).angle_between(w[2] - w[1]));
        let sharp = turns.filter(|t| *t > 0.35).count();
        assert!(sharp * 3 > way.len(), "{sharp} of {}", way.len());
        // The same coarse way with other fine kinks stays close to it.
        let again = crack(a, b, eye, 0.2, seed * 977, seed * 977 + 500);
        assert_ne!(way, again);
        let near = |p: &Vec3| way.iter().any(|q| q.distance(*p) < 0.5);
        assert!(again.iter().all(near));
        let limbs = grow(way, eye, 6, 3, 2., 0.05, seed);
        assert!(limbs.len() > 10, "{}", limbs.len());
        let forks = limbs[1..].iter().flat_map(|l| &l.points);
        assert!(
            forks
                .into_iter()
                .all(|p| p.y >= 0.05
                    || p.y >= limbs[0].points.iter().map(|q| q.y).fold(9., f32::min))
        );
        assert!(limbs.iter().filter(|l| l.age == 3).all(|l| l.share < 0.30));
    }
}
