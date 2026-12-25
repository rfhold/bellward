//! Fire: rolling masses lit from within, in lantern amber and clay, that cool to thin plum smoke.
//! Every mass is built from soft lobes of different sizes. `fire.rs` reads the snapshot.
use crate::{draw::*, sim::size as grow, spells::beam::smooth, spells::fire::*};
use glam::{Vec2, Vec3, vec3, vec4};
use std::f32::consts::TAU;

const FLOW: f32 = 100.;
const LOBE: f32 = 101.;
pub(crate) const TATTER: f32 = 102.;
const STAIN: f32 = 104.;
const TONGUE: f32 = 108.;
const BLAST: f32 = 109.;
const COLUMN: f32 = 110.;

/// How strongly a burning character's cloth takes the fire colour.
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

    /// A stream is a crowd of separate flames. Each one spreads, rises, tears and burns out alone.
    pub(crate) fn blaze_stream(&mut self, flames: &[Flame]) {
        self.singe_stream(flames);
        for f in flames {
            if f.spent > 0. {
                self.burn_out(f);
            } else {
                self.flame(f);
            }
        }
    }
    fn flame(&mut self, f: &Flame) {
        let k = f.key;
        let far = f.run / 8.85;
        let side = self.across(f.dir);
        let full = f.full();
        if full > 0.05 {
            self.body(f, full * (1. - (0.75 - 0.2 * f.bond()) * f.swing), 0.);
            self.tongues(f, full, 0.);
            // Now and then a larger mass rolls along with the tongues.
            if rand(k + 33) < 0.36 {
                let s = (rand(k + 1) - 0.5) * 1.1;
                let r = f.wide * (0.45 + 0.5 * rand(k + 2)) * smooth((f.run - 0.4) / 1.6);
                self.lobe(&Lobe {
                    at: f.at + side * (s * f.wide) + UP * (0.5 * far * far * rand(k)),
                    out: f.dir + side * (0.5 * s) + UP * (0.6 * far),
                    r: r * full * (1. - 0.35 * f.swing),
                    heat: 3.4 - 1.7 * far - 0.8 * rand(k + 4),
                    worn: 0.12 + 0.2 * rand(k + 5) + 0.4 * smooth((far - 0.3) / 0.7),
                    key: k,
                });
            }
        }
        // The hot root is one thin jet of overlapping strokes.
        if f.run < 2.8 {
            let thin = 1. - smooth((f.run - 1.) / 1.8);
            let r = (0.075 + 0.05 * f.run) * thin * grow(f.power).sqrt();
            self.tatter(f.at, -f.dir * (f.run + 0.1).min(1.1), r, 3.95, k + 9);
        }
        if k / 97 % 2 == 0 {
            let s = (rand(k + 40) - 0.5) * 3.4;
            let p = f.at + side * (s * f.wide) + UP * (1.1 * far * far * rand(k + 41));
            let size = 0.013 + 0.013 * rand(k + 42);
            self.fleck(p, f.dir + side * (0.4 * s), size, 3.1 - far);
        }
    }
    /// The tongues of one portion. They stretch along its flight, lift and end in a point.
    /// `t` is the time since it burned out.
    fn tongues(&mut self, f: &Flame, full: f32, t: f32) {
        let far = f.run / 8.85;
        let side = self.across(f.dir);
        let slow = (1. - (-5.5 * t).exp()) / 5.5;
        let scale = grow(f.power).sqrt();
        let n = 2 + usize::from(f.power > 1);
        // Two and three runes hold together in a sweep: broader tongues, one more to the next portion.
        let bond = f.bond() * f.swing;
        for j in 0..n + 1 + usize::from(bond > 0.1) {
            let q = f.key + 500 + 17 * j;
            // The last one is a thin lick that breaks away to the side, far out only.
            let stray = j == n;
            if stray && (far < 0.3 || rand(q + 9) > 0.8) {
                continue;
            }
            let u = t / (0.16 + 0.34 * rand(q + 6));
            if u >= 1. {
                continue;
            }
            let long = rand(q + 2);
            let mut s = (rand(q) - 0.5) * (1.7 + 1.1 * smooth((far - 0.25) / 0.4));
            let mut w = f.wide * (0.30 + 0.42 * rand(q + 1)) * (1. - 0.3 * s.abs());
            let mut run = (0.9 + 2.5 * long * long) * (0.55 + 0.75 * far) * (0.6 + 0.8 * f.vigor);
            let mut heat = 3.75 - 1.75 * far - 0.9 * rand(q + 4);
            if stray {
                s = (1.15 + 0.75 * rand(q + 7)) * if rand(q + 8) < 0.5 { -1. } else { 1. };
                w = f.wide * (0.13 + 0.15 * rand(q + 1));
                run = 0.55 + 0.9 * long;
                heat -= 0.7;
            }
            let link = j > n;
            if link {
                w = f.wide * (0.42 + 0.3 * rand(q + 1)) * bond;
            }
            w = (0.03 + w * (1. + 0.6 * bond)) * (0.55 + 0.45 * full) * (1. - 0.5 * u);
            run *= scale * (0.4 + 0.6 * full);
            let back = (0.55 * run).min(f.run + 0.1);
            let lift = run * (0.06 + 0.42 * far) * rand(q + 5) + 0.6 * far * far * rand(q + 3);
            let base = f.at + side * (s * f.wide) - f.dir * back
                + f.dir * ((3. + 4. * rand(q + 7)) * slow)
                + UP * (0.25 * lift + (0.6 + 1.1 * rand(q + 3)) * t);
            // Spent fire loses its way forward and curls up.
            let reach = f.dir * ((back + 0.45 * run) * (1. - 0.55 * u))
                + side * (0.13 * s * run)
                + UP * (lift + 0.5 * run * u);
            let bend =
                f.dir * (0.55 * reach.dot(f.dir)) + side * ((rand(q + 10) - 0.5) * 0.3 * run);
            let worn = (0.15 * rand(q + 11) + 0.35 * far * far + 0.75 * u).min(1.);
            let mut arc = [base, base + bend, base + reach];
            // In a swing most tongues start back along the stream and peel off along their flight.
            if !stray && rand(q + 12) < 0.72 {
                let mid = f.at + side * (s * f.wide);
                arc[0] = arc[0].lerp(mid + f.tail * (0.6 + rand(q + 13)), f.swing);
                arc[1] = arc[1].lerp(mid + UP * (0.3 * lift), f.swing);
            }
            if link {
                let mid = f.at + side * (0.5 * s * f.wide);
                let on = 0.35 + 0.3 * rand(q + 14);
                arc[0] = mid + f.tail * (on + 0.75);
                arc[1] = mid + f.tail * on + UP * (0.2 * lift);
            }
            self.tongue_of(&arc, w, heat - 1.5 * u, worn, q);
        }
    }
    /// One long flame along a bent line, broad near its root and pointed at its end.
    fn tongue_of(&mut self, arc: &[Vec3; 3], r: f32, heat: f32, worn: f32, key: usize) {
        if r < 0.012 || worn >= 1. {
            return;
        }
        let [a, b, c] = *arc;
        let long = a.distance(b) + b.distance(c);
        let eye = self.cam.eye;
        let sky = self.cam.right;
        let c4 = vec4(heat, r, long, worn);
        self.strip(6, c4, TONGUE, rand(key) * 40., |u| {
            let p = a.lerp(b, u).lerp(b.lerp(c, u), u);
            let way = (b - a).lerp(c - b, u);
            (p, eye.cross(way).normalize_or(sky) * r)
        });
    }
    /// The streaked body of one portion, blunt ahead and torn behind. Held still, neighbours
    /// overlap into one fire. Swung, they part.
    fn body(&mut self, f: &Flame, live: f32, up: f32) {
        let far = f.run / 8.85;
        let k = f.key;
        let long = (1.25 + 0.75 * rand(k + 60)) * (0.7 + 0.6 * far) * grow(f.power).sqrt();
        let back = (long * 0.68).min(f.run + 0.05);
        let ahead = long * 0.32;
        let side = self.across(f.dir) * (0.42 * f.wide * (rand(k + 61) - 0.5));
        let rise = UP * (0.35 * far * far * rand(k + 62) + up);
        let wide = (0.05 + f.wide * (0.95 + 0.3 * rand(k + 63))) * (0.6 + 0.4 * live);
        self.flow(9, 5., |u| {
            let d = -back + (back + ahead) * u;
            let shape = smooth(u / 0.62) * smooth((1. - u) / 0.3).sqrt();
            Rib {
                at: f.at + f.dir * d + side + rise * (0.4 + 0.6 * u),
                r: wide * (0.25 + 0.75 * shape),
                heat: (1.3 - 0.8 * far) * live + 0.12 * rand(k + 64) - 0.35 * (1. - shape),
                solid: (0.25 + 0.75 * shape)
                    * smooth(u * 5.)
                    * smooth((1. - u) * 6.)
                    * (1. - 0.45 * smooth((far - 0.45) / 0.55))
                    * live,
                along: d * 1.3 + rand(k + 65) * 40.,
            }
        });
    }
    /// The last of a portion in open air: it slows, lifts, tears to embers and a little smoke.
    fn burn_out(&mut self, f: &Flame) {
        let k = f.key;
        let side = self.across(f.dir);
        let t = f.spent;
        let slow = (1. - (-5.5 * t).exp()) / 5.5;
        let full = f.full();
        if full > 0.05 {
            self.body(
                f,
                full * (1. - (0.75 - 0.2 * f.bond()) * f.swing) * (1. - smooth(t / 0.16)),
                1.2 * t,
            );
            self.tongues(f, full, t);
            let u = t / (0.38 + 0.3 * rand(k + 6));
            if u < 1. && rand(k + 33) < 0.36 {
                let s = (rand(k + 1) - 0.5) * 1.1;
                self.lobe(&Lobe {
                    at: f.at
                        + side * (s * f.wide * (1. + 0.5 * u))
                        + UP * (0.5 * rand(k) + (0.7 + 1.1 * rand(k + 7)) * t)
                        + f.dir * ((3. + 3. * rand(k + 8)) * slow),
                    out: f.dir + side * (0.5 * s) + UP * (0.7 + u),
                    r: f.wide * (0.45 + 0.5 * rand(k + 2)) * (1. - 0.35 * f.swing) * (1. + 0.3 * u),
                    heat: 1.7 - 0.6 * rand(k + 4) - 2.6 * u,
                    worn: 0.4 + 0.15 * rand(k + 5) + 0.45 * smooth(u),
                    key: k,
                });
            }
        }
        for j in 0..2 + usize::from(f.power > 2) {
            let q = k + 900 + 13 * j;
            let v = f.dir * (1. + 2.5 * rand(q))
                + side * ((rand(q + 1) - 0.5) * 3.)
                + UP * (1.2 + 2.4 * rand(q + 2));
            let from = f.at + side * ((rand(q + 3) - 0.5) * 2. * f.wide);
            let size = 0.013 + 0.013 * rand(q + 5);
            self.spark(from, v, t, 0.35 + 0.35 * rand(q + 4), size);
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
            // Alternate sides leave the middle of a character clear.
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

    /// A charge draws fire in from the ground and the air around it to a small core at the hands.
    /// `away` points from the caster to the hands, so nothing burns across face or arms.
    pub(crate) fn blaze_charge(&mut self, p: Vec3, r: f32, q: f32, power: u8, away: Vec2) {
        let time = self.time;
        let on = smooth(q * 6.);
        let level = f32::from(power - 1);
        let core = r * 0.36 * on;
        let p = p + pos(away, 0.) * (0.1 + 0.9 * core) - UP * 0.14;
        let wide = (0.75 + 1.05 * q.sqrt()) * (1. + 0.22 * level);
        self.stain(pos(flat(p), 0.), wide * 0.95, 0.9 * q, 0.4 * on);
        // Strands of fire run over the ground and climb into the hands. Each wells up and dies away.
        for j in 0..6 + 3 * usize::from(power) {
            let beat = time * (0.55 + 0.4 * rand(j * 37 + 3)) + rand(j * 37 + 4);
            let k = (beat as usize % 256) * 59 + j * 37 + 900;
            let u = beat.fract();
            let live = smooth(u * 3.5) * smooth((1. - u) * 2.5) * on;
            let turn = ((j as f32 + rand(k)) / (6. + 3. * f32::from(power)) - 0.5) * 3.7;
            let d = circle(turn).rotate(away);
            let far = wide * (0.65 + 0.6 * rand(k + 1));
            let hand = if rand(k + 2) < 0.5 { 1. } else { -1. };
            let bend = pos(d.perp(), 0.) * (hand * far * (0.25 + 0.4 * rand(k + 3)));
            let from = pos(flat(p) + d * far, 0.1);
            let mid = pos(flat(p) + d * (0.4 * far), 0.22) + bend;
            let thick = (0.07 + 0.09 * rand(k + 4)) * (0.6 + 0.75 * q) * (1. + 0.16 * level);
            // The far end lets go of the ground before the strand is swallowed.
            let gone = 0.75 * smooth((u - 0.45) / 0.55);
            self.flow(12, 3.4 + 1.5 * q, |v| {
                let w = gone + (1. - gone) * v;
                let sway =
                    pos(d.perp(), 0.) * (0.07 * (time * 6. + w * 7. + rand(k + 5) * TAU).sin());
                let at = from.lerp(mid, w).lerp(mid.lerp(p, w), w) + sway * (w * (1. - w) * 4.);
                Rib {
                    at,
                    r: thick * (1.5 - 0.95 * w) * smooth(v * 3. + 0.12) * (0.4 + 0.6 * live),
                    heat: 0.35 + 0.95 * w - 0.3 * rand(k + 6),
                    solid: live * smooth(v * 2.2) * (0.6 + 0.36 * w),
                    along: far * 1.6 * w + rand(k + 7) * 40.,
                }
            });
        }
        // A few loose tongues are dragged along and thins out as the core swallows it.
        for j in 0..3 + 2 * usize::from(power) {
            let beat = time * (0.6 + 0.45 * rand(j * 19 + 3)) * (1. + 0.4 * q) + rand(j * 19 + 4);
            let k = (beat as usize % 256) * 67 + j * 19 + 5;
            let u = beat.fract();
            let turn = (rand(k) - 0.5) * 4.1;
            let d = circle(turn).rotate(away);
            let far = wide * (0.7 + 0.5 * rand(k + 1));
            let low = if rand(k + 2) < 0.65 {
                0.04
            } else {
                0.3 + 0.9 * rand(k + 3)
            };
            let from = pos(flat(p) + d * far, low);
            let swirl = pos(d.perp(), 0.) * (far * (0.35 + 0.4 * rand(k + 4)));
            let mid = from.lerp(p, 0.45) + swirl - UP * (0.3 * (p.y - low));
            let path = |v: f32| from.lerp(mid, v).lerp(mid.lerp(p, v), v);
            let head = u.powf(1.3);
            let tail = (head - 0.3 - 0.45 * rand(k + 5)).max(0.);
            let live = smooth(u * 4.) * smooth((1. - u) * 5.) * on;
            self.tongue_of(
                &[path(head), path((tail + head) * 0.5), path(tail)],
                (0.05 + 0.09 * rand(k + 6).powi(2)) * (0.65 + 0.7 * q) * (1. + 0.18 * level) * live,
                2.3 + 1.5 * head - 0.7 * rand(k + 7),
                0.15 + 0.2 * (1. - live),
                k,
            );
        }
        // Short tongues lick up from the core, leaning away from the face.
        for j in 0..5 + usize::from(power) {
            let beat = time * (2.1 + 1.4 * rand(j * 23 + 7)) + rand(j * 23 + 8);
            let k = (beat as usize % 256) * 71 + j * 23 + 11;
            let u = beat.fract();
            let s = rand(k) * 2. - 1.;
            let side = pos(away.perp(), 0.) * s;
            let long = core * (1.1 + 1.5 * rand(k + 1).powi(2));
            let root = p + side * (0.6 * core) - UP * (core * (0.5 - 0.7 * u));
            let lean = UP * long + pos(away, 0.) * (0.7 * long) + side * (0.3 * long);
            let bow = side * ((rand(k + 2) - 0.5) * long);
            self.tongue_of(
                &[root, root + lean * 0.5 + bow, root + lean],
                core * (0.24 + 0.26 * rand(k + 3)) * smooth(u * 5.) * smooth((1. - u) * 2.2),
                3.5 - 1.6 * u,
                0.3 * u,
                k,
            );
        }
        self.lobe(&Lobe {
            at: p,
            out: UP,
            r: core * 0.85,
            heat: 2.7 + 0.8 * q,
            worn: 0.08,
            key: 5,
        });
        self.heart(p, core * 0.8, on * (0.35 + 0.4 * q));
        self.gather(p, wide * 0.4, 0.022 * on);
    }
    /// A Bolt before it flies. At `q` 1 its core has the size and heat `comet` starts with.
    pub(crate) fn blaze_hand(
        &mut self,
        p: Vec3,
        r: f32,
        q: f32,
        power: u8,
        away: Vec2,
        key: usize,
    ) {
        let time = self.time;
        let level = f32::from(power - 1);
        let on = smooth(q * 7.);
        let bulk = r * (1.15 + 0.1 * level);
        let core = bulk * 0.76 * on * (0.22 + 0.50 * q + 0.28 * smooth((q - 0.6) / 0.4));
        // Each level shows its size early in the cast, and all end at the size of the shot.
        let small = f32::from(power == 1);
        let early = [0.6, 0.85, 0.8][usize::from(power.clamp(1, 3)) - 1];
        let fade = 1. - smooth((q - 0.35) / 0.65);
        // The tongues of the higher levels stay short, away from the face.
        let lick = core * (1. + 0.6 * small * fade);
        let core = core * (1. + early * fade);
        let wide = (0.42 + 0.36 * q) * (1. + 0.42 * level + 0.15 * small);
        // Strands are drawn in from around the hand and swallowed.
        for j in 0..3 + 3 * usize::from(power) {
            let beat = time * (1.0 + 0.6 * rand(key + j * 19)) + rand(key + j * 19 + 1);
            let k = key + (beat as usize % 256) * 67 + j * 19 + 5;
            let u = beat.fract();
            // Never across the face: from the front, the sides and below.
            let turn = (rand(k) - 0.5) * 4.;
            let d = circle(turn).rotate(away);
            let far = wide * (0.65 + 0.55 * rand(k + 1));
            let drop = UP * (-0.55 + 0.75 * rand(k + 2)) * far;
            let from = p + pos(d, 0.) * far + drop;
            let swirl = pos(d.perp(), 0.) * (far * (0.45 + 0.4 * rand(k + 3))) + UP * (0.15 * far);
            let mid = from.lerp(p, 0.45) + swirl;
            let path = |v: f32| from.lerp(mid, v).lerp(mid.lerp(p, v), v);
            let head = u.powf(1.25);
            let tail = (head - 0.35 - 0.4 * rand(k + 4)).max(0.);
            let live = smooth(u * 4.) * smooth((1. - u) * 5.) * on;
            self.tongue_of(
                &[path(head), path((tail + head) * 0.5), path(tail)],
                (0.034 + 0.05 * rand(k + 5))
                    * (0.65 + 0.6 * q)
                    * (1. + 0.4 * level + 0.3 * small)
                    * live,
                2.4 + 1.4 * head - 0.6 * rand(k + 6),
                0.12 + 0.25 * (1. - live),
                k,
            );
        }
        // Short tongues lick up and back from the core. They draw in just before it leaves.
        let calm = 1. - 0.7 * smooth((q - 0.86) / 0.14);
        for j in 0..4 + usize::from(power) {
            let beat = time * (2.3 + 1.5 * rand(j * 23 + 7)) + rand(j * 23 + 8);
            let k = key + (beat as usize % 256) * 71 + j * 23 + 11;
            let u = beat.fract();
            let s = rand(k) * 2. - 1.;
            let side = pos(away.perp(), 0.) * s;
            let long = lick * (1.4 + 1.9 * rand(k + 1).powi(2)) * calm;
            let root = p + side * (0.65 * core) - UP * (core * (0.4 - 0.6 * u));
            let lean = UP * long - pos(away, 0.) * (0.45 * long) + side * (0.35 * long);
            let bow = side * ((rand(k + 2) - 0.5) * long);
            self.tongue_of(
                &[root, root + lean * 0.5 + bow, root + lean],
                core * (0.26 + 0.28 * rand(k + 3)) * smooth(u * 5.) * smooth((1. - u) * 2.2),
                3.7 - 1.6 * u,
                0.3 * u,
                k,
            );
        }
        for j in 0..2 {
            let s = j as f32 - 0.5;
            let sway = (time * 21. + 2. * j as f32).sin() * 0.12;
            let side = pos(away.perp(), 0.) * ((0.35 * s + sway) * core);
            self.lobe(&Lobe {
                at: p + side,
                out: UP.lerp(pos(away, 0.), q),
                r: core * (1. - 0.18 * j as f32),
                heat: 2.9 + 0.85 * q,
                worn: 0.05,
                key: 5 + j,
            });
        }
        self.heart(
            p,
            core * 0.99,
            on * (0.35 + 0.55 * q + 0.3 * small * (1. - q)),
        );
        for j in 0..2 + 3 * usize::from(power) {
            let k = key + j * 31 + 400;
            let u = (time * (1.5 + rand(k)) + rand(k + 1)).fract();
            let a = rand(k + 2) * TAU + 3. * u;
            let d = self.cam.right * a.cos() + self.cam.up * a.sin();
            let size = 0.019 * on * smooth(u * 3.) * smooth((1. - u) * 4.);
            self.fleck(
                p + d * (wide * (1. - 0.85 * u)),
                d,
                size * (1. + 0.25 * level),
                2.2 + u,
            );
        }
    }
    /// A Bolt that never left: it falls apart into sparks and a little smoke.
    pub(crate) fn blaze_drop(&mut self, p: Vec3, r: f32, q: f32, age: f32, key: usize) {
        let core = r * (0.25 + 0.5 * q);
        for j in 0..7 {
            let k = key + j * 37;
            let u = age / (0.13 + 0.12 * rand(k));
            if u >= 1. {
                continue;
            }
            let a = rand(k + 1) * TAU;
            let d = self.cam.right * a.cos() + self.cam.up * a.sin();
            let at = p + d * (core * (0.35 + 1.5 * u)) - UP * (0.9 * age * age);
            self.lobe(&Lobe {
                at,
                out: d,
                r: core * (0.55 + 0.35 * rand(k + 2)) * (1. - 0.45 * u),
                heat: 3.3 - 2.6 * u,
                worn: 0.15 + 0.8 * u,
                key: k,
            });
        }
        for j in 0..8 + (14. * q) as usize {
            let k = key + j * 29 + 600;
            let a = rand(k) * TAU;
            let v = pos(circle(a), 0.) * (0.5 + 1.7 * rand(k + 1)) + UP * (0.2 + 1.6 * rand(k + 2));
            self.spark(
                p,
                v,
                age,
                0.3 + 0.35 * rand(k + 3),
                0.017 + 0.012 * rand(k + 4),
            );
        }
        for j in 0..3 {
            let k = key + j * 41 + 900;
            let u = (age - 0.05) / 0.5;
            if (0. ..1.).contains(&u) {
                self.lobe(&Lobe {
                    at: p + UP * (0.55 * u) + self.cam.right * (0.3 * (rand(k) - 0.5) * (1. + u)),
                    out: UP,
                    r: core * (0.9 + 1.1 * u),
                    heat: 0.1,
                    worn: 0.2 + 0.8 * u,
                    key: k,
                });
            }
        }
    }
    pub(crate) fn blaze_ball(&mut self, b: &Ball) {
        self.singe_shot(b);
        self.launch(b);
        let reach = if b.heavy { 3.4 } else { 2.6 } * (0.55 + 0.45 * f32::from(b.power));
        self.comet(b.at, b.dir, b.radius, b.flight, reach, 1., b.power);
        let n = self.across(b.dir);
        for j in 0..if b.heavy { 9 } else { 5 } * usize::from(b.power) {
            let k = j * 29 + 5;
            let u = (self.time * 2.4 + rand(k)).fract();
            let v = -b.dir * 3. + n * ((rand(k + 1) - 0.5) * 5.) + UP * (1.5 * rand(k + 2));
            let size = 0.028 * smooth(b.flight);
            self.spark(b.at - b.dir * b.radius, v, u * 0.42, 0.45, size);
        }
    }

    /// A flying shot: a small hot core, tongues torn back from it, and pieces left on its path.
    fn comet(
        &mut self,
        at: Vec3,
        dir: Vec3,
        r: f32,
        flight: f32,
        reach: f32,
        keep: f32,
        power: u8,
    ) {
        let side = self.across(dir);
        let time = self.time;
        // Each level adds a thicker, longer tail, a larger core and more loose pieces.
        let level = f32::from(power - 1);
        let large = smooth((r - 0.42) / 0.3);
        let bulk = r * (1. - 0.18 * large) * (1.15 + 0.1 * level);
        // Slots are fixed to the path, so a piece stays where it came loose, lifts and burns out.
        let gap = (0.42 * r + 0.07) / (1. + 0.5 * level);
        let first = (flight / gap) as i64;
        for i in (first - (reach / gap) as i64 - 1).max(0)..=first {
            let k = i as usize % 512 * 29 + 7;
            let back = flight - i as f32 * gap;
            let u = back / ((reach + gap) * (0.45 + 0.55 * rand(k + 4)));
            if u >= 1. || rand(k + 5) < 0.25 {
                continue;
            }
            let s = rand(k) * 2. - 1.;
            let big = rand(k + 1).powi(2);
            let long = r * (1.2 + 2.6 * rand(k + 2)) * (1. - 0.4 * u);
            let root = at - dir * (back - 0.3 * long)
                + side * (s * bulk * (0.55 + 0.6 * u))
                + UP * (0.45 * u * u * (0.4 + rand(k + 3)));
            let lean = -dir * long + side * (s * 0.35 * long) + UP * (0.55 * u * long);
            let bend = -dir * (0.5 * long) + side * ((rand(k + 6) - 0.5) * 0.5 * long);
            self.tongue_of(
                &[root, root + bend, root + lean],
                bulk * (0.26 + 0.5 * big) * smooth(back / r) * keep,
                3.5 - 2.7 * u - 0.5 * rand(k + 7),
                (0.12 + 0.85 * u * u).max(1. - keep),
                k,
            );
        }
        // Tongues lick back from the core. Each lives briefly and none is like the next.
        let room = smooth(flight / (3. * r));
        for j in 0..8 + 3 * usize::from(power) {
            let beat = time * (2.6 + 1.7 * rand(j * 23 + 7)) + rand(j * 23 + 8);
            let k = (beat as usize % 256) * 71 + j * 23 + 11;
            let u = beat.fract();
            let s = rand(k) * 2. - 1.;
            let long = r
                * (2.2 + 0.5 * level + (3.9 + 0.9 * level) * rand(k + 1).powi(2))
                * (0.35 + 0.65 * room)
                * (0.3 + 0.7 * keep);
            let root = at
                + dir * (r * (0.55 - 0.5 * s.abs() - 0.9 * u))
                + side * (s * bulk * (0.55 + 0.25 * u));
            // Nothing trails back past the place it was thrown from.
            let long = long.min(0.4 * r + 0.95 * flight);
            let bow = side * ((rand(k + 2) - 0.5) * 0.45 * long);
            let lean = -dir * long + side * (s * 0.22 * long) + UP * (0.22 * long * u);
            self.tongue_of(
                &[root, root + lean * 0.5 + bow, root + lean],
                bulk * (0.26 + 0.34 * rand(k + 3)) * smooth(u * 5.) * smooth((1. - u) * 2.2) * keep,
                3.9 - 0.7 * large - 1.5 * u - 0.7 * s.abs(),
                0.25 * u,
                k,
            );
        }
        for j in 0..2 {
            let s = j as f32 - 0.5;
            let sway = (time * 21. + 2. * j as f32).sin() * 0.12;
            self.lobe(&Lobe {
                at: at - dir * (0.22 * r * j as f32) + side * ((0.35 * s + sway) * r),
                out: dir,
                r: bulk * (0.76 - 0.14 * j as f32) * keep,
                heat: 3.75 - 1.05 * large,
                worn: 0.05,
                key: 5 + j,
            });
        }
        self.heart(
            at,
            bulk * (0.75 - 0.35 * large),
            (0.9 - 0.35 * large) * keep,
        );
    }

    /// A blast: a few masses in one body, long tongues, then smoke and embers.
    /// Inferno is larger and slower, rises into a leaning column and comes apart from below.
    pub(crate) fn blaze_burst(&mut self, b: &Burst) {
        let (r, t) = (b.reach, b.t);
        let power = usize::from(b.power - 1);
        let ease = 1. - (-b.t * if b.heavy { 5. } else { 7. }).exp();
        let warded = b.normal.is_some();
        let base = if warded {
            b.at
        } else {
            pos(flat(b.at), 0.2 * r)
        };
        let start = pos(flat(b.at), if warded { b.at.y } else { 1.1 });
        // Fire never crosses a ward that stopped the shot.
        let outward = |mut d: Vec2| {
            if let Some(n) = b.normal {
                d -= n * (n.dot(d).min(0.) * 2.);
            }
            d
        };
        self.singe_blast(b);
        if !warded {
            let mark = smooth(t * 7.) * (1. - smooth((t - 0.5) / 0.48));
            self.stain(b.at, r, 1. - smooth(t * 1.9), 0.62 * mark);
        }
        if b.heavy && !warded {
            // Patches of ground glow and cool each at its own pace.
            for i in 0..9 + 2 * power {
                let k = b.key + i * 47 + 23;
                let d = circle(i as f32 * 2.4 + rand(k)) * (r * (0.12 + 0.62 * rand(k + 1)));
                let cool = 1. - smooth(t * (0.8 + 1.5 * rand(k + 2)));
                let a = smooth(t * 6. - 0.4) * (1. - smooth((t - 0.55 - 0.25 * rand(k + 4)) / 0.2));
                let size = r * (0.12 + 0.24 * rand(k + 3).powi(2));
                self.stain(pos(flat(b.at) + d, 0.), size, cool, 0.7 * a);
            }
        }
        let climb = if b.heavy { 1.5 } else { 0.75 };
        // Thin smoke climbs out of the places where the fire tore first.
        for i in 0..if b.heavy {
            11 + 3 * power
        } else {
            6 + 2 * power
        } {
            let k = b.key + i * 61 + 9;
            let late = 0.2 + 0.22 * rand(k + 5);
            let u = (t - late) / (1. - late);
            if u <= 0. {
                continue;
            }
            let d = pos(outward(circle(i as f32 * 2.4 + rand(k))), 0.) * (0.25 + 0.5 * rand(k + 1));
            self.lobe(&Lobe {
                at: base + d * r + UP * (r * (0.25 + 0.3 * rand(k + 2) + climb * u)),
                out: UP + d * 0.5,
                r: r * (0.2 + 0.24 * rand(k + 4)) * smooth(u * 4.) * (1. + 0.5 * u),
                heat: 0.45 - 1.2 * u,
                worn: 0.08 + 0.88 * smooth((u - 0.25) / 0.75),
                key: k,
            });
        }
        // Tongues reach out of the body, bend upward and break off. Lengths differ widely.
        let n = if b.heavy { 14 } else { 9 } + 4 * power;
        // Heavy tongues are long and thin for their size, so none ends as a chip.
        let (short, slim) = if b.heavy { (0.46, 0.72) } else { (0.32, 1.) };
        for i in 0..n {
            let k = b.key + i * 41;
            let late = 0.02 + 0.2 * rand(k + 1);
            let u = (t - late) / (0.34 + 0.3 * rand(k + 2));
            if !(0. ..1.).contains(&u) {
                continue;
            }
            let high = 0.9 * rand(k + 3).powi(2);
            let turn = (i as f32 + 0.8 * rand(k)) * TAU / n as f32;
            let d = pos(outward(circle(turn)) * (1. - 0.5 * high), high);
            let long = r * (short + 0.55 * rand(k + 4).powi(2)) * smooth(u * 4.) * (1. - 0.35 * u);
            // The tip ends at the real edge of the blast.
            let tip = r * (0.72 + 0.28 * rand(k + 5)) * (0.55 + 0.45 * smooth(u * 2.5));
            let rise = UP * (r * (0.05 + 0.4 * u * u));
            let end = base + d * tip + rise + UP * (0.45 * long * u);
            let root = base + d * (tip - long).max(0.1 * r) + rise;
            let mid = root.lerp(end, 0.5) + self.across(d) * ((rand(k + 6) - 0.5) * 0.4 * long);
            self.tongue_of(
                &[
                    start.lerp(root, ease),
                    start.lerp(mid, ease),
                    start.lerp(end, ease),
                ],
                r * slim * (0.07 + 0.11 * rand(k + 7)) * (1. - 0.4 * u),
                3.3 - 2.5 * u - 0.6 * rand(k + 8),
                0.1 + 0.8 * u * u,
                k,
            );
        }
        // One card holds the whole body, so its masses merge instead of covering each other.
        let (right, eye) = (self.cam.right, self.cam.eye);
        let bearing = |d: Vec3| (-d.dot(eye)).atan2(d.dot(right));
        let ward = b.normal.map_or(9., |n| bearing(pos(n, 0.)));
        let c = vec4(t, r, ward, bearing(b.dir));
        let at = base + self.cam.eye * (0.6 * r);
        let (x, seed) = (self.cam.right * (r * 1.6), rand(b.key) * 40.);
        if b.heavy {
            let up = self.cam.up * r;
            self.card(at + up * 0.55, x, up * 2.1, c, COLUMN, seed);
        } else {
            self.card(at, x, self.cam.up * (r * 1.6), c, BLAST, seed);
        }
        let glow = 1. - smooth((t - 0.04) / 0.08);
        self.heart(
            start.lerp(base + UP * (0.25 * r), ease),
            r * if b.heavy { 0.2 } else { 0.3 },
            0.6 * glow,
        );
        // The head carries into the blast, so contact never drops a frame of fire.
        let left = 1. - smooth(b.age / 0.07);
        if left > 0.02 && b.flight > 0.3 {
            let reach = 2.6 * (0.55 + 0.45 * f32::from(b.power));
            self.comet(start, b.dir, b.head(), b.flight, reach, left, b.power);
        }
        // Burning pieces thrown clear. They tumble, trail and go out where they land.
        for i in 0..if b.heavy { 6 } else { 2 } + 3 * power {
            let k = b.key + i * 83 + 17;
            let u = t * (1.1 + 0.7 * rand(k + 5)) - 0.05;
            if !(0. ..1.).contains(&u) {
                continue;
            }
            let d = pos(outward(circle(i as f32 * 2.4 + 2. * rand(k))), 0.);
            let tall = r * (0.35 + 0.65 * rand(k + 1));
            let path = |u: f32| {
                pos(flat(b.at), 0.1) + d * (r * (0.3 + 0.66 * u)) + UP * (tall * 4. * u * (1. - u))
            };
            let tail = 0.1 + 0.16 * rand(k + 3);
            self.tongue_of(
                &[
                    path(u),
                    path((u - 0.5 * tail).max(0.)),
                    path((u - tail).max(-0.1)),
                ],
                r * slim * slim * (0.025 + 0.035 * rand(k + 2)) * smooth(u * 8.),
                3.6 - 2.4 * u,
                0.1 + 0.85 * smooth((u - 0.5) / 0.5),
                k,
            );
        }
        for j in 0..if b.heavy { 18 } else { 8 } * (power + 1) {
            let k = b.key + j * 31 + 11;
            let d = outward(circle(rand(k) * TAU));
            let v = pos(d * (r * (0.7 + 2.6 * rand(k + 1))), 2.2 + 4.2 * rand(k + 2)) + b.dir * 0.6;
            let s = 0.034 * (0.7 + 0.6 * rand(k + 3)) * smooth(b.age * 9. - 0.3);
            self.spark(
                b.at,
                v,
                b.age,
                if b.heavy { 0.82 } else { 0.47 } * (0.65 + 0.35 * rand(k + 4)),
                s,
            );
        }
    }

    pub(crate) fn blaze_character(&mut self, licks: &[Lick], heat: f32, trail: Vec3, power: u8) {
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
