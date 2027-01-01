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
    yard::chance,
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
/// Straw is round this far in from its edges.
const ROUND: f32 = 0.24;
/// How far a leaning wing stays off the middle of the wall, in centimetres: clear of posts and sills.
const CLEAR: i32 = 30;
/// How deep the cut edge of the straw is.
const CUT: f32 = 0.56;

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
    /// How far it stays off the middle of a taller wall, in centimetres.
    pub back: i32,
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Roof {
    pub wings: Vec<Wing>,
    /// Taller parts of the building that the roof must stay out of.
    pub blocks: Vec<Limits>,
    /// Where chimneys come through, in centimetres.
    pub stacks: Vec<(i32, i32)>,
    /// Places on walls over which the eave swings up, in centimetres.
    pub brows: Vec<(i32, i32)>,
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
            Side::Abut => -self.back as f32 / 100.,
            Side::Off => 0.,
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
    /// A gable over the wall `eave` takes the wider eave there with it, or a strip would hang loose.
    fn above(&self, g: Vec2, lift: f32, tie: f32, eave: (Vec2, f32)) -> Vec<(Vec2, f32)> {
        let mut out: Vec<(Vec2, f32)> = (0..8)
            .filter(|&k| self.sides[k] != Side::Off)
            .map(|k| {
                let (n, d) = plane(&self.limits, k);
                let same = n.distance(eave.0) < 1e-3 && (d - eave.1).abs() < 0.01;
                let wide = same && self.sides[k] == Side::Gable;
                (n, d + if wide { EAVE + 0.01 } else { self.past(k) })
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

/// The part of an outline above a height.
fn above(outline: &[Vec2], low: f32) -> Vec<Vec2> {
    let mut out = vec![];
    for (i, &p) in outline.iter().enumerate() {
        let q = outline[(i + 1) % outline.len()];
        if p.y >= low {
            out.push(p);
        }
        if (p.y - low) * (q.y - low) < 0. {
            out.push(p.lerp(q, (low - p.y) / (q.y - p.y)));
        }
    }
    out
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
            let mut limit = COVERS[usize::from(cover)].high;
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
                back: 0,
            });
        }
        Roof {
            wings,
            blocks: split(taller),
            stacks: vec![],
            brows: vec![],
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
                back: 0,
            }],
            blocks,
            stacks: vec![],
            brows: vec![],
        }
    }
    /// Wings that lean on a taller wall rise no higher than this, and end in front of it.
    pub fn lean(&mut self, high: f32) {
        for w in &mut self.wings {
            let against =
                (0..8).find(|&k| w.sides[k] == Side::Abut && w.sides[(k + 4) % 8] == Side::Eave);
            let Some(k) = against else { continue };
            let deep = plane(&w.limits, k).1 + plane(&w.limits, (k + 4) % 8).1;
            w.slope = w.slope.min((high / deep * 1000.).round() as i32);
            w.back = CLEAR;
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
    /// All ridges and hips that show, each from one end to the other.
    pub fn ridges(&self) -> Vec<(Vec2, Vec2)> {
        let bend = self.bend();
        let mut out = vec![];
        for (i, w) in self.wings.iter().enumerate() {
            let slopes: Vec<Slope> = w.eaves().map(|e| Slope::new(self, &bend, i, e)).collect();
            out.extend(crests(&slopes).into_iter().map(|c| (c.a, c.b)));
        }
        out
    }
    /// The wing that lies on top at a place.
    fn upper(&self, p: Vec2) -> Option<usize> {
        let on = self.wings.iter().enumerate().filter(|w| w.1.covers(p));
        on.max_by(|a, b| a.1.height(p).total_cmp(&b.1.height(p)))
            .map(|w| w.0)
    }
    /// The nearest place to `p` where a chimney is clear of every ridge, hip, valley and wall.
    pub fn beside(&self, p: Vec2) -> Vec2 {
        const CLEAR: f32 = 1.35;
        let lines = self.ridges();
        let clear = |p: Vec2| {
            let far = |&(a, b): &(Vec2, Vec2)| {
                let t = ((p - a).dot(b - a) / a.distance_squared(b)).clamp(0., 1.);
                p.distance(a.lerp(b, t))
            };
            lines.iter().map(far).fold(9., f32::min)
        };
        let flat = |p: Vec2| {
            let Some(w) = self.upper(p) else { return false };
            let near = |limits: &Limits, by: f32| {
                (0..8).all(|k| {
                    let (n, d) = plane(limits, k);
                    n.dot(p) <= d + by
                })
            };
            near(&self.wings[w].limits, -0.1)
                && !self.blocks.iter().any(|b| near(b, 0.75))
                && [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)]
                    .iter()
                    .all(|&(x, z)| self.upper(p + vec2(x, z) * 0.55) == Some(w))
        };
        if self.upper(p).is_none() || clear(p) >= CLEAR && flat(p) {
            return p;
        }
        let ring = (0..=28).flat_map(|r| (0..24).map(move |k| (r as f32 * 0.1, k)));
        let all: Vec<Vec2> = ring
            .map(|(r, k)| p + Vec2::from_angle(std::f32::consts::TAU * k as f32 / 24.) * r)
            .filter(|q| flat(*q))
            .collect();
        let cost = |q: &Vec2| q.distance(p) + 6. * (CLEAR - clear(*q)).max(0.);
        (all.into_iter())
            .min_by(|a, b| cost(a).total_cmp(&cost(b)))
            .unwrap_or(p)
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
        for p in &mut self.brows {
            *p = (p.0 - x * 200, p.1 - z * 200);
        }
        (self, (x, z))
    }
    pub fn gables(&self) -> Vec<End> {
        let mut out = vec![];
        let bend = self.bend();
        for w in &self.wings {
            // Half a gable ends where its roof does.
            let shape = (0..8)
                .filter(|&k| w.sides[k] == Side::Abut && w.back > 0)
                .fold(convex(&w.limits), |shape, k| {
                    let (n, d) = plane(&w.limits, k);
                    clip(&shape, n, d + w.past(k))
                });
            let straw = COVERS[usize::from(w.cover)].cut == Cut::Straw;
            // A steep wing can rise above the one storey it runs into. That end shows over the eave there.
            let over = |k: usize| w.sides[k] == Side::Abut && w.top() > STOREY + 0.3;
            for k in (0..8).filter(|&k| w.sides[k] == Side::Gable || over(k)) {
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
                // The wall rises with the ends of the ridge. Straw is thick enough to hide a wall that
                // goes straight up to its crest.
                outline.extend(at.iter().rev().map(|&x| {
                    let p = a + along * x;
                    let t = (w.height(p) - LIFT) / bend.top;
                    let up = if straw {
                        bend.crest * t.max(0.) + 0.02
                    } else {
                        // Below what lies under the tiles, or it shows in their joints.
                        -0.12
                    };
                    vec2(x, w.height(p) + bend.ends(p, t) + up)
                }));
                if over(k) {
                    outline = above(&outline, STOREY - 0.1);
                    if outline.len() < 3 {
                        continue;
                    }
                }
                out.push(End { a, b, outline });
            }
        }
        out
    }
    pub fn build(&self, m: &mut Mason) {
        let bend = self.bend();
        for (i, w) in self.wings.iter().enumerate() {
            let slopes: Vec<Slope> = w.eaves().map(|e| Slope::new(self, &bend, i, e)).collect();
            m.reseed(i as u32 + 733);
            for slope in &slopes {
                self.valleys(m, slope, i);
            }
            for slope in &slopes {
                m.reseed((i * 8 + slope.eave) as u32);
                slope.build(m);
            }
            m.reseed(i as u32 + 901);
            let stacks: Vec<Vec2> = (self.stacks.iter())
                .map(|&(x, z)| vec2(x as f32, z as f32) / 100.)
                .collect();
            caps(m, self, &slopes, &stacks);
            if slopes.first().is_some_and(|s| s.cover.cut == Cut::Straw) {
                for &p in stacks.iter().filter(|p| w.covers(**p)) {
                    collar(m, &slopes, p);
                }
            } else {
                for &p in stacks.iter().filter(|p| w.covers(**p)) {
                    flashing(m, &slopes, p);
                }
            }
        }
    }
    /// A covering of its own along the lines where a slope runs into that of an earlier wing.
    fn valleys(&self, m: &mut Mason, s: &Slope, i: usize) {
        let mut lines: Vec<(Vec2, Vec2)> = vec![];
        for piece in &s.pieces {
            let middle = piece.iter().sum::<Vec2>() / piece.len() as f32;
            for (j, &a) in piece.iter().enumerate() {
                let b = piece[(j + 1) % piece.len()];
                if a.distance(b) < 0.1 {
                    continue;
                }
                let out = (b - a).perp().normalize();
                let out = if out.dot(middle - a) > 0. { -out } else { out };
                let past = (a + b) / 2. + out * 0.1;
                let Some(k) = self.upper(past).filter(|k| *k < i) else {
                    continue;
                };
                let other = &self.wings[k];
                let meets = |p: Vec2| (other.height(p) - s.wing.on(s.eave, p)).abs() < 0.05;
                let same = COVERS[usize::from(other.cover)].cut == s.cover.cut;
                let up = other.height(past) > s.wing.on(s.eave, past) + 0.01;
                if meets(a) && meets(b) && same && up {
                    let up = s.wing.on(s.eave, a) < s.wing.on(s.eave, b);
                    lines.push(if up { (a, b) } else { (b, a) });
                }
            }
        }
        // Cuts through other corners may have left one line in several parts.
        lines.sort_by(|a, b| s.wing.on(s.eave, a.0).total_cmp(&s.wing.on(s.eave, b.0)));
        let mut whole: Vec<(Vec2, Vec2)> = vec![];
        for (a, b) in lines {
            match whole.iter_mut().find(|w| w.1.distance(a) < 0.05) {
                Some(w) => w.1 = b,
                None => whole.push((a, b)),
            }
        }
        for (a, b) in whole.into_iter().filter(|(a, b)| a.distance(*b) > 0.4) {
            self.valley(m, s, a, b);
        }
    }
    /// From its foot up.
    fn valley(&self, m: &mut Mason, s: &Slope, a: Vec2, b: Vec2) {
        let straw = s.cover.cut == Cut::Straw;
        let way = (b - a).normalize();
        let side = way.perp();
        let at = |p: Vec2, by: f32| {
            let y = self.height(p).unwrap_or_else(|| s.wing.on(s.eave, p));
            vec3(p.x, y + s.bend.at(p, y - LIFT) + by, p.y)
        };
        if !straw {
            let thick = s.cover.thick;
            let n = (a.distance(b) / 0.55).round().max(1.);
            for i in 0..n as usize {
                let [p, q] = [i, i + 1].map(|i| a.lerp(b, i as f32 / n));
                let q = q + way * 0.06;
                let color = m.tint(tone(s.cover.color) * 0.93, 0.05);
                let color = weather(color, p, s.high(p), 0.);
                let wide = m.random(0.20, 0.27);
                for side in [side * wide, -side * wide] {
                    // Its lower end stands over the part before.
                    let ring = [(p, thick * 1.9), (q, thick * 1.45)];
                    let [(p, u), (q, v)] = ring;
                    let low = [p, p + side, q + side, q].map(|p| at(p, -0.05));
                    let high = [
                        at(p, u + 0.05),
                        at(p + side, u),
                        at(q + side, v),
                        at(q, v + 0.05),
                    ];
                    m.solid(&low, &high, color, 0.);
                }
            }
            return;
        }
        // Straw swept round through the crease. It leaves both slopes at their own angle, so
        // no edge of it shows.
        const ACROSS: usize = 12;
        const WIDE: f32 = 0.8;
        let down = (0..8).max_by(|&i, &k| normal(i).dot(-way).total_cmp(&normal(k).dot(-way)));
        m.matter = STRAW + down.unwrap_or(s.eave) as i8;
        let color = tone(s.cover.color);
        // Down to the eave.
        let on = |p: Vec2| self.height(p).is_some();
        let more = (1..12).map(|i| i as f32 * 0.1);
        let more = more.take_while(|d| on(a - way * *d)).last().unwrap_or(0.);
        let a = a - way * (more - 0.15).max(0.);
        let length = a.distance(b);
        let n = (length / 0.22).round().max(1.);
        let row = |i: usize| -> Vec<(Vec3, Vec3, Vec3)> {
            let u = i as f32 / n;
            let p = a.lerp(b, u);
            // It narrows toward both ends, and its edges are as uneven as the straw.
            let foot = ((u * length + 0.1) / 0.9).min(1.);
            let wide = WIDE * foot * ((1. - u) * length / 1.5).clamp(0.15, 1.);
            let ragged = |salt| 0.55 + 0.45 * chance(i as i32, (length * 100.) as i32, salt);
            // Never out over a gable or an eave.
            let reach = |side: Vec2| {
                let far = (1..=8).map(|i| wide * i as f32 / 8.);
                far.take_while(|x| on(p + side * (*x + 0.12)))
                    .last()
                    .unwrap_or(0.02)
            };
            let (left, right) = (reach(-side) * ragged(41), reach(side) * ragged(42));
            let rise = |side: Vec2, by: f32| (at(p + side * by, 0.).y - at(p, 0.).y) / by;
            let steep = ((rise(side, right) + rise(-side, left)) / 2.).clamp(0., 1.2);
            let points: Vec<Vec3> = (0..=ACROSS)
                .map(|k| {
                    let x = k as f32 / ACROSS as f32 * 2. - 1.;
                    let wide = if x < 0. { left } else { right };
                    let x = x * wide;
                    let narrow = left.min(right);
                    let fill = steep * (1. - x.abs() / wide).powi(2) * narrow / 2.;
                    let rib = 0.05 * (drift(vec2(x * 5., u * length * 0.25), 19) - 0.5);
                    let q = p + side * x;
                    at(
                        q,
                        s.soft(q) + (fill + rib) * foot - 0.02 - 0.03 * (1. - foot),
                    )
                })
                .collect();
            (0..=ACROSS)
                .map(|k| {
                    let across = points[(k + 1).min(ACROSS)] - points[k.saturating_sub(1)];
                    let along = at(p + way * 0.1, 0.) - at(p - way * 0.1, 0.);
                    let n = along.cross(across).normalize_or(Vec3::Y);
                    // Shaded in the crease alone.
                    let deep = 1. - (k as f32 / ACROSS as f32 * 2. - 1.).abs();
                    let streak = drift(vec2(k as f32 * 0.8, u * length * 0.3), 27) - 0.6;
                    let shade = 1. - 0.10 * deep + 0.24 * streak * deep;
                    (points[k], if n.y < 0. { -n } else { n }, color * shade)
                })
                .collect()
        };
        for i in 0..n as usize {
            let (p, q) = (row(i), row(i + 1));
            for k in 0..ACROSS {
                m.skin(&[p[k], p[k + 1], q[k + 1], q[k]]);
            }
        }
        m.matter = BUILT;
    }
    /// The curve of the whole roof. It only ever lifts the planes, so walls stay covered, and it
    /// depends on place and height alone, so slopes that meet still meet.
    fn bend(&self) -> Bend {
        let w = &self.wings[0];
        let top = self.wings.iter().map(Wing::top).fold(0.1, f32::max);
        let gable = (0..8).find(|&k| w.sides[k] == Side::Gable);
        let bound = |w: &Wing| w.sides.contains(&Side::Abut);
        let free = self.blocks.is_empty() && !self.wings.iter().any(bound);
        let (axis, middle, half) = gable.map_or((Vec2::X, 0., 1.), |k| {
            let (n, d) = plane(&w.limits, k);
            let (_, back) = plane(&w.limits, (k + 4) % 8);
            (n, (d - back) / 2., (d + back) / 2.)
        });
        let brows = (self.brows.iter())
            .filter_map(|&(x, z)| {
                let p = vec2(x as f32, z as f32) / 100.;
                let on = |w: &&Wing| {
                    w.eaves().find(|&k| {
                        (plane(&w.limits, k).0.dot(p) - plane(&w.limits, k).1).abs() < 0.1
                    })
                };
                let w = self.wings.iter().find(|w| on(w).is_some())?;
                let n = plane(&w.limits, on(&w)?).0;
                Some(Brow {
                    at: p,
                    n,
                    deep: 0.8 * w.top() / w.rise(),
                })
            })
            .collect();
        Bend {
            brows,
            axis,
            middle,
            half,
            top,
            sag: if free && gable.is_some() {
                (0.05 * 2. * half).min(0.6)
            } else {
                0.
            },
            flare: (0.11 * top).min(0.3),
            crest: if free { (0.1 * top).min(0.3) } else { 0. },
        }
    }
}
/// A stretch of eave that swings up, over a door for instance.
struct Brow {
    at: Vec2,
    /// Outward.
    n: Vec2,
    /// How far up the slope it is felt.
    deep: f32,
}
impl Brow {
    const HALF: f32 = 2.2;
    const LIFT: f32 = 1.2;
    fn at(&self, p: Vec2) -> f32 {
        let (x, u) = (self.n.perp().dot(p - self.at), self.n.dot(self.at - p));
        let along = 1. - (x / Self::HALF).powi(2);
        let up = 1. - (u / self.deep).max(0.);
        // Another house of the same plan may lie further out.
        if along <= 0. || up <= 0. || u < -1.5 {
            return 0.;
        }
        Self::LIFT * along * along * up * up * (3. - 2. * up)
    }
}
struct Bend {
    brows: Vec<Brow>,
    /// Along the main ridge, with its middle and half its length.
    axis: Vec2,
    middle: f32,
    half: f32,
    top: f32,
    /// How far the ends of the ridge stand above its middle.
    sag: f32,
    /// How far the eaves sweep up.
    flare: f32,
    /// How far the ridge stands above a straight slope.
    crest: f32,
}
impl Bend {
    /// What the sag of the ridge adds, at this share of the whole height.
    fn ends(&self, p: Vec2, t: f32) -> f32 {
        let along = ((self.axis.dot(p) - self.middle) / self.half).clamp(-1.15, 1.15);
        self.sag * along * along * t.max(0.)
    }
    fn at(&self, p: Vec2, height: f32) -> f32 {
        let t = (height / self.top).clamp(-0.4, 1.15);
        let square = |v: f32| v.max(0.) * v.max(0.);
        self.ends(p, t)
            + self.flare * square((0.35 - t) / 0.55)
            + self.crest * square((t - 0.55) / 0.45)
            + self.brows.iter().map(|b| b.at(p)).sum::<f32>()
    }
}
/// One slope of a wing: clipped to where it is the roof, then laid with its covering.
struct Slope<'a> {
    wing: &'a Wing,
    bend: &'a Bend,
    cover: &'static Cover,
    eave: usize,
    /// Outward in plan, and the distance of the wall.
    n: Vec2,
    d: f32,
    /// Along the eave.
    t: Vec2,
    whole: Vec<Vec2>,
    pieces: Vec<Vec<Vec2>>,
}
/// Sun and rain by height, blots by place.
fn weather(base: Vec3, p: Vec2, high: f32, hand: f32) -> Vec3 {
    let blot = drift(p * 0.42, 5) - 0.5;
    let sun = vec3(0.86, 0.86, 0.90).lerp(vec3(1.22, 1.23, 1.13), (high * 1.3).clamp(0., 1.));
    let color = base * sun * (1. + blot * (0.16 + 0.2 * hand));
    // Moss keeps to the lower half and to one side of the house.
    let damp = drift(p * 0.36 + 7.3, 9) - 0.60 - 0.35 * high;
    let moss = (damp * 7.).clamp(0., 1.) * hand * 0.9;
    color.lerp(tone(0x56633f), moss)
}
impl<'a> Slope<'a> {
    fn new(roof: &'a Roof, bend: &'a Bend, i: usize, e: usize) -> Self {
        let w = &roof.wings[i];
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
        for (k, other) in roof.wings.iter().enumerate() {
            if k != i {
                let tie = if k < i { 0.004 } else { -0.004 };
                pieces = cut(pieces, &other.above(n * rise, LIFT + rise * d, tie, (n, d)));
            }
        }
        for block in &roof.blocks {
            let planes: Vec<_> = (0..8).map(|k| plane(block, k)).collect();
            pieces = cut(pieces, &planes);
        }
        pieces.retain(|p| p.len() > 2);
        Slope {
            wing: w,
            bend,
            cover: &COVERS[usize::from(w.cover)],
            eave: e,
            n,
            d,
            t: n.perp(),
            whole,
            pieces,
        }
    }
    /// A point this far above the slope.
    fn up(&self, p: Vec2, by: f32) -> Vec3 {
        let y = self.wing.on(self.eave, p);
        vec3(p.x, y + self.bend.at(p, y - LIFT) + by, p.y)
    }
    /// Share of the height of the whole roof.
    fn high(&self, p: Vec2) -> f32 {
        (self.wing.on(self.eave, p) - LIFT) / self.bend.top
    }
    /// The place `x` along the eave and `u` inward from the wall.
    fn place(&self, x: f32, u: f32) -> Vec2 {
        self.t * x + self.n * (self.d - u)
    }
    fn inward(&self, p: Vec2) -> f32 {
        self.d - self.n.dot(p)
    }
    fn reach(&self, of: impl Fn(Vec2) -> f32) -> (f32, f32) {
        self.whole
            .iter()
            .map(|p| of(*p))
            .fold((f32::MAX, f32::MIN), |r, v| (r.0.min(v), r.1.max(v)))
    }
    fn build(&self, m: &mut Mason) {
        if self.whole.is_empty() || self.pieces.is_empty() {
            return;
        }
        // Parts cover the whole slope, whatever is cut out of it, so an edit moves none of them.
        let (low, high) = self.reach(|p| self.inward(p));
        let (left, right) = self.reach(|p| self.t.dot(p));
        let size = high - low;
        let row = if self.cover.row > 0. {
            let length = size * (1. + self.wing.rise() * self.wing.rise()).sqrt();
            size / (length / self.cover.row).round().max(1.)
        } else {
            size
        };
        match self.cover.cut {
            Cut::Straw => self.thatch(m, (low, high), (left, right)),
            Cut::Sheet => {
                self.under(m, (low, high), (left, right));
                self.sheets(m, (low, high), (left, right), row);
            }
            _ => {
                self.under(m, (low, high), (left, right));
                self.shingles(m, (low, high), (left, right), row);
            }
        }
        if m.wear.is_empty() && self.cover.cut != Cut::Straw {
            self.rafters(m, (low, high), (left, right));
        }
        self.brow(m);
        self.edges(m);
    }
    /// What shows between the parts.
    fn under(&self, m: &mut Mason, (low, high): (f32, f32), (left, right): (f32, f32)) {
        let [a, b] = [(low, high), (left, right)].map(|(a, b)| ((b - a) / 1.5).ceil().max(1.));
        // Dark, so that a gap never shows wood or wall.
        let color = tone(DARK).lerp(tone(self.cover.color), 0.5) * 0.40;
        for i in 0..a as usize {
            for k in 0..b as usize {
                let u = |i: usize| low + (high - low) * i as f32 / a;
                let x = |k: usize| left + (right - left) * k as f32 / b;
                let cell = [(k, i), (k + 1, i), (k + 1, i + 1), (k, i + 1)];
                let cell = cell.map(|(k, i)| self.place(x(k), u(i))).to_vec();
                for piece in &self.pieces {
                    let part = both(cell.clone(), piece);
                    // Below the tiles by more than its coarse parts miss the curve of the roof.
                    let ring: Vec<Vec3> = part.iter().map(|p| self.up(*p, -0.09)).collect();
                    if ring.len() > 2 {
                        m.face(&ring, Vec3::NEG_Y * 99., color, 0.);
                    }
                }
            }
        }
    }
    /// One flat part: its top, and its sides but for those that `hidden` picks.
    fn part(
        &self,
        m: &mut Mason,
        outline: Vec<Vec2>,
        top: &dyn Fn(Vec2) -> f32,
        color: Vec3,
        hidden: &dyn Fn(Vec2, Vec2) -> bool,
    ) {
        for piece in &self.pieces {
            let part = both(outline.clone(), piece);
            if part.len() < 3 {
                continue;
            }
            let a: Vec<Vec3> = part.iter().map(|p| self.up(*p, -0.08)).collect();
            let b: Vec<Vec3> = part.iter().map(|p| self.up(*p, top(*p))).collect();
            let inside = a.iter().chain(&b).sum::<Vec3>() / (2 * a.len()) as f32;
            m.face(&b, inside, color, 0.);
            for i in 0..part.len() {
                let k = (i + 1) % part.len();
                if !hidden(part[i], part[k]) {
                    m.face(&[a[i], a[k], b[k], b[i]], inside, color * 0.8, 0.);
                }
            }
        }
    }
    /// The boards that close the wall under a brow.
    fn brow(&self, m: &mut Mason) {
        for b in self
            .bend
            .brows
            .iter()
            .filter(|b| b.n.distance(self.n) < 0.01)
        {
            const PARTS: usize = 9;
            let x0 = self.t.dot(b.at);
            let color = tone(WOOD);
            for i in 0..PARTS {
                let x = |i: usize| x0 + Brow::HALF * (2. * i as f32 / PARTS as f32 - 1.);
                let (l, r) = (x(i) + 0.008, x(i + 1) - 0.008);
                let ring = |u: f32| {
                    let top = |x: f32| self.up(self.place(x, u), 0.02);
                    let low = |x: f32| {
                        let p = self.place(x, u);
                        vec3(p.x, -0.1, p.y)
                    };
                    [low(l), low(r), top(r), top(l)]
                };
                let color = m.tint(color, 0.08);
                m.solid(&ring(0.12), &ring(-0.10 - 0.02 * (i % 2) as f32), color, 0.);
            }
        }
    }
    /// What holds the roof, seen where its covering is gone.
    fn rafters(&self, m: &mut Mason, (low, high): (f32, f32), (left, right): (f32, f32)) {
        let n = ((right - left) / 0.8).round().max(1.);
        for i in 0..n as usize {
            let x = left + (right - left) * (i as f32 + 0.5) / n;
            let color = m.tint(tone(WOOD) * 0.9, 0.06);
            // Only where it shows, as whole parts of the covering may lie lower than it.
            let steps = ((high - low) / 0.25).ceil().max(1.);
            let u = |i: usize| low + (high - low) * i as f32 / steps;
            let open = |m: &Mason, i: usize| self.gone(m, self.place(x, (u(i) + u(i + 1)) / 2.));
            let mut i = 0;
            while i < steps as usize {
                let from = i;
                while i < steps as usize && open(m, i) {
                    i += 1;
                }
                if i == from {
                    i += 1;
                    continue;
                }
                let (from, to) = (u(from), u(i));
                let bar = [
                    (x - 0.07, from),
                    (x + 0.07, from),
                    (x + 0.07, to),
                    (x - 0.07, to),
                ];
                let bar = bar.map(|(x, u)| self.place(x, u)).to_vec();
                self.part(m, bar, &|_| -0.02, color, &|_, _| false);
            }
        }
    }
    /// Dark steep roofs show their sides: those toward the moon are paler.
    fn moonlit(&self) -> f32 {
        if self.cover.cut != Cut::Scale {
            return 1.;
        }
        1. + 0.42 * self.n.dot(vec2(0.77, 0.63))
    }
    /// Whether a fire or the years have opened the roof here.
    fn gone(&self, m: &Mason, p: Vec2) -> bool {
        m.wear.is_empty() && drift(p * 0.45, 71) > 0.63 && self.to_cap(p) > 0.5
    }
    /// Metal in long strips. The seams between them stand up.
    fn sheets(&self, m: &mut Mason, (low, high): (f32, f32), (left, right): (f32, f32), row: f32) {
        let &Cover {
            width,
            thick,
            tone: by,
            ..
        } = self.cover;
        let n = ((right - left) / width.0).round().max(1.);
        let x = |i: usize| left + (right - left) * i as f32 / n;
        for i in 0..n as usize {
            let mut from = low - if i % 2 == 1 { row * 0.5 } else { 0. };
            while from < high - 0.02 {
                let to = (from + row).min(high);
                let start = from.max(low);
                let outline = [(x(i), start), (x(i + 1), start), (x(i + 1), to), (x(i), to)];
                let middle = self.place((x(i) + x(i + 1)) / 2., (start + to) / 2.);
                let color = m.tint(tone(self.cover.color), by);
                let color = weather(color, middle, self.high(middle), 0.);
                if to - start > 0.02 && !self.gone(m, middle) {
                    // Each sheet laps over the one below it.
                    let top = |p: Vec2| {
                        let share = ((self.inward(p) - from) / row).clamp(0., 1.);
                        thick * (1.5 - 0.9 * share)
                    };
                    let hidden =
                        |p: Vec2, q: Vec2| self.inward(p).min(self.inward(q)) > start + 0.01;
                    let outline = outline.map(|(x, u)| self.place(x, u)).to_vec();
                    self.part(m, outline, &top, color, &hidden);
                }
                from = to;
            }
            if i > 0 {
                let (l, r) = (x(i) - 0.035, x(i) + 0.035);
                let seam = [(l, low), (r, low), (r, high), (l, high)];
                let seam = seam.map(|(x, u)| self.place(x, u)).to_vec();
                let mark = m.mark();
                let color = tone(self.cover.color) * 1.16;
                self.part(m, seam, &|_| thick + 0.10, color, &|_, _| false);
                m.wash(mark, |v| {
                    let p = vec2(v.x, v.z);
                    weather(Vec3::ONE, p, self.high(p), 0.)
                });
            }
        }
    }
    fn shingles(
        &self,
        m: &mut Mason,
        (low, high): (f32, f32),
        (left, right): (f32, f32),
        row: f32,
    ) {
        let &Cover {
            hand,
            width,
            thick,
            cut,
            ..
        } = self.cover;
        let plank = cut == Cut::Plank;
        let bond = matches!(cut, Cut::Slab | Cut::Point | Cut::Scale);
        let (mut from, mut number) = (low, 0);
        while from < high - 0.05 {
            let to = from + row;
            let first = number == 0;
            let mut x = left;
            if bond {
                // One lattice for the whole slope, so the joints of every second row line up.
                x = (left / width.0).floor() * width.0 - width.0 * 0.5 * (number % 2) as f32;
            } else if number % 2 == 1 {
                x -= m.random(0.3, 0.6) * width.0;
            }
            while x < right - 0.01 {
                // Now and then a slim one between the broad ones.
                let slim = cut == Cut::Tile && m.random(0., 1.) < 0.22;
                let mut end = x + m.random(width.0, width.1) * if slim { 0.55 } else { 1. };
                if !bond && right - end < width.0 * 0.4 {
                    end = right;
                }
                let near = self.place((x + end) / 2., from + (to - from) / 2.);
                let bold = self.bold(near, number);
                let color = m.tint(
                    tone(self.cover.color) * self.moonlit(),
                    self.cover.tone * (0.25 + 0.75 * bold),
                );
                let luck = [0; 5].map(|_| m.random(0., 1.));
                let middle = self.place((x + end) / 2., from + (to - from) / 2.);
                if self.gone(m, middle) {
                    x = end;
                    continue;
                }
                // Parts lie flat where a cap has to cover them. Lifted ones come in groups, with
                // quiet stretches between them, and a few have slipped.
                let capped = self.to_cap(middle) < 0.7;
                let rough = matches!(cut, Cut::Tile | Cut::Split);
                let loose = rough && !capped && drift(middle * 0.5, 33) > 0.70 && luck[0] < 0.7;
                let slipped = rough && !capped && !first && drift(middle * 0.9, 21) > 0.86;
                let color = if slipped { color * 0.86 } else { color };
                let mut slip = match cut {
                    Cut::Split => 0.02 + 0.20 * luck[1],
                    Cut::Tile => 0.04 + 0.12 * luck[1],
                    _ => 0.05,
                } * (0.5 + 0.5 * bold);
                let small = matches!(cut, Cut::Scale | Cut::Slab);
                let level = if small { 0.5 } else { luck[2] };
                let mut lift = thick * (0.95 + 0.15 * level) * (0.72 + 0.28 * bold);
                let mut skew = 0.;
                if first {
                    slip = if cut == Cut::Split {
                        0.02 + 0.10 * luck[1]
                    } else {
                        0.05
                    };
                    lift = thick * 1.4;
                } else if rough {
                    skew = (luck[4] - 0.5) * 0.08 * bold;
                    if slipped {
                        (slip, skew) = (slip + 0.12, skew.signum() * 0.08);
                    }
                    if loose {
                        lift *= 1.35;
                    }
                }
                // What hangs further down lies on a thicker place of the row below, and must clear it.
                let deep = lift + 0.65 * thick * 1.4 * (slip + skew.abs()) / row;
                let (a, b) = if plank {
                    (x + 0.004, end - 0.004)
                } else if matches!(cut, Cut::Scale | Cut::Slab) {
                    (x + 0.005, end - 0.005)
                } else {
                    (x + 0.011, end - 0.011)
                };
                let f = from - slip;
                // Curved parts are made of flat strips from side to side: where each begins, how far
                // it stands up there, and how far its foot is drawn in.
                let strips: &[(f32, f32, f32)] = match cut {
                    Cut::Tile => &[
                        (0., 0., 0.075),
                        (0.27, 0.075, 0.),
                        (0.73, 0.075, 0.),
                        (1., 0., 0.075),
                    ],
                    Cut::Scale => &[
                        (0., 0., 0.20),
                        (0.28, 0.035, 0.03),
                        (0.72, 0.035, 0.03),
                        (1., 0., 0.20),
                    ],
                    Cut::Point => &[(0., 0., 0.28), (0.5, 0.075, -0.06), (1., 0., 0.28)],
                    _ => &[],
                };
                // It runs on under the next row.
                let up = if plank { high + 0.1 } else { to + 0.2 };
                let share = |p: Vec2| ((self.inward(p) - from) / row).clamp(-0.3, 1.);
                let fall = if plank { 0. } else { 0.65 };
                let snow = if m.wear == Wear::Snowy { 0.06 } else { 0. };
                let mark = m.mark();
                if hand > 0.6 && cut != Cut::Tile && m.wear != Wear::Snowy {
                    m.matter = SPLIT + self.eave as i8;
                }
                let lay = |m: &mut Mason, shape: Vec<(f32, f32)>, bow: &dyn Fn(f32) -> f32| {
                    let shape = (shape.into_iter())
                        .map(|(x, u)| self.place(x, u.max(low - 0.2)))
                        .collect();
                    let top = |p: Vec2| {
                        let s = share(p).max(0.);
                        (deep + snow) * (1. - fall * s) + bow(self.t.dot(p)) * (1. - 0.5 * s)
                    };
                    // The upper end, and where two strips of one part or two scales meet.
                    let hidden = |p: Vec2, q: Vec2| {
                        let (u, v) = (self.inward(p), self.inward(q));
                        let (l, r) = (self.t.dot(p), self.t.dot(q));
                        // Over the eave the moulding of the wall would show through.
                        let beside = || {
                            let own = (l - a).abs().min((l - b).abs()) < 0.002;
                            let out = self.t * if l < (a + b) / 2. { -0.05 } else { 0.05 };
                            let near = |by: f32| self.holds(p.lerp(q, by) + out);
                            small && number > 1 && own && near(0.1) && near(0.9)
                        };
                        u.min(v) > up - 0.01 || (l - r).abs() < 0.002 && (bow(l) > 0.01 || beside())
                    };
                    self.part(m, shape, &top, color, &hidden);
                };
                if strips.is_empty() {
                    let foot = if cut == Cut::Slab && !first {
                        let bite = 0.03;
                        vec![(a, f + bite), (a + bite, f), (b - bite, f), (b, f + bite)]
                    } else {
                        vec![(a, f), (b, f + skew)]
                    };
                    let mut shape = vec![(a, up)];
                    shape.extend(foot);
                    shape.push((b, up));
                    lay(m, shape, &|_| 0.);
                }
                for w in strips.windows(2) {
                    let (l, r) = (a + (b - a) * w[0].0, a + (b - a) * w[1].0);
                    let foot =
                        |v: f32, bite: f32| f + bite * if first { 0.4 } else { 1. } + skew * v;
                    let shape = vec![
                        (l, up),
                        (l, foot(w[0].0, w[0].2)),
                        (r, foot(w[1].0, w[1].2)),
                        (r, up),
                    ];
                    let bow = |x: f32| {
                        let t = ((x - l) / (r - l)).clamp(0., 1.);
                        w[0].1 + (w[1].1 - w[0].1) * t
                    };
                    lay(m, shape, &bow);
                }
                m.matter = BUILT;
                m.wash(mark, |v| {
                    let p = vec2(v.x, v.z);
                    let worn = if plank {
                        1.
                    } else {
                        // Dark under the next row, but only where the eye should rest.
                        let shade = 0.165 - 0.33 * share(p).max(0.);
                        0.965 + shade * (0.35 + 0.65 * bold)
                    };
                    weather(Vec3::ONE, middle.lerp(p, 0.5), self.high(p), 0.) * worn
                });
                // Moss goes by whole parts, as a brush would.
                let at = self.high(middle);
                let painted = weather(color, middle, at, hand) / weather(color, middle, at, 0.);
                m.wash(mark, |_| painted);
                if plank && end < right - 0.1 {
                    let (l, r) = (end - 0.055, end + 0.055);
                    let batten = [(l, low - 0.04), (r, low - 0.04), (r, high), (l, high)];
                    let batten = batten.map(|(x, u)| self.place(x, u)).to_vec();
                    let mark = m.mark();
                    let color = m.tint(tone(self.cover.color) * 0.80, 0.05);
                    self.part(m, batten, &|_| thick * 1.15 + 0.06, color, &|_, _| false);
                    m.wash(mark, |v| {
                        let p = vec2(v.x, v.z);
                        weather(Vec3::ONE, p, self.high(p), 0.)
                    });
                }
                x = end;
            }
            from = to;
            number += 1;
        }
    }
    /// How strongly single parts show, from 0 to 1. A large roof is quiet but for its edges and a few
    /// worn patches.
    fn bold(&self, p: Vec2, row: usize) -> f32 {
        let least = match self.cover.cut {
            Cut::Split => 0.40,
            Cut::Tile => 0.45,
            Cut::Plank => 1.,
            _ => 0.10,
        };
        let edge = |far: f32, wide: f32| (1.6 - far / wide).clamp(0., 1.);
        let worn = ((drift(p * 0.30, 55) - 0.62) * 8.).clamp(0., 1.);
        let eave = [1., 0.6].get(row).copied().unwrap_or(0.);
        let most = edge(self.rim(p), 0.6).max(edge(self.to_cap(p), 0.8));
        f32::max(least, most.max(worn).max(eave))
    }
    /// How far a place is from the open edges of the straw.
    fn rim(&self, p: Vec2) -> f32 {
        let w = self.wing;
        (0..8)
            .filter(|&k| match w.sides[k] {
                Side::Eave | Side::Gable => true,
                Side::Abut => w.back > 0,
                _ => false,
            })
            .map(|k| {
                let (n, d) = plane(&w.limits, k);
                d + w.past(k) - n.dot(p)
            })
            .fold(9., f32::min)
    }
    /// The top of the straw over the slope.
    fn soft(&self, p: Vec2) -> f32 {
        self.full(p) + 0.12 * (drift(p * 0.33, 3) - 0.5)
    }
    fn full(&self, p: Vec2) -> f32 {
        let s = 1. - (self.rim(p) / ROUND).clamp(0., 1.);
        self.cover.thick * (0.62 + 0.38 * (1. - s * s).max(0.).sqrt())
    }
    /// Whether the roof really lies here.
    fn holds(&self, p: Vec2) -> bool {
        self.pieces.iter().any(|piece| {
            let middle = piece.iter().sum::<Vec2>() / piece.len() as f32;
            piece.iter().enumerate().all(|(i, &a)| {
                let way = piece[(i + 1) % piece.len()] - a;
                way.perp_dot(p - a) * way.perp_dot(middle - a) >= 0.
            })
        })
    }
    /// Thick straw, combed into bundles that run down the slope. A second, shorter coat lies over it
    /// under the ridge, held by a rod.
    fn thatch(&self, m: &mut Mason, (low, high): (f32, f32), (left, right): (f32, f32)) {
        let hem = |m: &mut Mason| m.random(-0.16, 0.16);
        self.coat(m, (low, high), (left, right), None, &|_| 0.);
        let deep = upper_reach(low, high);
        if high - low > 1.6 {
            let base = high - deep;
            let coat = Coat { base, lift: 0.17 };
            self.coat(m, (low, high), (left, right), Some(coat), &hem);
            self.rod(m, base + 0.34, (left, right));
        }
    }
    fn coat(
        &self,
        m: &mut Mason,
        (low, high): (f32, f32),
        (left, right): (f32, f32),
        upper: Option<Coat>,
        hem: &dyn Fn(&mut Mason) -> f32,
    ) {
        struct Groove {
            /// Along the eave, at the lower and the upper end.
            x: [f32; 2],
            level: f32,
            /// Where the coat starts, and how far it is pulled out over the eave.
            from: f32,
            out: f32,
        }
        let ochre = tone(self.cover.color);
        let grey = tone(0x7f6242);
        let base = upper.as_ref().map_or(low, |c| c.base);
        let lift = upper.as_ref().map_or(0., |c| c.lift);
        let mut grooves = vec![];
        let mut x = left - 0.3;
        let mut group = 0.;
        while x < right + 0.9 {
            if grooves.len() % 3 == 0 {
                group = hem(m);
            }
            grooves.push(Groove {
                x: [x, x + m.random(-0.07, 0.07)],
                level: m.random(-0.03, 0.03),
                from: base + group + hem(m) * 0.5,
                out: m.random(0., 0.13),
            });
            // Slim ones and broad ones.
            x += if m.random(0., 1.) < 0.35 {
                m.random(0.26, 0.36)
            } else {
                m.random(0.42, 0.66)
            };
        }
        let place = |g: &Groove, u: f32| {
            let t = ((u - low) / (high - low)).clamp(0., 1.);
            g.x[0] + (g.x[1] - g.x[0]) * t
        };
        let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
        let rows: &[f32] = if upper.is_some() {
            &[0., 0.05, 0.14, 0.55]
        } else {
            &[0., 0.05, 0.12, 0.24, 0.7, 1.4, 2.2, 3.0, 3.8, 4.6, 5.4, 6.2]
        };
        m.matter = STRAW + self.eave as i8;
        for (i, pair) in grooves.windows(2).enumerate() {
            let (a, b) = (&pair[0], &pair[1]);
            let amp = m.random(0.04, 0.10) * if upper.is_some() { 0.5 } else { 1. };
            // Some bundles run into their neighbor.
            let clear = m.random(0.25, 1.);
            let color = m.random(0.93, 1.07);
            let share = |p: Vec2| {
                let (x, u) = (self.t.dot(p), self.inward(p));
                let (l, r) = (place(a, u), place(b, u));
                (x - l) / (r - l)
            };
            let from = |v: f32| mix(a.from, b.from, v);
            // Grooves are clear at the ends of the straw and soon lose themselves in one soft mass.
            let comb = |p: Vec2| {
                let u = self.inward(p);
                let long = 0.7 + 1.1 * drift(vec2(i as f32 * 0.37, 3.), 41);
                let ends = 1. - ((u - base) / long).clamp(0., 1.);
                let some = ((drift(p * 0.55, 43) - 0.55) * 4.).clamp(0., 1.);
                let edge = (self.to_cap(p) / 0.4).clamp(0., 1.);
                (0.08 + 0.92 * ends * clear).max(0.55 * some) * edge
            };
            let relief = |p: Vec2| {
                let v = share(p);
                let hump = 4. * v * (1. - v);
                (mix(a.level, b.level, v) + amp * hump.max(-0.5)) * comb(p) + lift
            };
            let shift = |p: Vec2| {
                if upper.is_some() {
                    return 0.;
                }
                let v = share(p).clamp(0., 1.);
                let out = mix(a.out, b.out, v) + 0.05 * 4. * v * (1. - v);
                let fade = 1. - ((self.inward(p) - low) / 0.8).clamp(0., 1.);
                out * fade * (self.to_cap(p) / 0.6).clamp(0., 1.)
            };
            let top = |p: Vec2| self.up(p + self.n * shift(p), self.soft(p) + relief(p));
            let normal = |p: Vec2, middle: Vec2| {
                let p = p.lerp(middle, 0.08);
                let h = 0.02;
                let at = |q: Vec2| self.up(q, self.full(q) + relief(q)).y;
                let slope = |way: Vec2| (at(p + way * h) - at(p - way * h)) / (2. * h);
                vec3(-slope(Vec2::X), 1., -slope(Vec2::Y)).normalize()
            };
            let paint = |p: Vec2| {
                let up = ((self.inward(p) - low) / (high - low)).clamp(0., 1.);
                let v = share(p).clamp(0., 1.);
                let dark = 1. - 0.34 * comb(p) * (1. - 4. * v * (1. - v)).powi(2);
                let base = grey.lerp(ochre, (up * 1.5).min(1.));
                base * dark * color * if upper.is_some() { 1.06 } else { 1. }
            };
            const ACROSS: usize = 4;
            for c in 0..ACROSS {
                let v = [c, c + 1].map(|c| c as f32 / ACROSS as f32);
                for (k, s) in rows.iter().enumerate() {
                    let end = |v: f32| match rows.get(k + 1) {
                        Some(s) => (from(v) + s).min(high),
                        None => high,
                    };
                    let start = |v: f32| (from(v) + s).min(high);
                    // Nobody sees what lies under the upper coat.
                    let buried = high - low > 1.6
                        && *s > 1.
                        && start(0.5) > high - upper_reach(low, high) + 0.45;
                    if upper.is_none() && buried {
                        break;
                    }
                    if start(v[0]) >= high && start(v[1]) >= high {
                        break;
                    }
                    let corner = |v: f32, u: f32| self.place(mix(place(a, u), place(b, u), v), u);
                    let cell = vec![
                        corner(v[0], start(v[0])),
                        corner(v[1], start(v[1])),
                        corner(v[1], end(v[1])),
                        corner(v[0], end(v[0])),
                    ];
                    for piece in &self.pieces {
                        let part = both(cell.clone(), piece);
                        if part.len() < 3 {
                            continue;
                        }
                        let middle = part.iter().sum::<Vec2>() / part.len() as f32;
                        let skin: Vec<_> = part
                            .iter()
                            .map(|&p| (top(p), normal(p, middle), paint(p)))
                            .collect();
                        m.skin(&skin);
                        for (j, &p) in part.iter().enumerate() {
                            let q = part[(j + 1) % part.len()];
                            let rim = [p, q].iter().all(|p| self.rim(*p) < 0.004);
                            let start = |p: Vec2| self.inward(p) - from(share(p));
                            let hem = k == 0 && [p, q].iter().all(|p| start(*p) < 0.004);
                            if !(rim || hem && upper.is_some()) {
                                continue;
                            }
                            // Cut at a slant, so the edge throws a shadow. Cut straw is pale.
                            let out = (q - p).perp().normalize_or_zero();
                            let out = if out.dot(middle - p) > 0. { -out } else { out };
                            let deep = if upper.is_some() { lift + 0.08 } else { CUT };
                            let foot =
                                |p: Vec2| top(p) - Vec3::Y * deep - vec3(out.x, 0., out.y) * 0.05;
                            let n = vec3(out.x, 0.45, out.y).normalize();
                            // At a gable one thick shaded edge, at the eave the pale ends show.
                            let (dark, pale) = if hem { (0.80, 1.22) } else { (0.52, 0.86) };
                            m.skin(&[
                                (foot(p), n, paint(p) * dark),
                                (foot(q), n, paint(q) * dark),
                                (top(q), n, paint(q) * pale),
                                (top(p), n, paint(p) * pale),
                            ]);
                        }
                    }
                }
            }
            // The cut ends hang in blunt straps side by side, long and short ones in groups.
            let span = b.x[0] - a.x[0];
            let straps = (span / 0.13).round().max(2.) as usize;
            let group = drift(vec2(a.x[0] * 0.7, self.eave as f32 * 3.1), 63);
            let bundle = (0.12 + 0.20 * group) * m.random(0.75, 1.25);
            for k in 0..straps {
                let v = (k as f32 + 0.5) / straps as f32;
                let long = bundle * (0.7 + 0.3 * 4. * v * (1. - v)) * m.random(0.65, 1.2);
                let half = span / straps as f32 * m.random(0.50, 0.68);
                let lean = m.random(-0.04, 0.04);
                let slant = m.random(-0.05, 0.05);
                let shade = m.random(0.90, 1.12);
                // One lies over the next.
                let over = 0.015 + 0.025 * (k % 2) as f32;
                let u = from(v);
                let at = |x: f32, u: f32| self.place(mix(place(a, u), place(b, u), v) + x, u);
                let root = at(0., u + 0.16);
                let whole = [-half, half].iter().all(|x| {
                    let p = at(*x, u + 0.02);
                    self.holds(p) || self.rim(p) < 0.
                });
                if !self.holds(root) || !whole || self.to_cap(root) < 0.45 {
                    continue;
                }
                let back = [-half, half].map(|x| top(at(x * 0.8, u + 0.16)) + Vec3::Y * 0.004);
                let edge = [-half, half].map(|x| top(at(x, u)) + Vec3::Y * over);
                let ends = [(-half, slant), (half, -slant)].map(|(x, by)| {
                    let long = long + by;
                    if upper.is_some() {
                        let p = at(x * 0.8 + lean, u - long);
                        self.up(p, self.soft(p) + 0.045 + over)
                    } else {
                        // At the eave they bend over the edge.
                        let p = top(at(x * 0.8 + lean, u));
                        let out = self.n * (0.05 + long * 0.40);
                        p + vec3(out.x, over - long * 1.05, out.y)
                    }
                });
                let way = |by: f32, side: f32| {
                    let n = self.n * by + self.t * side;
                    vec3(n.x, 1., n.y).normalize()
                };
                let color = paint(at(0., u + 0.16));
                let (l, r) = (-0.35, 0.35);
                m.skin(&[
                    (back[0], normal(root, root), color),
                    (back[1], normal(root, root), color),
                    (edge[1], way(1.0, r), color * 1.08 * shade),
                    (edge[0], way(1.0, l), color * 1.08 * shade),
                ]);
                m.skin(&[
                    (edge[0], way(1.0, l), color * 1.08 * shade),
                    (edge[1], way(1.0, r), color * 1.08 * shade),
                    (ends[1], way(1.5, r), color * 1.26 * shade),
                    (ends[0], way(1.5, l), color * 1.26 * shade),
                ]);
            }
        }
        m.matter = BUILT;
    }
    /// The rod that holds the upper coat, with its ties.
    fn rod(&self, m: &mut Mason, u: f32, (left, right): (f32, f32)) {
        let wood = tone(0x5a4530);
        let lies = |x: f32, u: f32| {
            let p = self.place(x, u);
            self.up(p, self.soft(p) + 0.17 + 0.07)
        };
        let free = |x: f32, u: f32| {
            let p = self.place(x, u);
            self.holds(p) && self.to_cap(p) > 0.35
        };
        // Whole stretches of free slope, each with its own rod.
        let step = 0.12;
        let n = ((right - left) / step) as usize;
        let mut i = 0;
        while i < n {
            let from = i;
            while i < n && free(left + i as f32 * step, u) {
                i += 1;
            }
            let (a, b) = (left + from as f32 * step, left + i as f32 * step - step);
            i += 1;
            if b - a < 0.7 {
                continue;
            }
            // Short parts follow the bend of the roof.
            let parts = ((b - a) / 0.62).ceil();
            let x = |i: usize| a + (b - a) * i as f32 / parts;
            for i in 0..parts as usize {
                m.log(lies(x(i), u), lies(x(i + 1), u), 0.042, wood, tone(PALE));
                if i % 2 == 0 {
                    // A tie goes over the rod and into the straw.
                    let x = (x(i) + x(i + 1)) / 2.;
                    let rope = tone(0x4c3a2b);
                    let [a, b] = [u - 0.10, u + 0.10].map(|u| lies(x, u) - Vec3::Y * 0.05);
                    let c = lies(x, u) + Vec3::Y * 0.055;
                    m.log(a, c, 0.03, rope, rope);
                    m.log(c, b, 0.03, rope, rope);
                }
            }
        }
    }
    /// How far a place is from the nearest ridge or hip of this slope.
    fn to_cap(&self, p: Vec2) -> f32 {
        let w = self.wing;
        (w.eaves().filter(|&f| f != self.eave))
            .map(|f| {
                let (o, c) = plane(&w.limits, f);
                let across = o - self.n;
                (across.dot(p) - (c - self.d)).abs() / across.length()
            })
            .fold(9., f32::min)
    }
    /// Boards along the outer edges, and where the slope ends at a taller wall.
    fn edges(&self, m: &mut Mason) {
        let (w, e) = (self.wing, self.eave);
        let straw = self.cover.cut == Cut::Straw;
        for piece in &self.pieces {
            for (j, &a) in piece.iter().enumerate() {
                let b = piece[(j + 1) % piece.len()];
                if a.distance(b) < 0.05 {
                    continue;
                }
                for k in (0..8).filter(|&k| matches!(w.sides[k], Side::Eave | Side::Gable)) {
                    let (n, d) = plane(&w.limits, k);
                    let d = d + w.past(k);
                    if !straw && [a, b].iter().all(|p| (n.dot(*p) - d).abs() < 0.004) {
                        self.board(m, (a, b), n, k == e);
                    }
                }
                for k in (0..8).filter(|&k| w.sides[k] == Side::Abut) {
                    let (n, d) = plane(&w.limits, k);
                    let d = d + w.past(k);
                    if [a, b].iter().all(|p| (n.dot(*p) - d).abs() < 0.004) {
                        self.apron(m, (a, b), n);
                    }
                }
            }
        }
    }
    fn board(&self, m: &mut Mason, (a, b): (Vec2, Vec2), n: Vec2, eave: bool) {
        let w = self.wing;
        // From the foot up.
        let (mut a, mut b) = if self.inward(a) > self.inward(b) {
            (b, a)
        } else {
            (a, b)
        };
        let meets = |p: Vec2| {
            (w.eaves().filter(|&f| f != self.eave))
                .find(|&f| (w.on(self.eave, p) - w.on(f, p)).abs() < 0.006)
        };
        let peak = if eave { None } else { meets(b) };
        let way = (b - a).normalize();
        // One of two crossing boards lies outside the other.
        let front = if peak.is_some_and(|f| f > self.eave) {
            0.05
        } else {
            0.
        };
        if !eave {
            a -= way * 0.1;
        }
        let sharp = peak.is_some_and(|f| (f + 8 - self.eave) % 8 == 4);
        if sharp && w.rise() > 0.4 {
            b += way * 0.55;
        }
        let color = tone(self.trim().0);
        let steps = (a.distance(b) / 1.3).ceil().max(1.);
        let (low, top, inner, outer) = if eave {
            (-0.32, -0.10, 0.10, 0.0)
        } else {
            (-0.20, self.cover.thick + 0.13, 0.05, 0.11 + front)
        };
        let color = if eave { color * 0.72 } else { color };
        let color = m.tint(color, 0.05);
        for i in 0..steps as usize {
            let [p, q] = [i, i + 1].map(|i| a.lerp(b, i as f32 / steps));
            let grow = |i: usize| {
                if sharp && i == steps as usize && !eave {
                    0.07
                } else {
                    0.
                }
            };
            let ring = |by: f32, sign: f32| {
                [
                    self.up(p - n * inner, by + sign * grow(i)),
                    self.up(q - n * inner, by + sign * grow(i + 1)),
                    self.up(q + n * outer, by + sign * grow(i + 1)),
                    self.up(p + n * outer, by + sign * grow(i)),
                ]
            };
            m.solid(&ring(low, -1.), &ring(top, 1.), color, 0.);
        }
    }
    /// Colors of the edge boards, and of the board at a taller wall.
    fn trim(&self) -> (u32, u32) {
        if self.cover.cut == Cut::Scale {
            (0x55495a, 0x35323f)
        } else {
            (EDGE, DARK)
        }
    }
    /// A board that closes the joint with a taller wall.
    fn apron(&self, m: &mut Mason, (a, b): (Vec2, Vec2), n: Vec2) {
        let straw = self.cover.cut == Cut::Straw;
        if self.wing.back > 0 {
            self.weatherboard(m, (a, b), n);
            return;
        }
        if straw && n.dot(self.n) < -0.9 {
            let ground = |p: Vec2| self.up(p, self.soft(p) + 0.04).y;
            let color = tone(self.cover.color) * 1.08;
            let (a, b) = if self.t.dot(b - a) < 0. {
                (b, a)
            } else {
                (a, b)
            };
            let past = self.t * 0.12;
            let line = (a - n * 0.40 - past, b - n * 0.40 + past);
            bolster(m, line, &ground, self.eave, color, 1.);
            return;
        }
        let color = m.tint(tone(self.trim().1) * 1.08, 0.04);
        let top = self.cover.thick * if straw { 1. } else { 1.2 };
        let parts = (a.distance(b) / 1.5).ceil().max(1.);
        for i in 0..parts as usize {
            let [p, q] = [i, i + 1].map(|i| a.lerp(b, i as f32 / parts));
            let ring = |back: f32, front: f32| {
                let deep = 0.44;
                [
                    self.up(p, back),
                    self.up(q, back),
                    self.up(q - n * deep, front),
                    self.up(p - n * deep, front),
                ]
            };
            m.solid(
                &ring(-0.05, -0.05),
                &ring(top + 0.16, top + 0.07),
                color,
                0.,
            );
        }
    }
    /// A sloping board over the joint with the wall. It ends with the wall, which is as long as the
    /// side without its verges.
    fn weatherboard(&self, m: &mut Mason, (a, b): (Vec2, Vec2), n: Vec2) {
        let along = n.perp();
        let (low, high) = (convex(&self.wing.limits).iter())
            .filter(|p| (n.dot(**p) - plane(&self.wing.limits, (self.eave + 4) % 8).1).abs() < 0.01)
            .map(|p| along.dot(*p))
            .fold((f32::MAX, f32::MIN), |r, x| (r.0.min(x), r.1.max(x)));
        let at = |p: Vec2| p + along * (along.dot(p).clamp(low, high) - along.dot(p));
        let (a, b) = (at(a), at(b));
        // Over the second coat of the straw.
        let rise = self.cover.thick
            + if self.cover.cut == Cut::Straw {
                0.24
            } else {
                0.02
            };
        let color = m.tint(tone(self.trim().1) * 0.9, 0.04);
        let parts = (a.distance(b) / 2.4).ceil().max(1.);
        for i in 0..parts as usize {
            let [p, q] = [i, i + 1].map(|i| a.lerp(b, i as f32 / parts));
            let ring = |back: f32, front: f32| {
                [
                    self.up(p, back),
                    self.up(q, back),
                    self.up(q - n * 0.42, front),
                    self.up(p - n * 0.42, front),
                ]
            };
            m.solid(&ring(0.1, 0.1), &ring(rise + 0.2, rise + 0.08), color, 0.);
        }
    }
}
/// A round roll of straw along a ridge or hip, tied down with ropes.
fn bolster(
    m: &mut Mason,
    (a, b): (Vec2, Vec2),
    ground: &dyn Fn(Vec2) -> f32,
    eave: usize,
    color: Vec3,
    size: f32,
) {
    let (half, tall) = (0.50 * size, 0.34 * size);
    let (length, way) = (a.distance(b), (b - a).normalize());
    let side = way.perp();
    let ties = (length / 1.35).round().max(1.);
    let space = length / ties;
    // No two bundles are alike in length or girth.
    let knots: Vec<f32> = (0..ties as usize)
        .map(|i| (i as f32 + 0.5 + m.random(-0.17, 0.17)) * space)
        .collect();
    let girth: Vec<f32> = (0..=knots.len()).map(|_| m.random(0.92, 1.10)).collect();
    let arc: Vec<Vec2> = (0..=6)
        .map(|i| Vec2::from_angle(std::f32::consts::PI * i as f32 / 6.))
        .collect();
    let ring = |x: f32, grow: f32| -> Vec<(Vec3, Vec3)> {
        // Thin where a rope holds it, and round at both ends.
        let i = knots.partition_point(|k| *k < x);
        let far = |k: Option<&f32>| k.map_or(9., |k| (x - k).abs());
        let near = far(knots.get(i)).min(far(i.checked_sub(1).and_then(|i| knots.get(i))));
        let thin = (1. - near / 0.30).max(0.);
        let pinch = (1. - 0.17 * thin * thin) * (girth[i] + (1. - girth[i]) * thin);
        let tip = (x.min(length - x) / 0.16).clamp(0., 1.);
        let size = pinch * (0.72 + 0.28 * (1. - (1. - tip) * (1. - tip)).sqrt()) + grow;
        arc.iter()
            .map(|d| {
                let p = a + way * x + side * (d.x * half * size);
                let middle = a + way * x;
                // Hangs down over both slopes.
                let y = ground(p).max(ground(middle) - 0.42) + 0.02 + d.y * tall * size;
                let y = y - if d.y < 0.01 { 0.12 } else { 0. };
                let n = vec3(side.x * d.x, d.y + 0.15, side.y * d.x).normalize();
                (vec3(p.x, y, p.y), n)
            })
            .collect()
    };
    let mut at: Vec<f32> = vec![0., 0.05, 0.16, length - 0.16, length - 0.05, length];
    for (i, x) in knots.iter().enumerate() {
        at.extend([-0.3, -0.14, -0.045, 0.045, 0.14, 0.3].map(|by| x + by));
        at.push(i as f32 * space);
    }
    at.retain(|x| (0. ..=length).contains(x));
    at.sort_by(f32::total_cmp);
    at.dedup_by(|a, b| *a - *b < 0.01);
    m.matter = STRAW + eave as i8;
    for x in at.windows(2) {
        let (p, q) = (ring(x[0], 0.), ring(x[1], 0.));
        for i in 0..arc.len() - 1 {
            let set = [p[i], p[i + 1], q[i + 1], q[i]];
            m.skin(&set.map(|(v, n)| (v, n, color)));
        }
    }
    m.matter = BUILT;
    let middle = |x: f32| {
        let p = a + way * x;
        vec3(p.x, ground(p), p.y)
    };
    for x in [0., length] {
        let end: Vec<Vec3> = ring(x, 0.).iter().map(|r| r.0).collect();
        m.face(&end, middle(length / 2.), color * 1.05, 0.);
    }
    let rope = tone(0x4c3a2b);
    for &x in &knots {
        let (p, q) = (ring(x - 0.045, 0.05), ring(x + 0.045, 0.05));
        for i in 0..arc.len() - 1 {
            let set = [p[i].0, p[i + 1].0, q[i + 1].0, q[i].0];
            m.face(&set, middle(x), rope, 0.);
        }
        for (r, x) in [(p, x + 0.2), (q, x - 0.2)] {
            let r: Vec<Vec3> = r.iter().map(|r| r.0).collect();
            m.face(&r, middle(x), rope * 0.8, 0.);
        }
    }
}
/// A stretch of ridge or hip between a slope and the one over the eave `f`, up the hip from a to b.
struct Crest<'a> {
    s: &'a Slope<'a>,
    f: usize,
    a: Vec2,
    b: Vec2,
    level: bool,
}
/// What cuts a slope into pieces does not cut these.
fn crests<'a>(slopes: &'a [Slope<'a>]) -> Vec<Crest<'a>> {
    let mut out = vec![];
    for s in slopes {
        let w = s.wing;
        for f in w.eaves().filter(|&f| f > s.eave) {
            let meet = |p: Vec2| (w.on(s.eave, p) - w.on(f, p)).abs() < 0.006;
            let mut found: Vec<(Vec2, Vec2)> = vec![];
            for piece in &s.pieces {
                for (j, &a) in piece.iter().enumerate() {
                    let b = piece[(j + 1) % piece.len()];
                    if meet(a) && meet(b) && a.distance(b) > 0.01 {
                        found.push((a, b));
                    }
                }
            }
            let Some(&(o, q)) = found.first() else {
                continue;
            };
            // Up the hip, or along the ridge.
            let mut way = (q - o).normalize();
            if w.on(f, o + way) < w.on(f, o) {
                way = -way;
            }
            let mut spans: Vec<(f32, f32)> = (found.iter())
                .map(|(a, b)| (way.dot(*a - o), way.dot(*b - o)))
                .map(|(a, b)| (a.min(b), a.max(b)))
                .collect();
            spans.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut whole: Vec<(f32, f32)> = vec![];
            for (a, b) in spans {
                match whole.last_mut() {
                    Some(last) if a < last.1 + 0.08 => last.1 = last.1.max(b),
                    _ => whole.push((a, b)),
                }
            }
            out.extend(
                whole
                    .into_iter()
                    .filter(|(a, b)| b - a > 0.3)
                    .map(|(a, b)| Crest {
                        s,
                        f,
                        a: o + way * a,
                        b: o + way * b,
                        level: (f + 8 - s.eave) % 8 == 4,
                    }),
            );
        }
    }
    out
}
/// The bold tops of ridges and hips, and a hub over each point where several of them meet.
fn caps(m: &mut Mason, roof: &Roof, slopes: &[Slope], stacks: &[Vec2]) {
    let Some(first) = slopes.first() else { return };
    let (w, straw) = (first.wing, first.cover.cut == Cut::Straw);
    let mut ends: Vec<Vec2> = vec![];
    let mut lines = vec![];
    for Crest { s, f, a, b, level } in crests(slopes) {
        let (long, way) = (a.distance(b), (b - a).normalize());
        // Plans keep chimneys clear of it. If one is not, the cap stops there.
        let cuts: Vec<(f32, f32)> = (stacks.iter())
            .filter(|p| way.perp_dot(**p - a).abs() < 0.75)
            .map(|p| (way.dot(*p - a) - 0.45, way.dot(*p - a) + 0.45))
            .collect();
        for (from, to) in super::shape::spans(0., long, &cuts) {
            if to - from > 0.3 {
                let (from, to) = (a + way * from, a + way * to);
                ends.extend([from, to]);
                lines.push((s, f, from, to, level));
            }
        }
    }
    let count = |p: Vec2| ends.iter().filter(|e| e.distance(p) < 0.2).count();
    let paint = |m: &mut Mason, p: Vec2| {
        let color = m.tint(tone(first.cover.color) * first.cover.cap, 0.04);
        weather(color, p, 0.6, 0.)
    };
    // Where two hips leave a hub close together, their caps grow from a point as they part.
    let rivals: Vec<Vec<(Vec2, Vec2)>> = (0..lines.len())
        .map(|i| {
            let (.., a, b, level) = lines[i];
            (lines.iter().enumerate())
                .filter(|&(k, &(.., c, d, other))| {
                    let near = b.distance(d) < 0.95;
                    let way = (a - b).normalize().dot((c - d).normalize());
                    k != i && !level && !other && near && way > 0.6
                })
                .map(|(_, &(.., c, d, _))| (c, d))
                .collect()
        })
        .collect();
    for (&(s, f, a, b, level), rivals) in lines.iter().zip(&rivals) {
        let (half, thick) = match (straw, level) {
            (true, _) => (0.40, 0.20),
            (_, true) => (0.36, 0.15),
            _ => (0.27, 0.13),
        };
        let base = |p: Vec2| {
            if straw {
                s.soft(p) - 0.02
            } else {
                s.cover.thick * 0.75
            }
        };
        let way = (b - a).normalize();
        let side = way.perp() * half;
        // Out over the edge of the roof, or on into the slope or the wall where it ends.
        let past = |p: Vec2, way: Vec2| {
            if count(p) > 1 {
                0.
            } else if s.rim(p) < 0.01 {
                match (level, straw) {
                    // Straw stands out beyond the gable, so that its end covers the peak.
                    (true, true) => 0.24,
                    (true, false) => 0.02,
                    _ => 0.07,
                }
            } else {
                // On into the other slope until that has swallowed the cap.
                let full = thick + 0.2;
                (2..=16)
                    .map(|i| 0.05 * i as f32)
                    .take_while(|t| roof.height(p + way * *t).is_some())
                    .find(|t| {
                        let q = p + way * *t;
                        let own = w.on(s.eave, q).min(w.on(f, q));
                        roof.height(q).is_some_and(|y| y > own + full)
                    })
                    .unwrap_or(0.14)
            }
        };
        let (a, b) = (a - way * past(a, -way), b + way * past(b, way));
        if straw {
            // On the lower of the two slopes.
            let top = |p: Vec2| {
                let y = w.on(s.eave, p).min(w.on(f, p));
                y + s.bend.at(p, y - LIFT) + base(p)
            };
            let color = tone(first.cover.color) * 1.08;
            // Lighter on hips than on the ridge.
            bolster(
                m,
                (a, b),
                &top,
                s.eave,
                color,
                if level { 1. } else { 0.66 },
            );
            continue;
        }
        let n = (a.distance(b) / 1.0).round().max(1.);
        // Height of the roof itself, on whichever of the two slopes lies there.
        let ground = |p: Vec2| {
            let y = w.on(s.eave, p).min(w.on(f, p));
            y + s.bend.at(p, y - LIFT)
        };
        let ring = |p: Vec2, lip: f32| {
            let top = base(p) + thick + lip;
            let room = |(c, d): &(Vec2, Vec2)| (*d - *c).normalize().perp_dot(p - *c).abs() / 2.;
            let room = rivals.iter().map(room).fold(half, f32::min);
            let side = side * ((room - 0.02).max(0.05) / half) * (1. + lip);
            let at = |p: Vec2, by: f32| vec3(p.x, ground(p) + by, p.y);
            [
                at(p - side, -0.05),
                at(p + side, -0.05),
                at(p + side, top),
                at(p, top + 0.03),
                at(p - side, top),
            ]
        };
        for i in 0..n as usize {
            let [p, q] = [i, i + 1].map(|i| a.lerp(b, i as f32 / n));
            let color = paint(m, (p + q) / 2.);
            // The lower end of each part stands over the one before, with a dark joint between them
            // as deep as those of the tiles.
            let last = i + 1 == n as usize;
            let gap = if last { 0. } else { 0.03 };
            m.solid(&ring(p, 0.05), &ring(q - way * gap, 0.), color, 0.);
            if !last {
                m.solid(
                    &ring(q - way * 0.05, -0.05),
                    &ring(q + way * 0.02, -0.05),
                    color * 0.35,
                    0.,
                );
            }
        }
    }
    // Close hubs become one.
    let mut hubs: Vec<Vec<Vec2>> = vec![];
    for &p in ends.iter().filter(|e| count(**e) > 1) {
        match hubs
            .iter_mut()
            .find(|h| h.iter().any(|q| q.distance(p) < 0.95))
        {
            Some(hub) => hub.push(p),
            None => hubs.push(vec![p]),
        }
    }
    for hub in hubs {
        let p = hub.iter().sum::<Vec2>() / hub.len() as f32;
        let reach = hub.iter().map(|q| q.distance(p)).fold(0., f32::max);
        let s = lines[0].0;
        let high = |p: Vec2| w.height(p) + s.bend.at(p, w.height(p) - LIFT);
        let crest = hub.iter().map(|p| high(*p)).fold(0., f32::max);
        if straw {
            // On a point it is a bound tuft, on the end of a ridge a round cap.
            let at = |q: &Vec2| (lines.iter()).any(|l| l.4 && (l.2 == *q || l.3 == *q));
            let color = tone(first.cover.color) * 1.06;
            let foot = vec3(p.x, crest + s.soft(p), p.y);
            tuft(
                m,
                foot,
                1. + reach * 0.5,
                color,
                s.eave,
                !hub.iter().any(at),
            );
            continue;
        }
        let (wide, base) = (0.42, s.cover.thick * 0.75 + 0.15);
        let top = crest + base;
        let ring: Vec<Vec2> = (0..8)
            .map(|i| Vec2::from_angle((i as f32 + 0.5) * std::f32::consts::FRAC_PI_4))
            .map(|d| p + d * (wide + reach * 0.35))
            .collect();
        let color = paint(m, p);
        m.drumstone(&ring, (top - 0.6, top + 0.07), color, 0.10);
    }
}
/// Straw over the point where hips meet. A tall one is tied and spreads again above the rope.
fn tuft(m: &mut Mason, foot: Vec3, size: f32, color: Vec3, eave: usize, tall: bool) {
    const N: usize = 12;
    // Radius, height, how far the surface looks up, and shade.
    let shape: &[(f32, f32, f32, f32)] = if tall {
        &[
            (0.74, -0.50, 0.7, 0.86),
            (0.60, -0.02, 0.6, 1.0),
            (0.36, 0.34, 0.3, 0.92),
            (0.25, 0.50, 0.1, 0.72),
            (0.31, 0.66, -0.1, 0.95),
            (0.40, 0.92, -0.1, 1.12),
            (0.20, 0.96, 1.5, 1.24),
            (0., 0.90, 3., 1.10),
        ]
    } else {
        &[
            (0.66, -0.34, 0.6, 0.86),
            (0.62, 0.06, 0.8, 1.0),
            (0.42, 0.28, 1.5, 1.08),
            (0., 0.36, 3., 1.08),
        ]
    };
    let size = if tall { size.min(1.1) } else { size };
    let ring = |k: usize| -> Vec<(Vec3, Vec3, Vec3)> {
        let (r, y, up, shade) = shape[k];
        (0..N)
            .map(|i| {
                let d = Vec2::from_angle(std::f32::consts::TAU * i as f32 / N as f32);
                // Bundles stand out in turn, most of all at the loose ends.
                let bundle = if i % 2 == 0 { 1.05 } else { 0.94 };
                let r = r * size * bundle;
                let y = y + 0.05 * (drift(d * 3. + k as f32, 13) - 0.5);
                let n = vec3(d.x, up, d.y).normalize();
                (foot + vec3(d.x * r, y, d.y * r), n, color * shade)
            })
            .collect()
    };
    m.matter = STRAW + eave as i8;
    for k in 0..shape.len() - 1 {
        let (p, q) = (ring(k), ring(k + 1));
        for i in 0..N {
            let j = (i + 1) % N;
            m.skin(&[p[i], p[j], q[j], q[i]]);
        }
    }
    m.matter = BUILT;
    if tall {
        let band: Vec<Vec2> = (0..N)
            .map(|i| Vec2::from_angle(std::f32::consts::TAU * i as f32 / N as f32))
            .map(|d| vec2(foot.x, foot.z) + d * 0.30 * size)
            .collect();
        for y in [0.42, 0.50] {
            let rope = m.tint(tone(0x4c3a2b), 0.08);
            m.column(&band, (foot.y + y, foot.y + y + 0.07), rope, 0.);
        }
    }
}
/// How far the upper coat of straw comes down from the ridge.
fn upper_reach(low: f32, high: f32) -> f32 {
    1.15f32.min((high - low) * 0.42)
}
/// The upper coat of straw: where it starts, and how far it lies over the lower one.
struct Coat {
    base: f32,
    lift: f32,
}
/// Lead round a chimney, dressed down over the tiles. It hides where the slope cuts the stones.
fn flashing(m: &mut Mason, slopes: &[Slope], at: Vec2) {
    let s = (slopes.iter())
        .min_by(|a, b| {
            let [a, b] = [a, b].map(|s| s.wing.on(s.eave, at));
            a.total_cmp(&b)
        })
        .unwrap();
    let thick = s.cover.thick;
    let point = |d: Vec2, r: f32, by: f32| {
        let p = at + d * r;
        let y = s.wing.height(p);
        vec3(p.x, y + s.bend.at(p, y - LIFT) + by, p.y)
    };
    let ways = [vec2(-1., -1.), vec2(1., -1.), vec2(1., 1.), vec2(-1., 1.)];
    for i in 0..4 {
        let (a, b) = (ways[i], ways[(i + 1) % 4]);
        let color = m.tint(tone(0x48474b), 0.05);
        // In two halves, so that it follows a ridge.
        for (a, b) in [(a, (a + b) / 2.), ((a + b) / 2., b)] {
            let low = [(a, 0.50), (b, 0.50), (b, 0.78), (a, 0.78)].map(|(d, r)| point(d, r, 0.));
            let high = [
                (a, 0.50, 0.24),
                (b, 0.50, 0.24),
                (b, 0.78, 0.05),
                (a, 0.78, 0.05),
            ]
            // Above loose parts too.
            .map(|(d, r, by)| point(d, r, thick * 1.75 + by));
            m.solid(&low, &high, color, 0.);
        }
    }
}
/// An apron of straw dressed round a chimney: square at the stack, drawn out down the slope to a ragged hem.
fn collar(m: &mut Mason, slopes: &[Slope], at: Vec2) {
    const N: usize = 32;
    let s = (slopes.iter())
        .min_by(|a, b| {
            let [a, b] = [a, b].map(|s| s.wing.on(s.eave, at));
            a.total_cmp(&b)
        })
        .unwrap();
    let color = tone(s.cover.color);
    let ground = |p: Vec2| {
        let y = s.wing.height(p);
        y + s.bend.at(p, y - LIFT) + s.soft(p)
    };
    let rise = |p: Vec2, by: f32| {
        let along = |d: Vec2| (ground(p + d * by) - ground(p - d * by)) / (2. * by);
        vec2(along(Vec2::X), along(Vec2::Y))
    };
    let down = -rise(at, 0.5).normalize_or_zero();
    // From the stack outward: distance, height over the straw, and shade.
    let bow = [
        (0.40, 0.15, 0.78),
        (0.58, 0.13, 0.96),
        (0.80, 0.08, 1.02),
        (0.94, -0.05, 0.70),
    ];
    m.matter = STRAW + s.eave as i8;
    let rings: Vec<Vec<(Vec3, Vec3, Vec3)>> = (bow.iter().enumerate())
        .map(|(k, &(r, up, shade))| {
            (0..N)
                .map(|i| {
                    let d = Vec2::from_angle(std::f32::consts::TAU * i as f32 / N as f32);
                    let square = 1. / (d.x.powi(4) + d.y.powi(4)).powf(0.25);
                    let out = k as f32 / 3.;
                    let low = d.dot(down).max(0.);
                    let torn = 0.16 * (i % 2) as f32 + 0.14 * (drift(d * 5. + at, 17) - 0.5);
                    let far = 1. + out * out * low * (0.35 + torn);
                    let p = at + d * r * square * far;
                    let lean = rise(p, 0.12);
                    let n =
                        vec3(d.x * 0.3 * out - lean.x, 1., d.y * 0.3 * out - lean.y).normalize();
                    let streak = 0.93 + 0.14 * drift(d * 7. + at, 5);
                    (vec3(p.x, ground(p) + up, p.y), n, color * shade * streak)
                })
                .collect()
        })
        .collect();
    for w in rings.windows(2) {
        for i in 0..N {
            let k = (i + 1) % N;
            m.skin(&[w[0][i], w[0][k], w[1][k], w[1][i]]);
        }
    }
    m.matter = BUILT;
}
pub fn convex_holds(limits: &Limits, p: Vec2) -> bool {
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
