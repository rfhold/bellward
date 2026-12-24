use crate::{
    draw::*,
    sim::{Body, DT, Effect, Kind::*, Snapshot, Spell::*},
    spells::beam::{PINK, smooth},
};
use glam::{Vec3, vec3, vec4};
use std::f32::consts::{PI, TAU};

pub(crate) const MINT: Vec3 = vec3(0.048, 1.14, 0.43);
pub(crate) const FROST: Vec3 = vec3(0.17, 0.71, 1.26);
const DUST: Vec3 = vec3(0.58, 0.39, 0.19);
const JADE: Vec3 = vec3(0.015, 1.32, 0.49);

pub(crate) fn stream_contact(v: Effect) -> bool {
    !v.quenched && v.arrived() && (v.direct.is_some() || v.struck.is_some())
}

pub(crate) fn stream_end(v: Effect) -> Vec3 {
    let height = if v.height > 0. && (v.arrived() || v.quenched) {
        v.height
    } else if matches!(v.kind, Ray(Ice)) {
        0.94
    } else {
        1.16
    };
    pos(v.b, height)
}

impl Frame {
    pub fn magic(&mut self, state: &Snapshot) {
        if state.play.is_some() {
            for &v in &state.stream_history {
                if v.kind == Ray(Link) {
                    self.heal_drift(v, state);
                    continue;
                }
                self.stream_drift(v, state.tick.saturating_sub(v.born));
            }
        }
        for &v in &state.effects {
            match v.kind {
                Shot(Orb) => self.along(v, |f| f.orb_wake(v, 0.)),
                OrbWard | Hit(Orb) if v.power > 0. => self.along(v, |f| f.orb_wake(v, v.age)),
                _ => {}
            }
        }
        for &v in &state.effects {
            match v.kind {
                Wave(Burst) => self.lightning_burst(v, state),
                Wave(Vortex) => self.vortex(v),
                Shot(Lance) | Hit(Lance) => self.lance(v),
                Wave(Nova) => self.nova(v, state),
                Wave(Gust) if state.play.is_some() => self.wind(v),
                Ray(Push) if state.play.is_some() => self.along(v, |f| f.wind(v)),
                Wave(Mend | Revive) if state.play.is_some() => self.heal_wave(v, state),
                Wave(Gust | Flash | Mend | Revive) => self.mist_wave(v),
                Ray(Push) => self.gust(v),
                Ray(Ice | Link) if state.play.is_none() => self.stream(v),
                Ray(Ice) => self.along(v, |f| f.snow_jet(v)),
                Ray(Link) => self.heal_beam(v, state),
                _ => {}
            }
        }
        for (j, p) in state.actors.iter().enumerate() {
            let center = pos(p.at, 0.03);
            if p.chill > 0. && (state.play.is_none() || p.kind != Body::Person) {
                self.ice_patch(center, p.radius() + 0.44, p.chill.min(1.), j);
            }
            if p.shock > 0. && p.kind == Body::Person {
                self.halo(
                    pos(p.at, self.chest(p.at, 1.03)),
                    1.6,
                    vec4(0., 0.58, 1.8, 0.13),
                );
            }
            if p.heal > 0. {
                if state.play.is_some() {
                    self.heal_glow(j, state);
                } else {
                    self.restore(center, smooth(p.heal / 0.6), j);
                }
            }
            if p.speed > 1.05
                && !state
                    .play
                    .as_ref()
                    .and_then(|play| play.fighters.get(j))
                    .is_some_and(|f| f.depth > 0. || f.roll > 0)
            {
                let dir = pos(p.locomotion.normalize_or_zero(), 0.);
                for i in 0..5 {
                    let t = (self.time * 2.65 + rand(i)).fract();
                    let q = center - dir * t * 1.52
                        + dir.cross(UP) * ((rand(i + 98) - 0.5) * 0.46)
                        + UP * t * 0.21;
                    self.fog(
                        q,
                        0.16 + t * 0.31,
                        DUST,
                        0.28 * (1. - t) * smooth(p.speed - 1.),
                        i,
                    );
                }
            }
        }
        for &v in &state.effects {
            match v.kind {
                Ward(Dome) if v.born == 0 => continue,
                Ward(s) => self.shield(v, s, state),
                WardFade => self.shield(v, Shield, state),
                _ => {}
            }
        }
        self.arcane(state);
        self.fire(state);
        for &arc in &state.discharges {
            self.lightning_chain(arc, state);
        }
        self.bulk = 1.;
        for &v in &state.effects {
            match v.kind {
                Hit(Strike) => self.lightning_strike(v),
                Hit(Burst) => self.burst_target(v, state),
                Shot(Orb) => self.orb(v),
                OrbLaunch => self.around(v, |f| f.orb_launch(v)),
                Hit(Orb) | OrbWard => self.around(v, |f| f.orb_hit(v, state)),
                Clash(other) => self.beam_clash(v, other == Link),
                Steam if state.play.is_some() => self.around(v, |f| f.vapour(v)),
                Steam => {
                    for j in 0..23 {
                        let t = (self.time * 0.99 + rand(j + 10)).fract();
                        let q = pos(v.a, 0.92 + 1.96 * t)
                            + pos(circle(rand(j + 9) * TAU), 0.) * (0.23 + t * 0.96);
                        let r = 0.34 + rand(j) * 0.51;
                        self.fog(
                            q,
                            r,
                            vec3(0.83, 0.81, 0.76),
                            (1. - t) * 0.69 * smooth((v.life - v.age) * 60.),
                            j,
                        );
                    }
                }
                Arc => {
                    for j in 0..5 {
                        self.filament(
                            pos(v.a, 0.05),
                            pos(v.a + circle(1.256 * j as f32) * 1.42, 0.05),
                            0.035,
                            j + (self.time * 12.) as usize,
                            0.85,
                        )
                    }
                }
                _ => {}
            }
        }
        for &v in &state.effects {
            if matches!(v.kind, Ward(Dome)) && v.born == 0 {
                self.shield(v, Dome, state);
            }
        }
        self.surges(state);
        self.beam_afterlight(state);
        self.flourish(state);
    }

    fn beam_clash(&mut self, v: Effect, healing: bool) {
        let at = pos(v.a, 1.25);
        let axis = pos(v.b, 0.);
        let across = axis.cross(UP);
        let counter = if healing {
            JADE
        } else {
            vec3(1.35, 0.19, 0.82)
        };
        let glow = (PINK + counter) * 0.7;
        let pulse = 0.91 + 0.09 * (self.time * 14.).sin();
        self.glow(v.a, v.a, glow, 1.64);
        self.halo(at, 0.98 * pulse, glow.extend(0.84));
        self.halo(at, 0.31 * pulse, vec4(3.8, 2.55, 3.08, 0.86));
        for j in 0..22 {
            let k = j * 47;
            let age = (self.time * (1.9 + 1.35 * rand(k)) + rand(k + 7)).fract();
            let phi = TAU * rand(k + 12) + 0.4 * age;
            let out = across * phi.cos() + UP * phi.sin();
            let sign = if j % 2 == 0 { 1. } else { -1. };
            let tint = if sign > 0. { counter } else { PINK };
            let travel = age * (1.7 - age) * (0.46 + rand(k + 5) * 0.91);
            let bent = out + axis * (sign * age * 0.47);
            let p = at + bent * travel - UP * (0.27 * age * age);
            let a = (1. - age * age) * pulse;
            self.flare(
                p,
                -bent * (0.11 + 0.16 * (1. - age)),
                0.016 + 0.018 * a,
                (tint * 2. + Vec3::splat(0.42)).extend(a),
            );
        }
    }

    fn vapour(&mut self, v: Effect) {
        let t = v.progress();
        let at = pos(v.a, 1.12);
        let axis = pos(v.b.normalize_or_zero(), 0.);
        let across = axis.cross(UP);
        let k = (v.born as usize % 2048) * 31;
        let fade = (1. - t).powi(2);
        if t < 0.17 {
            self.halo(at, 0.53 + t, vec4(2.2, 1.95, 1.67, 0.42 * fade));
        }
        for j in 0..3 {
            let seed = k + j * 191;
            let kick = (rand(seed + 14) - 0.5) * 2.;
            let side = across * kick * (1. - (1. - t).powi(4));
            let drift = axis * ((rand(seed) - 0.5) * (0.32 + t));
            let rise = UP * (0.94 + rand(seed + 27)) * t;
            let p = at + side + drift + rise;
            let r = 0.21 + 0.67 * t + rand(seed + 22) * 0.18;
            let tint = vec3(0.39, 0.62, 0.74).lerp(vec3(0.93, 0.73, 0.57), rand(seed + 8));
            self.fog(p, r, tint, fade * 0.63, seed);
            self.flare(
                p - UP * t * t * 4.2,
                (side - UP * t) * 0.14,
                0.017,
                (tint * 1.9).extend(fade),
            );
        }
    }

    pub(crate) fn fog(&mut self, p: Vec3, r: f32, pigment: Vec3, alpha: f32, seed: usize) {
        if alpha < 0.002 || r <= 0.001 {
            return;
        }
        self.card(
            p,
            self.cam.right * r * 1.17,
            self.cam.up * r,
            pigment.extend(alpha),
            39.,
            rand(seed) * 47.,
        );
    }

    pub(crate) fn mote(&mut self, p: Vec3, r: f32, c: Vec3, alpha: f32) {
        self.halo(p, r * 4.5, c.extend(alpha * 0.6));
        self.glint(p, r, (c * 1.25 + Vec3::splat(0.91)).extend(alpha));
    }

    fn restore(&mut self, center: Vec3, strength: f32, id: usize) {
        let t = self.time;
        self.glow(flat(center), flat(center), MINT * 0.58 * strength, 1.42);
        self.card(
            center,
            Vec3::X,
            Vec3::Z,
            MINT.extend(0.47 * strength),
            12.,
            0.,
        );
        for i in 0..18 {
            let k = i + id * 83;
            let u = (t * (0.49 + rand(k + 9) * 0.27) + rand(k)).fract();
            let axis = pos(circle(rand(k + 11) * TAU + u * 1.85), 0.);
            let p = center + axis * (0.34 + 0.32 * rand(k + 17) - 0.18 * u) + UP * (u * 1.94);
            let a = (u * PI).sin() * strength;
            if i % 2 == 0 {
                self.fog(p, 0.45 + 0.29 * (1. - u), MINT, a * 0.28, k);
            }
            self.mote(p, 0.027 + 0.045 * rand(k + 7), vec3(0.5, 1.7, 0.46), a);
        }
        for k in 0..2 {
            self.strip(
                35,
                (MINT * 1.36).extend(0.46 * strength),
                40.,
                k as f32,
                |u| {
                    let angle = t * 1.74 + 5.6 * u + k as f32 * PI;
                    (
                        center + pos(circle(angle) * (0.56 - 0.14 * u), u * 1.47 + 0.09),
                        UP * (0.14 * (u * PI).sin()),
                    )
                },
            );
        }
    }

    fn snow_jet(&mut self, v: Effect) {
        let start = self.hands[v.owner][v.hand];
        let axis = stream_end(v) - start;
        let run = axis.length();
        let dir = axis.normalize_or_zero();
        let side = self.cam.eye.cross(dir).normalize_or(self.cam.right);
        let time = self.time + v.owner as f32 * 0.43;
        let contact = stream_contact(v);
        self.glow(flat(start), v.b, FROST * 0.32, 1.26);
        self.halo(start, 0.41, FROST.extend(0.93));
        self.flare(
            start,
            dir * run.min(1.36),
            0.066,
            vec4(1.19, 1.85, 2.4, 0.94),
        );
        self.strip(14, FROST.extend(0.52), 40., 0., |u| {
            let d = run.min(2.76) * u;
            let width = 0.17 + d * (0.18 + 0.055 * (d * 7. - time * 19.).sin());
            (start + dir * d, side * width * smooth((1. - u) * 3.))
        });
        // Keep particle travel independent of the changing aim distance.
        for j in 0..54 {
            let k = j * 67;
            let speed = 8.6 + 5.2 * rand(k);
            let d = (time * speed + rand(k + 3) * 10.) % 10.;
            if d >= run {
                continue;
            }
            let u = d / run;
            let roll = rand(k + 4) * TAU + d * 1.4;
            let w = 0.075 + d * 0.16 / (1. + d * 0.108);
            let shift = 1.54 * (rand(k + 2) - 0.5) + 0.37 * roll.sin();
            let p = start + axis * u + side * (w * shift) - UP * (w * 0.17 * roll.cos());
            let tail = if contact || v.quenched { 0.24 } else { 1.52 };
            let a = smooth(u * 14.) * smooth((run - d) / tail);
            let r = w * (0.76 + rand(k + 5) * 0.58);
            let along = dir + side * (0.12 * shift + 0.13 * roll.cos());
            self.card(
                p,
                along * (0.27 + r * 1.37).min(run - d + 0.13),
                side * (r * 1.12),
                vec4(0.39, 0.78, 1.09, 0.45 * a),
                39.,
                rand(k + 1) * 47.,
            );
            if j % 3 == 0 {
                let span = (0.25 + rand(k + 8) * 0.47).min(d);
                self.flare(p, -along * span, 0.023, vec4(0.72, 1.54, 2.1, a * 0.71));
            } else {
                let shard = start + axis * u + side * (w * shift * 0.55);
                self.crystal(shard, along * (0.042 + rand(k + 9) * 0.108), a);
            }
        }
        if contact {
            let p = stream_end(v) + dir * if v.direct.is_some() { 0.13 } else { 0. };
            self.halo(p, 0.62, FROST.extend(1.08));
            let normal = v.ward_normal.map_or(-dir, |n| pos(n, 0.));
            for j in 0..6 {
                let phase = (time * 4.1 + rand(j + 47)).fract();
                let kick = normal * (0.12 + 0.24 * rand(j)) + side * (rand(j + 4) - 0.5);
                let a = (phase * PI).sin();
                let out = kick * (phase * 0.89) + UP * (phase * (0.61 - phase));
                self.crystal(p + out, kick * 0.18, a);
                if j % 2 == 0 {
                    self.fog(p + out * 0.71, 0.21 + phase * 0.31, FROST, 0.51 * a, j);
                }
            }
        }
    }

    fn crystal(&mut self, p: Vec3, tip: Vec3, alpha: f32) {
        let n = self.cam.eye.cross(tip) * 0.27;
        let tail = p - tip * 0.59;
        self.tri([tail, p + n, p + tip], vec4(1.32, 1.78, 1.94, alpha));
        self.tri([tail, p - n, p + tip], vec4(0.16, 0.62, 1.22, alpha));
    }

    fn stream_drift(&mut self, v: Effect, ticks: u32) {
        let t = ticks as f32 * DT;
        let fade = smooth(1. - ticks as f32 / 20.);
        if fade <= 0. {
            return;
        }
        let k = v.born as usize + 541 * v.owner;
        let end = stream_end(v);
        let start = pos(v.a, 1.31);
        let axis = end - start;
        let dir = axis.normalize_or_zero();
        let side = self.cam.eye.cross(dir).normalize_or(self.cam.right);
        let u = 0.24 + 0.68 * rand(k + 2);
        let drift = side * (rand(k + 7) - 0.5);
        let p = start + axis * u;
        let run = axis.length();
        let distance = (run * (1. - u)).min(t * 3.9);
        let w = (0.11 + u * run * 0.057).min(0.44);
        let q = p + dir * distance + drift * (w + t * 1.3) - UP * (t * 0.93);
        let mist = smooth(1. - t / 0.235);
        if mist > 0. {
            let span = (0.31 + 1.86 * w + t).min(run * 0.48);
            self.card(
                q - dir * span * 0.39,
                (dir + drift * 0.47) * span,
                side * (w * 0.66 + t * 0.68),
                FROST.extend(0.23 * mist),
                39.,
                rand(k) * 47.,
            );
        }
        if stream_contact(v) {
            let normal = v.ward_normal.map_or(-dir, |n| pos(n, 0.));
            let tangent = normal.cross(UP);
            let kick = normal * (0.51 + rand(k + 8) * 2.4)
                + tangent * (rand(k + 4) - 0.5) * 7.9
                + UP * (rand(k + 11) * 6.6 - 1.6);
            let chip = end + kick * t - UP * (7.8 * t * t);
            let angle = rand(k + 5) * TAU + t * 9.;
            let tip = self.cam.right * angle.cos() + self.cam.up * angle.sin();
            self.crystal(chip, tip * (0.043 + rand(k + 1) * 0.112), fade);
            if v.born.is_multiple_of(2) {
                self.fog(chip, 0.22 + t * 0.57, FROST, fade * 0.36, k + 62);
            }
        }
    }

    fn stream(&mut self, v: Effect) {
        let cold = matches!(v.kind, Ray(Ice));
        let tint = if cold { FROST } else { MINT };
        let origin = pos(v.a, 1.33);
        let palm = self.hands[v.owner][v.hand];
        let start = palm.lerp(origin, smooth(palm.distance(origin) / 0.5));
        let end = pos(v.b, if cold { 0.92 } else { 1.18 });
        let alpha = smooth((v.life - v.age) / 0.35);
        // The simulation caps front travel age while the channel stays active.
        let t = self.time + v.hand as f32 * 0.41;
        let axis = end - start;
        let run = axis.length();
        let side = self.cam.eye.cross(axis).normalize_or(self.cam.right);
        let bulge = if cold { 0. } else { (run * 0.09).min(0.56) };
        let spine = |u: f32| start + axis * u + UP * (u * PI).sin() * bulge;
        self.glow(flat(start), v.b, tint * 0.27 * alpha, 1.12);
        self.halo(start, 0.42, tint.extend(0.66 * alpha));
        self.mote(start, 0.11, tint, alpha);
        let speed = if cold { 2.2 } else { 0.95 };
        for j in 0..(run * 3.).clamp(3., 28.) as usize {
            let u = (t * speed * (0.8 + rand(j + 1) * 0.4) + rand(j + 314)).fract();
            let a = (PI * u).sin() * alpha;
            let spread = if cold { 0.08 + 0.34 * u } else { 0.28 };
            let p = spine(u) + side * (u * 8. - t * 3.6 + rand(j + 133) * TAU).sin() * spread;
            self.fog(p, 0.21 + rand(j + 135) * 0.29, tint, a * 0.29, j);
            if cold {
                self.flare(
                    p,
                    -axis * (0.018 + 0.033 * rand(j)),
                    0.032,
                    color(0xc5faff, a),
                );
            }
            self.mote(p, 0.021 + rand(j + 2) * 0.036, tint, a);
        }
        for phase in [0., PI] {
            self.strip(36, (tint * 1.34).extend(0.79 * alpha), 40., phase, |u| {
                let bend = (u * PI).sin() * smooth(run);
                let offset = (u * 9. + phase - t * speed * 5.).sin();
                let width = if cold { 0.07 + 0.16 * u } else { 0.17 };
                (
                    spine(u) + side * offset * bend * width,
                    side * (0.075 + bend * 0.1),
                )
            });
        }
        let core = tint + Vec3::splat(0.73);
        self.strip(24, core.extend(alpha * 0.91), 2., 0., |u| {
            let pulse = (u * 17. - t * 13. * speed).cos();
            (spine(u), side * (0.024 + 0.008 * pulse))
        });
        self.halo(end, 0.58, (tint * 1.55).extend(0.67 * alpha));
        self.mote(end, 0.12, tint, alpha);
    }

    pub(crate) fn leaf(&mut self, p: Vec3, size: f32, angle: f32, alpha: f32, k: usize) {
        let x = self.cam.right * angle.cos() + self.cam.up * angle.sin();
        let y = self.cam.eye.cross(x);
        let a = p - x * size;
        let b = p + x * size;
        let c = color([0xa6ae47, 0xde9b39, 0xe8c462, 0x7d9639][k % 4], alpha);
        let w = size * (0.18 + 0.34 * (angle * 1.7).sin().abs());
        self.tri([a, p + y * w, b], c);
        self.tri([a, p - y * w, b], c * vec4(0.58, 0.64, 0.67, 1.));
    }

    fn gust(&mut self, v: Effect) {
        let age = v.age;
        let axis = v.b - v.a;
        let dir = axis.normalize_or_zero();
        let side = dir.perp();
        let fade = smooth(axis.length()) * smooth((0.68 - age) / 0.39);
        if fade <= 0. {
            return;
        }
        for i in 0..12 {
            let k = i * 51;
            let travel = (age * (1.17 + rand(k + 32) * 0.53) + rand(k)).fract();
            let u = 1. - (1. - travel).powf(1.4);
            let roll = travel * 6.9 + rand(k + 23) * TAU;
            let width = 0.13 + u * 0.76;
            let shift = width * (0.41 * roll.sin() + 1.3 * (rand(k + 13) - 0.5));
            let ground = v.a + axis * u + side * shift;
            let p = pos(ground, 0.16 + 0.22 * travel);
            let a = fade * (PI * travel).sin();
            self.fog(p, 0.23 + 0.41 * width, DUST, 0.16 * a, k);
            if i % 3 == 0 {
                self.leaf(
                    p + UP * (0.66 + roll.sin() * 0.57) * width,
                    0.068 + rand(k + 9) * 0.034,
                    roll * 1.96,
                    a,
                    i,
                );
            } else {
                self.flare(p, pos(-dir * 0.21, 0.018), 0.015, color(0xfbd997, a * 0.8));
            }
        }
        for phase in [0., PI] {
            let tail = smooth(age / 0.61);
            self.strip(30, color(0xfff6ce, fade * 0.64), 40., phase, |t| {
                let u = tail + t * (1. - tail);
                let roll = u * 6.5 + phase - age * 5.;
                let p = pos(
                    v.a + axis * u + side * (0.14 + u) * roll.cos(),
                    1.12 - u * 0.43 + 0.53 * u * roll.sin(),
                );
                (p, UP * (t * PI).sin() * 0.11)
            });
        }
    }

    fn ice_patch(&mut self, p: Vec3, r: f32, alpha: f32, seed: usize) {
        self.card(
            p,
            Vec3::X * r,
            Vec3::Z * r,
            color(0x8ee1ff, alpha * 0.75),
            17.,
            seed as f32,
        );
        for j in 0..18 {
            let d = pos(circle(rand(j * 3 + seed) * TAU), 0.);
            let start = p + d * r * rand(j * 23 + seed).sqrt();
            self.flare(
                start,
                (d * 0.7 + UP) * rand(j + 37) * 0.16,
                0.022,
                color(0xe5faff, alpha * 0.84),
            );
        }
    }

    fn mist_wave(&mut self, v: Effect) {
        let r = v.radius();
        let age = v.age;
        let wind = matches!(v.kind, Wave(Gust));
        let cold = matches!(v.kind, Wave(Flash));
        let revive = matches!(v.kind, Wave(Revive));
        let fade = smooth(r * 1.7)
            * if wind {
                smooth((0.91 - age) / 0.42)
            } else {
                smooth((v.life - age) / 0.67)
            };
        if fade <= 0. {
            return;
        }
        let c = if wind {
            DUST
        } else if cold {
            FROST
        } else {
            MINT
        };
        if cold {
            // A strong patch settles thin, so everyone standing in it stays readable.
            let calm = if v.stack > 1 {
                1. - 0.6 * smooth((age - 0.3) / 0.5)
            } else {
                1.
            };
            self.ice_patch(pos(v.a, 0.02), r, fade * calm, 37);
        }
        if !wind {
            self.glow(v.a, v.a, c * 0.44 * fade, r * 1.18);
        }
        let heft = if cold { v.size().sqrt() } else { 1. };
        for j in 0..if wind { 18 } else { 88 } {
            let k = j * 47;
            let angle = rand(k + 2) * TAU;
            let axis = circle(angle);
            let phase = rand(k + 4) * TAU;
            let u = (phase / TAU + age * (0.37 + 0.44 * rand(k + 11))).fract();
            let lift = (PI * u).sin();
            let distance = r * (0.64 + 0.35 * rand(k + 5)) + u * u * 0.38;
            let h = if revive {
                u * u * 1.69
            } else if wind {
                0.12 + lift * 0.37
            } else {
                0.08 + 0.72 * u
            };
            let p = pos(v.a + axis * distance + axis.perp() * (u - 0.5) * 0.5, h);
            let a = lift * fade;
            let scale = (0.48 + rand(k + 27) * 0.62) * heft;
            let density = if wind {
                (0.104 + 0.065 * (angle * 5. + 0.6).sin()) * smooth(r / 2.)
            } else if cold {
                0.48
            } else {
                0.35 * smooth(r / 1.65)
            };
            self.fog(p, scale, c, a * density, k);
            if wind {
                if j % 3 == 0 {
                    let p = pos(
                        v.a + axis * r * (0.76 + rand(k + 3) * 0.24),
                        0.15 + rand(k + 5) * 0.91 * (PI * age).sin(),
                    );
                    self.leaf(p, 0.06 + rand(k + 9) * 0.045, age * 10.5 + phase, fade, k);
                }
                self.flare(p, -pos(axis, 0.) * 0.17, 0.018, color(0xedd69c, a));
            } else {
                self.mote(p + UP * 0.36, 0.019 + rand(k + 13) * 0.049, c * 1.41, a);
            }
        }
        if wind {
            for i in 0..5 {
                let phase = TAU * i as f32 / 5. + age * 0.72;
                self.strip(18, color(0xfff6ce, fade * 0.54), 40., phase, |u| {
                    let d = circle(phase + u * 1.04);
                    (pos(v.a + d * r, 0.21), pos(d, 0.2) * (u * PI).sin() * 0.13)
                });
            }
            return;
        }
        for j in 0..13 {
            let seed = rand(19 * j);
            let phase = j as f32 * 2.39996 + age * 0.27;
            self.strip(30, (c * 1.38).extend(fade * 0.62), 40., phase, |t| {
                let axis = circle(phase + t * (0.43 + seed * 0.66));
                let h = 0.15
                    + 0.12 * (t * 6. + phase + age * 3.).sin()
                    + if revive { t * t * 1.12 } else { 0. };
                let base = pos(v.a + axis * r * (0.83 + seed * 0.14), h);
                (
                    base,
                    (UP * 0.14 + pos(axis, 0.) * 0.27) * (t * PI).sin() * heft,
                )
            });
        }
    }
}
