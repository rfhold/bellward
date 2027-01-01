//! An Orb or a Lance that grows in the hand for as long as the cast takes, and falls apart when
//! the cast is broken off. Shader kinds 160, 162, 163 and those of `weft`.
use crate::{
    draw::*,
    sim::{DT, Snapshot, Spell::*, memory::Growth, play::Action, size},
    spells::{
        beam::smooth,
        healing::hump,
        lance::{LENGTH, marks},
        magic::FROST,
        orb::ORB,
        plasma::HOT,
        spar::strong,
        weft::round,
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
        if let Some(Action::Cast(spell @ (Beam | Nova))) = h.action
            && h.release == 0
            && h.age < h.due
        {
            self.pulled_in(id, state, spell == Nova);
            return;
        }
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
            // It gathers beside the body and on the camera's side of it, where the player can see
            // it, and slides to where the shot starts.
            let side = pos(a.dir, 0.) * 0.34 + UP * 0.16;
            let seen = palm.lerp(start, 0.62) + side + self.cam.eye * 0.55;
            let at = seen.lerp(start, ready.powi(2));
            self.orb_seed(at, a.dir, (q, h.due as f32 / 16.), level, id * 311);
        } else {
            // The same seed as the shot, so that the same spear leaves the hand.
            let born = state.tick + h.due - h.age;
            let seed = born as usize + id * 193 + hand * 47;
            let start = launch(a.at, a.dir, hand, LANCE_HIGH);
            self.spear_seed(palm, start, ready, (a.dir, hand), q, level, seed);
        }
    }

    /// Before a Beam or a Nova everything runs in to the caster.
    fn pulled_in(&mut self, id: usize, state: &Snapshot, nova: bool) {
        let Some(play) = &state.play else { return };
        let (h, a) = (play.fighters[id].gesture, &state.actors[id]);
        let q = smooth(self.ticks(h.age) / h.due as f32);
        let s = size(h.power).sqrt();
        let at = if nova {
            pos(a.at, 0.95)
        } else {
            self.hands[id][h.lead()]
        };
        if !nova {
            self.plasma_glow(a.at, a.at, 0.35 * q, 0.9 * s);
            self.inflow(at, 0.07 * s, 0.75 * s, 3.4 * q, 0.4 * q, id * 311);
            self.knot(at, pos(a.dir, 0.), s, q, id * 37 + 5);
            return;
        }
        // It is drawn into the body, which is about to let go of it.
        self.plasma_glow(a.at, a.at, 0.45 * q, 1.2 * s);
        self.inflow(at, 0.16 * s, 1.35 * s, 3.0 * q, 0.8 * q, id * 311);
        self.churn(at, 0.30 * s, 8., smooth(1.6 * q - 0.4), id * 37 + 5);
        self.blush(at, 0.5 * s, HOT, 0.45 * q * q);
    }

    fn orb_seed(&mut self, at: Vec3, dir: Vec2, (q, long): (f32, f32), level: usize, seed: usize) {
        let s = size(level as u8);
        let r = ORB * s * orb_grown(q);
        let near = flat(at);
        let beat = 0.8 + 0.4 * self.throb(seed);
        self.plasma_glow(
            near,
            near,
            (0.2 + 0.4 * q) * beat,
            (0.8 + 0.3 * q) * s.sqrt(),
        );
        // Fine streams run into it, faster and denser until it is released.
        let clock = 1.9 * long * q * (1. + 0.7 * q);
        self.inflow(at, r, 0.45 + 0.45 * s, clock, q, seed);
        self.orb_body(
            at,
            pos(dir, 0.),
            r * (0.94 + 0.12 * beat),
            1.,
            smooth(q / 0.08),
            seed,
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn spear_seed(
        &mut self,
        palm: Vec3,
        start: Vec3,
        ready: f32,
        (dir, hand): (Vec2, usize),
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
        // It rises out of the palm and hangs over the shoulder.
        let tip = tip + self.aloft(d, hand, s, level as u8) * smooth(q / 0.40);
        self.glow(
            flat(tip - d * length),
            flat(tip),
            FROST * (0.04 + 0.08 * q),
            0.8 * s,
        );
        if length > 0.12 {
            if strong(level as u8) {
                self.spar(tip, d, length, s, seed as f32, marks(seed, 0.));
            } else {
                self.spear(tip, d, length, s, seed as f32, marks(seed, 0.));
            }
        }
        let (right, up, eye) = (self.cam.right, self.cam.up, self.cam.eye);
        // Frost creeps out of the palm. It thins as the spear takes it up.
        for i in 0..3 {
            let clock = t * 1.3 + i as f32 / 3.;
            let k = seed % 997 + i * 61 + clock as usize * 83;
            let u = clock.fract();
            let r = (0.16 + 0.16 * u) * s.sqrt();
            let at = middle - UP * (0.38 * u * u) + eye * 0.12;
            let mut p = self.chill(at, right * (1.2 * r), 0.8 * r, u, k);
            p.cover = 0.34 * hump(u) * (1. - 0.4 * q);
            p.worn = 0.3 + 0.4 * u;
            self.gas(p);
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
            // It loses its hold and comes apart without force: it sinks in, sheds what it had and is gone.
            let seed = g.owner * 311 + g.age as usize * 13;
            let r = ORB * s * orb_grown(q);
            let u = t / 0.27;
            self.plasma_glow(near, near, 0.5 * q * (1. - u).powi(2), s);
            self.star(
                g.at,
                d,
                r * (1. - 0.75 * smooth(1.6 * u)),
                1.,
                1. - smooth(2. * u - 0.6),
                seed,
            );
            self.puff_after(g.at, 2.1 * r, u, seed + 3);
            for i in 0..5 + 2 * level {
                let k = seed + 50 + i * 47;
                let out = round(d, TAU * rand(k)) * rand(k + 5) + d * (rand(k + 1) - 0.4);
                let since = t - 0.05 * rand(k + 2);
                let p = g.at + out * (0.7 * r) - UP * (0.9 * since.max(0.).powi(2));
                self.torn_off(
                    p,
                    out * 0.5 - UP * 0.4,
                    (0.9 + 1.1 * rand(k + 6)) * r,
                    since,
                    k,
                );
                let size = 0.012 + 0.018 * rand(k + 3).powi(2);
                self.droplet(g.at + out * (0.5 * r), out * 1.3, since, 0.40, size);
            }
            return;
        }
        let length = LENGTH * s * spear_grown(q);
        self.glow(near, near, FROST * (0.10 * fade), s);
        let tip =
            g.at + d * (length * GRIP) + UP * (self.aloft(d, 0, s, g.stack).y * smooth(q / 0.40));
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
