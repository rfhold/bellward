//! Furniture, lights, cloth and yard things, and the timber parts that a plan adds by itself.
//!
//! A prop stands on y 0. Things that belong against a wall have their back toward -z.
use super::{
    COURSE, STOREY,
    crafts::Craft,
    joinery::*,
    material::*,
    rooms::{Carpet, rug},
    shape::*,
    yard::{Plant, rubble, slate},
};
use glam::{Affine3A, Vec2, Vec3, Vec3Swizzles, vec2, vec3};
use std::f32::consts::TAU;

/// Cloth colors.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Dye {
    Red,
    Blue,
    Green,
    Gold,
    Violet,
}
impl Dye {
    pub fn named(name: &str) -> Option<Self> {
        Some(match name {
            "red" => Dye::Red,
            "blue" => Dye::Blue,
            "green" => Dye::Green,
            "gold" => Dye::Gold,
            "violet" => Dye::Violet,
            _ => return None,
        })
    }
    pub(super) fn color(self) -> Vec3 {
        tone(match self {
            Dye::Red => 0x7d3f38,
            Dye::Blue => 0x3f5570,
            Dye::Green => 0x4d6350,
            Dye::Gold => 0x9a7a42,
            Dye::Violet => 0x5f4a7a,
        })
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Table,
    Bench,
    Chair,
    Stool,
    Counter,
    Shelf,
    Bed(Dye),
    Barrel,
    Crate,
    Sack,
    Chest,
    Rug(Carpet),
    Candle,
    Lantern,
    Hearth,
    Campfire,
    Banner(Dye),
    Flag(Dye),
    Awning(Dye),
    Stall(Dye),
    Cart,
    Well,
    Fence,
    Step,
    Anvil,
    Plant(Plant),
    /// Things of one trade: a wizard's, a miner's, a miller's.
    Craft(Craft),
}
use Kind::*;
const PLAIN: [(&str, Kind); 19] = [
    ("table", Table),
    ("bench", Bench),
    ("chair", Chair),
    ("stool", Stool),
    ("counter", Counter),
    ("shelf", Shelf),
    ("barrel", Barrel),
    ("crate", Crate),
    ("sack", Sack),
    ("chest", Chest),
    ("candle", Candle),
    ("lantern", Lantern),
    ("hearth", Hearth),
    ("campfire", Campfire),
    ("cart", Cart),
    ("well", Well),
    ("fence", Fence),
    ("anvil", Anvil),
    ("step", Step),
];
impl Kind {
    /// Cloth takes a dye after a dash, as in `banner-blue`. Without one it is red.
    pub fn named(name: &str) -> Option<Self> {
        if let Some((_, kind)) = PLAIN.iter().find(|p| p.0 == name) {
            return Some(*kind);
        }
        if let Some(plant) = Plant::named(name) {
            return Some(Kind::Plant(plant));
        }
        if let Some(craft) = Craft::named(name) {
            return Some(Kind::Craft(craft));
        }
        let (name, dye) = name.split_once('-').unwrap_or((name, "red"));
        if name == "rug" {
            return Carpet::named(dye).map(Rug);
        }
        let dye = Dye::named(dye)?;
        Some(match name {
            "bed" => Bed(dye),
            "banner" => Banner(dye),
            "flag" => Flag(dye),
            "awning" => Awning(dye),
            "stall" => Stall(dye),
            "drape" => Kind::Craft(Craft::Drape(dye)),
            "pennant" => Kind::Craft(Craft::Pennant(dye)),
            _ => return None,
        })
    }
    /// Hangs on an inner wall and goes with it when it is cut low.
    pub fn on_wall(self) -> bool {
        matches!(self, Kind::Craft(craft) if craft.on_wall())
    }
    /// Hangs so high that it must go when the storey is opened up.
    pub fn hung(self) -> bool {
        if let Kind::Craft(craft) = self {
            return craft.hung();
        }
        matches!(
            self,
            Banner(_) | Awning(_) | Flag(_) | Kind::Plant(Plant::Ivy)
        )
    }
    /// Stands outside and so high that it would hide the rooms: it goes when any storey is opened.
    pub fn towers(self) -> bool {
        self == Kind::Craft(Craft::Tankard)
    }
    /// Too narrow to hide a player, though its rod may cover the few points that are looked at.
    pub fn slim(self) -> bool {
        matches!(self, Kind::Craft(Craft::Pennant(_) | Craft::Weathervane(_)))
    }
    /// Stands on the roof over its place. Its lift counts from there.
    pub fn perched(self) -> bool {
        matches!(self, Kind::Craft(craft) if craft.perched())
    }
    /// Its light is seen from outside, even in a room.
    pub fn shines(self) -> bool {
        matches!(self, Kind::Craft(Craft::Crystal | Craft::Ferrylight))
    }
    /// Where its light is, and how strong.
    pub fn lamp(self) -> Option<(Vec3, f32)> {
        if let Kind::Craft(craft) = self {
            return craft.lamp();
        }
        Some(match self {
            Candle => (vec3(0., 0.45, 0.), 0.7),
            Lantern => (vec3(0., 0.75, 0.), 1.),
            Hearth => (vec3(0., 0.8, 1.1), 1.7),
            Campfire => (vec3(0., 0.7, 0.), 1.5),
            _ => return None,
        })
    }
    pub fn build(self, m: &mut Mason) {
        match self {
            Kind::Plant(plant) => plant.build(m, 0),
            Kind::Craft(craft) => craft.build(m),
            Table => table(m),
            Bench => {
                let wood = m.tint(tone(WOOD), 0.07);
                let top = [
                    (-0.9, -0.12),
                    (-0.84, -0.17),
                    (0.82, -0.16),
                    (0.9, -0.1),
                    (0.89, 0.13),
                    (0.8, 0.17),
                    (-0.86, 0.165),
                ];
                m.drumstone(&top.map(Vec2::from), (0.37, 0.47), wood, 0.035);
                for (x, z) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
                    let foot = vec3(0.74 * x, 0., 0.15 * z);
                    let head = vec3(0.62 * x, 0.38, 0.09 * z);
                    leg(m, foot, head, (0.08, 0.10), tone(DARK));
                }
                slab(m, (-0.64, 0.17, -0.03), (1.28, 0.07, 0.06), DARK, 0.04);
            }
            Chair => {
                let wood = tone(WOOD);
                let seat = [
                    (-0.21, -0.23),
                    (0.21, -0.23),
                    (0.26, 0.2),
                    (0.2, 0.25),
                    (-0.2, 0.25),
                    (-0.26, 0.2),
                ];
                let color = m.tint(wood, 0.07);
                m.drumstone(&seat.map(Vec2::from), (0.4, 0.48), color, 0.03);
                for x in [-1., 1.] {
                    leg(
                        m,
                        vec3(0.24 * x, 0., 0.23),
                        vec3(0.19 * x, 0.41, 0.18),
                        (0.06, 0.085),
                        tone(DARK),
                    );
                    // The hind legs go up into the back and lean.
                    leg(
                        m,
                        vec3(0.21 * x, 0., -0.26),
                        vec3(0.19 * x, 0.46, -0.2),
                        (0.07, 0.085),
                        tone(DARK),
                    );
                    leg(
                        m,
                        vec3(0.19 * x, 0.46, -0.2),
                        vec3(0.21 * x, 1.0, -0.27),
                        (0.085, 0.06),
                        tone(DARK),
                    );
                }
                for (y, tall, by) in [(0.62, 0.10, 0.94), (0.85, 0.17, 1.08)] {
                    let z = -0.2 - 0.07 * (y - 0.46) / 0.54;
                    let top = y + tall;
                    let shape = [
                        (-0.235, y),
                        (0.235, y),
                        (0.245, top - 0.035),
                        (0.1, top + 0.02),
                        (-0.1, top + 0.02),
                        (-0.245, top - 0.035),
                    ];
                    m.panel(
                        &shape.map(Vec2::from),
                        (z - 0.03, z + 0.035),
                        color * by,
                        0.,
                    );
                }
            }
            Stool => {
                for i in 0..3 {
                    let d = Vec2::from_angle(i as f32 * TAU / 3. + 0.5);
                    let foot = vec3(d.x * 0.19, 0., d.y * 0.19);
                    leg(
                        m,
                        foot,
                        vec3(d.x * 0.1, 0.42, d.y * 0.1),
                        (0.055, 0.075),
                        tone(DARK),
                    );
                }
                let seat = [(0.17, 0.4), (0.205, 0.43), (0.205, 0.475), (0.17, 0.5)];
                pot(m, Vec3::ZERO, 9, &seat, tone(WOOD) * 1.08);
                let top = [(0.15, 0.49), (0.15, 0.505)];
                lathe(m, Vec3::ZERO, 9, &top, 0., &|_, _| tone(WOOD) * 1.2);
            }
            Counter => counter(m),
            Shelf => shelf(m),
            Bed(dye) => bed(m, dye.color()),
            Barrel => barrel(m, Vec3::ZERO, (0.31, 0.385, 0.86), tone(WOOD)),
            Crate => crate_(m, Vec3::ZERO, vec3(0.8, 0.68, 0.8)),
            Sack => bag(m, Vec3::ZERO, 1., tone(SACKING)),
            Chest => chest(m),
            Rug(carpet) => rug(m, carpet),
            Candle => {
                let iron = tone(IRON) * 1.3;
                pot(
                    m,
                    Vec3::ZERO,
                    8,
                    &[(0.08, 0.), (0.125, 0.03), (0.125, 0.045)],
                    iron,
                );
                slab(m, (0.1, 0.02, -0.02), (0.09, 0.025, 0.04), IRON, 0.);
                let wax = tone(0xd9c79c);
                let drip = [(0.062, 0.04), (0.05, 0.07), (0.044, 0.17), (0.036, 0.18)];
                lathe(m, Vec3::ZERO, 7, &drip, 0.1, &|row, _| {
                    wax * (0.86 + 0.05 * row as f32)
                });
                glow(m, vec3(0., 0.18, 0.), (0.028, 0.034, 0.04), 1.);
                glow(m, vec3(0., 0.22, 0.), (0.034, 0.006, 0.085), 1.);
            }
            Lantern => lantern(m),
            Hearth => hearth(m),
            Campfire => {
                for i in 0..9 {
                    let far = 0.6 + 0.05 * (i % 2) as f32;
                    let p = Vec2::from_angle(i as f32 * TAU / 9.) * far;
                    let size = vec3(0.16, 0.17 + 0.05 * (i % 3) as f32, 0.15);
                    rubble(m, vec3(p.x, 0., p.y), size);
                }
                let ash = ring(Vec3::Y * 0.02, 0.5, 9);
                m.face(&ash, Vec3::NEG_Y, tone(0x2b2624), 0.);
                fire(m, Vec3::ZERO);
            }
            Banner(dye) => banner(m, dye.color()),
            Flag(dye) => {
                leg(m, Vec3::ZERO, Vec3::Y * 2.62, (0.11, 0.07), tone(DARK));
                pot(
                    m,
                    Vec3::Y * 2.6,
                    6,
                    &[(0.03, 0.), (0.07, 0.06), (0.05, 0.12), (0.01, 0.17)],
                    tone(GILT),
                );
                let color = dye.color();
                for side in [-1., 1.] {
                    let at = |u: f32, v: f32| {
                        let wave = (u * 7.5 + v * 1.2).sin() * 0.11 * u;
                        // Cut in like a tail at its loose end.
                        let end = 1.3 - 0.28 * (1. - (2. * v - 1.).abs());
                        let y = 2.5 - v * (0.86 - 0.12 * u) - 0.20 * u * u;
                        vec3(0.04 + u * end, y, wave - 0.2 * u + side * 0.008)
                    };
                    let paint = |u: f32, v: f32| {
                        let band = !(0.2..0.8).contains(&v);
                        color
                            * if band {
                                0.72
                            } else {
                                1. + 0.18 * (u * 7.5).cos()
                            }
                    };
                    cloth(m, (6, 5), Vec3::Z * side, &at, &paint);
                }
            }
            Awning(dye) => awning(m, (3., 1.6), (2.1, 2.7), dye),
            Stall(dye) => stall(m, dye),
            Cart => cart(m),
            Well => well(m),
            Fence => rail(m, 2., 0.),
            // One large stone and what was at hand beside it.
            Step => {
                for (x, z, u, v, high) in [
                    (-0.08, 0.0, 0.66, 0.38, 0.13),
                    (0.68, 0.1, 0.23, 0.24, 0.08),
                    (-0.80, 0.14, 0.17, 0.2, 0.06),
                ] {
                    let at = vec2(x, z);
                    let color = m.tint(tone(STONE), 0.07);
                    let shape = slate(m, at, Vec2::X, vec2(u, v));
                    // Square to the door, so its back edge is cut.
                    let shape = clip(&shape, Vec2::NEG_Y, 0.34);
                    m.column(&shape, (-0.02, high * 0.8), color * 0.85, 0.);
                    let top: Vec<Vec2> = shape.iter().map(|p| at + (*p - at) * 0.94).collect();
                    m.column(&top, (high * 0.8, high), color, 0.);
                }
            }
            Anvil => {
                // Tied to a block of oak.
                let bark = tone(DARK);
                let block = [(0.30, 0.), (0.265, 0.12), (0.25, 0.44), (0.225, 0.47)];
                lathe(m, Vec3::ZERO, 9, &block, 0.03, &|row, i| {
                    if row == 3 {
                        tone(PALE)
                    } else {
                        bark * (0.92 + 0.06 * (i % 3) as f32)
                    }
                });
                let hoop = [(0.272, 0.32), (0.268, 0.39)];
                lathe(m, Vec3::ZERO, 9, &hoop, 0., &|_, _| tone(IRON) * 1.3);
                let steel = tone(0x4b4f58);
                let foot = [(-0.13, 0.46), (0.13, 0.46), (0.12, 0.52), (-0.12, 0.52)];
                bar(m, &foot.map(Vec2::from), (-0.2, 0.2), steel * 0.85);
                let waist = [(-0.08, 0.5), (0.08, 0.5), (0.12, 0.66), (-0.12, 0.66)];
                bar(m, &waist.map(Vec2::from), (-0.12, 0.13), steel * 0.8);
                let face = [
                    (-0.11, 0.645),
                    (0.11, 0.645),
                    (0.13, 0.69),
                    (0.13, 0.775),
                    (0.115, 0.79),
                    (-0.115, 0.79),
                    (-0.13, 0.775),
                    (-0.13, 0.69),
                ];
                bar(m, &face.map(Vec2::from), (-0.17, 0.37), steel);
                // The horn runs out into a round point.
                let ring = |x: f32, r: f32, y: f32| {
                    (0..8)
                        .map(|i| Vec2::from_angle(TAU * i as f32 / 8.) * r)
                        .map(|p| vec3(x, y + p.y * 0.62, p.x))
                        .collect::<Vec<_>>()
                };
                m.solid(
                    &ring(-0.165, 0.12, 0.71),
                    &ring(-0.29, 0.085, 0.725),
                    steel * 1.12,
                    0.,
                );
                m.solid(
                    &ring(-0.29, 0.085, 0.725),
                    &ring(-0.39, 0.025, 0.75),
                    steel * 1.2,
                    0.,
                );
            }
        }
    }
}

pub(super) type Triple = (f32, f32, f32);
/// A box from its low corner and its size.
pub(super) fn slab(m: &mut Mason, low: Triple, size: Triple, color: u32, by: f32) {
    let low = Vec3::from(low);
    let size = Vec3::from(size);
    let color = m.tint(tone(color), by);
    let thin = size.min_element();
    if thin < 0.045 {
        m.block(low, low + size, color);
        return;
    }
    // Its upper edges are worn, and no two corners are quite alike.
    let off = (thin * 0.06).min(0.008);
    let outline = rectangle(vec2(low.x, low.z), vec2(low.x + size.x, low.z + size.z));
    let outline: Vec<Vec2> = (outline.into_iter())
        .map(|p| p + vec2(m.random(-off, off), m.random(-off, off)))
        .collect();
    m.drumstone(
        &outline,
        (low.y, low.y + size.y),
        color,
        (thin * 0.2).min(0.035),
    );
}
pub(super) fn ring(at: Vec3, radius: f32, n: usize) -> Vec<Vec3> {
    (0..n)
        .map(|i| {
            let p = Vec2::from_angle(TAU * (i as f32 + 0.5) / n as f32) * radius;
            at + vec3(p.x, 0., p.y)
        })
        .collect()
}
/// A standing drum: radius below, radius above, height. Its rim is worn.
pub(super) fn drum(m: &mut Mason, at: Vec3, (low, high, tall): Triple, color: Vec3, n: usize) {
    let color = m.tint(color, 0.04);
    let cut = (high * 0.12).min(tall * 0.3).min(0.03);
    if cut < 0.012 {
        let top = ring(at + Vec3::Y * tall, high, n);
        m.solid(&ring(at, low, n), &top, color, 0.);
        return;
    }
    let mid = high + (low - high) * cut / tall;
    let rings = [(low, 0.), (mid, tall - cut), (high - cut, tall)]
        .map(|(r, y)| ring(at + Vec3::Y * y, r, n));
    let inside = at + Vec3::Y * tall * 0.4;
    m.face(&rings[0], inside, color, 0.);
    m.face(&rings[2], inside, color, 0.);
    for (w, by) in rings.windows(2).zip([1., 1.13]) {
        for i in 0..n {
            let k = (i + 1) % n;
            m.face(
                &[w[0][i], w[0][k], w[1][k], w[1][i]],
                inside,
                color * by,
                0.,
            );
        }
    }
}
fn glow(m: &mut Mason, at: Vec3, (low, high, tall): Triple, strength: f32) {
    let top = ring(at + Vec3::Y * tall, high, 6);
    m.solid(&ring(at, low, 6), &top, tone(FIRE), strength);
}
/// A square bar between any two points.
pub(super) fn beam(m: &mut Mason, a: Vec3, b: Vec3, wide: f32, color: u32) {
    let along = (b - a).normalize();
    let side = along.cross(Vec3::Y).normalize_or(Vec3::X);
    let up = side.cross(along);
    let end = |p: Vec3| {
        [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)]
            .map(|(u, v)| p + (side * u + up * v) * wide / 2.)
    };
    let color = m.tint(tone(color), 0.05);
    if wide < 0.11 {
        m.solid(&end(a), &end(b), color, 0.);
        return;
    }
    // Stout ones have their edges cut off.
    let ring = |p: Vec3| {
        let c = 0.62;
        [
            (-1., -c),
            (-c, -1.),
            (c, -1.),
            (1., -c),
            (1., c),
            (c, 1.),
            (-c, 1.),
            (-1., c),
        ]
        .map(|(u, v)| p + (side * u + up * v) * wide / 2.)
    };
    let (low, high) = (ring(a), ring(b));
    let inside = (a + b) / 2.;
    m.face(&low, inside, color * 1.1, 0.);
    m.face(&high, inside, color * 1.1, 0.);
    for i in 0..8 {
        let k = (i + 1) % 8;
        let color = color * if i % 2 == 0 { 1.12 } else { 1. };
        m.face(&[low[i], low[k], high[k], high[i]], inside, color, 0.);
    }
}
pub(super) fn turned(m: &mut Mason, by: Affine3A, build: impl FnOnce(&mut Mason)) {
    let old = m.place;
    m.place *= by;
    build(m);
    m.place = old;
}
pub(super) const SACKING: u32 = 0x8f7a5c;
pub(super) const GILT: u32 = 0x9c7c45;
pub(super) const ROPE: u32 = 0x9a8560;
pub(super) const LINEN: u32 = 0xb3a58c;
pub(super) fn sack(m: &mut Mason, at: Vec3) {
    bag(m, at, 0.95, tone(SACKING));
}
/// Boards on two trestles that stand apart at the foot, with a rail that is wedged through them.
fn table(m: &mut Mason) {
    let mut z = -0.45;
    for wide in [0.31, 0.27, 0.32] {
        let (a, b) = (m.random(0., 0.05), m.random(0., 0.05));
        let color = m.tint(tone(WOOD), 0.09);
        let board = rectangle(vec2(a - 1., z + 0.006), vec2(1. - b, z + wide - 0.006));
        m.drumstone(&board, (0.72, 0.82), color, 0.03);
        z += wide;
    }
    for x in [-0.72, 0.72] {
        slab(m, (x - 0.07, 0.62, -0.38), (0.14, 0.1, 0.76), DARK, 0.04);
        slab(m, (x - 0.08, 0., -0.36), (0.16, 0.08, 0.72), DARK, 0.04);
        for side in [-1., 1.] {
            let foot = vec3(x, 0.06, 0.27 * side);
            leg(
                m,
                foot,
                vec3(x, 0.63, 0.13 * side),
                (0.12, 0.10),
                tone(DARK) * 1.08,
            );
        }
    }
    slab(m, (-0.88, 0.27, -0.04), (1.76, 0.12, 0.08), WOOD, 0.04);
}
fn counter(m: &mut Mason) {
    slab(m, (-1.36, 0., -0.31), (2.72, 0.12, 0.62), DARK, 0.03);
    // Upright boards between posts, and a sill over their feet.
    for i in 0..12 {
        let x = -1.32 + 0.22 * i as f32;
        let by = m.random(-0.012, 0.012);
        slab(
            m,
            (x + 0.004, 0.1, -0.3 + by),
            (0.212, 0.9, 0.6),
            WOOD,
            0.11,
        );
    }
    for x in [-1.4, -0.47, 0.35, 1.28] {
        slab(m, (x, 0., -0.35), (0.12, 0.98, 0.7), DARK, 0.04);
    }
    slab(m, (-1.41, 0.88, -0.36), (2.82, 0.12, 0.72), DARK, 0.03);
    for (z, wide) in [(-0.45, 0.42), (-0.022, 0.472)] {
        slab(m, (-1.5, 1., z), (3., 0.11, wide), EDGE, 0.05);
    }
}
fn bed(m: &mut Mason, dye: Vec3) {
    for (z, tall) in [(-1.08, 0.94), (1.12, 0.6)] {
        for x in [-0.55, 0.55] {
            leg(
                m,
                vec3(x, 0., z),
                vec3(x, tall, z),
                (0.13, 0.11),
                tone(DARK),
            );
            let knob = [(0.05, 0.), (0.075, 0.05), (0.06, 0.11), (0.015, 0.14)];
            pot(m, vec3(x, tall - 0.01, z), 6, &knob, tone(EDGE));
        }
    }
    // Three boards at the head, the middle one higher.
    for (x, tall) in [(-0.5, 0.80), (-0.165, 0.92), (0.17, 0.80)] {
        slab(m, (x, 0.3, -1.11), (0.33, tall - 0.3, 0.07), WOOD, 0.08);
    }
    slab(m, (-0.5, 0.2, 1.09), (1., 0.34, 0.07), WOOD, 0.06);
    for x in [-0.6, 0.5] {
        slab(m, (x, 0.17, -1.04), (0.1, 0.2, 2.12), WOOD, 0.05);
    }
    cushion(
        m,
        vec3(-0.53, 0.28, -1.02),
        vec3(0.53, 0.56, 1.06),
        0.09,
        tone(0xb7a98e),
    );
    // The blanket hangs over the sides and is turned back at the top.
    cushion(
        m,
        vec3(-0.61, 0.26, -0.28),
        vec3(0.61, 0.64, 1.07),
        0.13,
        dye,
    );
    cushion(
        m,
        vec3(-0.615, 0.30, -0.44),
        vec3(0.615, 0.665, -0.2),
        0.10,
        tone(0xc4b596),
    );
    for z in [0.32, 0.62] {
        cushion(
            m,
            vec3(-0.615, 0.4, z),
            vec3(0.615, 0.65, z + 0.1),
            0.05,
            dye * 1.35,
        );
    }
    let puff = m.tint(tone(0xcbbfa6), 0.03);
    cushion(
        m,
        vec3(-0.38, 0.52, -0.95),
        vec3(0.38, 0.74, -0.52),
        0.12,
        puff,
    );
}
/// Boards with gaps on a dark core, and posts at the corners.
pub(super) fn crate_(m: &mut Mason, at: Vec3, size: Vec3) {
    let (h, tall) = (size.xz() / 2., size.y);
    m.block(
        at + vec3(0.05 - h.x, 0.03, 0.05 - h.y),
        at + vec3(h.x - 0.05, tall - 0.05, h.y - 0.05),
        tone(DARK) * 0.45,
    );
    let n = (tall / 0.22).round().max(2.);
    let high = (tall - 0.04) / n;
    for i in 0..n as usize {
        let y = 0.02 + high * i as f32;
        for (x, z) in [(1., 0.), (0., 1.)] {
            for side in [-1., 1.] {
                let color = m.tint(tone(PLANK) * 1.12, 0.10);
                let out = vec2(x, z) * (h - 0.035) * side;
                let long = vec2(z, x) * (h - 0.01) + vec2(x, z) * 0.02;
                let (low, up) = (out - long, out + long);
                m.block(
                    at + vec3(low.x, y + 0.012, low.y),
                    at + vec3(up.x, y + high - 0.012, up.y),
                    color,
                );
            }
        }
    }
    for (x, z) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
        let p = at + vec3(x * (h.x - 0.035), 0., z * (h.y - 0.035));
        slab(
            m,
            (p.x - 0.055, p.y, p.z - 0.055),
            (0.11, tall + 0.01, 0.11),
            DARK,
            0.05,
        );
    }
    let boards = (size.z / 0.2).round();
    let wide = (size.z - 0.04) / boards;
    for i in 0..boards as usize {
        let z = at.z - h.y + 0.02 + wide * i as f32;
        let low = (at.x - h.x + 0.01, at.y + tall - 0.02, z + 0.008);
        slab(m, low, (size.x - 0.02, 0.055, wide - 0.016), PLANK, 0.11);
    }
}
/// With a round lid, straps and a lock.
fn chest(m: &mut Mason) {
    for (y, tall) in [(0., 0.19), (0.195, 0.2)] {
        slab(m, (-0.5, y, -0.29), (1., tall, 0.58), WOOD, 0.08);
    }
    let lid = |out: f32| -> Vec<Vec2> {
        (0..=5)
            .map(|i| Vec2::from_angle(TAU / 2. * i as f32 / 5.))
            .map(|p| vec2(p.x * (0.31 + out), 0.4 + p.y * (0.25 + out)))
            .collect()
    };
    let color = m.tint(tone(WOOD) * 1.06, 0.04);
    bar(m, &lid(0.), (-0.52, 0.52), color);
    slab(m, (-0.53, 0.36, -0.325), (1.06, 0.07, 0.65), DARK, 0.03);
    let iron = tone(IRON) * 1.35;
    for x in [-0.47, -0.05, 0.37] {
        bar(m, &lid(0.022), (x, x + 0.1), iron);
        m.block(vec3(x, 0., -0.31), vec3(x + 0.1, 0.4, 0.31), iron);
    }
    slab(m, (-0.09, 0.3, 0.3), (0.18, 0.2, 0.07), GILT, 0.02);
    m.block(
        vec3(-0.02, 0.35, 0.36),
        vec3(0.02, 0.42, 0.376),
        tone(0x1a1414),
    );
}
/// Glass in an iron cage on a short post. The hat stays small and dark, so the glass shows from above.
fn lantern(m: &mut Mason) {
    let iron = tone(IRON) * 1.2;
    let foot = rectangle(Vec2::splat(-0.17), Vec2::splat(0.17));
    m.drumstone(&foot, (-0.02, 0.13), tone(STONE), 0.05);
    leg(m, Vec3::Y * 0.1, Vec3::Y * 0.42, (0.17, 0.13), tone(DARK));
    pot(
        m,
        Vec3::Y * 0.4,
        6,
        &[(0.10, 0.), (0.20, 0.06), (0.20, 0.09)],
        iron,
    );
    glow(m, Vec3::Y * 0.49, (0.175, 0.235, 0.35), 1.);
    for i in 0..6 {
        let d = Vec2::from_angle(TAU * i as f32 / 6.);
        let (low, top) = (d * 0.185, d * 0.24);
        let (low, top) = (vec3(low.x, 0.48, low.y), vec3(top.x, 0.85, top.y));
        leg(m, low, top, (0.024, 0.024), iron * 0.7);
    }
    let hat = [
        (0.255, 0.835),
        (0.235, 0.87),
        (0.10, 0.96),
        (0.05, 0.98),
        (0.045, 1.03),
        (0.015, 1.07),
    ];
    lathe(m, Vec3::ZERO, 6, &hat, 0., &|row, _| {
        tone(0x4a3226) * if row == 0 { 1.3 } else { 0.95 }
    });
}
pub(super) fn fire(m: &mut Mason, at: Vec3) {
    for i in 0..3 {
        let d = Vec2::from_angle(i as f32 * TAU / 6. + 0.26) * 0.42;
        let d = vec3(d.x, 0., d.y);
        let p = at + Vec3::Y * 0.09;
        m.log(p - d, p + d, 0.08, tone(BARK), tone(PALE));
    }
    for i in 0..3 {
        let d = Vec2::from_angle(i as f32 * TAU / 3. + 0.7);
        let (a, b) = (
            vec3(d.x * 0.36, 0.1, d.y * 0.36),
            vec3(d.x * -0.05, 0.40, d.y * -0.05),
        );
        m.log(at + a, at + b, 0.055, tone(BARK) * 0.55, tone(0xc8562a));
    }
    // Tongues that lean against each other, the hottest in the middle.
    for (x, z, r, tall, lean, color) in [
        (0., 0., 0.17, 0.60, 0.05, FIRE),
        (-0.15, 0.05, 0.12, 0.40, -0.07, 0xff8a34),
        (0.14, 0.08, 0.11, 0.33, 0.08, 0xff8a34),
        (0.03, -0.15, 0.12, 0.46, 0.02, 0xf07a2a),
    ] {
        let foot = at + vec3(x, 0.12, z);
        let mid = foot + vec3(lean * 0.3, tall * 0.35, 0.);
        let tip = foot + vec3(lean, tall, lean * 0.4);
        let (a, b, c) = (
            ring(foot, r * 0.75, 6),
            ring(mid, r, 6),
            ring(tip, 0.015, 6),
        );
        m.solid(&a, &b, tone(color), 1.);
        m.solid(&b, &c, tone(color), 1.);
    }
}
fn hearth(m: &mut Mason) {
    let stone = tone(STONE);
    let block = |m: &mut Mason, (a, b): (f32, f32), (y, top): (f32, f32), deep: f32| {
        let color = m.tint(stone, 0.10);
        let deep = deep + m.random(-0.025, 0.025);
        m.drumstone(
            &rectangle(vec2(a, 0.), vec2(b, deep)),
            (y, top),
            color,
            0.055,
        );
    };
    // Flags before the fire.
    for (a, b) in [(-1.3, -0.52), (-0.51, 0.44), (0.45, 1.3)] {
        let deep = m.random(1.34, 1.4);
        let color = m.tint(stone, 0.07);
        m.drumstone(
            &rectangle(vec2(a, 0.), vec2(b, deep)),
            (0., 0.12),
            color,
            0.03,
        );
    }
    m.block(vec3(-0.75, 0.1, 0.), vec3(0.75, 1.5, 0.12), tone(0x1a1414));
    for side in [-1., 1.] {
        let mut y = 0.1;
        for (i, tall) in [0.44, 0.34, 0.42].into_iter().enumerate() {
            let (a, b) = (0.70 + 0.03 * (i % 2) as f32, 1.22 - 0.03 * i as f32);
            block(
                m,
                ((side * a).min(side * b), (side * a).max(side * b)),
                (y, y + tall),
                0.9,
            );
            y += tall - 0.005;
        }
    }
    // An arch of five stones over the mouth.
    for i in 0..5 {
        let at = |i: usize, r: f32| {
            let d = Vec2::from_angle(TAU / 2. * (0.80 - 0.15 * i as f32 + 0.075));
            vec2(d.x * r, 0.62 + d.y * r * 0.92)
        };
        let shape = [at(i, 0.78), at(i + 1, 0.78), at(i + 1, 1.06), at(i, 1.06)];
        let color = m.tint(stone * if i == 2 { 1.2 } else { 1.04 }, 0.07);
        let front = if i == 2 { 0.95 } else { 0.91 };
        m.boss(&shape, (0.1, front), color, 0.03);
    }
    // One great beam is the shelf over the fire.
    slab(m, (-1.36, 1.5, 0.), (2.72, 0.2, 1.04), EDGE, 0.04);
    // The hood: a moulding, courses that draw in to the wall, steep above, and a collar that ends
    // below the boards of the next floor.
    let pale = stone * vec3(1.16, 1.06, 0.95);
    let round = |x: f32, z: f32| rectangle(vec2(-x, 0.), vec2(x, z));
    m.drumstone(&round(0.86, 0.92), (1.69, 1.81), pale * 1.10, 0.035);
    for (y, sizes) in [
        ((1.81, 2.32), ((0.80, 0.86), (0.56, 0.68))),
        ((2.32, 2.84), ((0.56, 0.68), (0.47, 0.58))),
    ] {
        crate::build::crafts::taper(m, y, sizes, 2, 0.5, pale);
    }
    m.drumstone(&round(0.55, 0.66), (2.82, 2.94), pale * 0.96, 0.03);
    let jug = [
        (0.07, 0.),
        (0.11, 0.09),
        (0.08, 0.19),
        (0.05, 0.22),
        (0.07, 0.27),
    ];
    pot(m, vec3(-1.12, 1.7, 0.6), 8, &jug, tone(TEAL) * 1.2);
    pot(
        m,
        vec3(-0.93, 1.7, 0.78),
        8,
        &[(0.05, 0.), (0.07, 0.1), (0.07, 0.13)],
        tone(0x8a5a3c),
    );
    let dish = [(0.06, 0.), (0.15, 0.03), (0.15, 0.045)];
    pot(m, vec3(1.02, 1.7, 0.62), 9, &dish, tone(LINEN));
    // A kettle on an iron arm.
    let hang = vec3(-0.46, 0., 0.56);
    beam(
        m,
        vec3(-0.72, 1.16, 0.56),
        vec3(-0.3, 1.16, 0.56),
        0.05,
        IRON,
    );
    beam(m, hang + Vec3::Y * 0.86, hang + Vec3::Y * 1.16, 0.03, IRON);
    let kettle = [
        (0.09, 0.),
        (0.17, 0.08),
        (0.16, 0.2),
        (0.12, 0.26),
        (0.13, 0.29),
    ];
    pot(m, hang + Vec3::Y * 0.6, 8, &kettle, tone(IRON) * 1.25);
    fire(m, vec3(0.08, 0.12, 0.5));
}
/// Hangs from y 0.
pub(super) fn banner(m: &mut Mason, color: Vec3) {
    m.log(
        vec3(-0.6, 0.05, 0.06),
        vec3(0.6, 0.05, 0.06),
        0.045,
        tone(DARK),
        tone(GILT),
    );
    let fold = |x: f32, v: f32| 0.075 + 0.028 * (x * 13. + 0.6).sin() * (0.4 + 0.6 * v);
    let at = |u: f32, v: f32| {
        let x = u - 0.5;
        let long = 1.85 - 0.62 * x.abs();
        vec3(x * 0.92, 0.03 - v * long, fold(x, v))
    };
    let paint = |u: f32, v: f32| {
        let edge = !(0.13..0.87).contains(&u);
        let shade = 1. + 0.10 * (u * 13. - 4.).cos();
        if v > 0.88 || (edge && v < 0.9) {
            tone(GILT) * shade * 0.9
        } else {
            color * shade
        }
    };
    cloth(m, (8, 8), Vec3::Z, &at, &paint);
    let mark = (color * 1.7).min(Vec3::ONE);
    for (r, z, color) in [
        (0.27, 0.115, color * 0.6),
        (0.2, 0.125, mark),
        (0.09, 0.135, color * 0.7),
    ] {
        let shape = [(0., -1.35), (1., 0.), (0., 1.35), (-1., 0.)];
        let shape = shape.map(|(x, y)| vec2(x * r, y * r - 0.78));
        m.panel(&shape, (z - 0.012, z), color, 0.);
    }
}
/// Cloth that sags between its poles. Its high side is at z 0, its middle at x 0.
fn awning(m: &mut Mason, (wide, deep): (f32, f32), (low, high): (f32, f32), dye: Dye) {
    let n = (wide / 0.42).round() as usize | 1;
    let k = wide / n as f32;
    let y = |x: f32, v: f32| {
        let across = 1. - (2. * x / wide).powi(2);
        let sag = 0.13 * across * v + 0.12 * (v * TAU / 2.).sin();
        high + (low - high) * v - sag + 0.045
    };
    for i in 0..n {
        let color = if i % 2 == 0 { dye.color() } else { tone(LINEN) };
        let color = m.tint(color, 0.04);
        let x = i as f32 * k - wide / 2.;
        let at = |u: f32, v: f32| vec3(x + u * k, y(x + u * k, v), v * deep);
        cloth(m, (1, 5), Vec3::Y, &at, &|_, v| color * (0.90 + 0.12 * v));
        // Each stripe ends in a round flap.
        let (a, b) = (y(x, 1.), y(x + k, 1.));
        let flap = [
            vec2(x, a),
            vec2(x + 0.03, a - 0.15),
            vec2(x + k * 0.3, a - 0.235),
            vec2(x + k * 0.7, b - 0.235),
            vec2(x + k - 0.03, b - 0.15),
            vec2(x + k, b),
        ];
        m.panel(&flap, (deep - 0.005, deep + 0.022), color * 0.9, 0.);
    }
    m.log(
        vec3(-wide / 2. - 0.12, high, 0.02),
        vec3(wide / 2. + 0.12, high, 0.02),
        0.06,
        tone(DARK),
        tone(PALE),
    );
    let z = deep - 0.1;
    for x in [0.1 - wide / 2., wide / 2. - 0.1] {
        beam(m, vec3(x, 0., z), vec3(x, low, z), 0.13, DARK);
    }
}
/// Boards with a skirt of cloth, goods in open boxes that lean forward, and more on strings.
fn stall(m: &mut Mason, dye: Dye) {
    for x in [-1.4, 0., 1.4] {
        slab(m, (x - 0.06, 0., 0.42), (0.12, 0.84, 0.76), DARK, 0.04);
    }
    for i in 0..13 {
        let x = -1.48 + 0.228 * i as f32;
        slab(m, (x, 0.05, 0.42), (0.22, 0.79, 0.74), PLANK, 0.12);
    }
    for (z, wide) in [(0.306, 0.455), (0.77, 0.51)] {
        slab(m, (-1.594, 0.84, z), (3.186, 0.09, wide), EDGE, 0.05);
    }
    // A cloth hangs over the front, in points.
    let color = dye.color();
    for i in 0..7 {
        let x = -1.4 + 0.4 * i as f32;
        let tone = m.tint(color * if i % 2 == 0 { 1. } else { 0.8 }, 0.03);
        let shape = [
            (x, 0.90),
            (x + 0.4, 0.90),
            (x + 0.4, 0.66),
            (x + 0.2, 0.48),
            (x, 0.66),
        ];
        m.panel(&shape.map(Vec2::from), (1.28, 1.30), tone, 0.);
    }
    let kinds: [&[u32]; 5] = [
        &[0x9c4030, 0x7d8450, 0xb08a4a],
        &[0x8a8f94, 0x6d8088, 0xb0a48a],
        &[0x6f8a48, 0x9c5a30, 0xc2a050],
        &[0xb98a45, 0xc9a566, 0x8a5a34],
        &[0x7a5a90, 0x5a8078, 0xa8794a],
    ];
    let kinds = kinds[dye as usize];
    for (i, color) in kinds.iter().enumerate() {
        let x = -1.5 + 0.86 * i as f32;
        let place = Affine3A::from_translation(vec3(x, 0.94, 0.5)) * Affine3A::from_rotation_x(0.2);
        turned(m, place, |m| {
            slab(m, (0., 0.0, 0.), (0.78, 0.05, 0.68), DARK, 0.04);
            for (low, size) in [
                ((0., 0.0, 0.), (0.78, 0.19, 0.05)),
                ((0., 0.0, 0.63), (0.78, 0.17, 0.05)),
                ((0., 0.0, 0.), (0.05, 0.18, 0.68)),
                ((0.73, 0.0, 0.), (0.05, 0.18, 0.68)),
            ] {
                slab(m, low, size, WOOD, 0.07);
            }
            let r = [0.072, 0.09, 0.062][i];
            goods(
                m,
                (vec2(0.06, 0.06), vec2(0.72, 0.62)),
                0.08,
                r,
                tone(*color),
            );
        });
    }
    bag(m, vec3(1.28, 0.93, 0.62), 0.62, tone(SACKING));
    let jar = [
        (0.08, 0.),
        (0.12, 0.08),
        (0.1, 0.2),
        (0.07, 0.23),
        (0.09, 0.27),
    ];
    pot(m, vec3(1.36, 0.93, 1.05), 8, &jar, tone(kinds[2]) * 0.8);
    let shift = Affine3A::from_translation(vec3(0., 0., -0.58));
    turned(m, shift, |m| awning(m, (3.4, 2.1), (2.1, 2.7), dye));
    for x in [-1.6, 1.6] {
        beam(m, vec3(x, 0., -0.5), vec3(x, 2.7, -0.5), 0.14, DARK);
    }
}
fn cart(m: &mut Mason) {
    for i in 0..5 {
        let z = -0.58 + 0.234 * i as f32;
        slab(m, (-1.1, 0.6, z), (2.2, 0.08, 0.224), PLANK, 0.10);
    }
    for z in [-0.44, 0.36] {
        slab(m, (-1.14, 0.5, z), (2.3, 0.11, 0.08), DARK, 0.04);
    }
    // Rails on stakes that lean outward.
    for side in [-1., 1.] {
        for x in [-0.98, -0.3, 0.4, 1.02] {
            let foot = vec3(x, 0.55, 0.54 * side);
            leg(
                m,
                foot,
                vec3(x, 1.09, 0.565 * side),
                (0.075, 0.06),
                tone(DARK),
            );
        }
        for (y, z, color) in [(0.70, 0.535, WOOD), (0.92, 0.555, EDGE)] {
            let z = z * side - 0.025;
            slab(m, (-1.1, y, z), (2.2, 0.13, 0.05), color, 0.07);
        }
    }
    for y in [0.70, 0.88] {
        slab(m, (1.02, y, -0.56), (0.055, 0.15, 1.12), WOOD, 0.08);
    }
    for z in [-0.4, 0.4] {
        let mid = vec3(-1.75, 0.50, z);
        beam(m, vec3(-1.05, 0.58, z), mid, 0.085, DARK);
        beam(m, mid, vec3(-2.4, 0.36, z * 0.9), 0.075, WOOD);
    }
    beam(
        m,
        vec3(-2.28, 0.4, -0.42),
        vec3(-2.28, 0.4, 0.42),
        0.06,
        DARK,
    );
    m.log(
        vec3(0.1, 0.52, -0.59),
        vec3(0.1, 0.52, 0.59),
        0.055,
        tone(DARK),
        tone(IRON),
    );
    // Beside the body with a gap, so that each wheel stops bodies by itself.
    for z in [-0.70, 0.645] {
        spoked(m, vec3(0.1, 0.55, z), 0.55, 0.06, 7);
    }
    bag(m, vec3(0.72, 0.67, -0.25), 0.8, tone(SACKING));
    bag(m, vec3(0.68, 0.67, 0.28), 0.72, tone(SACKING) * 1.1);
}
fn well(m: &mut Mason) {
    // Three rings of stones, each set over the joints of the last.
    let n = 9;
    for (row, (y, top, out)) in [
        (-0.05, 0.31, 1.04),
        (0.305, 0.59, 1.00),
        (0.585, 0.85, 1.045),
    ]
    .into_iter()
    .enumerate()
    {
        for i in 0..n {
            let a = TAU * (i as f32 + 0.5 * (row % 2) as f32) / n as f32;
            let gap = 0.012;
            let to = |a: f32, r: f32| Vec2::from_angle(a) * r;
            let out = out + m.random(-0.03, 0.02);
            let b = a + TAU / n as f32;
            let ring = [
                to(a + gap * 1.4, 0.74),
                to(b - gap * 1.4, 0.74),
                to(b - gap, out),
                to((a + b) / 2., out * 1.035),
                to(a + gap, out),
            ];
            let color = m.tint(tone(STONE) * if row == 2 { 1.16 } else { 1. }, 0.10);
            m.drumstone(&ring, (y, top), color, 0.05);
        }
    }
    drum(m, vec3(0., 0.3, 0.), (0.8, 0.8, 0.02), tone(0x20304a), 10);
    for x in [-1.05, 1.05] {
        beam(m, vec3(x, 0., 0.), vec3(x, 2.4, 0.), 0.18, WOOD);
        for side in [-1., 1.] {
            beam(m, vec3(x, 1.80, 0.), vec3(x, 2.2, 0.62 * side), 0.09, DARK);
        }
    }
    m.log(
        vec3(-1.0, 1.90, 0.),
        vec3(1.2, 1.90, 0.),
        0.05,
        tone(IRON),
        tone(IRON),
    );
    m.log(
        vec3(-0.62, 1.90, 0.),
        vec3(0.62, 1.90, 0.),
        0.125,
        tone(BARK),
        tone(PALE),
    );
    for i in 0..5 {
        let x = -0.02 + 0.055 * i as f32;
        m.log(
            vec3(x, 1.90, 0.),
            vec3(x + 0.045, 1.90, 0.),
            0.148,
            tone(ROPE),
            tone(ROPE),
        );
    }
    // The crank, over the heads of all who pass, and a bucket half way down.
    beam(m, vec3(1.2, 1.90, 0.), vec3(1.2, 2.10, 0.12), 0.05, IRON);
    beam(m, vec3(1.19, 2.10, 0.12), vec3(1.4, 2.10, 0.12), 0.06, PALE);
    beam(m, vec3(0.1, 1.2, 0.13), vec3(0.1, 1.88, 0.13), 0.035, ROPE);
    let bucket = [(0.13, 0.), (0.175, 0.26), (0.15, 0.26)];
    pot(m, vec3(0.1, 0.92, 0.13), 8, &bucket, tone(WOOD));
    lathe(
        m,
        vec3(0.1, 0.92, 0.13),
        8,
        &[(0.168, 0.15), (0.178, 0.19)],
        0.,
        &|_, _| tone(IRON) * 1.3,
    );
    let wood = tone(COVERS[0].color);
    for side in [-1., 1.] {
        for (row, (a, b)) in [(0., 0.56), (0.48, 1.)].into_iter().enumerate() {
            let n = 7;
            let k = 2.8 / n as f32;
            for i in 0..n {
                let x = -1.4 + k * i as f32 + m.random(-0.02, 0.02);
                // Each row lies on the one below it.
                let at = |v: f32, up: f32| {
                    let sag = 0.05 * (x / 1.4).powi(2);
                    (2.1 + 0.8 * v + up + sag, 0.98 * (1. - v) * side)
                };
                let a = (a + m.random(-0.05, 0.03)).max(-0.05);
                let up = 0.06 * row as f32;
                let ring = |lift: f32| {
                    let ((y, z), (v, w)) = (at(a, lift + up), at(b, lift + up * 0.2));
                    [
                        vec3(x, y, z),
                        vec3(x + k - 0.015, y, z),
                        vec3(x + k - 0.015, v, w),
                        vec3(x, v, w),
                    ]
                };
                let color = m.tint(wood, 0.11);
                m.solid(&ring(0.), &ring(0.075), color, 0.);
            }
        }
        beam(
            m,
            vec3(-1.3, 2.12, 0.86 * side),
            vec3(1.3, 2.12, 0.86 * side),
            0.1,
            DARK,
        );
    }
    let ridge = [
        (-0.13, 2.86),
        (0.13, 2.86),
        (0.12, 2.94),
        (0., 3.02),
        (-0.12, 2.94),
    ];
    bar(m, &ridge.map(Vec2::from), (-1.46, 1.46), wood * 0.72);
}
fn shelf(m: &mut Mason) {
    for x in [-1., 0.9] {
        slab(m, (x, 0., 0.), (0.1, 1.96, 0.38), DARK, 0.05);
    }
    for i in 0..6 {
        let x = -0.93 + 0.31 * i as f32;
        slab(m, (x, 0.05, 0.), (0.304, 1.86, 0.05), DARK, 0.12);
    }
    slab(m, (-1.05, 1.93, -0.0), (2.1, 0.09, 0.44), EDGE, 0.04);
    for i in 0..3 {
        let y = 0.12 + 0.6 * i as f32;
        slab(m, (-0.92, y, 0.03), (1.84, 0.07, 0.36), WOOD, 0.07);
        let y = y + 0.07;
        let mut x = -0.8;
        while x < 0.7 {
            let at = vec3(x + 0.1, y, 0.21);
            match m.random(0., 6.) as usize {
                // Books that lean on each other.
                0 => {
                    for k in 0..4 {
                        let tall = m.random(0.24, 0.34);
                        let color = m.tint(tone([0x7d3f38, 0x3f5570, 0x4d6350, 0x9a7a42][k]), 0.08);
                        let at = vec3(x + 0.066 * k as f32, y, 0.08);
                        m.block(at, at + vec3(0.058, tall, 0.22), color);
                    }
                    x += 0.32;
                }
                1 => {
                    let r = m.random(0.8, 1.05);
                    let jug = [
                        (0.07, 0.),
                        (0.12, 0.1),
                        (0.09, 0.22),
                        (0.05, 0.26),
                        (0.07, 0.3),
                    ];
                    pot(m, at, 7, &jug.map(|(a, b)| (a * r, b * r)), tone(0x8a5a3c));
                    x += 0.33;
                }
                2 => {
                    // Folded cloth.
                    for (k, color) in [0xb3a58c, 0x3f5570, 0x9a7a42].into_iter().enumerate() {
                        let y = y + 0.075 * k as f32;
                        slab(m, (x - 0.03, y, 0.08), (0.3, 0.07, 0.25), color, 0.08);
                    }
                    x += 0.4;
                }
                3 => {
                    let r = m.random(0.1, 0.13);
                    pot(
                        m,
                        at,
                        7,
                        &[(r, 0.), (r * 1.08, 0.2), (r * 0.9, 0.22)],
                        tone(0x6f7d74),
                    );
                    pot(
                        m,
                        at + Vec3::Y * 0.2,
                        7,
                        &[(r * 1.1, 0.), (r, 0.05)],
                        tone(LINEN),
                    );
                    x += 0.32;
                }
                4 => {
                    let bowl = [(0.07, 0.), (0.14, 0.09), (0.12, 0.09)];
                    for k in 0..3 {
                        pot(m, at + Vec3::Y * 0.045 * k as f32, 8, &bowl, tone(0x5a6478));
                    }
                    x += 0.35;
                }
                _ => {
                    let flask = [(0.06, 0.), (0.085, 0.06), (0.03, 0.15), (0.03, 0.22)];
                    for k in 0..2 {
                        let at = at + vec3(0.17 * k as f32 - 0.03, 0., 0.);
                        pot(m, at, 6, &flask, tone([0x5a7d74, 0x8a7046][k]));
                    }
                    x += 0.38;
                }
            }
        }
    }
}

/// A rail along x, with its middle at z 0. A fence stops people by its mesh, so it is not stouter
/// than 13 cm.
pub fn rail(m: &mut Mason, length: f32, stout: f32) {
    let n = (length / 1.5).ceil().max(1.);
    for i in 0..=n as usize {
        let x = (i as f32 / n * length).clamp(0.05, length - 0.05);
        let half = 0.065 + stout / 2.;
        let size = (2. * half, 1.02 + stout, 2. * half);
        slab(m, (x - half, 0., -half), size, WOOD, 0.06);
    }
    slab(m, (0., 0.46, -0.045), (length, 0.13, 0.09), WOOD, 0.06);
    let half = 0.065 + stout;
    slab(m, (0., 0.9, -half), (length, 0.12, 2. * half), EDGE, 0.05);
}
pub fn post(m: &mut Mason, height: f32) {
    let color = m.tint(tone(DARK), 0.05);
    let square = |half: f32| rectangle(Vec2::splat(-half), Vec2::splat(half));
    m.drumstone(&square(0.24), (-0.1, 0.34), tone(STONE), 0.07);
    m.column(&square(0.155), (0.2, height), color, 0.);
    // The head spreads under its load.
    if height > 2. {
        let ring = |half: f32, y: f32| square(half).iter().map(|p| vec3(p.x, y, p.y)).collect();
        let (low, high): (Vec<Vec3>, Vec<Vec3>) = (ring(0.16, height - 0.62), ring(0.27, height));
        m.solid(&low, &high, color * 0.94, 0.);
    }
}
/// Lies along x with its top at the start of the next storey.
pub fn plate(m: &mut Mason, length: f32) {
    slab(
        m,
        (-0.17, -0.26, -0.15),
        (length + 0.34, 0.3, 0.3),
        DARK,
        0.05,
    );
}
/// Up along x from the origin: two cells long, one storey high.
pub fn stairs(m: &mut Mason, kind: u8) {
    let (name, color, by, _) = FLOORS[usize::from(kind)];
    match name {
        "slab" => return broad(m, tone(color)),
        "oak" => return closed(m),
        _ => {}
    }
    let open = name == "plank";
    let (n, wide, run) = (10, 0.8, 4.);
    let (tread, rise) = (run / n as f32, STOREY / n as f32);
    for i in 0..n {
        let top = (i + 1) as f32 * rise;
        let x = i as f32 * tread;
        let low = if open { top - 0.1 } else { 0. };
        slab(
            m,
            (x, low, -wide),
            (tread + 0.04, top - low, 2. * wide),
            color,
            by,
        );
    }
    // The nosing of each step is worn pale.
    for i in 0..n {
        let (x, top) = (i as f32 * tread, (i + 1) as f32 * rise);
        let low = vec3(x - 0.035, top - 0.07, -wide + 0.03);
        let color = m.tint(tone(color) * 1.3, by * 0.5);
        m.block(low, low + vec3(0.09, 0.08, 2. * wide - 0.06), color);
    }
    if open {
        for z in [-wide, wide] {
            beam(
                m,
                vec3(-0.05, 0.02, z),
                vec3(run, STOREY - 0.12, z),
                0.16,
                DARK,
            );
        }
    }
}
/// Fills its cells from side to side, so that several beside each other are one flight without a
/// joint. Deep steps with a round pale edge over a dark riser. It has no sides: walls stand there.
fn broad(m: &mut Mason, color: Vec3) {
    let n = 8;
    let (tread, rise) = (4. / n as f32, STOREY / n as f32);
    for i in 0..n {
        let (x, top) = (i as f32 * tread, (i + 1) as f32 * rise);
        let end = x + tread;
        // Two blocks side by side in each step, close together, of different tone.
        let joint = [-0.35, 0.3, 0.62, -0.6, 0.05, 0.5, -0.2, -0.7][i];
        let seam = color * 0.74;
        let (left, right) = (m.tint(color, 0.13), m.tint(color, 0.13));
        for (from, to, shade) in [
            (-1., joint, left),
            (joint, joint + 0.022, seam),
            (joint + 0.022, 1., right),
        ] {
            let mut across = |a: (f32, f32), b: (f32, f32), by: f32| {
                let at = |p: (f32, f32), z: f32| vec3(p.0, p.1, z);
                let inside = vec3(x + 0.3, top - 1., 0.);
                let points = [at(a, from), at(a, to), at(b, to), at(b, from)];
                m.face(&points, inside, shade * by, 0.);
            };
            across((x + 0.05, top - rise - 0.01), (x + 0.05, top - 0.13), 0.66);
            across((x + 0.05, top - 0.13), (x - 0.03, top - 0.11), 0.6);
            across((x - 0.03, top - 0.11), (x - 0.02, top - 0.04), 0.96);
            across((x - 0.02, top - 0.04), (x + 0.05, top), 1.14);
            across((x + 0.05, top), (end + 0.05, top), 1.04);
        }
    }
}
/// Boards without a gap between them, strings at both sides and a rail over each.
fn closed(m: &mut Mason) {
    let (n, wide) = (10, 0.95);
    let (tread, rise) = (4. / n as f32, STOREY / n as f32);
    let oak = tone(0x8c623c);
    for i in 0..n {
        let (x, top) = (i as f32 * tread, (i + 1) as f32 * rise);
        let back = vec3(x + 0.02, top - rise - 0.02, -wide);
        m.block(back, vec3(x + 0.06, top - 0.05, wide), oak * 0.55);
        let color = m.tint(oak, 0.06);
        m.block(
            vec3(x - 0.03, top - 0.06, -wide),
            vec3(x + tread + 0.05, top, wide),
            color * 1.1,
        );
    }
    for z in [-wide + 0.02, wide - 0.02] {
        beam(
            m,
            vec3(-0.05, 0.02, z),
            vec3(4., STOREY - 0.05, z),
            0.24,
            DARK,
        );
        beam(
            m,
            vec3(0.05, 1.12, z),
            vec3(4.02, STOREY + 1.02, z),
            0.12,
            EDGE,
        );
        for i in 0..4 {
            let x = 0.1 + 1.27 * i as f32;
            let y = x * STOREY / 4.;
            beam(m, vec3(x, y, z), vec3(x, y + 1.06, z), 0.1, WOOD);
        }
    }
}
/// Half as wide as a cell, less a little.
pub const CHIMNEY: f32 = 0.9;
/// How far a chimney over the roof leans at this height.
pub fn lean(y: f32, tall: f32) -> Vec2 {
    vec2(0.10, -0.04) * y * (0.4 + 0.6 * y / tall)
}
/// How far below its top a chimney is still wide. The roof meets it under this.
const SHOULDER: f32 = 1.15;
pub fn chimney(m: &mut Mason, courses: u8, flue: Flue) {
    m.reseed(u32::from(courses));
    let half = CHIMNEY / 2.;
    let square = |half: Vec2, at: Vec2| {
        rectangle(-half, half)
            .into_iter()
            .map(|p| p + at)
            .collect::<Vec<_>>()
    };
    if flue == Flue::Inner {
        for i in 0..courses {
            let y = f32::from(i) * COURSE;
            let color = m.tint(tone(STONE), 0.07);
            let ring = square(Vec2::splat(half), Vec2::ZERO);
            m.drumstone(&ring, (y, y + COURSE - 0.004), color, 0.05);
        }
        return;
    }
    // Over the roof it is fat, narrows, leans, and carries a crown.
    let tall = f32::from(courses) * COURSE;
    let lean = |y: f32| lean(y, tall);
    let mark = m.mark();
    let (color, by, row) = match flue {
        Flue::Brick => (0x8a5544, 0.10, (0.20, 0.24)),
        Flue::Plain => (0xa08c72, 0.02, (0.5, 0.7)),
        Flue::Forge => (0x625f5f, 0.07, (0.5, 0.7)),
        Flue::Noble => (0x85837f, 0.04, (0.46, 0.5)),
        _ => (STONE, 0.08, (0.44, 0.66)),
    };
    let shoulder = tall - SHOULDER;
    // Its half width at a height.
    let size = |y: f32| match flue {
        Flue::Forge => vec2(0.68, 0.68) * (1. - 0.05 * y / tall),
        Flue::Noble if y > shoulder => vec2(0.62, 0.40),
        Flue::Brick if y > shoulder => vec2(0.44, 0.44),
        Flue::Plain => Vec2::splat(0.60 - 0.22 * ((y - shoulder + 0.3) / 1.2).clamp(0., 1.)),
        Flue::Noble | Flue::Brick => Vec2::splat(0.60),
        _ => Vec2::splat(0.66 - 0.17 * (y / tall)),
    };
    // Where the crown starts.
    let end = match flue {
        Flue::Noble => shoulder + 0.36,
        Flue::Forge => tall - 0.35,
        _ => tall,
    };
    let (mut y, mut number) = (0., 0);
    while y < end - 0.01 {
        let mut to = y + m.random(row.0, row.1);
        if flue != Flue::Field && flue != Flue::Pots && y < shoulder && to > shoulder - 0.12 {
            to = shoulder;
        }
        if end - to < row.0 * 0.6 {
            to = end;
        }
        let wide = size(y + 0.01);
        if flue == Flue::Plain {
            let color = m.tint(tone(color), by);
            let ring = |y: f32| {
                let r = size(y).x * 1.06;
                (0..8)
                    .map(|i| lean(y) + Vec2::from_angle(TAU * (i as f32 + 0.5) / 8.) * r)
                    .map(|p| vec3(p.x, y, p.y))
                    .collect::<Vec<_>>()
            };
            m.solid(&ring(y), &ring(to), color, 0.);
            (y, number) = (to, number + 1);
            continue;
        }
        let odd = number % 2 == 0;
        let rough = if flue == Flue::Brick { 0.008 } else { 0.03 };
        // Two stones side by side, turned from row to row.
        let share = m.random(-0.22, 0.22);
        for (a, b) in [(-1., share), (share, 1.)] {
            let out = m.random(-rough, rough);
            let (long, deep) = if odd {
                (wide.x, wide.y)
            } else {
                (wide.y, wide.x)
            };
            let (a, b, deep) = (long * a + 0.006, long * b - 0.006, deep + out);
            let ring = if odd {
                rectangle(vec2(a, -deep), vec2(b, deep))
            } else {
                rectangle(vec2(-deep, a), vec2(deep, b))
            };
            let ring: Vec<Vec2> = ring.into_iter().map(|p| p + lean(y)).collect();
            let color = m.tint(tone(color) * 1.04, by);
            let cut = if flue == Flue::Brick { 0.025 } else { 0.07 };
            m.drumstone(&ring, (y - 0.03, to), color, cut);
        }
        (y, number) = (to, number + 1);
    }
    let at = lean(end);
    let ledge = |m: &mut Mason, (low, high): (f32, f32), wide: Vec2, color: u32| {
        let color = m.tint(tone(color), 0.03);
        m.drumstone(&square(wide, at), (low, high), color, 0.06);
    };
    let dark = tone(0x17151a);
    let pot = |m: &mut Mason, foot: Vec3, r: f32, high: f32, color: Vec3| {
        drum(m, foot, (r, r * 0.78, high), color, 8);
        let rim = foot + Vec3::Y * high;
        drum(m, rim, (r * 0.95, r * 1.04, 0.09), color * 0.8, 8);
        drum(m, rim + Vec3::Y * 0.06, (r * 0.64, r * 0.64, 0.04), dark, 8);
    };
    let sooty = end + 0.4;
    match flue {
        Flue::Inner => {}
        Flue::Pots => {
            ledge(m, (end, end + 0.24), Vec2::splat(0.72), TRIM);
            ledge(m, (end + 0.24, end + 0.40), Vec2::splat(0.58), TRIM);
        }
        Flue::Field => {
            // Four stones carry a slab, and smoke comes out between them.
            ledge(m, (end, end + 0.12), Vec2::splat(0.58), STONE);
            m.column(&square(Vec2::splat(0.34), at), (end, end + 0.14), dark, 0.);
            for (x, z) in [(-0.36, -0.36), (0.36, -0.36), (0.36, 0.36), (-0.36, 0.36)] {
                let color = m.tint(tone(STONE), 0.08);
                let high = end + 0.42;
                let ring = square(Vec2::splat(0.13), at + vec2(x, z));
                m.drumstone(&ring, (end + 0.10, high), color, 0.04);
            }
            let color = m.tint(tone(STONE) * 1.18, 0.03);
            let slab = [
                (-0.74, -0.52),
                (-0.40, -0.70),
                (0.52, -0.64),
                (0.72, -0.10),
                (0.60, 0.58),
                (-0.30, 0.68),
                (-0.70, 0.36),
            ]
            .map(|(x, z)| at + vec2(x, z));
            m.drumstone(&slab, (end + 0.41, end + 0.57), color, 0.05);
        }
        Flue::Brick => {
            ledge(
                m,
                (shoulder - 0.02, shoulder + 0.12),
                Vec2::splat(0.64),
                TRIM,
            );
            for (i, wide) in [0.50, 0.57, 0.52].into_iter().enumerate() {
                let y = end + 0.13 * i as f32;
                ledge(m, (y, y + 0.126), Vec2::splat(wide), 0x7a4b3d);
            }
            pot(m, vec3(at.x, end + 0.37, at.y), 0.25, 0.42, tone(0xa0674c));
        }
        Flue::Plain => {
            let foot = |y: f32| vec3(at.x, end + y, at.y);
            drum(m, foot(-0.02), (0.50, 0.46, 0.16), tone(color) * 1.14, 8);
            drum(m, foot(0.14), (0.30, 0.30, 0.02), dark, 8);
            // Two bent tiles lean on each other over the hole.
            for side in [-1., 1.] {
                let shape = [
                    vec2(side * 0.42, 0.12),
                    vec2(side * 0.36, 0.12),
                    vec2(-side * 0.02, 0.50),
                    vec2(side * 0.02, 0.58),
                ];
                let ring = |z: f32| {
                    let z = z + 0.012 * side;
                    shape.map(|p| foot(0.) + vec3(p.x, p.y, z)).to_vec()
                };
                m.solid(&ring(-0.36), &ring(0.36), tone(0x8c5a45), 0.);
            }
        }
        Flue::Forge => {
            for y in [shoulder - 0.1, end - 0.22] {
                let wide = size(y) + 0.045;
                let ring = square(wide, lean(y));
                m.column(&ring, (y, y + 0.13), tone(IRON) * 1.3, 0.);
            }
            ledge(m, (end, end + 0.2), Vec2::splat(0.80), TRIM);
            m.column(
                &square(Vec2::splat(0.52), at),
                (end + 0.1, end + 0.215),
                dark,
                0.,
            );
            // Embers light the hood from below.
            let coal = square(Vec2::splat(0.36), at);
            let ring = |y: f32| coal.iter().map(|p| vec3(p.x, y, p.y)).collect::<Vec<_>>();
            m.solid(&ring(end + 0.2), &ring(end + 0.24), tone(0xd8622a), 0.35);
            for (x, z) in [(-0.6, -0.6), (0.6, -0.6), (0.6, 0.6), (-0.6, 0.6)] {
                let p = vec3(at.x + x, end + 0.18, at.y + z);
                m.block(
                    p - vec3(0.05, 0., 0.05),
                    p + vec3(0.05, 0.46, 0.05),
                    tone(IRON),
                );
            }
            let ring = |r: f32, y: f32| {
                square(Vec2::splat(r), at)
                    .into_iter()
                    .map(|p| vec3(p.x, end + y, p.y))
                    .collect::<Vec<_>>()
            };
            m.solid(&ring(0.86, 0.58), &ring(0.84, 0.68), tone(IRON) * 1.3, 0.);
            m.solid(&ring(0.78, 0.68), &ring(0.26, 1.16), tone(IRON) * 1.55, 0.);
            m.solid(&ring(0.30, 1.16), &ring(0.30, 1.26), tone(IRON) * 1.2, 0.);
        }
        Flue::Noble => {
            ledge(
                m,
                (shoulder - 0.02, shoulder + 0.10),
                Vec2::splat(0.68),
                TRIM,
            );
            ledge(m, (end, end + 0.14), vec2(0.72, 0.48), TRIM);
            for (x, high) in [(-0.42, 0.86), (0., 1.02), (0.42, 0.86)] {
                let foot = vec3(at.x + x, end + 0.13, at.y);
                let color = m.tint(tone(color), 0.05);
                drum(m, foot, (0.19, 0.17, high), color, 8);
                drum(
                    m,
                    foot + Vec3::Y * (high * 0.5),
                    (0.21, 0.21, 0.08),
                    tone(TRIM),
                    8,
                );
                let rim = foot + Vec3::Y * high;
                drum(m, rim, (0.20, 0.25, 0.13), tone(TRIM), 8);
                drum(m, rim + Vec3::Y * 0.10, (0.13, 0.13, 0.04), dark, 8);
            }
        }
    }
    m.wash(mark, |v| {
        let soot = ((v.y - sooty + 1.3) / 1.3).clamp(0., 1.);
        Vec3::ONE.lerp(vec3(0.60, 0.57, 0.56), soot * soot)
    });
    if flue == Flue::Pots {
        for (x, z, high) in [(-0.25, 0.08, 0.46), (0.25, -0.1, 0.32)] {
            let foot = vec3(at.x + x, sooty - 0.02, at.y + z);
            pot(m, foot, 0.22, high, tone(0x8a5a44));
        }
    }
}
