//! Burst: a few unequal bolts tear out of the body, through the air and over the ground, and earth
//! themselves at the true edge. Held, the same charge gathers between body and ground, lets go and rests.
use crate::{
    draw::*,
    plume::Show,
    sim::{
        BURST_RADIUS, DT, Effect,
        Kind::{Ward, Wave},
        Snapshot,
        Spell::Burst,
        rules, ward_hit,
    },
    spells::{
        air::Soil,
        balm::plots,
        beam::smooth,
        bolt::{Limb, Wire, crack, grow},
        held::{Hold, flicker},
        storm::{GLEAM, bounced, cast_seed, upto},
    },
};
use glam::{Vec2, Vec3, vec3, vec4};
use std::f32::consts::TAU;

/// The strokes of a Burst: tick and power. The first is whole when it hits.
const STROKES: [(f32, f32); 3] = [(4., 1.), (10., 0.62), (14., 0.42)];
/// Light of a stroke in the pictures after it.
const LEFT: [f32; 4] = [1., 0.85, 0.35, 0.08];

/// One discharge, as a picture shows it.
struct Tear<'a> {
    at: Vec2,
    /// The true radius, and the share of it that the front has reached.
    full: f32,
    ahead: f32,
    /// Ticks since it began.
    t: f32,
    power: f32,
    seed: usize,
    /// Wards of others stop it.
    limit: &'a dyn Fn(Vec2) -> f32,
}
/// A bolt through the air: its direction, weight, share of the radius and height.
struct Drive {
    turn: f32,
    weight: f32,
    far: f32,
    high: f32,
}
/// Three or four at uneven angles, the greatest first and by far the strongest. A weaker discharge has
/// one less.
fn drives(seed: usize, power: f32) -> Vec<Drive> {
    let n = if power > 0.8 { 3 } else { 2 } + usize::from(rand(seed + 11) > 0.5);
    let gap = |i: usize| 0.35 + 1.3 * rand(seed + 20 + i);
    let whole: f32 = (0..n).map(gap).sum();
    let mut turn = TAU * rand(seed + 12);
    let mut all: Vec<_> = (0..n)
        .map(|i| {
            turn += TAU * gap(i) / whole;
            (rand(seed + 40 + i), turn)
        })
        .collect();
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    let drive = |(i, (_, turn)): (usize, (f32, f32))| Drive {
        turn,
        weight: [1., 0.50, 0.34, 0.24][i],
        far: if i == 0 {
            // Its spikes stand on the edge.
            0.97
        } else {
            0.83 + 0.14 * rand(seed + 60 + i)
        },
        high: if i == 0 { 1.5 } else { 0.5 } + 0.9 * rand(seed + 70 + i),
    };
    all.into_iter().enumerate().map(drive).collect()
}
/// Where the second bolt comes down on its way, as a share of it, before it leaps on.
const BOUNCE: f32 = 0.46;
/// Nothing leads past the true edge.
fn within(limbs: &mut [Limb], at: Vec2, full: f32) {
    for q in limbs.iter_mut().flat_map(|l| &mut l.points) {
        *q = pos(at + (flat(*q) - at).clamp_length_max(full), q.y);
    }
}
/// Light of a Burst after `t` ticks.
fn burst_light(t: f32) -> f32 {
    if t < STROKES[0].0 {
        return 0.22 + 0.10 * t;
    }
    STROKES
        .iter()
        .filter(|s| t >= s.0)
        .map(|s| s.1 * LEFT.get((t - s.0) as usize).copied().unwrap_or(0.))
        .sum()
}
/// Rank, two ends, color and radius.
pub(super) type Light = (u8, Vec2, Vec2, Vec3, f32);
/// Where its light falls, as `storm_lights` wants it.
pub(super) fn lights(v: Effect) -> Vec<Light> {
    let t = v.age / DT;
    let (weak, bold) = (1. - 0.4 * v.wane, v.size().sqrt());
    let light = burst_light(t) * weak;
    if light < 0.03 {
        return vec![];
    }
    let full = BURST_RADIUS * v.size();
    let first = &drives(cast_seed(v.a, v.born), weak)[0];
    let end = v.a + circle(first.turn) * (v.radius() * 0.92);
    vec![
        (1, v.a, v.a, GLEAM * (1.45 * light / bold), 0.95 * full),
        (
            2,
            v.a.lerp(end, 0.6),
            end,
            GLEAM * (1.1 * light),
            1.7 * bold,
        ),
    ]
}
/// How far a Burst throws the picture of somebody at `me`. Less than half of a Strike.
pub(super) fn kick(v: Effect, me: Vec2) -> f32 {
    let e = v.age / DT - STROKES[0].0;
    if e < 0. || v.wane > 0. {
        return 0.;
    }
    let near = 1. - smooth((v.a.distance(me) - 4.) / 8.);
    0.62 * near * (1. - e / 9.).max(0.)
}

impl Frame {
    fn wet_at(&self, p: Vec2) -> bool {
        self.grounds && self.depth(p) > 0. || Soil::at(self.base, p) == Soil::Water
    }

    pub(crate) fn lightning_burst(&mut self, v: Effect, state: &Snapshot) {
        let full = BURST_RADIUS * v.size();
        self.spare(state, v.a, v.lift, full, |_| v.age);
        let limit = |dir: Vec2| {
            let wards = state.effects.iter();
            wards
                .filter(|w| matches!(w.kind, Ward(_)) && w.owner != v.owner)
                .filter_map(|w| ward_hit(v.a, dir, v.lift, *w))
                .map(|(d, _)| d)
                .fold(f32::INFINITY, f32::min)
        };
        self.tear(&Tear {
            at: v.a,
            full,
            ahead: (v.radius() / full).min(1.),
            t: v.age / DT,
            power: 1.,
            seed: cast_seed(v.a, v.born),
            limit: &limit,
        });
    }

    /// Drops what the small wires drawn since `from` have beyond the true edge.
    fn trim(&mut self, from: usize, at: Vec2, full: f32) {
        let mut i = 0;
        self.plumes.retain(|p| {
            i += 1;
            let wire = p.show == Show::Bolt as u8 as f32;
            i <= from || !wire || flat(p.at).distance(at) < full + 0.12
        });
    }

    fn tear(&mut self, b: &Tear) {
        let start = self.plumes.len();
        let (at, full, t, seed) = (b.at, b.full, b.t, b.seed);
        let (eye, bold) = (self.cam.eye, (full / BURST_RADIUS).sqrt());
        let lamp = burst_light(t) * b.power;
        let fade = 1. - smooth((t - 24.) / 22.);
        // It breaks out of the chest and the shoulders.
        let source = |d: Vec2| {
            pos(
                at + d * 0.24,
                1.02 + 0.30 * rand(seed + (d.x * 90.) as i32 as usize % 97),
            )
        };
        for (i, d) in drives(seed, b.power).iter().enumerate() {
            let k = seed + 300 + i * 211;
            let dir = circle(d.turn);
            let far = (full * d.far).min((b.limit)(dir));
            let (from, foot) = (source(dir), at + dir * far);
            let side = pos(dir.perp(), 0.) * (0.8 * (rand(k) - 0.5));
            let top = from.lerp(pos(foot, 0.05), 0.30 + 0.25 * rand(k + 1)) + side;
            let top = top.with_y(d.high * (far / BURST_RADIUS).min(1.3));
            let way = |fine: usize| {
                if i == 1 {
                    // It touches the ground and leaps on, turned aside.
                    let mid = at + dir * (far * BOUNCE);
                    let top = pos(mid.lerp(foot, 0.45), 0.55 + 0.5 * rand(k + 7)) + side;
                    let stops = [from, pos(mid, 0.05), top, pos(foot, 0.05)];
                    let mut line = vec![from];
                    for (j, w) in stops.windows(2).enumerate() {
                        let q = k + 8 + j * 5;
                        line.extend(&crack(w[0], w[1], eye, 0.18, q, q + 1 + fine)[1..]);
                    }
                    return line;
                }
                let mut line = crack(from, top, eye, 0.17, k + 2, k + 3 + fine);
                line.extend(&crack(top, pos(foot, 0.05), eye, 0.18, k + 4, k + 5 + fine)[1..]);
                line
            };
            for (j, (start, power)) in STROKES.into_iter().enumerate() {
                let e = t - start;
                // Later strokes take fewer ways.
                if i >= [9, 2, 1][j] || e >= 7. || e < 0. && j > 0 {
                    continue;
                }
                let (lit, thin, gone) = match e.max(0.) as usize {
                    0 => (1., 1., 0.),
                    1 => (1., 0.86, 0.),
                    2 => (0.94, 0.44, 0.),
                    3 => (0.50, 0.20, 0.10),
                    _ => (0.42 - 0.05 * e, 0.12, 0.20 + 0.13 * (e - 3.)),
                };
                let share = power * b.power.sqrt();
                let wide = 0.060 * d.weight.powf(0.8) * share * bold * thin;
                let main = Wire {
                    wide,
                    tip: 0.55 * wide,
                    lit: lit * (0.80 + 0.20 * d.weight),
                    glow: 0.115 * d.weight.sqrt() * share.sqrt() * bold.sqrt() * thin.powf(0.4),
                    gone,
                    key: k + 701 * j,
                };
                let line = way(701 * j);
                if e < 0. {
                    // On its way out it is thinner, and only as far as the front.
                    let w = Wire {
                        wide: 0.62 * main.wide,
                        tip: 0.3 * main.wide,
                        ..main
                    };
                    self.wire(&upto(&line, (b.ahead / d.far).min(1.)), w);
                    continue;
                }
                if e >= 3. {
                    self.wire(&line, main);
                    continue;
                }
                if e < 2. && i < 2 {
                    self.haze(&line, 0.95 * bold, 0.55 * d.weight * share * thin);
                }
                let n = [6, 3, 2, 2][i];
                let mut limbs = grow(line, eye, n, 3, 1.25 * bold, 0.05, k + 31 + j);
                within(&mut limbs, at, full);
                self.tree(&limbs, main, 1.);
                let size = 0.46 * d.weight.sqrt() * share * bold;
                self.spikes(
                    pos(foot, 0.08),
                    pos(dir * -1.1, 1.1),
                    size,
                    6,
                    0.9,
                    k + 60 + e as usize * 13,
                );
                let hot = vec3(0.95, 1.25, 1.9);
                self.blush(pos(foot, 0.08), 0.20 * bold, hot, 0.55 * lit * share * thin);
            }
        }
        self.arcs_out(b, fade);
        self.earthed(b, fade);
        self.torn_ground(b, lamp.min(1.));
        // The body flares up at the start of each stroke, briefly.
        let chest = pos(at, 1.05);
        if t < 7. {
            let left = (1. - t / 7.) * b.power;
            self.spikes(
                chest,
                UP * 0.2,
                0.75 * bold,
                7,
                0.85,
                seed + 90 + t as usize * 17,
            );
            self.blush(chest, 0.42 * bold, GLEAM, 0.55 * left);
        }
        // What is left of the charge runs off at the feet.
        for i in 0..4 {
            let left = b.power * (1. - t / 22.);
            let Some((k, on)) = self.beat(i, seed + 150, 8., 0.7).filter(|_| left > 0.) else {
                continue;
            };
            let d = circle(TAU * rand(k));
            let from = at + d * (0.20 + 0.3 * rand(k + 1));
            self.nibbles(from, d, 0.75 * bold, 1, 0.75 * on * left.sqrt(), k + 2);
        }
        self.trim(start, at, full);
    }

    /// Thinner arcs that race over the ground. Their ways are burnt in.
    fn arcs_out(&mut self, b: &Tear, fade: f32) {
        let (at, full, t) = (b.at, b.full, b.t);
        let bold = (full / BURST_RADIUS).sqrt();
        let all = drives(b.seed, b.power);
        let n = if b.power > 0.8 { 7 } else { 5 };
        for i in 0..n {
            let k = b.seed + 2000 + i * 89;
            // Some start at the feet, the others where a bolt touches the ground, and go off aside.
            let feet = i % 2 == 0 && i < 5;
            let (turn, from) = if feet {
                let turn = TAU * (rand(b.seed + 3) + [0., 0.24, 0.57][i / 2] + 0.14 * rand(k));
                (turn, 0.25)
            } else {
                let d = &all[usize::from(i < 4)];
                let near = if i < 4 { BOUNCE * d.far } else { 0.70 };
                (d.turn, near * full)
            };
            let from = at + circle(turn) * from.min((b.limit)(circle(turn)));
            let aside = if feet {
                0.
            } else {
                [0., 0.85, 0., -1.0, 0., 0.62, -0.45][i]
            };
            let dir = circle(turn + aside * (0.7 + 0.6 * rand(k + 9)));
            let share = [0.96, 0.97, 0.58, 0.90, 0.80, 0.98, 0.93][i];
            let far = (full * share).min((b.limit)(dir));
            let line = self.creep(from, at + dir * far - from, 0.24, k + 1, k + 2);
            let mut limbs = grow(line, UP, 3, 1 + i % 2, 0.34 * full, 0.03, k + 3);
            within(&mut limbs, at, full);
            for q in limbs.iter_mut().flat_map(|l| &mut l.points) {
                q.y = q.y.min(0.10);
            }
            let hit = at + dir * far;
            if fade > 0. && t >= 5. && !self.wet_at(hit) {
                for (j, limb) in limbs.iter().enumerate() {
                    let q = k + 31 + j;
                    let slow = (3. + 4. * limb.share) * (0.7 + 0.6 * rand(q));
                    let since = if t >= 10. && i < 2 { t - 10. } else { t - 5. };
                    let heat = 0.90 * b.power * (-since.max(0.) / slow).exp();
                    let wide = (0.026 * bold * b.power * limb.share).max(0.007);
                    self.scar(&limb.points, wide, 0.4 * wide, heat, 0.90 * fade, q);
                }
            }
            for (start, ways, power) in [(4., n, 1.), (10., 3, 0.6), (14., 1, 0.45)] {
                let e = t - start;
                if e >= 3. || i >= ways || e < 0. && (start > 4. || !feet) {
                    continue;
                }
                let thin = if e < 1. {
                    1.
                } else {
                    [1., 0.9, 0.5][e as usize]
                };
                let w = Wire {
                    wide: (0.012 + 0.010 * rand(k + 5)) * bold * power * thin,
                    tip: 0.004,
                    lit: 0.8,
                    glow: 0.052 * bold.sqrt(),
                    gone: 0.,
                    key: k + 7,
                };
                if e < 0. {
                    self.wire(&upto(&limbs[0].points, (b.ahead / share).min(1.)), w);
                } else {
                    self.tree(&limbs, w, 1.);
                }
            }
        }
    }

    /// Places near the true edge where small arcs jump down into the ground: in uneven groups, but on
    /// every side.
    fn earthed(&mut self, b: &Tear, fade: f32) {
        let bold = (b.full / BURST_RADIUS).sqrt();
        let groups = if b.power > 0.8 { 7 } else { 5 };
        for g in 0..groups {
            let q = b.seed + 5000 + g * 307;
            let middle = TAU * ((g as f32 + 0.8 * rand(q)) / groups as f32 + rand(b.seed + 8));
            for i in 0..1 + (2.6 * rand(q + 1)) as usize {
                let k = q + 10 + i * 61;
                let dir = circle(middle + 0.42 * (rand(k) - 0.5) * (1. + i as f32));
                let far = b.full * (0.88 + 0.11 * rand(k + 1));
                let e = b.t - 3.5 - 3. * rand(k + 2);
                if e < 0. || far > (b.limit)(dir) {
                    continue;
                }
                let foot = b.at + dir * far;
                let wet = self.wet_at(foot);
                if e < 3. {
                    let back = 0.35 + 0.65 * rand(k + 3);
                    let from = pos(foot - dir * back, 0.12 + 0.55 * rand(k + 4));
                    let side = pos(dir.perp(), 0.) * (0.3 * (rand(k + 5) - 0.5));
                    let wide = (0.007 + 0.007 * rand(k + 6)) * bold;
                    let lit = if e < 2. { 0.86 } else { 0.5 };
                    self.arc(from, pos(foot, 0.04), side + UP * 0.12, wide, lit, k + 7);
                    self.nibbles(foot, -dir, 0.5 * bold, 3, 0.7 * lit, k + 9);
                    self.blush(pos(foot, 0.08), 0.17 * bold, vec3(0.7, 1., 1.8), 0.9 * lit);
                }
                self.sparks(pos(foot, 0.07), pos(-dir, 0.), 6, 0.66, e * DT, k + 20);
                if !wet && fade > 0. {
                    let r = (0.11 + 0.09 * rand(k + 8)) * bold;
                    let dark = vec4(0.010, 0.007, 0.006, 0.75 * fade * smooth(e / 2.));
                    let phase = rand(k + 9) * 43.;
                    self.card(pos(foot, 0.014), Vec3::X * r, Vec3::Z * r, dark, 36., phase);
                    for j in 0..2 {
                        let to = circle(TAU * (rand(k + 8) + 0.45 * j as f32)) * r * 0.9;
                        let line = self.creep(foot, to, 0.25, k + 30 + j, k + 34 + j);
                        let heat = 1.05 * (-e / 7.).exp();
                        self.scar(&line, 0.012, 0.004, heat, 0.9 * fade, k + j);
                    }
                }
            }
        }
    }

    /// What the ground throws up as the front runs over it: grass that jumps up, crumbs, dust, or
    /// spray. More of it in some directions than in others.
    fn torn_ground(&mut self, b: &Tear, shine: f32) {
        let (at, full, t) = (b.at, b.full, b.t);
        let (bold, seed) = ((full / BURST_RADIUS).sqrt(), b.seed + 8000);
        let area = full / BURST_RADIUS;
        let lobe = |turn: f32| {
            let a = rand(seed + 1) * TAU;
            0.60 + 0.40 * ((3. * turn + a).sin() * 0.6 + (5. * turn - 2. * a).sin() * 0.4)
        };
        // The tick at which the front stands there.
        let comes = |far: f32| 5. * (1. - (1. - far / full).max(0.).sqrt());
        let right = self.cam.right;
        let lamp = vec3(0.70, 0.78, 0.92);
        for i in 0..(120. * area * b.power) as usize {
            let k = seed + 100 + i * 43;
            let turn = TAU * rand(k);
            let far = full * (0.30 + 0.68 * rand(k + 1).sqrt());
            let e = t - comes(far) - 1.5 * rand(k + 2);
            let left = 1. - smooth((e - 7.) / (12. + 10. * rand(k + 3)));
            if e < 0. || left < 0.05 || rand(k + 4) > lobe(turn) + 0.15 {
                continue;
            }
            let d = circle(turn);
            let p = at + d * far;
            if far > (b.limit)(d) || !self.turf(p) {
                continue;
            }
            // Blown outward first, then upright and trembling, then down.
            let up = smooth(e / 2.) * left;
            let shake = ((t + 9. * rand(k + 5)) * 1.9).sin() * 0.035 * left;
            let lean = d * (0.16 * (1. - smooth(e / 6.)) + shake);
            let high = (0.20 + 0.26 * rand(k + 6)) * up;
            let across = right * (0.014 + 0.010 * rand(k + 7));
            let c = vec3(0.17, 0.27, 0.09).lerp(vec3(0.36, 0.52, 0.30), rand(k + 8));
            let c = c * (0.85 + 1.1 * shine);
            self.face(
                [
                    pos(p, 0.) - across,
                    pos(p + lean, high),
                    pos(p, 0.) + across,
                ],
                c,
                1.,
            );
        }
        for i in 0..(54. * area * b.power) as usize {
            let k = seed + 9000 + i * 67;
            let turn = TAU * rand(k);
            let far = full * (0.25 + 0.68 * rand(k + 1).sqrt());
            let age = (t - comes(far) - rand(k + 2)) * DT;
            let life = 0.34 + 0.40 * rand(k + 3);
            if !(0. ..life).contains(&age) || rand(k + 4) > lobe(turn) + 0.1 {
                continue;
            }
            let d = circle(turn);
            if far > (b.limit)(d) {
                continue;
            }
            let from = at + d * far;
            let room = (full - far) / life;
            let v = pos(
                d * (2.4 * rand(k + 5)).min(room),
                1.4 + 3.2 * rand(k + 6).powi(2),
            );
            if self.wet_at(from) {
                let q = pos(from, 0.04) + v * age - UP * (4.6 * age * age);
                if q.y > 0. {
                    let way = (v - UP * (9.2 * age)).clamp_length_max(4.) * 0.035;
                    let c = vec3(0.62, 0.86, 1.0) * (0.8 + 0.8 * shine);
                    self.flare(q, way, 0.014 + 0.022 * rand(k + 7).powi(2), c.extend(0.85));
                }
                continue;
            }
            let (q, _) = bounced(pos(from, 0.04), v, age);
            let r = (0.018 + 0.045 * rand(k + 7).powi(3)) * smooth((life - age) * 9.);
            let c = self.soil_thrown(from, false) * (0.8 + 0.8 * rand(k + 8));
            self.crumb(q, r, c.lerp(lamp, 0.25 * shine), k);
        }
        let run = 1. - (1. - (t / 8.).min(1.)).powf(3.);
        for i in 0..(46. * area * b.power) as usize {
            let k = seed + 20_000 + i * 71;
            let u = (t - 2.5 * rand(k)) / (18. + 24. * rand(k + 1));
            let turn = TAU * rand(k + 2);
            if !(0. ..1.).contains(&u) || rand(k + 6) > lobe(turn) + 0.1 {
                continue;
            }
            let d = circle(turn);
            let far = (full - 0.30) * (0.35 + 0.65 * rand(k + 3).sqrt() * lobe(turn).max(0.5));
            if far > (b.limit)(d) {
                continue;
            }
            let p = at + d * (far * (0.25 + 0.75 * run));
            let high = 0.08 + (0.08 + 0.34 * rand(k + 4).powi(2)) * (0.3 + 0.7 * u);
            let half = (0.20 + 0.24 * rand(k + 5)) * bold * (0.6 + 0.6 * run + 0.6 * u);
            let earth = self.soil_thrown(p, self.wet_at(p)) * 1.5;
            let show = 0.34 * b.power.sqrt() * smooth(0.6 * t) * (1. - smooth(1.3 * u - 0.3));
            let c = earth.lerp(lamp, 0.45 * shine);
            self.dust(pos(p, high), pos(d, 0.) * (1. - run), half, c, show, k);
        }
    }

    /// Whoever a Burst reaches gets a stroke of their own.
    pub(crate) fn burst_target(&mut self, v: Effect, state: &Snapshot) {
        let mut waves = state.effects.iter();
        let same = |w: &&Effect| w.kind == Wave(Burst) && (w.owner, w.born) == (v.owner, v.born);
        let Some(&wave) = waves.find(same) else {
            return;
        };
        let e = v.age / DT;
        let weak = 1. - 0.4 * v.wane;
        let seed = cast_seed(v.a, wave.born) + 17;
        let bold = v.size().sqrt();
        let eye = self.cam.eye;
        let body = state
            .actors
            .iter()
            .find(|p| p.at.distance(v.a) < 0.3 && (p.lift - v.lift).abs() < 1.)
            .map(|p| (pos(p.at, p.waist() + self.rise(p.at, p.lift)), p.bulk()));
        let tip = pos(v.a, self.chest(v.a, 1.15));
        let out = (v.a - wave.a).normalize_or(Vec2::X);
        let from = pos(wave.a + out * 0.24, 1.15);
        let end = tip - pos(out, 0.) * 0.22;
        // It strikes with the wave and once more, weaker.
        for (j, start, power) in [(0, 0., 1.), (1, 5., 0.6)] {
            let now = e - start;
            if !(0. ..5.).contains(&now) {
                continue;
            }
            let thin = [1., 0.86, 0.42, 0.18, 0.12][now as usize];
            let lit = [1., 1., 0.92, 0.48, 0.3][now as usize];
            let k = seed + 701 * j;
            let line = crack(from, end, eye, 0.17, seed + 2, k + 3);
            let wide = 0.032 * power * weak * bold * thin;
            let w = Wire {
                wide,
                tip: 0.8 * wide,
                lit,
                glow: 0.070 * bold * thin.powf(0.4),
                gone: if now < 3. { 0. } else { 0.15 * (now - 2.) },
                key: k,
            };
            if now < 3. {
                let limbs = grow(line, eye, 3, 2, 0.85, 0.05, k + 4);
                self.tree(&limbs, w, 1.);
                let q = k + 50 + now as usize * 13;
                self.spikes(end, pos(-out, 0.4), 0.55 * bold * power, 7, 0.95, q);
                self.blush(end, 0.20 * bold, vec3(0.95, 1.25, 1.9), 0.7 * power * thin);
            } else {
                self.wire(&line, w);
            }
        }
        let left = (1. - e / 19.).max(0.) * weak;
        let (middle, bulk) = body.unwrap_or((tip, 1.));
        self.crawls(middle, bulk, left, seed + 3);
        self.sparks(end, pos(-out, 0.), 14, 0.72 * bold, v.age, seed + 400);
    }

    /// Charge between a body and the ground. It is nearly dark after each discharge, then small arcs come
    /// at any place and moment, more and larger, and what lies on the ground lifts off, until it lets go.
    pub(super) fn storm_field(&mut self, h: &Hold, state: &Snapshot) {
        let (r, start) = (h.reach, self.plumes.len());
        let bold = (r / (BURST_RADIUS * rules::ECHO_SIZE)).sqrt();
        // It goes out in jumps, not in a smooth fade.
        let dying = if h.gone > 0. {
            let beat = rand(h.seed + (h.gone * 7.) as usize * 13);
            (1. - h.gone).powf(0.7) * (0.45 + 0.55 * beat)
        } else {
            1.
        };
        let a = h.amount * dying;
        let echo = rules::ECHO_TICKS as f32;
        let fill = h.on.rem_euclid(echo) / echo;
        // The first quarter is rest.
        let press = smooth((fill - 0.22) / 0.78);
        let tense = a * press;
        self.spare(state, h.at, h.f.lift, r, |_| 1.);
        let flick = 0.45 + 0.55 * rand(h.seed + (h.on / 3.) as usize * 29);
        let light = GLEAM * ((0.03 * a + 0.34 * tense * tense * flick) * self.dim(h.at).sqrt());
        self.glow(h.at, h.at, light, 0.62 * r);
        // Discharges take turns. Most are small, one in a while is large.
        for i in 0..8 + 2 * h.level {
            let Some((k, on)) = self.beat(i, h.seed + 500, 5.5, 0.55) else {
                continue;
            };
            if rand(k + 9) > 0.10 + 0.85 * press {
                continue;
            }
            let (kind, d) = (rand(k + 1), circle(TAU * rand(k + 2)));
            let lit = (0.62 + 0.30 * press) * on * a.sqrt();
            let size = rand(k + 3).powi(2);
            if kind > 0.45 {
                // From the body to the ground, farther as it fills.
                let far = r * (0.24 + 0.22 * rand(k + 4) + 0.45 * press * size);
                let from = pos(h.at + d * 0.26, 0.45 + 0.85 * rand(k + 5));
                let foot = h.at + d.rotate(circle(0.8 * (rand(k + 6) - 0.5))) * far;
                let bow =
                    UP * (0.30 * rand(k + 7)) + pos(d.perp(), 0.) * (0.4 * (rand(k + 8) - 0.5));
                let wide = (0.007 + 0.013 * size) * bold * (0.6 + 0.5 * press);
                let middle = from.lerp(pos(foot, 0.04), 0.35 + 0.3 * rand(k + 11)) + bow;
                let eye = self.cam.eye;
                let mut line = crack(from, middle, eye, 0.24, k + 12, k + 13);
                line.extend(&crack(middle, pos(foot, 0.04), eye, 0.24, k + 14, k + 15)[1..]);
                let n = 1 + (3. * size) as usize;
                let mut limbs = grow(line, eye, n, 2, 0.5 * far, 0.05, k + 16);
                within(&mut limbs, h.at, r);
                let w = Wire {
                    wide,
                    tip: 0.45 * wide,
                    lit,
                    glow: 0.030 + 1.1 * wide,
                    gone: 0.,
                    key: k + 10,
                };
                self.tree(&limbs, w, 1.);
                self.nibbles(
                    foot,
                    if far > r - 0.6 { -d } else { d },
                    0.5 * bold,
                    2 + (2. * size) as usize,
                    0.75 * lit,
                    k + 30,
                );
                self.blush(pos(foot, 0.07), 0.13 * bold, vec3(0.7, 1., 1.8), 0.6 * lit);
                if size > 0.4 {
                    self.glow(foot, foot, GLEAM * (0.55 * lit * self.dim(foot)), 1.0);
                }
            } else {
                // Over the ground, somewhere between the body and the edge.
                let from = h.at + d * (r * (0.30 + 0.62 * rand(k + 4)));
                let way = circle(TAU * rand(k + 5)) * ((0.30 + 0.55 * rand(k + 6)) * bold);
                let to = h.at + (from + way - h.at).clamp_length_max(r - 0.06);
                let line = self.creep(from, to - from, 0.34, k + 30, k + 31);
                let mut limbs = grow(line, UP, 3, 2, 0.7 * (to - from).length(), 0.03, k + 32);
                within(&mut limbs, h.at, r);
                let w = Wire {
                    wide: 0.008,
                    tip: 0.001,
                    lit: 0.85 * lit,
                    glow: 0.034,
                    gone: 0.,
                    key: k + 33,
                };
                self.tree(&limbs, w, 1.);
                if kind < 0.22 {
                    let high = 0.16 + 0.42 * rand(k + 7) * press;
                    self.answer(pos(from, 0.03), high, 0.8 * lit, press, k + 40);
                }
            }
        }
        self.rim(h, bold, a);
        self.trim(start, h.at, r);
        self.hanging(h, tense);
        if let Some((at, run, age)) = h.wave {
            self.tear(&Tear {
                at,
                full: r,
                ahead: (run / r).min(1.),
                t: age / DT,
                power: 0.70 * a.max(0.3),
                seed: h.wave_seed,
                limit: &|_| f32::INFINITY,
            });
        }
        for &(side, age) in &h.f.hits {
            let age = self.ticks(age);
            let s = flicker(age, h.seed) * a;
            let p = h.at + side * (r - 0.1);
            if s > 0.05 {
                let k = h.seed + 77 + (age / 2.) as usize * 13;
                self.spikes(pos(p, 0.55), pos(side, 0.3), 0.6, 6, 0.9 * s.sqrt(), k);
                self.nibbles(p, -side, 0.6, 3, 0.8 * s.sqrt(), k + 9);
                self.glow(p, p, GLEAM * (0.8 * s * self.dim(p)), 1.2);
            }
            self.sparks(pos(p, 0.5), pos(side, 0.), 8, 0.6, age * DT, h.seed + 90);
        }
    }
    /// How far it reaches, told by small arcs that run a piece along the edge and die. They start in
    /// uneven places, yet within half a second they have been everywhere.
    fn rim(&mut self, h: &Hold, bold: f32, a: f32) {
        const RATE: f32 = 4.6;
        const RUNS: usize = 8;
        if a < 0.05 {
            return;
        }
        for i in 0..RUNS {
            // They start one after another.
            let clock = self.time * RATE + i as f32 / RUNS as f32 + 0.2 * rand(h.seed + i);
            let (turn, t) = (clock.floor() as usize, clock.fract());
            let k = h.seed + 7000 + (turn % 9973) * 311 + i * 37;
            // The golden cut leaves no place out for long and repeats nothing.
            let place = (turn % 9973 * RUNS + i) as f32 * 0.618_034;
            let angle = TAU * (place.fract() + 0.05 * (rand(k) - 0.5));
            let long = (0.45 + 1.5 * rand(k + 1).powf(1.6)) * bold;
            let span = long / h.reach * if rand(k + 2) > 0.5 { 1. } else { -1. };
            // The head runs ahead, the tail follows, and it stops for a moment on the way.
            let head = smooth(t / 0.42);
            let tail = smooth((t - 0.34) / 0.52);
            if head - tail < 0.04 {
                continue;
            }
            let n = 4 + (long / 0.13) as usize;
            let spot = |j: usize| {
                let u = j as f32 / n as f32;
                let dip = 0.05 + 0.26 * rand(k + 20 + j) * rand(k + 3) + 0.10 * rand(k + 60 + j);
                let d = circle(angle + span * (u + 0.35 / n as f32 * (rand(k + 90 + j) - 0.5)));
                let high = 0.035 + 0.10 * rand(k + 120 + j).powi(3);
                pos(h.at + d * (h.reach - dip), high)
            };
            let (from, to) = (
                (tail * n as f32) as usize,
                (head * n as f32).ceil() as usize,
            );
            let line: Vec<_> = (from..=to.min(n)).map(spot).collect();
            if line.len() < 3 {
                continue;
            }
            // Its light jumps like the light of any bolt.
            let jump = 0.62 + 0.38 * rand(k + 5 + (t * 6.) as usize);
            let lit = (0.72 + 0.28 * rand(k + 4)) * jump * a.sqrt();
            let tip = *line.last().unwrap();
            let mut limbs = grow(line, UP, 2, 1, 0.35 * long, 0.03, k + 160);
            within(&mut limbs, h.at, h.reach);
            let w = Wire {
                wide: 0.0085 * bold,
                tip: 0.004,
                lit,
                glow: 0.045,
                gone: 0.,
                key: k + 200,
            };
            self.tree(&limbs, w, 1.);
            self.blush(
                tip.with_y(0.06),
                0.11 * bold,
                vec3(0.7, 1., 1.8),
                0.55 * lit,
            );
        }
    }
    /// Grass that stands on end and crumbs that hang over the ground in uneven patches, as far as it
    /// reaches. They belong to their places, whoever walks through.
    fn hanging(&mut self, h: &Hold, tense: f32) {
        if tense < 0.03 {
            return;
        }
        let (time, right) = (self.time, self.cam.right);
        for (p, k) in plots(h.at, h.reach - 0.05, 0.36) {
            let wide = (p / 1.1).floor();
            let patch = (wide.x as i32 * 61 + wide.y as i32 * 173).rem_euclid(9973) as usize * 7;
            let up = smooth(1.5 * tense - 0.45 * rand(k + 3) - 0.35 * rand(patch));
            if up < 0.12 || rand(k + 4) > 0.25 + 0.65 * rand(patch + 1) {
                continue;
            }
            let t = time * (31. + 19. * rand(k + 5)) + 6. * rand(k);
            let shake = Vec2::new(t.sin(), (1.3 * t).cos()) * (0.018 * tense);
            if self.turf(p) {
                let tip = pos(p + shake, (0.16 + 0.24 * rand(k + 6)) * up);
                let across = right * (0.013 + 0.008 * rand(k + 7));
                let c = vec3(0.17, 0.27, 0.09).lerp(vec3(0.36, 0.52, 0.30), rand(k + 8));
                self.face(
                    [pos(p, 0.) - across, tip, pos(p, 0.) + across],
                    c * (0.9 + 0.6 * tense),
                    1.,
                );
            }
            if rand(k + 9) < 0.20 {
                let high = (0.10 + 0.55 * rand(k + 10).powf(1.4)) * up;
                let q = pos(p + shake * 0.6, 0.03 + high);
                if self.wet_at(p) {
                    let c = vec4(0.62, 0.86, 1.05, 0.7 * up);
                    self.flare(q, UP * 0.04, 0.012 + 0.014 * rand(k + 11), c);
                } else {
                    let r = (0.014 + 0.030 * rand(k + 11).powi(3)) * up;
                    self.crumb(q, r, self.loose(p), k);
                }
            }
        }
    }
}
