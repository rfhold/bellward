//! Flat-shaded meshes from convex solids, and the polygon cuts that walls and roofs need.
use super::material::Wear;
use glam::{Affine3A, Vec2, Vec3, vec2, vec3};
use std::collections::HashMap;

/// 20 bytes. Color is sRGB; its last byte is glow. The last byte of the normal is unused.
#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Corner {
    pub position: [f32; 3],
    pub normal: [i8; 4],
    pub color: [u8; 4],
}
#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub corners: Vec<Corner>,
    pub indices: Vec<u32>,
}
/// Builds a mesh. Its random numbers depend only on the seed, so a recipe always gives the same mesh.
pub struct Mason {
    pub mesh: Mesh,
    /// Applied to everything that is added.
    pub place: Affine3A,
    /// How the shader treats what is added: `BUILT`, `STRAW`, `SPLIT`, `GROUND` or `LEAF`.
    pub matter: i8,
    /// Builders may ask it for holes and drifts. The paint follows in `weathered`.
    pub wear: Wear,
    seed: u32,
}
pub const BUILT: i8 = 0;
/// Colored by its place, like the turf and the paths.
pub const GROUND: i8 = 60;
/// Lit from any side, and moves in the wind.
pub const LEAF: i8 = 127;
/// Straw that runs one of the eight ways. The way is added.
pub const STRAW: i8 = 8;
/// Split wood, with the way of its grain added like that of straw.
pub const SPLIT: i8 = 16;
/// Metres of sway for the largest lean a leaf can have.
pub const SWAY: f32 = 2.;
/// The camera looks down at 48 degrees, so it never sees a face that points further down than this.
const UNSEEN: f32 = -0.68;

pub fn tone(color: u32) -> Vec3 {
    vec3(
        (color >> 16 & 255) as f32,
        (color >> 8 & 255) as f32,
        (color & 255) as f32,
    ) / 255.
}
impl Mason {
    pub fn new(seed: u32) -> Self {
        Self {
            mesh: Mesh::default(),
            place: Affine3A::IDENTITY,
            matter: BUILT,
            wear: Wear::Kept,
            seed: seed.wrapping_mul(0x9e37_79b9) | 1,
        }
    }
    pub fn reseed(&mut self, seed: u32) {
        self.seed = seed.wrapping_mul(0x9e37_79b9).wrapping_add(0x51ed) | 1;
        self.random(0., 1.);
    }
    pub fn random(&mut self, low: f32, high: f32) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        low + (high - low) * ((self.seed >> 8) as f32 / (1 << 24) as f32)
    }
    /// The color a little lighter or darker, warmer or cooler.
    pub fn tint(&mut self, color: Vec3, by: f32) -> Vec3 {
        let k = 1. + self.random(-by, by);
        let w = self.random(-by, by) * 0.25;
        color * k * vec3(1. + w, 1., 1. - w)
    }
    /// A flat convex face, turned away from `inside`.
    pub fn face(&mut self, points: &[Vec3], inside: Vec3, color: Vec3, glow: f32) {
        let mut normal = Vec3::ZERO;
        for (i, a) in points.iter().enumerate() {
            normal += a.cross(points[(i + 1) % points.len()]);
        }
        let area = normal.length();
        if area < 1e-5 {
            return;
        }
        let middle = points.iter().sum::<Vec3>() / points.len() as f32;
        let out = normal.dot(middle - inside) >= 0.;
        let normal = self.place.transform_vector3(normal / area).normalize();
        let normal = normal * if out { 1. } else { -1. };
        if normal.y < UNSEEN {
            return;
        }
        let first = self.mesh.corners.len() as u32;
        let byte = |v: f32| (v.clamp(0., 1.) * 255. + 0.5) as u8;
        let snorm = |v: f32| (v * 127.).round() as i8;
        for p in points {
            self.mesh.corners.push(Corner {
                position: self.place.transform_point3(*p).to_array(),
                normal: [
                    snorm(normal.x),
                    snorm(normal.y),
                    snorm(normal.z),
                    self.matter,
                ],
                color: [byte(color.x), byte(color.y), byte(color.z), byte(glow)],
            });
        }
        for i in 2..points.len() as u32 {
            let [b, c] = if out { [i - 1, i] } else { [i, i - 1] };
            self.mesh.indices.extend([first, first + b, first + c]);
        }
    }
    /// A convex face with a normal and a color for each corner, for soft shapes.
    pub fn skin(&mut self, points: &[(Vec3, Vec3, Vec3)]) {
        let mut flat = Vec3::ZERO;
        for (i, a) in points.iter().enumerate() {
            flat += a.0.cross(points[(i + 1) % points.len()].0);
        }
        if flat.length() < 1e-5 {
            return;
        }
        let first = self.mesh.corners.len() as u32;
        for (p, normal, color) in points {
            let n = self.place.transform_vector3(*normal).normalize_or(Vec3::Y) * 127.;
            let c = color.clamp(Vec3::ZERO, Vec3::ONE) * 255. + 0.5;
            self.mesh.corners.push(Corner {
                position: self.place.transform_point3(*p).to_array(),
                normal: [n.x as i8, n.y as i8, n.z as i8, self.matter],
                color: [c.x as u8, c.y as u8, c.z as u8, 0],
            });
        }
        let out = flat.dot(points[0].1) >= 0.;
        for i in 2..points.len() as u32 {
            let [b, c] = if out { [i - 1, i] } else { [i, i - 1] };
            self.mesh.indices.extend([first, first + b, first + c]);
        }
    }
    /// How many corners there are, to hand to `wash` later.
    pub fn mark(&self) -> usize {
        self.mesh.corners.len()
    }
    /// Paints over all corners since a mark, by their place in the mesh. Lamps keep their color.
    pub fn wash(&mut self, from: usize, paint: impl Fn(Vec3) -> Vec3) {
        for c in &mut self.mesh.corners[from..] {
            if c.color[3] == 0 {
                let by = paint(Vec3::from(c.position));
                for (c, k) in c.color.iter_mut().zip(by.to_array()) {
                    *c = (f32::from(*c) * k + 0.5).clamp(0., 255.) as u8;
                }
            }
        }
    }
    /// A leaf seen from both sides. `lean` is how far each corner moves in a full wind, in metres.
    pub fn leaf(&mut self, points: [Vec3; 3], colors: [Vec3; 3], lean: [f32; 3]) {
        let first = self.mesh.corners.len() as u32;
        let byte = |v: f32| (v.clamp(0., 1.) * 255. + 0.5) as u8;
        for ((p, c), lean) in points.into_iter().zip(colors).zip(lean) {
            self.mesh.corners.push(Corner {
                position: self.place.transform_point3(p).to_array(),
                normal: [0, 127, 0, self.matter],
                color: [byte(c.x), byte(c.y), byte(c.z), byte(lean / SWAY)],
            });
        }
        self.mesh
            .indices
            .extend([0, 1, 2, 0, 2, 1].map(|i| first + i));
    }
    /// A convex solid between two rings with the same number of points.
    pub fn solid(&mut self, low: &[Vec3], high: &[Vec3], color: Vec3, glow: f32) {
        let n = low.len();
        let inside = low.iter().chain(high).sum::<Vec3>() / (2 * n) as f32;
        self.face(low, inside, color, glow);
        self.face(high, inside, color, glow);
        for i in 0..n {
            let k = (i + 1) % n;
            self.face(&[low[i], low[k], high[k], high[i]], inside, color, glow);
        }
    }
    /// Only the sides of such a solid, where nobody sees its ends.
    pub fn band(&mut self, low: &[Vec3], high: &[Vec3], color: Vec3) {
        let n = low.len();
        let inside = low.iter().chain(high).sum::<Vec3>() / (2 * n) as f32;
        for i in 0..n {
            let k = (i + 1) % n;
            self.face(&[low[i], low[k], high[k], high[i]], inside, color, 0.);
        }
    }
    pub fn block(&mut self, low: Vec3, high: Vec3, color: Vec3) {
        self.rough(low, high, color, 0.);
    }
    /// A box whose corners are off by up to `uneven`.
    pub fn rough(&mut self, low: Vec3, high: Vec3, color: Vec3, uneven: f32) {
        let ring = |m: &mut Self, y: f32| {
            [
                (low.x, low.z),
                (high.x, low.z),
                (high.x, high.z),
                (low.x, high.z),
            ]
            .map(|(x, z)| vec3(x, y, z) + m.shake(uneven))
        };
        let (a, b) = (ring(self, low.y), ring(self, high.y));
        self.solid(&a, &b, color, 0.);
    }
    pub fn shake(&mut self, by: f32) -> Vec3 {
        if by == 0. {
            return Vec3::ZERO;
        }
        vec3(
            self.random(-by, by),
            self.random(-by, by) * 0.6,
            self.random(-by, by),
        )
    }
    /// An outline in x and y, pushed out along z.
    pub fn panel(&mut self, outline: &[Vec2], (back, front): (f32, f32), color: Vec3, uneven: f32) {
        if outline.len() < 3 {
            return;
        }
        let ring = |m: &mut Self, z: f32| -> Vec<Vec3> {
            outline
                .iter()
                .map(|p| p.extend(z) + m.shake(uneven))
                .collect()
        };
        let (a, b) = (ring(self, back), ring(self, front));
        self.solid(&a, &b, color, 0.);
    }
    /// A panel with broad cut edges front and back. The front leans a little, as stone does.
    pub fn boss(&mut self, outline: &[Vec2], depth: (f32, f32), color: Vec3, cut: f32) {
        self.boss_in(outline, depth, color, cut, &|_, _| false);
    }
    /// The same without the sides that lie in a joint, which nobody sees.
    pub fn boss_in(
        &mut self,
        outline: &[Vec2],
        (back, front): (f32, f32),
        color: Vec3,
        cut: f32,
        hidden: &dyn Fn(Vec2, Vec2) -> bool,
    ) {
        if outline.len() < 3 {
            return;
        }
        let small = inset(outline, cut);
        let lean = [self.random(-0.02, 0.02), self.random(-0.02, 0.02)];
        let n = outline.len() as f32;
        let middle = outline.iter().sum::<Vec2>() / n;
        let ring = |of: &[Vec2], z: f32, tilt: f32| -> Vec<Vec3> {
            of.iter()
                .map(|p| {
                    let d = *p - middle;
                    p.extend(z + tilt * (d.x * lean[0] + d.y * lean[1]).clamp(-0.02, 0.02))
                })
                .collect()
        };
        let deep = (cut * 0.6).min((front - back) * 0.3);
        let rings = [
            ring(&small, back, 1.),
            ring(outline, back + deep, 0.),
            ring(outline, front - deep, 0.),
            ring(&small, front, 1.),
        ];
        let inside = middle.extend((back + front) / 2.);
        self.face(&rings[0], inside, color, 0.);
        self.face(&rings[3], inside, color, 0.);
        for (ring, w) in rings.windows(2).enumerate() {
            for i in 0..outline.len() {
                let k = (i + 1) % outline.len();
                if ring == 1 && hidden(outline[i], outline[k]) {
                    continue;
                }
                let edge = &w[0][i].z != &w[1][i].z;
                // Worn edges are paler than what they frame.
                let color = if edge { color * 1.13 } else { color };
                self.face(&[w[0][i], w[0][k], w[1][k], w[1][i]], inside, color, 0.);
            }
        }
    }
    /// A column whose upper and lower rim is cut off.
    pub fn drumstone(&mut self, outline: &[Vec2], (low, high): (f32, f32), color: Vec3, cut: f32) {
        let small = inset(outline, cut);
        let ring =
            |of: &[Vec2], y: f32| -> Vec<Vec3> { of.iter().map(|p| vec3(p.x, y, p.y)).collect() };
        let cut = cut.min((high - low) * 0.3);
        let (a, b) = (ring(outline, low), ring(outline, high - cut));
        let c = ring(&small, high);
        let inside = a.iter().chain(&c).sum::<Vec3>() / (a.len() + c.len()) as f32;
        self.face(&c, inside, color, 0.);
        for i in 0..a.len() {
            let k = (i + 1) % a.len();
            self.face(&[a[i], a[k], b[k], b[i]], inside, color, 0.);
            self.face(&[b[i], b[k], c[k], c[i]], inside, color * 1.13, 0.);
        }
    }
    /// An outline in x and z, from one height to another.
    pub fn column(&mut self, outline: &[Vec2], (low, high): (f32, f32), color: Vec3, uneven: f32) {
        let ring = |m: &mut Self, y: f32| -> Vec<Vec3> {
            outline
                .iter()
                .map(|p| vec3(p.x, y, p.y) + m.shake(uneven))
                .collect()
        };
        let (a, b) = (ring(self, low), ring(self, high));
        self.solid(&a, &b, color, 0.);
    }
    /// A round bar with paler ends.
    pub fn log(&mut self, a: Vec3, b: Vec3, radius: f32, color: Vec3, end: Vec3) {
        let along = (b - a).normalize();
        let side = along.cross(Vec3::Y).normalize_or(Vec3::X);
        let up = side.cross(along);
        let ring = |at: Vec3| -> Vec<Vec3> {
            (0..8)
                .map(|i| {
                    let t = std::f32::consts::TAU * (i as f32 + 0.5) / 8.;
                    at + (side * t.cos() + up * t.sin()) * radius
                })
                .collect()
        };
        let (low, high) = (ring(a), ring(b));
        let inside = (a + b) / 2.;
        self.face(&low, inside, end, 0.);
        self.face(&high, inside, end, 0.);
        for i in 0..8 {
            let k = (i + 1) % 8;
            self.face(&[low[i], low[k], high[k], high[i]], inside, color, 0.);
        }
    }
}

/// A convex outline drawn in from its box by up to `by`, with as many corners as before.
pub fn inset(outline: &[Vec2], by: f32) -> Vec<Vec2> {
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
    let (middle, half) = ((low + high) / 2., (high - low).max(Vec2::splat(1e-3)) / 2.);
    let k = (half - Vec2::splat(by)).max(half * 0.6) / half;
    outline.iter().map(|p| middle + (*p - middle) * k).collect()
}
/// Soft noise from 0 to 1, with one blot for each metre of `p`.
pub fn drift(p: Vec2, salt: i32) -> f32 {
    let (cell, f) = (p.floor(), p - p.floor());
    let f = f * f * (3. - 2. * f);
    let at = |x: i32, y: i32| super::yard::chance(cell.x as i32 + x, cell.y as i32 + y, salt);
    let row = |y: i32| at(0, y) + (at(1, y) - at(0, y)) * f.x;
    row(0) + (row(1) - row(0)) * f.y
}
/// The part of a convex outline where `normal . p <= limit`.
pub fn clip(outline: &[Vec2], normal: Vec2, limit: f32) -> Vec<Vec2> {
    let mut out = Vec::with_capacity(outline.len() + 1);
    for (i, &a) in outline.iter().enumerate() {
        let b = outline[(i + 1) % outline.len()];
        let (u, v) = (normal.dot(a) - limit, normal.dot(b) - limit);
        if u <= 0. {
            out.push(a);
        }
        if (u < 0. && v > 0.) || (u > 0. && v < 0.) {
            out.push(a.lerp(b, u / (u - v)));
        }
    }
    out.dedup_by(|a, b| a.distance_squared(*b) < 1e-8);
    if out.len() > 2 && out[0].distance_squared(out[out.len() - 1]) < 1e-8 {
        out.pop();
    }
    if area(&out) < 1e-4 { vec![] } else { out }
}
pub fn area(outline: &[Vec2]) -> f32 {
    let mut sum = 0.;
    for (i, a) in outline.iter().enumerate() {
        sum += a.perp_dot(outline[(i + 1) % outline.len()]);
    }
    sum.abs() / 2.
}
/// The outline without the convex region that all `planes` hold.
pub fn subtract(outline: Vec<Vec2>, planes: &[(Vec2, f32)]) -> Vec<Vec<Vec2>> {
    let whole = outline.clone();
    let mut inside = outline;
    let mut out = vec![];
    for &(normal, limit) in planes {
        let outer = clip(&inside, -normal, -limit);
        if !outer.is_empty() {
            out.push(outer);
        }
        inside = clip(&inside, normal, limit);
        if inside.is_empty() {
            return vec![whole];
        }
    }
    out
}
pub fn rectangle(low: Vec2, high: Vec2) -> Vec<Vec2> {
    vec![low, vec2(high.x, low.y), high, vec2(low.x, high.y)]
}
/// What is left of a stretch after cutting others out of it.
pub fn spans(a: f32, b: f32, cuts: &[(f32, f32)]) -> Vec<(f32, f32)> {
    let mut out = vec![(a, b)];
    for &(l, r) in cuts {
        out = out
            .into_iter()
            .flat_map(|(s, e)| [(s, e.min(l)), (s.max(r), e)])
            .filter(|(s, e)| e - s > 0.04)
            .collect();
    }
    out
}
/// The convex outline round a set of points.
pub fn hull(mut points: Vec<Vec2>) -> Vec<Vec2> {
    points.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    let half = |points: &mut dyn Iterator<Item = &Vec2>| {
        let mut out: Vec<Vec2> = vec![];
        for &p in points {
            while let [.., a, b] = out[..]
                && (b - a).perp_dot(p - b) <= 1e-5
            {
                out.pop();
            }
            out.push(p);
        }
        out.pop();
        out
    };
    let mut out = half(&mut points.iter());
    out.extend(half(&mut points.iter().rev()));
    out
}

/// Metres between two faces of a mesh that would lie in one plane.
const LAYER: f32 = 0.0006;
/// The area that two triangles share.
pub fn shared(a: [Vec2; 3], b: [Vec2; 3]) -> f32 {
    let area = |t: &[Vec2]| -> f32 {
        let n = t.len();
        (0..n).map(|i| t[i].perp_dot(t[(i + 1) % n])).sum::<f32>() / 2.
    };
    let turned = |t: [Vec2; 3]| if area(&t) < 0. { [t[0], t[2], t[1]] } else { t };
    let mut left = turned(a).to_vec();
    let b = turned(b);
    for k in 0..3 {
        let (p, way) = (b[k], b[(k + 1) % 3] - b[k]);
        let n = left.len();
        let mut out = Vec::with_capacity(n + 1);
        for i in 0..n {
            let (c, d) = (left[i], left[(i + 1) % n]);
            let (in_c, in_d) = (way.perp_dot(c - p), way.perp_dot(d - p));
            if in_c >= 0. {
                out.push(c);
            }
            if (in_c >= 0.) != (in_d >= 0.) {
                out.push(c.lerp(d, in_c / (in_c - in_d)));
            }
        }
        left = out;
        if left.is_empty() {
            return 0.;
        }
    }
    area(&left).max(0.)
}
impl Mesh {
    /// Its lowest and its highest corner.
    pub fn space(&self) -> [Vec3; 2] {
        let none = [Vec3::INFINITY, Vec3::NEG_INFINITY];
        let all = self.corners.iter().map(|c| Vec3::from(c.position));
        all.fold(none, |s, p| [s[0].min(p), s[1].max(p)])
    }
    /// Paints what the place has done to the part, in broad strokes by place and by the way a face
    /// looks. Ground and leaves stay as they are.
    pub fn weathered(mut self, wear: Wear) -> Self {
        if wear == Wear::Kept {
            return self;
        }
        for c in &mut self.corners {
            if c.normal[3] >= GROUND {
                continue;
            }
            let p = Vec3::from(c.position);
            let up = f32::from(c.normal[1]) / 127.;
            let flat = vec2(p.x + p.y * 0.4, p.z - p.y * 0.3);
            let blot = |size: f32, salt: i32| drift(flat / size, salt);
            let over = |v: f32, from: f32, to: f32| ((v - from) / (to - from)).clamp(0., 1.);
            let foot = 1. - over(p.y, 0.1, 1.1);
            let lit = c.color[3] > 5;
            if lit {
                if wear.is_empty() {
                    c.color = [30, 33, 44, 0];
                }
                continue;
            }
            let old = Vec3::from([0, 1, 2].map(|i| f32::from(c.color[i]) / 255.));
            let grey = Vec3::splat(old.dot(vec3(0.3, 0.55, 0.15)));
            // None on the dark behind a hole.
            let moss =
                |much: f32| over(blot(2.2, 9), 0.62 - much, 0.78 - much) * over(grey.x, 0.15, 0.2);
            let new = match wear {
                Wear::Kept => old,
                Wear::Mossy => {
                    let lies = over(up, 0.2, 0.6) * moss(0.12) + foot * moss(0.05) * 0.7;
                    (old * 0.95).lerp(tone(0x55683f), 0.85 * lies.min(1.))
                }
                Wear::Snowy => {
                    // Lies on all that looks up, and leaves bare patches where the wind goes.
                    let lies = over(up, 0.35, 0.6) * over(blot(2.6, 23), 0.16, 0.30);
                    let cold = old.lerp(grey, 0.35) * vec3(0.90, 0.95, 1.04);
                    cold.lerp(tone(0x9eabbd), 0.94 * lies)
                }
                Wear::Sandy => {
                    let lies = over(up, 0.2, 0.7) * over(blot(2.4, 31), 0.35, 0.65);
                    let dusty = old.lerp(tone(0xa58c64), 0.30);
                    dusty.lerp(tone(0xb0976b), 0.75 * (lies + foot * 0.8).min(1.))
                }
                Wear::Burnt => {
                    let coal = over(blot(2.0, 41) + 0.12 * p.y.min(3.), 0.30, 0.62);
                    let ash = over(up, 0.6, 0.9) * over(blot(1.4, 43), 0.60, 0.75);
                    let black = old.lerp(grey, 0.5) * 0.66;
                    black
                        .lerp(tone(0x332c2b), 0.80 * coal)
                        .lerp(tone(0x7c7672), 0.6 * ash)
                }
                Wear::Ruined => {
                    let pale = old.lerp(grey, 0.45) * 0.86;
                    let lies = over(up, 0.2, 0.6) * moss(0.10) + foot * moss(0.10);
                    pale.lerp(tone(0x4f5f3f), 0.75 * lies.min(1.))
                }
            };
            for i in 0..3 {
                c.color[i] = (new[i].clamp(0., 1.) * 255. + 0.5) as u8;
            }
        }
        self
    }
    /// Where faces of different color lie over each other in one plane, the later one comes a hair
    /// forward. Otherwise they flicker through each other.
    pub fn layered(mut self) -> Self {
        struct Face {
            point: Vec3,
            flat: [Vec2; 3],
            low: Vec2,
            high: Vec2,
            color: [u8; 4],
            layer: u8,
        }
        let mut planes: HashMap<[i32; 4], Vec<Face>> = HashMap::new();
        for t in 0..self.indices.len() / 3 {
            let ids = [0, 1, 2].map(|k| self.indices[t * 3 + k] as usize);
            let points = ids.map(|i| Vec3::from(self.corners[i].position));
            let n = (points[1] - points[0]).cross(points[2] - points[0]);
            if n.length() < 1e-5 {
                continue;
            }
            let n = n.normalize();
            let key = (n * 187.).round().as_ivec3();
            // The same axes for all faces of a plane.
            let (u, v) = key.as_vec3().normalize().any_orthonormal_pair();
            let flat = points.map(|p| vec2(p.dot(u), p.dot(v)));
            let (low, high) = (
                flat[0].min(flat[1]).min(flat[2]),
                flat[0].max(flat[1]).max(flat[2]),
            );
            let color = self.corners[ids[0]].color;
            let far = (n.dot(points[0]) / 0.004).round() as i32;
            let mut layer = 0;
            for d in far - 1..=far + 1 {
                for f in planes.get(&[key.x, key.y, key.z, d]).into_iter().flatten() {
                    if f.layer >= layer
                        && f.color != color
                        && n.dot(f.point - points[0]).abs() < 3e-4
                        && f.low.cmplt(high).all()
                        && low.cmplt(f.high).all()
                        && shared(f.flat, flat) > 1e-5
                    {
                        layer = f.layer + 1;
                    }
                }
            }
            if layer > 0 {
                for k in 0..3 {
                    let mut c = self.corners[ids[k]];
                    c.position = (points[k] + n * LAYER * f32::from(layer)).to_array();
                    self.indices[t * 3 + k] = self.corners.len() as u32;
                    self.corners.push(c);
                }
            }
            let faces = planes.entry([key.x, key.y, key.z, far]).or_default();
            faces.push(Face {
                point: points[0],
                flat,
                low,
                high,
                color,
                layer,
            });
        }
        self
    }
}
