//! The see-through pond of the training grounds: bed, banks, plants, then the surface.
use crate::world::kept::Patch;
use crate::{
    draw::*,
    sim::{
        Snapshot,
        land::{contour, depth},
    },
    world::ground::{PALETTE, Sprig},
};
use glam::{Vec2, Vec3, vec2};
use std::f32::consts::TAU;

const SIDES: usize = 56;
// Everything round the pond stands in a few named groups: angle, then size or count.
const OUTCROPS: [(f32, f32); 6] = [
    (0.30, 1.05),
    (1.22, 0.72),
    (2.42, 1.0),
    (3.42, 0.85),
    (4.45, 1.1),
    (5.62, 0.9),
];
const STANDS: [(f32, usize); 4] = [(0.62, 4), (2.08, 2), (3.80, 4), (5.20, 3)];
const WEEDS: [(f32, f32); 5] = [(0.9, 0.62), (2.6, 0.6), (3.6, 0.7), (4.7, 0.5), (5.9, 0.66)];
fn bed(at: Vec2) -> Vec3 {
    pos(at, -depth(at))
}

impl Frame {
    pub(crate) fn pond(&mut self, state: &Snapshot) {
        let pond = self.world.pond.take();
        let mut pond = pond.unwrap_or_else(|| {
            let (still, plants) = self.dig();
            Patch::new(still, plants)
        });
        self.patch(state, &mut pond);
        self.world.pond = Some(pond);
        self.water_surface();
        // In the world everyone in any water makes rings. See `features`.
        if !self.world.wide {
            self.ripples(state);
        }
    }
    /// The parts that never change, and the plants that bend.
    fn dig(&mut self) -> (Vec<Vertex>, Vec<Sprig>) {
        let first = self.solid.len();
        self.pond_bed();
        self.pond_bank();
        self.pond_stones();
        self.lilies();
        self.settle(first);
        let still = self.solid.split_off(first);
        let mut plants = vec![];
        for (n, (t, count)) in STANDS.into_iter().enumerate() {
            for j in 0..count {
                let key = n * 11 + j;
                let t = t + 0.085 * (j as f32 - 0.5 * count as f32);
                let at = contour(t, 0.90 + 0.07 * rand(key));
                plants.push(self.sprig(at, 0.3, 1., |f| f.reeds(at, key)));
            }
        }
        for (n, (t, r)) in WEEDS.into_iter().enumerate() {
            for j in 0..2 {
                let at = contour(t + 0.10 * j as f32, r + 0.06 * j as f32);
                plants.push(self.sprig(at, 0., 0., |f| f.pond_weed(at, (n * 2 + j) * 29)));
            }
        }
        (still, plants)
    }

    fn pond_bed(&mut self) {
        let rows = [0., 0.22, 0.412, 0.56, 0.7, 0.82, 0.91, 1.03];
        for j in 0..SIDES {
            let at = |k: usize, r: usize| {
                let v = contour((k % SIDES) as f32 * TAU / SIDES as f32, rows[r]);
                Vertex::new(bed(v) - UP * 0.004, Vec3::ONE.extend(1.), 140., 0., 0., 0.)
            };
            for r in 1..rows.len() {
                let [a, b, c, d] = [at(j, r - 1), at(j, r), at(j + 1, r), at(j + 1, r - 1)];
                self.solid.extend([a, b, c]);
                if r > 1 {
                    self.solid.extend([a, c, d]);
                }
            }
        }
    }

    /// A cut turf edge: a low lip on the grass and a short earth face down to the bed.
    fn pond_bank(&mut self) {
        let sides = SIDES * 2;
        let ring = |k: usize| {
            let k = k % sides;
            let t = k as f32 * TAU / sides as f32;
            let r = |n: usize| rand(k * 31 + n);
            let toe = contour(t, 0.945 + 0.02 * r(1));
            [
                (contour(t, 1.035 + 0.035 * r(2)), -0.006, 0.),
                (contour(t, 1.006 + 0.014 * r(3)), 0.010 + 0.024 * r(4), 0.12),
                (contour(t, 0.984 + 0.010 * r(5)), -0.022 - 0.02 * r(6), 0.9),
                (toe, -depth(toe) - 0.03, 1.),
            ]
        };
        for k in 0..sides {
            let (a, b) = (ring(k), ring(k + 1));
            for r in 0..3 {
                for face in [[a[r], a[r + 1], b[r]], [b[r], a[r + 1], b[r + 1]]] {
                    self.solid.extend(face.map(|(at, y, dirt)| {
                        Vertex::new(pos(at, y), Vec3::ONE.extend(1.), 145., dirt, 0., 0.)
                    }));
                }
            }
        }
    }

    fn pond_stones(&mut self) {
        let look = &PALETTE;
        let tint = |k: usize| rgb(look.stone).lerp(rgb(0x5d6672), 0.8 * rand(k));
        // One anchor stone per outcrop, half in the water, with a few smaller ones settled round it.
        for (n, (t, scale)) in OUTCROPS.into_iter().enumerate() {
            let key = n * 131 + 60;
            for (k, (along, out, size, rise)) in [
                (0., 0.955, 0.50, 0.46),
                (0.135, 0.975, 0.30, 0.52),
                (-0.120, 0.930, 0.25, 0.42),
                (0.055, 0.865, 0.19, 0.50),
                (-0.215, 1.015, 0.13, 0.55),
            ]
            .into_iter()
            .enumerate()
            {
                if k > 2 && rand(key + k) < 0.4 {
                    continue;
                }
                let along = along * if n % 2 == 0 { 1. } else { -1. };
                let at = contour(t + along, out + 0.02 * rand(key + k * 3));
                let size = size * scale * (0.85 + 0.3 * rand(key + k * 5));
                self.cobble(
                    bed(at),
                    size,
                    size * rise + depth(at) * 0.8,
                    key + k * 17,
                    tint(key + k),
                );
            }
        }
        // Three families of stones on the bed give the eye a scale.
        for (n, (t, r)) in [(0.2, 0.55), (1.9, 0.62), (4.1, 0.60), (5.3, 0.36)]
            .into_iter()
            .enumerate()
        {
            for k in 0..4 {
                let key = n * 71 + k * 17 + 4000;
                let at =
                    contour(t, r) + circle(k as f32 * 2.1 + n as f32) * [0., 0.42, 0.50, 0.62][k];
                let size = [0.36, 0.20, 0.14, 0.09][k] * (0.85 + 0.3 * rand(key));
                self.cobble(bed(at), size, size * 0.6, key, tint(key) * 1.12);
            }
        }
        // A sunken log, the clearest sign of depth.
        let (a, b) = (contour(2.35, 0.86), contour(2.02, 0.40));
        self.log(
            bed(a) + UP * 0.10,
            bed(b) + UP * 0.14,
            0.13,
            0.085,
            rgb(0x6d5843),
        );
        let fork = bed(a.lerp(b, 0.55)) + UP * 0.15;
        self.log(
            fork,
            fork + pos(vec2(0.42, 0.16), 0.24),
            0.05,
            0.02,
            rgb(0x6d5843),
        );
    }

    pub(crate) fn reeds(&mut self, at: Vec2, j: usize) {
        let look = &PALETTE;
        let root = bed(at);
        for k in 0..(11 + j % 9) {
            let key = j * 37 + k;
            let d = pos(circle(k as f32 * 2.4 + j as f32), 0.);
            let spread = rand(key);
            let b = root + d * 0.30 * spread;
            let tall = -root.y + 0.36 + 0.52 * rand(key + 5) - spread * 0.12;
            let top = b + UP * tall + d * (0.08 + spread * 0.26);
            let c = rgb(look.reed[0]).lerp(rgb(look.reed[1]), rand(key + 9).powi(2));
            if k < j % 4 {
                self.log(b, top, 0.013, 0.009, c);
                self.log(
                    top - UP * 0.05,
                    top + UP * 0.13,
                    0.034,
                    0.027,
                    rgb(0x7a4028),
                );
            } else {
                self.frond(
                    [b, b.lerp(top, 0.55) - d * 0.04, top],
                    0.026 + 0.014 * spread,
                    c,
                    0.25,
                );
            }
        }
    }

    pub(crate) fn pond_weed(&mut self, at: Vec2, key: usize) {
        let look = &PALETTE;
        let water = depth(at);
        if water < 0.35 {
            return;
        }
        for k in 0..5 + key % 4 {
            let n = key + k * 7;
            let d = pos(circle(k as f32 * 2.4 + rand(n)), 0.);
            let long = (water - 0.12).min(0.42 + 0.75 * rand(n + 1));
            let root = bed(at) + d * 0.12;
            let mid = root + UP * long * 0.52 + d * 0.07;
            let tip = root + UP * long + d * 0.18;
            let c = rgb(look.weed[0]).lerp(rgb(look.weed[1]), rand(n + 2));
            self.frond([root, mid, tip], 0.045, c, 0.9);
        }
    }

    fn lilies(&mut self) {
        let look = &PALETTE;
        for (j, t) in [0.98, 3.08].into_iter().enumerate() {
            for i in 0..5 {
                let seed = j * 37 + i;
                let p = contour(t + i as f32 * 0.095, 0.72 + 0.14 * rand(seed));
                let center = pos(p, 0.022 + 0.004 * i as f32);
                let shade = rgb(look.weed[1]).lerp(rgb(look.grass[2]), 0.5 * rand(seed + 77));
                let r = 0.31 - i as f32 * 0.038;
                let rim = |k: usize| {
                    center
                        + pos(circle(seed as f32 + k as f32 * TAU / 9.), 0.) * r
                        + UP * 0.012 * (k % 2) as f32
                };
                for k in 0..8 {
                    let c = shade * (0.74 + rand(seed + k) * 0.36);
                    self.sheet([center, rim(k), rim(k + 1)], [c * 0.8, c, c], [0.; 3]);
                    self.shadow([center, rim(k), rim(k + 1)]);
                }
                if i == 0 {
                    let petal = rgb(look.petal).lerp(rgb(0xf09aa8), 0.6);
                    for (row, count) in [(0., 7), (1., 5)] {
                        for k in 0..count {
                            let d = pos(circle(k as f32 * TAU / count as f32 + row), 0.);
                            let side = d.cross(UP) * 0.038;
                            let base = center + UP * 0.02 + d * 0.02;
                            let tip = base + d * (0.115 - row * 0.05) + UP * (0.05 + row * 0.06);
                            let mid = base.lerp(tip, 0.55);
                            self.sheet(
                                [base, mid - side, tip],
                                [petal * 0.7, petal * 0.8, petal],
                                [0.; 3],
                            );
                            self.sheet(
                                [base, mid + side, tip],
                                [petal * 0.8, petal, petal * 1.1],
                                [0.; 3],
                            );
                        }
                    }
                }
            }
        }
    }

    fn water_surface(&mut self) {
        // One flat fan. The shader trims it to the shoreline, and it stays first in `fx`.
        for j in 0..SIDES {
            let at = |k: usize, t: f32| {
                let v = contour(k as f32 * TAU / SIDES as f32, t);
                Vertex::new(pos(v, 0.), Vec3::ONE.extend(1.), 141., 0., 0., 0.)
            };
            self.fx.extend([at(0, 0.), at(j, 1.02), at(j + 1, 1.02)]);
        }
    }

    pub(super) fn shoals(&mut self) {
        for t in crate::sim::food::SHOALS.iter() {
            if (t.lift < -1.5) != self.underground || !self.shows(t.at, 1.4, 1.) {
                continue;
            }
            let center = pos(t.at, t.lift + 0.06);
            let rate = self.time * 0.65 + t.at.x;
            for offset in [0., 0.33, 0.66] {
                let phase = (rate + offset).rem_euclid(1.);
                let tone = if crate::sim::food::source(t.item) == Some("Lava") {
                    0xfff178
                } else {
                    0xe0ffff
                };
                self.ring(
                    center,
                    0.12 + phase * 0.79,
                    0.024,
                    color(tone, (1. - phase) * 0.98),
                    2.,
                );
            }
        }
    }
    pub(crate) fn ripples(&mut self, state: &Snapshot) {
        let tone = PALETTE.ripple;
        for a in state
            .actors
            .iter()
            .filter(|a| a.kind.living() && depth(a.at) > 0.)
            // Boards keep the feet dry.
            .filter(|a| crate::terrain::TERRAIN.deck(a.at).is_none())
        {
            let speed = (a.speed * 1.6).min(1.);
            let travel = a.locomotion.normalize_or(a.dir);
            for offset in [0., 0.5] {
                let phase = (self.time * 0.87 + offset).fract();
                let r = 0.24 + phase * (0.46 + speed * 0.32);
                let alpha = (phase * TAU * 0.5).sin() * (0.24 + speed * 0.42);
                self.strip(36, color(tone, alpha), 2., 0., |t| {
                    let d = circle(t * TAU).rotate(travel);
                    let edge = (0.36
                        + 0.68 * (t * TAU * 3. + phase * 2.).sin()
                        + 0.42 * (t * TAU * 7.).cos())
                    .max(0.);
                    let back = speed * (1. - travel.dot(d));
                    let q = a.at + d * r - travel * (back * phase * 0.57);
                    (
                        pos(q, 0.006),
                        pos(d * edge * 0.026 * (depth(q) * 4.).min(1.), 0.),
                    )
                });
            }
        }
    }
}
