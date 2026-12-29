use crate::{
    draw::*,
    sim::{
        Effect,
        Kind::{Ray, Tail},
        Snapshot,
        Spell::*,
    },
    spells::beam::{PINK, smooth},
    spells::magic::{FROST, MINT},
};
use glam::{Vec3, vec3};
use std::f32::consts::{PI, TAU};

pub(crate) fn entry(ray: Effect) -> Vec3 {
    let depth = if matches!(ray.kind, Ray(Beam) | Tail(Beam)) {
        0.18
    } else {
        0.
    };
    pos(ray.b + ray.heading() * depth, ray.height.max(0.12))
}

impl Frame {
    pub(crate) fn character_impact(&mut self, state: &Snapshot, id: usize, joints: &[Vec3; 17]) {
        let contact = |e: &&Effect| {
            matches!(e.kind, Ray(Beam | Link | Ice) | Tail(Beam | Ice))
                && e.direct == Some(id)
                && e.arrived()
                && !e.quenched
        };
        let Some(&ray) = state.effects.iter().find(contact).or_else(|| {
            state
                .beam_history
                .iter()
                .map(|(_, e)| e)
                .chain(&state.stream_history)
                .filter(contact)
                .max_by_key(|e| e.born)
        }) else {
            return;
        };
        let fade = smooth(1. - self.ticks(state.tick.saturating_sub(ray.born)) / 12.);
        if fade <= 0. || ray.b.distance_squared(state.actors[id].closest(ray.b)) > 1. {
            return;
        }
        let (tint, intensity) = match ray.kind {
            Ray(Beam) | Tail(Beam) => (PINK, 1.18),
            Ray(Link) => (MINT, 0.87),
            _ => (FROST, 0.66),
        };
        if matches!(ray.kind, Ray(Link)) {
            self.heal_touch(id, state, intensity * fade);
            return;
        }
        self.character_light[id] = tint.extend(intensity * fade).to_array();
        let chest = joints[2].lerp(joints[3], 0.24);
        let up = (joints[3] - joints[0]).normalize_or(UP);
        let dir = pos(ray.heading(), 0.);
        let across = up.cross(dir).normalize_or(self.cam.right);
        let forward = across.cross(up).normalize_or(dir);
        let origin = entry(ray) + UP * self.rise(ray.a, ray.lift);
        let time = self.time + id as f32 * 0.71;
        let energy = intensity * fade;
        self.halo(
            chest + self.cam.eye * 0.27,
            0.96 * state.actors[id].bulk(),
            tint.extend(0.29 * energy),
        );
        if matches!(ray.kind, Ray(Ice) | Tail(Ice)) {
            for j in 0..11 {
                let t = (time * (0.97 + rand(j) * 1.36) + rand(j + 6)).fract();
                let lift = (rand(j + 7) - 0.72) * 1.37;
                let side = if j % 2 == 0 { -1. } else { 1. };
                let at = origin.lerp(chest, t)
                    + across * (side * (PI * t * 0.74).sin() * 0.44)
                    + UP * (lift * t)
                    + forward * (t * t * 0.39);
                self.fog(
                    at,
                    0.19 + 0.35 * t,
                    tint,
                    0.76 * energy * (t * PI).sin(),
                    j + 442,
                );
            }
            return;
        }

        let core = vec3(2.19, 0.15, 0.69);
        // Split the jet around the shoulders, keeping a continuous connection to the hit.
        for i in 0..14 {
            let k = i * 137 + id * 13;
            let fan = i < 4;
            let sign = if i % 2 == 0 { -1. } else { 1. };
            let phase = (time * 1.78 * (0.76 + rand(k + 5) * 0.55) + i as f32 * 0.382).fract();
            let curl = phase * TAU + rand(k) * TAU;
            let arc = if fan {
                2.26 + 0.27 * curl.sin()
            } else {
                2.43 + rand(k + 2) * 1.27
            };
            let height = if fan {
                if i < 2 { 0.43 } else { -0.58 }
            } else if i % 3 == 0 {
                -0.64
            } else {
                rand(k + 4) * 1.02 - 0.44
            };
            let path = |t: f32| {
                let angle = t * arc;
                let r = 0.29 + (0.12 + 0.11 * rand(k + 9)) * t + 0.046 * (t * 7. + curl).sin();
                let lift = height * t + 0.105 * (t * 5.2 + curl).sin();
                let edge = chest
                    + (across * (sign * angle.sin()) - forward * angle.cos()) * r
                    + up * lift
                    + dir * t * t * 0.15;
                origin.lerp(edge, smooth(t * 5.))
            };
            let strength = energy
                * if fan {
                    0.62 + 0.14 * curl.sin()
                } else {
                    (phase * PI).sin()
                };
            let eye = self.cam.eye;
            let ribbon = |t: f32| {
                let u = if fan {
                    t
                } else {
                    (phase * 1.36 - 0.36 * (1. - t)).clamp(0., 1.)
                };
                let p = path(u);
                let w = eye
                    .cross(path(u + 0.015) - path(u - 0.015))
                    .normalize_or(up);
                (p, w * (PI * t).sin() * if fan { 0.22 } else { 0.15 })
            };
            self.strip(12, tint.extend(0.81 * strength), 40., k as f32, ribbon);
            self.strip(12, core.extend(0.85 * strength), 2., 0., |t| {
                let (p, w) = ribbon(t);
                (p, w * 0.13)
            });
            let tip = path(phase);
            self.halo(tip, 0.22, core.extend(strength * 0.49));
        }
    }
}
