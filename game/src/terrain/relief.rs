//! Local height and surface maps. Feet, cursor and triangles use the same metre grid.
use super::{Terrain, to_segment, wave};
use glam::{Vec2, vec2};

/// Positive inside, negative outside. Only the strip beside the rim needs exact distances.
pub(super) fn outline(
    rim: &[Vec2],
    from: Vec2,
    (width, height): (usize, usize),
    pitch: f32,
    far: f32,
) -> Vec<f32> {
    let mut map = vec![-far; width * height];
    let mut cuts = Vec::new();
    for (j, row) in map.chunks_exact_mut(width).enumerate() {
        let z = from.y + j as f32 * pitch;
        cuts.clear();
        for (&a, &b) in rim.iter().zip(rim.iter().cycle().skip(1)) {
            if z < a.y.min(b.y) - far || z > a.y.max(b.y) + far {
                continue;
            }
            if (a.y > z) != (b.y > z) {
                cuts.push(a.x + (b.x - a.x) * (z - a.y) / (b.y - a.y));
            }
            let start = ((a.x.min(b.x) - far - from.x) / pitch).ceil() as usize;
            let end = ((a.x.max(b.x) + far - from.x) / pitch).ceil() as usize;
            for (i, v) in row.iter_mut().enumerate().take(end).skip(start) {
                let p = vec2(from.x + i as f32 * pitch, z);
                *v = v.max(-to_segment(p, a, b).0);
            }
        }
        cuts.sort_unstable_by(f32::total_cmp);
        for pair in cuts.chunks_exact(2) {
            let x = |p: f32| (((p - from.x) / pitch).ceil() as usize).min(width);
            for v in &mut row[x(pair[0])..x(pair[1])] {
                *v = -*v;
            }
        }
    }
    map
}

#[derive(Default, Clone, Copy)]
pub struct Soil {
    pub sand: f32,
    pub trail: f32,
    pub height: f32,
}

#[derive(Default)]
pub(super) struct Relief {
    from: Vec2,
    width: usize,
    height: usize,
    cells: Vec<Soil>,
}

fn smooth(v: f32) -> f32 {
    let t = v.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

impl Relief {
    pub(super) fn bake(t: &Terrain) -> Self {
        if t.desert.is_empty() {
            return Self::default();
        }
        let points = t
            .desert
            .iter()
            .chain(t.trails.iter().flat_map(|(_, path)| path))
            .copied();
        let from = points.clone().reduce(Vec2::min).unwrap().floor() - 12.;
        let to = points.reduce(Vec2::max).unwrap().ceil() + 12.;
        let (width, height) = ((to.x - from.x) as usize + 1, (to.y - from.y) as usize + 1);
        let rim = outline(&t.desert, from, (width, height), 1., 10.);
        let mut cells = vec![Soil::default(); width * height];
        let index = |p: Vec2| (p.y - from.y) as usize * width + (p.x - from.x) as usize;
        let mut pin = vec![1f32; cells.len()];
        // Flat ground at foundations and around things that can be gathered.
        let mut level = |at: Vec2, r: f32| {
            let a = (at - r - 8.).floor().max(from);
            let b = (at + r + 8.).ceil().min(to);
            for j in a.y as i32..=b.y as i32 {
                for i in a.x as i32..=b.x as i32 {
                    let p = vec2(i as f32, j as f32);
                    let v = &mut pin[index(p)];
                    *v = v.min(smooth((at.distance(p) - r) / 7.));
                }
            }
        };
        for (_, at, _) in &t.circles {
            level(*at, 6.);
        }
        for (kind, at) in &t.spots {
            level(*at, if kind.rock() { 2.2 } else { 1. });
        }
        for m in &t.landmarks {
            level(m.at, m.radius() + 0.8);
        }
        for (i, cell) in cells.iter_mut().enumerate() {
            let p = from + vec2((i % width) as f32, (i / width) as f32);
            let path = t.trail(p);
            if rim[i] <= -10. && path > 1.2 {
                continue;
            }
            let d = rim[i] + wave(p * 0.09, 41) * 2.8;
            let sand = smooth(0.5 + d / 14.);
            let trail = 1. - smooth(0.5 + (path + wave(p * 0.31, 76) * 0.36) / 1.6);
            let foothold = pin[i]
                .min(smooth(path / 7.))
                .min(smooth((-t.shore(p) - 2.) / 7.));
            let drift = 0.44 * p.y - 0.17 * p.x + 1.8 * wave(p * 0.03, 62);
            let rise = (0.5 + 0.5 * drift.sin()).powf(1.6);
            let swell = 0.5 + 0.5 * wave(p * 0.045, 133);
            let height = sand * foothold * (0.4 * swell + (0.6 + 0.4 * swell) * rise);
            *cell = Soil {
                sand,
                trail,
                height,
            };
        }
        Self {
            from,
            width,
            height,
            cells,
        }
    }
    pub(super) fn at(&self, p: Vec2) -> Soil {
        let q = p - self.from;
        if q.x < 0. || q.y < 0. || q.x + 1. >= self.width as f32 || q.y + 1. >= self.height as f32 {
            return Soil::default();
        }
        let i = q.x as usize + q.y as usize * self.width;
        let [a, b, c, d] = [i, i + 1, i + self.width, i + self.width + 1].map(|k| self.cells[k]);
        // Same diagonal as the two faces of the square metre in world::water.
        let f = q - q.floor();
        let height = a.height * (1. - f.max_element())
            + d.height * f.min_element()
            + b.height * (f.x - f.y).max(0.)
            + c.height * (f.y - f.x).max(0.);
        let mix = |a: f32, b: f32, c: f32, d: f32| {
            (a + (b - a) * f.x) * (1. - f.y) + (c + (d - c) * f.x) * f.y
        };
        Soil {
            height,
            sand: mix(a.sand, b.sand, c.sand, d.sand),
            trail: mix(a.trail, b.trail, c.trail, d.trail),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scan_lines_agree_with_the_edges_even_in_a_bay() {
        let rim = [
            vec2(2., 1.),
            vec2(9., 3.),
            vec2(8., 9.),
            vec2(5., 4.),
            vec2(1., 8.),
        ];
        let grid = outline(&rim, Vec2::ZERO, (25, 25), 0.5, 2.);
        for (i, v) in grid.iter().enumerate() {
            let at = vec2((i % 25) as f32, (i / 25) as f32) * 0.5;
            let exact = super::super::to_rim(&rim, at).clamp(-2., 2.);
            assert!((exact - v).abs() < 1e-5, "{at} {exact} {v}");
        }
    }
}
