use crate::{
    draw::*,
    sim::{Effect, Kind, Snapshot, orb_time},
    spells::beam::{GOLD, PINK, hits_rock, smooth, stone_contact},
};
use glam::{vec3, vec4};

impl Frame {
    pub(crate) fn orb_launch(&mut self, v: Effect) {
        let p = pos(v.a, 1.32);
        let forward = pos(v.b, 0.);
        let side = self.cam.eye.cross(forward).normalize_or_zero();
        let u = v.progress();
        let energy = (1. - u).powi(4);
        self.glow(v.a, v.a, PINK * energy * 0.85, 1.22);
        self.halo(p, 0.61, (PINK * 2.1).extend(energy * 0.73));
        self.halo(p, 0.24, vec4(3., 1.82, 2.4, energy));
        for i in 0..9 {
            let sign = if i % 2 == 0 { 1. } else { -1. };
            let d = side * sign * (0.18 + rand(i + 77) * 0.62) + forward * (0.74 + rand(i) * 0.8);
            self.ember(p + d * 0.26, PINK, i + 79, v.age, 0.21);
        }
    }

    pub(crate) fn orb(&mut self, v: Effect) {
        if v.a.distance(self.cam.center)
            > self
                .cam
                .width
                .hypot(self.cam.width / self.cam.ratio / self.cam.eye.y)
                * 0.5
                + 4.
        {
            return;
        }
        let p = pos(v.a, 1.29);
        let forward = pos(v.b, 0.);
        let side = self.cam.eye.cross(forward).normalize_or_zero();
        // In the training grounds the orb has grown in the hand and leaves at its full size, with
        // its round head where the hand held it.
        let s = if self.grounds {
            v.size()
        } else {
            // Strong bolts swell evenly behind the nose as they leave the hand.
            1. + (v.size() - 1.) * (v.flight / 1.8).min(1.)
        };
        let p = if self.grounds {
            p + forward * ((s - 0.47) * (1. - smooth(v.flight / 1.8)))
        } else {
            p
        };
        let long = 2.65 + 0.8 * (1. - smooth(orb_time(v.flight) / 0.15));
        let reach = if s == 1. {
            v.flight.min(long)
        } else {
            let trail = ((v.flight + 0.47) / s - 0.47).min(long);
            trail.max(v.flight.min(1.05))
        };
        let reach = if self.grounds { reach.max(1.05) } else { reach };
        let tip = p + forward * 0.47;
        let back = if s == 1. {
            p - forward * reach
        } else {
            tip - forward * (reach + 0.47) * s
        };
        // A tail cut short by the hand narrows to it.
        let pinch = if s == 1. {
            0.
        } else {
            1. - smooth((reach - 1.2) / 1.4)
        };
        let w = side * (0.68 * s);
        self.glow(
            v.a - v.b * 0.18,
            v.a - v.b * reach.min(1.72),
            PINK * 1.31,
            1.42 * s,
        );
        self.glow(
            v.a,
            v.a - v.b * reach.min(1.2),
            vec3(1.2, 0.038, 0.37),
            0.72 * s,
        );
        self.halo(
            p - forward * (0.32 * s),
            0.99 * s,
            (PINK * 1.7).extend(0.35),
        );
        self.panel(
            [back - w, back + w, tip + w, tip - w],
            vec4(reach, pinch, 0., 1.),
            19.,
            self.time,
        );
        for (i, offset) in [-0.13, 0.045, 0.16].into_iter().enumerate() {
            let lag = 1.38 + 0.17 * i as f32;
            let len = (v.flight - lag).clamp(0., [2.43, 1.81, 1.29][i]);
            if len > 0. {
                let q = p - forward * lag + side * offset * s;
                self.flare(q, -forward * len, 0.031 * s, vec4(2., 0., 0.69, 0.24));
                self.flare(q, -forward * len, 0.012 * s, vec4(3., 0.16, 1.36, 0.96));
            }
        }
    }

    pub(crate) fn orb_wake(&mut self, v: Effect, age: f32) {
        let forward = pos(v.b, 0.);
        let across = forward.cross(UP);
        let origin = pos(v.a, 0.018) - forward * v.flight;
        let last = (v.flight * 6.) as usize;
        let elapsed = orb_time(v.flight) + age;
        for i in last.saturating_sub(84)..last {
            let distance = (i as f32 + rand(i + 43)) / 6.;
            let dt = elapsed - orb_time(distance);
            if i % 2 == 0 {
                let at = origin
                    + forward * distance
                    + across * (rand(i + 677) - 0.5) * 0.65
                    + UP * (1.03 + rand(i + 23) * 0.44);
                self.ember(at, PINK, i + 898, dt, 0.28);
            }
            if dt > 0.31 {
                continue;
            }
            let fade = smooth(dt * 60.) * (1. - smooth(dt * 4.4));
            for sign in [-1., 1.] {
                let n = if sign < 0. { i + 866 } else { i };
                let side = across * sign;
                let base = origin + forward * distance + side * (0.54 + 0.27 * rand(n + 756));
                let lit = PINK * 0.87 * (-dt * 29.).exp();
                for blade in 0..4 {
                    let k = n * 7 + blade;
                    let root =
                        base + side * (rand(k + 343) - 0.5) * 0.26 + forward * 0.14 * rand(k + 411);
                    let d = (forward * (0.26 + rand(k + 634) * 0.58)
                        + side * (0.05 + rand(k + 32) * 0.23)
                        + UP * (0.08 + 0.21 * rand(k + 10)))
                        * fade;
                    let w = across * (0.018 + 0.024 * rand(k + 155));
                    let bend = root + d * 0.37 + UP * 0.056 * fade;
                    let tint =
                        vec3(0.041, 0.044, 0.013) * (0.4 + rand(k + 423)) + lit * rand(k + 899);
                    self.tri([root - w, bend + w, root + d], tint.extend(fade));
                    self.tri([root - w, bend - w, root + d], (tint * 0.37).extend(fade));
                }
                if n % 2 == 0 {
                    let q = origin
                        + forward * (distance + dt)
                        + side * dt * (1. + rand(n + 46) * 3.)
                        + UP * dt * (2.9 - 9.2 * dt);
                    self.flare(
                        q,
                        forward * (0.044 + rand(n) * 0.09) + UP * 0.014,
                        0.018,
                        color(0x1f141c, fade),
                    );
                }
            }
        }
    }

    pub(crate) fn orb_hit(&mut self, v: Effect, state: &Snapshot) {
        if v.power == 0. {
            return;
        }
        let ward = matches!(v.kind, Kind::OrbWard);
        let tint = if ward { GOLD } else { PINK };
        let rock = if state.play.is_some() {
            v.direct
                .map(|i| &state.actors[i])
                .filter(|p| p.kind == crate::sim::Body::Rock)
        } else {
            state.actors.iter().find(|p| hits_rock(v, p))
        };
        let dir = pos(v.b, 0.);
        let side = self.cam.eye.cross(dir).normalize_or_zero();
        let normal = if v.height > 0. {
            -dir
        } else if let Some(p) = rock {
            pos((v.a - p.at).normalize_or_zero(), 0.)
        } else {
            pos(v.ward_normal.unwrap_or(-v.b), 0.)
        };
        let end = if v.height > 0. {
            pos(v.a, v.height)
        } else {
            rock.map_or(pos(v.a, 1.29), |p| stone_contact(v, *p))
        };
        let point = end + self.cam.eye * 0.31;
        let t = v.age;
        let release = (t - 0.054).max(0.);
        let light = (1. - smooth(t / 0.28)).powi(2);
        if light > 0. {
            self.glow(v.a, v.a, tint * 1.86 * light, 1.84);
        }
        let tail = v.flight.min(1.47) * (1. - smooth(t / 0.033));
        if tail > 0. {
            let a = pos(v.a, 1.29) - dir * tail;
            for i in 0..11 {
                let spread = rand(i + 38) - 0.5;
                let end = point + side * spread * 0.32;
                let back = a.lerp(end, rand(i + 10) * 0.49) + side * spread * 0.54;
                let width = (1. - spread.abs()) * tail * 0.062;
                self.flare(end, back - end, width, vec4(2.3, 0., 0.64, 0.61));
                if spread.abs() < 0.3 {
                    self.flare(
                        end,
                        (back - end) * 0.81,
                        width * 0.56,
                        vec4(2.4, 1.46, 2., 0.85),
                    );
                }
            }
        }
        if rock.is_some() {
            self.quarry(end, -normal, t, release);
        }
        self.spray(point, normal, tint, t, release);
        self.contact_light(point, side, tint, 1.31 - light * 0.27, t, release);
    }
}
