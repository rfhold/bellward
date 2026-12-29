//! Wind in the training grounds: Push, Gust and Vortex, gathered, let go and held.
//!
//! Air itself is hardly seen. It shows by what it moves: dust, leaves, spray and bent grass.
use crate::{
    draw::*,
    sim::{DT, Effect, Lull, Snapshot, Spell::*, Stage, land::depth_at, size},
    spells::beam::smooth,
    world::ground::wear,
};
use glam::{Vec2, Vec3, vec3, vec4};
use std::f32::consts::{PI, TAU};

const WHIRL: f32 = 111.;
pub(crate) const STREAK: f32 = 112.;
const PRESS: f32 = 113.;
const DUST: f32 = 114.;
/// Air that carries a little dust.
pub(crate) const PALE: Vec3 = vec3(0.80, 0.90, 0.80);
/// Speed of the front of a Push, as in `Effect::advance_front`.
const FRONT: f32 = 29.;
/// Reach of a level 1 Gust and the seconds it takes to get there, as in `Effect::radius`.
const RING: (f32, f32) = (4.25, 0.78);
/// Seconds in which gathered air lets go, and in which a whirl does.
const LET_GO: f32 = 0.3;
const UNWIND: f32 = 0.6;

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Soil {
    Grass,
    Path,
    Water,
}
impl Soil {
    /// `base` is the height of the floor.
    pub(crate) fn at(base: f32, p: Vec2) -> Self {
        if depth_at(p, base) > 0. {
            Self::Water
        } else if base > 0.03 && crate::terrain::TERRAIN.hill(p) == 0. || wear(p) < 1. {
            Self::Path
        } else {
            Self::Grass
        }
    }
    pub(crate) fn tint(self) -> Vec3 {
        match self {
            Self::Grass => vec3(0.64, 0.62, 0.41),
            Self::Path => vec3(0.80, 0.62, 0.46),
            Self::Water => vec3(0.58, 0.86, 1.02),
        }
    }
}
/// Way covered after a time by something thrown at speed 1 that the air soon stops.
fn slowed(t: f32) -> f32 {
    (1. - (-4.2 * t).exp()) / 4.2
}
/// Uneven density round a circle, 0 to 1.
fn uneven(angle: f32, seed: f32) -> f32 {
    let a = (angle * 2. + seed).sin() + 0.8 * (angle * 3. - seed * 2.3).sin();
    0.5 + 0.21 * (a + 0.6 * (angle * 7. + seed * 5.).sin())
}
/// Seconds since something started, and since it ended.
fn clock(f: &Frame, l: &Lull, tick: u32) -> (f32, f32) {
    let ended = l.ended.unwrap_or(tick);
    let gone = if l.ended.is_some() {
        f.ticks(tick - ended) * DT
    } else {
        0.
    };
    (f.ticks(tick - l.start) * DT - gone, gone)
}

/// How far from its middle a lull moves the grass at most.
pub(crate) fn reach(l: &Lull) -> f32 {
    match l.stage {
        Stage::Gather => 1.3 + 2.1 * size(l.stack),
        Stage::Hold => l.radius + 0.1,
        Stage::Whirl => 0.,
    }
}
/// Lean of the grass toward gathering air and away from a held Gust.
pub(crate) fn draft(state: &Snapshot, at: Vec2) -> Vec2 {
    let mut sum = Vec2::ZERO;
    for l in state.lulls.iter().filter(|l| l.spell != Spark) {
        let to = at - l.at;
        let d = to.length();
        let end = l.ended.unwrap_or(state.tick);
        let gone = 1. - smooth((state.tick - end) as f32 / 18.);
        let t = (end - l.start) as f32;
        let way = to / d.max(0.1);
        match l.stage {
            Stage::Gather => {
                let q = (t / l.full.max(1) as f32).min(1.);
                let reach = 1.3 + (1. + 1.1 * q) * size(l.stack);
                let near = smooth((reach - d) / 0.9) * smooth(d / 0.35);
                let shake = 1. + 0.3 * (state.tick as f32 * 0.5 + d * 3.).sin() * q;
                sum -= (way + way.perp() * 0.45) * (near * gone * shake * (0.25 + 0.55 * q));
            }
            Stage::Hold => {
                let near = smooth((l.radius + 0.1 - d) / 0.5) * smooth(t / 20.);
                let shake = 0.38 + 0.12 * (state.tick as f32 * 0.16 - d * 2.2).sin();
                sum += way * (near * gone * shake);
            }
            Stage::Whirl => {}
        }
    }
    sum.clamp_length_max(1.)
}

impl Frame {
    /// One soft lump of dust or spray, lit from above. `way` is the direction it rolls in.
    pub(crate) fn dust(&mut self, p: Vec3, way: Vec3, r: f32, tint: Vec3, alpha: f32, key: usize) {
        if alpha < 0.012 || r < 0.02 {
            return;
        }
        let flat = way - self.cam.eye * way.dot(self.cam.eye);
        let x = (self.cam.right + flat.clamp_length_max(1.) * 0.4) * (r * 1.25);
        let phase = rand(key) * 60.;
        self.card(p, x, self.cam.up * r, tint.extend(alpha), DUST, phase);
    }
    /// A broad soft streak along a bent line.
    fn streak(&mut self, arc: [Vec3; 3], r: f32, tint: Vec3, alpha: f32, key: usize) {
        if alpha < 0.012 {
            return;
        }
        let [a, b, c] = arc;
        let (eye, sky) = (self.cam.eye, self.cam.up);
        let phase = rand(key) * 50.;
        self.strip(10, tint.extend(alpha), STREAK, phase, |u| {
            let p = a.lerp(b, u).lerp(b.lerp(c, u), u);
            let way = (b - a).lerp(c - b, u);
            let wide = r * (0.45 + 0.55 * (u * PI).sin());
            (p, eye.cross(way).normalize_or(sky) * wide)
        });
    }
    /// A leaf, a crumb of clay or a drop, whatever lies at the place it came from.
    fn scrap(
        &mut self,
        p: Vec3,
        way: Vec3,
        soil: Soil,
        size: f32,
        alpha: f32,
        turn: f32,
        key: usize,
    ) {
        if alpha < 0.03 {
            return;
        }
        match soil {
            Soil::Water => {
                let tail = -way.clamp_length_max(1.) * (2.2 * size) - UP * (0.5 * size);
                self.flare(p, tail, 0.3 * size, vec4(0.55, 0.90, 1.08, 0.85 * alpha));
            }
            Soil::Path if key % 3 != 0 => {
                let x = (self.cam.right * turn.cos() + self.cam.up * turn.sin()) * (0.55 * size);
                let y = self.cam.eye.cross(x) * 0.62;
                let c = vec3(0.52, 0.36, 0.25) * (0.7 + 0.5 * rand(key));
                self.tri([p - x, p + y, p + x], c.extend(alpha));
                self.tri([p - x, p - y, p + x], (c * 0.55).extend(alpha));
            }
            _ => self.leaf(p, size, turn, alpha, key),
        }
    }

    /// Turning air: long bent streaks and rolling lumps round a middle, over a thin wound veil.
    fn eddy(
        &mut self,
        at: Vec3,
        axes: [Vec3; 2],
        r: f32,
        spin: f32,
        tint: Vec3,
        thick: f32,
        key: usize,
    ) {
        if thick < 0.01 {
            return;
        }
        let round = |a: f32| axes[0] * a.cos() + axes[1] * a.sin();
        let veil = tint.extend(0.5 * thick);
        let (x, y) = (round(spin * 0.7), round(spin * 0.7 + 0.5 * PI));
        self.card(at, x * r, y * r, veil, WHIRL, rand(key) * 20.);
        for j in 0..9 {
            let k = key + j * 19;
            let far = r * (0.42 + 0.62 * rand(k));
            let from = TAU * rand(k + 1) + spin * (1.35 - 0.5 * far / r);
            let span = 1.1 + 1.3 * rand(k + 2);
            let lift = axes[0].cross(axes[1]) * (0.35 * r * (rand(k + 3) - 0.5));
            let c = tint.extend(thick * (0.55 + 0.4 * rand(k + 4)));
            let wide = r * (0.13 + 0.13 * rand(k + 5));
            let (eye, up) = (self.cam.eye, self.cam.up);
            self.strip(12, c, STREAK, rand(k + 6) * 40., |u| {
                let a = from + span * u;
                let p = at + round(a) * (far * (1.12 - 0.2 * u)) + lift;
                let way = round(a + 0.5 * PI);
                (
                    p,
                    eye.cross(way).normalize_or(up) * (wide * (0.4 + 0.6 * (PI * u).sin())),
                )
            });
            if j % 2 == 0 {
                let a = from + span;
                let p = at + round(a) * (0.8 * far) + lift;
                let way = round(a + 0.5 * PI);
                self.dust(
                    p,
                    way,
                    r * (0.3 + 0.16 * rand(k + 7)),
                    tint,
                    0.5 * thick,
                    k + 8,
                );
            }
        }
    }

    pub(crate) fn lulls(&mut self, state: &Snapshot) {
        for l in &state.lulls {
            let mut l = *l;
            if l.ended.is_none() && l.stage != Stage::Whirl {
                if !self.posed(l.owner) {
                    continue;
                }
                l.at = state.actors[l.owner].at;
                l.lift = state.actors[l.owner].lift;
                l.dir = state.play.as_ref().unwrap().fighters[l.owner].aim;
            }
            let (t, gone) = clock(self, &l, state.tick);
            if !self.show_cast(l.at, l.lift) {
                continue;
            }
            match (l.stage, l.spell) {
                (Stage::Gather, Push | Gust) => self.draw_in(&l, t, gone),
                (Stage::Hold, _) => self.steady(&l, t, gone),
                (Stage::Whirl, _) => self.whirl(&l, t, gone),
                (Stage::Gather, _) => self.bolt_in_hand(&l, t, gone),
            }
        }
    }

    /// Air drawn in from around: faster and denser as it fills, and a turning body of it.
    fn draw_in(&mut self, l: &Lull, t: f32, gone: f32) {
        let push = l.spell == Push;
        let full = l.full.max(1) as f32 * DT;
        let q = (t / full).min(1.);
        let s = size(l.stack);
        let grip = 1. - smooth(gone / LET_GO);
        let seed = l.start as usize % 4096 * 31 + l.owner * 977;
        let reach = 1.35 + 0.95 * s;
        let count = (if push { 30. } else { 38. } * s) as usize;
        // The middle of what gathers: behind the caster, or round the legs.
        let core = if push {
            pos(l.at - l.dir * 0.52, 0.72)
        } else {
            pos(l.at, 0.22)
        };
        let hub = if push { 0.24 } else { 0.42 };
        for j in 0..count {
            let k = seed + j * 53;
            // More and more join in.
            let on = full * 0.8 * (j as f32 / count as f32).powf(0.8);
            let run = t - on;
            if run <= 0. {
                continue;
            }
            let turns = run * (1.05 + 0.5 * rand(k)) + 0.55 * run * (t / full).min(1.6);
            let u = turns.fract();
            let k = k + turns as usize % 512 * 389;
            let from = TAU * rand(k + 1);
            let far = reach * (0.55 + 0.45 * rand(k + 2));
            let height = if push { 0.95 } else { 0.4 } * rand(k + 3);
            let path = |u: f32| {
                let d = circle(from + 2.1 * u * u);
                let r = far + (hub - far) * u.powf(1.35);
                let lift = smooth((u - 0.62) / 0.38);
                pos(l.at, 0.).lerp(pos(flat(core), 0.), lift)
                    + pos(d * r, 0.06 + (height + 0.1) * lift)
            };
            let p = path(u);
            let way = (path((u + 0.04).min(1.)) - path((u - 0.04).max(0.))) / 0.08;
            let soil = Soil::at(self.base, flat(path(0.)));
            let show = smooth(u * 5.) * smooth((1. - u) * 5.);
            if gone > 0. {
                // Let go: it slides on a little and drops.
                let p = p + way * (0.5 * slowed(gone)) - UP * (2.6 * gone * gone);
                let p = p.with_y(p.y.max(0.03));
                let left = show * (1. - smooth((gone - 0.12) / (0.2 + 0.3 * rand(k + 9))));
                self.dust(
                    p,
                    way,
                    0.16 + 0.5 * gone,
                    soil.tint(),
                    0.26 * show * grip,
                    k + 5,
                );
                self.scrap(p, way * 0.1, soil, 0.075, left, rand(k + 6) * 9., k);
                continue;
            }
            // Dust slides inward along the ground and leaves a short trail.
            let back = 0.46 + 0.22 * rand(k + 4);
            let arc = [path((u - back).max(0.)), path((u - 0.5 * back).max(0.)), p];
            let wide = 0.075 + 0.06 * rand(k + 5) + 0.03 * q;
            self.streak(arc, wide, soil.tint(), show * (0.34 + 0.2 * q), k);
            if j % 2 == 0 {
                self.dust(p, way, 0.13 + 0.14 * u, soil.tint(), 0.30 * show, k + 5);
            }
            if j % 5 != 1 {
                let size = (0.06 + 0.035 * rand(k + 7)) * s.sqrt();
                self.scrap(
                    p,
                    way * 0.12,
                    soil,
                    size,
                    show,
                    turns * 11. + rand(k) * 9.,
                    k,
                );
            }
        }
        // The turning body of air. It closes when it is full.
        let spin = 5.5 * t + 3.2 * t * t.min(full);
        let shut = smooth((t - full + 0.08) / 0.14);
        let here = Soil::at(self.base, l.at);
        let tint = here.tint().lerp(PALE, 0.45);
        let thick = grip * smooth(t / 0.16) * (0.40 + 0.42 * q + 0.45 * shut);
        let burst = 1. + 1.1 * smooth(gone / LET_GO);
        if push {
            let r = (0.28 + 0.44 * q) * s.sqrt() * burst;
            let axes = [self.cam.right, self.cam.up];
            self.eddy(core, axes, r, spin, tint, thick, seed + 100);
            let hands = pos(l.at + l.dir * 0.42, 1.08);
            self.eddy(
                hands,
                axes,
                0.55 * r,
                spin * 1.3 + 2.,
                tint,
                thick,
                seed + 200,
            );
        } else {
            let r = (0.6 + 0.65 * q) * s.sqrt() * burst;
            let axes = [Vec3::X, Vec3::Z];
            self.eddy(pos(l.at, 0.14), axes, r, spin, tint, thick, seed + 100);
            self.eddy(
                pos(l.at, 0.42),
                axes,
                0.75 * r,
                spin * 1.25 + 2.,
                tint,
                0.75 * thick,
                seed + 200,
            );
        }
        // Leaves caught in it. Once full, all of them race round.
        let caught = (4. + 13. * q * s) as usize;
        for j in 0..caught {
            let k = seed + 7000 + j * 29;
            let turn = rand(k) * TAU + spin * (0.9 + 0.35 * rand(k + 1));
            let r = (0.24 + 0.42 * q) * s.sqrt() * (0.8 + 0.6 * rand(k + 2));
            let (mut p, way) = if push {
                let (sin, cos) = turn.sin_cos();
                let side = pos(l.dir.perp(), 0.);
                let d = side * cos + UP * (0.8 * sin);
                (
                    core + d * r + pos(l.dir, 0.) * (0.3 * (rand(k + 3) - 0.5)),
                    side * -sin,
                )
            } else {
                let d = circle(turn);
                let h = 0.12 + 0.5 * rand(k + 3) + 0.06 * (turn * 2.).sin();
                (pos(l.at + d * (r * 1.5 + 0.15), h), pos(d.perp(), 0.))
            };
            p += way * (2.2 * slowed(gone)) - UP * (3.2 * gone * gone);
            p.y = p.y.max(0.03);
            let on = smooth((q * caught as f32 * 1.1 - j as f32 + 3.) * 0.5);
            let left = on * (1. - smooth((gone - 0.2) / (0.15 + 0.25 * rand(k + 4))));
            self.scrap(
                p,
                way * 0.3,
                here,
                0.07 + 0.03 * rand(k + 5),
                left,
                turn * 1.7,
                k,
            );
        }
    }

    /// Share of a full Push in a wave: 0 for a tap, 1 for a full one.
    fn charge_of(v: &Effect) -> f32 {
        let tap = crate::sim::rules::PUSH_TAP;
        ((v.thrust - tap) / (1. - tap)).clamp(0., 1.)
    }
    /// A Push: a pressed, curved front that starts at the hands, widens and tears at its reach.
    pub(crate) fn push_front(&mut self, v: Effect) {
        let axis = v.original_end - v.a;
        let (dir, len) = (axis.normalize_or(Vec2::X), axis.length());
        let g = Self::charge_of(&v);
        let s = v.size();
        let side = dir.perp();
        let run = v.a.distance(v.b);
        // Seconds since the front stopped.
        let over = (v.age - len / FRONT).max(0.);
        let seed = v.born as usize % 4096 * 41 + v.owner * 613;
        let half = |d: f32| (0.40 + 0.15 * d) * s;
        let deep = (0.75 + 1.25 * g) * smooth(0.25 + run / 1.6);
        let base = self.base;
        let tint = |p: Vec2| Soil::at(base, p).tint().lerp(PALE, 0.3);
        // The pressed front, in two sheets that lean differently.
        let hold = (1. - smooth(over / 0.17)) * smooth(run / 0.5);
        for (i, (rise, wide)) in [(0.34, 1.), (0.12, 0.8)].into_iter().enumerate() {
            let c = tint(v.b)
                .lerp(PALE, 0.35)
                .extend(hold * (0.80 + 0.12 * g) / s.powf(0.4) * [1., 0.75][i]);
            if c.w < 0.012 {
                continue;
            }
            let h = half(run) * wide * (1. + 0.3 * smooth(over / 0.17));
            self.strip(18, c, PRESS, rand(seed + i) * 30., |u| {
                let x = u * 2. - 1.;
                let bow = 0.75 * h * x * x;
                let mid = v.b - dir * (0.5 * deep + bow) + side * (x * h);
                let w = pos(dir * 0.5 * deep, rise);
                (pos(mid, 0.62 - 0.2 * i as f32), w)
            });
        }
        // Dust rolls in the front and drifts on when it tears apart.
        for j in 0..((9. + 13. * g) * s) as usize {
            let k = seed + 300 + j * 37;
            let x = (rand(k) + rand(k + 8)) * 1.1 - 1.1;
            let back = deep * (0.15 + 1.1 * rand(k + 1)) + 0.8 * half(run) * x * x;
            let on = (run - back).max(0.12);
            let life = 0.34 + 0.27 * rand(k + 2);
            let left = (1. - smooth(over / life)) * smooth(run / 0.7);
            let drift = (2. + 5. * rand(k + 3)) * slowed(over);
            let at = v.a + dir * (on + drift) + side * (x * half(on) * (1. + 1.4 * over));
            let r = (0.24 + 0.22 * rand(k + 4) + 0.02 * run) * s.sqrt() * (1. + 1.2 * over);
            let h = (0.16 + 0.75 * rand(k + 5)) * (1. - 0.7 * smooth(over / life)) + 0.1;
            self.dust(
                pos(at, h),
                pos(dir, 0.),
                r,
                tint(at),
                (0.17 + 0.08 * g) * left / s.powf(0.9),
                k,
            );
        }
        // What the front tore loose along its way flies after it, sinks and settles.
        for j in 0..((14. + 34. * g) * s) as usize {
            let k = seed + 900 + j * 43;
            let d = 0.3 + (len - 0.3) * rand(k).sqrt();
            let age = v.age - d / FRONT;
            let life = 0.3 + 0.3 * rand(k + 1);
            if age <= 0. || age >= life {
                continue;
            }
            let u = age / life;
            let x = 2. * rand(k + 2) - 1.;
            let from = v.a + dir * d + side * (x * half(d));
            let soil = Soil::at(self.base, from);
            let speed = 4. + 7. * rand(k + 3);
            let at = from + dir * (speed * slowed(age)).min(len + 0.6 - d) + side * (x * 0.9 * age);
            let up = (0.25 + 0.8 * rand(k + 4)) * (PI * u.powf(0.7)).sin().max(0.);
            let p = pos(at, 0.05 + up);
            let way = pos(dir, 0.3 - u);
            if j % 3 == 0 {
                let a = (PI * u).sin() * 0.24;
                self.dust(p, way, 0.18 + 0.4 * u, soil.tint(), a, k);
            }
            let left = smooth(u * 9.) * (1. - smooth((u - 0.7) / 0.3));
            let size = (0.055 + 0.04 * rand(k + 5)) * s.sqrt();
            self.scrap(
                p,
                way * 0.25,
                soil,
                size,
                left,
                rand(k + 6) * 9. + age * 17.,
                k,
            );
        }
        // A few broad streaks of uneven length behind it.
        for j in 0..3 + (2.5 * g) as usize {
            let k = seed + 1700 + j * 59;
            let x = (j as f32 + 0.3 + 0.5 * rand(k)) / (3. + (2.5 * g).floor()) * 2. - 1.;
            let tip = run - deep * (0.4 + 0.5 * rand(k + 1));
            let tail = tip - len * (0.18 + 0.34 * rand(k + 2)) * smooth(run / len);
            let left = (1. - smooth(over / 0.24)) * smooth((run - 0.8) / 1.2);
            if tip - tail < 0.2 {
                continue;
            }
            let at = |d: f32, bend: f32| {
                let d = d.max(0.2);
                let h = 0.35 + 0.6 * rand(k + 4);
                pos(v.a + dir * d + side * (x * 0.85 * half(d) + bend), h)
            };
            let arc = [
                at(tail, 0.),
                at((tail + tip) * 0.5, 0.5 * (rand(k + 3) - 0.5)),
                at(tip, 0.),
            ];
            let wide = (0.13 + 0.13 * rand(k + 5)) * s;
            self.streak(arc, wide, PALE, 0.30 * left, k);
        }
    }

    /// A Gust: a ring of rolling ground air. The weaker waves of a held one are a soft swell.
    pub(crate) fn gust_ring(&mut self, v: Effect) {
        let soft = v.wane > 0.;
        let s = v.size();
        let (far, time) = (RING.0 * s, RING.1);
        let front = v.radius();
        let over = (v.age - 0.8 * time).max(0.);
        let seed = v.born as usize % 4096 * 47 + v.owner * 331;
        let phase = rand(seed) * TAU;
        let force = if soft { 0.45 } else { 1. };
        let open = smooth(front / 0.7);
        let fade = 1. - smooth(over / 0.5);
        // Pressed air in a few pieces of uneven length and distance. They never close to a circle.
        for j in 0..if soft { 4 } else { 6 } {
            let k = seed + j * 61;
            let from = phase + (j as f32 + 0.6 * rand(k)) * TAU / if soft { 4. } else { 6. };
            let span = 0.45 + 0.75 * rand(k + 1);
            let r = front * (0.93 + 0.07 * rand(k + 2));
            let deep = (0.7 + 0.8 * rand(k + 3)) * s.sqrt() * smooth(front / 1.5);
            let rise = 0.1 + 0.14 * rand(k + 5);
            let c = Soil::at(self.base, v.a + circle(from + 0.5 * span) * r)
                .tint()
                .lerp(PALE, 0.4);
            let a = 0.5 * force * open * fade * (0.6 + 0.4 * rand(k + 4));
            if a < 0.012 {
                continue;
            }
            self.strip(16, c.extend(a), PRESS, rand(k + 6) * 30., |u| {
                let d = circle(from + span * u);
                let sag = 0.12 * front * (2. * u - 1.).powi(2);
                (
                    pos(v.a + d * (r - 0.5 * deep - sag), 0.1 + rise),
                    pos(d * 0.5 * deep, rise),
                )
            });
        }
        // Rolling dust at the front, dense in some places and thin in others.
        let count = (if soft { 26. } else { 46. } * s) as usize;
        for j in 0..count {
            let k = seed + 500 + j * 37;
            let angle = (j as f32 + rand(k)) * TAU / count as f32;
            let dense = smooth((uneven(angle, phase) - 0.18) / 0.5);
            let d = circle(angle);
            let back = (0.05 + 0.75 * rand(k + 1).powi(2)) * front.min(1.5);
            let r = (front - back - 0.2).max(0.15) + 0.5 * slowed(over);
            let at = v.a + d * r;
            let life = 0.35 + 0.35 * rand(k + 2);
            let left = open * (1. - smooth(over / life));
            let roll = 0.5 + 0.5 * (v.age * 9. + rand(k + 3) * TAU).sin();
            let h =
                0.12 + (0.16 + 0.3 * rand(k + 4) + 0.1 * roll) * (1. - 0.6 * smooth(over / life));
            let size = (0.22 + 0.2 * rand(k + 5) + 0.05 * front / s) * s.sqrt() * (1. + 0.5 * over);
            let a = 0.36 * force * dense * left;
            self.dust(
                pos(at, h),
                pos(d, 0.),
                size,
                Soil::at(self.base, at).tint(),
                a,
                k,
            );
        }
        // Thrown up by the front, then drifting out and settling.
        for j in 0..(if soft { 20. } else { 72. } * s) as usize {
            let k = seed + 2500 + j * 43;
            let angle = rand(k) * TAU;
            let r = 0.35 + (far - 0.75) * rand(k + 1).sqrt();
            let age = v.age - time * (1. - (1. - r / far).max(0.).sqrt());
            let life = 0.36 + 0.34 * rand(k + 2);
            if age <= 0. || age >= life || uneven(angle, phase) < 0.55 * rand(k + 7) {
                continue;
            }
            let u = age / life;
            let d = circle(angle + 0.25 * u);
            let from = v.a + d * r;
            let soil = Soil::at(self.base, from);
            let speed = (3.5 + 3.5 * rand(k + 3)) * (1. - 0.6 * r / far);
            let at = v.a + d * (r + speed * slowed(age)).min(far);
            let up = (0.2 + 0.7 * rand(k + 4)) * (PI * u.powf(0.75)).sin().max(0.);
            let p = pos(at, 0.05 + up * if soft { 0.5 } else { 1. });
            if j % 3 == 0 {
                let a = 0.22 * force * (PI * u).sin();
                self.dust(p, pos(d, 0.), 0.18 + 0.38 * u, soil.tint(), a, k);
            }
            let left = smooth(u * 8.) * (1. - smooth((u - 0.7) / 0.3));
            let size = (0.055 + 0.04 * rand(k + 5)) * s.sqrt();
            self.scrap(
                p,
                pos(d, 0.) * 0.25,
                soil,
                size,
                left,
                rand(k + 6) * 9. + age * 13.,
                k,
            );
        }
    }

    /// A held Gust: a low steady wind that blows outward and dies down at its border.
    fn steady(&mut self, l: &Lull, t: f32, gone: f32) {
        let s = size(l.stack);
        // It rises as the burst before it settles.
        let on = smooth((t - 0.2) / 0.6) * (1. - smooth(gone / 0.55));
        let seed = l.start as usize % 4096 * 37 + l.owner * 773;
        let far = l.radius;
        for j in 0..(74. * s) as usize {
            let k = seed + j * 59;
            let turns = t * (0.36 + 0.36 * rand(k)) + rand(k + 1) + 0.25 * slowed(gone);
            let u = turns.fract();
            let k = k + turns as usize % 512 * 211;
            // It comes in drifts: crowded on some sides, thin on others, and they wander.
            let from = TAU * rand(k + 2);
            let from = from
                + 0.27 * (2. * from + 0.5 * t + seed as f32).sin()
                + 0.13 * (5. * from - 0.8 * t).sin();
            // All of it leans the same way round, so nothing points straight at the caster.
            // Each leans differently far, so some run into one another.
            let bend = 0.75 + 1.45 * rand(k + 3);
            let inner = 0.45 + 0.9 * rand(k + 10).powi(2) * s;
            let path = |u: f32| {
                let r = inner + (far - 0.2 - inner) * (1. - (1. - u).powf(1.5));
                let h = 0.08 + 0.16 * rand(k + 4) * (PI * u).sin();
                pos(l.at + circle(from + bend * u) * r, h)
            };
            let p = path(u);
            let way = path((u + 0.05).min(1.)) - path((u - 0.05).max(0.));
            let soil = Soil::at(self.base, flat(p));
            // A few strong, many faint, some hardly there.
            let force = 0.42 + 1.2 * rand(k + 11).powf(1.6);
            let show = on * smooth(u * 3.5) * smooth((1. - u) * 6.);
            if j % 4 == 0 {
                let long = 0.18 + 0.42 * rand(k + 12);
                let arc = [path((u - long).max(0.)), path((u - 0.45 * long).max(0.)), p];
                let wide = 0.13 + 0.2 * rand(k + 5).powi(2);
                self.streak(arc, wide, soil.tint(), 0.36 * show * force, k);
            }
            // Low dust carries it, some drawn out along the wind, some in round rolling lumps.
            // At the border it piles up and settles.
            let edge = smooth((u - 0.45) / 0.4);
            let r = (0.17 + 0.36 * rand(k + 6).powf(1.4)) * (1. - 0.2 * edge) * s.sqrt();
            let drawn = (1. + 2.1 * rand(k + 13).powf(1.5)) * (1. - 0.35 * edge);
            let lean = Vec2::from_angle(0.9 * (rand(k + 14) - 0.5));
            let x = pos(flat(way).normalize_or(Vec2::X).rotate(lean), 0.) * (r * drawn.max(1.));
            let c = show * (0.29 * force + 0.14 * edge) / s.sqrt();
            let c = soil.tint().extend(c.min(0.42));
            if c.w > 0.012 {
                let y = UP.cross(x).normalize() * r;
                let at = p.with_y(0.13 + 0.05 * rand(k + 9));
                self.card(at, x, -y, c, DUST, rand(k + 7) * 60.);
            }
            if j % 3 == 1 {
                let size = (0.055 + 0.03 * rand(k + 8)) * s.sqrt();
                self.scrap(p, way, soil, size, show, turns * 8., k);
            }
        }
    }

    /// A whirl: dust pulled in along the ground, wound into a funnel and thrown out on top.
    fn whirl(&mut self, l: &Lull, t: f32, gone: f32) {
        let s = size(l.stack);
        let far = l.radius;
        let seed = l.start as usize % 4096 * 43 + l.owner * 557;
        let on = smooth(t / 0.3);
        let left = 1. - smooth(gone / UNWIND);
        // Quieter after its first seconds, but plainly there.
        let force = on * (1.12 - 0.34 * smooth((t - 1.1) / 0.9));
        let wide = 1. + 0.45 * smooth(gone / UNWIND);
        let time = t + 0.55 * slowed(gone);
        let spin = 5.2 * time;
        let here = Soil::at(self.base, l.at);
        let tint = here.tint().lerp(PALE, 0.25);
        // Pull along the ground.
        for j in 0..(26. * s) as usize {
            let k = seed + j * 61;
            let turns = time * (0.75 + 0.35 * rand(k)) + rand(k + 1);
            let u = turns.fract();
            let k = k + turns as usize % 512 * 199;
            let from = TAU * rand(k + 2);
            let start = 0.90 + 0.09 * rand(k + 3);
            let path = |u: f32| {
                let r = far * wide * (start - (start - 0.14) * u.powf(1.2));
                pos(
                    l.at + circle(from + 2.5 * u * (0.6 + 0.6 * u)) * r,
                    0.07 + 0.22 * u * u,
                )
            };
            let p = path(u);
            let way = path((u + 0.05).min(1.)) - path((u - 0.05).max(0.));
            let soil = Soil::at(self.base, flat(p));
            let show = force * left * smooth(u * 6.) * smooth((1. - u) * 5.);
            let arc = [path((u - 0.42).max(0.)), path((u - 0.20).max(0.)), p];
            self.streak(
                arc,
                (0.09 + 0.08 * rand(k + 4)) * s,
                soil.tint(),
                0.54 * show,
                k,
            );
            if j % 2 == 0 {
                self.dust(
                    p,
                    way,
                    0.2 + 0.14 * rand(k + 5),
                    soil.tint(),
                    0.34 * show,
                    k + 6,
                );
            }
        }
        // The turning floor and the funnel over it.
        let floor = far * 0.8 * wide;
        let discs = [
            (0.05, floor, 0.40),
            (0.50, 0.21 * far, 0.62),
            (1.10, 0.31 * far, 0.58),
            (1.75, 0.45 * far, 0.50),
        ];
        for (i, (h, r, a)) in discs.into_iter().enumerate() {
            let turn = spin * (0.55 + 0.25 * i as f32) + i as f32 * 1.7;
            let sway = pos(circle(time * 1.9 + i as f32 * 0.5) * (0.05 * i as f32), 0.);
            let at = pos(l.at, h * s.sqrt() * (1. - 0.45 * smooth(gone / UNWIND))) + sway;
            let r = r * if i == 0 { 1. } else { wide };
            self.eddy(
                at,
                [Vec3::X, Vec3::Z],
                r,
                turn,
                tint,
                a * force * left,
                seed + 90 * i,
            );
        }
        // Strands of dust wind up the funnel.
        let cone = |h: f32| far * (0.10 + 0.32 * h * h + 0.08 * h) * wide;
        let tall = 2.25 * s.sqrt() * (1. - 0.45 * smooth(gone / UNWIND));
        for j in 0..(13. * s) as usize {
            let k = seed + 3000 + j * 47;
            let turns = time * (0.55 + 0.3 * rand(k)) + rand(k + 1);
            let u = turns.fract();
            let k = k + turns as usize % 512 * 131;
            let from = TAU * rand(k + 2);
            let at = |v: f32| {
                let v = v.clamp(0., 1.);
                let d = circle(from + 5.4 * v + 0.6 * spin);
                pos(l.at + d * cone(v), 0.08 + tall * v)
            };
            let show = force * left * smooth(u * 5.) * smooth((1. - u) * 3.);
            let w = (0.08 + 0.09 * rand(k + 3)) * s * (0.7 + 0.6 * u);
            let c = tint.extend(0.7 * show);
            let (eye, up) = (self.cam.eye, self.cam.up);
            if show > 0.02 {
                self.strip(12, c, STREAK, rand(k + 4) * 40., |v| {
                    let v = u - 0.26 * (1. - v);
                    let way = at(v + 0.02) - at(v - 0.02);
                    (at(v), eye.cross(way).normalize_or(up) * w)
                });
            }
            if j % 2 == 0 {
                let p = at(u);
                self.dust(p, UP, (0.2 + 0.2 * u) * s.sqrt(), tint, 0.26 * show, k + 5);
            }
        }
        // Leaves or drops ride up and are thrown out at the top. Let go, they fall.
        for j in 0..(30. * s) as usize {
            let k = seed + 6000 + j * 41;
            let turns = time * (0.5 + 0.35 * rand(k)) + rand(k + 1);
            let u = turns.fract();
            let k = k + turns as usize % 512 * 173;
            let ground = far * (0.75 - 0.55 * rand(k + 6));
            let low = smooth(u / 0.35);
            let r = (ground + (cone(u) - ground) * low) * (1. + 0.5 * smooth((u - 0.8) / 0.2));
            let d = circle(TAU * rand(k + 2) + 6. * u + 0.75 * spin);
            let mut p = pos(l.at + d * r, 0.08 + tall * 1.05 * smooth((u - 0.12) / 0.88));
            let way = pos(d.perp(), 0.15);
            p += way * (2. * slowed(gone)) - UP * (2.4 * gone * gone);
            p.y = p.y.max(0.03);
            let fall = 1. - smooth((gone - 0.35) / 0.3);
            let show = force.max(0.75 * on) * fall * smooth(u * 7.) * smooth((1. - u) * 6.);
            let size = (0.06 + 0.04 * rand(k + 3)) * s.sqrt();
            self.scrap(
                p,
                way * 0.3,
                here,
                size,
                show,
                turns * 13. + rand(k) * 9.,
                k,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{Action::Cast, Kind::*, Pad, Server, items};

    const HOME: Vec2 = glam::vec2(-4.2, 4.1);
    fn field() -> Server {
        let mut s = Server::grounds(35);
        let (actors, play) = s.stage();
        actors.truncate(6);
        play.items.clear();
        for (i, a) in actors.iter_mut().enumerate() {
            a.at = glam::vec2(16., 10. + i as f32);
        }
        actors[0].at = HOME;
        let gear = &mut play.fighters[0].gear;
        gear.equip(items::index("G02").unwrap());
        gear.book = items::PAGES.map(items::Page::new).to_vec();
        s
    }
    fn hold(s: &mut Server, spell: crate::sim::Spell, power: u8, ticks: u32) {
        for t in 0..ticks {
            let aim = HOME + Vec2::X * 6.;
            let pad = Pad {
                aim,
                ground: HOME + Vec2::X * 3.,
                action: (t + 1 < ticks || spell != Push).then_some(Cast(spell)),
                power,
                ..Pad::default()
            };
            s.play_step([pad, Pad::default()]);
        }
    }
    #[allow(clippy::field_reassign_with_default)]
    fn frame(s: &Snapshot) -> Frame {
        let mut f = Frame::default();
        f.time = s.tick as f32 * DT;
        f.cam.update(crate::LIVE, s);
        f
    }
    /// Outer edge of the visible paint in twelve directions, over one second.
    /// The paint of a lump or streak ends at about 0.6 of its half width.
    fn border(s: &mut Server, spell: crate::sim::Spell, power: u8) -> (Vec<f32>, f32) {
        let mut far = vec![0f32; 12];
        let mut reach = 0.;
        for _ in 0..60 {
            let pad = Pad {
                aim: HOME + Vec2::X * 6.,
                ground: HOME + Vec2::X * 3.,
                action: Some(Cast(spell)),
                power,
                ..Pad::default()
            };
            s.play_step([pad, Pad::default()]);
            let v = s.snapshot();
            let l = v.lulls.iter().find(|l| l.stage != Stage::Gather).unwrap();
            reach = l.radius;
            let mut f = frame(v);
            f.lulls(v);
            for q in f.fx.chunks(6).filter(|q| q[0].ink[2] >= WHIRL) {
                let p: Vec<_> = q.iter().map(|v| Vec3::from_array(v.position)).collect();
                let mid = (p[0] + p[2]) * 0.5;
                if q[0].color[3] < 0.1 {
                    continue;
                }
                for v in p {
                    let d = flat(mid + (v - mid) * 0.6) - l.at;
                    let i = ((d.to_angle() / TAU + 1.).fract() * 12.) as usize % 12;
                    far[i] = far[i].max(d.length());
                }
            }
        }
        far.sort_by(f32::total_cmp);
        (far, reach)
    }

    #[test]
    fn held_wind_is_drawn_as_far_as_it_reaches() {
        for spell in [Gust, Vortex] {
            for power in 1..=3 {
                let mut s = field();
                hold(&mut s, spell, power, 150);
                let (far, reach) = border(&mut s, spell, power);
                println!("{spell:?} {power}: reach {reach:.2}, drawn {far:.2?}");
                assert!(reach - far[0] < 0.25, "{spell:?} {power} {}", far[0]);
                assert!(far[11] < reach + 0.25, "{spell:?} {power} {}", far[11]);
            }
        }
    }

    #[test]
    fn the_drawn_push_is_as_long_as_its_charge() {
        for power in 1..=3 {
            for ticks in [2, 14, 28, 41, 60] {
                let mut s = field();
                hold(&mut s, Push, power, ticks);
                let (mut long, mut want) = (0f32, 0.);
                for _ in 0..40 {
                    s.play_step([Pad::default(); 2]);
                    let v = s.snapshot();
                    let Some(&e) = v.effects.iter().find(|e| e.kind == Ray(Push)) else {
                        continue;
                    };
                    want = 8.85 * e.thrust;
                    let mut f = frame(v);
                    f.push_front(e);
                    for q in
                        f.fx.iter()
                            .filter(|q| q.ink[2] == PRESS && q.color[3] > 0.2)
                    {
                        // The paint ends a little before the front of the sheet.
                        if q.ink[1] > 0. {
                            let way = (e.original_end - e.a).normalize();
                            long = long.max((flat(Vec3::from_array(q.position)) - e.a).dot(way));
                        }
                    }
                }
                println!("Push {power} after {ticks} ticks: drawn {long:.2}, reach {want:.2}");
                assert!((long - want).abs() < 0.3, "{power} {ticks}");
            }
        }
    }

    /// The fire in the hand ends where the shot starts, at the core size of the shot.
    #[test]
    fn a_bolt_leaves_from_where_it_grew() {
        for power in 1..=3 {
            let mut s = field();
            let cast = crate::sim::Numbers::default().cast_ticks(Lance, power);
            let mut last = None;
            for _ in 0..cast + 10 {
                hold(&mut s, Spark, power, 1);
                let v = s.snapshot();
                let shot = v.effects.iter().find(|e| e.kind == Shot(Spark));
                if let Some(e) = shot {
                    let l: Lull = last.unwrap();
                    let muzzle = l.at + l.dir * 0.68 + l.dir.perp() * 0.145;
                    let start = e.a - e.b * e.flight;
                    let gap = muzzle.distance(start);
                    println!(
                        "Bolt {power}: gap {gap:.3}, held {} of {cast} ticks",
                        v.tick - l.start
                    );
                    assert!(gap < 0.03, "{power}: {gap}");
                    last = None;
                    break;
                }
                last = v.lulls.iter().find(|l| l.stage == Stage::Gather).copied();
            }
            assert!(last.is_none());
        }
    }

    /// Loose matter of a gathering that was broken off is gone soon after, and a fired one at once.
    #[test]
    fn a_broken_off_gathering_drops_what_it_held() {
        for spell in [Push, Gust, Spark] {
            let mut s = field();
            hold(&mut s, spell, 2, 21);
            assert!(s.snapshot().lulls.iter().any(|l| l.ended.is_none()));
            let roll = Pad {
                roll: true,
                movement: Vec2::Y,
                ..Pad::default()
            };
            s.play_step([roll, Pad::default()]);
            let ended = |s: &Server| {
                s.snapshot()
                    .lulls
                    .iter()
                    .filter(|l| l.ended.is_some())
                    .count()
            };
            assert_eq!(ended(&s), 1, "{spell:?}");
            for _ in 0..46 {
                s.play_step([Pad::default(); 2]);
            }
            assert!(s.snapshot().lulls.is_empty(), "{spell:?}");
            let mut s = field();
            hold(&mut s, spell, 1, 70);
            for _ in 0..6 {
                s.play_step([Pad::default(); 2]);
            }
            let left = s
                .snapshot()
                .lulls
                .iter()
                .any(|l| l.stage == Stage::Gather && l.ended.is_some());
            assert!(
                spell == Spark || !left,
                "{spell:?} went off and still dropped something"
            );
        }
    }
}
