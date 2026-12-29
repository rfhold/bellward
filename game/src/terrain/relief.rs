//! Local height and surface maps. Feet, cursor and triangles use the same metre grid.
use super::{Area, FALLS, Terrain, to_segment, wave};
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
    /// Sand that is only painted. At a forest it runs out in tongues and patches, where feet and
    /// trees still find firm ground.
    pub drift: f32,
    pub trail: f32,
    pub height: f32,
}

#[derive(Default)]
pub(super) struct Relief {
    from: Vec2,
    width: usize,
    height: usize,
    cells: Vec<Soil>,
    areas: Vec<Area>,
    sea: Vec<f32>,
    paths: Vec<f32>,
}

/// How far on each side of the border of a desert its sand and the green of the forest mix.
const MIXED: f32 = 24.;

/// The most that a hill rises in a metre. A step up is 0.45.
const SLOPE: f32 = 0.36;

fn smooth(v: f32) -> f32 {
    let t = v.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

impl Relief {
    pub(super) fn bake(t: &Terrain) -> Self {
        if t.districts.is_empty() {
            return Self::default();
        }
        let from = t.low.floor() - 2.;
        let to = t.high.ceil() + 2.;
        let (width, height) = ((to.x - from.x) as usize + 1, (to.y - from.y) as usize + 1);
        let sea = outline(&t.coast, from, (width, height), 1., FALLS + 6.);
        let mut areas = vec![Area::Hills; width * height];
        let mut rim = vec![-10.; width * height];
        for (kind, border) in &t.districts {
            let distance = outline(
                border,
                from,
                (width, height),
                1.,
                if *kind == Area::Desert { MIXED } else { 1. },
            );
            for (i, d) in distance.iter().enumerate() {
                if *d >= 0. {
                    areas[i] = *kind;
                }
            }
            if *kind == Area::Desert {
                rim = distance;
            }
        }
        let mut cells = vec![Soil::default(); width * height];
        let index = |p: Vec2| (p.y - from.y) as usize * width + (p.x - from.x) as usize;
        let mut paths = vec![10f32; cells.len()];
        for &(w, ref line) in &t.trails {
            for pair in line.windows(2) {
                let (a, b) = (pair[0], pair[1]);
                let low = (a.min(b) - w - 10.).floor().max(from).as_ivec2();
                let high = (a.max(b) + w + 10.).ceil().min(to).as_ivec2();
                for j in low.y..=high.y {
                    for i in low.x..=high.x {
                        let p = vec2(i as f32, j as f32);
                        let v = &mut paths[index(p)];
                        *v = v.min(to_segment(p, a, b).0 - w);
                    }
                }
            }
        }
        let mut pin = vec![1f32; cells.len()];
        // Flat ground at foundations and around things that can be gathered.
        let level = |pin: &mut Vec<f32>, at: Vec2, r: f32| {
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
            level(&mut pin, *at, 6.);
        }
        // Only a teleport circle needs level ground on a hill. The rest stands on its slope.
        let firm = pin.clone();
        for (kind, at) in &t.spots {
            level(&mut pin, *at, if kind.rock() { 2.2 } else { 1. });
        }
        for m in &t.landmarks {
            level(&mut pin, m.at, m.radius() + 0.8);
        }
        for i in 0..cells.len() {
            let p = from + vec2((i % width) as f32, (i / width) as f32);
            if p.cmpge(t.grove[0]).all() && p.cmple(t.grove[1]).all() {
                areas[i] = Area::Road;
            }
            let path = paths[i];
            let crater = areas[i] == Area::Waste;
            let open = (t.grove[0].x - p.x).max(p.y - t.grove[1].y);
            let green = matches!(
                areas[i],
                Area::Road | Area::Hills | Area::Desert | Area::Beach
            );
            let near = rim[i].min(open);
            if green && near > -MIXED {
                // Long tongues with ragged edges, and small patches beyond them.
                let ragged =
                    wave(p * 0.05, 211) * 8. + wave(p * 0.15, 97) * 9. + wave(p * 0.4, 58) * 6.;
                // Toward the beach no green comes between, so the sand reaches over the border.
                let south = 14. * smooth((p.y - 120.) / 16.);
                cells[i].drift = smooth(0.5 + (near + south + ragged) / 13.);
            }
            let foothold = |pin: &[f32]| {
                pin[i]
                    .min(smooth(path / 7.))
                    .min(smooth((sea[i] - 7.) / 8.))
                    .min(smooth((-t.shore(p) - 2.) / 7.))
            };
            let hill = (t.hills.iter().filter(|h| h.covers(p)))
                .map(|h| {
                    let d = p.distance(h.at) + wave(p * 0.11, 163);
                    h.height * smooth((h.foot - d) / (h.foot - h.top))
                })
                .fold(0., f32::max);
            if hill > 0. {
                cells[i].height = hill * foothold(&firm);
            }
            if rim[i] <= -10. && path > 1.2 && !crater {
                continue;
            }
            let d = near + wave(p * 0.09, 41) * 2.8;
            let sand = smooth(0.5 + d / 14.);
            let trail = 1. - smooth(0.5 + (path + wave(p * 0.31, 76) * 0.36) / 1.6);
            let foothold = foothold(&pin);
            let drift = 0.44 * p.y - 0.17 * p.x + 1.8 * wave(p * 0.03, 62);
            let rise = (0.5 + 0.5 * drift.sin()).powf(1.6);
            let swell = 0.5 + 0.5 * wave(p * 0.045, 133);
            let height = if crater {
                let ring = (p.distance(super::CRATER) - 62. + wave(p * 0.06, 71) * 2.).abs();
                foothold * smooth(1. - ring / 16.) * (0.92 + 0.4 * swell)
            } else {
                sand * foothold * (0.4 * swell + (0.6 + 0.4 * swell) * rise)
            };
            cells[i] = Soil {
                sand,
                drift: if green { cells[i].drift } else { sand },
                trail,
                height: height.max(cells[i].height),
            };
        }
        // Where the ground is held flat beside a hill, both slopes together would be too steep.
        for h in &t.hills {
            let reach = h.foot + super::Hill::STRAY + 1.;
            let a = (h.at - reach).floor().max(from + 1.).as_ivec2();
            let b = (h.at + reach).ceil().min(to - 1.).as_ivec2();
            let mut ease = |x: i32, y: i32, ahead: i32| {
                let p = vec2(x as f32, y as f32);
                if !h.covers(p) {
                    return;
                }
                let near = [(-ahead, 0), (-1, -ahead), (0, -ahead), (1, -ahead)];
                let most = near.map(|(i, j)| {
                    let d = vec2(i as f32, j as f32);
                    cells[index(p + d)].height + SLOPE * d.length()
                });
                let cell = &mut cells[index(p)].height;
                *cell = most.into_iter().fold(*cell, f32::min);
            };
            for y in a.y..=b.y {
                for x in a.x..=b.x {
                    ease(x, y, 1);
                }
            }
            for y in (a.y..=b.y).rev() {
                for x in (a.x..=b.x).rev() {
                    ease(x, y, -1);
                }
            }
        }
        Self {
            from,
            width,
            height,
            cells,
            areas,
            sea,
            paths,
        }
    }
    pub(super) fn area(&self, p: Vec2) -> Area {
        let q = (p - self.from).round().as_ivec2();
        if q.min_element() < 0 || q.x >= self.width as i32 || q.y >= self.height as i32 {
            return Area::Road;
        }
        self.areas[q.y as usize * self.width + q.x as usize]
    }
    fn value(&self, p: Vec2, grid: &[f32], outside: f32) -> f32 {
        let q = p - self.from;
        if q.min_element() < 0. || q.x + 1. >= self.width as f32 || q.y + 1. >= self.height as f32 {
            return outside;
        }
        let cell = q.as_ivec2();
        let i = cell.x as usize + cell.y as usize * self.width;
        let f = q - cell.as_vec2();
        let line = |i| grid[i] + f.x * (grid[i + 1] - grid[i]);
        let a = line(i);
        a + f.y * (line(i + self.width) - a)
    }
    pub(super) fn path(&self, p: Vec2) -> f32 {
        self.value(p, &self.paths, 10.)
    }
    pub(super) fn ocean(&self, p: Vec2) -> f32 {
        if self.sea.is_empty() {
            return -FALLS;
        }
        -self.value(p, &self.sea, -FALLS - 6.)
    }
    pub(super) fn at(&self, p: Vec2) -> Soil {
        let q = p - self.from;
        if q.x < 0. || q.y < 0. || q.x + 1. >= self.width as f32 || q.y + 1. >= self.height as f32 {
            return Soil::default();
        }
        let cell = q.as_ivec2();
        let i = cell.x as usize + cell.y as usize * self.width;
        let [a, b, c, d] = [i, i + 1, i + self.width, i + self.width + 1].map(|k| self.cells[k]);
        // Same diagonal as the two faces of the square metre in world::water.
        let f = q - cell.as_vec2();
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
            drift: mix(a.drift, b.drift, c.drift, d.drift),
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
