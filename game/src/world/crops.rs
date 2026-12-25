//! Fields: wheat, leaves, cabbages and dug soil in rows. The plants bend in the wind and before
//! anyone who walks through them (`Frame::grow`).
use crate::{
    draw::*,
    terrain::{Crop, Field, TERRAIN},
    world::ground::{PALETTE, Sprig, noise},
};
use glam::{Vec2, Vec3, vec2};

/// Metres between the rows, and between two plants of a row.
fn pitch(crop: Crop) -> Vec2 {
    match crop {
        Crop::Wheat => vec2(0.29, 0.31),
        Crop::Green => vec2(0.44, 0.52),
        Crop::Cabbage => vec2(0.60, 0.64),
        Crop::Soil => vec2(0.50, 0.62),
    }
}
/// The place of a point of the field given by `Field::local`.
fn place(f: &Field, q: Vec2) -> Vec2 {
    f.at + Vec2::from_angle(-f.turn.to_radians()).rotate(q)
}

impl Frame {
    /// The part of the fields on this square metre.
    pub(crate) fn crops(&mut self, cell: Vec2, out: &mut Vec<Sprig>) {
        let middle = cell + 0.5;
        for f in TERRAIN.fields.iter().filter(|f| f.inside(middle) > -0.8) {
            let step = pitch(f.crop);
            let q = f.local(middle);
            let (from, to) = (
                ((q - 0.75) / step).floor().as_ivec2(),
                ((q + 0.75) / step).ceil().as_ivec2(),
            );
            for row in from.y..=to.y {
                // Rows wander a little, as a plough does.
                let wander = |x: f32| 0.07 * (x * 0.31 + row as f32 * 1.7).sin();
                for i in from.x..=to.x {
                    let x = i as f32 * step.x;
                    let q = vec2(x, row as f32 * step.y + wander(x));
                    let p = place(f, q);
                    if p.floor() != cell {
                        continue;
                    }
                    let key = ((i + 500) * 1013 + row + 500) as usize * 3;
                    let rim = f.inside(p) + 0.5 * (noise(p * 0.8) - 0.5);
                    if rim < 0.12 {
                        continue;
                    }
                    if f.crop != Crop::Wheat {
                        let next = place(
                            f,
                            vec2(x + step.x, row as f32 * step.y + wander(x + step.x)),
                        );
                        out.push(self.sprig(p, 0., 0., |g| g.ridge(p, next, f.crop)));
                    }
                    let thin = noise(p * 0.55 + 90.);
                    if rim < 0.35 || rand(key) < 0.05 + 0.5 * (0.32 - thin).max(0.) {
                        continue;
                    }
                    match f.crop {
                        Crop::Wheat => out.push(self.sprig(p, 0.2, 1., |g| g.wheat(p, key))),
                        Crop::Green => out.push(self.sprig(p, 0.2, 1., |g| g.greens(p, key))),
                        Crop::Cabbage => out.push(self.sprig(p, 0.2, 0.4, |g| g.cabbage(p, key))),
                        Crop::Soil => {
                            if rand(key + 1) < 0.10 {
                                let size = 0.04 + 0.05 * rand(key + 2);
                                let c = rgb(0x4d3b30);
                                let q = p + circle(key as f32) * 0.2;
                                out.push(self.sprig(p, 0.1, 0., |g| {
                                    g.cobble(pos(q, 0.02), size, size * 0.7, key, c)
                                }));
                            } else if (row / 3) % 3 == 0 && rand(key + 3) < 0.6 {
                                let c = rgb(0x5c6d45);
                                out.push(self.sprig(p, 0.1, 1., |g| g.sprouts(p, key, c)));
                            }
                        }
                    }
                }
            }
        }
    }
    fn sprouts(&mut self, at: Vec2, key: usize, c: Vec3) {
        let first = self.solid.len();
        self.blades(at, 0.13, 4, key, c);
        for v in &mut self.solid[first..] {
            v.position[1] += 0.08;
        }
    }
    /// Earth heaped along a row.
    fn ridge(&mut self, a: Vec2, b: Vec2, crop: Crop) {
        let (high, wide) = match crop {
            Crop::Soil => (0.115, 0.25),
            _ => (0.060, 0.21),
        };
        let w = (b - a).normalize_or(Vec2::X).perp() * wide;
        // Neighbours share their ends, so the noise comes from the place.
        let top = |p: Vec2| {
            pos(
                p + w * 0.4 * (noise(p * 5.) - 0.5),
                high * (0.65 + 0.7 * noise(p * 3.1 + 5.)),
            )
        };
        let foot = |p: Vec2, s: f32| pos(p + w * s * (0.88 + 0.3 * noise(p * 4. + s)), 0.002);
        let (m, n) = (top(a), top(b));
        for s in [-1., 1.] {
            let (c, d) = (foot(a, s), foot(b, s));
            for f in [[m, c, n], [n, c, d]] {
                for p in f {
                    let v = self.soil(p, 151., 0.);
                    self.solid.push(v);
                }
            }
        }
    }
    fn wheat(&mut self, at: Vec2, key: usize) {
        let ripe = rgb(0x9c8349).lerp(rgb(0xb59a5c), noise(at * 0.35));
        let tall = 0.70 + 0.22 * noise(at * 0.6 + 12.);
        for j in 0..5 {
            let k = key + j * 7;
            let d = pos(circle(j as f32 * 2.4 + rand(k) * 2.), 0.);
            let root = pos(at, 0.) + d * (0.05 + 0.12 * rand(k + 1));
            let long = tall * (0.84 + 0.28 * rand(k + 2));
            let tip = root + UP * long + d * long * (0.10 + 0.16 * rand(k + 3));
            let ear = root.lerp(tip, 0.70);
            let w = d.cross(UP) * (0.026 + 0.012 * rand(k + 4));
            let c = ripe * (0.74 + 0.42 * rand(k + 5));
            let bend = [0., 0.36 * long, 0.78 * long];
            self.sheet([root, ear - w, tip], [c * 0.26, c * 0.72, c * 0.86], bend);
            self.sheet([root, ear + w, tip], [c * 0.30, c, c * 1.18], bend);
        }
    }
    fn greens(&mut self, at: Vec2, key: usize) {
        let look = &PALETTE;
        let shade = rgb(0x4a6040).lerp(rgb(look.grass[1]), 0.4 * noise(at * 0.5));
        for j in 0..5 {
            let k = key + j * 11;
            let d = pos(circle(j as f32 * TAU5 + rand(k)), 0.);
            let long = 0.24 + 0.15 * rand(k + 1);
            let root = pos(at, 0.04);
            let mid = root + d * long * 0.45 + UP * long * 0.72;
            let tip = root + d * long * 1.0 + UP * long * 0.62;
            self.frond(
                [root, mid, tip],
                0.075,
                shade * (0.72 + 0.45 * rand(k + 2)),
                0.24,
            );
        }
    }
    fn cabbage(&mut self, at: Vec2, key: usize) {
        let blue = rgb(0x5f7a66).lerp(rgb(0x748a62), rand(key + 1));
        let r = 0.19 + 0.06 * rand(key + 2);
        let foot = pos(at, 0.05);
        // Loose outer leaves with a notched rim, then a closed heart.
        for j in 0..6 {
            let k = key + j * 7;
            let a = j as f32 * std::f32::consts::TAU / 6. + key as f32;
            let d = pos(circle(a), 0.);
            let side = d.cross(UP) * r * (0.62 + 0.2 * rand(k));
            let mid = foot + d * r * 0.85 + UP * r * (0.35 + 0.35 * rand(k + 1));
            let tip =
                foot + d * r * (1.35 + 0.25 * rand(k + 2)) + UP * r * (0.20 + 0.4 * rand(k + 3));
            let c = blue * (0.66 + 0.4 * rand(k + 4));
            let bend = [0., 0.05, 0.12];
            self.sheet([foot, mid - side, tip], [c * 0.5, c * 0.92, c], bend);
            self.sheet([foot, mid + side, tip], [c * 0.5, c, c * 1.12], bend);
        }
        let rim = |j: usize| {
            let j = j % 5;
            foot + pos(circle(j as f32 * TAU5 + 0.4), 0.) * r * (0.56 + 0.1 * rand(key + j))
                + UP * r * 0.55
        };
        for j in 0..5 {
            let c = blue.lerp(rgb(0x9aa878), 0.45) * (0.82 + 0.3 * rand(key + j + 30));
            self.sheet(
                [rim(j), foot + UP * r * 1.12, rim(j + 1)],
                [c * 0.85, c * 1.1, c],
                [0.03; 3],
            );
        }
        let w = Vec3::X * r * 0.9;
        let z = Vec3::Z * r * 0.9;
        self.shadow([
            foot - w + UP * 0.1,
            foot + z + UP * 0.1,
            foot + w + UP * 0.1,
        ]);
        self.shadow([
            foot - w + UP * 0.1,
            foot + w + UP * 0.1,
            foot - z + UP * 0.1,
        ]);
    }
}
const TAU5: f32 = std::f32::consts::TAU / 5.;
