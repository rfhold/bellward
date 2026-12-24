use crate::{
    draw::*,
    sim::{DT, Effect, Kind, Spell},
    spells::beam::smooth,
    spells::magic::FROST,
};
use glam::{Vec3, vec3};
use std::f32::consts::TAU;

const GLASS: Vec3 = vec3(0.038, 0.32, 0.62);
const RIM: Vec3 = vec3(0.68, 1.32, 1.59);

impl Frame {
    pub(crate) fn lance(&mut self, v: Effect) {
        let hit = matches!(v.kind, Kind::Hit(Spell::Lance));
        let age = if hit { v.age } else { 0. };
        let height = if hit && v.height > 0. { v.height } else { 1.12 };
        let tip = pos(v.a, height);
        let dir = pos(v.b, 0.).normalize_or(Vec3::Z);
        let side = self.cam.eye.cross(dir).normalize_or(self.cam.right);
        let seed = v.born as usize + v.owner * 193 + v.hand * 47;
        let s = 1. + (v.size() - 1.) * (v.flight / 1.8).min(1.);

        // Sample the path at fixed distances, including after the tip breaks.
        if age < 0.17 {
            let step = 24. * DT * 0.5;
            let last = (v.flight / step) as usize;
            for i in last.saturating_sub(22)..last {
                let k = seed + i * 37;
                let behind = v.flight - (i as f32 + rand(k) * 0.8) * step;
                let t = age + behind / 24.;
                let fade = smooth(t * 26.) * smooth(1. - t / 0.17);
                let offset = side * (rand(k + 9) - 0.5) * s;
                let drag = (behind - 2.4 * t).max(0.);
                let p = tip - dir * drag + offset * (0.16 + t * 3.2) - UP * t * t * 5.;
                let length = 0.18 + rand(k + 3) * 0.49;
                self.card(
                    p,
                    dir * length,
                    side * (0.09 + t * 0.83) * s,
                    FROST.extend(0.43 * fade),
                    39.,
                    rand(k + 7) * 47.,
                );
                if rand(k + 11) > 0.43 {
                    self.flare(p, -dir * length * 0.6, 0.019 * s, RIM.extend(fade));
                }
            }
        }

        let intact = 1. - smooth(age / 0.05);
        if intact > 0. {
            let length = (v.flight + 0.22).min(1.84 * s) * intact;
            let tail = tip - dir * length;
            let roll = (v.flight * 1.4).sin();
            let width = 0.161 * s * smooth(length / (0.78 * s));
            let shoulder = tip - dir * length * 0.63;
            let top = shoulder + side * width;
            let base = shoulder - side * width * 0.82 - dir * length * 0.12;
            let ridge = shoulder + dir * length * 0.12 + side * width * roll * 0.16;
            self.glow(flat(tail), flat(tip), FROST * 0.42 * intact, 0.92 * s);
            self.card(
                shoulder,
                dir * length * 0.63,
                side * width * 3.6,
                FROST.extend(0.49 * intact),
                12.,
                0.,
            );
            self.tri([tail, top, ridge], FROST.extend(0.78 * intact));
            self.tri([tail, ridge, base], GLASS.extend(0.94 * intact));
            let bevel = top.lerp(tip, 0.33 + roll * 0.07);
            self.tri([top, bevel, ridge], RIM.extend(0.76 * intact));
            self.tri([bevel, tip, ridge], GLASS.extend(0.93 * intact));
            let cut = base.lerp(ridge, 0.54);
            self.tri([cut, ridge, tip], FROST.extend(0.84 * intact));
            let shadow = vec3(0.014, 0.17, 0.35).extend(0.95 * intact);
            self.tri([base, tip, cut], shadow);
            let white = vec3(1.24, 1.74, 1.97).extend(intact);
            self.flare(ridge, tip - ridge, width * 0.145, white);
            self.flare(ridge, tail - ridge, width * 0.091, white);
            self.line(top, tip, 0.009 * s * intact, white);
            self.line(base, tail, 0.009 * s * intact, RIM.extend(intact));
        }
        if hit {
            let contact = v.direct.is_some() || v.struck.is_some();
            let normal = v.ward_normal.map_or(-dir, |n| pos(n, 0.));
            let outward = if contact { normal } else { dir };
            let mark = self.mark();
            self.lance_break(tip, outward, age, seed, contact);
            self.swell(mark, tip, tip, v.size());
        }
    }

    fn lance_break(&mut self, tip: Vec3, outward: Vec3, t: f32, seed: usize, contact: bool) {
        let tangent = outward.cross(UP);
        let fade = smooth((0.48 - t) / 0.24);
        let flash = smooth(1. - t / 0.14);
        if contact && flash > 0. {
            self.glow(flat(tip), flat(tip), FROST * 0.87 * flash, 1.36);
            self.halo(tip, 0.93, FROST.extend(flash));
            self.halo(tip, 0.43, RIM.extend(flash));
        }
        let spread = if contact { 1. } else { 0.31 };
        for i in 0..if contact { 19 } else { 7 } {
            let k = seed + i * 83;
            let angle = rand(k) * TAU;
            let spoke = tangent * angle.cos() + UP * angle.sin();
            let kick =
                outward * (0.91 + 3.6 * rand(k + 2)) + spoke * (1.87 + 4.62 * rand(k + 5)) * spread;
            let chip_age = (t - rand(k + 8) * 0.032).max(0.);
            let travel = chip_age / (1. + 1.9 * chip_age);
            let p = tip + kick * travel - UP * 6.8 * chip_age * chip_age;
            if p.y < -0.06 {
                continue;
            }
            let alpha = fade * smooth(0.88 + p.y * 14.) * (0.48 + 0.52 * spread);
            if i < 7 {
                let mist = smooth(1. - t / (0.21 + 0.09 * rand(k + 14))) * spread;
                let trail = p - tip;
                let across = self.cam.eye.cross(trail).normalize_or(self.cam.up);
                self.card(
                    tip + trail * 0.63,
                    trail * 0.65 + outward * 0.12,
                    across * (0.13 + t * 0.59),
                    FROST.extend(0.42 * mist),
                    39.,
                    rand(k + 13) * 47.,
                );
            }
            if contact && flash > 0. {
                self.flare(tip, kick * (0.046 + t), 0.032 * flash, RIM.extend(flash));
            }
            let spin = angle + chip_age * (7. + rand(k + 12) * 14.);
            let size = (0.047 + 0.16 * rand(k + 6).powi(2)) * (0.47 + 0.53 * spread);
            let long = (outward * spin.cos() + spoke * spin.sin()) * size;
            let edge = self.cam.eye.cross(long) * (0.21 + rand(k + 4) * 0.27);
            let back = p - long * 0.73;
            let nose = p + long;
            self.tri([back, p - edge, nose], GLASS.extend(alpha));
            let facet = p + edge - long * 0.21;
            self.tri([back, nose, facet], RIM.extend(alpha * 0.79));
            self.flare(p + edge * 0.26, long * 0.74, size * 0.13, RIM.extend(alpha));
        }
    }
}
