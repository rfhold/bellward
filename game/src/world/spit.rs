//! The spit of a camel: a wet gob with a few drops behind it, and the splash where it ends.
use super::breath::DUSK;
use crate::{
    draw::*,
    sim::{DT, play::Play, webs::Web},
    spells::beam::smooth,
};
use glam::{Vec2, Vec3, vec2, vec3, vec4};
use std::f32::consts::TAU;

/// One on its way as the last picture had it, or the place where it ended. The rules only know those
/// that fly.
pub(crate) struct Spat {
    owner: usize,
    way: Vec2,
    at: Vec2,
    lift: f32,
    high: f32,
    seen: u32,
    ended: bool,
}
/// Ticks for which the ground stays wet.
const WET: u32 = 170;
const FALLS: f32 = 15.;
const PULP: Vec3 = vec3(0.60, 0.62, 0.30);

/// Height on the way, `u` of it done.
fn height(from: f32, u: f32) -> f32 {
    from + (0.85 - from) * u + 1.3 * u * (1. - u)
}

/// How far a soft outline lies from its middle in this direction, about 1. It wobbles by `time`.
fn bulge(a: f32, seed: usize, time: f32) -> f32 {
    let wave = |n: f32, k: usize, pace: f32| (n * a + TAU * rand(seed + k) + pace * time).sin();
    0.92 + 0.15 * wave(2., 20, 9.) + 0.12 * wave(3., 21, -13.) + 0.07 * wave(5., 22, 17.)
}

impl Frame {
    /// Remembers what flies, and draws the splash of whatever no longer does.
    pub(super) fn spat(&mut self, play: &Play, tick: u32) {
        let mut all = std::mem::take(&mut self.world.spat);
        all.retain(|s| s.seen <= tick && tick - s.seen < WET);
        for w in &play.webs {
            let Some((from, range)) = w.spit else {
                continue;
            };
            let now = Spat {
                owner: w.owner,
                way: w.way,
                at: w.at,
                lift: w.lift,
                high: height(from, 1. - w.left / range),
                seen: tick,
                ended: false,
            };
            let same = |s: &&mut Spat| !s.ended && (s.owner, s.way) == (w.owner, w.way);
            match all.iter_mut().find(same) {
                Some(old) => *old = now,
                None => all.push(now),
            }
        }
        for s in &mut all {
            if !s.ended && s.seen < tick {
                // It was nearly there.
                (s.ended, s.seen, s.at) = (true, tick, s.at + s.way * 0.12);
            }
            if s.ended && !self.covered(s.at, s.lift) && self.shows(s.at, 1., 2.) {
                self.sloped(s.at, s.lift);
                self.spat_splash(s, self.ticks(tick - s.seen) * DT);
            }
        }
        self.world.spat = all;
    }
    /// How bright the evening leaves this color. Bright sand is lit, and dusk is not.
    fn pulp(&self, at: Vec2) -> Vec3 {
        let lit = smooth((super::blows::ground(self.base, at)[0].x - 1.) / 0.4);
        (PULP * DUSK * 0.62).lerp(PULP, lit)
    }
    pub(super) fn gob(&mut self, w: &Web, from: f32, range: f32) {
        let tint = self.pulp(w.at);
        let u = 1. - w.left / range;
        let seed = w.owner * 31 + ((w.way.x * 41. + w.way.y * 23.).abs() * 29.) as usize;
        let place = |back: f32| {
            let u = u - back / range;
            pos(w.at - w.way * back, height(from, u))
        };
        let way = (place(0.) - place(0.2)).normalize_or(UP);
        let gone = u * range;
        // What tears off hangs back, sinks and gets smaller.
        for k in 0..5 {
            let s = seed + 40 + k * 7;
            let back = 0.25 + 0.15 * k as f32 + 0.13 * rand(s);
            if back > gone {
                break;
            }
            let side = pos(w.way.perp(), 0.) * (0.2 * (rand(s + 1) - 0.5));
            let p = place(back) + side - UP * (0.05 * k as f32 * (0.6 + 0.8 * rand(s + 2)));
            let r = (0.06 - 0.008 * k as f32) * (0.55 + 0.9 * rand(s + 3));
            self.drop(p, way, r, 1.9, tint, s);
            if k == 0 {
                self.line(place(0.05), p, 0.02, (tint * 0.8).extend(0.9));
            }
        }
        self.drop(place(0.), way, 0.15, 1.3, tint, seed);
    }
    /// One wet lump, `long` times as long as it is wide: a dark rim, the pulp, and light from above
    /// on its upper side. Its outline is uneven and wobbles.
    fn drop(&mut self, p: Vec3, way: Vec3, r: f32, long: f32, tint: Vec3, seed: usize) {
        let edges = if r > 0.07 { 20 } else { 9 };
        let (eye, up, right) = (self.cam.eye, self.cam.up, self.cam.right);
        let x = (way - eye * way.dot(eye)).normalize_or(right);
        let y = eye.cross(x);
        // As it flies at the eye it looks round.
        let long = 1. + (long - 1.) * way.cross(eye).length();
        let time = self.time;
        let edge = |j: usize, wide: f32| {
            let a = TAU * (j % edges) as f32 / edges as f32;
            let far = r * bulge(a, seed, time);
            // A round head and a thin tail.
            let taper = 1. - 0.32 * (1. - a.cos()) * (long - 1.).min(1.);
            x * (a.cos() * (far * long + wide)) + y * (a.sin() * (far * taper + wide))
        };
        let light = (up * 0.26 - right * 0.10) * r;
        let layers = [
            (1., 0.013 + 0.10 * r, Vec3::ZERO, tint * 0.16, 0.92),
            (1., 0., Vec3::ZERO, tint * 0.62, 1.),
            (0.70, 0., light, tint, 1.),
        ];
        for (share, wide, off, c, alpha) in layers {
            for j in 0..edges {
                let (a, b) = (edge(j, wide) * share, edge(j + 1, wide) * share);
                self.tri([p + off, p + off + a, p + off + b], c.extend(alpha));
            }
        }
        // A wet gleam along the upper side.
        let (c, g) = (p + light * 1.9, r * 0.42);
        let tip = [c - x * g, c + up * (g * 0.34), c + x * (g * 0.8)];
        self.tri(tip, (tint * 1.35 + 0.16).extend(0.9));
    }
    /// It breaks up, falls the rest of the way and leaves a dark wet spot.
    fn spat_splash(&mut self, s: &Spat, age: f32) {
        let seed = s.owner * 53 + (s.at.x * 13. + s.at.y * 7.).abs() as usize;
        let tint = self.pulp(s.at);
        let dark = super::blows::ground(self.base, s.at)[1] + tint * 0.05;
        let dries = 1. - smooth((age - 1.7) / (WET as f32 * DT - 1.7));
        for k in 0..8 {
            let s0 = seed + k * 17;
            // Two heavy pieces keep most of the way, the rest scatters.
            let heavy = k < 2;
            let turn = if heavy { 0.5 } else { 3.4 } * (rand(s0) - 0.5);
            let far = if heavy { 0.7 } else { 0.7 + 1.1 * rand(s0 + 1) };
            let v = Vec2::from_angle(turn).rotate(s.way) * far;
            let rise = if heavy { 0.2 } else { 2.0 * rand(s0 + 2) };
            let lands = (rise + (rise * rise + 2. * FALLS * s.high).sqrt()) / FALLS;
            let r = if heavy {
                0.085
            } else {
                0.028 + 0.026 * rand(s0 + 3)
            };
            if age < lands {
                let p = pos(
                    s.at + v * age,
                    s.high + rise * age - 0.5 * FALLS * age * age,
                );
                let way = pos(v, rise - FALLS * age).normalize_or(UP);
                self.drop(p, way, r, 1.7, tint, s0);
                continue;
            }
            let there = s.at + v * lands;
            let spread = smooth((age - lands) / 0.09);
            let wide = if heavy { 0.27 } else { 0.075 + r } * (0.35 + 0.65 * spread);
            self.slobber(there, wide, s.way, dark.extend(0.78 * dries), s0);
            if heavy && dries > 0. {
                // What is left of the pulp in the middle of it.
                let c = (tint * 0.55).extend(0.75 * dries * spread);
                self.slobber(there + s.way * 0.03, wide * 0.42, s.way, c, s0 + 5);
            }
            // It throws up a few flat threads of water for a moment.
            let up = age - lands;
            if heavy && up < 0.2 {
                for j in 0..5 {
                    let n = s0 + 60 + j * 5;
                    let out = circle(TAU * (j as f32 + 0.8 * rand(n)) / 5.) + s.way * 0.35;
                    let at = there + out * (0.16 + 1.5 * up * (0.5 + 0.5 * rand(n + 1)));
                    let y = 0.05 + (1.5 + rand(n + 2)) * up - 0.5 * FALLS * up * up;
                    let way = pos(out, 1.2 - FALLS * up).normalize_or(UP);
                    self.drop(pos(at, y.max(0.03)), way, 0.026, 2.2, tint, n);
                }
            }
        }
    }
    /// A flat spot with a ragged edge, longer the way that it came.
    fn slobber(&mut self, at: Vec2, r: f32, way: Vec2, c: glam::Vec4, seed: usize) {
        let edges = if r > 0.15 { 22 } else { 10 };
        let edge = |j: usize| {
            let a = TAU * (j % edges) as f32 / edges as f32;
            let p = vec2(a.cos() * 1.35, a.sin()) * (r * bulge(a, seed + 30, 0.));
            pos(at + way.rotate(p), 0.034)
        };
        // The sand draws a little of it up all round.
        for (share, alpha) in [(1.18, 0.4), (1., 1.)] {
            let middle = pos(at, 0.034);
            for j in 0..edges {
                let (a, b) = (middle.lerp(edge(j), share), middle.lerp(edge(j + 1), share));
                self.tri([middle, a, b], c * vec4(1., 1., 1., alpha));
            }
        }
    }
}
