//! Flat-shaded meshes from convex solids, and the polygon cuts that walls and roofs need.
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
    /// How the shader treats what is added: `BUILT`, `GROUND` or `LEAF`.
    pub matter: i8,
    seed: u32,
}
pub const BUILT: i8 = 0;
/// Colored by its place, like the turf and the paths.
pub const GROUND: i8 = 60;
/// Lit from any side, and moves in the wind.
pub const LEAF: i8 = 127;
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
        let normal = self.place.transform_vector3(normal / area) * if out { 1. } else { -1. };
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
