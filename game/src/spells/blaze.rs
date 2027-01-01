//! Fire: burning gas that rolls, cools and turns to smoke, and the sparks and scorch it leaves.
//! `fire.rs` reads the snapshot, this file places the pieces and the graphics card shades them.
use crate::{
    draw::*,
    plume::{Plume, SMOKE, Show},
    sim::size as grow,
    spells::beam::smooth,
    spells::fire::*,
};
use glam::{FloatExt, Vec2, Vec3, vec3, vec4};
use std::f32::consts::TAU;

const STAIN: f32 = 104.;

/// How strongly a burning character's cloth takes the fire colour.
pub const FIRE_TINT: f32 = 0.4;
/// How bright broken molten stone glows.
pub(crate) const FIRE_ORE: f32 = 0.3;

/// Seconds until the smoke and the scorched ground of a blast are gone.
pub(crate) const HEAVY_SMOKE: f32 = 1.9;
const LIGHT_SMOKE: f32 = 1.1;
pub(crate) const SCORCH: f32 = 6.;
/// Light of a flash and of steady fire.
const FLASH: Vec3 = vec3(1.0, 0.58, 0.26);
const EMBER: Vec3 = vec3(1.0, 0.27, 0.035);

impl Frame {
    /// A piece that faces the camera.
    pub(crate) fn billow(&self, show: Show, key: usize, at: Vec3, half: f32, age: f32) -> Plume {
        let flip = if rand(key + 77) < 0.5 { -1. } else { 1. };
        let (x, y) = (self.cam.right * (half * flip), self.cam.up * half);
        Plume {
            seed: rand(key + 78),
            ..Plume::new(show, key, at, x, y, age)
        }
    }
    /// Burning gas that flies along `way`. `long` stretches it.
    pub(crate) fn jet(
        &self,
        key: usize,
        at: Vec3,
        way: Vec3,
        half: f32,
        long: f32,
        age: f32,
    ) -> Plume {
        let eye = self.cam.eye;
        let x = (way - eye * way.dot(eye)).normalize_or(self.cam.right);
        let y = eye.cross(x);
        // The sheet is lit from above, so its upper side stays up.
        let y = if y.dot(self.cam.up) < 0. { -y } else { y };
        let wide = half / long.sqrt();
        Plume {
            seed: rand(key + 78),
            ..Plume::new(Show::Gust, key, at, x * (half * long), y * wide, age)
        }
    }
    fn shine(&mut self, at: Vec3, r: f32, color: Vec3, power: f32) {
        let mut p = Plume::new(Show::Shine, 0, at, self.cam.right * r, self.cam.up * r, 0.);
        (p.heat, p.tint, p.deep) = (power, color, 0.5 * r);
        self.gas(p);
    }
    /// Hot air over a fire.
    pub(super) fn shimmer(&mut self, at: Vec3, r: f32, power: f32, key: usize) {
        let mut p = self.billow(Show::Shimmer, key, at, r, 0.);
        (p.cover, p.deep) = (power, 0.2);
        self.gas(p);
    }
    /// A glowing drop with its head at `p`.
    pub(crate) fn hot_drop(&mut self, p: Vec3, v: Vec3, size: f32, heat: f32, left: f32) {
        let eye = self.cam.eye;
        let v = v - eye * v.dot(eye);
        let way = v.normalize_or(self.cam.up);
        let long = (v.length() * 0.016).clamp(size * 1.3, 0.34);
        let mut s = Plume::new(
            Show::Spark,
            0,
            p - way * (long * 0.8),
            way * long,
            eye.cross(way) * size,
            0.,
        );
        (s.heat, s.cover, s.deep) = (heat, left, 0.06);
        self.gas(s);
    }
    /// Path shared by every spark: thrown, dragged, and resting where it lands.
    pub(crate) fn thrown(from: Vec3, v: Vec3, age: f32, rest: f32) -> (Vec3, bool) {
        let drag = (1. - (-2.6 * age).exp()) / 2.6;
        let mut p = from + v * drag - UP * (4.6 * age * age);
        let landed = p.y < rest;
        p.y = p.y.max(rest);
        (p, landed)
    }
    pub(crate) fn spark(&mut self, from: Vec3, v: Vec3, age: f32, life: f32, size: f32) {
        let t = age / life;
        if (0. ..1.).contains(&t) {
            let (p, landed) = Self::thrown(from, v, age, 0.03);
            let now = v * (-2.6 * age).exp() - UP * (9.2 * age);
            let now = if landed { Vec3::ZERO } else { now };
            self.hot_drop(
                p,
                now,
                size * (1. - 0.6 * t),
                1.55 - 1.05 * t,
                1. - t.powi(4),
            );
        }
    }
    /// Soot on the ground, with embers in its middle while `glow` lasts.
    pub(crate) fn stain(&mut self, p: Vec3, r: f32, glow: f32, alpha: f32) {
        if alpha > 0.005 {
            let c = vec4(glow, r, rand((p.x * 91.) as usize) * 40., alpha);
            self.card(pos(flat(p), 0.022), Vec3::X * r, Vec3::Z * r, c, STAIN, 0.);
        }
    }

    /// Light of fire on what is around it. `c.x` carries the strength.
    pub(crate) fn fire_glow(&mut self, a: Vec2, b: Vec2, c: Vec3, r: f32) {
        self.glow(a, b, vec3(1.05, 0.285, 0.036) * (c.x / 1.49), r);
    }
    /// Grass that fire passes over: bent outward, dark, and lit at the tips while it is close.
    fn singed(&mut self, p: Vec3, out: Vec3, grow: f32, lit: f32, key: usize) {
        if grow < 0.02 || self.bare(flat(p)) {
            return;
        }
        for i in 0..2 {
            let k = key * 5 + i;
            let turn = circle((rand(k) - 0.5) * 1.5).rotate(flat(out));
            let root = pos(flat(p), 0.012) + pos(circle(rand(k + 1) * TAU) * 0.13, 0.);
            let d = (pos(turn, 0.) * (0.13 + 0.13 * rand(k + 2))
                + UP * (0.03 + 0.05 * rand(k + 3)))
                * grow;
            let w = pos(turn.perp(), 0.) * (0.026 + 0.018 * rand(k + 4));
            // A blunt end keeps the blade soft.
            let tip = w * 0.45;
            let c = rgb(0x4d3b2c) + rgb(0xd9541f) * (0.45 * lit * rand(k + 5));
            let c = c.extend(0.6 * grow.min(1.));
            self.tri([root - w, root + w, root + d + tip], c);
            self.tri([root - w, root + d + tip, root + d - tip], c);
        }
    }
    fn singe_stream(&mut self, flames: &[Flame]) {
        for f in flames.iter().filter(|f| f.spent == 0. && f.run > 1.2) {
            // Blades stand at fixed places, so none slide along with the fire.
            let step = (f.run / 0.58).round() as usize;
            for sign in [-1., 1.] {
                let k = step * 2 + usize::from(sign > 0.) + 400;
                let side = pos(flat(f.dir).perp(), 0.) * sign;
                let gust = 0.8 + 0.2 * (self.time * 17. + k as f32 * 1.9).sin();
                let grow = smooth((9.2 - f.run) / 0.7) * gust * smooth((f.run - 1.2) / 0.8);
                let at = f.at + side * (f.wide * (0.6 + 0.9 * rand(k)));
                self.singed(at, side * 0.8 + f.dir, grow, 1., k);
            }
        }
    }
    fn singe_shot(&mut self, b: &Ball) {
        let last = (b.flight / 0.26) as usize;
        for i in last.saturating_sub(26)..last {
            let d = i as f32 * 0.26;
            let dt = (b.flight - d) / 15.;
            let grow = smooth(dt * 30.) * (1. - smooth(dt * 2.6));
            for sign in [-1., 1.] {
                let k = i * 2 + usize::from(sign > 0.) + 900;
                let side = pos(flat(b.dir).perp(), 0.) * sign;
                let at = b.at - b.dir * (b.flight - d) + side * (b.radius * (0.4 + rand(k)));
                self.singed(at, side + b.dir * 0.7, grow, (-dt * 14.).exp(), k);
            }
        }
    }
    fn singe_blast(&mut self, b: &Burst) {
        if b.normal.is_some() {
            return;
        }
        let n = if b.heavy { 34 } else { 16 };
        for i in 0..n {
            let k = b.key + i * 13;
            let d = pos(circle(i as f32 * TAU / n as f32 + rand(k) * 0.3), 0.);
            let far = b.reach * (0.62 + 0.3 * rand(k + 1));
            let grow = smooth(b.t * 8. - far / b.reach + 0.6) * (1. - smooth((b.t - 0.6) / 0.38));
            self.singed(b.at + d * far, d, grow * 1.2, 1. - smooth(b.t * 1.8), k);
        }
    }

    /// A burning ball: gas that keeps bursting outward from a white middle.
    fn core(&mut self, at: Vec3, r: f32, heat: f32, key: usize) {
        if r < 0.01 {
            return;
        }
        let beat = self.time * 3.1 + rand(key);
        for j in 0..2 {
            let beat = beat + 0.5 * j as f32;
            let u = beat.fract();
            let k = key + (beat as usize % 64) * 7 + j;
            // One run fades in while the other tears off, so there is no seam in time.
            let live = smooth(u * 3.) * smooth((1. - u) * 3.);
            let half = r * (2.7 - 0.5 * u);
            let mut p = self.billow(Show::Boom, k, at + self.cam.up * (0.2 * half), half, 0.);
            p.age = 0.13 + 0.17 * u;
            (p.heat, p.cover, p.deep) = (1.05 * heat, live, 1.6 * r);
            self.gas(p);
        }
        self.shine(at, r * 0.9, FLASH, 0.7 * heat);
        self.shine(at, r * 3.6, EMBER, 0.34 * heat);
    }

    /// The shot leaving the hand: a short burst that the ball outruns.
    fn launch(&mut self, b: &Ball) {
        let t = b.flight / if b.heavy { 3.6 } else { 2.6 };
        if t >= 1. {
            return;
        }
        let from = b.at - b.dir * b.flight;
        let n = self.across(b.dir);
        for i in 0..if b.heavy { 5 } else { 3 } {
            let k = i * 23 + 71;
            let s = i as f32 - if b.heavy { 2. } else { 1. };
            let d = b.dir + n * (s * 0.32);
            let at = from + d * (b.radius * (0.4 + 2.2 * t.sqrt())) + UP * (0.25 * t);
            let half = b.radius * (0.7 + 0.9 * t);
            let mut p = self.jet(k, at, d, half, 1.2, 0.2 + 0.78 * t);
            (p.cover, p.worn) = (1. - smooth((t - 0.4) / 0.6), 0.2 + 0.7 * t);
            self.gas(p);
        }
        for i in 0..14 {
            let k = i * 31 + 5;
            let v = b.dir * (3. + 7. * rand(k)) + n * ((rand(k + 1) - 0.5) * 8.) + UP * rand(k + 2);
            self.spark(from, v, b.flight / 15., 0.4, 0.024);
        }
    }

    /// A stream is a crowd of puffs. Each flies, swells, rises, cools and turns to smoke alone.
    pub(crate) fn blaze_stream(&mut self, flames: &[Flame]) {
        self.singe_stream(flames);
        for f in flames {
            self.flame(f);
        }
    }
    fn flame(&mut self, f: &Flame) {
        let k = f.key;
        let order = k / 97;
        let far = f.run / 8.85;
        let side = self.across(f.dir);
        let full = f.full();
        let t = f.spent;
        // Most of it is gone at the end of its reach. Every third puff goes on as smoke, or
        // the fire would seem to burn where it does not.
        let last = if order.is_multiple_of(4) { 0.42 } else { 0.09 };
        let u = t / (last * (0.8 + 0.3 * rand(k + 6)));
        let slow = (1. - (-5.5 * t).exp()) / 5.5;
        let s =
            (rand(k + 1) - 0.5) * smooth(f.run / 2.5) * (1. - 0.45 * smooth((far - 0.38) / 0.5));
        let lift = 0.2 * far * far * rand(k + 2) + (0.5 + 0.7 * rand(k + 7)) * t * (1. + 3. * t);
        let at = f.at
            + side * (s * f.wide * (1. + 0.4 * u))
            + UP * lift
            + f.dir * ((0.4 + 0.8 * rand(k + 8)) * slow);
        // The gas ends where the rules end, so the last puffs are short and hang back.
        let end = smooth((far - 0.38) / 0.5);
        if full > 0.05 && u < 1. {
            let near = 1. - smooth(f.run / 2.6);
            // Neighbours share their vigor, so bulges travel along the stream.
            let mid = smooth(f.run / 1.8) * (1. - smooth((far - 0.45) / 0.35));
            let bulge = 1. + mid * (0.25 + 0.9 * (f.vigor - 0.5));
            let half = (0.17 + f.wide * (1.3 + 0.9 * rand(k + 3).powi(2)))
                * bulge
                * (0.7 + 0.3 * full)
                * (1. - 0.6 * end);
            // Young gas fills only the front of its card. Pulled back, it leaves the palm itself.
            let back = 0.24 * (1. - smooth(f.run / 1.5));
            let at = at - f.dir * (0.8 * half * end + back);
            let way = f.dir + UP * (0.12 * far + 0.45 * u.min(1.)) + side * (0.3 * s);
            let age = 0.04 + (0.42 + 0.26 * rand(k + 4)) * far.powf(0.8) + 0.5 * u;
            let mut p = self.jet(
                k,
                at,
                way,
                half * (1. - 0.55 * smooth(u)),
                1.15 + 1.1 * near,
                age,
            );
            // Some puffs burn poorly, so dark gas rolls between the bright.
            let dark = 0.6 * smooth((rand(k + 5) - 0.5) / 0.3) * smooth((far - 0.15) / 0.3);
            p.heat = (1.08 + 0.35 * near - dark) * (1. - 0.8 * smooth(u * 2.6));
            p.cover = (0.95 - 0.2 * far)
                * full
                * (1. - 0.5 * smooth(u * 3.))
                * (1. - smooth((u - 0.3) / 0.7));
            p.worn = 0.12 + 0.25 * far + 0.6 * u;
            p.deep = 0.35 * f.wide;
            self.gas(p);
            // The hottest gas runs in torn pieces near the middle and is used up halfway.
            let core = (1. - smooth((f.run - 0.6) / 3.4)) * (1. - smooth(u * 4.));
            if core > 0.02 && rand(k + 32) < 0.65 {
                let half = 0.10 + f.wide * (0.45 + 0.5 * rand(k + 33));
                let off = side * (0.9 * f.wide * (rand(k + 34) - 0.5));
                let way = f.dir + side * (0.35 * (rand(k + 35) - 0.5));
                let mut c = self.jet(
                    k + 31,
                    f.at + off - f.dir * back,
                    way,
                    half,
                    1.7,
                    0.06 + 0.5 * far,
                );
                (c.heat, c.cover) = (1.5, 0.8 * core * full);
                c.worn = 0.15 + 0.5 * far;
                c.deep = 0.8 * f.wide + 0.1;
                self.gas(c);
            }
            // A swung stream opens like a fan. More gas fills the way to the next portion.
            if f.swing > 0.1 {
                p.at += f.tail * 0.45 + UP * (0.2 * far);
                p.cover *= f.swing;
                p.age = (p.age + 0.06).min(1.);
                p.seed = rand(k + 79);
                self.gas(p);
            }
        }
        if f.run < 1.6 {
            let r = (0.10 + 0.10 * f.run) * grow(f.power).sqrt();
            self.shine(f.at, r * 1.7, FLASH, 0.35 * (1. - smooth(f.run / 1.6)));
        }
        if order % 5 == 0 && u < 1. {
            self.shimmer(
                at + UP * (0.5 * f.wide),
                f.wide * 1.7,
                0.7 * (1. - u) * full,
                k,
            );
        }
        // Sparks ride along and fly on after the gas is spent.
        for j in 0..1 + usize::from(f.power > 2) {
            let q = k + 900 + 13 * j;
            if rand(q + 6) < 0.35 {
                continue;
            }
            let s = (rand(q + 3) - 0.5) * 2.6;
            let from = f.at + side * (s * f.wide) + UP * (0.8 * far * far * rand(q + 7));
            let v = f.dir * (3. + 5. * rand(q)) + side * (1.3 * s) + UP * (1. + 3. * rand(q + 2));
            let size = 0.018 + 0.022 * rand(q + 5).powi(2);
            if t > 0. {
                self.spark(from, v, t, 0.35 + 0.45 * rand(q + 4), size);
            } else {
                self.hot_drop(from, f.dir * 13. + side * s, size, 1.55 - 0.2 * far, 1.);
            }
        }
    }

    /// What a portion of a stream leaves behind in the air: smoke that climbs and curls, and
    /// tongues that rise from the back of the fire. It stays there while the stream flies on.
    pub(crate) fn blaze_shed(&mut self, s: &Shed) {
        let k = s.key + 300;
        let smoke = s.order.is_multiple_of(3);
        let life = if smoke { 0.7 } else { 0.24 + 0.2 * rand(k) };
        let u = s.age / life;
        if u >= 1. {
            return;
        }
        if s.order % 3 == 2 {
            // The lower edge tears too.
            let side = self.across(s.dir);
            let down = if side.dot(self.cam.up) > 0. {
                -side
            } else {
                side
            };
            let u = s.age / (0.16 + 0.12 * rand(k));
            if u >= 1. {
                return;
            }
            let at = s.from
                + s.dir * (1.3 * s.age)
                + down * (0.75 * s.wide + 0.25 * u)
                + UP * (0.5 * u * u);
            let way = s.dir + down * (0.35 + 0.5 * rand(k + 1));
            let half = (0.09 + s.wide * (0.5 + 0.4 * rand(k + 2))) * (1. - 0.75 * smooth(u));
            let mut p = self.jet(k, at, way, half, 1.5, 0.2 + 0.6 * u);
            p.cover = smooth(u * 5.) * (1. - smooth((u - 0.3) / 0.7));
            (p.heat, p.worn, p.deep) = (1.05, 0.2 + 0.6 * u, 0.2 * s.wide);
            self.gas(p);
            return;
        }
        let side = self.across(s.dir) * (rand(k + 1) - 0.5);
        let drift = s.dir * ((1. - (-5. * s.age).exp()) * (0.7 + 0.6 * rand(k + 2)));
        let live = smooth(u * 5.) * (1. - smooth((u - 0.4) / 0.6));
        let mut p = if smoke {
            let at = s.from
                + drift
                + side * (1.1 * s.wide + 0.5 * u)
                + UP * (0.7 * s.wide + (1.1 + 0.8 * rand(k + 3)) * u);
            let half = 0.22 + s.wide * (0.8 + 1.1 * u);
            let mut p = self.jet(k, at, UP + s.dir * 0.8, half, 1.1, 0.56 + 0.4 * u);
            (p.heat, p.cover) = (0.35, 0.5 * live);
            p
        } else {
            let at = s.from
                + drift
                + side * (1.2 * s.wide)
                + UP * (0.5 * s.wide + 0.6 * u + 0.8 * u * u);
            let half = (0.13 + s.wide) * (1. - 0.6 * smooth(u));
            let way = UP * (0.6 + 0.6 * u) + s.dir * (1.1 - 0.6 * u);
            let mut p = self.jet(k, at, way, half, 1.35, 0.2 + 0.6 * u);
            (p.heat, p.cover) = (1.1, live);
            p
        };
        p.worn = 0.15 + 0.6 * u;
        p.deep = if smoke { -0.5 } else { -0.1 } * s.wide;
        self.gas(p);
    }

    /// Fire stopped by a body, ward or rock splits round it and climbs.
    pub(crate) fn blaze_landings(&mut self, landings: &[Landing]) {
        if let Some(hit) = landings
            .iter()
            .rev()
            .find(|h| h.target.is_some() && h.surface.is_none())
        {
            let a = 0.6 * (1. - smooth((hit.age - 0.2) / 0.4));
            let r = 1.05 * grow(hit.power);
            self.stain(hit.at + hit.dir * 0.1, r, 1. - smooth(hit.age * 2.), a);
            self.shimmer(hit.at + UP * 0.9, 1.3, 0.8 * a, hit.key);
        }
        // A small pale heart marks where the stream strikes.
        if let Some(hit) = landings.last() {
            let on = 1. - smooth((hit.age - 0.02) / 0.1);
            let out = hit.surface.map_or(-hit.dir, |n| pos(n, 0.));
            // The first touch is the brightest, then it pulses unevenly at about half of that.
            let first = landings.iter().map(|h| h.age).fold(0., f32::max);
            let peak = 1. - smooth((first - 0.05) / 0.06);
            let i = (self.time * 8.) as usize;
            let pulse = rand(i % 512).lerp(rand((i + 1) % 512), smooth((self.time * 8.).fract()));
            let power = on * (0.45 + 0.4 * pulse).lerp(1.15, peak);
            let r = (0.17 + 0.05 * pulse + 0.1 * peak) * grow(hit.power).sqrt();
            let across = pos(flat(hit.dir).perp(), 0.);
            // Torn pieces slide off over the body, so no round shape stands there.
            for j in 0..3 {
                let beat = self.time * (5.5 + 1.3 * j as f32) + 0.37 * j as f32;
                let u = beat.fract();
                let k = 41 + (beat as usize % 64) * 7 + j;
                let slide = across * (2. * rand(k) - 1.) + UP * (1.3 * rand(k + 1) - 0.4);
                let at = hit.at + out * 0.05 + slide * (r * (0.2 + 1.1 * u));
                let way = slide - out * 0.25;
                let mut p = self.jet(
                    k,
                    at,
                    way,
                    r * (1.1 + 0.6 * rand(k + 2)),
                    1.25,
                    0.1 + 0.4 * u,
                );
                (p.heat, p.deep, p.worn) = (1.55 + 0.3 * pulse.max(peak), 0.45, 0.25 + 0.3 * u);
                p.cover = 0.9 * power.min(1.) * smooth(u * 3.) * smooth((1. - u) * 2.);
                self.gas(p);
            }
            self.shine(
                hit.at + out * 0.1,
                r * (2.2 + 1.3 * peak),
                FLASH,
                0.8 * power,
            );
        }
        for l in landings {
            let k = l.key;
            let scale = grow(l.power);
            let out = l.surface.map_or(-l.dir, |n| pos(n, 0.));
            let across = pos(flat(l.dir).perp(), 0.);
            if !l.order.is_multiple_of(3) {
                let v = out * (1. + 3. * rand(k + 19))
                    + across * ((rand(k + 20) - 0.5) * 8.)
                    + UP * (0.6 + 4.4 * rand(k + 21));
                let size = 0.018 + 0.02 * rand(k + 22);
                self.spark(l.at + out * 0.1, v, l.age, 0.6, size);
            }
            if let Some((middle, wide, true)) = l.target.filter(|_| l.surface.is_none()) {
                self.engulf(l, middle, wide);
                continue;
            }
            let t = l.age / (0.42 + 0.26 * rand(k + 1));
            if t >= 1. {
                continue;
            }
            // Alternate sides leave the middle of a character clear.
            let sign = if l.order.is_multiple_of(2) { 1. } else { -1. };
            let side = across * (sign * (0.35 + 0.65 * rand(k + 2)));
            let ease = 1. - (1. - t) * (1. - t);
            let at = l.at
                + out * 0.18
                + side * ((0.12 + 0.62 * ease) * scale)
                + UP * ((0.95 * t - 0.35 * rand(k + 3)) * scale);
            let half = (0.34 + 0.3 * rand(k + 5)) * (0.55 + 0.75 * ease) * scale;
            let way = side + UP * (0.5 + 0.9 * t) + out * 0.4;
            let mut p = self.jet(k, at, way, half, 1.15, 0.08 + 0.84 * t);
            p.heat = 1.45 - 0.4 * rand(k + 6);
            p.cover = 0.85 * smooth(t * 6. + 0.2) * (1. - smooth((t - 0.5) / 0.5));
            p.worn = 0.15 + 0.6 * t;
            p.deep = 0.15;
            self.gas(p);
        }
    }

    /// Fire on a body: it splits where it strikes, runs round both sides and climbs behind the
    /// shoulders, so that head and weapon stand before it.
    fn engulf(&mut self, l: &Landing, middle: Vec3, wide: f32) {
        let k = l.key;
        let scale = grow(l.power).sqrt();
        let out = pos(flat(-l.dir), 0.);
        if l.order.is_multiple_of(4) {
            // Dark smoke climbs above it.
            let u = l.age / 0.68;
            if u < 1. {
                let lean = pos(circle(rand(k + 9) * TAU), 0.) * (0.25 * u);
                let at = middle - out * 0.25 + lean + UP * (0.75 + 1.5 * u) * scale;
                let half = (0.5 + 0.22 * rand(k + 5) + 0.4 * u) * scale;
                let mut p = self.jet(k, at, UP - out * 0.35, half, 1.15, 0.6 + 0.36 * u);
                (p.heat, p.lit) = (0.35, 0.6);
                p.cover = 0.85 * smooth(u * 4.) * (1. - smooth((u - 0.45) / 0.55));
                (p.worn, p.deep) = (0.15 + 0.55 * u, -0.35);
                self.gas(p);
            }
            return;
        }
        let t = l.age / (0.34 + 0.24 * rand(k + 1));
        if t >= 1. {
            return;
        }
        let ease = 1. - (1. - t) * (1. - t);
        let sign = if l.order.is_multiple_of(2) { 1. } else { -1. };
        let turn = sign * (0.25 + (1.5 + 1.1 * rand(k + 2)) * ease);
        let d = pos(Vec2::from_angle(turn).rotate(flat(out)), 0.);
        let near = d.dot(self.cam.eye) > 0.;
        // What passes before the body stays low. The rest climbs.
        let climb = if near { 0.15 } else { 1.25 };
        let low = if near { 0.25 } else { 0. };
        let at = middle
            + d * (wide + 0.05 + 0.12 * rand(k + 6))
            + UP * ((0.5 * rand(k + 3) - 0.45 - low + climb * t * t) * scale);
        let half = (0.25 + 0.2 * rand(k + 5)) * (0.65 + 0.6 * ease) * scale;
        let along = pos(flat(d).perp() * sign, 0.);
        let way = along * (1. - 0.7 * t) + UP * (0.35 + climb * t);
        let mut p = self.jet(k, at, way, half, 1.25, 0.08 + 0.8 * t);
        p.heat = 1.4 - 0.35 * rand(k + 6);
        p.cover =
            if near { 0.7 } else { 0.95 } * smooth(t * 6. + 0.2) * (1. - smooth((t - 0.5) / 0.5));
        (p.worn, p.deep) = (0.15 + 0.6 * t, 0.12);
        if near {
            // Chest and cloak stay clear. The fire keeps to the outline and the feet.
            (p.hollow, p.open) = (middle + UP * 0.25, wide + 0.3);
        }
        self.gas(p);
    }

    /// Fire and sparks drawn to `p` from `wide` around it, never across the face behind `away`.
    fn drawn_in(&mut self, p: Vec3, away: Vec2, wide: f32, on: f32, n: usize, key: usize) {
        for j in 0..n {
            let beat = self.time * (0.9 + 0.7 * rand(key + j * 19)) + rand(key + j * 19 + 1);
            let k = key + (beat as usize % 256) * 67 + j * 19 + 5;
            let u = beat.fract();
            let d = circle((rand(k) - 0.5) * 4.1).rotate(away);
            let far = wide * (0.7 + 0.5 * rand(k + 1));
            let low = (p.y - far * (0.2 + 0.8 * rand(k + 2))).max(0.06);
            let from = pos(flat(p) + d * far, low);
            let swirl = pos(d.perp(), 0.) * (far * (0.4 + 0.5 * rand(k + 3)));
            let mid = from.lerp(p, 0.45) + swirl;
            let path = |v: f32| from.lerp(mid, v).lerp(mid.lerp(p, v), v);
            let v = u.powf(1.5);
            let live = smooth(u * 4.) * smooth((1. - u) * 6.) * on;
            // A thread of embers follows the first along its bend.
            for i in 0..if j % 3 == 0 { 7 } else { 1 } {
                let v = v - 0.035 * i as f32;
                if v <= 0. {
                    break;
                }
                let thin = 1. - i as f32 / 8.;
                let size = (0.016 + 0.016 * rand(k + 4)) * (0.5 + 0.5 * thin);
                let (at, next) = (path(v), path(v + 0.03));
                let speed = (next - at) * 26.;
                self.hot_drop(at, speed, size, (0.7 + 0.8 * u) * thin, live * thin);
            }
        }
    }

    /// A charge draws fire in from the ground and the air around it to a ball at the hands.
    /// `away` points from the caster to the hands, so nothing burns across face or arms.
    pub(crate) fn blaze_charge(&mut self, p: Vec3, r: f32, q: f32, power: u8, away: Vec2) {
        let on = smooth(q * 6.);
        let level = f32::from(power - 1);
        let core = r * 0.52 * on;
        let p = p + pos(away, 0.) * (0.1 + 0.9 * core) - UP * 0.1;
        let wide = (0.75 + 1.05 * q.sqrt()) * (1. + 0.22 * level);
        self.stain(pos(flat(p), 0.), wide * 0.95, 0.9 * q, 0.4 * on);
        let n = 9 + 6 * usize::from(power) + (9. * q) as usize;
        self.drawn_in(p, away, wide, on, n, 900);
        self.lick(p - UP * (0.3 * core), core * 2.3, 0.85 * on, 0.15, 31);
        self.core(p, core, 0.95 + 0.3 * q, 5);
        self.shimmer(p + UP * (1.6 * core), 0.4 + 1.4 * core, 0.5 * on, 3);
    }
    /// A flame that stands on `root`, about as high as 1.6 `half`.
    pub(crate) fn lick(&mut self, root: Vec3, half: f32, cover: f32, deep: f32, key: usize) {
        let at = root + self.cam.up * (0.78 * half);
        // The run has no end, so each flame enters it somewhere else and has its own pace.
        let age = (self.time * (0.62 + 0.3 * rand(key + 3)) + rand(key + 4)).fract();
        let mut p = self.billow(Show::Lick, key, at, half, age);
        (p.cover, p.deep) = (cover, deep);
        self.gas(p);
    }
    /// A Bolt before it flies. At `q` 1 its core has the size and heat of the shot.
    pub(crate) fn blaze_hand(
        &mut self,
        p: Vec3,
        r: f32,
        q: f32,
        power: u8,
        away: Vec2,
        key: usize,
    ) {
        let level = f32::from(power - 1);
        let on = smooth(q * 7.);
        let core = r * 0.8 * on * (0.42 + 0.58 * q);
        let wide = (0.42 + 0.36 * q) * (1. + 0.42 * level);
        self.drawn_in(p, away, wide, on, 5 + 4 * usize::from(power), key);
        let calm = 1. - 0.7 * smooth((q - 0.86) / 0.14);
        self.lick(p - UP * (0.3 * core), core * 2.4, 0.8 * on * calm, 0.1, key);
        self.core(p, core, 1. + 0.2 * q, 5);
    }
    /// A Bolt that never left: it falls apart into sparks and a little smoke.
    pub(crate) fn blaze_drop(&mut self, p: Vec3, r: f32, q: f32, age: f32, key: usize) {
        let core = r * (0.4 + 0.5 * q);
        for j in 0..5 {
            let k = key + j * 37;
            let u = age / (0.4 + 0.25 * rand(k));
            if u >= 1. {
                continue;
            }
            let a = rand(k + 1) * TAU;
            let d = self.cam.right * a.cos() + self.cam.up * a.sin();
            let at = p + d * (core * (0.3 + 1.1 * u.sqrt())) + UP * (0.45 * u);
            let mut g = self.jet(
                k,
                at,
                d + UP * u,
                core * (1.1 + 1.1 * u),
                1.1,
                0.25 + 0.75 * u,
            );
            (g.cover, g.worn) = (1. - smooth(u), 0.2 + 0.7 * u);
            self.gas(g);
        }
        for j in 0..8 + (14. * q) as usize {
            let k = key + j * 29 + 600;
            let d = circle(rand(k) * TAU);
            let v = pos(d, 0.) * (0.5 + 1.9 * rand(k + 1)) + UP * (0.2 + 1.8 * rand(k + 2));
            let size = 0.014 + 0.012 * rand(k + 4);
            self.spark(p, v, age, 0.3 + 0.4 * rand(k + 3), size);
        }
    }
    pub(crate) fn blaze_ball(&mut self, b: &Ball) {
        self.singe_shot(b);
        self.launch(b);
        let reach = if b.heavy { 4.6 } else { 3. } * (0.55 + 0.45 * f32::from(b.power));
        // Young fire keeps clear of the arms that threw it.
        let ahead = b.dir * (0.3 * (1. - smooth(b.flight / 2.)));
        self.comet(b.at + ahead, b.dir, b.radius, b.flight, reach, 1.);
        let n = self.across(b.dir);
        for j in 0..if b.heavy { 16 } else { 8 } * usize::from(b.power) {
            let k = j * 29 + 5;
            let u = (self.time * 1.9 + rand(k)).fract();
            let v = b.dir * (4. * rand(k + 3) - 1.)
                + n * ((rand(k + 1) - 0.5) * 5.)
                + UP * (1.8 * rand(k + 2));
            // It stays where it came loose while the ball flies on.
            let back = (u * 0.5 * 15.).min(b.flight);
            let size = (0.02 + 0.022 * rand(k + 4)) * smooth(b.flight);
            self.spark(b.at - b.dir * back, v, u * 0.5, 0.52, size);
        }
    }

    /// A flying shot: a ball of burning gas and what tears off it, which stays on its path,
    /// cools, lifts and turns to smoke.
    pub(crate) fn comet(
        &mut self,
        at: Vec3,
        dir: Vec3,
        r: f32,
        flight: f32,
        reach: f32,
        keep: f32,
    ) {
        let side = self.across(dir);
        let gap = 0.38 * r + 0.07;
        let first = (flight / gap) as i64;
        for i in (first - (reach / gap) as i64 - 1).max(0)..=first {
            let k = i as usize % 512 * 29 + 7;
            let back = flight - i as f32 * gap;
            let u = back / ((reach + gap) * (0.6 + 0.4 * rand(k + 4)));
            if u >= 1. {
                continue;
            }
            let s = rand(k) * 2. - 1.;
            // It still flies along for a moment.
            let drag = 0.35 * reach * (1. - (-2.2 * u).exp());
            let p = at - dir * (back - drag)
                + side * (s * r * (0.35 + 0.7 * u))
                + UP * (u * u * (0.3 + 0.6 * rand(k + 3)));
            let half = r * (1.55 + 0.8 * rand(k + 1)) * (1. - 0.2 * u);
            let mut g = self.jet(
                k,
                p,
                dir + UP * (0.5 * u),
                half,
                1.35,
                0.2 + 0.78 * u.sqrt(),
            );
            g.heat = 1.2 - 0.35 * rand(k + 2);
            g.cover = keep * smooth(back / r + 0.2) * (1. - smooth((u - 0.35) / 0.65));
            g.worn = 0.1 + 0.75 * u;
            g.deep = 0.3 * r;
            self.gas(g);
            if i % 4 == 0 {
                self.shimmer(p, half, 0.5 * (1. - u) * keep, k);
            }
        }
        self.core(at, r * (1.05 + 0.1 * keep) * keep, 1.2, 5);
    }

    /// A blast: a white flash, a ball of gas that rolls up and turns to smoke, fire that
    /// shoots out over the ground, a pressure wave, thrown embers and scorched ground.
    pub(crate) fn blaze_burst(&mut self, b: &Burst) {
        let (r, age) = (b.reach, b.age);
        let power = usize::from(b.power - 1);
        let last = if b.heavy { HEAVY_SMOKE } else { LIGHT_SMOKE };
        let ground = pos(flat(b.at), 0.);
        // Fire never crosses a ward that stopped the shot.
        let outward = |mut d: Vec2| {
            if let Some(n) = b.normal {
                d -= n * (n.dot(d).min(0.) * 2.);
            }
            d
        };
        let ward = b.normal.map(|n| pos(n, 0.));
        let ease = 1. - (-9. * age).exp();
        self.singe_blast(b);
        if ward.is_none() {
            let gone = 1. - smooth((age - 0.45 * SCORCH) / (0.55 * SCORCH));
            let mark = smooth(age * 9.) * gone;
            self.stain(b.at, r, 0.6 * (1. - smooth(age * 1.3)), 0.85 * mark);
            // Patches of ground glow and cool each at its own pace.
            for i in 0..if b.heavy { 9 + 2 * power } else { 3 } {
                let k = b.key + i * 47 + 23;
                let d = circle(i as f32 * 2.4 + rand(k)) * (r * (0.12 + 0.62 * rand(k + 1)));
                let cool = 1. - smooth(age * (0.4 + 0.7 * rand(k + 2)));
                let size = r * (0.12 + 0.24 * rand(k + 3).powi(2));
                let cool = cool * (0.25 + 0.75 * rand(k + 4).powi(2));
                self.stain(ground + pos(d, 0.), size, cool, 0.6 * mark);
            }
        }
        if age > last {
            return;
        }
        // Fast through the fire, then slowly through the smoke.
        let picture = |age: f32, last: f32| {
            let age = age.max(0.);
            0.03 + 0.62 * (1. - (-age / 0.15).exp()) + 0.35 * (age / last).min(1.)
        };
        // A short punch may hide who was hit. Then the gas opens round them, wider and wider.
        let hollow = pos(b.struck, 0.85);
        // Once it is thin enough to see through, the smoke may close again.
        let open = r * (0.95 * smooth((age - 0.03) / 0.17) - 0.75 * smooth((age - 0.24) / 0.3));
        // Fire turns to thin smoke within half a second.
        let thin = 1. - 0.62 * smooth((age - 0.12) / 0.2);
        // The middle, then smaller ones that go off a moment later beside it.
        for i in 0..if b.heavy { 5 } else { 2 } {
            let k = b.key + i * 61 + 9;
            let late = if i == 0 { 0. } else { 0.008 * i as f32 };
            let own = if i == 0 {
                last
            } else {
                last * (0.3 + 0.4 * rand(k))
            };
            if age < late || age - late >= own {
                continue;
            }
            let u = (age - late) / own;
            let a = picture(age - late, own);
            let mut half = r / 0.7 * (1. + 0.3 * (-12. * age).exp());
            let mut at = ground;
            if i > 0 {
                half *= 0.36 + 0.32 * rand(k + 1).powi(2);
                let d = outward(circle(i as f32 * 2.1 + rand(b.key) * TAU));
                at += pos(d, 0.) * (r * (0.24 + 0.24 * rand(k + 2)));
            }
            if let Some(n) = ward {
                half *= 0.6;
                at = b.at + n * (0.3 * r) - UP * (0.4 * half);
            }
            at += UP * (0.6 * half + 0.5 * r * u.powf(0.8));
            let mut p = self.billow(Show::Boom, k, at, half, a);
            p.heat =
                (0.95 + 0.75 * (-15. * age).exp()) * (1. - 0.78 * smooth((age - 0.075) / 0.22));
            p.cover = thin * (1. - smooth((u - 0.4) / 0.6));
            p.worn = 0.05 + 0.3 * smooth((age - 0.08) / 0.3) + 0.45 * u * u;
            p.lit = 1. - 0.75 * smooth((age - 0.12) / 0.25);
            p.deep = 0.3 * r;
            (p.hollow, p.open) = (hollow, open);
            self.gas(p);
        }
        // Fire runs out over the ground to the real edge of the blast.
        let n = if b.heavy { 11 } else { 7 } + 2 * power;
        for i in 0..n {
            let k = b.key + i * 41;
            let t = age / (0.2 + 0.24 * rand(k + 2)) / if b.heavy { 1.2 } else { 1. };
            if t >= 1. {
                continue;
            }
            let d = pos(
                outward(circle((i as f32 + 0.8 * rand(k)) * TAU / n as f32)),
                0.,
            );
            let half = r * (0.18 + 0.26 * rand(k + 4)) * (0.45 + 0.55 * ease);
            let far = r * (0.12 + (0.34 + 0.34 * rand(k + 5)) * ease);
            let high = ward.map_or(0.5 * half, |_| b.at.y) + 0.2 * r * t * t;
            let at = pos(flat(b.at), high) + d * far;
            let mut p = self.jet(k, at, d + UP * (0.5 * t), half, 1.3, 0.1 + 0.85 * t.sqrt());
            p.heat =
                (1.12 - 0.3 * rand(k + 6) - 0.4 * smooth(age / 0.1)) * (1. - 0.8 * smooth(t * 1.3));
            p.lit = 1. - t;
            p.cover = 1. - smooth((t - 0.4) / 0.6);
            p.worn = 0.12 + 0.75 * t;
            p.deep = 0.25 * half;
            (p.hollow, p.open) = (hollow, 0.8 * open);
            self.gas(p);
        }
        // Low smoke creeps out over the scorched ground, so the cloud above has a foot.
        for i in 0..if b.heavy && ward.is_none() { 8 } else { 0 } {
            let k = b.key + i * 37 + 5000;
            let u = age / (last * (0.45 + 0.4 * rand(k)));
            if u >= 1. {
                continue;
            }
            let d = pos(circle((i as f32 + rand(k + 1)) * TAU / 8.), 0.);
            let far = r * (0.25 + (0.35 + 0.3 * rand(k + 2)) * u.sqrt());
            let half = r * (0.2 + 0.16 * rand(k + 3)) * (0.7 + 0.5 * u);
            let at = ground + d * far + UP * (0.3 * half + 0.25 * r * u * u);
            let mut p = self.jet(k, at, d + UP * (0.3 + 0.5 * u), half, 1.4, 0.62 + 0.36 * u);
            (p.heat, p.lit) = (0.3, 0.3);
            p.cover = 0.5 * smooth((age - 0.1) / 0.2) * (1. - smooth(u));
            p.worn = 0.25 + 0.6 * u;
            p.deep = 0.4 * half;
            self.gas(p);
        }
        // Burning pieces thrown clear, each with its own trail of smoke.
        for i in 0..if b.heavy { 5 } else { 2 } + 2 * power {
            let k = b.key + i * 83 + 17;
            let pace = 1.3 + 0.7 * rand(k + 5);
            let d = pos(outward(circle(i as f32 * 2.4 + 2. * rand(k))), 0.);
            let tall = r * (0.45 + 0.6 * rand(k + 1));
            let path = |u: f32| {
                ground + d * (r * (0.2 + 0.95 * u)) + UP * (0.1 + tall * 4. * u * (1. - u))
            };
            for j in 0..9 {
                // Trail pieces are set down along the path and stay there.
                let set = j as f32 * 0.09;
                let since = age - set / pace;
                let u = since / 0.3;
                if !(0. ..1.).contains(&u) {
                    continue;
                }
                let at = path(set) + UP * (0.25 * u * u);
                let way = path(set + 0.05) - path(set);
                let half = r * (0.04 + 0.05 * rand(k + j * 3)) * (0.7 + 1.1 * u);
                let mut p = self.jet(k + j * 5, at, way, half, 1.5, 0.25 + 0.75 * u.sqrt());
                p.heat = 0.95 - 0.7 * smooth(u * 3.5);
                (p.cover, p.worn, p.lit) = (0.7 * (1. - smooth(u)), 0.25 + 0.65 * u, 0.4);
                (p.hollow, p.open) = (hollow, 0.8 * open);
                self.gas(p);
            }
            let u = age * pace;
            if u < 1. {
                let v = (path(u + 0.02) - path(u)) * (50. * pace);
                self.hot_drop(path(u), v, 0.045 * grow(b.power), 1.6 - 0.8 * u, 1.);
            }
        }
        // The head carries into the blast, so contact never drops a frame of fire.
        let left = 1. - smooth(age / 0.07);
        if left > 0.02 && b.flight > 0.3 {
            let start = pos(flat(b.at), if ward.is_some() { b.at.y } else { 1.1 });
            let reach = 2.6 * (0.55 + 0.45 * f32::from(b.power));
            self.comet(start, b.dir, b.head(), b.flight, reach, left);
        }
        let middle = ward.map_or(ground + UP * (0.55 * r), |n| b.at + n * 0.2);
        let flash = 1. - smooth(age / 0.075);
        self.shine(middle, r * (1. + 4. * age), FLASH, 1.5 * flash);
        self.shine(middle, r * 1.5, EMBER, 0.32 * (1. - smooth(age / 0.3)));
        let wave = age / if b.heavy { 0.3 } else { 0.2 };
        if wave < 1. && ward.is_none() {
            let wide = r * (0.5 + 1.7 * (1. - (1. - wave) * (1. - wave)));
            let at = ground + UP * 0.1;
            let mut p = Plume::new(Show::Shock, 0, at, Vec3::X * wide, Vec3::Z * wide, 0.);
            (p.cover, p.deep) = ((1. - wave) * if b.heavy { 1. } else { 0.6 }, 1.);
            self.gas(p);
        }
        let hot = smooth(age * 8.) * (1. - smooth((age - 0.15) / 0.8));
        self.shimmer(
            middle + UP * (r * (0.5 + 0.5 * age)),
            r * 1.25,
            0.4 * hot,
            b.key,
        );
        for j in 0..if b.heavy { 34 } else { 15 } * (power + 1) {
            let k = b.key + j * 31 + 11;
            let d = outward(circle(rand(k) * TAU));
            let fast = rand(k + 1);
            let up = 1.6 + 6.4 * rand(k + 2);
            let v = pos(d * (r * (0.9 + 4.2 * fast * fast)), up) + b.dir * 0.6;
            let life = if b.heavy { 1.15 } else { 0.62 } * (0.4 + 0.6 * rand(k + 4));
            let size = 0.024 + 0.034 * rand(k + 3).powi(3);
            self.spark(middle, v, age, life, size);
        }
    }

    pub(crate) fn blaze_character(
        &mut self,
        licks: &[Lick],
        chest: Vec3,
        heat: f32,
        trail: Vec3,
        power: u8,
    ) {
        let s = heat.sqrt();
        let taller = 1. + 0.16 * f32::from(power - 1);
        for (i, l) in licks.iter().enumerate() {
            let k = l.key;
            let half = l.length * taller * (0.75 + 0.45 * rand(k + 2)) * s;
            let root = l.root + self.cam.eye * 0.14 - UP * 0.08;
            let at = root + self.cam.up * (0.78 * half) + trail * (0.12 * half);
            let age = (self.time * (0.9 + 0.4 * rand(k + 3)) + rand(k + 4)).fract();
            let mut p = self.billow(Show::Lick, k, at, half, age);
            // Movement drags the tops along and leaves the roots on the body.
            p.y += trail * (0.16 * half);
            // It licks round the character and leaves the chest clear.
            (p.hollow, p.open) = (chest, 0.42 * taller);
            (p.heat, p.cover, p.worn, p.deep) = (1.1, 0.88 * s.min(1.), 0.3, 0.1);
            self.gas(p);
            if i % 4 == 0 {
                self.shimmer(at + UP * 0.3, half * 1.2, 0.5 * s, k);
            }
            for j in 0..2 {
                let u = (self.time * 1.3 + rand(k + 9 + j)).fract();
                let v = l.out * 1.3 + UP * 2.6 + trail * 0.3;
                self.spark(l.root, v, u * 0.7, 0.7, 0.014 * s * smooth(u * 5.));
            }
        }
    }

    pub(crate) fn blaze_pine(&mut self, low: Vec3, peak: Vec3, key: usize, heat: f32, flame: f32) {
        let time = self.time;
        let grow = heat.sqrt() * (0.4 + 0.6 * flame.sqrt());
        // Dark smoke climbs from the top.
        for i in 0..6 {
            let k = key + i * 53 + 200;
            let u = (time * 0.4 + i as f32 / 6. + 0.1 * rand(k)).fract();
            let side = self.cam.right * ((rand(k + 1) - 0.5) * (0.4 + 1.1 * u));
            let at = peak + UP * (0.1 + 2.1 * u) + side;
            let half = (0.4 + 0.75 * u) * grow;
            let mut p = self.jet(k, at, UP + side * 0.4, half, 1.1, 0.5 + 0.5 * u);
            p.cover = 0.8 * smooth(u * 5.) * (1. - smooth((u - 0.4) / 0.6));
            (p.worn, p.tint) = (0.2 + 0.6 * u, SMOKE * 0.6);
            self.gas(p);
        }
        for i in 0..12 {
            let k = key + i * 31 + 7;
            let u = (i as f32 + rand(k)) / 12.;
            let wide = (1. - 0.75 * u) * (0.35 + 0.65 * flame);
            let out = self.cam.right * ((rand(k + 1) * 2. - 1.) * wide);
            let root = low.lerp(peak, u) + out + self.cam.eye * (0.8 * rand(k + 2) - 0.1);
            let half = (0.6 + 0.45 * rand(k + 4)) * grow;
            self.lick(root, half, 0.95, 0.3, k);
            for j in 0..2 {
                let u = (time * 0.7 + rand(k + j)).fract();
                self.spark(root, out + UP * 2.8, u * 0.9, 0.9, 0.016 * grow);
            }
        }
        self.shimmer(peak + UP * 0.7, 1.4 * grow, 0.8 * grow, key);
    }

    /// Stone that fire struck: soot round the place, with a dull glow in its middle.
    pub(crate) fn blaze_stone(&mut self, first: usize, at: Vec3, hot: f32) {
        for v in &mut self.solid[first..] {
            if v.ink[2] != 1. {
                continue;
            }
            let near = 1. - smooth(Vec3::from_array(v.position).distance(at) / 1.5);
            let soot = 1. - 0.62 * hot * near;
            for (a, dark) in v.color.iter_mut().zip([1., 0.94, 0.88]) {
                *a *= soot * (1. - (1. - dark) * near);
            }
        }
        self.shine(at, 0.75, EMBER, 0.5 * hot);
    }
}
