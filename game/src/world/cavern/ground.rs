//! What the floors below are made of, and what lies on them. The queen's own is in `silk`.
use super::{
    super::super::draw::*, PLAIN, STONE, crag::to_rock, rock::tile, silk::HEART, slabs::Ground,
};
use crate::terrain::cave::{self, FLOOR, GATE, Look, PLAN};
use glam::{Vec2, Vec3, vec2, vec3};
use std::f32::consts::TAU;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Floor {
    /// Old uneven slabs.
    Slabs,
    /// Plates of ice with pale cracks between them.
    Ice,
    /// Dressed flags in rows.
    Flags,
    /// The bed of a quarry.
    Sawn,
    /// Trodden soil.
    Earth,
    /// Broken stone of the mine.
    Gravel,
    /// Ash and cinders.
    Ash,
    /// Black plates with fire between them.
    Crust,
    /// Smooth stone with rings that water left.
    Shore,
    /// The dried bed of a river.
    Bed,
    /// Dark soil with threads of fungus.
    Threads,
    /// Soil with straw and bones.
    Camp,
    /// Moss and grass.
    Moss,
    /// Trodden snow.
    Snow,
    /// Sand of the sea.
    Sand,
    /// Great tiles under the sand of the desert.
    Tiles,
}
/// The floor here.
pub(super) fn floor(p: Vec2) -> Floor {
    if p.distance(HEART) < 31. {
        return Floor::Slabs;
    }
    match cave::look(p) {
        Look::Web => Floor::Slabs,
        Look::Ice => Floor::Ice,
        Look::Quarry | Look::Yard => Floor::Sawn,
        Look::Deep => Floor::Flags,
        Look::Burrow => Floor::Earth,
        Look::Mine => Floor::Gravel,
        Look::Cinder => Floor::Ash,
        Look::Ember => Floor::Crust,
        Look::Pool => Floor::Shore,
        Look::River => Floor::Bed,
        Look::Fungus => Floor::Threads,
        Look::Camp => Floor::Camp,
        Look::Sink => Floor::Moss,
        Look::Snow => Floor::Snow,
        Look::Cove => Floor::Sand,
        Look::Tomb => Floor::Tiles,
    }
}
/// All new floors in this tile or close to it.
pub(super) fn kinds(low: Vec2, size: f32) -> Vec<Floor> {
    let mut out = vec![];
    for i in 0..49 {
        let t = vec2((i % 7) as f32, (i / 7) as f32) / 6.;
        let kind = floor(low - 6. + t * (size + 12.));
        if !out.contains(&kind) {
            out.push(kind);
        }
    }
    out
}
/// Where the sledges went from the quarry to the yard, and on to the bridge.
const SLEDGES: &[Vec2] = &[
    vec2(-499., -238.),
    vec2(-490., -234.),
    vec2(-484., -233.),
    vec2(-471., -233.),
    vec2(-461., -227.),
    vec2(-452., -222.),
    vec2(-441., -218.),
];

/// How often something lies in the open, and how much more at the walls.
type Often = (f32, f32);
/// What lies on a loose floor.
struct Litter {
    patches: Often,
    /// Two tints of the ground.
    tones: [Vec3; 2],
    stones: Often,
    stone: Vec3,
    grass: Often,
    blade: [Vec3; 2],
}
const PALE_GRASS: [Vec3; 2] = [Vec3::new(0.30, 0.40, 0.20), Vec3::new(0.48, 0.50, 0.30)];

impl Frame {
    /// What lies on a floor of this kind in this tile.
    pub(super) fn strewn(&mut self, low: Vec2, ground: &Ground, kind: Floor) {
        let free = |p: Vec2| {
            tile(p) == tile(low + 1.)
                && floor(p) == kind
                && PLAN.under(p)
                && cave::drop(p) == 0.
                && cave::shelf(p) == 0.
        };
        // Places at random, and how far the next wall is.
        let spots = |n: usize, salt: usize| {
            (0..n).filter_map(move |i| {
                let k = super::seed(low) + i * 71 + salt;
                let p = low + vec2(rand(k), rand(k + 1)) * super::TILE;
                free(p).then(|| (p, to_rock(p, 4.5), k + 2))
            })
        };
        match kind {
            Floor::Slabs => self.spun(low, ground),
            Floor::Ice => {
                for (p, wall, k) in spots(120, 11) {
                    if rand(k) < 0.95 - wall / 3.4 {
                        let size = (0.5 + 0.9 * rand(k + 1)) * (1.2 - 0.2 * wall);
                        let c = vec3(0.62, 0.72, 0.78) * (0.9 + 0.2 * rand(k + 2));
                        self.patch_of(p, size.max(0.3), c, 0.55, ground, &free, k + 3);
                    }
                }
                for (p, wall, k) in spots(26, 5011) {
                    if wall < 1.6 && wall > 0.5 {
                        let c = vec3(0.34, 0.52, 0.62);
                        self.broken(p, 0.08 + 0.16 * rand(k), (c * 0.8, c * 1.3), k);
                    }
                }
            }
            Floor::Sawn => {
                for (p, wall, k) in spots(90, 21) {
                    if rand(k) < 1.05 - wall / 2.6 {
                        let c = ground.tint(p);
                        self.broken(
                            p,
                            0.05 + 0.15 * rand(k + 1).powi(2),
                            (c * 1.2, c * 1.9),
                            k + 2,
                        );
                    }
                }
                for (p, wall, k) in spots(60, 3021) {
                    if rand(k) < 1. - wall / 4. {
                        // Pale dust from the saws.
                        let c = ground.tint(p) * 1.5;
                        self.patch_of(p, 0.5 + 0.8 * rand(k + 1), c, 0.4, ground, &free, k + 2);
                    }
                }
                self.ruts(ground, &free);
            }
            Floor::Flags => {
                for (p, wall, k) in spots(70, 31) {
                    // Moss where it is wet: at the gorge and at the foot of the walls.
                    let wet = 1. - ((p.y + 233.).max(0.) / 26.).min(1.);
                    let edge = (1..6)
                        .any(|i| cave::drop(p + (GATE - p).normalize() * 0.6 * i as f32) > 0.);
                    if rand(k) < wet * (0.9 - wall * 0.3) + if edge { 0.5 * wet } else { 0. } {
                        let c = vec3(0.10, 0.20, 0.13) * (0.8 + 0.5 * rand(k + 1));
                        self.patch_of(p, 0.25 + 0.5 * rand(k + 2), c, 0.35, ground, &free, k + 3);
                    }
                }
            }
            Floor::Earth => {
                for (p, _, k) in spots(90, 41) {
                    // Trodden places and damp ones.
                    let c = ground.tint(p) * if rand(k) < 0.5 { 0.74 } else { 1.22 };
                    self.patch_of(p, 0.4 + 1.1 * rand(k + 1), c, 0.25, ground, &free, k + 3);
                }
                for (p, wall, k) in spots(110, 4041) {
                    if rand(k) < 0.22 + 0.7 * (1. - wall / 3.) {
                        let grey = rand(k + 1) < 0.4;
                        let c = if grey {
                            vec3(0.27, 0.26, 0.27)
                        } else {
                            ground.tint(p) * 1.3
                        };
                        self.broken(
                            p,
                            0.04 + 0.13 * rand(k + 2).powi(2),
                            (c * 0.8, c * 1.25),
                            k + 4,
                        );
                    }
                }
                for (p, wall, k) in spots(80, 8041) {
                    if (0.4..3.2).contains(&wall) && rand(k) < 0.55 {
                        self.cave_grass(p, PALE_GRASS, 0.14 + 0.22 * rand(k + 1), k + 2);
                    }
                }
            }
            Floor::Gravel => {
                let l = Litter {
                    patches: (0.45, 0.3),
                    tones: [Vec3::splat(0.70), vec3(1.30, 1.22, 1.10)],
                    stones: (0.16, 0.85),
                    stone: vec3(0.20, 0.155, 0.125),
                    grass: (0., 0.),
                    blade: PALE_GRASS,
                };
                self.litter(ground, &free, &spots(420, 61).collect::<Vec<_>>(), &l);
                for (p, wall, k) in spots(26, 6161) {
                    // Copper glints between the stones.
                    if wall < 2.2 {
                        let c = vec3(0.60, 0.27, 0.11);
                        self.broken(p, 0.05 + 0.07 * rand(k), (c * 0.7, c * 1.4), k + 2);
                    }
                }
            }
            Floor::Ash => {
                let l = Litter {
                    patches: (0.60, 0.4),
                    tones: [Vec3::splat(0.55), vec3(1.55, 1.50, 1.50)],
                    stones: (0.12, 0.9),
                    stone: vec3(0.075, 0.066, 0.075),
                    grass: (0., 0.),
                    blade: PALE_GRASS,
                };
                self.litter(ground, &free, &spots(420, 62).collect::<Vec<_>>(), &l);
                for (p, wall, k) in spots(70, 6262) {
                    if rand(k) < 0.7 - wall / 5. {
                        let c = rgb(0xff6a22).lerp(rgb(0x9a2c14), rand(k + 1));
                        let r = 0.03 + 0.05 * rand(k + 2);
                        let q = [0, 1, 2, 3].map(|i| {
                            let d = circle(i as f32 * TAU / 4. + rand(k + 3)) * r;
                            pos(p + d * vec2(1.6, 0.8), FLOOR + 0.021)
                        });
                        self.plane(q, [c; 4], UP, PLAIN);
                    }
                }
            }
            Floor::Crust => {
                for (p, wall, k) in spots(150, 63) {
                    if rand(k) < 0.9 - wall / 3. {
                        let c = vec3(0.10, 0.072, 0.080) * (0.8 + 0.5 * rand(k + 1));
                        let r = 0.06 + 0.20 * rand(k + 2).powi(2);
                        self.broken(p, r, (c * 0.7, c * 1.5), k + 3);
                    }
                }
            }
            Floor::Shore => {
                let l = Litter {
                    patches: (0.12, 0.5),
                    tones: [Vec3::splat(0.72), vec3(1.15, 1.25, 1.20)],
                    stones: (0.05, 0.5),
                    stone: vec3(0.22, 0.29, 0.32),
                    grass: (0., 0.16),
                    blade: [vec3(0.10, 0.30, 0.28), vec3(0.20, 0.48, 0.40)],
                };
                self.litter(ground, &free, &spots(260, 64).collect::<Vec<_>>(), &l);
                self.rings(low, ground, &free);
            }
            Floor::Bed => {
                let l = Litter {
                    patches: (0.30, 0.4),
                    tones: [Vec3::splat(0.76), vec3(1.24, 1.20, 1.12)],
                    stones: (0.08, 0.45),
                    stone: vec3(0.26, 0.235, 0.215),
                    grass: (0., 0.10),
                    blade: PALE_GRASS,
                };
                self.litter(ground, &free, &spots(300, 65).collect::<Vec<_>>(), &l);
                for (p, _, k) in spots(120, 6565) {
                    // Pebbles lie in long banks, as the water left them.
                    let bank = (p.y * 1.15 + (p.x * 0.22).sin() * 2.6).sin();
                    if bank > 0.45 {
                        for i in 0..4 {
                            let k = k + i * 9;
                            let p = p + vec2(rand(k + 1) - 0.5, 0.4 * (rand(k + 2) - 0.5)) * 1.3;
                            if free(p) {
                                self.pebble(p, 0.05 + 0.09 * rand(k + 3), k + 4);
                            }
                        }
                    }
                }
            }
            Floor::Threads => {
                let l = Litter {
                    patches: (0.45, 0.4),
                    tones: [vec3(0.62, 0.66, 0.66), vec3(1.10, 1.32, 1.12)],
                    stones: (0.03, 0.35),
                    stone: vec3(0.10, 0.135, 0.12),
                    grass: (0.03, 0.28),
                    blade: [vec3(0.08, 0.24, 0.20), vec3(0.26, 0.40, 0.34)],
                };
                self.litter(ground, &free, &spots(360, 66).collect::<Vec<_>>(), &l);
                for (p, wall, k) in spots(30, 6666) {
                    if rand(k) < 1.1 - wall / 5. {
                        self.mycel(p, &free, k + 1);
                    }
                }
            }
            Floor::Camp => {
                let l = Litter {
                    patches: (0.55, 0.3),
                    tones: [vec3(0.66, 0.62, 0.60), vec3(1.35, 1.22, 0.95)],
                    stones: (0.05, 0.35),
                    stone: vec3(0.17, 0.145, 0.125),
                    grass: (0., 0.10),
                    blade: PALE_GRASS,
                };
                self.litter(ground, &free, &spots(330, 67).collect::<Vec<_>>(), &l);
                for (p, wall, k) in spots(130, 6767) {
                    // Straw, and here and there a bone.
                    if rand(k) < 0.95 - wall / 5. {
                        let bone = rand(k + 1) < 0.10;
                        let c = if bone {
                            vec3(0.60, 0.54, 0.42)
                        } else {
                            vec3(0.42, 0.32, 0.15)
                        };
                        for i in 0..if bone { 1 } else { 4 } {
                            let k = k + i * 7;
                            let a = p + circle(rand(k + 2) * TAU) * 0.25 * rand(k + 3);
                            let way = circle(rand(k + 4) * TAU) * (0.12 + 0.12 * rand(k + 5));
                            let side = way.perp().normalize() * if bone { 0.035 } else { 0.012 };
                            let q = [
                                a - way - side,
                                a + way - side,
                                a + way + side,
                                a - way + side,
                            ];
                            let h = FLOOR + 0.018 + 0.0006 * i as f32;
                            let c = c * (0.7 + 0.6 * rand(k + 6));
                            self.plane(q.map(|p| pos(p, h)), [c; 4], UP, STONE);
                        }
                    }
                }
            }
            Floor::Moss => {
                let green = [vec3(0.70, 0.92, 0.56), vec3(0.98, 1.30, 0.72)];
                let l = Litter {
                    patches: (0.60, 0.4),
                    tones: green,
                    stones: (0.03, 0.22),
                    stone: vec3(0.19, 0.20, 0.18),
                    grass: (0.16, 0.8),
                    blade: [vec3(0.10, 0.18, 0.07), vec3(0.28, 0.36, 0.14)],
                };
                self.litter(ground, &free, &spots(460, 68).collect::<Vec<_>>(), &l);
                for (p, wall, k) in spots(46, 6868) {
                    if (0.5..3.4).contains(&wall) {
                        // White flowers.
                        let h = FLOOR + 0.10 + 0.10 * rand(k);
                        let c = vec3(0.80, 0.78, 0.66);
                        let q = [0, 1, 2, 3]
                            .map(|i| pos(p + circle(i as f32 * TAU / 4. + rand(k)) * 0.055, h));
                        self.plane(q, [c; 4], UP, STONE);
                        self.cave_grass(p, l.blade, 0.14, k + 3);
                    }
                }
            }
            Floor::Snow => {
                let l = Litter {
                    patches: (0.40, 0.4),
                    tones: [vec3(0.84, 0.88, 0.94), Vec3::splat(1.16)],
                    stones: (0.02, 0.4),
                    stone: vec3(0.16, 0.18, 0.22),
                    grass: (0., 0.10),
                    blade: [vec3(0.34, 0.33, 0.27), vec3(0.50, 0.47, 0.36)],
                };
                self.litter(ground, &free, &spots(300, 69).collect::<Vec<_>>(), &l);
                self.tracks(low, ground, &free);
            }
            Floor::Sand => {
                let l = Litter {
                    patches: (0.35, 0.3),
                    tones: [vec3(0.70, 0.76, 0.80), vec3(1.18, 1.14, 1.06)],
                    stones: (0.04, 0.4),
                    stone: vec3(0.24, 0.27, 0.28),
                    grass: (0., 0.25),
                    blade: [vec3(0.09, 0.20, 0.13), vec3(0.22, 0.32, 0.16)],
                };
                self.litter(ground, &free, &spots(300, 70).collect::<Vec<_>>(), &l);
                self.sand_waves(low, ground, &free);
                for (p, _, k) in spots(30, 7070) {
                    let c = vec3(0.70, 0.58, 0.50).lerp(vec3(0.76, 0.72, 0.66), rand(k));
                    self.broken(p, 0.035 + 0.035 * rand(k + 1), (c * 0.8, c * 1.2), k + 2);
                }
            }
            Floor::Tiles => {
                let sand = vec3(0.56, 0.38, 0.20);
                for (p, wall, k) in spots(150, 71) {
                    if rand(k) < 1.05 - wall / 2.4 {
                        let c = ground.tint(p).lerp(sand, 0.35 + 0.25 * rand(k + 1));
                        let size = (0.5 + 0.9 * rand(k + 2)) * (1.15 - 0.15 * wall);
                        self.patch_of(p, size.max(0.3), c, 0.5, ground, &free, k + 3);
                    }
                }
                for (p, wall, k) in spots(40, 7171) {
                    if rand(k) < 0.8 - wall / 2.5 {
                        let c = vec3(0.36, 0.26, 0.16);
                        self.broken(p, 0.05 + 0.12 * rand(k + 1), (c * 0.7, c * 1.3), k + 2);
                    }
                }
            }
        }
    }
    /// Flat patches of other colors, loose stones and grass: most floors need only these.
    fn litter(
        &mut self,
        ground: &Ground,
        free: &impl Fn(Vec2) -> bool,
        spots: &[(Vec2, f32, usize)],
        l: &Litter,
    ) {
        for (i, &(p, wall, k)) in spots.iter().enumerate() {
            let near = (1. - wall / 3.4).max(0.);
            let own = ground.tint(p);
            match i % 5 {
                0 | 1 if rand(k) < l.patches.0 + l.patches.1 * near => {
                    let c = own * l.tones[usize::from(rand(k + 1) < 0.5)];
                    self.patch_of(p, 0.4 + 1.1 * rand(k + 2), c, 0.3, ground, free, k + 3);
                }
                2 | 3 if rand(k) < l.stones.0 + l.stones.1 * near => {
                    let c = l.stone * (0.8 + 0.4 * rand(k + 1));
                    let r = 0.04 + 0.15 * rand(k + 2).powi(2);
                    self.broken(p, r, (c * 0.75, c * 1.25), k + 4);
                }
                4 if wall > 0.3 && rand(k) < l.grass.0 + l.grass.1 * near => {
                    self.cave_grass(p, l.blade, 0.14 + 0.24 * rand(k + 1), k + 5);
                }
                _ => {}
            }
        }
    }
    /// A flat patch with an uneven edge that runs out into the ground.
    #[allow(clippy::too_many_arguments)]
    fn patch_of(
        &mut self,
        p: Vec2,
        size: f32,
        c: Vec3,
        edge: f32,
        ground: &Ground,
        free: &impl Fn(Vec2) -> bool,
        k: usize,
    ) {
        const N: usize = 11;
        let h = FLOOR + 0.0095 + 0.0005 * (k % 11) as f32;
        let long = circle(rand(k + 3) * TAU);
        let ring: [Vec2; N] = std::array::from_fn(|j| {
            let d = circle((j as f32 + 0.6 * rand(k + j + 5)) * TAU / N as f32);
            p + (long * d.x * 1.35 + long.perp() * d.y * 0.8)
                * size
                * (0.6 + 0.55 * rand(k + j + 17))
        });
        for j in 0..N {
            let (a, b) = (ring[j], ring[(j + 1) % N]);
            if !(PLAN.under(a) && PLAN.under(b) && free(p)) || cave::drop(a) + cave::drop(b) > 0. {
                continue;
            }
            let (e, f) = (p.lerp(a, 0.68), p.lerp(b, 0.68));
            let rim = |p: Vec2| ground.tint(p).lerp(c, edge * 0.5);
            let mid = |p: Vec2| ground.tint(p).lerp(c, 0.5 + edge * 0.5);
            self.plane(
                [p, e, f, f].map(|p| pos(p, h)),
                [c, mid(e), mid(f), mid(f)],
                UP,
                STONE,
            );
            let q = [e, a, b, f].map(|p| pos(p, h));
            self.plane(q, [mid(e), rim(a), rim(b), mid(f)], UP, STONE);
        }
    }
    /// Two lines that the runners wore into the stone.
    fn ruts(&mut self, ground: &Ground, free: &impl Fn(Vec2) -> bool) {
        for w in SLEDGES.windows(2) {
            let steps = (w[0].distance(w[1]) / 0.8).ceil() as usize;
            let side = (w[1] - w[0]).perp().normalize();
            for (track, off) in [-0.78, 0.78, -0.62, 0.98].into_iter().enumerate() {
                let at = |s: usize| {
                    let p = w[0].lerp(w[1], s as f32 / steps as f32);
                    p + side * (off + 0.09 * (p.x * 0.9 + track as f32).sin())
                };
                for s in 0..steps {
                    let (a, b) = (at(s), at(s + 1));
                    if !free(a) {
                        continue;
                    }
                    let wide = if track < 2 { 0.09 } else { 0.03 };
                    for (from, to, tone) in [(-1., 1., 0.62), (1., 1.7, 1.25)] {
                        let q = [
                            a + side * wide * from,
                            b + side * wide * from,
                            b + side * wide * to,
                            a + side * wide * to,
                        ];
                        let c = ground.tint(a) * tone;
                        self.plane(q.map(|p| pos(p, FLOOR + 0.0155)), [c; 4], UP, STONE);
                    }
                }
            }
        }
    }
    /// A tuft of grass.
    fn cave_grass(&mut self, p: Vec2, color: [Vec3; 2], tall: f32, k: usize) {
        for i in 0..6 {
            let k = k + i * 7;
            let way = circle(i as f32 * TAU / 6. + rand(k));
            let foot = p + way * 0.05;
            let high = tall * (0.7 + 0.6 * rand(k + 1));
            let tip = pos(foot + way * high * 0.75, FLOOR + high);
            let side = pos(way.perp() * 0.030, 0.);
            let c = color[0].lerp(color[1], rand(k + 2));
            let foot = pos(foot, FLOOR);
            for up in [UP, -UP] {
                self.plane(
                    [foot - side, foot + side, tip, tip],
                    [c * 0.5, c * 0.5, c, c],
                    up,
                    STONE,
                );
            }
        }
    }
    /// A round stone from the river.
    fn pebble(&mut self, p: Vec2, r: f32, k: usize) {
        let c = [
            vec3(0.36, 0.33, 0.30),
            vec3(0.22, 0.215, 0.22),
            vec3(0.44, 0.38, 0.31),
            vec3(0.27, 0.23, 0.20),
        ][k % 4];
        let long = circle(rand(k) * TAU);
        let on = |j: usize, s: f32, h: f32| {
            let d = circle((j % 6) as f32 * TAU / 6.) * vec2(r * 1.35, r) * s;
            pos(p + long.rotate(d), FLOOR + r * h)
        };
        for j in 0..6 {
            let q = [
                on(j, 1., 0.),
                on(j + 1, 1., 0.),
                on(j + 1, 0.72, 0.6),
                on(j, 0.72, 0.6),
            ];
            let out = (q[0] + q[1]) / 2. - pos(p, FLOOR);
            self.plane(q, [c * 0.7, c * 0.7, c, c], out + UP * 0.02, STONE);
        }
        self.plane(
            [0, 1, 2, 3].map(|j| on(j, 0.72, 0.6)),
            [c * 1.25; 4],
            UP,
            STONE,
        );
        self.plane(
            [3, 4, 5, 0].map(|j| on(j, 0.72, 0.6)),
            [c * 1.25; 4],
            UP,
            STONE,
        );
    }
    /// A thread of fungus that forks over the ground and shines a little.
    fn mycel(&mut self, p: Vec2, free: &impl Fn(Vec2) -> bool, k: usize) {
        for arm in 0..3 {
            let mut at = p;
            let mut turn = rand(k + arm) * TAU;
            for s in 0..7 {
                let j = k + arm * 31 + s * 5;
                turn += (rand(j) - 0.5) * 1.3;
                let next = at + circle(turn) * 0.34;
                if !(free(at) && free(next)) {
                    break;
                }
                let side = circle(turn).perp() * 0.019 * (1. - s as f32 / 8.);
                let q = [at - side, next - side, next + side, at + side];
                let c = vec3(0.07, 0.42, 0.34) * (1. - s as f32 / 9.);
                self.plane(q.map(|p| pos(p, FLOOR + 0.0185)), [c; 4], UP, PLAIN);
                at = next;
            }
            let h = FLOOR + 0.022;
            let q = [0, 1, 2, 3].map(|i| pos(at + circle(i as f32 * TAU / 4.) * 0.045, h));
            self.plane(q, [vec3(0.20, 0.80, 0.62); 4], UP, PLAIN);
        }
    }
    /// Pale lines round the pool, where the water once stood higher.
    fn rings(&mut self, low: Vec2, ground: &Ground, free: &impl Fn(Vec2) -> bool) {
        for (n, far) in [0.8, 1.7, 3.4].into_iter().enumerate() {
            let at = |i: usize| {
                let d = circle(i as f32 * TAU / 96.);
                // Each turned a little, so that they do not run round like a target.
                let turn = i as f32 * TAU / 96. + 1.9 * n as f32;
                let own = 0.16 * (3. * turn).sin() + 0.2 * far * turn.sin();
                cave::POOL + d * vec2(1.3, 1.) * (4.2 + far * 0.86 + own)
            };
            for i in 0..96 {
                let (a, b) = (at(i), at(i + 1));
                let k = i / 9 + n * 40;
                let here = (a - low).cmpge(Vec2::ZERO).all()
                    && (a - low).cmplt(Vec2::splat(super::TILE)).all();
                if !here || !free(a) || !free(b) || rand(k) < 0.25 + 0.2 * n as f32 {
                    continue;
                }
                let out = (b - a).perp().normalize_or_zero() * (0.05 + 0.03 * rand(i + n));
                for (s, t, tone) in [(-1., 1., 1.55), (1., 2.4, 0.66)] {
                    let q = [a - out * s, b - out * s, b - out * t, a - out * t];
                    let c = ground.tint(a) * tone;
                    self.plane(q.map(|p| pos(p, FLOOR + 0.0165)), [c; 4], UP, STONE);
                }
            }
        }
    }
    /// Low waves that wind or water made in sand.
    fn sand_waves(&mut self, low: Vec2, ground: &Ground, free: &impl Fn(Vec2) -> bool) {
        let n = super::TILE as usize;
        for row in 0..n {
            for i in 0..n * 2 {
                let at = |i: usize| {
                    let x = low.x + 0.5 * i as f32;
                    let wave = 0.34 * (x * 0.8).sin() + 0.16 * (x * 1.9 + row as f32).sin();
                    vec2(x, low.y + row as f32 + 0.5 + wave)
                };
                let (a, b) = (at(i), at(i + 1));
                let k = super::seed(a) + row;
                if !free(a) || !free(b) || rand(k / 3) < 0.45 {
                    continue;
                }
                for (from, to, tone) in [(0., 0.055, 1.35), (0.055, 0.17, 0.72)] {
                    let q = [
                        a + Vec2::Y * from,
                        b + Vec2::Y * from,
                        b + Vec2::Y * to,
                        a + Vec2::Y * to,
                    ];
                    let c = ground.tint(a) * tone;
                    self.plane(q.map(|p| pos(p, FLOOR + 0.0168)), [c; 4], UP, STONE);
                }
            }
        }
    }
    /// Steps of somebody who went round here.
    fn tracks(&mut self, low: Vec2, ground: &Ground, free: &impl Fn(Vec2) -> bool) {
        for i in 0..5 {
            let k = super::seed(low) + 9000 + i * 97;
            let mut at = low + vec2(rand(k), rand(k + 1)) * super::TILE;
            let mut turn = rand(k + 2) * TAU;
            for s in 0..16 {
                turn += 0.35 * (rand(k + 3 + s) - 0.5);
                let way = circle(turn);
                at += way * 0.52;
                let p = at + way.perp() * if s % 2 == 0 { 0.13 } else { -0.13 };
                if !free(p) {
                    continue;
                }
                let on = |x: f32, y: f32| pos(p + way * x + way.perp() * y, FLOOR + 0.0190);
                let c = ground.tint(p) * vec3(0.60, 0.66, 0.74);
                let q = [
                    on(-0.14, -0.05),
                    on(0.10, -0.07),
                    on(0.16, 0.),
                    on(0.10, 0.07),
                ];
                self.plane(q, [c; 4], UP, STONE);
                let q = [
                    on(-0.14, -0.05),
                    on(0.10, 0.07),
                    on(-0.14, 0.05),
                    on(-0.14, 0.05),
                ];
                self.plane(q, [c; 4], UP, STONE);
            }
        }
    }
}
