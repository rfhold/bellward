use bevy::{
    asset::RenderAssetUsages, mesh::Indices, prelude::*, render::render_resource::PrimitiveTopology,
};
use std::f32::consts::TAU;

pub type Paint = [f32; 4];

pub fn rgb(hex: u32) -> Paint {
    LinearRgba::from(Srgba::rgb_u8(
        (hex >> 16) as u8,
        (hex >> 8) as u8,
        hex as u8,
    ))
    .to_f32_array()
}

pub fn shade([r, g, b, a]: Paint, f: f32) -> Paint {
    [r * f, g * f, b * f, a]
}

pub fn translucent([r, g, b, _]: Paint, alpha: f32) -> Paint {
    [r, g, b, alpha]
}

#[derive(Default)]
pub struct Geometry {
    pub(super) points: Vec<[f32; 3]>,
    pub(super) normals: Vec<[f32; 3]>,
    pub(super) colors: Vec<Paint>,
    pub(super) indices: Vec<u32>,
}

impl Geometry {
    pub fn append(&mut self, other: Self) {
        let offset = self.points.len() as u32;
        self.points.extend(other.points);
        self.normals.extend(other.normals);
        self.colors.extend(other.colors);
        self.indices
            .extend(other.indices.into_iter().map(|i| i + offset));
    }
    pub fn finish(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.points)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
        .with_inserted_indices(Indices::U32(self.indices))
    }

    pub fn gltf(mesh: gltf::Mesh, blob: &[u8], palette: usize) -> Self {
        let mut out = Self::default();
        for primitive in mesh.primitives() {
            let reader = primitive.reader(|_| Some(blob));
            let base = out.points.len() as u32;
            let material = primitive.material();
            let paint = match (palette, material.name()) {
                (1, Some("741832")) => rgb(0x17476b),
                (1, Some("dd2228")) => rgb(0x12b4b3),
                (2, Some("741832")) => rgb(0x422968),
                (2, Some("dd2228")) => rgb(0xaa66e2),
                _ => material.pbr_metallic_roughness().base_color_factor(),
            };
            out.points.extend(reader.read_positions().unwrap());
            out.normals.extend(reader.read_normals().unwrap());
            if let Some(colors) = reader.read_colors(0) {
                out.colors.extend(
                    colors
                        .into_rgba_f32()
                        .map(|c| std::array::from_fn(|i| c[i] * paint[i])),
                );
            } else {
                out.colors.resize(out.points.len(), paint);
            }
            out.indices
                .extend(reader.read_indices().unwrap().into_u32().map(|i| i + base));
        }
        out
    }

    pub fn tri(&mut self, a: Vec3, b: Vec3, c: Vec3, paint: Paint) {
        let n = (b - a).cross(c - a).normalize_or_zero();
        let i = self.points.len() as u32;
        self.points
            .extend([a.to_array(), b.to_array(), c.to_array()]);
        self.normals.extend([n.to_array(); 3]);
        self.colors.extend([paint; 3]);
        self.indices.extend([i, i + 1, i + 2]);
    }

    pub fn quad(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, paint: Paint) {
        let n = (b - a).cross(c - a).normalize_or_zero();
        let i = self.points.len() as u32;
        self.points
            .extend([a.to_array(), b.to_array(), c.to_array(), d.to_array()]);
        self.normals.extend([n.to_array(); 4]);
        self.colors.extend([paint; 4]);
        self.indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
    }

    pub fn block(&mut self, center: Vec3, size: Vec3, paint: Paint) {
        let [x, y, z] = [Vec3::X, Vec3::Y, Vec3::Z].map(|v| v * size * 0.5);
        for (u, v, w) in [(x, y, z), (y, z, x), (z, x, y)] {
            for s in [-1., 1.] {
                let o = center + w * s;
                let a = u * s;
                self.quad(o - a - v, o + a - v, o + a + v, o - a + v, paint);
            }
        }
    }

    pub fn taper(&mut self, start: Vec3, end: Vec3, radii: [f32; 2], sides: usize, paint: Paint) {
        let axis = (end - start).normalize_or_zero();
        let u = if axis.y.abs() > 0.99 {
            Vec3::X
        } else {
            axis.cross(Vec3::Y).normalize_or_zero()
        };
        let v = axis.cross(u);
        let point = |j| {
            let t = TAU * j as f32 / sides as f32;
            u * t.cos() + v * t.sin()
        };
        for i in 0..sides {
            let a = start + point(i) * radii[0];
            let b = start + point(i + 1) * radii[0];
            let c = end + point(i + 1) * radii[1];
            let d = end + point(i) * radii[1];
            if radii[0] > 0. {
                self.tri(start, b, a, paint);
            }
            if radii[1] > 0. {
                self.tri(end, d, c, paint);
            }
            match radii {
                [0., _] => self.tri(a, c, d, paint),
                [_, 0.] => self.tri(a, b, c, paint),
                _ => self.quad(a, b, c, d, paint),
            }
        }
    }

    pub fn stone(&mut self, p: Vec3, scale: Vec3, sides: usize, paint: Paint) {
        let point = |i: usize, upper: bool| {
            let t = TAU * i as f32 / sides as f32 + if upper { 0.51 } else { 0. };
            let r = if upper { 0.84 } else { 1. };
            p + Vec3::new(t.sin() * r, if upper { 0.52 } else { -0.35 }, t.cos() * r) * scale
        };
        for i in 0..sides {
            let a = point(i, false);
            let b = point(i + 1, false);
            let c = point(i + 1, true);
            let d = point(i, true);
            self.tri(a, b, d, paint);
            self.tri(b, c, d, paint);
            self.tri(d, c, p + Vec3::new(0.1, 1., 0.) * scale, paint);
            self.tri(b, a, p - Vec3::Y * scale, paint);
        }
    }
}
