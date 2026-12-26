//! Things of one trade: a wizard's, a miner's, a forester's, a miller's and a fisher's.
//!
//! As in `props.rs`, a thing stands on y 0 with its back toward -z.
use super::{material::*, props::*, shape::*, yard::rubble};
#[cfg(feature = "native")]
use crate::models::{Facet, facets};
use glam::{Affine3A, Quat, Vec2, Vec3, vec2, vec3};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};
#[cfg(feature = "native")]
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Craft {
    /// Cloth on an inner wall. Hangs from y 0.
    Drape(Dye),
    Crystal,
    Ledge,
    Finial,
    Books,
    Tomes,
    Cauldron,
    Flasks,
    Drying,
    Globe,
    Chart,
    Telescope,
    Orrery,
    Pillar,
    Stub,
    Rubble,
    Grave,
    Cross,
    Slab,
    Altar,
    Bell,
    Hoist,
    Shaft,
    Track,
    Orecart,
    Ore,
    Coal,
    Ingots,
    Furnace,
    Stack,
    Sawbench,
    Logs,
    Planks,
    Firewood,
    Stump,
    Trunk,
    Crown,
    Waterwheel,
    Sails,
    Millstones,
    Hay,
    Trough,
    Hurdle,
    Net,
    Buoys,
    Fishrack,
    Boat,
    Oars,
    Boom,
    Turret,
    Sign,
    Basket,
    Workbench,
    RuneTable,
}
use Craft::*;
const NAMES: [(&str, Craft); 53] = [
    ("crystal", Crystal),
    ("ledge", Ledge),
    ("finial", Finial),
    ("books", Books),
    ("tomes", Tomes),
    ("cauldron", Cauldron),
    ("flasks", Flasks),
    ("drying", Drying),
    ("globe", Globe),
    ("chart", Chart),
    ("telescope", Telescope),
    ("orrery", Orrery),
    ("pillar", Pillar),
    ("stub", Stub),
    ("rubble", Rubble),
    ("grave", Grave),
    ("cross", Cross),
    ("slab", Slab),
    ("altar", Altar),
    ("bell", Bell),
    ("hoist", Hoist),
    ("shaft", Shaft),
    ("track", Track),
    ("orecart", Orecart),
    ("ore", Ore),
    ("coal", Coal),
    ("ingots", Ingots),
    ("furnace", Furnace),
    ("stack", Stack),
    ("sawbench", Sawbench),
    ("logs", Logs),
    ("planks", Planks),
    ("firewood", Firewood),
    ("stump", Stump),
    ("trunk", Trunk),
    ("crown", Crown),
    ("waterwheel", Waterwheel),
    ("sails", Sails),
    ("millstones", Millstones),
    ("hay", Hay),
    ("trough", Trough),
    ("hurdle", Hurdle),
    ("net", Net),
    ("buoys", Buoys),
    ("fishrack", Fishrack),
    ("boat", Boat),
    ("oars", Oars),
    ("boom", Boom),
    ("turret", Turret),
    ("sign", Sign),
    ("basket", Basket),
    ("workbench", Workbench),
    ("rune-table", RuneTable),
];
const BRASS: u32 = 0x9c7c45;
const ROPE: u32 = 0x9a8560;
const STRAW: u32 = 0xa08a5a;
const BRICK: u32 = 0x7d5346;

impl Craft {
    pub fn named(name: &str) -> Option<Self> {
        NAMES.iter().find(|n| n.0 == name).map(|n| n.1)
    }
    pub fn all() -> impl Iterator<Item = (&'static str, Craft)> {
        NAMES.into_iter()
    }
    /// Hangs so high that it must go when the storey is opened up.
    pub fn hung(self) -> bool {
        matches!(self, Crown | Sails | Boom | Turret | Sign | Finial)
    }
    /// Hangs on an inner wall and goes with it when it is cut low.
    pub fn on_wall(self) -> bool {
        matches!(self, Drape(_) | Chart)
    }
    pub fn lamp(self) -> Option<(Vec3, f32)> {
        Some(match self {
            Crystal => (vec3(0., 2.6, 0.), 5.),
            Cauldron => (vec3(0., 0.9, 0.3), 0.8),
            Flasks => (vec3(0., 0.4, 0.), 0.35),
            Furnace => (vec3(0., 0.8, 1.5), 1.9),
            _ => return None,
        })
    }
    /// Half its size along x and z in metres, for bodies that walk into it. Things at a wall reach
    /// from z 0 forward, so their middle is given too. None can be walked over or under.
    pub fn solid(self) -> Option<(Vec2, Vec2)> {
        let middle = |x: f32, z: f32| Some((Vec2::ZERO, vec2(x, z)));
        let wall = |x: f32, z: f32| Some((vec2(0., z / 2.), vec2(x, z / 2.)));
        match self {
            Crystal => middle(1.2, 1.2),
            Books => wall(1., 0.42),
            Cauldron => middle(0.5, 0.5),
            Drying => wall(0.9, 0.4),
            Globe | Telescope => middle(0.4, 0.4),
            Orrery => middle(0.7, 0.7),
            Pillar | Stub => middle(0.32, 0.32),
            Rubble => middle(0.7, 0.5),
            Grave | Cross => middle(0.38, 0.14),
            Slab => middle(0.45, 0.85),
            Altar => middle(0.9, 0.45),
            Bell => middle(0.75, 0.5),
            Shaft => middle(1.25, 1.25),
            Orecart => middle(0.65, 0.45),
            Ore | Coal => middle(0.8, 0.65),
            Ingots => middle(0.5, 0.4),
            Furnace => wall(1.3, 1.8),
            Stack => middle(0.95, 0.95),
            Sawbench => middle(2., 0.5),
            Logs => middle(1.6, 0.8),
            Planks => middle(1.25, 0.5),
            Firewood => wall(0.9, 0.5),
            Stump => middle(0.32, 0.32),
            Trunk => middle(0.62, 0.62),
            Waterwheel => wall(2.2, 1.3),
            Millstones => middle(0.85, 0.85),
            Hay => middle(1.1, 0.8),
            Trough => middle(0.8, 0.3),
            Hurdle => middle(1., 0.08),
            Net => middle(1.25, 0.2),
            Buoys => middle(0.45, 0.35),
            Fishrack => middle(1.1, 0.3),
            Boat => middle(1.95, 0.75),
            Basket => middle(0.28, 0.28),
            Workbench => middle(0.92, 0.4),
            RuneTable => middle(0.52, 0.52),
            _ => None,
        }
    }
    /// What was made in Blender, with the front toward +z. The rules go by `solid` and do without.
    #[cfg(feature = "native")]
    pub(crate) fn model(self) -> &'static [Facet] {
        static ALL: [OnceLock<Vec<Facet>>; 2] = [const { OnceLock::new() }; 2];
        let bytes: &[u8];
        let place = match self {
            Workbench => {
                bytes = include_bytes!("../../assets/world/workbench.glb");
                0
            }
            RuneTable => {
                bytes = include_bytes!("../../assets/world/rune-table.glb");
                1
            }
            _ => return &[],
        };
        ALL[place].get_or_init(|| facets(bytes))
    }
    pub fn build(self, m: &mut Mason) {
        match self {
            Drape(dye) => banner(m, dye.color()),
            Crystal => crystal(m),
            Ledge => ledge(m),
            Finial => finial(m),
            Books => books(m),
            Tomes => {
                for (i, dye) in [Dye::Violet, Dye::Red, Dye::Blue].into_iter().enumerate() {
                    tilted(m, vec3(-0.22, 0.09 * i as f32, 0.02), 0.3 * i as f32, |m| {
                        book(m, vec2(0.19, 0.14), 0.085, dye.color());
                    });
                }
                // One lies open.
                for side in [-1., 1.] {
                    let page = |y: f32| {
                        [(0.01, -0.15), (0.2, -0.15), (0.2, 0.15), (0.01, 0.15)]
                            .map(|(x, z)| vec3(0.28 + side * x, y + 0.03 * (1. - x / 0.2), z))
                    };
                    m.solid(&page(0.), &page(0.03), tone(0xc4b596), 0.);
                }
            }
            Cauldron => {
                for i in 0..3 {
                    let d = Vec2::from_angle(i as f32 * TAU / 3. + 0.5) * 0.36;
                    let foot = vec3(d.x * 1.2, 0., d.y * 1.2);
                    beam(m, foot, vec3(d.x, 0.5, d.y), 0.07, IRON);
                }
                glow(m, vec3(0., 0.02, 0.), (0.22, 0.05, 0.24), FIRE, 1.);
                for (y, low, high, tall) in [(0.26, 0.3, 0.46, 0.2), (0.46, 0.46, 0.44, 0.26)] {
                    drum(m, Vec3::Y * y, (low, high, tall), tone(IRON), 9);
                }
                drum(m, Vec3::Y * 0.72, (0.49, 0.49, 0.07), tone(IRON) * 1.3, 9);
                // It lies still. What boils in it is drawn by `world/stations.rs`.
                drum(m, Vec3::Y * 0.74, (0.4, 0.38, 0.045), tone(0x4a5f58), 9);
            }
            Flasks => {
                for (x, z, r, tall, color) in [
                    (-0.5, 0.05, 0.12, 0.16, 0xa87fd8),
                    (-0.18, -0.12, 0.09, 0.26, 0x7fd0b0),
                    (0.12, 0.1, 0.13, 0.13, 0xe0a050),
                    (0.44, -0.04, 0.10, 0.22, 0x86a8e0),
                ] {
                    let at = vec3(x, 0., z);
                    glow(m, at, (r, r * 0.8, tall), color, 0.22);
                    drum(
                        m,
                        at + Vec3::Y * tall,
                        (r * 0.45, r * 0.4, 0.1),
                        tone(0x9aa6a8),
                        6,
                    );
                }
                // A coil still on its stand.
                beam(m, vec3(0.75, 0., -0.1), vec3(0.75, 0.55, -0.1), 0.05, IRON);
                drum(m, vec3(0.72, 0.4, 0.05), (0.13, 0.05, 0.2), tone(BRASS), 7);
                beam(m, vec3(0.72, 0.6, 0.05), vec3(0.46, 0.34, 0.), 0.05, BRASS);
            }
            Drying => {
                for x in [-0.8, 0.8] {
                    beam(m, vec3(x, 0., 0.2), vec3(x, 2., 0.2), 0.09, DARK);
                }
                beam(m, vec3(-0.95, 1.95, 0.2), vec3(0.95, 1.95, 0.2), 0.08, WOOD);
                let herbs = [0x5f7a55, 0x7d6b98, 0x8b8a5a, 0x4f6a5c, 0xa07a48];
                for (i, color) in herbs.into_iter().enumerate() {
                    let at = vec3(-0.6 + 0.3 * i as f32, 1.36, 0.2);
                    let long = 0.42 + 0.08 * (i % 2) as f32;
                    drum(m, at, (0.13, 0.05, long), tone(color), 6);
                    drum(m, at + Vec3::Y * long, (0.03, 0.03, 0.1), tone(ROPE), 4);
                }
            }
            Globe => {
                for i in 0..3 {
                    let d = Vec2::from_angle(i as f32 * TAU / 3. + 0.5) * 0.34;
                    beam(
                        m,
                        vec3(d.x, 0., d.y),
                        vec3(d.x * 0.3, 0.62, d.y * 0.3),
                        0.07,
                        DARK,
                    );
                }
                circle(
                    m,
                    vec3(0., 0.86, 0.),
                    0.44,
                    0.05,
                    Quat::from_rotation_x(0.12),
                    BRASS,
                );
                ball(m, vec3(0., 0.86, 0.), 0.36, &|m, i, k| {
                    let land = (i * 5 + k * 3) % 7 < 3;
                    m.tint(tone(if land { 0x76845c } else { 0x3f6078 }), 0.05)
                });
            }
            Chart => {
                m.block(
                    vec3(-0.95, 0., 0.02),
                    vec3(0.95, 1.25, 0.05),
                    tone(0x2c3654),
                );
                for y in [-0.06, 1.22] {
                    slab(m, (-1.03, y, 0.), (2.06, 0.1, 0.1), DARK, 0.04);
                }
                let stars = [
                    (-0.7, 0.9),
                    (-0.42, 0.72),
                    (-0.2, 0.94),
                    (0.1, 0.8),
                    (0.3, 0.5),
                    (0.62, 0.36),
                    (0.72, 0.92),
                    (-0.55, 0.3),
                    (-0.1, 0.24),
                ];
                for (i, (x, y)) in stars.into_iter().enumerate() {
                    let r = if i % 3 == 0 { 0.045 } else { 0.028 };
                    let at = vec3(x - r, y - r, 0.05);
                    m.block(at, at + vec3(2. * r, 2. * r, 0.012), tone(0xd8d2b8));
                }
                for (a, b) in [(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (7, 8)] {
                    let p = |i: usize| vec3(stars[i].0, stars[i].1, 0.052);
                    beam(m, p(a), p(b), 0.014, 0x8a8fae);
                }
            }
            Telescope => {
                for i in 0..3 {
                    let d = Vec2::from_angle(i as f32 * TAU / 3. + FRAC_PI_2) * 0.42;
                    beam(m, vec3(d.x, 0., d.y), vec3(0., 1.15, 0.), 0.06, DARK);
                }
                let (a, b) = (vec3(0., 1.02, 0.55), vec3(0., 1.95, -0.95));
                m.log(a, a.lerp(b, 0.55), 0.09, tone(BRASS), tone(IRON));
                m.log(a.lerp(b, 0.5), b, 0.13, tone(0x4a4266), tone(0x9fb4c8));
                m.log(
                    a.lerp(b, 0.96),
                    a.lerp(b, 1.01),
                    0.155,
                    tone(BRASS),
                    tone(0x9fb4c8),
                );
            }
            Orrery => {
                drum(m, Vec3::ZERO, (0.42, 0.3, 0.16), tone(DARK), 8);
                drum(m, Vec3::Y * 0.16, (0.09, 0.07, 0.75), tone(BRASS), 6);
                let at = vec3(0., 1.25, 0.);
                let sun = |m: &mut Mason, _, _| m.tint(tone(0xe8b860), 0.05);
                ball(m, at, 0.17, &sun);
                for (r, turn) in [
                    (0.42, Quat::from_rotation_x(0.25)),
                    (0.62, Quat::from_rotation_z(0.35)),
                    (0.82, Quat::from_rotation_x(-0.15)),
                ] {
                    circle(m, at, r, 0.035, turn, BRASS);
                    let p = at + turn * (Quat::from_rotation_y(r * 9.) * vec3(r, 0., 0.));
                    let color = [0x8a5a50, 0x5a7a90, 0x8a7aa8][(r * 5.) as usize % 3];
                    ball(m, p, 0.075, &|_, _, _| tone(color));
                }
            }
            Pillar => {
                let stone = tone(TRIM);
                drum(m, Vec3::ZERO, (0.36, 0.33, 0.22), stone, 8);
                for i in 0..5 {
                    let y = 0.22 + 0.5 * i as f32;
                    drum(m, Vec3::Y * y, (0.24, 0.24, 0.49), stone, 8);
                }
                drum(m, Vec3::Y * 2.72, (0.25, 0.38, 0.26), stone, 8);
            }
            Stub => {
                let stone = tone(STONE) * 1.1;
                drum(m, Vec3::ZERO, (0.4, 0.37, 0.24), stone, 8);
                drum(m, Vec3::Y * 0.24, (0.3, 0.3, 0.5), stone, 8);
                let (low, mut top) = (ring(Vec3::Y * 0.74, 0.3, 8), ring(Vec3::Y * 1., 0.3, 8));
                top.iter_mut().for_each(|p| p.y += 0.5 * p.x + 0.2 * p.z);
                m.solid(&low, &top, stone * 0.96, 0.);
            }
            Rubble => {
                let stone = tone(STONE);
                for (x, z, turn, lean, size) in [
                    (-0.35, 0.05, 0.4, 0.12, vec3(0.8, 0.42, 0.48)),
                    (0.42, -0.12, -0.5, -0.2, vec3(0.62, 0.4, 0.46)),
                    (0.05, 0.42, 1.2, 0.3, vec3(0.5, 0.34, 0.4)),
                    (0.08, -0.1, 0.2, 0.35, vec3(0.55, 0.3, 0.42)),
                ] {
                    let up = if x == 0.08 { 0.36 } else { -0.04 };
                    let turn = Quat::from_rotation_y(turn) * Quat::from_rotation_z(lean);
                    let place = Affine3A::from_rotation_translation(turn, vec3(x, up, z));
                    let color = m.tint(stone, 0.08);
                    turned(m, place, |m| {
                        let half = vec3(size.x / 2., 0., size.z / 2.);
                        m.rough(-half, half + Vec3::Y * size.y, color, 0.03);
                    });
                }
                for (x, z) in [(-0.9, 0.35), (0.8, 0.45), (-0.2, 0.8)] {
                    rubble(m, vec3(x, 0., z), Vec3::splat(0.12));
                }
            }
            Grave | Cross | Slab => grave(m, self),
            Altar => {
                let stone = tone(TRIM) * 0.72;
                let color = m.tint(stone, 0.03);
                m.rough(vec3(-0.7, 0., -0.32), vec3(0.7, 0.8, 0.32), color, 0.015);
                m.rough(
                    vec3(-0.9, 0.8, -0.45),
                    vec3(0.9, 0.98, 0.45),
                    stone * 1.08,
                    0.012,
                );
            }
            Bell => {
                for x in [-0.7, 0.7] {
                    beam(m, vec3(x, 0., -0.4), vec3(x, 1.75, 0.), 0.13, DARK);
                    beam(m, vec3(x, 0., 0.4), vec3(x, 1.75, 0.), 0.13, DARK);
                }
                beam(m, vec3(-0.95, 1.75, 0.), vec3(0.95, 1.75, 0.), 0.17, WOOD);
                let bronze = tone(0x86663c);
                for (y, low, high, tall) in [
                    (0.62, 0.52, 0.42, 0.18),
                    (0.8, 0.42, 0.3, 0.42),
                    (1.22, 0.3, 0.14, 0.22),
                    (1.44, 0.08, 0.08, 0.25),
                ] {
                    drum(m, Vec3::Y * y, (low, high, tall), bronze, 9);
                }
            }
            Hoist => hoist(m),
            Shaft => {
                for (i, y) in [0., 0.22].into_iter().enumerate() {
                    for s in [-1., 1.] {
                        let out = 1.28 - 0.02 * i as f32;
                        let ends = [(-out - 0.1, out * s), (out + 0.1, out * s)];
                        let bar = ends.map(|(x, z)| vec3(x, y + 0.1, z));
                        beam(m, bar[0], bar[1], 0.21, DARK);
                        let bar = ends.map(|(x, z)| vec3(z, y + 0.1, x));
                        beam(m, bar[0], bar[1], 0.21, WOOD);
                    }
                }
                let hole = rectangle(Vec2::splat(-1.2), Vec2::splat(1.2));
                m.column(&hole, (0.02, 0.06), tone(0x08090c), 0.);
                // The first rungs of a ladder go down.
                for x in [-0.95, -0.45] {
                    beam(m, vec3(x, 0.05, -1.1), vec3(x, 0.95, -1.14), 0.07, WOOD);
                }
                for y in [0.3, 0.62] {
                    beam(m, vec3(-0.95, y, -1.12), vec3(-0.45, y, -1.12), 0.05, WOOD);
                }
            }
            Track => {
                for i in 0..4 {
                    let x = -0.8 + 0.5 * i as f32 + m.random(-0.04, 0.04);
                    slab(m, (x, -0.02, -0.55), (0.16, 0.07, 1.1), DARK, 0.1);
                }
                for z in [-0.34, 0.28] {
                    slab(m, (-1., 0.04, z), (2., 0.08, 0.06), IRON, 0.05);
                }
            }
            Orecart => {
                tub(
                    m,
                    vec3(0., 0.34, 0.),
                    (vec2(0.45, 0.28), vec2(0.62, 0.42), 0.5),
                );
                for (x, z) in [(-0.3, -0.36), (0.3, -0.36), (-0.3, 0.3), (0.3, 0.3)] {
                    wheel(m, vec3(x, 0.24, z), 0.17, 0.07, IRON);
                }
                slab(m, (-0.5, 0.26, -0.26), (1., 0.09, 0.52), IRON, 0.03);
                heap(
                    m,
                    vec3(0., 0.74, 0.),
                    vec3(0.5, 0.3, 0.32),
                    &[0x5c5a5e, 0x8a5e40],
                );
            }
            Ore => heap(
                m,
                Vec3::ZERO,
                vec3(0.95, 0.6, 0.8),
                &[0x5c5a5e, 0x6a6668, 0x8a5e40],
            ),
            Coal => heap(m, Vec3::ZERO, vec3(0.95, 0.5, 0.8), &[0x25262c, 0x30323a]),
            Ingots => {
                for x in [-0.36, 0.26] {
                    slab(m, (x, 0., -0.4), (0.1, 0.1, 0.8), DARK, 0.05);
                }
                let metal = [0x9a6242, 0x9a6242, 0x777c86];
                for (row, y) in [0.1, 0.23, 0.36].into_iter().enumerate() {
                    for i in 0..4 - row {
                        let v = -0.33 + 0.2 * i as f32 + 0.1 * row as f32;
                        let bar = |y: f32, by: f32| {
                            [
                                vec3(-0.42 + by, y, v + by * 0.6),
                                vec3(0.42 - by, y, v + by * 0.6),
                                vec3(0.42 - by, y, v + 0.17 - by * 0.6),
                                vec3(-0.42 + by, y, v + 0.17 - by * 0.6),
                            ]
                        };
                        let color = m.tint(tone(metal[row]), 0.06);
                        m.solid(&bar(y, 0.), &bar(y + 0.12, 0.04), color, 0.);
                    }
                }
            }
            Furnace => furnace(m),
            #[cfg(not(feature = "native"))]
            Workbench | RuneTable => {}
            #[cfg(feature = "native")]
            Workbench | RuneTable => {
                for f in self.model() {
                    let [a, b, c] = f.corners;
                    let out = (b - a).cross(c - a);
                    // The file has light, not tones.
                    m.face(&f.corners, a - out, f.color.powf(1. / 2.2), 0.);
                }
            }
            Stack => {
                // A tall chimney that gets narrower, with stone at its foot.
                let mut y = 0.;
                drum(m, Vec3::ZERO, (1.02, 0.98, 0.9), tone(STONE), 8);
                y += 0.9;
                let n = 13;
                for i in 0..n {
                    let r = |i: usize| 0.88 - 0.32 * i as f32 / n as f32;
                    let color = m.tint(tone(BRICK), 0.05);
                    let low = ring(Vec3::Y * y, r(i), 8);
                    let top = ring(Vec3::Y * (y + 0.74), r(i + 1), 8);
                    m.solid(&low, &top, color, 0.);
                    if i == 5 || i == n - 1 {
                        let out = r(i + 1) + 0.09;
                        drum(
                            m,
                            Vec3::Y * (y + 0.6),
                            (out, out, 0.2),
                            tone(BRICK) * 0.82,
                            8,
                        );
                    }
                    y += 0.74;
                }
                drum(m, Vec3::Y * (y + 0.05), (0.4, 0.4, 0.02), tone(0x0d0d10), 8);
            }
            Sawbench => {
                for x in [-1.75, 0., 1.6] {
                    for z in [-0.42, 0.3] {
                        slab(m, (x, 0., z), (0.13, 0.62, 0.13), DARK, 0.05);
                    }
                }
                for z in [-0.46, 0.14] {
                    slab(m, (-2., 0.62, z), (4., 0.1, 0.32), WOOD, 0.06);
                }
                // The blade stands in the gap, halfway through a log.
                wheel(m, vec3(0.25, 0.72, -0.03), 0.52, 0.03, 0x8a9098);
                let (a, b) = (vec3(0.1, 0.96, 0.), vec3(-1.9, 0.96, 0.));
                m.log(a, b, 0.24, tone(BARK), tone(PALE));
                slab(m, (0.55, 0.72, -0.2), (1.3, 0.07, 0.4), PALE, 0.05);
                let dust = tone(0xb09468);
                m.solid(
                    &ring(vec3(0.3, -0.01, 0.75), 0.42, 7),
                    &ring(vec3(0.3, 0.2, 0.7), 0.1, 7),
                    dust,
                    0.,
                );
            }
            Logs => {
                for (row, n) in [3, 2, 1].into_iter().enumerate() {
                    for i in 0..n {
                        let r = m.random(0.22, 0.26);
                        let z = (i as f32 - (n - 1) as f32 / 2.) * 0.5;
                        let y = 0.24 + 0.42 * row as f32;
                        let (a, b) = (m.random(-1.65, -1.4), m.random(1.4, 1.65));
                        let color = m.tint(tone(BARK), 0.1);
                        let end = m.tint(tone(PALE), 0.06);
                        m.log(vec3(a, y, z), vec3(b, y, z), r, color, end);
                    }
                }
                for x in [-1., 1.] {
                    for z in [-0.82, 0.76] {
                        slab(m, (x, 0., z), (0.08, 0.6, 0.08), DARK, 0.06);
                    }
                }
            }
            Planks => {
                for x in [-0.9, 0., 0.82] {
                    slab(m, (x, 0., -0.45), (0.1, 0.09, 0.9), DARK, 0.05);
                }
                for row in 0..6 {
                    let y = 0.09 + 0.1 * row as f32;
                    let mut z = -0.45;
                    while z < 0.4 {
                        let wide = m.random(0.24, 0.32).min(0.47 - z);
                        let x = m.random(-0.05, 0.05);
                        slab(
                            m,
                            (x - 1.2, y, z),
                            (2.4, 0.08, wide - 0.015),
                            0x94795a,
                            0.09,
                        );
                        z += wide;
                    }
                }
            }
            Firewood => {
                for x in [-0.9, 0.82] {
                    slab(m, (x, 0., 0.05), (0.08, 1.05, 0.4), DARK, 0.05);
                }
                for row in 0..5 {
                    for i in 0..8 - row % 2 {
                        let x = -0.7 + 0.2 * i as f32 + 0.1 * (row % 2) as f32;
                        let y = 0.1 + 0.18 * row as f32;
                        let front = m.random(0.44, 0.52);
                        let color = m.tint(tone(BARK), 0.1);
                        let end = m.tint(tone(PALE), 0.1);
                        m.log(vec3(x, y, 0.04), vec3(x, y, front), 0.095, color, end);
                    }
                }
            }
            Stump => {
                drum(m, Vec3::ZERO, (0.36, 0.28, 0.5), tone(BARK), 8);
                drum(m, Vec3::Y * 0.5, (0.27, 0.27, 0.02), tone(PALE), 8);
                beam(m, vec3(0.02, 0.62, 0.), vec3(0.5, 1.02, 0.16), 0.05, WOOD);
                let edge = |x: f32| [vec3(x - 0.1, 0.48, 0.03), vec3(x - 0.02, 0.76, 0.03)];
                let ring = |z: f32| {
                    [edge(0.02), edge(0.14)]
                        .concat()
                        .iter()
                        .map(|p| *p + Vec3::Z * z)
                        .collect::<Vec<_>>()
                };
                let (a, b) = (ring(-0.04), ring(0.02));
                let square = |r: Vec<Vec3>| vec![r[0], r[2], r[3], r[1]];
                m.solid(&square(a), &square(b), tone(0x8a9098), 0.);
            }
            Trunk => trunk(m),
            Crown => crown(m),
            Waterwheel => waterwheel(m),
            Sails => sails(m),
            Millstones => {
                drum(m, Vec3::ZERO, (0.86, 0.82, 0.62), tone(WOOD), 10);
                drum(m, Vec3::Y * 0.62, (0.72, 0.72, 0.16), tone(STONE), 10);
                drum(m, Vec3::Y * 0.79, (0.66, 0.64, 0.2), tone(TRIM), 10);
                for x in [-0.8, 0.72] {
                    slab(m, (x, 0.6, -0.06), (0.09, 0.86, 0.12), DARK, 0.04);
                }
                let square = |y: f32, r: f32| {
                    [(-r, -r), (r, -r), (r, r), (-r, r)].map(|(x, z)| vec3(x, y, z))
                };
                m.solid(&square(1.12, 0.12), &square(1.62, 0.44), tone(WOOD), 0.);
                m.solid(&square(1.6, 0.38), &square(1.64, 0.36), tone(0xb39a68), 0.);
                slab(m, (-0.8, 1.38, -0.05), (1.6, 0.1, 0.1), DARK, 0.04);
            }
            Hay => {
                for (x, z, r, tall) in [
                    (-0.35, 0., 0.85, 0.95),
                    (0.55, 0.12, 0.66, 0.66),
                    (0.1, -0.35, 0.6, 1.15),
                ] {
                    let mut last = ring(vec3(x, -0.02, z), r, 8);
                    for (k, y) in [(0.86, 0.5), (0.42, 1.)] {
                        let mut next = ring(vec3(x, tall * y, z), r * k, 8);
                        for p in &mut next {
                            *p += m.shake(0.06);
                        }
                        let color = m.tint(tone(STRAW), 0.06);
                        m.solid(&last, &next, color, 0.);
                        last = next;
                    }
                }
                for _ in 0..14 {
                    let d = Vec2::from_angle(m.random(0., TAU)) * m.random(0.7, 1.3);
                    let at = vec3(d.x, 0.02, d.y * 0.8);
                    let to = at + vec3(m.random(-0.25, 0.25), 0.02, m.random(-0.2, 0.2));
                    beam(m, at, to, 0.025, STRAW);
                }
            }
            Trough => {
                tub(
                    m,
                    vec3(0., 0.16, 0.),
                    (vec2(0.7, 0.18), vec2(0.8, 0.28), 0.36),
                );
                let water = rectangle(vec2(-0.72, -0.21), vec2(0.72, 0.21));
                m.column(&water, (0.4, 0.44), tone(0x2c4058), 0.);
                for x in [-0.55, 0.42] {
                    slab(m, (x, 0., -0.24), (0.13, 0.18, 0.48), DARK, 0.05);
                }
            }
            Hurdle => {
                for x in [-1., 0.88] {
                    slab(m, (x, 0., -0.06), (0.12, 1.3, 0.12), DARK, 0.05);
                }
                for y in [0.16, 0.5, 0.84] {
                    slab(m, (-0.95, y, -0.03), (1.9, 0.26, 0.06), WOOD, 0.09);
                }
            }
            Net => net(m),
            Buoys => {
                for (x, z, r, color) in [
                    (-0.28, 0., 0.17, 0x8d4a3a),
                    (0.05, 0.16, 0.15, 0xb8ab90),
                    (0.1, -0.16, 0.16, 0x8d4a3a),
                    (0.38, 0.06, 0.14, 0x5a7080),
                ] {
                    ball(m, vec3(x, r * 0.9, z), r, &|m, i, _| {
                        let band = if i == 1 { 0xc4b99e } else { color };
                        m.tint(tone(band), 0.03)
                    });
                }
                for r in [0.2, 0.15] {
                    circle(
                        m,
                        vec3(-0.5, 0.05 + (0.2 - r), 0.3),
                        r,
                        0.05,
                        Quat::IDENTITY,
                        ROPE,
                    );
                }
            }
            Fishrack => {
                for x in [-1.05, 1.05] {
                    beam(m, vec3(x, 0., -0.28), vec3(x, 1.7, 0.), 0.08, DARK);
                    beam(m, vec3(x, 0., 0.28), vec3(x, 1.7, 0.), 0.08, DARK);
                }
                for y in [1.05, 1.62] {
                    beam(m, vec3(-1.2, y, 0.), vec3(1.2, y, 0.), 0.06, WOOD);
                    for i in 0..7 {
                        let x = -0.85 + 0.28 * i as f32 + m.random(-0.03, 0.03);
                        let color = m.tint(tone(0x8d8f8a), 0.1);
                        let (low, mid, top) = (y - 0.44, y - 0.24, y - 0.03);
                        let cut = |y: f32, w: f32| {
                            [(-w, 0.), (0., -0.03), (w, 0.), (0., 0.03)]
                                .map(|(u, z)| vec3(x + u, y, z))
                        };
                        m.solid(&cut(low, 0.07), &cut(low + 0.09, 0.02), color * 0.9, 0.);
                        m.solid(&cut(low + 0.09, 0.02), &cut(mid, 0.075), color, 0.);
                        m.solid(&cut(mid, 0.075), &cut(top, 0.02), color, 0.);
                    }
                }
            }
            Boat => boat(m),
            Oars => {
                for (i, x) in [-0.16, 0.06, 0.24].into_iter().enumerate() {
                    let (a, b) = (
                        vec3(x, 0., 0.5),
                        vec3(x + 0.12 - 0.1 * i as f32, 2.25, 0.08),
                    );
                    beam(m, a, b, 0.055, PALE);
                    let up = (b - a).normalize();
                    let blade = |k: f32, w: f32| {
                        let p = a + up * k;
                        [
                            vec3(-w, 0., 0.),
                            vec3(0., 0., -0.02),
                            vec3(w, 0., 0.),
                            vec3(0., 0., 0.02),
                        ]
                        .map(|d| p + d)
                    };
                    m.solid(&blade(1.65, 0.05), &blade(2.35, 0.1), tone(WOOD), 0.);
                }
            }
            Boom => {
                // Sticks out of a wall over a loading door.
                slab(m, (-0.1, 0., -0.2), (0.2, 0.22, 1.7), DARK, 0.04);
                beam(m, vec3(0., -0.75, 0.1), vec3(0., 0.02, 0.95), 0.12, DARK);
                wheel(m, vec3(0., -0.12, 1.3), 0.16, 0.08, IRON);
                beam(m, vec3(0., -0.2, 1.34), vec3(0., -2.1, 1.34), 0.04, ROPE);
                sack(m, vec3(0., -2.65, 1.34));
            }
            Turret => turret(m),
            Sign => {
                slab(m, (-0.05, 0., 0.), (0.1, 0.1, 1.1), IRON, 0.03);
                for z in [0.35, 0.95] {
                    slab(m, (-0.015, -0.16, z), (0.03, 0.17, 0.03), IRON, 0.);
                }
                slab(m, (-0.045, -0.72, 0.22), (0.09, 0.58, 0.86), WOOD, 0.05);
                slab(m, (-0.06, -0.58, 0.42), (0.12, 0.3, 0.46), BRASS, 0.03);
            }
            Basket => {
                drum(m, Vec3::ZERO, (0.22, 0.29, 0.3), tone(0x8a7048), 8);
                drum(m, Vec3::Y * 0.28, (0.31, 0.31, 0.05), tone(0x9c8256), 8);
                for i in 0..4 {
                    let d = Vec2::from_angle(i as f32 * 1.7) * 0.12;
                    let (a, b) = (vec3(d.x, 0.33, d.y), vec3(-d.x, 0.37, d.y * 0.4));
                    beam(m, a, b, 0.08, 0x8d8f8a);
                }
            }
        }
    }
}

fn tilted(m: &mut Mason, at: Vec3, turn: f32, build: impl FnOnce(&mut Mason)) {
    let place = Affine3A::from_rotation_translation(Quat::from_rotation_y(turn), at);
    turned(m, place, build);
}
fn glow(m: &mut Mason, at: Vec3, (low, high, tall): Triple, color: u32, strength: f32) {
    let top = ring(at + Vec3::Y * tall, high, 7);
    m.solid(&ring(at, low, 7), &top, tone(color), strength);
}
/// A closed book, flat, with pages between its covers.
fn book(m: &mut Mason, half: Vec2, thick: f32, color: Vec3) {
    let (low, high) = (vec3(-half.x, 0., -half.y), vec3(half.x, thick, half.y));
    m.block(low, high, color);
    let page = vec3(half.x - 0.02, thick * 0.75, half.y + 0.004);
    m.block(
        vec3(0.03 - half.x, thick * 0.25, half.y - 0.01),
        page,
        tone(0xc4b596),
    );
}
/// A ball of 8 by 4 faces. `color` gets the row from below and the place in it.
fn ball(m: &mut Mason, at: Vec3, r: f32, color: &dyn Fn(&mut Mason, usize, usize) -> Vec3) {
    let row = |i: usize| -> (f32, f32) {
        let a = -FRAC_PI_2 + PI * i as f32 / 4.;
        (a.sin() * r, a.cos().max(0.02) * r)
    };
    for i in 0..4 {
        let ((y, u), (z, v)) = (row(i), row(i + 1));
        let (low, high) = (ring(at + Vec3::Y * y, u, 8), ring(at + Vec3::Y * z, v, 8));
        for k in 0..8 {
            let n = (k + 1) % 8;
            let color = color(m, i, k);
            m.face(&[low[k], low[n], high[n], high[k]], at, color, 0.);
        }
    }
}
/// A thin ring, lying flat before `turn`.
fn circle(m: &mut Mason, at: Vec3, r: f32, wide: f32, turn: Quat, color: u32) {
    let points: Vec<Vec3> = ring(Vec3::ZERO, r, 12)
        .iter()
        .map(|p| at + turn * *p)
        .collect();
    for (i, a) in points.iter().enumerate() {
        beam(m, *a, points[(i + 1) % points.len()], wide, color);
    }
}
/// A disc that stands along x, from z forward.
fn wheel(m: &mut Mason, at: Vec3, r: f32, wide: f32, color: u32) {
    let disc = |z: f32| -> Vec<Vec3> {
        (0..12)
            .map(|i| {
                let p = Vec2::from_angle(TAU * i as f32 / 12.) * r;
                at + vec3(p.x, p.y, z)
            })
            .collect()
    };
    m.solid(&disc(0.), &disc(wide), tone(color), 0.);
}
/// An open box of boards, wider above: half its size below and above, and its height.
fn tub(m: &mut Mason, at: Vec3, (low, high, tall): (Vec2, Vec2, f32)) {
    let square = |y: f32, h: Vec2| {
        [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)].map(|(x, z)| at + vec3(x * h.x, y, z * h.y))
    };
    let color = m.tint(tone(WOOD), 0.05);
    m.solid(&square(0., low), &square(tall - 0.05, high), color, 0.);
    let edge = square(tall, high + 0.03);
    for i in 0..4 {
        beam(m, edge[i], edge[(i + 1) % 4], 0.09, IRON);
    }
}
/// Loose lumps that lie on each other.
fn heap(m: &mut Mason, at: Vec3, size: Vec3, colors: &[u32]) {
    for i in 0..26 {
        let r = ((i as f32 + 0.5) / 26.).sqrt();
        let d = Vec2::from_angle(i as f32 * 2.4) * r;
        let y = size.y * (1. - r).max(0.) * 0.95;
        let lump = m.random(0.13, 0.24) * (size.x / 0.95).max(0.55);
        let at = at + vec3(d.x * size.x * 0.88, y - 0.04, d.y * size.z * 0.88);
        let color = m.tint(tone(colors[i % colors.len()]), 0.08);
        let turn = m.random(0., 6.);
        let place = Affine3A::from_rotation_translation(Quat::from_rotation_y(turn), at);
        turned(m, place, |m| {
            let (low, high) = (
                ring(Vec3::ZERO, lump, 5),
                ring(Vec3::Y * lump * 1.1, lump * 0.6, 5),
            );
            m.solid(&low, &high, color, 0.);
        });
    }
}

/// The light of the tower: a tall stone that glows by itself, held by brass on a stepped foot.
fn crystal(m: &mut Mason) {
    let stone = tone(TRIM);
    drum(m, Vec3::ZERO, (1.2, 1.16, 0.2), stone, 8);
    drum(m, Vec3::Y * 0.2, (0.92, 0.86, 0.4), stone * 1.08, 8);
    for i in 0..4 {
        let d = Vec2::from_angle(FRAC_PI_4 + i as f32 * FRAC_PI_2);
        let p = |r: f32, y: f32| vec3(d.x * r, y, d.y * r);
        beam(m, p(0.8, 0.56), p(1.08, 1.5), 0.11, BRASS);
        beam(m, p(1.08, 1.46), p(0.88, 2.1), 0.1, BRASS);
    }
    circle(m, Vec3::Y * 0.66, 0.82, 0.1, Quat::IDENTITY, BRASS);
    let faces = [0xffe2a6, 0xffc46e, 0xffd58c, 0xf0a86a, 0xffeecb, 0xffb95e];
    let rows = [(0.62, 0.2), (1.5, 0.78), (3.3, 0.9), (4.7, 0.05)];
    for (r, w) in rows.windows(2).enumerate() {
        let low = ring(Vec3::Y * w[0].0, w[0].1, 6);
        let high = ring(Vec3::Y * w[1].0, w[1].1, 6);
        for k in 0..6 {
            let n = (k + 1) % 6;
            // The lower faces keep a violet edge of the stone it was cut from.
            let color = tone(faces[(k * 2 + r) % 6]);
            let color = if r == 0 {
                color.lerp(tone(0xb088d8), 0.55)
            } else {
                color
            };
            let shape = [low[k], low[n], high[n], high[k]];
            m.face(&shape, Vec3::Y * 2.4, color, [0.22, 0.4, 0.5][r]);
        }
    }
    for (turn, lean, tall) in [(0.6, 0.5, 1.1), (2.5, 0.55, 0.8), (4.5, 0.5, 0.95)] {
        let d = Vec2::from_angle(turn);
        let a = vec3(d.x, 0., d.y) * 0.46 + Vec3::Y * 0.6;
        let b = a + vec3(d.x * lean, 1., d.y * lean) * tall;
        let side = (b - a).normalize();
        let u = side.cross(Vec3::Y).normalize();
        let v = side.cross(u);
        let cut = |p: Vec3, r: f32| [u, v, -u, -v].map(|d| p + d * r);
        let waist = cut(a.lerp(b, 0.6), 0.19);
        m.solid(&cut(a, 0.16), &waist, tone(0xb48fe0), 0.35);
        m.solid(&waist, &cut(b, 0.01), tone(0xd0b0f0), 0.45);
    }
}
/// A ledge of stone in two steps round the head of a tower that is 10 m wide with corners cut by 2 m.
/// y 0 is the floor of the gallery on it.
fn ledge(m: &mut Mason) {
    let corners = |out: f32| -> Vec<Vec2> {
        let far = 5. + out;
        // Where two sides meet that both moved out.
        let near = 3. + out * (FRAC_PI_4 / 2.).tan();
        let (a, b) = (vec2(near, far), vec2(far, near));
        let quarter = [b, a];
        (0..4)
            .flat_map(|i| {
                let turn = Vec2::from_angle(i as f32 * FRAC_PI_2);
                quarter.map(|p| turn.rotate(p))
            })
            .collect()
    };
    let inner = corners(0.1);
    for (low, high, out, foot) in [(-0.62, -0.34, 0.42, 0.28), (-0.34, 0.06, 0.72, 0.62)] {
        let (bottom, top) = (corners(foot), corners(out));
        for i in 0..8 {
            let n = (i + 1) % 8;
            let color = m.tint(tone(0xaeaca4), 0.03);
            let at = |p: Vec2, y: f32| vec3(p.x, y, p.y);
            let under = [inner[i], inner[n], bottom[n], bottom[i]].map(|p| at(p, low));
            let over = [inner[i], inner[n], top[n], top[i]].map(|p| at(p, high));
            m.solid(&under, &over, color, 0.);
        }
    }
}
/// A brass spike with two balls for the point of a roof.
fn finial(m: &mut Mason) {
    drum(m, Vec3::Y * -0.35, (0.3, 0.14, 0.6), tone(BRASS), 8);
    drum(m, Vec3::Y * 0.25, (0.07, 0.04, 1.5), tone(BRASS), 6);
    ball(m, Vec3::Y * 0.6, 0.2, &|m, _, _| {
        m.tint(tone(BRASS) * 1.15, 0.04)
    });
    ball(m, Vec3::Y * 1.2, 0.12, &|m, _, _| {
        m.tint(tone(BRASS) * 1.15, 0.04)
    });
}
fn books(m: &mut Mason) {
    for x in [-1., 0.92] {
        slab(m, (x, 0., 0.), (0.08, 2.35, 0.42), DARK, 0.05);
    }
    slab(m, (-0.95, 0., 0.), (1.9, 2.3, 0.04), DARK, 0.05);
    let covers = [
        0x6a3f3a, 0x46566a, 0x51604a, 0x5b4a72, 0x86703f, 0x6a5545, 0x3e4450,
    ];
    for i in 0..6 {
        let y = 0.1 + 0.44 * i as f32;
        slab(m, (-1., y, 0.), (2., 0.06, 0.42), WOOD, 0.06);
        let mut x = -0.88;
        while i < 5 && x < 0.72 {
            // Books of one kind stand together, now and then with a gap.
            let wide = m.random(0.14, 0.34).min(0.88 - x);
            let tall = m.random(0.24, 0.35);
            let color = tone(covers[m.random(0., 6.99) as usize]);
            let color = m.tint(color, 0.08);
            let deep = m.random(0.24, 0.3);
            if m.random(0., 1.) > 0.12 {
                let low = vec3(x, y + 0.06, 0.05);
                m.block(low, low + vec3(wide - 0.015, tall, deep), color);
            }
            x += wide;
        }
    }
}
fn grave(m: &mut Mason, kind: Craft) {
    let stone = m.tint(tone(STONE) * 1.08, 0.06);
    let lean = Affine3A::from_rotation_x(-0.09) * Affine3A::from_rotation_z(0.06);
    if kind == Slab {
        m.rough(
            vec3(-0.45, -0.02, -0.85),
            vec3(0.45, 0.16, 0.85),
            stone,
            0.02,
        );
        m.rough(
            vec3(-0.34, 0.16, -0.72),
            vec3(0.34, 0.23, 0.72),
            stone * 0.92,
            0.012,
        );
        return;
    }
    // Earth that has sunk again.
    m.matter = GROUND;
    let (low, top) = (
        ring(vec3(0., -0.02, 0.85), 0.62, 9),
        ring(vec3(0., 0.1, 0.85), 0.36, 9),
    );
    m.solid(&low, &top, Vec3::ONE, 0.);
    m.matter = BUILT;
    turned(m, lean, |m| {
        if kind == Cross {
            m.rough(
                vec3(-0.09, -0.05, -0.08),
                vec3(0.09, 1.15, 0.08),
                stone,
                0.008,
            );
            m.rough(
                vec3(-0.36, 0.68, -0.07),
                vec3(0.36, 0.86, 0.07),
                stone * 0.97,
                0.008,
            );
            return;
        }
        let head = [
            vec2(-0.36, -0.05),
            vec2(0.36, -0.05),
            vec2(0.36, 0.62),
            vec2(0.22, 0.86),
            vec2(0., 0.95),
            vec2(-0.22, 0.86),
            vec2(-0.36, 0.62),
        ];
        m.panel(&head, (-0.09, 0.09), stone, 0.006);
    });
}
/// Four legs over a shaft, wide at the foot, with a wheel in the head and two stays to the back.
fn hoist(m: &mut Mason) {
    let top = 8.6;
    let leg = |x: f32, z: f32, y: f32| {
        let k = 1. - 0.62 * y / top;
        vec3(x * 1.75 * k, y, z * 1.75 * k)
    };
    let corners = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)];
    for (x, z) in corners {
        beam(m, leg(x, z, 0.), leg(x, z, top), 0.28, DARK);
        rubble(m, leg(x, z, 0.), vec3(0.34, 0.24, 0.34));
    }
    for y in [2.9, 5.6, 8.4] {
        for i in 0..4 {
            let ((a, b), (c, d)) = (corners[i], corners[(i + 1) % 4]);
            beam(m, leg(a, b, y), leg(c, d, y), 0.2, WOOD);
        }
    }
    for (from, to) in [(2.9, 5.6), (5.6, 8.4)] {
        for i in 0..4 {
            let ((a, b), (c, d)) = (corners[i], corners[(i + 1) % 4]);
            let (p, q) = if from > 3. { (from, to) } else { (to, from) };
            beam(m, leg(a, b, p), leg(c, d, q), 0.14, WOOD);
        }
    }
    for x in [-0.55, 0.55] {
        beam(m, vec3(x, 8.4, -0.4), vec3(x * 1.6, 0., -5.2), 0.26, DARK);
    }
    // The wheel turns across the building, over the middle of the shaft.
    for x in [-0.3, 0.3] {
        beam(
            m,
            vec3(x, top - 0.1, -0.7),
            vec3(x, top - 0.1, 0.7),
            0.16,
            DARK,
        );
    }
    let hub = vec3(0., top + 0.55, 0.);
    let rim: Vec<Vec3> = (0..12)
        .map(|i| {
            let p = Vec2::from_angle(TAU * i as f32 / 12.) * 0.95;
            hub + vec3(0., p.x, p.y)
        })
        .collect();
    for i in 0..12 {
        beam(m, rim[i], rim[(i + 1) % 12], 0.13, IRON);
        if i % 2 == 0 {
            beam(m, hub, rim[i], 0.07, IRON);
        }
    }
    for x in [-0.28, 0.2] {
        beam(m, vec3(x, top, -0.35), hub + Vec3::X * x, 0.12, DARK);
        beam(m, vec3(x, top, 0.35), hub + Vec3::X * x, 0.12, DARK);
    }
    beam(m, hub + Vec3::Z * 0.95, vec3(0., 0.9, 0.12), 0.05, ROPE);
    beam(m, hub - Vec3::Z * 0.95, vec3(0., 1.1, -4.6), 0.05, ROPE);
    drum(m, vec3(0., 0.25, 0.12), (0.34, 0.4, 0.62), tone(WOOD), 9);
    drum(m, vec3(0., 0.66, 0.12), (0.42, 0.42, 0.07), tone(IRON), 9);
}
fn furnace(m: &mut Mason) {
    let brick = tone(BRICK);
    for (y, half, deep) in [
        (0., 1.25, 1.7),
        (0.5, 1.2, 1.65),
        (1., 1.14, 1.58),
        (1.5, 0.98, 1.4),
        (2., 0.76, 1.15),
        (2.5, 0.56, 0.95),
    ] {
        let color = m.tint(brick, 0.07);
        m.rough(vec3(-half, y, 0.), vec3(half, y + 0.49, deep), color, 0.012);
    }
    slab(m, (-1.35, 0., 0.), (2.7, 0.14, 2.), STONE, 0.04);
    // The mouth and the hole where the metal runs out, both cold. `world/stations.rs` draws the
    // fire and the metal.
    for x in [-0.62, 0.42] {
        slab(m, (x, 0.14, 1.6), (0.2, 0.95, 0.18), STONE, 0.05);
    }
    slab(m, (-0.7, 1.08, 1.56), (1.4, 0.2, 0.24), STONE, 0.05);
    let mouth = rectangle(vec2(-0.42, 0.2), vec2(0.42, 1.08));
    let ring = |z: f32| -> Vec<Vec3> { mouth.iter().map(|p| p.extend(z)).collect() };
    m.solid(&ring(1.5), &ring(1.62), tone(0x17120f), 0.);
    slab(m, (-0.2, 0., 1.9), (0.4, 0.16, 0.64), IRON, 0.02);
    slab(m, (-0.09, 0.1, 1.7), (0.18, 0.065, 0.8), 0x2a2624, 0.02);
    slab(m, (-0.32, 0.02, 2.5), (0.64, 0.14, 0.44), IRON, 0.03);
}
/// One storey of a thick tree, with struts that hold a floor above.
fn trunk(m: &mut Mason) {
    let bark = tone(BARK) * 0.92;
    let mut last = ring(Vec3::Y * -0.05, 0.86, 9);
    for (y, r) in [(0.35, 0.68), (1.6, 0.6), (3.05, 0.58)] {
        let mut next = ring(Vec3::Y * y, r, 9);
        for p in &mut next {
            *p += m.shake(0.03) * vec3(1., 0., 1.);
        }
        let color = m.tint(bark, 0.05);
        m.solid(&last, &next, color, 0.);
        last = next;
    }
    for i in 0..5 {
        let d = Vec2::from_angle(i as f32 * TAU / 5. + 0.4);
        let at = |r: f32, y: f32| vec3(d.x * r, y, d.y * r);
        beam(m, at(0.6, 0.35), at(1.15, -0.04), 0.26, BARK);
    }
}
/// What comes out of the roof: the trunk, a few boughs and leaves behind them.
fn crown(m: &mut Mason) {
    let bark = tone(BARK) * 0.92;
    let (a, b) = (
        ring(Vec3::Y * 3., 0.58, 9),
        ring(vec3(0.1, 6.6, -0.2), 0.4, 9),
    );
    m.solid(&a, &b, bark, 0.);
    m.solid(&b, &ring(vec3(0.1, 7.6, -0.4), 0.2, 9), bark, 0.);
    for (to, r) in [
        (vec3(-2.1, 8.2, -1.2), 1.5),
        (vec3(1.9, 8.6, -1.6), 1.6),
        (vec3(0.1, 9.6, -1.4), 1.8),
        (vec3(-0.6, 8.1, -2.7), 1.5),
    ] {
        beam(m, vec3(0.05, 6.3, -0.2), to, 0.24, BARK);
        leaves(m, to, r);
    }
}
/// Leaves in facets, light above and dark below, as on the trees of the wood.
fn leaves(m: &mut Mason, at: Vec3, r: f32) {
    let mut row = |y: f32, k: f32| -> Vec<Vec3> {
        ring(at + Vec3::Y * y * r, k * r, 7)
            .into_iter()
            .map(|p| p + m.shake(0.13 * r))
            .collect()
    };
    let rows = [
        row(-0.55, 0.5),
        row(-0.1, 0.98),
        row(0.42, 0.8),
        row(0.78, 0.26),
    ];
    for (i, w) in rows.windows(2).enumerate() {
        for k in 0..7 {
            let n = (k + 1) % 7;
            let color = m.tint(tone([0x21343a, 0x2b4448, 0x365355][i]), 0.08);
            m.face(&[w[0][k], w[0][n], w[1][n]], at, color, 0.);
            m.face(&[w[0][k], w[1][n], w[1][k]], at, color * 0.95, 0.);
        }
    }
    m.face(&rows[3], at, tone(0x3e5d5c), 0.);
}
/// Turns along the wall behind it, half under the ground.
fn waterwheel(m: &mut Mason) {
    let (hub, r) = (vec3(0., 1.35, 0.72), 2.15);
    for z in [0.3, 1.06] {
        let point = |i: usize, r: f32| {
            let p = Vec2::from_angle(TAU * i as f32 / 12.) * r;
            vec3(hub.x + p.x, hub.y + p.y, z + 0.05)
        };
        for i in 0..12 {
            beam(m, point(i, r), point(i + 1, r), 0.16, WOOD);
            beam(m, point(i, r - 0.5), point(i + 1, r - 0.5), 0.1, WOOD);
            if i % 2 == 0 {
                beam(m, vec3(hub.x, hub.y, z + 0.05), point(i, r), 0.12, DARK);
            }
        }
    }
    for i in 0..12 {
        let turn =
            Affine3A::from_rotation_translation(Quat::from_rotation_z(TAU * i as f32 / 12.), hub);
        turned(m, turn, |m| {
            slab(m, (r - 0.56, -0.04, -0.38), (0.72, 0.08, 0.86), PLANK, 0.1);
        });
    }
    m.log(
        vec3(0., 1.35, -0.3),
        vec3(0., 1.35, 1.6),
        0.16,
        tone(DARK),
        tone(PALE),
    );
    // The outer end of the axle rests on a frame.
    for x in [-0.55, 0.55] {
        beam(
            m,
            vec3(x * 1.6, -0.3, 1.5),
            vec3(x * 0.2, 1.3, 1.5),
            0.17,
            DARK,
        );
    }
    beam(m, vec3(-0.9, 0.2, 1.5), vec3(0.9, 0.2, 1.5), 0.13, WOOD);
}
/// Four sails round a hub at y 0. They stand still, a little off the straight.
fn sails(m: &mut Mason) {
    m.log(
        vec3(0., 0., -0.7),
        vec3(0., 0., 0.75),
        0.22,
        tone(DARK),
        tone(PALE),
    );
    for i in 0..4 {
        let turn = Affine3A::from_rotation_z(FRAC_PI_2 * i as f32 + 0.32);
        turned(m, turn, |m| {
            beam(m, vec3(0., 0., 0.5), vec3(0., 4.7, 0.5), 0.15, DARK);
            for x in [0.42, 0.86] {
                beam(m, vec3(x, 1., 0.5), vec3(x, 4.6, 0.5), 0.05, WOOD);
            }
            for k in 0..8 {
                let y = 1. + 0.51 * k as f32;
                beam(m, vec3(-0.2, y, 0.5), vec3(0.9, y, 0.5), 0.05, WOOD);
            }
            // Cloth is drawn over the outer part.
            let from = [1.55, 1.0, 1.9, 1.3][i as usize];
            let shape = [(0.06, from), (0.84, from + 0.2), (0.84, 4.55), (0.06, 4.55)];
            let ring = |z: f32| shape.map(|(x, y)| vec3(x, y, z));
            m.solid(&ring(0.53), &ring(0.56), tone(0xa3957c), 0.);
        });
    }
}
fn net(m: &mut Mason) {
    for x in [-1.2, 1.2] {
        beam(m, vec3(x, 0., 0.), vec3(x, 1.85, 0.), 0.1, DARK);
    }
    beam(m, vec3(-1.35, 1.82, 0.), vec3(1.35, 1.82, 0.), 0.08, WOOD);
    let at = |u: f32, v: f32| {
        // It hangs over the bar and spreads below.
        let y = 1.8 - v * (1.4 + 0.18 * (u * 7.).sin());
        vec3(
            -1.05 + 2.1 * u,
            y,
            0.06 + 0.34 * v * v + 0.05 * (u * 11.).sin() * v,
        )
    };
    let n = 9;
    for i in -4..n {
        for side in [1., -1.] {
            let k = |v: f32| {
                let u = (i as f32 + 0.5 + v * 4.) / n as f32;
                if side > 0. { u } else { 1. - u }
            };
            for s in 0..4 {
                let (v, w) = (s as f32 / 4., (s + 1) as f32 / 4.);
                let (a, b) = (k(v), k(w));
                if a.min(b) >= 0. && a.max(b) <= 1. {
                    beam(m, at(a, v), at(b, w), 0.022, ROPE);
                }
            }
        }
    }
    for i in 0..6 {
        let p = at((i as f32 + 0.5) / 6., 1.);
        ball(m, p, 0.075, &|_, _, _| tone(0x8d4a3a));
    }
}
/// Pulled up on land, bow toward +x.
fn boat(m: &mut Mason) {
    let cut = |x: f32, half: f32, keel: f32, top: f32| {
        [
            vec3(x, top, -half),
            vec3(x, keel + 0.16, -half * 0.72),
            vec3(x, keel, 0.),
            vec3(x, keel + 0.16, half * 0.72),
            vec3(x, top, half),
        ]
    };
    let cuts = [
        cut(-1.85, 0.42, 0.14, 0.62),
        cut(-0.9, 0.68, 0.03, 0.55),
        cut(0.3, 0.7, 0.02, 0.54),
        cut(1.25, 0.46, 0.08, 0.62),
        cut(1.95, 0.04, 0.32, 0.8),
    ];
    let middle = vec3(0., 0.7, 0.);
    for (i, w) in cuts.windows(2).enumerate() {
        for k in 0..4 {
            let shape = [w[0][k], w[0][k + 1], w[1][k + 1], w[1][k]];
            let color = m.tint(tone(if k == 0 || k == 3 { 0x5f7078 } else { WOOD }), 0.05);
            m.face(&shape, middle, color, 0.);
            // The same from inside.
            let inner = shape.map(|p| p + (middle - p) * vec3(0.03, 0., 0.06) + Vec3::Y * 0.02);
            m.face(&inner, middle - Vec3::Y * 9., tone(PLANK) * 0.8, 0.);
        }
        for side in [0, 4] {
            beam(m, cuts[i][side], cuts[i + 1][side], 0.075, PALE);
        }
    }
    let stern: Vec<Vec3> = cuts[0].to_vec();
    m.face(&stern, middle, tone(WOOD), 0.);
    for x in [-1.1, 0.1, 0.95] {
        let half = if x > 0.5 { 0.5 } else { 0.62 };
        slab(m, (x, 0.42, -half), (0.26, 0.05, 2. * half), WOOD, 0.06);
    }
    for z in [-0.25, 0.2] {
        beam(
            m,
            vec3(-1.5, 0.56, z),
            vec3(1.1, 0.58, z * 0.7),
            0.055,
            PALE,
        );
    }
}
/// A small lantern of timber and copper for the ridge of a large roof.
fn turret(m: &mut Mason) {
    let n = 8;
    drum(m, Vec3::Y * -1.6, (1.12, 1.12, 1.7), tone(WOOD) * 0.92, n);
    drum(m, Vec3::Y * 0.1, (1.24, 1.24, 0.14), tone(DARK), n);
    drum(m, Vec3::Y * 0.24, (0.9, 0.9, 1.25), tone(FIRE), n);
    for i in 0..n {
        let turn = Affine3A::from_rotation_y(TAU * i as f32 / n as f32);
        turned(m, turn, |m| {
            let d = Vec2::from_angle(PI / n as f32) * 1.02;
            beam(m, vec3(d.x, 0.2, d.y), vec3(d.x, 1.5, d.y), 0.15, DARK);
            let (x, w) = (0.89, 0.3);
            let ring = |x: f32| {
                [
                    vec3(x, 0.36, -w),
                    vec3(x, 0.36, w),
                    vec3(x, 1.36, w),
                    vec3(x, 1.36, -w),
                ]
            };
            m.solid(&ring(x - 0.1), &ring(x), tone(FIRE), 0.5);
            beam(m, vec3(x, 0.86, -w), vec3(x, 0.86, w), 0.05, DARK);
        });
    }
    drum(m, Vec3::Y * 1.46, (1.2, 1.2, 0.12), tone(DARK), n);
    let copper = tone(COVERS[4].color);
    let rows = [(1.54, 1.42), (2.35, 0.86), (3.1, 0.42), (4.1, 0.03)];
    for w in rows.windows(2) {
        let (low, high) = (
            ring(Vec3::Y * w[0].0, w[0].1, n),
            ring(Vec3::Y * w[1].0, w[1].1, n),
        );
        for k in 0..n {
            let i = (k + 1) % n;
            let color = m.tint(copper, 0.05);
            m.face(
                &[low[k], low[i], high[i], high[k]],
                Vec3::Y * 1.6,
                color,
                0.,
            );
        }
    }
    ball(m, Vec3::Y * 4.15, 0.12, &|_, _, _| tone(BRASS));
}
/// Two ropes on posts, sagging between them. Along x with the middle at z 0, as `rail`.
pub fn ropes(m: &mut Mason, length: f32) {
    let n = (length / 2.).round().max(1.) as usize;
    let at = |i: usize| (i as f32 / n as f32 * length).clamp(0.06, length - 0.06);
    for i in 0..=n {
        slab(m, (at(i) - 0.05, 0., -0.05), (0.1, 1.05, 0.1), DARK, 0.06);
    }
    for i in 0..n {
        for y in [0.5, 0.98] {
            let p = |t: f32| {
                let sag = 0.16 * (4. * t * (1. - t));
                vec3(at(i) + (at(i + 1) - at(i)) * t, y - sag, 0.)
            };
            for k in 0..4 {
                beam(m, p(k as f32 / 4.), p((k + 1) as f32 / 4.), 0.045, ROPE);
            }
        }
    }
}
