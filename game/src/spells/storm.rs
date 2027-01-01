//! Lightning: Chain, Strike and its warning, made of the wires of `bolt.rs`. Burst lives in `burst.rs`.
use crate::{
    draw::*,
    plume::{Plume, SMOKE, Show},
    sim::{
        DT, Discharge, Effect,
        Kind::Wave,
        STRIKE_RADIUS, Snapshot,
        Spell::{Burst, Strike},
        size,
    },
    spells::{
        air::Soil,
        beam::smooth,
        bolt::{Wire, crack, grow, turn_of},
        burst,
    },
    terrain::{Area, TERRAIN},
};
use glam::{Vec2, Vec3, vec2, vec3, vec4};
use std::f32::consts::TAU;

/// What electricity throws on its surroundings.
pub(super) const GLEAM: Vec3 = vec3(0.36, 0.64, 1.25);
/// Marks a piece that takes the colors of lightning.
const VOLTS: f32 = 2.;
/// The part of a path up to a share of its joints.
pub(super) fn upto(points: &[Vec3], share: f32) -> Vec<Vec3> {
    let far = share.clamp(0., 1.) * (points.len() - 1) as f32;
    let i = (far as usize).min(points.len() - 2);
    let mut part = points[..=i].to_vec();
    part.push(points[i].lerp(points[i + 1], far - i as f32));
    part
}
/// What a discharge of Chain shows in one tick.
struct Surge {
    /// Light and width of the main path, light on the surroundings, and how many forks it has.
    lit: f32,
    wide: f32,
    light: f32,
    forks: usize,
}
fn chain_seed(arc: &Discharge) -> usize {
    317 + arc.ray.owner * 541 + arc.ray.hop * 83 + arc.start as usize % 3203 * 157
}
/// Ticks by which a hop lights up after the hand.
fn hop_delay(arc: &Discharge) -> f32 {
    (arc.ray.hop as f32).min(arc.duration as f32 - 2.).max(0.)
}
/// `e` counts the ticks since it lit up. One discharge in a few is a violent one, never more than three
/// a second: a peak, a thin line, a second stroke. The others are weaker, and some hardly fork.
fn surge(arc: &Discharge, e: f32) -> Surge {
    let violent = (arc.start as usize + arc.ray.owner * 7) % 24 < 3;
    let plain = rand(chain_seed(arc) - arc.ray.hop * 83 + 5) < 0.55;
    let (lit, wide, light, forks) = if e >= arc.duration as f32 - hop_delay(arc) - 1. {
        (0.50, 0.24, 0.09, 0)
    } else {
        match (violent, plain, e as usize) {
            (true, _, 0) => (1., 1.20, 1.25, 9),
            (true, _, 1) => (1., 0.95, 0.90, 9),
            (true, _, 2) => (0.62, 0.32, 0.20, 0),
            (true, _, 3) => (1., 0.80, 0.70, 5),
            (true, ..) => (0.9, 0.45, 0.35, 3),
            (_, true, 0) => (1., 0.78, 0.55, 6),
            (_, true, 1) => (0.92, 0.52, 0.38, 6),
            (_, true, 2) => (0.62, 0.28, 0.15, 0),
            (_, true, _) => (1., 0.60, 0.45, 3),
            (_, _, 0) => (0.95, 0.52, 0.36, 3),
            (_, _, 1) => (0.74, 0.34, 0.20, 2),
            _ => (0.58, 0.26, 0.12, 0),
        }
    };
    let first = 0.84f32.powi(arc.ray.hop as i32);
    Surge {
        lit,
        wide: wide * first.sqrt(),
        light: light * first,
        forks,
    }
}
/// Light of the strokes of a Strike, `t` ticks after it fell.
fn stroke_light(t: f32) -> f32 {
    STROKES
        .iter()
        .map(|&(start, power, _)| {
            let e = t - start;
            let left = [1., 0.85, 0.35, 0.08];
            if e < 0. {
                0.
            } else {
                power * left.get(e as usize).copied().unwrap_or(0.)
            }
        })
        .sum()
}
/// The strokes of a Strike: tick, power and half the width of the trunk.
const STROKES: [(f32, f32, f32); 3] = [(0., 1., 0.066), (5., 0.62, 0.036), (9., 0.44, 0.024)];
/// Every cast has its own bolt, and its warning already feels along the same way.
pub(super) fn cast_seed(at: Vec2, born: u32) -> usize {
    let place = |v: f32| (v * 16.).round().rem_euclid(8191.) as usize;
    (place(at.x) * 31 + place(at.y) * 17 + born as usize % 8191 * 613) % 1_000_003
}
/// Seconds into the present turn of something that starts again and again.
fn clock_of(time: f32, turn: f32) -> f32 {
    time.rem_euclid(turn)
}
/// Where a molten drop is that falls and bounces twice, and how fast it moves.
pub(super) fn bounced(from: Vec3, v: Vec3, age: f32) -> (Vec3, Vec3) {
    const REST: f32 = 0.03;
    let (mut p, mut v, mut t) = (from, v, age);
    for _ in 0..3 {
        let fall = (v.y + (v.y * v.y + 18.4 * (p.y - REST).max(0.)).sqrt()) / 9.2;
        if t < fall {
            let at = p + v * t - UP * (4.6 * t * t);
            return (at, v - UP * (9.2 * t));
        }
        p = vec3(p.x + v.x * fall, REST, p.z + v.z * fall);
        v = vec3(v.x * 0.5, (9.2 * fall - v.y) * 0.38, v.z * 0.5);
        t -= fall;
    }
    (p, Vec3::ZERO)
}

impl Frame {
    /// The color of what a stroke throws up at a place.
    pub(crate) fn ground_tint(&self, p: Vec2) -> Vec3 {
        let soil = Soil::at(self.base, p);
        if self.world.wide && soil != Soil::Water {
            match TERRAIN.area(p) {
                Area::Tundra => return vec3(0.80, 0.86, 0.96),
                Area::Beach | Area::Desert => return vec3(0.86, 0.72, 0.54),
                Area::Waste => return vec3(0.34, 0.26, 0.24),
                _ => {}
            }
        }
        soil.tint()
    }
    /// How much of a flash the ground there can take. Snow and sand would turn white.
    pub(super) fn dim(&self, at: Vec2) -> f32 {
        if self.grounds && self.depth(at) > 0. {
            // Water throws it back over the whole pond.
            return 0.42;
        }
        if !self.world.wide {
            return 1.;
        }
        match TERRAIN.area(at) {
            Area::Tundra => 0.13,
            Area::Beach => 0.17,
            Area::Desert => 0.22,
            Area::Meadows | Area::Road => 0.34,
            _ => 0.85,
        }
    }
    pub(super) fn flash(&mut self, a: Vec2, b: Vec2, color: Vec3, r: f32) {
        self.glow(a, b, color * self.dim(b), r);
    }
    /// A molten drop. It leaves blue-white, falls, bounces and cools to a dull red.
    fn molten(&mut self, from: Vec3, v: Vec3, age: f32, life: f32, size: f32) {
        let t = age / life;
        if !(0. ..1.).contains(&t) {
            return;
        }
        let (p, now) = bounced(from, v, age);
        let eye = self.cam.eye;
        let now = now - eye * now.dot(eye);
        let way = now.normalize_or(self.cam.up);
        let size = size * (1. - 0.5 * t);
        let long = (now.length() * 0.014).clamp(size * 1.2, 0.30);
        let (x, y) = (way * long, eye.cross(way) * size);
        let mut s = Plume::new(Show::Drop, 0, p - way * (long * 0.8), x, y, 0.);
        (s.heat, s.cover, s.deep, s.lit) = (1.75 - 1.35 * t.sqrt(), 1. - t.powi(5), 0.06, VOLTS);
        self.gas(s);
    }
    /// Dust that is kicked up and runs outward. It takes the light of the stroke while `lit` lasts.
    fn kicks(&mut self, at: Vec2, n: usize, reach: f32, t: f32, life: f32, lit: f32, seed: usize) {
        for i in 0..n {
            let k = seed + i * 59;
            let u = t / (life * (0.6 + 0.4 * rand(k)));
            if !(0. ..1.).contains(&u) {
                continue;
            }
            let d = circle(TAU * (i as f32 * 0.618 + 0.3 * rand(k + 1)));
            let run = 1. - (1. - u).powi(3);
            let p = at + d * (reach * (0.2 + 0.8 * rand(k + 2)) * run);
            let tint = (self.ground_tint(p) * 0.75).lerp(vec3(0.62, 0.68, 0.80), 0.55 * lit);
            let r = (0.18 + 0.24 * rand(k + 3)) * reach.sqrt() * (0.6 + 0.9 * u);
            let show = 0.34 * smooth(7. * u) * (1. - smooth(1.25 * u - 0.25));
            let high = (0.15 + 0.55 * rand(k + 4)) * run * reach.sqrt();
            self.dust(pos(p, 0.10 + high), pos(d, 0.), r, tint, show, k);
        }
    }
    /// The light of all bolts. Only so many lights fit into a picture, so the strongest come first and
    /// bolts that are already spent give none.
    pub(crate) fn storm_lights(&mut self, state: &Snapshot) {
        let mut all: Vec<(usize, burst::Light)> = vec![];
        for v in &state.effects {
            let t = v.age / DT;
            if v.kind != crate::sim::Kind::Hit(Strike) || t >= 26. || self.covered(v.a, v.lift) {
                continue;
            }
            let small = if v.struck.is_some() { 0.6 } else { 1. };
            let (light, bold) = (stroke_light(t) * small, v.size().sqrt());
            let ember = vec3(0.5, 0.17, 0.05) * (0.32 * (1. - t / 26.).powi(2) * small);
            let foot = v.a - flat(self.cam.eye).normalize_or(Vec2::Y) * 0.34;
            if light > 0. {
                // More runes reach further, but do not light the whole picture.
                let color = GLEAM * (2.0 * light / bold);
                all.push((v.owner, (0, foot, foot, color, 5.0 * bold.sqrt())));
            }
            let rank = if light > 0. { 0 } else { 4 };
            let near = GLEAM * (0.55 * light) + ember;
            all.push((v.owner, (rank, foot, foot, near, 1.7 * bold)));
        }
        let waves = state.effects.iter();
        for v in waves.filter(|v| v.kind == Wave(Burst) && !self.covered(v.a, v.lift)) {
            all.extend(burst::lights(*v).into_iter().map(|l| (v.owner, l)));
        }
        for arc in &state.discharges {
            let v = &arc.ray;
            let e = self.ticks(state.tick - arc.start) - hop_delay(arc);
            let spent = self.ticks(state.tick - arc.last) > 0.;
            if spent || e < 0. || self.covered(v.a, v.lift) {
                continue;
            }
            let light = surge(arc, e).light;
            let wide = 2.6 * v.size().sqrt() * (0.75 + 0.35 * light);
            let root = v.hop == 0;
            let color = GLEAM * (2.0 * light);
            all.push((v.owner, (if root { 1 } else { 3 }, v.a, v.b, color, wide)));
            if v.power >= 1. {
                let color = GLEAM * (1.15 * light);
                all.push((v.owner, (if root { 2 } else { 4 }, v.b, v.b, color, 1.5)));
            }
        }
        all.sort_by_key(|(_, l)| l.0);
        for (owner, (_, a, b, color, r)) in all {
            self.by = owner;
            self.flash(a, b, color, r);
        }
    }
    /// Air that is lit by the main path of a stroke for a moment. It has no shape of its own.
    pub(super) fn haze(&mut self, points: &[Vec3], r: f32, power: f32) {
        let n = (points[0].distance(points[points.len() - 1]) / (0.62 * r)).ceil() as usize;
        for i in 0..=n {
            let p = upto(points, i as f32 / n.max(1) as f32);
            self.blush(p[p.len() - 1], r, vec3(0.055, 0.075, 0.30), power);
        }
    }
    /// How far a heavy hit near by throws the drawn picture, in metres to the right and up.
    pub(crate) fn jolt(&self, state: &Snapshot) -> Vec2 {
        if state.play.is_none() {
            return Vec2::ZERO;
        }
        let me = state.self_of(state.you()).at;
        let mut force = 0f32;
        for v in &state.effects {
            if v.kind == Wave(Burst) {
                force = force.max(burst::kick(*v, me));
            }
            if v.kind == crate::sim::Kind::Hit(Strike) {
                let near = 1. - smooth((v.a.distance(me) - 5.) / 13.);
                let left = |start: f32, long: f32| {
                    let e = v.age / DT - start;
                    if e < 0. { 0. } else { (1. - e / long).max(0.) }
                };
                let hit = (left(0., 13.) * v.size().sqrt().min(1.25)).max(0.5 * left(5., 8.));
                force = force.max(hit * near);
            }
        }
        force = force.max(super::gale::kick(state, me));
        if force <= 0. {
            return Vec2::ZERO;
        }
        let t = self.time * 60.;
        let way = vec2(
            (1.31 * t).sin() + (0.73 * t + 1.).sin(),
            (1.13 * t + 2.).sin() + (0.67 * t).cos(),
        );
        way * (0.085 * force.min(1.).powi(2))
    }
    /// One hop of Chain: a wire that jumps to a new way with every discharge.
    pub(crate) fn lightning_chain(&mut self, arc: Discharge, state: &Snapshot) {
        let v = arc.ray;
        let (s, root, eye) = (v.size().sqrt(), v.hop == 0, self.cam.eye);
        let held = root && state.tick == arc.last && self.posed(v.owner);
        let a = if held && state.play.is_some() {
            self.hands[v.owner][v.hand]
        } else {
            pos(v.a, self.chest(v.a, if root { 1.34 } else { 1.28 }))
        };
        let b = pos(v.b, self.chest(v.b, 1.22));
        let length = a.distance(b);
        // The hops light up one after the other.
        let e = self.ticks(state.tick - arc.start) - hop_delay(&arc);
        if length < 0.001 || e < 0. {
            return;
        }
        let seed = chain_seed(&arc);
        let retired = self.ticks(state.tick - arc.last);
        let now = surge(&arc, e);
        let missed = v.power < 1.;
        let (lit, wide) = if retired > 0. {
            (0.42 * (1. - retired / 6.).max(0.), 0.20)
        } else {
            (now.lit, now.wide)
        };
        let dir = (b - a) / length;
        let side = UP.cross(dir).normalize_or_zero();
        let extent = length.min(6.3);
        // It bites the target now here, now there.
        let bite = {
            let k = seed + e as usize / 2 * 401;
            self.cam.right * (0.34 * (rand(k + 61) - 0.5)) + UP * (0.75 * (rand(k + 62) - 0.55))
        };
        let end = if missed {
            a.lerp(b, 0.48 + rand(seed + 39) * 0.52) + side * (rand(seed + 71) - 0.5) * 1.7
        } else {
            b - dir * 0.20 + bite
        };
        let ground = |line: &mut Vec<Vec3>| {
            for p in line {
                p.y = p.y.max(0.07);
            }
        };
        let rough = 0.17 + 0.07 * rand(seed + 7);
        // The second stroke of a discharge takes nearly the same way.
        let fine = seed + if e >= 3. { 7 } else { 1 };
        let mut way = crack(a, end, eye, rough, seed, fine);
        ground(&mut way);
        let main = Wire {
            wide: 0.030 * s * wide,
            tip: if missed { 0.002 } else { 0.023 * s * wide },
            lit,
            glow: 0.060 * s * wide.powf(0.4),
            gone: if retired > 0. {
                0.20 + 0.12 * retired
            } else {
                0.
            },
            key: seed,
        };
        // Each extra rune adds a strand that parts from the bolt and rejoins it.
        for i in 1..usize::from(v.stack) {
            let k = seed + i * 977;
            let mut strand = crack(a, end, eye, 0.24, k, k + 1);
            ground(&mut strand);
            let w = Wire {
                wide: 0.55 * main.wide,
                tip: 0.55 * main.tip,
                lit: 0.8 * main.lit,
                key: k,
                ..main
            };
            self.wire(&strand, w);
        }
        let strong = retired == 0. && now.light > 0.3;
        if retired > 0. || now.forks == 0 {
            self.wire(&way, main);
        } else {
            // The forks feel for another way every two ticks, the bolt itself holds.
            let k = seed + e as usize / 2 * 3331;
            let more = if now.forks > 5 { 3 } else { 2 };
            let limbs = grow(way.clone(), eye, now.forks, more, 0.42 * extent, 0.05, k);
            self.tree(&limbs, main, 1.);
            if strong {
                self.haze(&way, 0.95 * s, 0.75 * now.light);
            }
        }
        self.chain_bites(&arc, &way, main, e, retired);
        if held {
            // Short arcs between the fingers.
            for i in 0..4 {
                let Some((k, on)) = self.beat(i, seed / 157 + 40, 11., 0.7) else {
                    continue;
                };
                let turn = circle(TAU * rand(k));
                let d = self.cam.right * turn.x + self.cam.up * turn.y;
                let (from, to) = (a - d * 0.05, a + d * (0.08 + 0.16 * rand(k + 11)));
                let bow = eye.cross(d) * (0.09 * (rand(k + 12) - 0.5));
                self.arc(from + eye * 0.08, to + eye * 0.08, bow, 0.006, 0.8 * on, k);
            }
        }
        if missed {
            return;
        }
        // Only the newest discharge of a hop feeds what goes on at the target.
        let newer = |o: &Discharge| {
            (o.ray.owner, o.ray.hop) == (v.owner, v.hop)
                && o.start > arc.start
                && self.ticks(state.tick - o.start) >= hop_delay(o)
        };
        let newest = !state.discharges.iter().any(newer);
        let left = (1. - retired / 6.).max(0.);
        let body = v.direct.and_then(|id| state.actors.get(id)).map(|p| {
            let up = p.waist() + self.rise(p.at, p.lift);
            (pos(p.at, up), p.bulk())
        });
        if retired == 0. {
            // The point where it burns, small and white, and torn wires round it.
            self.blush(
                end + eye * 0.2,
                0.17 * s,
                vec3(0.9, 1.3, 2.2),
                1.6 * lit * now.light.min(1.),
            );
        }
        if strong {
            let k = seed + 13 + e as usize * 7;
            let n = 3 + (5. * now.light) as usize;
            self.spikes(
                end + eye * 0.16,
                -dir,
                (0.40 + 0.35 * now.light) * s,
                n,
                0.85,
                k,
            );
        }
        if !newest {
            return;
        }
        if let Some((middle, bulk)) = body {
            self.crawls(middle, bulk, 0.95 * left * left, seed / 157 + 3);
        }
        // Molten drops spatter off in bursts, fall, bounce and cool.
        let home = v.owner * 541 + v.hop * 83;
        for i in 0..4 {
            const TURN: f32 = 0.62;
            let clock = self.time / TURN + 0.27 * i as f32 + 0.1 * rand(home + i);
            let k = home + i * 61 + (clock as usize % 512) * 271;
            let out = pos(circle(TAU * rand(k)), 0.) * 0.8 - dir * 1.1;
            for j in 0..9 {
                let q = k + 1000 + j * 37;
                let d = pos(circle(TAU * rand(q)), 0.) * 1.1 + out;
                let push = d * (0.4 + 1.7 * rand(q + 1)) + UP * (0.3 + 2.6 * rand(q + 2));
                let size = (0.017 + 0.032 * rand(q + 3).powi(3)) * left;
                let from = b - dir * 0.2 + UP * (0.7 * (rand(k + 4) - 0.6));
                let life = TURN * (0.55 + 0.45 * rand(q + 4));
                self.molten(from, push, clock.fract() * TURN, life, size);
            }
        }
        // Grey smoke from what it burns, and dust that every stroke shakes off the ground.
        for i in 0..4 {
            let clock = self.time * 1.5 + i as f32 / 4.;
            let k = home + i * 67 + (clock as usize % 512) * 131;
            let u = clock.fract();
            let d = circle(TAU * rand(k)) * 0.3;
            let at = b - dir * 0.2 + pos(d * (0.4 + u), 0.1 + 1.0 * u);
            let mut m = self.mass(Show::Gust, k, at, 0.15 + 0.26 * u, 0.3 + 0.65 * u);
            (m.tint, m.heat, m.worn) = (SMOKE * 1.4, 0.03, 0.25 + 0.5 * u);
            m.cover = 0.34 * left * smooth(4. * u) * smooth(2. * (1. - u));
            self.gas(m);
        }
        self.kicks(
            v.b,
            7,
            1.0,
            clock_of(self.time, 0.42),
            0.42,
            0.5 * now.light,
            home + 5000,
        );
    }
    /// Where forks of a discharge come down: a wire to the ground, arcs that run on, sparks, and a
    /// burnt spot that glows until the discharge is gone.
    fn chain_bites(&mut self, arc: &Discharge, way: &[Vec3], main: Wire, e: f32, retired: f32) {
        let seed = chain_seed(arc);
        let peak = surge(arc, 0.).light;
        let n = if peak > 1. {
            3
        } else {
            usize::from(peak > 0.4) + seed % 2
        };
        let (dir, eye) = (way[way.len() - 1] - way[0], self.cam.eye);
        let (long, side) = (
            flat(dir).normalize_or(Vec2::X),
            flat(dir).perp().normalize_or_zero(),
        );
        for i in 0..n {
            let q = seed + 71 + i * 53;
            let from = way[(way.len() as f32 * (0.14 + 0.66 * rand(q))) as usize];
            let turn = if rand(q + 1) > 0.5 { 1. } else { -1. };
            let d = long * (0.2 + 0.5 * rand(q + 2)) + side * turn * (0.3 + 0.7 * rand(q + 3));
            let foot = flat(from) + d;
            if e < 2. && retired == 0. {
                let line = crack(from, pos(foot, 0.05), eye, 0.22, q + 4, q + 5);
                let w = Wire {
                    wide: 0.36 * main.wide,
                    tip: 0.20 * main.wide,
                    lit: 0.72 * main.lit,
                    glow: 0.6 * main.glow,
                    key: q,
                    ..main
                };
                self.wire(&line, w);
                self.nibbles(foot, d, 0.46, 3, 0.62, q + 9);
                self.blush(pos(foot, 0.10), 0.20, vec3(0.7, 1.0, 1.8), 1.1 * peak);
            }
            let fade = (1. - retired / 6.).max(0.);
            let r = 0.13 + 0.09 * rand(q + 6);
            if self.ground_tint(foot) != Soil::Water.tint() {
                self.card(
                    pos(foot, 0.014),
                    Vec3::X * r,
                    Vec3::Z * r,
                    vec4(0.010, 0.007, 0.006, 0.8 * fade),
                    36.,
                    rand(q + 7) * 43.,
                );
                for j in 0..3 {
                    let to = circle(TAU * (rand(q + 8) + 0.37 * j as f32)) * r * 0.9;
                    let line = self.creep(foot, to, 0.25, q + 10 + j, q + 14 + j);
                    self.scar(
                        &line,
                        0.013,
                        0.004,
                        1.05 * (-e / 7.).exp(),
                        0.9 * fade,
                        q + j,
                    );
                }
            }
            self.sparks(pos(foot, 0.08), Vec3::ZERO, 6, 0.62, (e + 0.5) * DT, q + 20);
        }
    }
    /// Small arcs that run on over the ground from where one came down, most of them toward `d`.
    pub(super) fn nibbles(
        &mut self,
        at: Vec2,
        d: Vec2,
        size: f32,
        n: usize,
        lit: f32,
        seed: usize,
    ) {
        for i in 0..n {
            let k = seed + i * 61;
            let way = d
                .normalize_or(Vec2::X)
                .rotate(circle(3.4 * (rand(k) - 0.5)));
            let line = self.creep(
                at,
                way * size * (0.4 + 0.8 * rand(k + 1)),
                0.25,
                k + 2,
                k + 3,
            );
            let w = Wire {
                wide: 0.007,
                tip: 0.001,
                lit,
                glow: 0.032,
                gone: 0.,
                key: k,
            };
            self.wire(&line, w);
        }
    }
    /// White-hot drops thrown from a place. `t` in seconds.
    pub(super) fn sparks(
        &mut self,
        at: Vec3,
        lean: Vec3,
        n: usize,
        force: f32,
        t: f32,
        seed: usize,
    ) {
        for i in 0..n {
            let k = seed + i * 53;
            let d = pos(circle(TAU * rand(k)), 0.) * (0.6 + 3.2 * rand(k + 1).powi(2));
            let push = (d + lean + UP * (1.3 + 3.4 * rand(k + 2))) * force;
            let size = (0.011 + 0.020 * rand(k + 3).powi(3)) * force.sqrt();
            self.molten(at, push, t, 0.30 + 0.45 * rand(k + 4), size);
        }
    }

    /// The way of the bolt of a Strike from beyond the picture down to `p`.
    fn trunk(&self, p: Vec3, seed: usize, fine: usize) -> Vec<Vec3> {
        let (x, eye) = (self.cam.right, self.cam.eye);
        let off = |i: usize| 2. * rand(seed + i) - 1.;
        let lean = off(5);
        let top = p + UP * 14. + x * (4.4 * lean);
        let waist = p + UP * (4.2 + 3.4 * rand(seed + 6)) + x * (1.3 * lean + 1.3 * off(7));
        let knee = p + UP * (1.2 + 1.2 * rand(seed + 8)) + x * (0.6 * off(9));
        let rough = 0.12 + 0.07 * rand(seed + 10);
        let mut line = crack(top, waist, eye, rough, seed + 21, fine + 22);
        line.extend(&crack(waist, knee, eye, rough + 0.02, seed + 23, fine + 24)[1..]);
        line.extend(&crack(knee, p, eye, 0.15, seed + 25, fine + 26)[1..]);
        line
    }
    /// One stroke from the top of the picture, two weaker ones on nearly the same way, and what the
    /// ground does under it.
    pub(crate) fn lightning_strike(&mut self, v: Effect, state: &Snapshot) {
        let seed = cast_seed(v.a, v.born);
        let t = v.age / DT;
        let guarded = v.struck.is_some();
        let (s, eye) = (v.size(), self.cam.eye);
        let bold = s.sqrt();
        let reach = STRIKE_RADIUS * s;
        let wet = self.grounds && self.depth(v.a) > 0.;
        let back = flat(eye).normalize_or(Vec2::Y);
        // It comes down behind whoever stands there, so that they stay a dark shape before it.
        let foot = v.a - back * 0.34;
        let p = pos(foot, v.height.max(0.05));
        // Arcs race over the ground as far as it hurts. Their ways are burnt in.
        let ways: Vec<_> = (0..if guarded { 0 } else { 10 })
            .map(|i| {
                let k = seed + 2000 + i * 89;
                let d = circle(TAU * (i as f32 * 0.382 + rand(seed + 3) + 0.12 * rand(k)));
                let far = [1., 0.55, 0.98, 0.45, 1., 0.7, 0.99, 0.4, 0.97, 0.6][i];
                let to = v.a + d * reach * far - foot;
                let line = self.creep(foot, to, 0.21, k + 1, k + 2);
                let mut limbs = grow(line, UP, 2, 1 + i % 2, 0.55 * reach, 0.03, k + 3);
                for q in limbs.iter_mut().flat_map(|l| &mut l.points) {
                    // Nothing leads past the true edge.
                    let near = v.a + (flat(*q) - v.a).clamp_length_max(reach);
                    *q = pos(near, q.y.min(0.10));
                }
                limbs
            })
            .collect();
        if !guarded && !wet {
            let fade = smooth(v.age / 0.10) * (1. - smooth((v.progress() - 0.57) / 0.43));
            for (i, r) in [(0, 0.62), (1, 0.42), (2, 0.36)] {
                let d = circle(TAU * rand(seed + 60 + i)) * (0.32 * i.min(1) as f32 * reach);
                self.card(
                    pos(v.a + d, 0.012 + 0.001 * i as f32),
                    Vec3::X * (r * reach),
                    Vec3::Z * (r * reach),
                    vec4(0.010, 0.007, 0.006, 0.86 * fade),
                    36.,
                    rand(seed + i) * 43.,
                );
            }
            for (i, limbs) in ways.iter().enumerate() {
                for (j, limb) in limbs.iter().enumerate() {
                    let k = seed + i * 31 + j;
                    // White, then orange, then black. Thin lines cool first.
                    let slow = (6.5 + 7. * limb.share) * (0.7 + 0.6 * rand(k));
                    // Each stroke heats the ways it takes again.
                    let since = if t >= 9. && i < 3 {
                        t - 9.
                    } else if t >= 5. && i < 6 {
                        t - 5.
                    } else {
                        t
                    };
                    let heat = 1.12 * (-(since - 2.).max(0.) / slow).exp();
                    let wide = (0.034 * bold * limb.share).max(0.008);
                    self.scar(&limb.points, wide, 0.4 * wide, heat, 0.92 * fade, k);
                }
            }
        }
        if t >= 60. {
            return;
        }
        self.spare(state, v.a, v.lift, reach + 1., |_| v.age - 0.01);
        let body = state
            .actors
            .iter()
            .filter(|a| a.kind.living() && (a.lift - v.lift).abs() < 1.)
            .min_by(|a, b| a.at.distance(v.a).total_cmp(&b.at.distance(v.a)))
            .filter(|a| a.at.distance(v.a) < reach)
            .map(|a| {
                (
                    pos(a.at, a.waist() + self.rise(a.at, a.lift)),
                    1.1 * a.bulk(),
                )
            });
        for (j, (start, _, wide)) in STROKES.into_iter().enumerate() {
            let e = t - start;
            if !(0. ..7.).contains(&e) {
                continue;
            }
            // Bright at once, thinner, nearly dark, and pieces that go out.
            let (lit, thin, gone) = match e as usize {
                0 => (1., 1., 0.),
                1 => (1., 0.90, 0.),
                2 => (0.96, 0.46, 0.),
                3 => (0.50, 0.20, 0.10),
                _ => (0.42 - 0.05 * e, 0.12, 0.20 + 0.13 * (e - 3.)),
            };
            let k = seed + 701 * j;
            let trunk = self.trunk(p, seed, k);
            let main = Wire {
                wide: wide * bold * thin,
                tip: 1.15 * wide * bold * thin,
                lit,
                glow: [0.125, 0.090, 0.075][j] * bold.sqrt() * thin.powf(0.4),
                gone,
                key: k,
            };
            if e >= 3. {
                self.wire(&trunk, main);
                continue;
            }
            if e < 2. {
                // Not down to the ground, where it would hide whoever stands there.
                self.haze(&upto(&trunk, 0.80), 1.9 * bold, [0.9, 0.5, 0.35][j] * thin);
            }
            // Great forks leave where they like and reach far out. No two casts have the same.
            let great = [3 + (3.9 * rand(seed + 30)) as usize, 2, 1][j];
            for i in 0..great {
                let q = k + 400 + i * 57;
                // The third leaves on the other side if the first two lean the same way.
                let mut turn = if rand(q) > 0.5 { 1. } else { -1. };
                let same = (rand(k + 400) > 0.5) == (rand(k + 457) > 0.5);
                if i == 2 && same {
                    turn = if rand(k + 400) > 0.5 { -1. } else { 1. };
                }
                let high = p.y + 1.9 + 7.4 * rand(q + 7);
                let root = trunk.iter().find(|r| r.y < high).copied().unwrap_or(p);
                let far = (1.3 + 4.2 * rand(q + 1).powf(1.3)) * [1., 0.7, 0.55][j];
                let fall = far * (0.15 + 0.75 * rand(q + 2));
                let depth = eye * (0.6 * far * (rand(q + 8) - 0.5));
                let tip = root + self.cam.right * turn * far - UP * fall + depth;
                let tip = tip.with_y(tip.y.max(p.y + 0.5));
                let limb = crack(root, tip, eye, 0.20, q + 3, q + 4);
                let limbs = grow(limb, eye, 5, 2, 0.55 * far, p.y + 0.3, q + 5);
                let w = Wire {
                    wide: main.wide * (0.30 + 0.16 * rand(q + 6)),
                    tip: 0.002,
                    lit: 0.70 * main.lit,
                    glow: 0.7 * main.glow,
                    key: q,
                    ..main
                };
                self.tree(&limbs, w, 1.);
            }
            let n = [3 + (3. * rand(seed + 31)) as usize, 3, 2][j];
            let long = 2.2 + 1.6 * rand(seed + 32) - 0.6 * j as f32;
            let limbs = grow(trunk, eye, n, 3, long, p.y + 0.5, k + 31);
            self.tree(&limbs, main, 1.);
        }
        let small = if guarded { 0.6 } else { 1. };
        let light = stroke_light(t);
        if light > 0.3 {
            let k = seed + 90 + t as usize * 13;
            let size = 1.25 * bold * light.sqrt();
            self.spikes(p + UP * 0.08, UP * 0.6, size, 11, 0.95, k);
            // The foot is the hottest place of all.
            let hot = vec3(0.95, 1.25, 1.9);
            self.blush(
                p + UP * 0.06,
                0.24 * bold * light.sqrt(),
                hot,
                0.5 * light * small,
            );
        }
        // Each stroke drives the arcs out again, the later ones fewer and weaker.
        for (i, limbs) in ways.iter().enumerate() {
            for (start, n, power) in [(0., 10, 1.), (5., 6, 0.62), (9., 3, 0.45)] {
                let e = t - start;
                if !(0. ..3.).contains(&e) || i >= n {
                    continue;
                }
                let far = if start > 0. { 1. } else { 0.42 + 0.36 * e };
                let thin = [1., 0.9, 0.5][e as usize];
                let main = Wire {
                    wide: (0.013 + 0.012 * rand(seed + i)) * bold * power * thin,
                    tip: 0.004,
                    lit: 0.8,
                    glow: 0.055 * bold.sqrt(),
                    gone: 0.,
                    key: seed + i * 7,
                };
                if far < 1. {
                    self.wire(&upto(&limbs[0].points, far), main);
                } else {
                    self.tree(limbs, main, 1.);
                }
            }
        }
        let shine = (0.8 * light).min(1.);
        if !guarded {
            self.blast(v.a, reach, t, wet, shine, body, seed + 9000);
        }
        // Earth and brown smoke, pale only while a stroke lights them.
        let earth = self.soil_thrown(v.a, wet);
        for i in 0..10 {
            let k = seed + 4000 + i * 73;
            let u = (t - 3. - 0.8 * i as f32) / (34. + 20. * rand(k));
            if !(0. ..1.).contains(&u) {
                continue;
            }
            let d = circle(TAU * (0.618 * i as f32 + 0.2 * rand(k + 1)));
            let run = 1. - (1. - u).powi(3);
            let at = pos(
                foot + d * (reach * (0.12 + 0.55 * run)),
                0.22 + (0.4 + 1.7 * rand(k + 2).powi(2)) * run * bold,
            );
            let half = (0.42 + 0.40 * rand(k + 3)) * bold * small * (0.5 + 0.8 * run);
            let mut m = self.mass(Show::Gust, k, at, half, 0.2 + 0.75 * u);
            m.tint = earth.lerp(vec3(0.62, 0.66, 0.74), 0.55 * shine);
            (m.heat, m.worn) = (0.03, 0.14 + 0.65 * u);
            m.cover = 0.62 * smooth(9. * u) * (1. - smooth(1.25 * u - 0.25));
            if let Some((middle, bulk)) = body {
                (m.hollow, m.open) = (middle, bulk);
            }
            self.gas(m);
        }
        for (n, start, force) in [(34, 0., 1.25), (12, 5., 0.8), (8, 9., 0.7)] {
            let since = v.age - start * DT - 0.004;
            let k = seed + 7000 + start as usize * 700;
            self.sparks(p + UP * 0.1, UP * 0.3, n, force * bold, since, k);
        }
        // Nothing crawls over whoever a ward has kept safe.
        if let Some((middle, bulk)) = body.filter(|_| !guarded) {
            self.crawls(middle, bulk, (1. - t / 30.).max(0.), seed + 77);
        }
    }
    /// What the ground throws up under a Strike: earth in jets, stones, grass, and a low broken front of
    /// dust that runs as far as it hurts. On water it is spray and steam. `t` in ticks.
    #[allow(clippy::too_many_arguments)]
    fn blast(
        &mut self,
        at: Vec2,
        reach: f32,
        t: f32,
        wet: bool,
        shine: f32,
        body: Option<(Vec3, f32)>,
        seed: usize,
    ) {
        let (bold, age) = ((reach / STRIKE_RADIUS).sqrt(), t * DT);
        let earth = self.soil_thrown(at, wet);
        let lamp = vec3(0.70, 0.78, 0.92);
        // The front: thin dust close over the ground, with thicker rags in it. It has gaps, and no two
        // pieces run equally far.
        for i in 0..(72. * bold) as usize {
            let k = seed + 1700 + i * 71;
            let u = (t - 2. * rand(k)) / (20. + 26. * rand(k + 1));
            if !(0. ..1.).contains(&u) {
                continue;
            }
            let d = circle(TAU * rand(k + 2));
            // Some stretches run ahead, some hardly leave.
            let lobe = 0.62 + 0.38 * (3. * d.x + 2. * d.y * d.x + TAU * rand(seed)).sin();
            let run = 1. - (1. - (t / 9.).min(1.)).powf(3.2);
            let far = (reach - 0.25) * (0.30 + 0.70 * rand(k + 3).sqrt() * lobe.max(0.45));
            let high = 0.08 + (0.10 + 0.40 * rand(k + 4).powi(2)) * (0.3 + 0.7 * u);
            let half = (0.24 + 0.28 * rand(k + 5)) * bold * (0.55 + 0.7 * run + 0.6 * u);
            let c = (earth * 1.5).lerp(lamp, 0.45 * shine);
            let show = 0.42 * smooth(0.8 * t + 0.3) * (1. - smooth(1.3 * u - 0.3));
            let p = pos(at + d * (far * (0.2 + 0.8 * run)), high);
            self.dust(p, pos(d, 0.) * (1. - run), half, c, show, k);
        }
        for i in 0..9 {
            let k = seed + i * 83;
            let u = (t - 1.5 * rand(k)) / (24. + 18. * rand(k + 1));
            if rand(k + 2) < 0.2 || !(0. ..1.).contains(&u) {
                continue;
            }
            let d = circle(TAU * (0.618 * i as f32 + 0.5 * rand(k + 3)));
            let run = 1. - (1. - (t / 11.).min(1.)).powf(2.4);
            let far = reach * (0.55 + 0.42 * rand(k + 4));
            let half = (0.20 + 0.20 * rand(k + 5)) * bold * (0.6 + 0.9 * run + 0.6 * u);
            let p = pos(at + d * (far * (0.15 + 0.85 * run)), 0.16 + 0.30 * u * bold);
            let mut m = self.mass(Show::Gust, k, p, half, 0.22 + 0.74 * u);
            m.y *= 0.72;
            m.tint = (earth * 1.35).lerp(lamp, 0.45 * shine);
            (m.heat, m.worn) = (0.03, 0.12 + 0.6 * u);
            m.cover = 0.50 * smooth(0.9 * t) * (1. - smooth(1.35 * u - 0.35));
            if let Some((middle, bulk)) = body {
                (m.hollow, m.open) = (middle, bulk);
            }
            self.gas(m);
        }
        if wet {
            for i in 0..54 {
                let k = seed + 3000 + i * 41;
                let d = circle(TAU * rand(k)) * (0.4 + 2.0 * rand(k + 1)) * bold;
                let v = pos(d, (2.4 + 4.2 * rand(k + 2)) * bold);
                let q = pos(at, 0.05) + v * age - UP * (4.6 * age * age);
                if q.y < 0. {
                    continue;
                }
                let way = (v - UP * (9.2 * age)).clamp_length_max(5.) * 0.035;
                let c = vec3(0.62, 0.86, 1.0) * (0.8 + 0.8 * shine);
                self.flare(q, way, 0.016 + 0.03 * rand(k + 3).powi(2), c.extend(0.85));
            }
            return;
        }
        // Everything leaves at once and fast, and the air soon brakes it.
        let out = (1. - (-6.5 * age).exp()) / 6.5;
        // Jets of earth, each on its own slant.
        for i in 0..13 {
            let k = seed + 5000 + i * 101;
            let life = 0.40 + 0.34 * rand(k);
            let u = age / life;
            if u >= 1. {
                continue;
            }
            let d = circle(TAU * (0.618 * i as f32 + 0.3 * rand(k + 1)));
            let v = pos(d * (3. + 7. * rand(k + 2)), 6. + 12. * rand(k + 3).powi(2)) * bold;
            for j in 0..7 {
                let slow = 0.18 + 0.82 * j as f32 / 6.;
                let q = pos(at + d * 0.25, 0.1) + v * (slow * out) - UP * (2.4 * age * age);
                let r =
                    (0.21 - 0.020 * j as f32 + 0.07 * rand(k + 4 + j)) * bold * (0.75 + 1.4 * u);
                let c = (earth * 1.25).lerp(lamp, 0.30 * shine);
                let show = 0.80 * (1. - smooth(1.4 * u - 0.4));
                self.dust(q.with_y(q.y.max(0.05)), v * 0.03, r, c, show, k + 9 + j);
            }
        }
        // Lumps and crumbs of the ground itself.
        for i in 0..(58. * bold) as usize {
            let k = seed + 8000 + i * 67;
            let life = 0.60 + 0.45 * rand(k);
            if age >= life {
                continue;
            }
            let d = circle(TAU * rand(k + 1));
            let v = pos(d * (2. + 12. * rand(k + 2)), 4. + 15. * rand(k + 3)) * bold;
            let q = pos(at + d * 0.2, 0.1) + v * out - UP * (4.4 * age * age);
            let r = (0.024 + 0.075 * rand(k + 4).powi(3)) * smooth((life - age) * 8.);
            let c = (earth * (0.55 + 0.6 * rand(k + 5))).lerp(lamp, 0.25 * shine);
            self.crumb(q.with_y(q.y.max(0.03)), r, c, k);
        }
        // Torn grass and leaves sail on when the stones have fallen.
        for i in 0..14 {
            let k = seed + 7000 + i * 43;
            let life = 0.7 + 0.5 * rand(k);
            if age >= life {
                continue;
            }
            let d = circle(TAU * rand(k + 1));
            let start = at + d * (0.7 * reach * rand(k + 2));
            if !self.turf(start) {
                continue;
            }
            let out = (1. - (-4. * age).exp()) / 4.;
            let v = pos(d * (1.2 + 3. * rand(k + 3)), 3. + 4.5 * rand(k + 4)) * bold;
            let q = pos(start, 0.08) + v * out - UP * (0.55 * age);
            let show = smooth(4. * (1. - age / life));
            let size = 0.028 + 0.034 * rand(k + 5);
            self.leaf(
                q.with_y(q.y.max(0.04)),
                size,
                9. * age + 6. * rand(k),
                show,
                k,
            );
        }
    }
    /// Color of what is thrown up there: dark soil, or snow, sand and spray as pale as they lie.
    pub(super) fn soil_thrown(&self, p: Vec2, wet: bool) -> Vec3 {
        if wet {
            vec3(0.42, 0.50, 0.58)
        } else if self.pale(p) {
            self.loose(p) * 0.80
        } else {
            self.ground_tint(p) * vec3(0.44, 0.39, 0.34)
        }
    }
    /// Color of single grains, as the light on that ground makes them look.
    pub(super) fn loose(&self, p: Vec2) -> Vec3 {
        if !self.pale(p) || Soil::at(self.base, p) == Soil::Water {
            return self.ground_tint(p) * vec3(0.86, 0.86, 0.90);
        }
        match TERRAIN.area(p) {
            Area::Tundra => vec3(0.66, 0.80, 1.06),
            Area::Beach => vec3(0.90, 0.64, 0.62),
            _ => vec3(0.86, 0.62, 0.44),
        }
    }
    /// Snow and sand.
    fn pale(&self, p: Vec2) -> bool {
        self.dim(p) < 0.3
    }
    /// Whether living grass grows there.
    pub(super) fn turf(&self, p: Vec2) -> bool {
        let bare = [Area::Tundra, Area::Beach, Area::Desert, Area::Waste];
        Soil::at(self.base, p) == Soil::Grass
            && !(self.world.wide && bare.contains(&TERRAIN.area(p)))
    }
    /// The moment before a Strike: charge gathers in the world. Grass stands on end, grit and dust lift
    /// off as far as it will hurt and nowhere else, sparks jump up, and a feeler steps down from above.
    pub(crate) fn strike_marks(&mut self, state: &Snapshot) {
        let Some(play) = &state.play else { return };
        for f in &play.fighters {
            let Some((at, lift, share)) = f.gesture.warns() else {
                continue;
            };
            if !self.show_cast(at, lift) {
                continue;
            }
            let ticks = self.ticks(f.gesture.age);
            let share = (share * ticks / (f.gesture.age.max(1)) as f32).clamp(0., 1.);
            let s = size(f.gesture.power);
            // They come faster and faster. Counted from its start, or after hours they would all jump.
            let since = ticks * DT;
            let r = STRIKE_RADIUS * s;
            let seed = cast_seed(at, state.tick + f.gesture.due - f.gesture.age);
            self.charged_air(at, r, ticks, share, seed);
            self.lifted_grit(at, r, ticks, share, seed + 100);
            // Sparks answer from the ground at any place, few and thin, then taller and more often.
            let n = (5. + 9. * s * s) as usize;
            for i in 0..n {
                let Some((k, on)) = turn_of(3.5 * since + 2.5 * share * since, i, seed + 400, 0.42)
                else {
                    continue;
                };
                // Some of the first ones always come, so that nobody misses the start.
                if rand(k + 1) > 0.42 + 0.55 * share && !(i < 8 && ticks < 10.) {
                    continue;
                }
                let from = at + circle(TAU * rand(k + 2)) * (0.96 * r * rand(k + 3).sqrt());
                // The first ones startle, then they grow with the charge.
                let start = 0.55 * (1. - ticks / 10.).max(0.);
                let high = (0.18 + 0.62 * rand(k + 4).powi(2)) * (0.8 + start + 1.6 * share);
                self.answer(pos(from, 0.03), high, 0.62 * on, share, k + 10);
            }
            // One jumps off whoever stands there, from the head or the shoulders.
            for (j, a) in state.actors.iter().enumerate() {
                if a.at.distance(at) > r || (a.lift - lift).abs() > 1. || !a.kind.living() {
                    continue;
                }
                let Some((k, on)) = turn_of(5. * since + 1.5 * share * since, j, seed + 800, 0.45)
                else {
                    continue;
                };
                let turn = circle(TAU * rand(k));
                let up = a.waist() + self.rise(a.at, a.lift) + 0.62 * a.bulk();
                let from = pos(a.at + turn * 0.16, up) + self.cam.eye * 0.2;
                self.answer(from, 0.22 + 0.45 * share, 0.6 * on, share, k + 10);
            }
            // The feeler steps down the way that the bolt will take, brighter with each step.
            const STEPS: f32 = 6.;
            let step = (share * STEPS).floor().min(STEPS - 1.);
            let into = share * STEPS - step;
            let back = flat(self.cam.eye).normalize_or(Vec2::Y);
            let trunk = self.trunk(pos(at - back * 0.34, 0.05), seed, seed);
            let far = 0.54 + 0.40 * step / (STEPS - 1.);
            let line = upto(&trunk, far);
            let fresh = if into < 0.3 {
                1.
            } else if into < 0.6 {
                0.62
            } else {
                0.42
            };
            // Against snow and sand it has to be thicker to be seen.
            let thick = if self.pale(at) { 1.6 } else { 1. };
            let w = Wire {
                wide: thick * (0.006 + 0.010 * share),
                tip: thick * (0.004 + 0.007 * share),
                lit: (0.52 + 0.30 * share) * fresh,
                glow: 0.050,
                gone: 0.,
                key: seed + 31,
            };
            let old = line.len() * 3 / 5;
            self.wire(
                &line[..=old],
                Wire {
                    lit: 0.6 * w.lit,
                    ..w
                },
            );
            let k = seed + 47 * step as usize;
            let limbs = grow(line[old..].to_vec(), self.cam.eye, 3, 2, 1.5, 0.5, k + 900);
            self.tree(&limbs, w, 0.9);
        }
    }
    /// Cold light that flickers and grows inside a mark. It wanders and has no edge.
    fn charged_air(&mut self, at: Vec2, r: f32, ticks: f32, share: f32, seed: usize) {
        for i in 0..2 {
            let k = seed + i * 77 + ticks as usize / 2 * 13;
            let flicker = 0.35 + 0.65 * rand(k);
            let d = circle(TAU * rand(k + 1)) * (0.38 * r * rand(k + 2));
            let light = (0.34 + 0.36 * share * share) * flicker * smooth(ticks / 2.);
            // Softer than a flash, so pale ground may take more of it.
            self.glow(
                at + d,
                at + d,
                GLEAM * (light * self.dim(at).sqrt()),
                0.95 * r,
            );
        }
    }
    /// Grass that stands up and trembles, and grit, snow, sand or drops that hang over the ground.
    fn lifted_grit(&mut self, at: Vec2, r: f32, ticks: f32, share: f32, seed: usize) {
        let area = (r / STRIKE_RADIUS).powi(2);
        // More than half moves at once, the rest joins in.
        let begun = |k: usize| {
            let late = if rand(k + 90) < 0.58 {
                1.5 * rand(k + 91)
            } else {
                2. + 13. * rand(k + 91)
            };
            smooth((ticks - late) / 3.5)
        };
        let time = self.time;
        let shake = |k: usize| {
            let t = time * (34. + 21. * rand(k + 92)) + 6. * rand(k);
            vec2(t.sin(), (1.3 * t).cos())
        };
        let spot = |k: usize| at + circle(TAU * rand(k + 1)) * (0.97 * r * rand(k + 2).sqrt());
        for i in 0..(96. * area) as usize {
            let k = seed + 20_000 + i * 97;
            let p = spot(k);
            if !self.turf(p) {
                continue;
            }
            let up = begun(k);
            let high = (0.17 + 0.23 * rand(k + 3)) * (0.35 + 0.65 * up) * (1. + 0.35 * share);
            let bent = circle(TAU * rand(k + 4)) * (0.16 * (1. - up));
            let tip = pos(
                p + bent + shake(k) * (0.006 + 0.016 * share) * up,
                high * smooth(up * 3.),
            );
            let across = self.cam.right * (0.014 + 0.009 * rand(k + 5));
            let c = vec3(0.17, 0.27, 0.09).lerp(vec3(0.36, 0.52, 0.30), rand(k + 6));
            let c = c * (0.9 + 0.8 * share);
            self.face([pos(p, 0.) - across, tip, pos(p, 0.) + across], c, 1.);
        }
        for i in 0..(48. + 40. * area) as usize {
            let k = seed + i * 61;
            let p = spot(k);
            let up = begun(k);
            if up <= 0. {
                continue;
            }
            let hang = 0.05 + 0.85 * rand(k + 3).powf(1.4);
            let high = hang * up * (0.62 + 0.38 * share);
            let jitter = shake(k) * (0.004 + 0.012 * share);
            let q = pos(p + jitter, 0.03 + high + 0.5 * jitter.x);
            if self.grounds && self.depth(p) > 0. {
                // Drops jump off the water and fall back, again and again.
                let turn = 0.26 + 0.2 * rand(k + 5);
                let t = clock_of(self.time + rand(k + 6), turn) / turn;
                let q = pos(
                    p,
                    0.02 + 2.6 * hang * (0.4 + 0.6 * share) * t * (1. - t) * up,
                );
                let size = 0.013 + 0.02 * rand(k + 7).powi(2);
                let long = UP * (0.03 + 0.07 * (1. - 2. * t).abs());
                self.flare(q, long, size, vec4(0.62, 0.86, 1.05, 0.8 * up));
                if i % 4 == 0 {
                    // The surface shivers.
                    let r = 0.05 + 0.13 * t;
                    let c = vec4(0.45, 0.62, 0.85, 0.30 * (1. - t) * up);
                    self.card(pos(p, 0.015), Vec3::X * r, Vec3::Z * (0.7 * r), c, 12., 0.);
                }
                continue;
            }
            let size = 0.015 + 0.036 * rand(k + 4).powi(3);
            // Pale grit is seen by its dark side and its shadow.
            let tint = self.loose(p);
            let more = if self.pale(p) { 1.6 } else { 1. };
            self.crumb(q, size * more, tint, k);
        }
        for i in 0..(14. * area) as usize {
            let k = seed + 40_000 + i * 53;
            let p = spot(k) * 0.92 + at * 0.08;
            let up = begun(k);
            let tint = self.loose(p) * if self.pale(p) { 1.35 } else { 0.95 };
            let q = pos(p, 0.10 + 0.32 * up * (0.4 + 0.6 * share) * rand(k + 3));
            let size = (0.17 + 0.16 * rand(k + 4)) * (0.7 + 0.5 * share);
            self.dust(q, UP * 0.4, size, tint, 0.26 * up, k);
        }
    }
    /// A bit of the ground that hangs in the air, with its shadow below.
    pub(crate) fn crumb(&mut self, p: Vec3, r: f32, tint: Vec3, key: usize) {
        let shadow = pos(flat(p), 0.018);
        let dark = vec4(0.004, 0.003, 0.006, 0.85 / (1. + 1.6 * p.y));
        self.card(
            shadow,
            Vec3::X * (1.7 * r),
            Vec3::Z * (1.3 * r),
            dark,
            12.,
            0.,
        );
        let turn = self.time * (1.5 + 3. * rand(key + 71)) + TAU * rand(key + 72);
        let spin = glam::Quat::from_rotation_y(turn) * glam::Quat::from_rotation_x(1.7 * turn);
        let long = |i: usize| 0.62 + 0.55 * rand(key + 74 + i);
        let corner = [
            Vec3::X * long(0) * 1.15,
            Vec3::Z * long(1),
            -Vec3::X * long(2) * 1.15,
            -Vec3::Z * long(3),
            UP * long(4) * 0.8,
            -UP * long(5) * 0.8,
        ]
        .map(|v| p + spin * v * r);
        for i in 0..8 {
            let (a, b) = (corner[i % 4], corner[(i + 1) % 4]);
            let c = corner[4 + i / 4];
            let mut n = (b - a).cross(c - a).normalize_or(UP);
            n *= n.dot((a + b + c) / 3. - p).signum();
            let shade = 0.24 + 0.46 * n.y.max(0.) + 0.12 * n.x.max(0.) + 0.10 * rand(key + 73);
            self.face([a, b, c], tint * shade, 2.);
        }
    }
    /// A short spark that jumps up from `from`, with a twig or two.
    pub(super) fn answer(&mut self, from: Vec3, high: f32, lit: f32, share: f32, key: usize) {
        let lean = pos(
            circle(TAU * rand(key)) * (0.26 * high * rand(key + 1)),
            high,
        );
        self.answer_to(from, lean, lit, share, key);
    }
    /// The same along any way. `lean` is as long as it is.
    pub(super) fn answer_to(&mut self, from: Vec3, lean: Vec3, lit: f32, share: f32, key: usize) {
        let (eye, high) = (self.cam.eye, lean.length());
        let line = crack(from, from + lean, eye, 0.15, key + 2, key + 3);
        let limbs = grow(line, eye, 1 + key % 2, 1, 0.45 * high, 0.02, key + 4);
        // Among blades and flowers, too, a thin one would be lost.
        let ground = flat(from);
        let thick = if self.pale(ground) || self.turf(ground) {
            1.7
        } else {
            1.
        };
        let w = Wire {
            wide: thick * (0.006 + 0.006 * share * rand(key + 5)),
            tip: 0.001,
            lit,
            glow: 0.036,
            gone: 0.,
            key,
        };
        self.tree(&limbs, w, 1.);
        if rand(key + 6) < 0.5 {
            let t = clock_of(self.time * (0.9 + 0.2 * rand(key)), 0.2);
            self.sparks(from, Vec3::ZERO, 2, 0.45, t, key + 20);
        }
    }
}
