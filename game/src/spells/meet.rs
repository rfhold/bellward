//! Where spells meet and what is left of them: two Beams, a Beam and a Heal, a step through the air,
//! and lightning that runs on through water and frost.
use crate::{
    draw::*,
    sim::{DT, Effect, play::Cue},
    spells::{
        balm::{LIGHT, breath},
        beam::{GOLD, smooth},
        bolt::{Wire, grow},
        healing::hump,
        plasma::HOT,
        storm::{GLEAM, cast_seed},
        weft::round,
    },
};
use glam::{Vec2, vec3};
use std::f32::consts::TAU;

impl Frame {
    /// Two Beams that press against each other, or a Beam that a Heal takes in. `v.b` points to the other.
    pub(crate) fn beam_clash(&mut self, v: Effect, healing: bool) {
        let at = pos(v.a, 1.25);
        let axis = pos(v.b, 0.).normalize_or(self.cam.right);
        if !healing {
            // Neither gives way: both break and are thrown out sideways between them.
            let press = 0.85 + 0.3 * self.throb(311);
            self.plasma_glow(v.a, v.a, 0.85 * press, 1.5);
            self.breaks(at - axis * 0.10, -axis, 0.92, 0., 1., 311);
            self.breaks(at + axis * 0.10, axis, 0.92, 0., 1., 1777);
            self.churn(at, 0.50 * press, 8., 1., 97);
            self.blush(at, 0.62, HOT, 0.30 * press);
            return;
        }
        // The plasma breaks on it, and the slow light behind takes up what comes through.
        self.plasma_glow(v.a, v.a, 0.42, 1.2);
        let near = v.a + v.b * 0.5;
        self.glow(near, near, LIGHT * (0.34 * self.dim(near).sqrt()), 1.3);
        self.breaks(at - axis * 0.06, -axis, 0.72, 0., 1., 311);
        let beat = breath(self.time, 0.2);
        for i in 0..9 {
            let clock = self.time * (0.75 + 0.3 * rand(i)) + 0.382 * i as f32;
            let k = 500 + i * 61 + (clock as usize % 128) * 19;
            let u = clock.fract();
            let out = round(axis, TAU * (0.382 * i as f32 + 0.3 * rand(k)));
            let p = at + axis * (0.12 + 0.34 * u) + out * (0.04 + 0.26 * smooth(1.4 * u));
            let mut m = self.balm(k, p, 0.25 + 0.15 * u, 1.05 - 0.35 * u, 0.45 + 0.2 * beat);
            (m.cover, m.worn) = (0.62 * hump(u.powf(0.7)), 0.1 + 0.4 * u);
            self.gas(m);
        }
        self.blush(
            at + axis * 0.16,
            0.36,
            vec3(0.9, 1.05, 0.42),
            0.55 + 0.15 * beat,
        );
        for i in 0..7 {
            let clock = self.time * (0.8 + 0.4 * rand(i + 60)) + rand(i * 7);
            let k = 1900 + i * 47 + (clock as usize % 128) * 23;
            let u = clock.fract();
            let out = round(axis, TAU * rand(k)) * ((0.15 + 0.55 * rand(k + 1)) * smooth(u));
            let p = at + axis * (0.1 + 0.35 * u) + out + UP * (0.25 * u);
            self.grain(p, 0.018 + 0.014 * rand(k + 2), 0.7, hump(u));
        }
    }

    /// A step through the air. Whoever takes it falls in on themselves, tears along the way and is let go
    /// at its end. Without a way only the end shows.
    pub(super) fn blinked(&mut self, cue: Cue) {
        const PULL: f32 = 0.045;
        let t = self.ticks(cue.age) * DT;
        let seed = cast_seed(cue.at, cue.owner as u32) % 4096 * 31;
        let (from, d) = (pos(cue.at, 0.95), pos(cue.end - cue.at, 0.));
        let long = d.length();
        let end = from + d;
        let light = (1. - smooth(t / 0.28)).powi(2);
        if long > 0.1 {
            let way = d / long;
            if t < PULL {
                self.collapses(from, way, 0.24, t / PULL, seed);
            }
            self.puff_after(from, 0.62, (t - PULL) / 0.20, seed + 5);
            let n = (long * 5.).ceil().min(30.) as usize;
            for i in 0..n {
                let k = seed + 100 + i * 59;
                let u = (i as f32 + rand(k)) / n as f32;
                // It runs along the way faster than anybody sees.
                let since = t - 0.05 * u;
                let off = round(way, TAU * rand(k + 1)) * (0.20 * rand(k + 2));
                self.torn_off(from + d * u + off, way, 0.80 - 0.25 * u, since, k);
                if i % 3 == 0 {
                    let out = round(way, TAU * rand(k + 3));
                    let r = 0.014 + 0.018 * rand(k + 4).powi(2);
                    self.droplet(from + d * u, out * 1.6 + way * 4., since, 0.34, r);
                }
            }
            self.plasma_glow(cue.at, cue.end, 0.55 * light, 1.1);
        } else {
            self.plasma_glow(cue.end, cue.end, 0.55 * light, 1.2);
        }
        // It opens round the body and leaves it in sight.
        let late = if long > 0.1 { PULL } else { 0. };
        if t >= late {
            self.bursts(end, UP, 0.80, t - late, Some((end, 0.72)), seed + 9);
        }
    }

    /// Lightning that has met water runs over it to whoever swims there.
    pub(super) fn conducted(&mut self, cue: Cue) {
        let e = self.ticks(cue.age);
        let d = cue.at - cue.end;
        let long = d.length();
        let seed = cast_seed(cue.end, cue.owner as u32 * 7 + 1);
        for (j, start, power) in [(0, 0., 1.), (1, 5., 0.55)] {
            let now = e - start;
            if !(0. ..5.).contains(&now) {
                continue;
            }
            let i = now as usize;
            let (thin, lit) = ([1., 0.85, 0.5, 0.3, 0.2][i], [1., 1., 0.85, 0.5, 0.32][i]);
            let k = seed + 701 * j;
            let w = Wire {
                wide: 0.024 * power * thin,
                tip: 0.017 * power * thin,
                lit,
                glow: 0.075 * thin.powf(0.4),
                gone: if now < 3. { 0. } else { 0.18 * (now - 2.) },
                key: k,
            };
            if long < 0.3 {
                // It struck right here and leaves on all sides.
                self.nibbles(cue.at, Vec2::X, 0.9, 6, lit, k);
            } else {
                let line = self.creep(cue.end, d, 0.20, seed + 2, k + 3);
                let n = if now < 3. {
                    (2. * long).min(9.) as usize
                } else {
                    0
                };
                let limbs = grow(line, UP, n, 2, 1.1, 0.045, k + 4);
                self.tree(&limbs, w, 1.);
            }
            self.flash(cue.end, cue.at, GLEAM * (0.75 * power * thin), 1.6);
        }
    }
    /// Somebody covered in frost is struck: the charge leaves over the ice round their feet.
    pub(super) fn frost_arcs(&mut self, v: Effect) {
        let seed = v.owner * 131 + 7;
        let now = (self.time * 15.) as usize % 4096;
        for i in 0..4 {
            // One of them is always there, the others come and go.
            let (k, lit) = match self.beat(i, seed, 9., 0.6) {
                Some(on) => on,
                None if i == 0 => (seed + now * 37, 0.8),
                None => continue,
            };
            let turn = circle(TAU * rand(k));
            let long = 0.55 + 1.0 * rand(k + 1).powi(2);
            let line = self.creep(v.a + turn * 0.28, turn * long, 0.24, k + 2, k + 3);
            let limbs = grow(line, UP, 2, 2, 0.6, 0.045, k + 4);
            let w = Wire {
                wide: 0.010 + 0.007 * rand(k + 5),
                tip: 0.002,
                lit: 0.92 * lit,
                glow: 0.05,
                gone: 0.,
                key: k,
            };
            self.tree(&limbs, w, 1.);
        }
    }
    /// A ward shows where something breaks on it: warm light, soft and without a shape.
    pub(super) fn ward_warmth(&mut self, p: glam::Vec3, s: f32, a: f32) {
        self.blush(p, 0.95 * s, GOLD, 0.34 * a);
        self.blush(p, 0.40 * s, GOLD, 0.45 * a);
    }
}
