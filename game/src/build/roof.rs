//! Pitched roofs over any outline of straight and 45 degree edges.
//!
//! The open cells are split into convex wings. Each side of a wing is an eave, a gable, a wall of a
//! taller storey, or a join with an earlier wing. The height of a wing is its lowest eave plane, the
//! height of the roof is its highest wing, and everything else is polygon clipping.
use super::{
    CELL, STOREY,
    material::*,
    plan::{Cells, FULL, Mask, Point, QUARTERS, way},
    shape::*,
};
use glam::{Vec2, Vec3, vec2, vec3};

/// How far a convex outline reaches along each of the eight ways, in cells. On a diagonal way it is
/// the sum or the difference of x and z.
pub type Limits = [i32; 8];
/// From the middle of the wall to the edge of the roof.
const EAVE: f32 = 0.62;
const VERGE: f32 = 0.5;
/// The roof starts this far above the wall, over its middle.
const LIFT: f32 = 0.2;
const HIGHEST: f32 = 4.6;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Side {
    /// Has no length.
    Off,
    Eave,
    Gable,
    /// Ends at the wall of a taller storey.
    Abut,
    /// Runs into another wing, by this many centimetres.
    Join(i32),
}
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Wing {
    pub cover: u8,
    pub limits: Limits,
    pub sides: [Side; 8],
    /// Rise per metre, in thousandths.
    pub slope: i32,
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Roof {
    pub wings: Vec<Wing>,
    /// Taller parts of the building that the roof must stay out of.
    pub blocks: Vec<Limits>,
}
/// A gable wall: its two ends in metres, so that the outside is on the left of the way between them,
/// and its outline along and up from the first end.
pub struct End {
    pub a: Vec2,
    pub b: Vec2,
    pub outline: Vec<Vec2>,
}

fn normal(k: usize) -> Vec2 {
    way(k).as_vec2().normalize()
}
/// The line of a side in metres: a unit normal and its distance.
fn plane(limits: &Limits, k: usize) -> (Vec2, f32) {
    let scale = if k % 2 == 0 {
        CELL
    } else {
        CELL * std::f32::consts::FRAC_1_SQRT_2
    };
    (normal(k), limits[k] as f32 * scale)
}
fn outline(limits: &Limits, grow: impl Fn(usize) -> f32) -> Vec<Vec2> {
    let far = 1e3;
    let mut out = rectangle(Vec2::splat(-far), Vec2::splat(far));
    for k in 0..8 {
        let (n, d) = plane(limits, k);
        out = clip(&out, n, d + grow(k));
    }
    // A cut right through a corner may leave it twice, which would look like a side.
    let near = |a: Vec2, b: Vec2| a.distance_squared(b) < 1e-4;
    out.dedup_by(|a, b| near(*a, *b));
    if out.len() > 1 && near(out[0], out[out.len() - 1]) {
        out.pop();
    }
    out
}
/// The outline of a convex piece in metres.
pub fn convex(limits: &Limits) -> Vec<Vec2> {
    outline(limits, |_| 0.)
}
fn holds(limits: &Limits, (x, z): Point, q: usize) -> bool {
    let (u, v) = QUARTERS[q];
    let (u, v) = (x * 6 + u, z * 6 + v);
    (0..8).all(|k| way(k).x * u + way(k).y * v <= 6 * limits[k])
}
/// The tightest limits round some cells, and how many quarters those limits hold.
fn round(cells: &[(Point, Mask)]) -> (Limits, usize) {
    let mut limits = [i32::MIN; 8];
    for &((x, z), mask) in cells {
        // North is between corners 0 and 1, east between 1 and 2, and so on round the cell.
        for (c, (u, v)) in [(0, 0), (1, 0), (1, 1), (0, 1)].into_iter().enumerate() {
            if mask & (1 << c | 1 << ((c + 3) % 4)) != 0 {
                for (k, limit) in limits.iter_mut().enumerate() {
                    *limit = (*limit).max(way(k).x * (x + u) + way(k).y * (z + v));
                }
            }
        }
    }
    let mut held = 0;
    for x in -limits[4]..limits[0] {
        for z in -limits[6]..limits[2] {
            held += (0..4).filter(|&q| holds(&limits, (x, z), q)).count();
        }
    }
    (limits, held)
}
fn quarters(cells: &[(Point, Mask)]) -> usize {
    cells.iter().map(|c| c.1.count_ones() as usize).sum()
}
/// Splits cells into convex pieces, the largest first.
pub fn split(cells: &Cells) -> Vec<Limits> {
    let mut left: Vec<(Point, Mask)> = cells.iter().map(|(p, c)| (*p, c.0)).collect();
    let mut out = vec![];
    while !left.is_empty() {
        let (all, held) = round(&left);
        let mut best = (0, all);
        if held == quarters(&left) {
            best.0 = held;
        } else {
            let (x0, x1, z0, z1) = (-all[4], all[0], -all[6], all[2]);
            for a in x0..x1 {
                for b in a + 1..=x1 {
                    for c in z0..z1 {
                        for d in c + 1..=z1 {
                            if ((b - a) * (d - c) * 4) as usize <= best.0 {
                                continue;
                            }
                            let some: Vec<_> = left
                                .iter()
                                .copied()
                                .filter(|&((x, z), _)| a <= x && x < b && c <= z && z < d)
                                .collect();
                            let n = quarters(&some);
                            if n > best.0 {
                                let (limits, held) = round(&some);
                                if held == n {
                                    best = (n, limits);
                                }
                            }
                        }
                    }
                }
            }
            if left.iter().any(|c| c.1 != FULL) {
                slanted(&left, all, &mut best);
            }
        }
        let limits = best.1;
        out.push(limits);
        for (p, mask) in &mut left {
            for q in 0..4 {
                if holds(&limits, *p, q) {
                    *mask &= !(1 << q);
                }
            }
        }
        left.retain(|c| c.1 != 0);
        if best.0 == 0 {
            break;
        }
    }
    out
}
/// Rectangles that are turned 45 degrees against the grid.
fn slanted(left: &[(Point, Mask)], all: Limits, best: &mut (usize, Limits)) {
    let (u0, u1, v0, v1) = (-all[5], all[1], -all[3], all[7]);
    // a and b bound x + z, c and d bound x - z.
    for a in u0..u1 {
        for b in a + 1..=u1 {
            for c in v0..v1 {
                for d in c + 1..=v1 {
                    let n = ((b - a) * (d - c) * 2) as usize;
                    if n <= best.0 {
                        continue;
                    }
                    // Limits along the straight ways are where the slanted sides meet.
                    let half = |v: i32| v.div_euclid(2) + v.rem_euclid(2);
                    let limits = [
                        half(b + d),
                        b,
                        half(b - c),
                        -c,
                        half(-a - c),
                        -a,
                        half(d - a),
                        d,
                    ];
                    let held: usize = left
                        .iter()
                        .map(|&(p, mask)| {
                            (0..4)
                                .filter(|&q| mask & 1 << q != 0 && holds(&limits, p, q))
                                .count()
                        })
                        .sum();
                    if held == n {
                        *best = (n, limits);
                    }
                }
            }
        }
    }
}

impl Wing {
    fn rise(&self) -> f32 {
        self.slope as f32 / 1000.
    }
    fn eaves(&self) -> impl Iterator<Item = usize> + '_ {
        (0..8).filter(|&k| self.sides[k] == Side::Eave)
    }
    /// How far a side reaches past the middle of the wall.
    fn past(&self, k: usize) -> f32 {
        match self.sides[k] {
            Side::Eave => EAVE,
            Side::Gable => VERGE,
            Side::Join(cm) => cm as f32 / 100.,
            Side::Abut | Side::Off => 0.,
        }
    }
    fn outline(&self) -> Vec<Vec2> {
        // A side without length must not cut the corner between its neighbours.
        outline(&self.limits, |k| {
            if self.sides[k] == Side::Off {
                9.
            } else {
                self.past(k)
            }
        })
    }
    fn on(&self, eave: usize, p: Vec2) -> f32 {
        let (n, d) = plane(&self.limits, eave);
        LIFT + self.rise() * (d - n.dot(p))
    }
    pub fn height(&self, p: Vec2) -> f32 {
        self.eaves().map(|k| self.on(k, p)).fold(f32::MAX, f32::min)
    }
    fn covers(&self, p: Vec2) -> bool {
        (0..8).all(|k| {
            let (n, d) = plane(&self.limits, k);
            self.sides[k] == Side::Off || n.dot(p) <= d + self.past(k)
        })
    }
    /// Where this wing is at least as high as the plane `lift - g . p`, as limits for `subtract`.
    fn above(&self, g: Vec2, lift: f32, tie: f32) -> Vec<(Vec2, f32)> {
        let mut out: Vec<(Vec2, f32)> = (0..8)
            .filter(|&k| self.sides[k] != Side::Off)
            .map(|k| {
                let (n, d) = plane(&self.limits, k);
                (n, d + self.past(k))
            })
            .collect();
        for k in self.eaves() {
            let (n, d) = plane(&self.limits, k);
            let normal = n * self.rise() - g;
            let limit = LIFT + self.rise() * d - lift + tie;
            let size = normal.length();
            out.push(if size > 1e-4 {
                (normal / size, limit / size)
            } else {
                // Parallel planes: all or nothing.
                (Vec2::X, if limit >= 0. { 1e4 } else { -1e4 })
            });
        }
        out
    }
}

impl Roof {
    /// The roof over the open `cells`. `taller` are cells with a storey above. `cover` picks the
    /// covering for a wing from its limits.
    pub fn over(cells: &Cells, taller: &Cells, hip: bool, cover: &dyn Fn(&Limits) -> u8) -> Self {
        let mut wings: Vec<Wing> = vec![];
        for limits in split(cells) {
            let shape = convex(&limits);
            let touching = |k: usize| -> Option<(Vec2, Vec2)> {
                let (n, d) = plane(&limits, k);
                let on: Vec<Vec2> = shape
                    .iter()
                    .copied()
                    .filter(|p| (n.dot(*p) - d).abs() < 0.01)
                    .collect();
                (on.len() == 2).then(|| (on[0], on[1]))
            };
            // What is just outside each side.
            let mut sides = [Side::Off; 8];
            let mut free = vec![];
            for k in 0..8 {
                let Some((a, b)) = touching(k) else { continue };
                let steps = ((b - a).length() / CELL * 2.).round().max(1.) as usize;
                let mut wall = 0;
                let mut joins = vec![0; wings.len()];
                for i in 0..steps {
                    let p = a.lerp(b, (i as f32 + 0.5) / steps as f32) + normal(k) * 0.2;
                    wall += usize::from(super::plan::covers(taller, p / CELL));
                    for (w, join) in wings.iter().zip(&mut joins) {
                        *join += usize::from(convex_holds(&w.limits, p));
                    }
                }
                let join = joins.iter().enumerate().max_by_key(|j| j.1);
                sides[k] = if wall * 2 > steps {
                    Side::Abut
                } else if let Some((w, _)) = join.filter(|j| j.1 * 2 > steps) {
                    // The other wing for now; the reach follows once the slope is known.
                    Side::Join(w as i32)
                } else {
                    free.push(k);
                    Side::Eave
                };
            }
            let cover = cover(&limits);
            let steep = COVERS[usize::from(cover)].slope;
            let active: Vec<usize> = (0..8).filter(|&k| sides[k] != Side::Off).collect();
            let square = active.len() == 4 && active.iter().all(|k| k % 2 == active[0] % 2);
            let span = |k: usize| {
                let (_, a) = plane(&limits, k);
                let (_, b) = plane(&limits, (k + 4) % 8);
                a + b
            };
            let mut limit = HIGHEST;
            let mut half = f32::MAX;
            if square {
                let against = active.iter().copied().find(|&k| sides[k] == Side::Abut);
                let joined = active
                    .iter()
                    .copied()
                    .find(|&k| matches!(sides[k], Side::Join(_)));
                let lean =
                    against.filter(|&k| span(k) < 3.5 * CELL && sides[(k + 4) % 8] == Side::Eave);
                if let Some(k) = lean {
                    for e in [(k + 2) % 8, (k + 6) % 8] {
                        if sides[e] == Side::Eave && !hip {
                            sides[e] = Side::Gable;
                        }
                    }
                    half = span(k);
                    limit = 0.74 * STOREY;
                } else {
                    // The way the ridge runs.
                    let ridge = joined.or(against).unwrap_or_else(|| {
                        let k = active[0];
                        if span(k) >= span(k + 2) - 0.01 {
                            k
                        } else {
                            k + 2
                        }
                    });
                    for e in [ridge % 8, (ridge + 4) % 8] {
                        if sides[e] == Side::Eave && !hip {
                            sides[e] = Side::Gable;
                        }
                    }
                    half = span((ridge + 2) % 8) / 2.;
                }
            } else {
                for k in active.iter().copied() {
                    if sides[k] == Side::Eave {
                        half = half.min(
                            span(k)
                                / if sides[(k + 4) % 8] == Side::Eave {
                                    2.
                                } else {
                                    1.
                                },
                        );
                    }
                }
            }
            if !sides.contains(&Side::Eave) {
                // Closed in on every side: slope away from the first wall.
                if let Some(&k) = active.first() {
                    sides[(k + 4) % 8] = Side::Eave;
                }
            }
            for side in sides {
                if let Side::Join(w) = side {
                    limit = limit.min(wings[w as usize].top());
                }
            }
            let slope = steep.min(limit / half.min(1e3));
            let peak = slope * half.min(1e3);
            for (k, side) in sides.iter_mut().enumerate() {
                if let Side::Join(w) = *side {
                    let other = &wings[w as usize];
                    // Under a gable the wall ends the roof. Under an eave it runs on into the slope.
                    let reach = match other.sides[(k + 4) % 8] {
                        Side::Eave => peak / other.rise(),
                        _ => 0.,
                    };
                    *side = Side::Join((reach * 100.).round() as i32);
                }
            }
            wings.push(Wing {
                cover,
                limits,
                sides,
                slope: (slope * 1000.).round() as i32,
            });
        }
        Roof {
            wings,
            blocks: split(taller),
        }
    }
    /// A low slope along all sides of a storey, up to the walls of a narrower one on top of it. It
    /// ends below the windows there.
    pub fn skirt(cells: &Cells, taller: &Cells, cover: u8) -> Self {
        let all: Vec<(Point, Mask)> = cells.iter().map(|(p, c)| (*p, c.0)).collect();
        let (limits, _) = round(&all);
        let shape = convex(&limits);
        let blocks = split(taller);
        let mut sides = [Side::Off; 8];
        let mut gap = 0f32;
        for (k, side) in sides.iter_mut().enumerate() {
            let (n, d) = plane(&limits, k);
            let on = shape.iter().filter(|p| (n.dot(**p) - d).abs() < 0.01);
            if on.count() == 2 {
                *side = Side::Eave;
                let near = blocks.iter().map(|b| d - plane(b, k).1);
                gap = gap.max(near.fold(f32::MAX, f32::min).min(9.));
            }
        }
        let slope = COVERS[usize::from(cover)].slope.min(0.6 / gap.max(0.1));
        Roof {
            wings: vec![Wing {
                cover,
                limits,
                sides,
                slope: (slope * 1000.).round() as i32,
            }],
            blocks,
        }
    }
    /// Height above the wall at a place in metres, if the roof covers it.
    pub fn height(&self, p: Vec2) -> Option<f32> {
        self.wings
            .iter()
            .filter(|w| w.covers(p))
            .map(|w| w.height(p))
            .max_by(f32::total_cmp)
    }
    /// The same roof with its lowest corner at 0,0, and how far it moved in cells.
    pub fn settled(mut self) -> (Self, Point) {
        let low = |k: usize| self.wings.iter().map(|w| -w.limits[k]).min().unwrap_or(0);
        let (x, z) = (low(4), low(6));
        let shift = |limits: &mut Limits| {
            for (k, limit) in limits.iter_mut().enumerate() {
                *limit -= way(k).x * x + way(k).y * z;
            }
        };
        self.wings.iter_mut().for_each(|w| shift(&mut w.limits));
        self.blocks.iter_mut().for_each(shift);
        (self, (x, z))
    }
    pub fn gables(&self) -> Vec<End> {
        let mut out = vec![];
        for w in &self.wings {
            let shape = convex(&w.limits);
            for k in (0..8).filter(|&k| w.sides[k] == Side::Gable) {
                let (n, d) = plane(&w.limits, k);
                let along = vec2(n.y, -n.x);
                let mut ends: Vec<Vec2> = shape
                    .iter()
                    .copied()
                    .filter(|p| (n.dot(*p) - d).abs() < 0.01)
                    .collect();
                ends.sort_by(|a, b| along.dot(*a).total_cmp(&along.dot(*b)));
                let [a, b] = ends[..] else { continue };
                let length = (b - a).length();
                let mut at = vec![0., length];
                let eaves: Vec<usize> = w.eaves().collect();
                for (i, &e) in eaves.iter().enumerate() {
                    for &f in &eaves[i + 1..] {
                        let gap = |x: f32| w.on(e, a + along * x) - w.on(f, a + along * x);
                        let (u, v) = (gap(0.), gap(length));
                        if u * v < 0. {
                            at.push(length * u / (u - v));
                        }
                    }
                }
                at.sort_by(f32::total_cmp);
                let mut outline = vec![vec2(0., 0.), vec2(length, 0.)];
                outline.extend(
                    at.iter()
                        .rev()
                        .map(|&x| vec2(x, w.height(a + along * x) + 0.02)),
                );
                out.push(End { a, b, outline });
            }
        }
        out
    }
    pub fn build(&self, m: &mut Mason) {
        for (i, w) in self.wings.iter().enumerate() {
            for e in w.eaves() {
                m.reseed((i * 8 + e) as u32);
                self.face(m, i, e);
            }
        }
    }
    /// One slope: clipped to where it is the roof, then laid with rows of tiles.
    fn face(&self, m: &mut Mason, i: usize, e: usize) {
        let w = &self.wings[i];
        let (n, d) = plane(&w.limits, e);
        let rise = w.rise();
        let mut whole = w.outline();
        for f in w.eaves().filter(|&f| f != e) {
            let (o, c) = plane(&w.limits, f);
            let across = o - n;
            let size = across.length();
            whole = clip(&whole, across / size, (c - d) / size);
        }
        let mut pieces = vec![whole.clone()];
        let cut = |pieces: Vec<Vec<Vec2>>, planes: &[(Vec2, f32)]| -> Vec<Vec<Vec2>> {
            pieces
                .into_iter()
                .flat_map(|p| subtract(p, planes))
                .collect()
        };
        for (k, other) in self.wings.iter().enumerate() {
            if k != i {
                let tie = if k < i { 0.004 } else { -0.004 };
                pieces = cut(pieces, &other.above(n * rise, LIFT + rise * d, tie));
            }
        }
        for block in &self.blocks {
            let planes: Vec<_> = (0..8).map(|k| plane(block, k)).collect();
            pieces = cut(pieces, &planes);
        }
        if whole.is_empty() || pieces.is_empty() {
            return;
        }
        let cover = &COVERS[usize::from(w.cover)];
        let color = tone(cover.color);
        let up = |p: Vec2, by: f32| vec3(p.x, w.on(e, p) + by, p.y);
        let t = n.perp();
        // Tiles cover the whole slope, whatever is cut out of it, so an edit moves none of them.
        let reach = |of: &dyn Fn(Vec2) -> f32| {
            whole
                .iter()
                .map(|p| of(*p))
                .fold((f32::MAX, f32::MIN), |r, v| (r.0.min(v), r.1.max(v)))
        };
        let (low, high) = reach(&|p| d - n.dot(p));
        let (left, right) = reach(&|p| t.dot(p));
        let row = if cover.row > 0. {
            let rows = ((high - low) * (1. + rise * rise).sqrt() / cover.row)
                .round()
                .max(1.);
            (high - low) / rows
        } else {
            high - low
        };
        for piece in &pieces {
            let under: Vec<Vec3> = piece.iter().map(|p| up(*p, 0.012)).collect();
            m.face(&under, Vec3::NEG_Y * 99., color * 0.5, 0.);
        }
        let mut from = low;
        let mut number = 0;
        while from < high - 0.05 {
            let mut x = left;
            if number % 2 == 1 {
                x -= m.random(0.3, 0.6) * cover.width.0;
            }
            while x < right - 0.01 {
                let mut end = x + m.random(cover.width.0, cover.width.1);
                if right - end < cover.width.0 * 0.4 {
                    end = right;
                }
                let color = m.tint(color, cover.tone);
                let thick = cover.thick * m.random(0.85, 1.15);
                let corner = |x: f32, u: f32| t * x + n * (d - u);
                let tile = [
                    corner(x + 0.006, from),
                    corner(end - 0.006, from),
                    corner(end - 0.006, from + row),
                    corner(x + 0.006, from + row),
                ];
                for piece in &pieces {
                    let part = both(tile.to_vec(), piece);
                    if part.len() < 3 {
                        continue;
                    }
                    let top = |p: Vec2| {
                        let u = (d - n.dot(p) - from) / row;
                        thick * (1. - 0.65 * u.clamp(0., 1.))
                    };
                    let a: Vec<Vec3> = part.iter().map(|p| up(*p, 0.)).collect();
                    let b: Vec<Vec3> = part.iter().map(|p| up(*p, top(*p))).collect();
                    m.solid(&a, &b, color, 0.);
                }
                x = end;
            }
            from += row;
            number += 1;
        }
        self.edges(m, i, e, &pieces);
    }
    /// Boards under the outer edges and caps where two slopes of a wing meet.
    fn edges(&self, m: &mut Mason, i: usize, e: usize, pieces: &[Vec<Vec2>]) {
        let w = &self.wings[i];
        let cover = &COVERS[usize::from(w.cover)];
        let straw = cover.name == "straw";
        let up = |p: Vec2, by: f32| vec3(p.x, w.on(e, p) + by, p.y);
        for piece in pieces {
            for (j, &a) in piece.iter().enumerate() {
                let b = piece[(j + 1) % piece.len()];
                if a.distance(b) < 0.05 {
                    continue;
                }
                for k in (0..8).filter(|&k| matches!(w.sides[k], Side::Eave | Side::Gable)) {
                    let (n, d) = plane(&w.limits, k);
                    let d = d + w.past(k);
                    if straw || [a, b].iter().any(|p| (n.dot(*p) - d).abs() > 0.004) {
                        continue;
                    }
                    let (drop, rise) = if k == e { (0.12, 0.) } else { (0.2, 0.03) };
                    let color = m.tint(tone(DARK), 0.05);
                    let ring = |by: f32| {
                        [a - n * 0.06, b - n * 0.06, b + n * 0.03, a + n * 0.03].map(|p| up(p, by))
                    };
                    m.solid(&ring(-drop), &ring(rise), color, 0.);
                }
                for f in w.eaves().filter(|&f| f > e) {
                    let meet = |p: Vec2| (w.on(e, p) - w.on(f, p)).abs() < 0.006;
                    if !(meet(a) && meet(b)) {
                        continue;
                    }
                    let level = (f + 8 - e) % 8 == 4;
                    let thick = if straw {
                        cover.thick * 0.6
                    } else {
                        cover.thick
                    };
                    let half = if straw { 0.3 } else { 0.17 };
                    let along = (up(b, 0.) - up(a, 0.)).normalize();
                    let side = vec3(-along.z, 0., along.x).normalize() * half;
                    // The cap follows both slopes, so it is a flat roof of its own.
                    let sink = if level {
                        half * w.rise()
                    } else {
                        half * w.rise() * 0.6
                    };
                    let color = m.tint(tone(cover.color) * 0.86, 0.03);
                    let end = |p: Vec2, out: f32| {
                        let p = up(p, thick * 0.5) + along * out;
                        [
                            p - side - Vec3::Y * sink,
                            p + side - Vec3::Y * sink,
                            p + side + Vec3::Y * (thick * 0.9 - sink),
                            p + Vec3::Y * (thick * 0.9 + 0.02),
                            p - side + Vec3::Y * (thick * 0.9 - sink),
                        ]
                    };
                    let (a, b) = if along.y < 0. { (b, a) } else { (a, b) };
                    m.solid(&end(a, 0.), &end(b, 0.), color, 0.);
                }
            }
        }
    }
}
fn convex_holds(limits: &Limits, p: Vec2) -> bool {
    (0..8).all(|k| {
        let (n, d) = plane(limits, k);
        n.dot(p) <= d + 0.01
    })
}
/// The overlap of two convex outlines.
fn both(mut a: Vec<Vec2>, b: &[Vec2]) -> Vec<Vec2> {
    let middle = b.iter().sum::<Vec2>() / b.len() as f32;
    for (i, p) in b.iter().enumerate() {
        let q = b[(i + 1) % b.len()];
        let mut n = (q - *p).perp().normalize_or_zero();
        if n.dot(middle - *p) > 0. {
            n = -n;
        }
        a = clip(&a, n, n.dot(*p));
        if a.is_empty() {
            break;
        }
    }
    a
}
impl Wing {
    /// Height of the ridge above the start of the slope.
    fn top(&self) -> f32 {
        let shape = convex(&self.limits);
        // The highest point of a concave height is found well enough on a fine grid.
        let low = shape.iter().copied().reduce(Vec2::min).unwrap_or_default();
        let high = shape.iter().copied().reduce(Vec2::max).unwrap_or_default();
        let mut best = 0f32;
        for i in 0..=16 {
            for k in 0..=16 {
                let p = low + (high - low) * vec2(i as f32, k as f32) / 16.;
                if convex_holds(&self.limits, p) {
                    best = best.max(self.height(p) - LIFT);
                }
            }
        }
        best
    }
}
