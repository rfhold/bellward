//! An element cast on oneself, for 0.75 seconds: turns of air, low warm tongues, or ribbons of life.
use crate::{
    draw::*,
    sim::{DT, Snapshot, play::Cue},
    spells::{
        air::{PALE, STREAK, Soil},
        beam::smooth,
        blaze::TATTER,
        healing::{BRIGHT, Body, GLOW, LEAF, SPRING, hump},
    },
};
use glam::{Vec3, vec3, vec4};
use std::f32::consts::TAU;

const LASTS: f32 = 45.;
const AIR: Vec3 = vec3(0.58, 0.82, 0.76);
const DROP: Vec3 = vec3(0.40, 0.92, 1.10);
const WARM: Vec3 = vec3(1.05, 0.42, 0.10);
const STEAM: Vec3 = vec3(0.86, 0.80, 0.74);

impl Frame {
    pub(crate) fn own(&mut self, cue: Cue, state: &Snapshot, element: usize, level: u8) {
        let t = self.ticks(cue.age) / LASTS;
        let Some(body) = Body::of(state, cue.owner).filter(|_| t < 1.) else {
            return;
        };
        let level = usize::from(level.clamp(1, 3));
        let wet = cue.amount > 0.1;
        let foot = pos(state.actors[cue.owner].at, 0.05);
        let seed = cue.owner * 107;
        match element {
            1 => self.own_fire(body, foot, t, level, wet, seed),
            4 => self.own_life(body, foot, t, level, seed),
            5 => self.own_wind(body, foot, t, level, wet, seed),
            _ => {}
        }
    }

    fn own_wind(&mut self, body: Body, foot: Vec3, t: f32, level: usize, wet: bool, seed: usize) {
        let full = 0.75 + 0.25 * level as f32;
        self.glow(flat(foot), flat(foot), AIR * (0.16 * hump(t)), 1.3);
        // One broad turn of air climbs the body, at higher levels a second one after it. Like a Gust it
        // shows by the dust it carries.
        let tint = Soil::at(self.base, flat(foot)).tint().lerp(PALE, 0.72);
        // Dust jumps from the feet at once, so that the cast answers before the air has climbed.
        let n = 5 + 2 * level;
        for i in 0..n {
            let k = seed + 700 + i * 37;
            let d = pos(circle(TAU * (i as f32 + 0.7 * rand(k)) / n as f32), 0.);
            let s = (t * (2.2 + 0.8 * rand(k + 1))).min(1.);
            let run = 1. - (1. - s) * (1. - s);
            let p = foot + d * (0.22 + (0.38 + 0.22 * rand(k + 2)) * full * run) + UP * 0.10;
            let r = (0.12 + 0.10 * rand(k + 3) + 0.10 * run) * full;
            let a = (0.34 + 0.06 * level as f32) * smooth(t * 26.) * (1. - s);
            self.dust(p, d * (1.2 * (1. - s)), r, tint, a, k);
        }
        for i in 0..level.min(2) {
            let k = seed + i * 331;
            let late = 0.24 * i as f32;
            let s = ((t - late) / (1. - late)).clamp(0., 1.);
            // It leaps up and then slows.
            let head = 1.42 * (1. - (1. - (s * 1.05).min(1.)).powf(1.9));
            let start = 2.4 + 2.5 * i as f32;
            let long = (0.92 - 0.2 * i as f32) * (0.4 + 0.6 * smooth(s * 3.));
            let path = |v: f32| {
                // It opens over the shoulders, so that the face stays clear.
                let swell = 1.75 + 0.35 * full + 0.35 * i as f32 + 1.5 * smooth((v - 0.55) / 0.35);
                let sway = 0.16 * (v * 9. + k as f32).sin();
                body.wrap(0, v, start + 5.4 * v, swell + sway) + UP * (v - 1.).max(0.)
            };
            let shut = |v: f32| smooth(v * 6.) * smooth((1.10 - v) / 0.35);
            let fade = smooth((1. - s) * 3.) * smooth(s * 18.);
            let eye = self.cam.eye;
            // Two torn sheets of unlike width lie over each other and drift apart.
            for (wide, a, lag) in [(0.42, 0.88, 0.), (0.24, 0.66, 0.13)] {
                let c = tint.lerp(PALE, 2. * lag).extend(a * fade);
                let phase = rand(k + 3) * 40. + lag * 30.;
                self.strip(30, c, STREAK, phase, |u| {
                    let v = head - lag - long * (1. - u);
                    let along = path(v + 0.02) - path(v - 0.02);
                    let uneven = 0.72 + 0.28 * (u * 8. + k as f32 + lag * 20.).sin();
                    let w = eye.cross(along).normalize_or_zero() * (wide * full * uneven);
                    (path(v), w * shut(v) * hump(u.powf(1.3)))
                });
            }
            for j in 0..5 + 2 * level {
                let k = k + 40 + j * 29;
                let v = head - long * (0.06 + 0.80 * rand(k));
                let way = (path(v + 0.03) - path(v - 0.03)) * 8.;
                let p = path(v) + way * (0.05 * (rand(k + 1) - 0.5));
                let r = (0.11 + 0.15 * rand(k + 2)) * full;
                self.dust(p, way, r, tint, 0.34 * fade * shut(v), k);
            }
        }
        // Dust and leaves turn at the feet.
        for i in 0..4 + 3 * level {
            let k = seed + i * 41;
            let u = (t * 1.2 - 0.25 * rand(k)).clamp(0., 1.);
            let d = pos(circle(TAU * rand(k + 1) + 5. * u), 0.);
            let p = foot + d * (0.42 + 0.35 * u) + UP * (0.9 * u * u * rand(k + 2));
            self.leaf(p, 0.05 + 0.03 * rand(k + 3), 9. * u + k as f32, hump(u), k);
        }
        if !wet {
            return;
        }
        for i in 0..14 + 8 * level {
            let k = seed + i * 59;
            // Drops leave the clothes as the air passes them.
            let high = rand(k);
            let since = t * LASTS * DT - 0.08 - 0.30 * high;
            if !(0. ..0.42).contains(&since) {
                continue;
            }
            let turn = TAU * rand(k + 1) + 2.2 * high;
            let from = body.wrap(i, high * 0.92, turn, 1.05);
            let axis = body.wrap(i, high * 0.92, turn, 0.);
            let out = (from - axis).normalize_or(Vec3::X);
            let v = out * (1.5 + 1.3 * rand(k + 2)) + out.cross(UP) * -0.9 + UP * 0.8;
            let p = from + v * since - UP * (4.4 * since * since);
            if p.y < 0.03 {
                continue;
            }
            let now = v - UP * (8.8 * since);
            let a = smooth(since * 30.) * smooth((0.42 - since) * 9.);
            self.flare(p, now * 0.034, 0.013, DROP.extend(0.9 * a));
            self.mote(p, 0.014, DROP, 0.6 * a);
        }
    }

    fn own_fire(&mut self, body: Body, foot: Vec3, t: f32, level: usize, wet: bool, seed: usize) {
        let force = smooth(t * 7.) * smooth((1. - t) * 2.4);
        let full = 0.85 + 0.15 * level as f32;
        self.glow(
            flat(foot),
            flat(foot),
            WARM * (0.75 * force * full),
            1.5 * full,
        );
        let chest = body.chest() - self.cam.eye * 0.3;
        self.halo(chest, 0.95 * full, WARM.extend(0.26 * force));
        // Low tongues lean round the legs. None climbs above the knee.
        let n = 9 + 3 * level;
        for i in 0..n {
            let k = seed + i * 23;
            let turn = TAU * (i as f32 + 0.5 * rand(k)) / n as f32 + 1.9 * t;
            let d = pos(circle(turn), 0.);
            let beat = 0.7 + 0.3 * (self.time * (6. + 3. * rand(k + 1)) + TAU * rand(k)).sin();
            let tall = (0.46 + 0.30 * rand(k + 2)) * full * beat * force;
            let root = foot + d * (0.33 + 0.14 * rand(k + 3)) * full;
            let lean = (UP + d.cross(UP) * -0.32 - d * 0.12) * tall;
            let r = (0.13 + 0.06 * rand(k + 4)) * force * full;
            if r > 0.015 {
                let c = vec4(
                    3.4 - 0.8 * rand(k + 5),
                    r,
                    2.4 + 1.6 * rand(k),
                    lean.length(),
                );
                let w = self.across(lean) * r;
                let phase = rand(k + 1) * 40.;
                self.card(root + lean * 0.5, lean * 0.5, w, c, TATTER, phase);
            }
        }
        // Warmth rises: a few glowing flecks, and steam where the clothes were wet.
        for i in 0..5 + 4 * level {
            let k = seed + i * 31;
            let u = (t * 1.3 - 0.35 * rand(k)).clamp(0., 1.);
            let p = body.wrap(i, 0.05 + 0.85 * u, TAU * rand(k + 1) + 1.6 * u, 1.35);
            self.flare(p, UP * 0.06, 0.018, (WARM * 1.7).extend(0.85 * hump(u)));
        }
        // Steam leaves shoulders and hem in wisps, never two alike, and bends away from the face.
        let (count, thick) = if wet { (4 + level, 0.46) } else { (2, 0.24) };
        let (right, eye) = (self.cam.right, self.cam.eye);
        for i in 0..count {
            let k = seed + i * 67;
            let s = ((t - 0.30 * rand(k)) / (0.62 + 0.30 * rand(k + 1))).clamp(0., 1.);
            if s <= 0. || s >= 1. {
                continue;
            }
            let high = if i % 5 < 2 {
                0.74
            } else {
                0.22 + 0.30 * rand(k + 2)
            };
            let turn = TAU * (i as f32 * 0.618 + 0.3 * rand(k + 3));
            let root = body.wrap(0, high, turn, 1.15);
            // Off to the side it already stands on, most of them with the draft to the left.
            let side = (root - body.wrap(0, high, turn, 0.)).dot(right);
            let drift = if side > 0.10 { 0.17 } else { -0.27 } * (0.6 + 0.8 * rand(k + 4));
            let rise = (0.55 + 0.75 * rand(k + 5)) * full;
            let curl = 0.09 + 0.10 * rand(k + 6);
            let path = |u: f32| {
                let v = u * (0.35 + 0.65 * smooth(s * 1.4));
                let bend = drift * v.powf(0.8) + curl * (v * 5.2 + 3. * s + k as f32).sin() * v;
                root + right * bend + UP * (rise * v + 0.35 * s)
            };
            let wide = (0.11 + 0.13 * rand(k + 7)) * (0.7 + 0.8 * s);
            let c = STEAM.extend(thick * hump(s) * (0.6 + 0.6 * rand(k + 8)));
            self.strip(12, c, STREAK, rand(k + 9) * 40., |u| {
                let along = path(u + 0.03) - path((u - 0.03).max(0.));
                let w = eye.cross(along).normalize_or_zero() * wide * (0.35 + 0.9 * u);
                (path(u) - eye * 0.25, w)
            });
            let p = path(0.7) - eye * 0.25;
            self.fog(p, wide * 1.1, STEAM, 0.45 * c.w, k);
        }
    }

    fn own_life(&mut self, body: Body, foot: Vec3, t: f32, level: usize, seed: usize) {
        let full = 0.8 + 0.2 * level as f32;
        self.glow(flat(foot), flat(foot), GLOW * (0.55 * hump(t)), 1.3 * full);
        let tones = [SPRING, LEAF, SPRING.lerp(BRIGHT, 0.5)];
        let n = 2 + level;
        for i in 0..n {
            let k = seed + i * 47;
            let late = 0.16 * i as f32 / n as f32;
            let s = ((t - late) / (1. - late)).clamp(0., 1.);
            let turn = TAU * i as f32 / n as f32 + 0.6 * rand(k);
            let head = 0.92 * smooth(s * 1.45);
            // From a wide turn at the feet up to the chest, where it goes in.
            let path = |u: f32| {
                let v = head - (0.75 - 0.35 * s) * (1. - u);
                let near = smooth(v / 0.78);
                body.wrap(
                    i,
                    v,
                    turn + 4.2 * v,
                    (2.25 - 1.95 * near * near) * full.sqrt(),
                )
            };
            let a = 0.80 * smooth(s * 8.) * smooth((1. - s) * 3.);
            let wide = 0.15 * full;
            self.breath_ribbon(i as f32 * 2.3, tones[i % 3], path, |u| {
                let v = head - (0.75 - 0.35 * s) * (1. - u);
                (a * smooth(v * 9.), wide * (1. - 0.5 * smooth(v / 0.8)))
            });
        }
        for i in 0..5 + 4 * level {
            let k = seed + i * 61;
            let u = (t * 1.3 - 0.35 * rand(k)).clamp(0., 1.);
            let swell = (1.9 - 1.5 * u) * full;
            let p = body.wrap(i, 0.8 * u, TAU * rand(k + 1) + 3. * u, swell);
            self.breath_leaf(p, 0.06, 2. * u + k as f32, tones[i % 3], hump(u));
        }
        // Where they went in, the chest takes up the light.
        let lit = smooth((t - 0.35) * 3.) * smooth((1. - t) * 3.);
        self.halo(
            body.chest() - self.cam.eye * 0.2,
            0.75 * full,
            GLOW.extend(0.5 * lit),
        );
    }
}
