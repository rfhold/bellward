//! Furniture, lights, cloth and yard things, and the timber parts that a plan adds by itself.
//!
//! A prop stands on y 0. Things that belong against a wall have their back toward -z.
use super::{
    COURSE, STOREY,
    crafts::Craft,
    material::*,
    shape::*,
    yard::{Plant, slate},
};
use glam::{Affine3A, Vec2, Vec3, vec2, vec3};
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
    Rug(Dye),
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
        let dye = match dye {
            "red" => Dye::Red,
            "blue" => Dye::Blue,
            "green" => Dye::Green,
            "gold" => Dye::Gold,
            "violet" => Dye::Violet,
            _ => return None,
        };
        Some(match name {
            "bed" => Bed(dye),
            "rug" => Rug(dye),
            "banner" => Banner(dye),
            "flag" => Flag(dye),
            "awning" => Awning(dye),
            "stall" => Stall(dye),
            "drape" => Kind::Craft(Craft::Drape(dye)),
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
    /// Its light is seen from outside, even in a room.
    pub fn shines(self) -> bool {
        self == Kind::Craft(Craft::Crystal)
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
            Table => {
                for i in 0..2 {
                    let z = -0.45 + 0.45 * i as f32;
                    slab(m, (-1., 0.72, z), (2., 0.1, 0.435), WOOD, 0.07);
                }
                for x in [-0.79, 0.65] {
                    slab(m, (x, 0., -0.37), (0.14, 0.72, 0.74), DARK, 0.05);
                }
            }
            Bench => {
                slab(m, (-0.9, 0.38, -0.17), (1.8, 0.09, 0.34), WOOD, 0.08);
                for x in [-0.71, 0.59] {
                    slab(m, (x, 0., -0.13), (0.12, 0.38, 0.26), DARK, 0.05);
                }
            }
            Chair => {
                slab(m, (-0.24, 0.4, -0.24), (0.48, 0.08, 0.48), WOOD, 0.08);
                slab(m, (-0.24, 0.48, -0.26), (0.48, 0.6, 0.08), WOOD, 0.08);
                for (x, z) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
                    let p = (0.18 * x - 0.04, 0., 0.18 * z - 0.04);
                    slab(m, p, (0.08, 0.4, 0.08), DARK, 0.05);
                }
            }
            Stool => drum(m, Vec3::ZERO, (0.2, 0.18, 0.5), tone(DARK), 7),
            Counter => {
                slab(m, (-1.4, 0., -0.35), (2.8, 1.02, 0.7), WOOD, 0.05);
                slab(m, (-1.5, 1.02, -0.45), (3., 0.09, 0.9), PLANK, 0.05);
            }
            Shelf => shelf(m),
            Bed(dye) => {
                slab(m, (-0.6, 0.15, -1.), (1.2, 0.25, 2.1), WOOD, 0.05);
                slab(m, (-0.55, 0.4, -0.98), (1.1, 0.16, 2.), 0xb7a98e, 0.02);
                let color = dye.color();
                m.block(vec3(-0.58, 0.44, -0.3), vec3(0.58, 0.61, 1.06), color);
                slab(m, (-0.35, 0.55, -0.9), (0.7, 0.14, 0.36), 0xcbbfa6, 0.02);
                slab(m, (-0.6, 0., -1.1), (1.2, 1., 0.1), DARK, 0.05);
                slab(m, (-0.6, 0., 1.1), (1.2, 0.6, 0.1), DARK, 0.05);
            }
            Barrel => {
                let wood = tone(WOOD);
                drum(m, Vec3::ZERO, (0.30, 0.37, 0.28), wood, 10);
                drum(m, vec3(0., 0.28, 0.), (0.38, 0.38, 0.3), wood, 10);
                drum(m, vec3(0., 0.58, 0.), (0.37, 0.30, 0.28), wood, 10);
                for y in [0.24, 0.56] {
                    drum(m, vec3(0., y, 0.), (0.39, 0.39, 0.08), tone(IRON), 10);
                }
            }
            Crate => {
                slab(m, (-0.4, 0.02, -0.4), (0.8, 0.66, 0.8), PLANK, 0.06);
                for y in [0., 0.58] {
                    slab(m, (-0.43, y, -0.43), (0.86, 0.1, 0.86), DARK, 0.05);
                }
                slab(m, (-0.36, 0.6, -0.36), (0.72, 0.1, 0.72), PLANK, 0.06);
            }
            Sack => sack(m, Vec3::ZERO),
            Chest => {
                slab(m, (-0.5, 0., -0.3), (1., 0.42, 0.6), WOOD, 0.06);
                slab(m, (-0.52, 0.42, -0.32), (1.04, 0.22, 0.64), DARK, 0.05);
                for x in [-0.37, 0.27] {
                    slab(m, (x, 0., -0.34), (0.1, 0.66, 0.68), IRON, 0.02);
                }
            }
            Rug(dye) => {
                let color = dye.color();
                m.block(vec3(-0.8, 0., -1.3), vec3(0.8, 0.03, 1.3), color * 0.85);
                let inner = (color * 1.2).min(Vec3::ONE);
                m.block(vec3(-0.62, 0.03, -1.12), vec3(0.62, 0.04, 1.12), inner);
            }
            Candle => {
                drum(m, Vec3::ZERO, (0.11, 0.11, 0.05), tone(IRON), 6);
                glow(m, vec3(0., 0.05, 0.), (0.07, 0.05, 0.2), 1.);
            }
            Lantern => {
                drum(m, Vec3::ZERO, (0.24, 0.17, 0.5), tone(0x5a3a2a), 6);
                glow(m, vec3(0., 0.5, 0.), (0.2, 0.2, 0.3), 1.);
                let roof = tone(0x4a3226);
                drum(m, vec3(0., 0.8, 0.), (0.27, 0.05, 0.25), roof, 6);
            }
            Hearth => hearth(m),
            Campfire => {
                for i in 0..8 {
                    let p = Vec2::from_angle(i as f32 * TAU / 8.) * 0.62;
                    drum(m, vec3(p.x, 0., p.y), (0.17, 0.12, 0.18), tone(STONE), 6);
                }
                fire(m, Vec3::ZERO);
            }
            Banner(dye) => banner(m, dye.color()),
            Flag(dye) => {
                slab(m, (-0.045, 0., -0.045), (0.09, 2.6, 0.09), DARK, 0.02);
                let ring = |a: f32, b: f32| {
                    [
                        (0.05, a, 0.),
                        (1.3, b, -0.25),
                        (1.3, b, -0.22),
                        (0.05, a, 0.03),
                    ]
                    .map(|(x, y, z)| vec3(x, y, z))
                };
                m.solid(&ring(1.6, 1.75), &ring(2.5, 2.35), dye.color(), 0.);
            }
            Awning(dye) => awning(m, (3., 1.6), (2.1, 2.7), dye),
            Stall(dye) => stall(m, dye),
            Cart => cart(m),
            Well => well(m),
            Fence => rail(m, 2.),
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
                drum(m, Vec3::ZERO, (0.26, 0.24, 0.5), tone(DARK), 7);
                slab(m, (-0.12, 0.5, -0.1), (0.24, 0.14, 0.2), IRON, 0.02);
                slab(m, (-0.38, 0.62, -0.14), (0.76, 0.17, 0.28), IRON, 0.02);
            }
        }
    }
}

pub(super) type Triple = (f32, f32, f32);
/// A box from its low corner and its size.
pub(super) fn slab(m: &mut Mason, low: Triple, size: Triple, color: u32, by: f32) {
    let low = Vec3::from(low);
    let color = m.tint(tone(color), by);
    m.block(low, low + Vec3::from(size), color);
}
pub(super) fn ring(at: Vec3, radius: f32, n: usize) -> Vec<Vec3> {
    (0..n)
        .map(|i| {
            let p = Vec2::from_angle(TAU * (i as f32 + 0.5) / n as f32) * radius;
            at + vec3(p.x, 0., p.y)
        })
        .collect()
}
/// A standing drum: radius below, radius above, height.
pub(super) fn drum(m: &mut Mason, at: Vec3, (low, high, tall): Triple, color: Vec3, n: usize) {
    let color = m.tint(color, 0.04);
    let top = ring(at + Vec3::Y * tall, high, n);
    m.solid(&ring(at, low, n), &top, color, 0.);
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
    m.solid(&end(a), &end(b), color, 0.);
}
pub(super) fn turned(m: &mut Mason, by: Affine3A, build: impl FnOnce(&mut Mason)) {
    let old = m.place;
    m.place *= by;
    build(m);
    m.place = old;
}
pub(super) fn sack(m: &mut Mason, at: Vec3) {
    let cloth = tone(0x8f7a5c);
    drum(m, at, (0.28, 0.2, 0.42), cloth, 7);
    drum(m, at + Vec3::Y * 0.42, (0.1, 0.15, 0.12), cloth, 6);
}
fn shelf(m: &mut Mason) {
    for x in [-1., 0.9] {
        slab(m, (x, 0., 0.), (0.1, 2., 0.4), DARK, 0.05);
    }
    slab(m, (-0.95, 0., 0.), (1.9, 1.95, 0.05), DARK, 0.05);
    for i in 0..4 {
        let y = (0.15 + 0.6 * i as f32).min(1.92);
        slab(m, (-1., y, 0.), (2., 0.07, 0.4), WOOD, 0.08);
        let mut x = -0.75;
        while i < 3 && x < 0.75 {
            let s = m.random(0.18, 0.3);
            let pots = [0x8a5a3c, 0x6f7d74, 0x9a8a6a, 0x5a6478];
            let color = tone(pots[m.random(0., 3.99) as usize]);
            let at = vec3(x, y + 0.07, 0.22);
            drum(m, at, (s * 0.45, s * 0.38, s), color, 7);
            x += m.random(0.35, 0.6);
        }
    }
}
pub(super) fn fire(m: &mut Mason, at: Vec3) {
    for i in 0..3 {
        let d = Vec2::from_angle(i as f32 * TAU / 6. + 0.26) * 0.42;
        let d = vec3(d.x, 0., d.y);
        let p = at + Vec3::Y * 0.11;
        m.log(p - d, p + d, 0.09, tone(BARK), tone(PALE));
    }
    glow(m, at + Vec3::Y * 0.12, (0.26, 0.03, 0.5), 1.);
}
fn hearth(m: &mut Mason) {
    let stone = tone(STONE);
    for x in [-1.2, 0.7] {
        for i in 0..3 {
            let color = m.tint(stone, 0.08);
            let y = 0.5 * i as f32;
            m.rough(vec3(x, y, 0.), vec3(x + 0.5, y + 0.49, 0.9), color, 0.015);
        }
    }
    slab(m, (-0.7, 0., 0.), (1.4, 1.5, 0.12), 0x1a1414, 0.02);
    slab(m, (-1.3, 0., 0.), (2.6, 0.12, 1.4), STONE, 0.04);
    slab(m, (-1.3, 1.5, 0.), (2.6, 0.3, 1.), STONE, 0.04);
    for i in 0..3 {
        let half = 0.77 - 0.1 * i as f32;
        let color = m.tint(stone, 0.07);
        let y = 1.8 + 0.4 * i as f32;
        m.rough(vec3(-half, y, 0.), vec3(half, y + 0.39, 0.75), color, 0.012);
    }
    fire(m, vec3(0., 0.12, 0.5));
}
/// Hangs from y 0.
pub(super) fn banner(m: &mut Mason, color: Vec3) {
    slab(m, (-0.55, 0., 0.), (1.1, 0.09, 0.1), DARK, 0.04);
    let tail = |z: f32| [(-0.45, -1.5), (0., -1.85), (0.45, -1.5)].map(|(x, y)| vec3(x, y, z));
    let head = |z: f32| [(-0.45, 0.), (0., 0.), (0.45, 0.)].map(|(x, y)| vec3(x, y, z));
    let loops = |f: &dyn Fn(f32) -> [Vec3; 3]| {
        let mut out = f(0.03).to_vec();
        out.extend(f(0.07).into_iter().rev());
        out
    };
    m.solid(&loops(&tail), &loops(&head), color, 0.);
    let mark = (color * 1.4).min(Vec3::ONE);
    m.block(vec3(-0.2, -1.05, 0.06), vec3(0.2, -0.45, 0.09), mark);
}
/// Its high side is at z 0, its middle at x 0.
fn awning(m: &mut Mason, (wide, deep): (f32, f32), (low, high): (f32, f32), dye: Dye) {
    let n = (wide / 0.5).round() as usize;
    let k = wide / n as f32;
    for i in 0..n {
        let cloth = if i % 2 == 1 {
            dye.color()
        } else {
            tone(0xb3a58c)
        };
        let color = m.tint(cloth, 0.03);
        let x = i as f32 * k - wide / 2.;
        let ring = |up: f32| {
            [
                (x, low, deep),
                (x + k, low, deep),
                (x + k, high, 0.),
                (x, high, 0.),
            ]
            .map(|(x, y, z)| vec3(x, y + up, z))
        };
        m.solid(&ring(0.), &ring(0.05), color, 0.);
        let hem = vec3(x, low - 0.24, deep);
        m.block(hem, hem + vec3(k, 0.27, 0.03), color * 0.94);
    }
    for x in [0.1 - wide / 2., wide / 2. - 0.1] {
        beam(
            m,
            vec3(x, 0., deep - 0.08),
            vec3(x, low, deep - 0.08),
            0.14,
            DARK,
        );
    }
}
fn stall(m: &mut Mason, dye: Dye) {
    slab(m, (-1.5, 0., 0.4), (3., 0.85, 0.8), PLANK, 0.06);
    slab(m, (-1.6, 0.85, 0.3), (3.2, 0.08, 1.), WOOD, 0.06);
    for i in 0..5 {
        let at = vec3(-1.1 + 0.55 * i as f32, 0.93, 0.85);
        if i % 3 == 1 {
            sack(m, at);
        } else {
            let color = tone([0x8d4a35, 0x7d8450, 0xb08a4a][i % 3]);
            drum(m, at, (0.2, 0.24, 0.22), color, 7);
        }
    }
    let shift = Affine3A::from_translation(vec3(0., 0., -0.6));
    turned(m, shift, |m| awning(m, (3.4, 2.1), (2.1, 2.7), dye));
    for x in [-1.6, 1.6] {
        beam(m, vec3(x, 0., -0.5), vec3(x, 2.7, -0.5), 0.14, DARK);
    }
}
fn cart(m: &mut Mason) {
    slab(m, (-1.1, 0.6, -0.6), (2.2, 0.1, 1.2), PLANK, 0.05);
    for z in [-0.6, 0.52] {
        slab(m, (-1.1, 0.7, z), (2.2, 0.4, 0.08), WOOD, 0.07);
    }
    slab(m, (1.02, 0.7, -0.6), (0.08, 0.4, 1.2), WOOD, 0.07);
    for z in [-0.4, 0.4] {
        beam(m, vec3(-1.1, 0.62, z), vec3(-2.4, 0.3, z), 0.09, DARK);
    }
    for z in [-0.72, 0.64] {
        let wheel = |z: f32| -> Vec<Vec3> {
            (0..10)
                .map(|i| {
                    let p = Vec2::from_angle(TAU * i as f32 / 10.) * 0.55;
                    vec3(0.1 + p.x, 0.55 + p.y, z)
                })
                .collect()
        };
        m.solid(&wheel(z), &wheel(z + 0.09), tone(DARK), 0.);
    }
}
fn well(m: &mut Mason) {
    for i in 0..10 {
        let turn = Affine3A::from_rotation_y(TAU * i as f32 / 10.);
        turned(m, turn, |m| {
            for y in [0., 0.42] {
                let color = m.tint(tone(STONE), 0.09);
                let low = vec3(0.72, y, -0.28);
                m.rough(low, low + vec3(0.36, 0.41, 0.56), color, 0.015);
            }
        });
    }
    drum(m, vec3(0., 0.3, 0.), (0.8, 0.8, 0.02), tone(0x20304a), 10);
    for x in [-1.05, 1.05] {
        beam(m, vec3(x, 0., 0.), vec3(x, 2.4, 0.), 0.18, WOOD);
    }
    m.log(
        vec3(-1.05, 1.9, 0.),
        vec3(1.05, 1.9, 0.),
        0.1,
        tone(BARK),
        tone(PALE),
    );
    let eave = 0.95;
    for side in [-1., 1.] {
        for i in 0..4 {
            let x = -1.4 + 0.7 * i as f32;
            let ring = |up: f32| {
                [
                    vec3(x, 2.1 + up, eave * side),
                    vec3(x + 0.69, 2.1 + up, eave * side),
                    vec3(x + 0.69, 2.85 + up, 0.),
                    vec3(x, 2.85 + up, 0.),
                ]
            };
            let color = m.tint(tone(COVERS[0].color), 0.08);
            m.solid(&ring(0.), &ring(0.1), color, 0.);
        }
    }
}

/// A rail along x, with its middle at z 0.
pub fn rail(m: &mut Mason, length: f32) {
    let n = (length / 1.5).ceil().max(1.);
    for i in 0..=n as usize {
        let x = (i as f32 / n * length).clamp(0.05, length - 0.05);
        slab(m, (x - 0.065, 0., -0.065), (0.13, 1.02, 0.13), WOOD, 0.06);
    }
    for y in [0.5, 0.88] {
        slab(m, (0., y, -0.045), (length, 0.1, 0.09), WOOD, 0.06);
    }
}
pub fn post(m: &mut Mason, height: f32) {
    slab(m, (-0.14, 0., -0.14), (0.28, height, 0.28), DARK, 0.05);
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
/// Half as wide as a cell, less a little.
pub const CHIMNEY: f32 = 0.9;
pub fn chimney(m: &mut Mason, courses: u8, cap: bool) {
    m.reseed(u32::from(courses));
    let half = CHIMNEY / 2.;
    for i in 0..courses {
        let y = f32::from(i) * COURSE;
        let color = m.tint(tone(STONE), 0.07);
        m.rough(
            vec3(-half, y, -half),
            vec3(half, y + COURSE - 0.01, half),
            color,
            0.015,
        );
    }
    if cap {
        let y = f32::from(courses) * COURSE;
        let out = half + 0.08;
        slab(m, (-out, y, -out), (2. * out, 0.16, 2. * out), STONE, 0.03);
        let hole = [
            vec2(-0.24, -0.24),
            vec2(0.24, -0.24),
            vec2(0.24, 0.24),
            vec2(-0.24, 0.24),
        ];
        m.column(&hole, (y + 0.1, y + 0.165), tone(0x0d0d10), 0.);
    }
}
