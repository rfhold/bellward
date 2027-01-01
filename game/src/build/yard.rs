//! Meshes that tie a building to the ground: earth against its walls, paving that breaks up at the
//! rim, edgings, beds and plants.
use super::{
    land::{Edging, Foot, Soil},
    material::*,
    shape::*,
};
use glam::{Affine3A, Quat, Vec2, Vec3, vec2, vec3};
use std::f32::consts::{FRAC_PI_8, TAU};

/// Earth that rises to a wall or a floor. x runs along it and z away from it.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Bank {
    pub foot: Foot,
    /// In centimetres.
    pub length: i32,
    /// Turn of the next side at both ends in eighths of a circle, positive round an outer corner.
    pub ends: [i8; 2],
    /// Doorways: place and half the width in centimetres.
    pub gaps: Vec<(i32, i32)>,
    pub seed: u8,
}
/// Where the face of a wall is, roughly, from the line it stands on.
const FACE: f32 = 0.24;

impl Bank {
    fn open(&self, x: f32) -> f32 {
        self.gaps
            .iter()
            .map(|g| ((x - g.0 as f32 / 100.).abs() - g.1 as f32 / 100.) / 0.4)
            .fold(1f32, f32::min)
            .clamp(0., 1.)
    }
    /// Nobody mows right at the wall. Weeds come in groups, tall in the middle, with room between.
    fn weeds(&self, m: &mut Mason, length: f32) {
        let every = match self.foot.soil {
            Soil::Grass => 0.55,
            Soil::Dirt => 0.95,
            Soil::Gravel => 1.7,
            Soil::Flags | Soil::Cobbles => 1.3,
            _ => return,
        };
        m.matter = LEAF;
        let mut x = m.random(0.05, every);
        while x < length {
            let many = 1 + (m.random(0., 1.).powi(2) * 4.5) as usize;
            for k in 0..many {
                let x = x + (k as f32 - many as f32 / 2.) * m.random(0.13, 0.24);
                let z = FACE + m.random(0.02, 0.14 + 0.07 * many as f32);
                let tall = 1.15 - 0.22 * (k as f32 - many as f32 / 2.).abs();
                let size = tall * m.random(0.45, 0.95);
                let kind = m.random(0., 1.);
                if self.open(x) < 0.7 || x < 0.05 || x > length - 0.05 {
                    continue;
                }
                m.place = Affine3A::from_scale_rotation_translation(
                    Vec3::splat(size),
                    Quat::from_rotation_y(m.random(0., TAU)),
                    vec3(x, 0.02, z),
                );
                if kind < 0.68 {
                    blades(m, 7, 0.42, 0.26, [0x37505a, 0x4f6a5c, 0x8b8f72]);
                } else {
                    dock(m);
                }
                m.place = Affine3A::IDENTITY;
            }
            x += every * m.random(0.5, 1.9) + many as f32 * 0.1;
        }
    }
    /// Rough stones under a wall in the water, down to the bed.
    fn piles(&self, m: &mut Mason, length: f32) {
        for (row, y) in [-0.02f32, -0.62, -1.25].into_iter().enumerate() {
            let mut x = m.random(-0.2, 0.1);
            while x < length {
                let half = m.random(0.24, 0.42);
                x += half;
                let sunk = 0.16 * (1. - self.open(x));
                let at = vec3(x, y - 0.55 - sunk, 0.08 + 0.13 * row as f32);
                let size = vec3(half * 1.1, 0.62, m.random(0.3, 0.4));
                cobble(m, at, size);
                x += half;
            }
        }
    }
    pub fn build(&self, m: &mut Mason) {
        m.reseed(u32::from(self.seed) + 40);
        let length = self.length as f32 / 100.;
        if self.foot.soil == Soil::Water {
            return self.piles(m, length);
        }
        let high = self.foot.high as f32 / 100.;
        let toe = FACE + 0.10 + self.foot.reach as f32 / 100. * 0.62;
        let n = (length / 0.42).round().max(1.) as usize;
        let slant = self
            .ends
            .map(|e| (f32::from(e.clamp(-3, 3)) * FRAC_PI_8).tan());
        let rows: Vec<[Vec3; 4]> = (0..=n)
            .map(|i| {
                let end = i == 0 || i == n;
                let t = i as f32 / n as f32;
                let mut by = |k: f32| if end { 0. } else { m.random(-k, k) };
                let x = t * length + by(0.08);
                let h = high * (1. + by(0.55)) * (0.1 + 0.9 * self.open(x));
                let toe = toe * (1. + by(0.38));
                // The sides of a corner meet halfway, so every row leans to its end.
                let at = |z: f32, y: f32| {
                    let lean = if i == 0 {
                        -slant[0]
                    } else if i == n {
                        slant[1]
                    } else {
                        0.
                    };
                    vec3(x + lean * z, y, z)
                };
                let mid = FACE + (toe - FACE) * (0.42 + by(0.12));
                [
                    at(0.04, h * 1.12),
                    at(FACE, h),
                    at(mid, h * (0.46 + by(0.16))),
                    at(toe, -0.014),
                ]
            })
            .collect();
        m.matter = GROUND;
        for w in rows.windows(2) {
            for k in 0..3 {
                let [a, b, c, d] = [w[0][k], w[1][k], w[1][k + 1], w[0][k + 1]];
                let under = (a + c) / 2. - Vec3::Y * 9.;
                if m.random(0., 1.) < 0.5 {
                    m.face(&[a, b, c], under, Vec3::ONE, 0.);
                    m.face(&[a, c, d], under, Vec3::ONE, 0.);
                } else {
                    m.face(&[a, b, d], under, Vec3::ONE, 0.);
                    m.face(&[b, c, d], under, Vec3::ONE, 0.);
                }
            }
        }
        self.weeds(m, length);
        m.matter = BUILT;
        if self.foot.soil.paved() {
            return;
        }
        match self.foot.family {
            // Timber stands on stones, so it stays dry.
            Some(Family::Framed) | None => {
                // Close together for a while, then none: soil and weeds hide the rest.
                let (few, many) = if self.foot.family.is_some() {
                    (0.9, 4.)
                } else {
                    (2.2, 1.6)
                };
                let mut x = m.random(-0.3, few);
                let mut left = m.random(1., many) as i32;
                while x < length - 0.05 {
                    let half = 0.09 + 0.23 * m.random(0., 1.).powi(2);
                    x += half;
                    if self.open(x) > 0.6 && x > 0.05 && x < length - 0.05 {
                        let size = vec3(
                            half,
                            half * m.random(0.55, 0.85),
                            half * m.random(0.6, 0.85),
                        );
                        let z = FACE + m.random(-0.05, 0.03) + 0.05 * (0.3 - half);
                        cobble(m, vec3(x, 0., z), size);
                    }
                    x += half * m.random(0.8, 1.15);
                    left -= 1;
                    if left <= 0 {
                        x += few * m.random(0.4, 1.5);
                        left = m.random(1., many + 1.) as i32;
                    }
                }
            }
            // Stones that came down or were left over, one large with small ones at its foot.
            Some(Family::Hard) => {
                let mut x = m.random(0.2, 1.8);
                while x < length - 0.2 {
                    if self.open(x) > 0.9 {
                        let z = FACE + m.random(0.12, 0.34);
                        let size = m.random(0.13, 0.22);
                        cobble(m, vec3(x, 0., z), vec3(size * 1.2, size * 0.8, size));
                        for side in [-1., 1.] {
                            let size = m.random(0.05, 0.1);
                            let at =
                                vec3(x + side * m.random(0.2, 0.34), 0., z + m.random(-0.05, 0.2));
                            cobble(m, at, Vec3::splat(size));
                        }
                    }
                    x += m.random(1.7, 3.4);
                }
            }
            Some(Family::Loose) => {
                let mut x = m.random(0.3, 1.4);
                while x < length - 0.2 {
                    let size = m.random(0.05, 0.1);
                    let z = toe * m.random(0.7, 1.);
                    cobble(m, vec3(x, 0., z), Vec3::splat(size));
                    x += m.random(0.8, 2.2);
                }
            }
        }
    }
}
/// A stone half sunk in the ground. `size` is half its width, its height and half its depth.
pub fn rubble(m: &mut Mason, at: Vec3, size: Vec3) {
    boulder(m, at, size, true);
}
/// The same without its underside, for the many that lie on the ground.
fn cobble(m: &mut Mason, at: Vec3, size: Vec3) {
    boulder(m, at, size, false);
}
fn boulder(m: &mut Mason, at: Vec3, size: Vec3, whole: bool) {
    let n = 6;
    let from = m.random(0., TAU);
    let mut ring = |y: f32, by: f32, uneven: f32| -> Vec<Vec3> {
        (0..n)
            .map(|i| {
                let d = Vec2::from_angle(from + TAU * i as f32 / n as f32)
                    * by
                    * (1. + m.random(-uneven, uneven));
                at + vec3(
                    d.x * size.x,
                    (y + m.random(-0.08, 0.08)) * size.y,
                    d.y * size.z,
                )
            })
            .collect()
    };
    let (low, mid, top) = (
        ring(-0.3, 0.95, 0.05),
        ring(0.42, 1., 0.14),
        ring(1., 0.62, 0.16),
    );
    let color = m.tint(tone(ROCK), 0.1);
    if whole {
        m.solid(&low, &mid, color, 0.);
        m.solid(&mid, &top, color, 0.);
        return;
    }
    m.band(&low, &mid, color);
    m.band(&mid, &top, color);
    m.face(&top, at, color, 0.);
}

/// Side of a square of paving in metres. Its stones repeat, so squares with the same stones share a mesh.
pub const SQUARE: f32 = 4.;
/// What one stone of a pattern looks like.
pub const WHOLE: u8 = 0;
/// Low, tilted, half under the soil.
pub const SUNK: u8 = 1;
/// A loose stone or pebble, not part of the pattern.
pub const LOOSE: u8 = 2;
/// Added to a look: its foot reaches those of its neighbours, so that no soil shows.
pub const FITTED: u8 = 4;
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Paving {
    pub soil: Soil,
    /// Index in the pattern, and look.
    pub stones: Vec<(u8, u8)>,
    /// The same for stones with an outline of their own, in centimetres.
    pub cut: Vec<(u8, u8, Vec<[i16; 2]>)>,
    /// Grass in the joints: place and size in centimetres.
    pub tufts: Vec<[i16; 3]>,
}
/// The room between a stone and its neighbours, less a gap.
pub fn room(soil: Soil, x: i32, z: i32) -> Vec<Vec2> {
    let at = stone_at(soil, x, z);
    let pitch = SQUARE / across(soil) as f32;
    let mut shape = rectangle(at - pitch * 1.4, at + pitch * 1.4);
    for dx in -2..=2 {
        for dz in -2..=2 {
            if (dx, dz) != (0, 0) {
                let to = stone_at(soil, x + dx, z + dz) - at;
                let normal = to.normalize();
                shape = clip(&shape, normal, normal.dot(at) + to.length() / 2. - 0.022);
            }
        }
    }
    shape
}
/// Stones along one side of a square.
pub fn across(soil: Soil) -> i32 {
    match soil {
        Soil::Flags => 6,
        Soil::Cobbles => 13,
        _ => 11,
    }
}
pub fn chance(x: i32, z: i32, salt: i32) -> f32 {
    let mut h = (x.wrapping_mul(374_761_393)
        ^ z.wrapping_mul(668_265_263)
        ^ salt.wrapping_mul(1_274_126_177)) as u32;
    h = (h ^ h >> 13).wrapping_mul(1_274_126_177);
    ((h ^ h >> 16) & 0xffff) as f32 / 65535.
}
/// Middle of a stone, from the corner of the square. Goes on evenly into the next square.
pub fn stone_at(soil: Soil, x: i32, z: i32) -> Vec2 {
    let n = across(soil);
    let pitch = SQUARE / n as f32;
    let (i, k) = (x.rem_euclid(n), z.rem_euclid(n));
    let shift = if soil == Soil::Cobbles && k % 2 == 1 {
        0.5
    } else {
        0.
    };
    let by = if soil == Soil::Cobbles { 0.66 } else { 0.62 };
    let jitter = vec2(chance(i, k, 1) - 0.5, chance(i, k, 2) - 0.5) * by;
    (vec2(x as f32 + 0.5 + shift - 0.25, z as f32 + 0.5) + jitter) * pitch
}
impl Paving {
    pub fn new(soil: Soil) -> Self {
        Self {
            soil,
            stones: vec![],
            cut: vec![],
            tufts: vec![],
        }
    }
    pub fn build(&self, m: &mut Mason) {
        let n = across(self.soil);
        for &(id, look) in &self.stones {
            let (x, z) = (i32::from(id) % n, i32::from(id) / n);
            let at = stone_at(self.soil, x, z);
            m.reseed(u32::from(id) * 7 + 3);
            if look == LOOSE {
                self.pebble(m, at);
            } else {
                self.stone(m, &room(self.soil, x, z), at, look);
            }
        }
        for (id, look, shape) in &self.cut {
            let shape: Vec<Vec2> = shape
                .iter()
                .map(|p| vec2(f32::from(p[0]), f32::from(p[1])) / 100.)
                .collect();
            m.reseed(u32::from(*id) * 7 + 3);
            let at = shape.iter().sum::<Vec2>() / shape.len() as f32;
            self.stone(m, &shape, at, *look);
        }
        m.matter = LEAF;
        for (i, &[x, z, size]) in self.tufts.iter().enumerate() {
            m.reseed(i as u32 % 9 + 60);
            m.place = Affine3A::from_scale_rotation_translation(
                Vec3::splat(f32::from(size) / 100.),
                Quat::from_rotation_y(m.random(0., TAU)),
                vec3(f32::from(x), 0., f32::from(z)) / 100.,
            );
            blades(m, 5, 0.27, 0.2, [0x37505a, 0x4f6a5c, 0x8b8f72]);
        }
        m.place = Affine3A::IDENTITY;
        m.matter = BUILT;
    }
    /// Mostly small, now and then a large one with a small one beside it.
    fn pebble(&self, m: &mut Mason, at: Vec2) {
        let size = 0.035 + 0.115 * m.random(0., 1.).powi(3);
        let at = vec3(at.x, -0.2 * size, at.y);
        let wide = size * m.random(0.95, 1.4);
        cobble(m, at, vec3(wide, size * 0.8, size));
        if size > 0.075 {
            let d = Vec2::from_angle(m.random(0., TAU)) * size * m.random(1.5, 2.1);
            let small = size * m.random(0.35, 0.55);
            cobble(m, at + vec3(d.x, 0., d.y), Vec3::splat(small));
        }
    }
    fn stone(&self, m: &mut Mason, shape: &[Vec2], at: Vec2, look: u8) {
        if shape.len() < 3 {
            return;
        }
        let fitted = look & FITTED != 0;
        let look = look & !FITTED;
        let (color, high, inset) = match self.soil {
            Soil::Flags => (m.tint(tone(FLAG), 0.09), 0.050, 0.90),
            _ => (m.tint(tone(COBBLE), 0.17), 0.056, 0.74),
        };
        if look == SUNK {
            // Large stones show a tint more, so they get less of it.
            let much = if self.soil == Soil::Flags { 0.5 } else { 1. };
            let soil = if m.random(0., 1.) < 0.5 { CLOD } else { MOSS };
            let color = color.lerp(tone(soil), much * m.random(0.25, 0.5));
            stone(m, shape, at, (0.024, 0.05), 0.84, color, fitted);
        } else {
            stone(m, shape, at, (high, 0.022), inset, color, fitted);
        }
    }
}
/// A flat stone with a worn rim. `high` is its height and how much it may tilt per metre.
fn stone(
    m: &mut Mason,
    shape: &[Vec2],
    at: Vec2,
    high: (f32, f32),
    inset: f32,
    color: Vec3,
    fitted: bool,
) {
    let slope = vec2(m.random(-1., 1.), m.random(-1., 1.)) * high.1;
    let lift = high.0 * m.random(0.8, 1.2);
    let up = |p: Vec2, y: f32| vec3(p.x, y + slope.dot(p - at), p.y);
    let rim: Vec<Vec3> = shape.iter().map(|p| up(*p, lift * 0.55)).collect();
    let low: Vec<Vec3> = if fitted {
        let out = |p: Vec2| p + (p - at).normalize_or_zero() * 0.04;
        shape
            .iter()
            .map(|p| out(*p))
            .map(|p| vec3(p.x, 0.008, p.y))
            .collect()
    } else {
        shape.iter().map(|p| vec3(p.x, -0.02, p.y)).collect()
    };
    let top: Vec<Vec3> = shape
        .iter()
        .map(|p| up(at + (*p - at) * inset, lift))
        .collect();
    m.band(&low, &rim, color * if fitted { 0.42 } else { 0.8 });
    m.band(&rim, &top, color);
    m.face(&top, vec3(at.x, -1., at.y), color, 0.);
}

/// Single stones or boards along a path: place, turn in degrees, and half the size along the path
/// and across it. In centimetres.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Treads {
    pub soil: Soil,
    pub items: Vec<[i16; 5]>,
}
impl Treads {
    pub fn build(&self, m: &mut Mason) {
        for (i, &[x, z, turn, u, v]) in self.items.iter().enumerate() {
            m.reseed(i as u32 % 11 + 5);
            let at = vec2(f32::from(x), f32::from(z)) / 100.;
            let along = Vec2::from_angle(f32::from(turn).to_radians());
            let size = vec2(f32::from(u), f32::from(v)) / 100.;
            if self.soil == Soil::Steps {
                let color = m.tint(tone(FLAG), 0.1);
                let shape = slate(m, at, along, size);
                stone(m, &shape, at, (0.05, 0.05), 0.88, color, false);
                continue;
            }
            let (a, b) = (m.random(0.03, 0.07), m.random(0.03, 0.07));
            let color = m.tint(tone(BOARDS), 0.15);
            // Sawn by hand: the ends are not square and the sides not quite parallel.
            let by: [f32; 4] = std::array::from_fn(|_| m.random(-0.035, 0.035));
            let thin: [f32; 4] = std::array::from_fn(|_| m.random(0.86, 1.04));
            let corner = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)];
            let ring = |down: f32| -> Vec<Vec3> {
                corner
                    .iter()
                    .enumerate()
                    .map(|(k, &(u, v)): (usize, &(f32, f32))| {
                        let p =
                            at + along * u * size.x * thin[k] + along.perp() * (v * size.y + by[k]);
                        vec3(p.x, if v < 0. { a } else { b } - down, p.y)
                    })
                    .collect()
            };
            m.solid(&ring(0.05), &ring(0.), color, 0.);
        }
    }
}
/// A flat stone as it was found.
pub fn slate(m: &mut Mason, at: Vec2, along: Vec2, size: Vec2) -> Vec<Vec2> {
    let n = 7 + (m.random(0., 1.) * 2.99) as usize;
    let from = m.random(0., TAU);
    let shape = (0..n)
        .map(|k| {
            let a = from + TAU * (k as f32 + m.random(-0.28, 0.28)) / n as f32;
            let d = Vec2::from_angle(a) * m.random(0.84, 1.14);
            at + along * d.x * size.x + along.perp() * d.y * size.y
        })
        .collect();
    hull(shape)
}

/// What holds a bed together, along a line of points in centimetres. Logs and boards run along x.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Rim {
    pub edging: Edging,
    pub line: Vec<[i16; 2]>,
    pub seed: u8,
}
impl Rim {
    pub fn build(&self, m: &mut Mason) {
        m.reseed(u32::from(self.seed) + 90);
        let line: Vec<Vec2> = self
            .line
            .iter()
            .map(|p| vec2(f32::from(p[0]), f32::from(p[1])) / 100.)
            .collect();
        let length: f32 = line.windows(2).map(|w| w[0].distance(w[1])).sum();
        match self.edging {
            Edging::None => {}
            Edging::Stones => {
                // Large and small ones as they came, a few askew and a few gone.
                let mut left = m.random(0.03, 0.1);
                for w in line.windows(2) {
                    let long = w[0].distance(w[1]);
                    let along = (w[1] - w[0]) / long.max(1e-6);
                    while left < long {
                        let half = 0.085 + 0.1 * m.random(0., 1.).powi(2);
                        let p =
                            w[0] + along * (left + half) + along.perp() * m.random(-0.045, 0.045);
                        let turn = m.random(-0.4, 0.4) - along.to_angle();
                        let size = vec3(
                            half * 1.1,
                            half * m.random(0.85, 1.35),
                            m.random(0.085, 0.135),
                        );
                        let sunk = m.random(-0.04, 0.);
                        if m.random(0., 1.) > 0.05 {
                            m.place = Affine3A::from_rotation_translation(
                                Quat::from_rotation_y(turn),
                                vec3(p.x, sunk, p.y),
                            );
                            cobble(m, Vec3::ZERO, size);
                            m.place = Affine3A::IDENTITY;
                        }
                        left += half * 2. * m.random(0.92, 1.12);
                    }
                    left -= long;
                }
            }
            Edging::Logs => {
                // Two logs end to end where one is too short.
                let n = (length / 2.4).ceil().max(1.) as usize;
                for i in 0..n {
                    let at = |k: usize| length * k as f32 / n as f32;
                    let color = m.tint(tone(BARK), 0.1);
                    let radius = m.random(0.085, 0.115);
                    let (a, b) = (m.random(0.04, 0.09), m.random(0.04, 0.09));
                    let side = [m.random(-0.03, 0.03), m.random(-0.03, 0.03)];
                    m.log(
                        vec3(at(i) - 0.08, a, side[0]),
                        vec3(at(i + 1) + 0.08, b, side[1]),
                        radius,
                        color,
                        tone(PALE),
                    );
                }
                let n = (length / 1.4).ceil() as usize;
                for i in 0..=n {
                    let x = i as f32 / n as f32 * length + m.random(-0.12, 0.12);
                    let x = x.clamp(0.16, length - 0.16);
                    let top = m.random(0.17, 0.29);
                    let color = m.tint(tone(DARK), 0.08);
                    let low = vec3(x - 0.035, -0.02, 0.09);
                    m.rough(low, vec3(x + 0.035, top, 0.16), color, 0.012);
                }
            }
            Edging::Boards => {
                let color = m.tint(tone(WOOD), 0.08);
                let high = m.random(0.18, 0.22);
                let low = vec3(-0.03, -0.02, -0.03);
                m.rough(low, vec3(length + 0.03, high, 0.03), color, 0.016);
                for x in [0., length] {
                    let color = m.tint(tone(DARK), 0.08);
                    let top = m.random(0.24, 0.30);
                    let low = vec3(x - 0.05, -0.02, -0.05);
                    m.rough(low, vec3(x + 0.05, top, 0.05), color, 0.012);
                }
            }
        }
    }
}
/// The raised soil of a bed. The outline is convex.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Mound {
    pub outline: Vec<[i16; 2]>,
    /// Dug in rows.
    pub rows: bool,
}
/// Distance between dug rows.
pub const ROW: f32 = 0.52;
/// The rows of a bed, along its longer side.
pub fn rows(outline: &[Vec2]) -> Vec<(Vec2, Vec2)> {
    let low = outline
        .iter()
        .copied()
        .reduce(Vec2::min)
        .unwrap_or_default();
    let high = outline
        .iter()
        .copied()
        .reduce(Vec2::max)
        .unwrap_or_default();
    let size = high - low;
    let wide = size.x >= size.y;
    let (long, deep) = if wide {
        (size.x, size.y)
    } else {
        (size.y, size.x)
    };
    let n = (deep / ROW).floor().max(1.);
    (0..n as usize)
        .filter_map(|i| {
            let v = (i as f32 + 0.5) / n * deep;
            let strip = |a: f32, b: f32| {
                if wide {
                    rectangle(low + vec2(0., a), low + vec2(long, b))
                } else {
                    rectangle(low + vec2(a, 0.), low + vec2(b, long))
                }
            };
            let part = within(strip(v - 0.02, v + 0.02), outline);
            let a = part.iter().copied().reduce(Vec2::min)?;
            let b = part.iter().copied().reduce(Vec2::max)?;
            let (mut a, mut b) = (a, b);
            if wide {
                (a.y, b.y) = (low.y + v, low.y + v);
            } else {
                (a.x, b.x) = (low.x + v, low.x + v);
            }
            let d = (b - a).normalize_or_zero() * 0.22;
            (a.distance(b) > 0.7).then_some((a + d, b - d))
        })
        .collect()
}
/// Both outlines at once. The second is convex.
pub fn within(mut a: Vec<Vec2>, b: &[Vec2]) -> Vec<Vec2> {
    let middle = b.iter().sum::<Vec2>() / b.len().max(1) as f32;
    for (i, p) in b.iter().enumerate() {
        let n = (b[(i + 1) % b.len()] - *p).perp().normalize_or_zero();
        let n = if n.dot(middle - *p) > 0. { -n } else { n };
        a = clip(&a, n, n.dot(*p));
    }
    a
}
impl Mound {
    pub fn build(&self, m: &mut Mason) {
        let outline: Vec<Vec2> = self
            .outline
            .iter()
            .map(|p| vec2(f32::from(p[0]), f32::from(p[1])) / 100.)
            .collect();
        let middle = outline.iter().sum::<Vec2>() / outline.len() as f32;
        m.matter = GROUND;
        let long = |a: Vec2, b: Vec2| (a.distance(b) / 0.55).ceil().max(1.) as usize;
        if self.rows {
            for (a, b) in rows(&outline) {
                let along = (b - a).normalize();
                let n = long(a, b);
                let cuts: Vec<[Vec3; 3]> = (0..=n)
                    .map(|i| {
                        let p = a.lerp(b, i as f32 / n as f32);
                        let h = if i == 0 || i == n {
                            0.02
                        } else {
                            m.random(0.10, 0.15)
                        };
                        let w = along.perp() * m.random(0.19, 0.23);
                        let top = p + along.perp() * m.random(-0.03, 0.03);
                        [
                            vec3(p.x - w.x, -0.01, p.y - w.y),
                            vec3(top.x, h, top.y),
                            vec3(p.x + w.x, -0.01, p.y + w.y),
                        ]
                    })
                    .collect();
                for w in cuts.windows(2) {
                    for k in 0..2 {
                        let under = (w[0][1] + w[1][1]) / 2. - Vec3::Y * 0.4;
                        m.face(&[w[0][k], w[1][k], w[1][k + 1]], under, Vec3::ONE, 0.);
                        m.face(&[w[0][k], w[1][k + 1], w[0][k + 1]], under, Vec3::ONE, 0.);
                    }
                }
            }
        } else {
            let rim: Vec<Vec2> = outline
                .iter()
                .enumerate()
                .flat_map(|(i, &a)| {
                    let b = outline[(i + 1) % outline.len()];
                    let n = long(a, b);
                    (0..n).map(move |k| a.lerp(b, k as f32 / n as f32))
                })
                .collect();
            let ring = |m: &mut Mason, by: f32, y: f32| -> Vec<Vec3> {
                rim.iter()
                    .map(|p| {
                        let d = *p - middle;
                        let q = middle
                            + d * (1. - by / d.length().max(by))
                            + vec2(m.random(-0.04, 0.04), 0.);
                        vec3(q.x, y * m.random(0.8, 1.2), q.y)
                    })
                    .collect()
            };
            let (low, mid) = (ring(m, 0., 0.03), ring(m, 0.32, 0.11));
            let top = vec3(middle.x, 0.15, middle.y);
            let under = top - Vec3::Y * 4.;
            for i in 0..rim.len() {
                let k = (i + 1) % rim.len();
                m.face(&[low[i], low[k], mid[k]], under, Vec3::ONE, 0.);
                m.face(&[low[i], mid[k], mid[i]], under, Vec3::ONE, 0.);
                m.face(&[mid[i], mid[k], top], under, Vec3::ONE, 0.);
            }
        }
        m.matter = BUILT;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Plant {
    Bush,
    Grass,
    /// 0 pale, 1 gold, 2 red, 3 violet.
    Flowers(u8),
    Lavender,
    Cabbage,
    Leek,
    /// Climbs a wall behind it, toward -z.
    Ivy,
}
impl Plant {
    pub fn named(name: &str) -> Option<Self> {
        Some(match name {
            "bush" => Plant::Bush,
            "grass" => Plant::Grass,
            "flowers" => Plant::Flowers(0),
            "flowers-gold" => Plant::Flowers(1),
            "flowers-red" => Plant::Flowers(2),
            "flowers-violet" => Plant::Flowers(3),
            "lavender" => Plant::Lavender,
            "cabbage" => Plant::Cabbage,
            "leek" => Plant::Leek,
            "ivy" => Plant::Ivy,
            _ => return None,
        })
    }
    pub fn build(self, m: &mut Mason, variant: u8) {
        m.reseed(u32::from(variant) * 17 + 300);
        m.matter = LEAF;
        match self {
            Plant::Bush => bush(m),
            Plant::Grass => blades(m, 9, 0.42, 0.3, [0x37505a, 0x5f7a62, 0x8b8f72]),
            Plant::Leek => blades(m, 7, 0.36, 0.16, [0x3f5f58, 0x5f8a72, 0x9ab08c]),
            Plant::Flowers(c) => {
                blades(m, 6, 0.2, 0.34, [0x37505a, 0x4f6a5c, 0x7c8a6a]);
                let c = tone([0xe8d6c8, 0xd9a94e, 0xb8504a, 0x8d74b8][usize::from(c % 4)]);
                for i in 0..7 {
                    let at = Vec2::from_angle(i as f32 * 2.4) * 0.2 * m.random(0.2, 1.);
                    let tall = m.random(0.2, 0.36);
                    let head = stem(m, at, tall, at * 0.4);
                    let c = c * m.random(0.8, 1.1);
                    for h in 0..5 {
                        let d = Vec2::from_angle(h as f32 * TAU / 5. + i as f32) * 0.062;
                        let (d, side) = (vec3(d.x, 0.022, d.y), vec3(-d.y, 0., d.x) * 0.62);
                        m.leaf(
                            [head, head + d + side * 0.6, head + d - side * 0.6],
                            [c * 0.72, c, c],
                            [tall; 3],
                        );
                    }
                }
            }
            Plant::Lavender => {
                blades(m, 9, 0.2, 0.3, [0x3c5056, 0x5c7468, 0x7e8c78]);
                for i in 0..11 {
                    let at = Vec2::from_angle(i as f32 * 2.4) * 0.17 * m.random(0.2, 1.);
                    let tall = m.random(0.24, 0.38);
                    let head = stem(m, at, tall, at * 0.9);
                    let c = tone(0x7d6bb0) * m.random(0.8, 1.15);
                    let up = vec3(at.x * 0.4, 0.13, at.y * 0.4);
                    for side in [Vec3::X, Vec3::Z] {
                        let w = side * 0.026;
                        m.leaf(
                            [head - w, head + w, head + up],
                            [c * 0.8, c * 0.8, c * 1.1],
                            [tall, tall, tall + 0.1],
                        );
                    }
                }
            }
            Plant::Cabbage => {
                for i in 0..11 {
                    let a = i as f32 * 2.4;
                    let d = Vec2::from_angle(a);
                    let (d, side) = (vec3(d.x, 0., d.y), vec3(-d.y, 0., d.x));
                    let inner = i as f32 / 11.;
                    let (out, up) = (0.24 - 0.17 * inner, 0.06 + 0.13 * inner);
                    let c = tone(0x5d7f68).lerp(tone(0x9db58a), inner) * m.random(0.88, 1.1);
                    let root = Vec3::Y * 0.02;
                    let (l, r) = (
                        d * out * 0.7 + side * 0.10 + Vec3::Y * up,
                        d * out * 0.7 - side * 0.10 + Vec3::Y * up,
                    );
                    let tip = d * out + Vec3::Y * (up + 0.02);
                    m.leaf([root, l, tip], [c * 0.5, c, c * 1.1], [0., 0.02, 0.03]);
                    m.leaf(
                        [root, tip, r],
                        [c * 0.5, c * 1.1, c * 0.85],
                        [0., 0.03, 0.02],
                    );
                }
            }
            Plant::Ivy => {
                for i in 0..96 {
                    let y = m.random(0., 1.).powf(1.5) * 2.7;
                    let wide = 0.95 * (1. - y / 3.1) + 0.12 * (y * 5. + f32::from(variant)).sin();
                    let at = vec3(m.random(-wide, wide), y + 0.02, 0.03 + m.random(0., 0.07));
                    let size = m.random(0.09, 0.16);
                    let c = tone(0x3a5648).lerp(tone(0x6e8a5e), m.random(0., 1.).powi(2))
                        * if i % 9 == 0 { 1.25 } else { 1. };
                    let turn = m.random(-0.7, 0.7);
                    let down = vec3(turn.sin(), -turn.cos(), 0.35) * size;
                    let side = vec3(turn.cos(), turn.sin(), 0.) * size * 0.62;
                    m.leaf(
                        [at, at + down * 0.45 + side, at + down],
                        [c * 0.75, c, c],
                        [0., 0.012, 0.02],
                    );
                    m.leaf(
                        [at, at + down, at + down * 0.45 - side],
                        [c * 0.6, c * 0.8, c * 0.75],
                        [0., 0.02, 0.012],
                    );
                }
            }
        }
        m.matter = BUILT;
    }
}
fn stem(m: &mut Mason, at: Vec2, tall: f32, lean: Vec2) -> Vec3 {
    let root = vec3(at.x, -0.01, at.y);
    let head = root + vec3(lean.x, tall, lean.y);
    let c = tone(0x4f6a5c);
    m.leaf(
        [root - Vec3::X * 0.011, root + Vec3::X * 0.011, head],
        [c * 0.6, c * 0.6, c],
        [0., 0., tall],
    );
    head
}
/// Broad leaves close to the ground.
fn dock(m: &mut Mason) {
    for i in 0..7 {
        let d = Vec2::from_angle(i as f32 * 2.4 + m.random(-0.3, 0.3));
        let (d, side) = (vec3(d.x, 0., d.y), vec3(-d.y, 0., d.x));
        let long = m.random(0.2, 0.36);
        let up = Vec3::Y * long * m.random(0.35, 0.8);
        let (mid, tip) = (d * long * 0.55 + up, d * long + up * 0.7);
        let w = side * long * 0.24;
        let c = tone(0x3c5a4c).lerp(tone(0x6f8a62), m.random(0., 1.));
        m.leaf(
            [Vec3::ZERO, mid - w, tip],
            [c * 0.5, c * 0.85, c * 0.95],
            [0., 0.04, 0.06],
        );
        m.leaf(
            [Vec3::ZERO, tip, mid + w],
            [c * 0.5, c * 1.05, c],
            [0., 0.06, 0.04],
        );
    }
}
/// Upright leaves round a point, folded along the middle.
fn blades(m: &mut Mason, n: usize, tall: f32, spread: f32, colors: [u32; 3]) {
    let [dark, light, dry] = colors.map(tone);
    for i in 0..n {
        let d = Vec2::from_angle(i as f32 * 2.4 + m.random(0., 1.));
        let d = vec3(d.x, 0., d.y);
        let root = d * spread * 0.4 * m.random(0., 1.) - Vec3::Y * 0.01;
        let long = tall * m.random(0.65, 1.2);
        let lean = d * spread * m.random(0.5, 1.6);
        let mid = root + Vec3::Y * long * 0.6 + lean * 0.34;
        let tip = root + Vec3::Y * long * 0.92 + lean;
        let w = vec3(d.z, 0., -d.x) * (long * 0.095).max(0.018);
        let c = dark
            .lerp(light, m.random(0., 1.))
            .lerp(dry, m.random(0., 1.).powi(2) * 0.5);
        m.leaf(
            [root, mid - w, tip],
            [c * 0.42, c * 0.8, c * 0.9],
            [0., 0.3 * long, long],
        );
        m.leaf(
            [root, tip, mid + w],
            [c * 0.45, c * 1.1, c],
            [0., long, 0.3 * long],
        );
    }
}
/// A shrub of two or three uneven clumps, dark below and light on top.
fn bush(m: &mut Mason) {
    let clumps = 2 + usize::from(m.random(0., 1.) > 0.4);
    let from = m.random(0., TAU);
    for c in 0..clumps {
        let d = Vec2::from_angle(from + c as f32 * TAU / clumps as f32) * m.random(0.1, 0.19);
        let size = vec3(
            m.random(0.2, 0.29),
            m.random(0.2, 0.32),
            m.random(0.2, 0.27),
        );
        let middle = vec3(d.x, size.y * m.random(0.75, 1.2), d.y);
        let n = 34;
        for i in 0..n {
            // Evenly over a ball, but none below.
            let y = 1. - 1.55 * (i as f32 + 0.5) / n as f32;
            let a = i as f32 * 2.4 + m.random(-0.3, 0.3);
            let r = (1. - y * y).max(0.).sqrt();
            let normal = vec3(a.cos() * r, y, a.sin() * r);
            let at = middle + normal * size * m.random(0.82, 1.12);
            // Leaves point up and out, each with its own twist.
            let twist = m.random(-0.9, 0.9);
            let side = normal.cross(Vec3::Y).normalize_or(Vec3::X);
            let up = side.cross(normal);
            let along = (up * twist.cos() + side * twist.sin() + normal * 0.55).normalize();
            let wide = along.cross(normal).normalize_or(side);
            let long = m.random(0.11, 0.18);
            let light = (0.42 + 0.5 * y + m.random(-0.22, 0.3)).clamp(0., 1.);
            let c = tone(0x2b443f).lerp(tone(0x6b8763), light);
            let bend = at.y * 0.25;
            let (root, tip) = (at - along * long * 0.4, at + along * long);
            let mid = at + along * long * 0.2 + normal * 0.012;
            m.leaf(
                [root, mid - wide * long * 0.42, tip],
                [c * 0.62, c * 0.9, c],
                [bend; 3],
            );
            m.leaf(
                [root, tip, mid + wide * long * 0.42],
                [c * 0.5, c * 0.8, c * 0.72],
                [bend; 3],
            );
        }
    }
}
const ROCK: u32 = 0x74726f;
const FLAG: u32 = 0x7f7d7c;
const COBBLE: u32 = 0x737172;
const CLOD: u32 = 0x5c4a42;
const MOSS: u32 = 0x4f6052;
const BOARDS: u32 = 0x6f5a49;
