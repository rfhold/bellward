//! What covers the ground: soil at the foot of walls, beds, yards and paths. `Land` bakes all of it
//! into one map of distances. The ground shader, the planting and the minimap read that map, so
//! turf gives way to a building the same way it gives way to the old path.
use super::{
    CELL, MATERIALS,
    material::{FLOORS, Family, is_laid},
    plan::{Cells, Edge, Plan, Point, Storey, border, covers},
    shape::rectangle,
    town::TOWN,
    yard::chance,
};
use glam::{Vec2, vec2};
use std::sync::LazyLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Soil {
    Dirt,
    /// Turf right up to the wall.
    Grass,
    Gravel,
    Mulch,
    /// Dug over in rows.
    Tilled,
    /// Large fitted stones.
    Flags,
    Cobbles,
    /// Single stones with ground between them.
    Steps,
    /// A walk of short boards.
    Planks,
    /// None: the wall stands in the river or the sea. Only for the foot of walls.
    Water,
}
pub const SOILS: [(&str, Soil); 9] = [
    ("dirt", Soil::Dirt),
    ("grass", Soil::Grass),
    ("gravel", Soil::Gravel),
    ("mulch", Soil::Mulch),
    ("tilled", Soil::Tilled),
    ("flags", Soil::Flags),
    ("cobbles", Soil::Cobbles),
    ("steps", Soil::Steps),
    ("planks", Soil::Planks),
];
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Edging {
    None,
    Stones,
    Logs,
    Boards,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Planting {
    None,
    Flowers,
    Herbs,
    Shrubs,
    Greens,
    /// Shrubs, flowers and grasses together.
    Mixed,
}
fn named<T: Copy>(all: &[(&str, T)], name: &str) -> Result<T, String> {
    let known = all.iter().find(|n| n.0 == name).map(|n| n.1);
    known.ok_or_else(|| {
        let names: Vec<&str> = all.iter().map(|n| n.0).collect();
        format!("{name} is none of {}", names.join(", "))
    })
}
impl Soil {
    pub fn named(name: &str) -> Result<Self, String> {
        named(&SOILS, name)
    }
    pub fn paved(self) -> bool {
        matches!(self, Soil::Flags | Soil::Cobbles | Soil::Steps)
    }
    /// The four distances for a place this far outside something covered with this soil.
    fn mark(self, d: f32) -> [f32; 4] {
        let (trod, gravel, mulch) = match self {
            Soil::Grass | Soil::Water => (FAR, FAR, FAR),
            Soil::Dirt => (d + 0.7, FAR, FAR),
            Soil::Gravel => (d + 0.62, d, FAR),
            Soil::Mulch | Soil::Tilled => (d + 0.72, FAR, d),
            Soil::Flags | Soil::Cobbles => (d + 0.78, FAR, FAR),
            Soil::Steps => (d + 1.0, FAR, FAR),
            Soil::Planks => (d + 0.86, FAR, FAR),
        };
        [trod, gravel, mulch, FAR]
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    /// Points and half the width.
    Line(Vec<Vec2>, f32),
    Area(Vec<Vec2>),
}
/// A path, yard or bed. In metres.
#[derive(Clone, Debug, PartialEq)]
pub struct Cover {
    pub soil: Soil,
    pub shape: Shape,
    pub edging: Edging,
    pub planting: Planting,
    /// Its stones stand close, with no soil between them.
    pub fitted: bool,
}
pub(crate) fn to_segment(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    nearest(&[a, b], p).0
}
/// Distance to a line of points, how far along it that is, and its length.
fn nearest(points: &[Vec2], p: Vec2) -> (f32, f32, f32) {
    let (mut near, mut at, mut long) = (f32::MAX, 0., 0.);
    for w in points.windows(2) {
        let length = w[0].distance(w[1]);
        let t = ((p - w[0]).dot(w[1] - w[0]) / (length * length).max(1e-6)).clamp(0., 1.);
        let d = w[0].lerp(w[1], t).distance(p);
        if d < near {
            (near, at) = (d, long + t * length);
        }
        long += length;
    }
    (near, at, long)
}
/// Smooth noise from -1 to 1, about one bump per unit.
pub fn wave(p: Vec2, salt: i32) -> f32 {
    let cell = p.floor();
    let f = p - cell;
    let f = f * f * (3. - 2. * f);
    let (x, z) = (cell.x as i32, cell.y as i32);
    let row = |z: i32| {
        let a = chance(x, z, salt);
        a + (chance(x + 1, z, salt) - a) * f.x
    };
    let (a, b) = (row(z), row(z + 1));
    (a + (b - a) * f.y) * 2. - 1.
}
fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// Something on the ground of the world. Its rim strays and its width comes and goes, for the
/// ground shader, the stones and the plants alike.
#[derive(Clone, Debug)]
pub struct Patch {
    pub soil: Soil,
    pub shape: Shape,
    /// How far the rim strays, in metres.
    pub stray: f32,
    /// Share of the width that comes and goes.
    pub swell: f32,
    /// Ends that lead nowhere. They get narrow and stop.
    pub fades: [bool; 2],
    /// Lies along a wall.
    pub foot: bool,
    pub fitted: bool,
}
impl Patch {
    fn bend(&self, p: Vec2) -> Vec2 {
        let broad = vec2(wave(p * 0.36, 1), wave(p * 0.36, 2));
        let fine = vec2(wave(p * 1.05, 3), wave(p * 1.05, 4));
        (broad + fine * 0.4) * self.stray
    }
    /// Zero at ends that must meet something.
    fn loose(&self, at: f32, long: f32) -> f32 {
        let end = |free: bool, d: f32| if free { 1. } else { smooth(d / 1.6) };
        end(self.fades[0], at) * end(self.fades[1], long - at)
    }
    /// Where a place on the line of the shape ends up.
    pub fn moved(&self, p: Vec2) -> Vec2 {
        let (_, at, long) = nearest(self.shape.points(), p);
        p - self.bend(p) * self.loose(at, long)
    }
    /// Distance to the rim, negative inside.
    pub fn distance(&self, p: Vec2) -> f32 {
        let plain = self.shape.distance(p);
        if plain > 2.5 {
            return plain;
        }
        let Shape::Line(points, half) = &self.shape else {
            return self.shape.distance(p + self.bend(p)) + 0.3 * self.stray * wave(p * 0.8, 5);
        };
        let (_, at, long) = nearest(points, p);
        let (d, at, _) = nearest(points, p + self.bend(p) * self.loose(at, long));
        let mut half = half * (1. + self.swell * wave(p * 0.55, 6));
        for (fades, at) in [(self.fades[0], at), (self.fades[1], long - at)] {
            if fades {
                half *= 0.25 + 0.75 * smooth(at / 1.7);
            }
        }
        d - half
    }
}
impl Shape {
    pub fn points(&self) -> &[Vec2] {
        match self {
            Shape::Line(points, _) | Shape::Area(points) => points,
        }
    }
    /// Distance to the rim, negative inside.
    pub fn distance(&self, p: Vec2) -> f32 {
        match self {
            Shape::Line(points, half) => {
                let to = points.windows(2).map(|w| to_segment(p, w[0], w[1]));
                to.fold(f32::MAX, f32::min) - half
            }
            Shape::Area(points) => {
                let mut near = f32::MAX;
                let mut inside = false;
                for (i, &a) in points.iter().enumerate() {
                    let b = points[(i + 1) % points.len()];
                    near = near.min(to_segment(p, a, b));
                    if (a.y > p.y) != (b.y > p.y) {
                        inside ^= p.x < a.x + (b.x - a.x) * (p.y - a.y) / (b.y - a.y);
                    }
                }
                if inside { -near } else { near }
            }
        }
    }
    pub fn bounds(&self) -> (Vec2, Vec2) {
        let more = if let Shape::Line(_, half) = self {
            *half
        } else {
            0.
        };
        let low = self
            .points()
            .iter()
            .copied()
            .reduce(Vec2::min)
            .unwrap_or_default();
        let high = self
            .points()
            .iter()
            .copied()
            .reduce(Vec2::max)
            .unwrap_or_default();
        (low - more, high + more)
    }
    pub fn placed(&self, to: impl Fn(Vec2) -> Vec2) -> Shape {
        let points = self.points().iter().map(|p| to(*p)).collect();
        match self {
            Shape::Line(_, half) => Shape::Line(points, *half),
            Shape::Area(_) => Shape::Area(points),
        }
    }
}
/// Cuts the corners of a line twice. The ends stay.
fn eased(mut points: Vec<Vec2>) -> Vec<Vec2> {
    for _ in 0..2 {
        if points.len() < 3 {
            break;
        }
        let mut out = vec![points[0]];
        for (i, w) in points.windows(2).enumerate() {
            if i > 0 {
                out.push(w[0].lerp(w[1], 0.25));
            }
            if i + 2 < points.len() {
                out.push(w[0].lerp(w[1], 0.75));
            }
        }
        out.push(points[points.len() - 1]);
        points = out;
    }
    points
}
/// Turns a written place into one or more points in metres.
pub type Places<'a> = &'a dyn Fn(&str) -> Result<Vec<Vec2>, String>;
impl Cover {
    /// `path SOIL WIDTH points`, `yard SOIL [fitted] points` or `bed PLANTS [EDGING] points`.
    pub fn read(word: &str, rest: &[&str], places: Places) -> Option<Result<Self, String>> {
        let points = |from: usize, least: usize| -> Result<Vec<Vec2>, String> {
            let mut out = vec![];
            for t in rest.get(from..).unwrap_or_default() {
                out.extend(places(t)?);
            }
            (out.len() >= least)
                .then_some(out)
                .ok_or(format!("{word} needs {least} points"))
        };
        let get = |i: usize| rest.get(i).copied().ok_or(format!("{word} needs more"));
        let plain = |soil, shape| Cover {
            soil,
            shape,
            edging: Edging::None,
            planting: Planting::None,
            fitted: false,
        };
        Some(match word {
            "path" => (|| {
                let width: f32 = get(1)?.parse().map_err(|_| "a path needs a width")?;
                Ok(plain(
                    Soil::named(get(0)?)?,
                    Shape::Line(eased(points(2, 2)?), width / 2.),
                ))
            })(),
            "yard" => (|| {
                let soil = Soil::named(get(0)?)?;
                if matches!(soil, Soil::Steps | Soil::Planks) {
                    return Err("steps and planks need a path".into());
                }
                let fitted = get(1)? == "fitted";
                let shape = Shape::Area(points(1 + usize::from(fitted), 3)?);
                Ok(Cover {
                    fitted,
                    ..plain(soil, shape)
                })
            })(),
            "bed" => (|| {
                let planting = named(
                    &[
                        ("bare", Planting::None),
                        ("flowers", Planting::Flowers),
                        ("herbs", Planting::Herbs),
                        ("shrubs", Planting::Shrubs),
                        ("greens", Planting::Greens),
                        ("mixed", Planting::Mixed),
                    ],
                    get(0)?,
                )?;
                let kinds = [
                    ("open", Edging::None),
                    ("stones", Edging::Stones),
                    ("logs", Edging::Logs),
                    ("boards", Edging::Boards),
                ];
                let edging = named(&kinds, get(1)?);
                let outline = points(1 + usize::from(edging.is_ok()), 3)?;
                let bends = (0..outline.len()).map(|i| {
                    let p = |k: usize| outline[(i + k) % outline.len()];
                    (p(1) - p(0)).perp_dot(p(2) - p(1))
                });
                if bends.clone().any(|b| b > 1e-3) && bends.clone().any(|b| b < -1e-3) {
                    return Err("a bed bulges outward on all sides".into());
                }
                Ok(Cover {
                    soil: if planting == Planting::Greens {
                        Soil::Tilled
                    } else {
                        Soil::Mulch
                    },
                    shape: Shape::Area(outline),
                    edging: edging.unwrap_or(Edging::Stones),
                    planting,
                    fitted: false,
                })
            })(),
            _ => return None,
        })
    }
}

/// How the ground meets one stretch of wall or floor edge. Lengths in centimetres.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Foot {
    pub soil: Soil,
    pub reach: i32,
    /// Of the earth against the wall.
    pub high: i32,
    pub family: Option<Family>,
}
/// The rule for an outer edge at the ground: what the plan says, or what suits the wall or floor.
pub fn foot(plan: &Plan, ground: &Storey, e: Edge) -> Foot {
    let family = ground.walls.get(&e).map(|w| {
        let lowest = w.foot.map_or(w.material, |f| f.0);
        MATERIALS[usize::from(lowest)].family
    });
    let asked = plan.along.get(&e).copied().or(plan.ground);
    // The floor on either side, where no wall hides its edge.
    let floor = || {
        let cells = [(e.0.0, e.0.1), (e.0.0 - 1, e.0.1), (e.0.0, e.0.1 - 1)];
        let mut all = cells
            .iter()
            .filter_map(|c| ground.rooms.get(c).or(ground.decks.get(c)));
        all.find(|c| is_laid(c.1))
            .map(|c| FLOORS[usize::from(c.1)].0)
    };
    let soil = asked.unwrap_or_else(|| match (family, floor()) {
        (None, Some("flag")) => Soil::Flags,
        (None, Some("cobble")) => Soil::Cobbles,
        _ => Soil::Dirt,
    });
    let reach = match (soil, family) {
        (Soil::Grass | Soil::Water, _) => 26,
        (Soil::Dirt, Some(Family::Hard)) => 34,
        (Soil::Dirt, Some(Family::Framed)) => 48,
        (Soil::Dirt, _) => 60,
        (Soil::Flags | Soil::Cobbles | Soil::Steps, _) => 78,
        _ => 66,
    };
    let high = match (soil, family) {
        (Soil::Gravel | Soil::Flags | Soil::Cobbles, None) => 0,
        (_, None) => 8,
        (Soil::Mulch | Soil::Tilled, _) => 13,
        (Soil::Gravel | Soil::Flags | Soil::Cobbles | Soil::Water, _) => 5,
        (_, Some(Family::Loose)) => 20,
        (_, Some(Family::Hard)) => 13,
        (_, Some(Family::Framed)) => 15,
    };
    Foot {
        soil,
        reach,
        high,
        family,
    }
}
pub fn metres(p: Point) -> Vec2 {
    vec2(p.0 as f32, p.1 as f32) * CELL
}
/// All floors that hide the ground, in rooms and outside.
pub fn floors(ground: &Storey) -> Cells {
    let mut all = ground.decks.clone();
    for (p, c) in &ground.rooms {
        all.entry(*p).and_modify(|a| a.0 |= c.0).or_insert(*c);
    }
    all.retain(|_, c| is_laid(c.1));
    all
}
/// The quarters or whole cells of some floors, as outlines in metres.
pub fn pieces(cells: &Cells) -> Vec<Vec<Vec2>> {
    let mut out = vec![];
    for c in cells.keys() {
        let low = vec2(c.0 as f32, c.1 as f32);
        let corners = rectangle(low, low + 1.);
        let middle = low + 0.5;
        let quarter = |q: usize| [corners[q], corners[(q + 1) % 4], middle];
        let there: Vec<_> = (0..4)
            .map(quarter)
            .filter(|t| covers(cells, t.iter().sum::<Vec2>() / 3.))
            .collect();
        if there.len() == 4 {
            out.push(corners.iter().map(|p| *p * CELL).collect());
        } else {
            out.extend(there.iter().map(|t| t.map(|p| p * CELL).to_vec()));
        }
    }
    out
}
/// Outer edges at the ground with the way out. A wall that stands alone has two.
pub fn rim(ground: &Storey) -> Vec<(Edge, Vec2)> {
    let all = floors(ground);
    let mut out = border(&all);
    for e in ground.walls.keys() {
        let middle = (metres(e.0) + metres(e.1)) / 2. / CELL;
        let n = (metres(e.1) - metres(e.0)).normalize().perp();
        if !covers(&all, middle + n * 0.1) && !covers(&all, middle - n * 0.1) {
            out.extend([(*e, n), (*e, -n)]);
        }
    }
    out
}
/// Openings people walk through: place, way out and half the width.
pub fn doors(ground: &Storey) -> Vec<(Vec2, Vec2, f32)> {
    let mut out = vec![];
    for (&(x, z), hole) in &ground.holes {
        if !hole.is_way() {
            continue;
        }
        let p = vec2(x as f32, z as f32) / 2. * CELL;
        let near = |e: &Edge| to_segment(p, metres(e.0), metres(e.1)) < 0.05;
        if let Some((_, n)) = rim(ground).into_iter().find(|(e, _)| near(e)) {
            out.push((p, n, hole.size().0));
        }
    }
    out
}

/// Texels per metre, and the distance that counts as far away.
pub const FINE: f32 = 6.;
pub const FAR: f32 = 4.;
/// Distances in metres: 0 trodden (0.7 is the rim, as in `wear`), 1 gravel, 2 mulch, 3 buildings.
pub struct Land {
    pub low: Vec2,
    pub size: (usize, usize),
    pub data: Vec<[f32; 4]>,
}
impl Land {
    pub fn new(low: Vec2, high: Vec2) -> Self {
        let n = ((high - low) * FINE).ceil();
        let size = (n.x as usize + 1, n.y as usize + 1);
        Self {
            low,
            size,
            data: vec![[FAR; 4]; size.0 * size.1],
        }
    }
    pub fn span(&self) -> Vec2 {
        vec2(self.size.0 as f32, self.size.1 as f32) / FINE
    }
    /// Nothing looks further than this from a rim.
    const ROOM: f32 = 2.;
    /// `meld` rounds the corners where two rims meet.
    fn stamp(&mut self, (low, high): (Vec2, Vec2), meld: f32, of: impl Fn(Vec2) -> [f32; 4]) {
        let from = ((low - Self::ROOM - self.low) * FINE)
            .floor()
            .max(Vec2::ZERO);
        let to = ((high + Self::ROOM - self.low) * FINE)
            .ceil()
            .max(Vec2::ZERO);
        for z in from.y as usize..(to.y as usize).min(self.size.1) {
            for x in from.x as usize..(to.x as usize).min(self.size.0) {
                let p = self.low + (vec2(x as f32, z as f32) + 0.5) / FINE;
                let new = of(p);
                let old = &mut self.data[z * self.size.0 + x];
                for (o, n) in old.iter_mut().zip(new) {
                    if n < FAR {
                        let h = (meld - (*o - n).abs()).max(0.) / meld.max(1e-3);
                        *o = (o.min(n) - h * h * meld / 4.).max(-1.);
                    }
                }
            }
        }
    }
    pub fn at(&self, p: Vec2) -> [f32; 4] {
        let q = (p - self.low) * FINE - 0.5;
        let (cell, f) = (q.floor(), q - q.floor());
        if q.min_element() < 0.
            || cell.x as usize + 1 >= self.size.0
            || cell.y as usize + 1 >= self.size.1
        {
            return [FAR; 4];
        }
        let i = cell.y as usize * self.size.0 + cell.x as usize;
        let d = &self.data;
        std::array::from_fn(|c| {
            let row = |i: usize| d[i][c] + (d[i + 1][c] - d[i][c]) * f.x;
            let (a, b) = (row(i), row(i + self.size.0));
            a + (b - a) * f.y
        })
    }
    pub fn lay(&mut self, patches: &[Patch]) {
        // Sides of one wall just meet. Everything else grows together.
        for (foot, meld) in [(true, 0.), (false, 0.6)] {
            for patch in patches.iter().filter(|p| p.foot == foot) {
                let (low, high) = patch.shape.bounds();
                let more = patch.stray * 1.4;
                self.stamp((low - more, high + more), meld, |p| {
                    patch.soil.mark(patch.distance(p))
                });
            }
        }
    }
    /// Marks how near a building is, placed by `to`.
    pub fn building(&mut self, plan: &Plan, to: impl Fn(Vec2) -> Vec2) {
        let Some(ground) = plan.storeys.first() else {
            return;
        };
        let mark = |d: f32| [FAR, FAR, FAR, d];
        for (e, _) in rim(ground) {
            let side = Shape::Line(vec![to(metres(e.0)), to(metres(e.1))], 0.22);
            self.stamp(side.bounds(), 0., |p| mark(side.distance(p)));
        }
        for prop in ground
            .props
            .iter()
            .filter(|p| p.lift == 0. && !p.kind.hung())
        {
            let at = to(prop.at * CELL);
            self.stamp((at, at), 0., |p| mark(p.distance(at) - 0.3));
        }
        // Inside, the map goes on below zero.
        for piece in pieces(&floors(ground)) {
            let piece = Shape::Area(piece.into_iter().map(&to).collect());
            self.stamp(piece.bounds(), 0., |p| {
                let d = piece.distance(p);
                mark(if d < 0.1 { d.min(0.) } else { FAR })
            });
        }
    }
}
/// The ground of the village.
pub static LAND: LazyLock<Land> = LazyLock::new(|| {
    let low = TOWN
        .iter()
        .map(|t| t.bounds().0)
        .reduce(Vec2::min)
        .unwrap_or_default();
    let high = TOWN
        .iter()
        .map(|t| t.bounds().1)
        .reduce(Vec2::max)
        .unwrap_or_default();
    // A larger village must sample the old roads on the same grid: trees grow by the rim.
    let origin = vec2(-164.13971, -114.65877);
    let aligned = origin + ((low - FAR - origin) * FINE).floor() / FINE;
    let mut land = Land::new(aligned, high + FAR);
    for place in TOWN.iter() {
        land.building(&place.site.plan, |p| place.site.to_world(p));
        land.lay(&place.patches);
    }
    land
});
