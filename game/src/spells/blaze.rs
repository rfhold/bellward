//! Fire: rolling masses lit from within, in lantern amber and clay, that cool to thin plum smoke.
//! Every mass is built from soft lobes of different sizes. `fire.rs` reads the snapshot.
use crate::{draw::*, sim::size as grow, spells::beam::smooth, spells::fire::*};
use glam::{Vec2, Vec3, vec3, vec4};
use std::f32::consts::TAU;

const FLOW: f32 = 100.;
const LOBE: f32 = 101.;
const TATTER: f32 = 102.;
const ARC: f32 = 103.;
const STAIN: f32 = 104.;

/// How strongly a burning Keeper's cloth takes the fire colour.
pub const FIRE_TINT: f32 = 0.4;
/// How bright broken molten stone glows.
pub(crate) const FIRE_ORE: f32 = 0.3;

/// Plum soot, deep red, orange, amber, cream. Matches `tones` in ink.wgsl.
const TONES: [Vec3; 5] = [
    vec3(0.060, 0.040, 0.050),
    vec3(0.50, 0.045, 0.011),
    vec3(1.12, 0.215, 0.021),
    vec3(1.56, 0.62, 0.066),
    vec3(2.10, 1.50, 0.66),
];
/// Tone by heat, 0 (soot) to 4 (cream).
fn tone(t: f32) -> Vec3 {
    let t = t.clamp(0., 3.999);
    let i = t as usize;
    TONES[i].lerp(TONES[i + 1], smooth((t.fract() - 0.11) / 0.78))
}

/// One station along a stream.
struct Rib {
    at: Vec3,
    r: f32,
    heat: f32,
    solid: f32,
    along: f32,
}

/// One rolling body of fire. It cools through the tones and then tears apart.
struct Lobe {
    at: Vec3,
    /// The way it rolls and streaks.
    out: Vec3,
    r: f32,
    /// 0 smoke to 4 cream.
    heat: f32,
    /// 0 whole to 1 gone.
    worn: f32,
    key: usize,
}

impl Frame {
    fn lobe(&mut self, l: &Lobe) {
        if l.r < 0.02 || l.worn >= 1. {
            return;
        }
        let eye = self.cam.eye;
        let flat_out = l.out - eye * l.out.dot(eye);
        // A lobe that rolls toward the camera has no clear direction, so lean on the sky.
        let x = (flat_out + self.cam.up * 0.15).normalize_or(self.cam.up);
        let y = eye.cross(x);
        // Sky side in the lobe's own frame, for the hot rim.
        let sky = (self.cam.up * 0.8 - self.cam.right * 0.35 + x * 0.6).normalize();
        let c = vec4(l.heat, l.r, l.worn.max(0.), sky.dot(y).atan2(sky.dot(x)));
        let r = l.r * 1.4;
        self.card(l.at, x * r, y * r, c, LOBE, rand(l.key) * 60.);
    }
    fn flow(&mut self, n: usize, speed: f32, rib: impl Fn(f32) -> Rib) {
        let mut prev = None;
        for i in 0..=n {
            let u = i as f32 / n as f32;
            let (a, b) = (rib((u - 0.02).max(0.)), rib((u + 0.02).min(1.)));
            let v = rib(u);
            let w = v.r.max(0.004);
            let side = self.across(b.at - a.at) * w;
            let c = vec4(v.heat, w, speed, v.solid.clamp(0., 1.));
            // World distance across keeps streaks straight where the width changes.
            let l = Vertex::new(v.at - side, c, FLOW, u, -w, v.along);
            let r = Vertex::new(v.at + side, c, FLOW, u, w, v.along);
            if let Some((p, q)) = prev {
                self.fx.extend([p, q, l, q, r, l]);
            }
            prev = Some((l, r));
        }
    }
    /// A torn wisp that streams from a round root.
    fn tatter(&mut self, root: Vec3, lean: Vec3, r: f32, heat: f32, key: usize) {
        if r > 0.015 {
            let c = vec4(heat, r, 2.4 + 1.6 * rand(key), lean.length());
            let w = self.across(lean) * r;
            self.card(
                root + lean * 0.5,
                lean * 0.5,
                w,
                c,
                TATTER,
                rand(key + 1) * 40.,
            );
        }
    }
    /// Path shared by every spark: thrown, dragged, and resting where it lands.
    pub(crate) fn thrown(from: Vec3, v: Vec3, age: f32, rest: f32) -> (Vec3, bool) {
        let drag = (1. - (-2.6 * age).exp()) / 2.6;
        let mut p = from + v * drag - UP * (4.6 * age * age);
        let landed = p.y < rest;
        p.y = p.y.max(rest);
        (p, landed)
    }
    /// A small flat diamond instead of a white streak.
    pub(crate) fn fleck(&mut self, p: Vec3, dir: Vec3, size: f32, heat: f32) {
        if size < 0.003 {
            return;
        }
        let d = (dir - self.cam.eye * dir.dot(self.cam.eye)).normalize_or(self.cam.up);
        let n = self.cam.eye.cross(d) * size;
        let c = tone(heat).extend(1.);
        self.tri([p - d * size * 1.7, p + n, p + d * size * 1.7], c);
        self.tri([p - d * size * 1.7, p - n, p + d * size * 1.7], c);
    }
    pub(crate) fn spark(&mut self, from: Vec3, v: Vec3, age: f32, life: f32, size: f32) {
        let t = age / life;
        if (0. ..1.).contains(&t) {
            let (p, _) = Self::thrown(from, v, age, 0.03);
            self.fleck(p, v - UP * (9.2 * age), size * (1. - t * t), 3.4 - 1.9 * t);
        }
    }
    /// Flat painted soot on the ground. It has no cracks and no texture.
    pub(crate) fn stain(&mut self, p: Vec3, r: f32, glow: f32, alpha: f32) {
        if alpha > 0.005 {
            let c = vec4(glow, r, rand((p.x * 91.) as usize) * 40., alpha);
            self.card(pos(flat(p), 0.022), Vec3::X * r, Vec3::Z * r, c, STAIN, 0.);
        }
    }

    /// Light inside a mass, so its middle glows through the painted surface.
    fn heart(&mut self, p: Vec3, r: f32, power: f32) {
        if power > 0.01 && r > 0.01 {
            self.clear_halo(p, r * 2.4, vec4(1.9, 0.55, 0.04, 0.3 * power));
            self.halo(p, r, vec4(2.5, 1.6, 0.55, 0.42 * power));
        }
    }

    /// Spill light in the lanterns' amber. `c.x` carries the strength.
    pub(crate) fn fire_glow(&mut self, a: Vec2, b: Vec2, c: Vec3, r: f32) {
        self.glow(a, b, vec3(1.05, 0.285, 0.036) * (c.x / 1.49), r);
    }
    /// Grass that fire passes over: bent outward, dark, and lit at the tips while it is close.
    fn singed(&mut self, p: Vec3, out: Vec3, grow: f32, lit: f32, key: usize) {
        if grow < 0.02 || crate::sim::land::depth(flat(p)) > 0. {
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
    fn singe_jet(&mut self, jet: &Jet, owner: usize) {
        let fed = 1. - smooth(jet.since / 14.);
        for i in (jet.start / 0.24).ceil() as usize..(jet.end / 0.24) as usize {
            let d = i as f32 * 0.24;
            let (p, w, dir) = jet.at(d);
            for sign in [-1., 1.] {
                let k = i * 2 + usize::from(sign > 0.) + owner * 400;
                let side = pos(flat(dir).perp(), 0.) * sign;
                let gust = 0.8 + 0.2 * (self.time * 17. + k as f32 * 1.9).sin();
                let grow = smooth((jet.end - d) / 0.7) * fed * gust * smooth(d / 1.2);
                let at = p + side * (w * (0.5 + 0.9 * rand(k)));
                self.singed(at, side * 0.8 + dir, grow, 1., k);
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
    fn gather(&mut self, p: Vec3, r: f32, size: f32) {
        for j in 0..7 {
            let k = j * 19 + 3;
            let u = (self.time * 2.2 + rand(k)).fract();
            let a = rand(k + 1) * TAU;
            let d = self.cam.right * a.cos() + self.cam.up * a.sin();
            let fade = smooth(u * 3.) * smooth((1. - u) * 4.);
            self.fleck(p + d * r * (2.8 - 2.2 * u), d, size * fade, 2.2 + u);
        }
    }

    /// The shot leaving the hand: a short spray that the ball outruns.
    fn launch(&mut self, b: &Ball) {
        let t = b.flight / if b.heavy { 3. } else { 2.2 };
        if t >= 1. {
            return;
        }
        let from = b.at - b.dir * b.flight;
        let n = self.across(b.dir);
        let s = b.radius * (1. - smooth(t)) * smooth(t * 6. + 0.3);
        for i in 0..if b.heavy { 9 } else { 6 } {
            let k = i * 23 + 71;
            let sign = if i % 2 == 0 { 1. } else { -1. };
            let d = b.dir * (0.5 + rand(k)) + n * (sign * (0.25 + 0.75 * rand(k + 1)));
            let root = from + d * (b.radius * (0.5 + 2.4 * t));
            let size = s * (0.22 + 0.2 * rand(k + 3));
            let lean = d.normalize() * (size * (3. + 2. * rand(k + 2)));
            self.tatter(root, lean, size * 1.6, 3.7 - 2.2 * t, k);
        }
        for i in 0..8 {
            let k = i * 31 + 5;
            let v = b.dir * (3. + 5. * rand(k)) + n * ((rand(k + 1) - 0.5) * 7.) + UP * rand(k + 2);
            self.spark(from, v, b.flight / 15., 0.3, 0.026);
        }
    }

    pub(crate) fn blaze_jet(&mut self, jet: &Jet, owner: usize) {
        self.singe_jet(jet, owner);
        let released = smooth(jet.since / 14.);
        let power = f32::from(jet.power);
        let base = self.time * 10.;
        let live = |d: f32| {
            smooth((d - jet.start) / 0.9) * smooth((jet.end - d) / 0.45) * (1. - 0.75 * released)
        };
        // Slots ride the flow, so a lobe keeps its size and side from hand to target.
        let slots = |gap: f32| {
            ((base - jet.end) / gap).ceil() as i64..=((base - jet.start) / gap).floor() as i64
        };
        let gap = 0.3 / (0.6 + 0.4 * power);
        // More lobes fill the outline, so they sit closer in to keep it near the real width.
        let tuck = 1.13 - 0.13 * power;
        for i in slots(gap) {
            let d = base - i as f32 * gap;
            let k = i.rem_euclid(4096) as usize * 31 + owner * 17;
            let (p, w, dir) = jet.at(d);
            let side = self.across(dir) * if rand(k) < 0.5 { 1. } else { -1. };
            let off = tuck * (0.45 + 0.65 * rand(k + 1));
            let r = w * tuck * (0.5 + 0.8 * rand(k + 2).powi(2)) * live(d);
            self.lobe(&Lobe {
                at: p + side * (w * off) + UP * (0.02 * d),
                out: -dir + side * 0.6,
                r,
                heat: 3.1 - 0.13 * d - 0.8 * rand(k + 3),
                worn: 0.25 * rand(k + 4) + 0.5 * released,
                key: k,
            });
        }
        let gap = 0.2 / (0.7 + 0.3 * power);
        for i in slots(gap) {
            let d = base - i as f32 * gap;
            let k = i.rem_euclid(4096) as usize * 37 + owner * 11 + 5;
            let (p, w, dir) = jet.at(d);
            let side = self.across(dir) * if rand(k) < 0.5 { 1. } else { -1. };
            let at = 0.75 + 0.45 * rand(k + 1);
            let r = (0.02 + w * (0.2 + 0.3 * rand(k + 2))) * live(d);
            let lean =
                -dir * (r * (2.8 + 2.6 * rand(k + 3))) + side * (r * 0.9 * at) + UP * (0.5 * r);
            self.tatter(
                p + side * (w * at),
                lean,
                r,
                2.9 - rand(k + 4) - 0.12 * d,
                k,
            );
            if i % 3 == 0 {
                let q = p + side * (w * (1. + rand(k + 5)));
                self.fleck(q, -dir, (0.012 + 0.012 * rand(k + 6)) * live(d), 2.6);
            }
        }
        let (time, eye) = (self.time, self.cam.eye);
        let n = (jet.length() * 5.).ceil().clamp(5., 44.) as usize;
        let seed = owner as f32 * 23.;
        self.flow(n, 21., |u| {
            let d = jet.start + (jet.length() + 0.15) * u;
            let (p, w, dir) = jet.at(d);
            let front = jet.end + 0.15 - d;
            let back = d - jet.start;
            let loose = released * (1. - smooth(back / 2.6));
            let round = smooth(front / (0.35 + w)).sqrt();
            let tail = smooth(jet.since / 3.) * (1. - smooth(back / 1.8));
            Rib {
                at: p + dir * (d - jet.end).max(0.),
                r: (w * 1.5 + 0.1)
                    * (0.12 + 0.88 * round)
                    * (0.3 + 0.7 * smooth(back / 0.7))
                    * (1. - 0.6 * loose),
                heat: 1.22
                    - 0.075 * d
                    - 0.6 * loose
                    - 0.35 * released
                    - 1.1 * tail
                    - 0.45 * (1. - round),
                solid: (1. - 0.75 * tail)
                    * (0.25 + 0.75 * smooth(front / 0.5))
                    * (1. - loose)
                    * (1. - 0.5 * released),
                along: d * 1.45 + seed,
            }
        });
        // Each level adds a hotter stream inside, so stronger fire reads as layers.
        for j in 1..jet.power {
            let j = f32::from(j);
            let thin = 1. - 0.3 * j;
            self.flow(n, 23. + 3. * j, |u| {
                let d = jet.start + jet.length() * (0.96 - 0.12 * j) * u;
                let (p, w, dir) = jet.at(d);
                let sway = (d * 2.3 - time * 11. + 2. * j).sin() * 0.22 * w * smooth(d);
                Rib {
                    at: p + eye.cross(dir).normalize_or(UP) * sway,
                    r: (w * 1.5 + 0.1) * thin * (0.3 + 0.7 * smooth((d - jet.start) / 0.7)),
                    heat: 1.12 + 0.12 * j - 0.06 * d - 0.5 * released,
                    solid: live(d) * smooth((1. - u) * 3.) * 0.92,
                    along: d * 1.45 / thin + seed + 9. * j,
                }
            });
        }
    }

    /// Fire stopped by a body, ward or rock splits round it and climbs.
    pub(crate) fn blaze_landings(&mut self, landings: &[Landing]) {
        if let Some(hit) = landings
            .iter()
            .rev()
            .find(|h| h.target.is_some() && h.surface.is_none())
        {
            let a = 0.5 * (1. - smooth((hit.age - 0.2) / 0.4));
            let r = 1.05 * grow(hit.power);
            self.stain(hit.at + hit.dir * 0.1, r, 1. - smooth(hit.age * 3.), a);
        }
        for l in landings {
            let k = l.key;
            let scale = grow(l.power);
            let out = l.surface.map_or(-l.dir, |n| pos(n, 0.));
            let across = pos(flat(l.dir).perp(), 0.);
            if !l.order.is_multiple_of(3) {
                let v = out * (1. + 2. * rand(k + 19))
                    + across * ((rand(k + 20) - 0.5) * 6.)
                    + UP * (0.6 + 3.4 * rand(k + 21));
                self.spark(
                    l.at + out * 0.1,
                    v,
                    l.age,
                    0.55,
                    0.012 + 0.014 * rand(k + 22),
                );
            }
            let t = l.age / (0.36 + 0.24 * rand(k + 1));
            if t >= 1. {
                continue;
            }
            // Alternate sides leave the middle of a Keeper clear.
            let sign = if l.order.is_multiple_of(2) { 1. } else { -1. };
            let side = across * (sign * (0.35 + 0.65 * rand(k + 2)));
            let ease = 1. - (1. - t) * (1. - t);
            let at = l.at
                + out * 0.18
                + side * ((0.14 + 0.42 * ease) * scale)
                + UP * ((0.75 * t - 0.35 * rand(k + 3)) * scale);
            let live = smooth(t * 5. + 0.2);
            // Spent fire in open air has nothing to pile against, so it only frays.
            let open = l.target.is_none() && l.surface.is_none();
            if open || l.order % 3 == 1 {
                let lean = (UP * (0.4 + 0.5 * rand(k + 4)) + side * 0.5) * scale;
                let r = (0.09 + 0.11 * rand(k + 5)) * live * (1. - smooth((t - 0.3) / 0.7)) * scale;
                self.tatter(at, lean, r, 3.7 - 3.2 * t, k);
            } else {
                self.lobe(&Lobe {
                    at,
                    out: side + UP * 0.8 + out * 0.4,
                    r: (0.15 + 0.25 * rand(k + 5).powi(2)) * live * (0.7 + 0.5 * ease) * scale,
                    heat: 3.8 - 3.4 * t - 0.5 * rand(k + 6),
                    worn: smooth((t - 0.12) / 0.75),
                    key: k,
                });
            }
        }
    }

    pub(crate) fn blaze_charge(&mut self, p: Vec3, r: f32, q: f32, power: u8) {
        let time = self.time;
        let r = r * 1.1 * smooth(q * 6.);
        let n = 12 + 5 * usize::from(power - 1);
        for j in 0..n {
            let k = j * 17 + 3;
            let u = (time * (1.2 + rand(k)) + rand(k + 1)).fract();
            let sign = if j % 2 == 0 { 1. } else { -1. };
            let a = -1.1 + 2.5 * u;
            let d = self.cam.right * (sign * a.cos()) + self.cam.up * a.sin();
            let live = smooth(u * 4.) * smooth((1. - u) * 2.5);
            let lean = (d * 0.6 + self.cam.up) * (r * (0.45 + 0.45 * rand(k + 2)));
            self.tatter(
                p + d * (r * 0.7),
                lean,
                r * (0.16 + 0.16 * rand(k + 3)) * live,
                3.1,
                k,
            );
        }
        self.head(p, UP, r, 2.3 + 0.7 * q, 1., power);
        self.heart(p, r * 0.9, smooth(q * 4.) * (0.5 + 0.5 * q));
        self.gather(p, r, 0.022);
    }
    /// The round body of a charge or shot: small lobes pushed out from behind one large one.
    fn head(&mut self, at: Vec3, out: Vec3, r: f32, heat: f32, left: f32, power: u8) {
        let time = self.time;
        let side = self.across(out);
        for j in 0..7 + 2 * usize::from(power) {
            let k = j * 23 + 11;
            let u = (time * (1.1 + 0.9 * rand(k)) + rand(k + 1)).fract();
            let s = rand(k + 2) * 2. - 1.;
            let d = -out * (1.7 * u - 0.6) + side * (s * (1.1 - 0.4 * u));
            self.lobe(&Lobe {
                at: at + d * (r * 0.75),
                out: d,
                r: r * (0.25 + 0.3 * rand(k + 3)) * smooth(u * 4.) * smooth((1. - u) * 3.) * left,
                heat: heat - 0.5 - 1.3 * u,
                worn: 0.3 * u,
                key: k,
            });
        }
        self.lobe(&Lobe {
            at,
            out,
            r: r * left,
            heat,
            worn: 0.,
            key: 5,
        });
    }

    /// What a shot sheds. Slots are fixed to the flight path, so pieces stay where they fell.
    fn shed(&mut self, at: Vec3, dir: Vec3, r: f32, flight: f32, reach: f32, keep: f32, power: u8) {
        let gap = 0.34 * r + 0.05;
        let side = self.across(dir);
        let first = (flight / gap) as i64;
        let tail = flight.min(reach);
        for i in (first - (reach / gap) as i64 - 1).max(0)..=first {
            let back = flight - i as f32 * gap;
            let f = back / (reach + gap);
            if f >= 1. {
                continue;
            }
            let k = i as usize % 512 * 29 + 7;
            let s = rand(k) * 2. - 1.;
            let rise = UP * (0.16 * back * back / reach);
            let p = at - dir * back + side * (s * r * (0.85 - 0.3 * f)) + rise;
            self.lobe(&Lobe {
                at: p,
                out: -dir + side * (s * 0.7),
                r: r * (0.3 + 0.55 * rand(k + 1).powi(2))
                    * smooth(back / (0.8 * r))
                    * (1. - 0.5 * f)
                    * keep,
                heat: 3.3 - 3.5 * f - 0.6 * rand(k + 2) - (1. - keep),
                worn: smooth((f - 0.35) / 0.65).max(1. - keep),
                key: k,
            });
        }
        // The hot wake that ties the pieces to the head.
        if tail > 0.1 {
            let n = (tail * 6.).clamp(8., 26.) as usize;
            self.flow(n, 7.5, |u| {
                let d = tail * 0.8 * u;
                Rib {
                    at: at - dir * d + UP * (0.045 * d * d),
                    r: r * (1.05 - 0.6 * u) * (0.35 + 0.65 * keep),
                    heat: 1.1 - 1.5 * u - 0.9 * (1. - keep),
                    solid: (1. - 0.85 * u * u) * keep,
                    along: (flight - d) * 0.95 / r.max(0.12),
                }
            });
        }
        for j in 0..10 + 6 * i64::from(power - 1) {
            let k = j as usize * 23 + 7;
            let u = (self.time * (1.8 + 1.5 * rand(k)) + rand(k + 1)).fract();
            let s = rand(k + 2) * 2. - 1.;
            let live = smooth(u * 4.) * smooth((1. - u) * 2.5) * keep;
            let root =
                at + dir * (r * (0.5 - u) - tail * 0.6 * u) + side * (s * r * (1.1 - 0.5 * u));
            let lean = -dir * (r * (0.9 + 1.3 * rand(k + 3))) + side * (s * 0.4 * r);
            self.tatter(
                root,
                lean,
                r * (0.14 + 0.18 * rand(k + 4)) * live,
                3.7 - 2.6 * u,
                k,
            );
        }
    }
    pub(crate) fn blaze_ball(&mut self, b: &Ball) {
        self.singe_shot(b);
        self.launch(b);
        let r = b.radius * if b.heavy { 1.12 } else { 1.2 };
        let reach = if b.heavy { 3.4 } else { 2.3 } * (0.6 + 0.4 * grow(b.power));
        self.shed(b.at, b.dir, r, b.flight, reach, 1., b.power);
        self.head(b.at, b.dir, r, 3., 1., b.power);
        self.heart(b.at, r * 0.9, 1.);
        let n = self.across(b.dir);
        // Pushed air ahead of the nose, one line per level.
        for j in 0..b.power {
            let far = 1.42 + 0.26 * f32::from(j);
            let c = tone(2.6).extend((0.4 - 0.08 * f32::from(j)) * smooth(b.flight));
            self.strip(14, c, ARC, 0., |u| {
                let a = (u - 0.5) * (1.5 - 0.3 * f32::from(j));
                let d = b.dir * a.cos() + n * a.sin();
                (b.at + d * (r * far), d * 0.024)
            });
        }
        for j in 0..if b.heavy { 9 } else { 5 } * usize::from(b.power) {
            let k = j * 29 + 5;
            let u = (self.time * 2.4 + rand(k)).fract();
            let v = -b.dir * 3. + n * ((rand(k + 1) - 0.5) * 5.) + UP * (1.5 * rand(k + 2));
            self.spark(
                b.at - b.dir * r,
                v,
                u * 0.42,
                0.45,
                0.028 * smooth(b.flight),
            );
        }
    }

    pub(crate) fn blaze_burst(&mut self, b: &Burst) {
        let r = b.reach;
        let power = usize::from(b.power - 1);
        let start = pos(flat(b.at), 1.23);
        let ease = 1. - (-b.t * 8.).exp();
        let base = if b.normal.is_some() {
            b.at
        } else {
            pos(flat(b.at), 0.16 * r)
        };
        // Pieces never cross a ward that stopped the shot.
        let outward = |mut d: Vec2| {
            if let Some(n) = b.normal {
                d -= n * (n.dot(d).min(0.) * 2.);
            }
            d
        };
        self.singe_blast(b);
        if b.normal.is_none() {
            let mark = smooth(b.t * 7.) * (1. - smooth((b.t - 0.5) / 0.48));
            self.stain(b.at, r, 1. - smooth(b.t * 1.9), 0.62 * mark);
        }
        // Stronger blasts open from the middle outward, so whoever stands inside shows early.
        let clear = [0., 0.7, 0.9][power];
        let (eye, body) = (self.cam.eye, pos(flat(b.at), 0.9));
        let front = pos(flat(eye).normalize_or(Vec2::Y), 0.);
        let open = |p: Vec3| {
            let q = p - body;
            clear * (1. - smooth(((q - eye * q.dot(eye)).length() / r - 0.12) / 0.55))
        };
        let n = if b.heavy {
            15 + 2 * power
        } else {
            7 + 2 * power
        };
        let smoke = |f: &mut Frame, i: usize| {
            let k = b.key + i * 61 + 9;
            let late = 0.14 + 0.2 * rand(k + 5);
            let u = (b.t - late) / (1. - late);
            if u <= 0. {
                return;
            }
            let mut d = pos(outward(circle(i as f32 * 2.4 + rand(k))), 0.);
            // Smoke gathers behind the target and round the rim.
            d -= front * (1.6 * clear * d.dot(front).max(0.));
            let d = d * (0.15 + 0.6 * rand(k + 1)).max(0.35 * clear);
            let climb = r * (0.15 + 0.5 * rand(k + 2) + (0.4 + 0.5 * rand(k + 3)) * u);
            let big = rand(k + 4).powi(2);
            f.lobe(&Lobe {
                at: base + d * (r * (0.8 + 0.25 * u)) + UP * climb,
                out: d + UP * (rand(k + 7) - 0.3),
                r: r * (0.13 + 0.2 * big) * smooth(u * 3.) * (1. + 0.35 * u),
                heat: 1.2 - 3. * u,
                worn: smooth((u - 0.26 - 0.25 * rand(k + 6)) / 0.48),
                key: k,
            });
        };
        for i in 0..n {
            smoke(self, i);
        }

        let mut lobes = Vec::with_capacity(n * 2);
        for i in 0..n * 2 {
            let k = b.key + i * 37;
            let e = (i as f32 + 0.5) / (n * 2) as f32;
            // Few large bodies, many small ones, spread unevenly over the dome.
            let big = if i % 6 == 0 {
                0.7 + 0.3 * rand(k)
            } else {
                0.7 * rand(k).powi(2)
            };
            let size = r * (0.15 + 0.3 * big);
            let turn = i as f32 * 2.4 + 0.9 * rand(k + 1) + rand(b.key) * TAU;
            let flat_d = outward(circle(turn));
            // Some sides burst further than others; the furthest still end at the real edge.
            let bulge = 0.5 + 0.3 * (3. * turn + 1.7).sin() + 0.2 * (5. * turn + 0.4).sin();
            let high = e.powf(1.4) * (0.8 + 0.3 * rand(k + 2));
            let d = pos(flat_d * (1. - high * high).max(0.).sqrt(), high);
            let far = (r - size)
                * (0.5 + 0.28 * bulge + 0.22 * rand(k + 3))
                * if big > 0.6 { 0.7 } else { 1. };
            let late = 0.12 + 0.24 * rand(k + 4) + 0.06 * big;
            let climb = UP * (r * b.t * b.t * (0.2 + 0.7 * high));
            let worn = smooth((b.t - late) / 0.34);
            // Torn remnants stay, so the gap reads as fire coming apart and not as a ring.
            let gap =
                open(base + d * far) * smooth((b.t - 0.08) / 0.32) * (0.5 + 0.5 * rand(k + 8));
            lobes.push((
                d.dot(self.cam.eye) * far,
                Lobe {
                    at: start.lerp(base + d * far, ease) + climb,
                    out: d + UP * 0.2,
                    r: size * smooth(b.t * 11. + 0.35) * (0.75 + 0.35 * ease),
                    heat: 3.55 - 4.4 * b.t - 1.7 * rand(k + 5) - 0.3 * big - 1.3 * worn.max(gap),
                    worn: worn.max(gap),
                    key: k,
                },
            ));
        }
        for i in 0..if b.heavy {
            20 + 7 * power
        } else {
            10 + 4 * power
        } {
            let k = b.key + i * 41;
            let e = rand(k + 1);
            let d = pos(
                outward(circle(i as f32 * 2.4 + rand(k))) * (1. - 0.6 * e * e),
                0.9 * e,
            );
            let far = 0.45 + 0.25 * rand(k + 2);
            let live = smooth(b.t * 9.) * (1. - smooth((b.t - 0.1 - 0.2 * rand(k + 3)) / 0.36));
            let root = start.lerp(base + d * (r * far), ease) + UP * (0.6 * r * b.t * b.t);
            let live = live * (1. - 0.75 * open(root) * smooth((b.t - 0.08) / 0.3));
            let roll = self.across(d) * ((rand(k + 6) - 0.5) * 1.6);
            let lean = (d * 0.7 + UP * 0.5 + roll) * (r * (0.2 + 0.18 * rand(k + 4)));
            self.tatter(
                root,
                lean,
                r * (0.05 + 0.07 * rand(k + 5)) * live,
                3.9 - 4.6 * b.t,
                k,
            );
        }
        // Far to near by final place, so the order never changes mid-blast.
        lobes.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, l) in &lobes {
            self.lobe(l);
        }
        // One light joins the masses while the blast is young.
        let glow = smooth(b.t * 14.) * (1. - smooth((b.t - 0.03) / 0.2));
        self.heart(
            start.lerp(base + UP * (0.3 * r), ease),
            r * 0.45 * ease,
            0.8 * glow,
        );
        // The head carries into the blast, so contact never drops a frame of fire.
        let left = 1. - smooth(b.age / 0.13);
        if left > 0.02 && b.flight > 0.3 {
            let head = b.head() * if b.heavy { 1.12 } else { 1.2 };
            let reach = if b.heavy { 3.4 } else { 2.3 };
            self.shed(start, b.dir, head, b.flight, reach, left, b.power);
            self.head(start, b.dir, head, 3., left.sqrt(), b.power);
        }
        // Stronger blasts throw burning pieces that trail smoke and land inside the hit area.
        for i in 0..power * if b.heavy { 7 } else { 4 } {
            let k = b.key + i * 83 + 17;
            let d = pos(outward(circle(i as f32 * 2.4 + 2. * rand(k))), 0.);
            for j in (0..4).rev() {
                let t = b.t * 1.5 - 0.055 * j as f32;
                if !(0. ..1.).contains(&t) {
                    continue;
                }
                let high = r * (0.5 + 0.5 * rand(k + 1)) * 4. * t * (1. - t);
                let f = j as f32 / 5.;
                self.lobe(&Lobe {
                    at: pos(flat(b.at), 0.1) + d * (r * (0.35 + 0.6 * t)) + UP * high,
                    out: d + UP * (1. - 2. * t),
                    r: r * (0.035 + 0.035 * rand(k + 2)) * (1. - 0.6 * f) * smooth(t * 6.),
                    heat: 3.3 - 2.2 * t - 3. * f,
                    worn: (0.5 * f).max(smooth((t - 0.6) / 0.4)),
                    key: k + j,
                });
            }
        }
        // Some smoke rolls out in front, so the fire goes out inside it.
        for i in n..n + if power > 0 { n / 4 } else { n / 2 } {
            smoke(self, i);
        }
        for j in 0..if b.heavy { 18 } else { 8 } * (power + 1) {
            let k = b.key + j * 31 + 11;
            let d = outward(circle(rand(k) * TAU));
            let speed = r * (0.7 + 2.6 * rand(k + 1));
            let v = pos(d * speed, 2.2 + 4.2 * rand(k + 2)) + b.dir * 0.6;
            let life = if b.heavy { 0.82 } else { 0.47 } * (0.65 + 0.35 * rand(k + 4));
            let s = 0.034 * (0.7 + 0.6 * rand(k + 3)) * smooth(b.age * 9. - 0.3);
            self.spark(b.at, v, b.age, life, s);
        }
    }

    pub(crate) fn blaze_keeper(&mut self, licks: &[Lick], heat: f32, trail: Vec3, power: u8) {
        let s = heat.sqrt();
        let extra = usize::from(power - 1);
        let taller = 1. + 0.16 * extra as f32;
        for l in licks {
            for j in 0..4 + extra {
                let k = l.key + j * 7;
                let beat = 0.65 + 0.35 * (self.time * (6.5 + 3. * rand(k)) + rand(k) * TAU).sin();
                let aside = self.cam.right * ((rand(k + 1) - 0.5) * 0.2);
                let root = l.root + self.cam.eye * 0.14 - UP * 0.06 + aside;
                let tall = l.length * taller * (0.8 + 0.9 * rand(k + 2)) * beat * s;
                let lean = (UP + l.out * 0.25 + trail * 0.25) * tall;
                self.tatter(
                    root,
                    lean,
                    (0.085 + 0.06 * rand(k + 3)) * s,
                    3.6 - 0.8 * rand(k + 4),
                    k,
                );
            }
            let u = (self.time * 1.7 + rand(l.key + 9)).fract();
            let v = l.out * 1.1 + UP * 1.8 + trail * 0.3;
            self.spark(l.root, v, u * 0.5, 0.5, 0.02 * s * smooth(u * 5.));
        }
    }

    pub(crate) fn blaze_pine(&mut self, low: Vec3, peak: Vec3, key: usize, heat: f32, flame: f32) {
        let time = self.time;
        let grow = heat.sqrt() * (0.4 + 0.6 * flame.sqrt());
        for i in 0..14 {
            let k = key + i * 53 + 200;
            let u = (time * 0.4 + i as f32 / 14. + 0.1 * rand(k)).fract();
            let side = self.cam.right * ((rand(k + 1) - 0.5) * (0.4 + 1.1 * u));
            self.lobe(&Lobe {
                at: peak + UP * (0.1 + 1.7 * u) + side,
                out: UP + side * 0.4,
                r: (0.12 + 0.2 * rand(k + 2).powi(2)) * grow * smooth(u * 5.),
                heat: 2.6 - 4.6 * u,
                worn: smooth((u - 0.35) / 0.6),
                key: k,
            });
        }
        for i in 0..26 {
            let k = key + i * 31 + 7;
            let u = (i as f32 + rand(k)) / 26.;
            let wide = (1. - 0.75 * u) * (0.35 + 0.65 * flame);
            let out = self.cam.right * ((rand(k + 1) * 2. - 1.) * wide);
            let root = low.lerp(peak, u) + out + self.cam.eye * (0.8 * rand(k + 2) - 0.1);
            let beat = 0.75 + 0.25 * (time * (6. + 3. * rand(k)) + rand(k + 3) * TAU).sin();
            if i % 4 == 0 {
                let r = (0.13 + 0.14 * rand(k + 5)) * grow * (0.8 + 0.2 * beat);
                self.lobe(&Lobe {
                    at: root,
                    out: UP + out * 0.3,
                    r,
                    heat: 3.3 - 0.6 * rand(k + 6),
                    worn: 0.2,
                    key: k,
                });
            }
            let lean = UP * ((0.45 + 0.75 * rand(k + 4)) * grow * beat) + out * 0.2;
            self.tatter(
                root,
                lean,
                (0.09 + 0.12 * rand(k + 5)) * grow,
                3.7 - 0.9 * rand(k + 6),
                k,
            );
            let u = (time * 0.7 + rand(k)).fract();
            self.spark(root, out + UP * 2.4, u * 0.8, 0.8, 0.018 * grow);
        }
    }

    /// Hot stone. Whole facets take the tint, so the rock keeps its planes.
    pub(crate) fn blaze_stone(&mut self, first: usize, at: Vec3, hot: f32) {
        for f in self.solid[first..].as_chunks_mut::<3>().0 {
            if f[0].ink[2] != 1. {
                continue;
            }
            let mid = f.iter().map(|v| Vec3::from_array(v.position)).sum::<Vec3>() / 3.;
            let near = 1. - smooth(mid.distance(at) / 1.35);
            let c = rgb(0xd9541f) * (0.8 * hot * near);
            for v in f {
                for (a, b) in v.color.iter_mut().zip(c.to_array()) {
                    *a += b;
                }
            }
        }
    }
}
