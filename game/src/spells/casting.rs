//! An Orb or a Lance that grows in the hand for as long as the cast takes, and falls apart when
//! the cast is broken off. Shader kinds 160, 162, 163, 173 and 175.
use crate::{
    draw::*,
    sim::{DT, Snapshot, Spell::*, memory::Growth, play::Action, size},
    spells::{
        beam::{PINK, smooth},
        healing::hump,
        lance::{LENGTH, marks},
        magic::FROST,
    },
};
use glam::{Vec2, Vec3, vec4};
use std::f32::consts::TAU;

/// Where a shot starts: before the body and beside its middle line, as in the simulation.
const AHEAD: f32 = 0.68;
const ASIDE: f32 = 0.145;
const ORB_HIGH: f32 = 1.29;
const LANCE_HIGH: f32 = 1.12;
/// Share of the spear in front of the hand.
const GRIP: f32 = 0.58;
/// Ticks before the shot in which the hand brings it to its start.
const AIMING: f32 = 9.;

fn launch(at: Vec2, dir: Vec2, hand: usize, high: f32) -> Vec3 {
    let arm = if hand == 0 { -ASIDE } else { ASIDE };
    pos(at + dir * AHEAD + dir.perp() * arm, high)
}
/// Size of an orb and length of a spear against the finished one.
fn orb_grown(q: f32) -> f32 {
    0.18 + 0.82 * q.powf(0.85)
}
fn spear_grown(q: f32) -> f32 {
    smooth(q / 0.10) * (0.14 + 0.86 * q)
}

impl Frame {
    pub(crate) fn growing(&mut self, id: usize, state: &Snapshot) {
        let Some(play) = &state.play else { return };
        let (body, a) = (&play.fighters[id], &state.actors[id]);
        let h = body.gesture;
        let Some(Action::Cast(spell @ (Orb | Lance))) = h.action else {
            return;
        };
        if body.progress().is_none() || h.due == 0 {
            return;
        }
        let age = self.ticks(h.age);
        let q = (age / h.due as f32).min(1.);
        let ready = smooth((age - (h.due as f32 - AIMING)) / (AIMING - 1.));
        let hand = h.lead();
        let palm = self.hands[id][hand];
        let level = usize::from(h.power.clamp(1, 3));
        if spell == Orb {
            let start = launch(a.at, a.dir, hand, ORB_HIGH);
            let at = (palm + pos(a.dir, 0.) * 0.1 + UP * 0.04).lerp(start, ready);
            self.orb_seed(at, a.dir, q, level, id * 311);
        } else {
            // The same seed as the shot, so that the same spear leaves the hand.
            let born = state.tick + h.due - h.age;
            let seed = born as usize + id * 193 + hand * 47;
            let start = launch(a.at, a.dir, hand, LANCE_HIGH);
            self.spear_seed(palm, start, ready, a.dir, q, level, seed);
        }
    }

    fn orb_seed(&mut self, at: Vec3, dir: Vec2, q: f32, level: usize, seed: usize) {
        let t = self.time;
        let s = size(level as u8);
        let r = 0.29 * s * orb_grown(q);
        let near = flat(at);
        self.glow(
            near,
            near,
            PINK * (0.22 + 0.42 * q),
            (0.7 + 0.5 * q) * s.sqrt(),
        );
        self.halo(at, 2.3 * r, (PINK * 1.5).extend(0.12 + 0.10 * q));
        // Strands of plasma are drawn out of the air and wind up on the orb.
        let (right, up, eye) = (self.cam.right, self.cam.up, self.cam.eye);
        let n = 2 + 2 * level;
        for i in 0..n {
            let clock = t * (1.15 + 0.35 * rand(i + seed)) + i as f32 / n as f32;
            let k = seed + i * 53 + clock as usize * 719;
            let run = clock.fract();
            let tilt = circle(TAU * rand(k + 1));
            let far = (0.42 + 0.28 * rand(k + 2)) * (0.6 + 0.4 * s);
            let path = |u: f32| {
                let v = (run * 1.35 - 0.35 * (1. - u)).clamp(0., 1.);
                let turn = circle(TAU * rand(k) + 3.4 * v);
                let q = r * 0.75 + (far - r * 0.75).max(0.) * (1. - v).powf(1.4);
                let (x, y) = (turn.x * q, turn.y * q);
                let flat = right * x + up * y;
                at + flat + eye * ((x * tilt.x + y * tilt.y) * 0.6)
            };
            let c = vec4(0.8, 0., 0., (0.45 + 0.55 * q) * smooth(hump(run) * 1.8));
            self.strip(16, c, 173., rand(k + 8) * 40., |u| {
                let along = path((u + 0.03).min(1.)) - path((u - 0.03).max(0.));
                let w = eye.cross(along).normalize_or_zero();
                let wide = (0.085 + 0.04 * s) * (0.3 + 0.7 * hump(u));
                (path(u), w * wide)
            });
        }
        self.ball(at, dir, s * orb_grown(q), q, smooth(q / 0.08));
        for i in 0..5 + 5 * level {
            let clock = t * 1.5 + rand(i + seed + 7);
            let k = seed + i * 31 + clock as usize * 409;
            let u = clock.fract();
            let d = circle(TAU * rand(k));
            let d = right * d.x + up * d.y + eye * (rand(k + 1) - 0.5);
            let far = 0.55 + 0.5 * rand(k + 2) * s;
            let p = at + d * (r + (far - r).max(0.) * (1. - u * u));
            self.flare(
                p,
                d * (0.10 * u),
                0.016,
                vec4(2.4, 0.25, 1.1, hump(u) * (0.4 + 0.6 * q)),
            );
        }
    }
    /// The round head of an orb. `s` is its size against a level 1 orb.
    fn ball(&mut self, at: Vec3, dir: Vec2, s: f32, q: f32, a: f32) {
        let side = self
            .cam
            .eye
            .cross(pos(dir, 0.))
            .normalize_or(self.cam.right);
        let axis = side.cross(self.cam.eye).normalize_or(self.cam.up);
        let c = vec4(q, 0., 0., a);
        let t = self.time;
        self.ice_card(175., at, axis, side, [-0.52, 0.52], 0.64, s, c, t);
    }

    #[allow(clippy::too_many_arguments)]
    fn spear_seed(
        &mut self,
        palm: Vec3,
        start: Vec3,
        ready: f32,
        dir: Vec2,
        q: f32,
        level: usize,
        seed: usize,
    ) {
        let t = self.time;
        let s = size(level as u8);
        let d = pos(dir, 0.);
        let length = LENGTH * s * spear_grown(q);
        let tip = (palm + d * (length * GRIP)).lerp(start, ready);
        let middle = tip - d * (length * GRIP);
        self.glow(
            flat(tip - d * length),
            flat(tip),
            FROST * (0.04 + 0.08 * q),
            0.8 * s,
        );
        if length > 0.12 {
            self.spear(tip, d, length, s, seed as f32, marks(seed, 0.));
        }
        let (right, up, eye) = (self.cam.right, self.cam.up, self.cam.eye);
        // Frost creeps out of the palm. It thins as the spear takes it up.
        for i in 0..3 {
            let clock = t * 1.3 + i as f32 / 3.;
            let k = seed % 997 + i * 61 + clock as usize * 83;
            let u = clock.fract();
            let r = (0.16 + 0.16 * u) * s.sqrt();
            let c = vec4(
                0.08 + 0.34 * u,
                0.,
                marks(k, 0.),
                0.5 * hump(u) * (1. - 0.6 * q),
            );
            let p = middle - UP * (0.18 * u) + eye * 0.12;
            self.ice_card(163., p, right, up, [-1., 1.], 0.8, r, c, 0.);
        }
        // Splinters fly in and join the shaft, more of them for a strong lance.
        for i in 0..5 + 5 * level {
            let clock = t * (1.25 + 0.5 * rand(i)) + rand(i + 11);
            let k = i * 97 + clock as usize * 353;
            let u = clock.fract();
            let goal = tip - d * (length * rand(k));
            let turn = circle(TAU * rand(k + 1) + 2.2 * u);
            let away = right * turn.x + up * turn.y;
            let p = goal + away * ((0.25 + 0.45 * rand(k + 2)) * s.sqrt() * (1. - u * u));
            let axis = (d + away * (1.3 * (1. - u))).normalize();
            let size = (0.028 + 0.04 * rand(k + 3)) * s.sqrt() * (0.5 + 0.5 * q);
            self.ice_chip(p, axis, size, t * 5. + k as f32, k, smooth(hump(u) * 2.));
        }
    }

    /// What is left of a cast that was broken off, for a quarter of a second.
    pub(crate) fn broken_cast(&mut self, g: Growth, ticks: u32) {
        let t = self.ticks(ticks + 1) * DT;
        let s = size(g.stack);
        let level = usize::from(g.stack.clamp(1, 3));
        let q = g.age as f32 / g.due.max(1) as f32;
        let fade = smooth((0.27 - t) / 0.16);
        if fade <= 0. {
            return;
        }
        let (right, up, eye) = (self.cam.right, self.cam.up, self.cam.eye);
        let d = pos(g.dir, 0.);
        let near = flat(g.at);
        if g.spell == Orb {
            let r = 0.29 * s * orb_grown(q);
            self.glow(near, near, PINK * (0.9 * q * fade), s);
            self.ball(
                g.at,
                g.dir,
                s * orb_grown(q) * (1. - 0.75 * smooth(t / 0.16)),
                0.3 * q,
                fade,
            );
            // It uncoils: strands whip outward and thin away.
            let n = 4 + 2 * level;
            for i in 0..n {
                let k = g.owner * 311 + i * 71;
                let turn = TAU * (i as f32 + 0.6 * rand(k)) / n as f32;
                let out = r + (0.12 + 0.42 * rand(k + 1)) * s.sqrt() * smooth(t / 0.25);
                let path = |u: f32| {
                    let a = circle(turn + (0.4 + 1.3 * rand(k + 5)) * u + 3. * t);
                    let far = r * 0.6 + (out - r * 0.6) * u;
                    g.at + (right * a.x + up * a.y) * far - UP * (1.5 * t * t * u)
                };
                let c = vec4(0.8, 0., 0., fade * (0.4 + 0.6 * q));
                self.strip(12, c, 173., rand(k + 3) * 40., |u| {
                    let along = path((u + 0.04).min(1.)) - path((u - 0.04).max(0.));
                    (
                        path(u),
                        eye.cross(along).normalize_or_zero() * (0.06 * hump(u)),
                    )
                });
                self.ember(path(1.), PINK, k, t, 0.42);
            }
            return;
        }
        let length = LENGTH * s * spear_grown(q);
        self.glow(near, near, FROST * (0.10 * fade), s);
        let tip = g.at + d * (length * GRIP);
        let n = 5 + (length * 5.) as usize;
        for i in 0..n {
            let k = g.owner * 193 + i * 83;
            let along = (i as f32 + rand(k)) / n as f32;
            let a = circle(TAU * rand(k + 1));
            let kick =
                (right * a.x + up * a.y) * (0.5 + 1.1 * rand(k + 2)) + d * (0.6 * rand(k + 3));
            let p = tip - d * (length * along) + kick * t - UP * (4.5 * t * t);
            let axis = (d + kick * (2.5 * t)).normalize();
            let size = (0.07 + 0.08 * rand(k + 4)) * s.sqrt();
            self.ice_chip(p, axis, size, 9. * t + k as f32, k, fade);
        }
        let c = vec4(0.05 + t, 0., marks(g.owner * 7 + 3, 0.), 0.6 * fade);
        let r = (0.3 + 0.8 * t) * s;
        self.ice_card(163., g.at + eye * 0.2, right, up, [-1., 1.], 0.8, r, c, 0.);
    }
}
