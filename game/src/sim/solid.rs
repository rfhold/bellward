//! What is solid in the world, and what feet stand on: walls, furniture, cliffs, rails, floors,
//! stairs and bridges. All of it follows from the plans of the buildings and from `TERRAIN`.
//!
//! Everything is a convex column with a lower and an upper height. A column stops a body when it
//! reaches higher than a step and starts lower than the head. Its top is something to stand on.
use super::{Actor, DT, land::depth_at, teleport};
use crate::{
    build::{
        CELL, COURSE, Place, Recipe, STOREY, TOWN, land::Patch, material::FLOORS, props::Kind, roof,
    },
    terrain::{Deck, Landmark, Site, Span, TERRAIN, cave, within},
};
use glam::{Vec2, Vec3Swizzles, vec2};
use std::{collections::HashMap, sync::LazyLock};

/// The highest step that a walker takes without a stair, in metres.
pub const STEP: f32 = 0.45;
/// The same for someone in the water, who can pull up on a dock.
const CLIMB: f32 = 0.62;
/// Half the width of a body between walls. Between two bodies it is a little more.
pub(crate) const GIRTH: f32 = 0.3;
const TALL: f32 = 1.7;
/// Things further apart than this in height do not reach each other.
const APART: f32 = 1.5;
/// How high above the feet spells and weapons look for walls. Rails and tables are lower.
pub(super) const AIM: f32 = 1.2;
/// Someone who gets on a stair from the side has a foot on a lower tread already.
pub(crate) const SIDEWAYS: f32 = 0.225;
/// Height of the walking surface of flags and cobbles.
const PAVED: f32 = 0.05;
/// Metres a second that feet follow a slope or a step, and how fast a fall gets faster.
const FOLLOW: f32 = 7.5;
const GRAVITY: f32 = 18.;
/// Cells of the index, and how far around itself each thing is listed.
const GRID: f32 = 2.;
const MARGIN: f32 = 0.75;
/// How far outside the bounds there still are things.
const ROOM: f32 = 6.;

/// Can things at these two heights reach each other?
pub(crate) fn level(a: f32, b: f32) -> bool {
    (a - b).abs() < APART
}

/// Height over the ground, for a hill lifts whoever stands on it. Below the ground there are none.
pub(crate) fn above(solid: Option<&Solid>, p: Vec2, lift: f32) -> f32 {
    if solid.is_none() {
        return lift;
    }
    TERRAIN.over(p, lift)
}
/// Can things at these two places reach each other, as far as height goes? On a slope the ground
/// between them rises too.
pub(crate) fn even(solid: Option<&Solid>, a: Vec2, high_a: f32, b: Vec2, high_b: f32) -> bool {
    level(above(solid, a, high_a), above(solid, b, high_b))
}
/// Does a hill rise between the two, over the straight line from chest to chest?
fn crest(a: Vec2, high_a: f32, b: Vec2, high_b: f32) -> bool {
    if high_a.min(high_b) < -0.2 || TERRAIN.hills.is_empty() && TERRAIN.pit.is_none() {
        return false;
    }
    let n = a.distance(b).ceil();
    (1..n as i32).any(|i| {
        let t = i as f32 / n;
        TERRAIN.hill(a.lerp(b, t)) > high_a + (high_b - high_a) * t + AIM
    })
}

/// Can something at one place act on something at another: near in height, with no wall between?
pub(crate) fn reaches(solid: Option<&Solid>, a: Vec2, high_a: f32, b: Vec2, high_b: f32) -> bool {
    even(solid, a, high_a, b, high_b)
        && solid.is_none_or(|s| s.clear(a, b, high_a.max(high_b)) && !crest(a, high_a, b, high_b))
}

#[derive(Clone, Debug)]
pub(crate) struct Column {
    /// Corners in order, each with the way out of the side that follows it. One corner is a disc.
    sides: Vec<(Vec2, Vec2)>,
    round: f32,
    from: Vec2,
    to: Vec2,
    pub low: f32,
    pub high: f32,
    /// Spells pass: floors, stairs, rails and bridges.
    pub open: bool,
    /// How much lower it counts as an obstacle than it is: treads, which one takes one by one.
    ease: f32,
    /// How much higher it counts for spells and weapons than it is: low stones that stop them.
    cover: f32,
}
impl Column {
    fn new(points: &[Vec2], (low, high): (f32, f32), open: bool) -> Option<Self> {
        let area: f32 = (0..points.len())
            .map(|i| points[i].perp_dot(points[(i + 1) % points.len()]))
            .sum();
        if area.abs() < 1e-4 {
            return None;
        }
        let mut points = points.to_vec();
        if area < 0. {
            points.reverse();
        }
        let n = points.len();
        let sides: Vec<_> = (0..n)
            .filter(|&i| points[i].distance(points[(i + 1) % n]) > 1e-4)
            .map(|i| {
                let out = -(points[(i + 1) % n] - points[i]).perp();
                (points[i], out.normalize())
            })
            .collect();
        Some(Self {
            from: points.iter().copied().reduce(Vec2::min)?,
            to: points.iter().copied().reduce(Vec2::max)?,
            sides,
            round: 0.,
            low,
            high,
            open,
            ease: 0.,
            cover: 0.,
        })
    }
    fn disc(at: Vec2, round: f32, (low, high): (f32, f32)) -> Self {
        Self {
            sides: vec![(at, Vec2::X)],
            round,
            from: at - round,
            to: at + round,
            low,
            high,
            open: false,
            ease: 0.,
            cover: 0.,
        }
    }
    /// Does it stop something between these heights?
    fn stops(&self, (feet, head): (f32, f32), open: bool) -> bool {
        self.high - self.ease > feet && self.low < head && (open || !self.open)
    }
    /// Distance to the outline, less than zero inside, and the shortest way out.
    fn gap(&self, p: Vec2) -> (f32, Vec2) {
        if let [(at, _)] = self.sides[..] {
            let d = p - at;
            return (d.length() - self.round, d.normalize_or(Vec2::X));
        }
        let mut best = (f32::MIN, Vec2::X);
        for &(a, out) in &self.sides {
            let d = (p - a).dot(out);
            if d > best.0 {
                best = (d, out);
            }
        }
        if best.0 <= 0. {
            return best;
        }
        let mut near = (f32::MAX, best.1);
        for (i, &(a, _)) in self.sides.iter().enumerate() {
            let along = self.sides[(i + 1) % self.sides.len()].0 - a;
            let t = ((p - a).dot(along) / along.length_squared()).clamp(0., 1.);
            let d = p - a - along * t;
            if d.length_squared() < near.0 {
                near = (d.length_squared(), d);
            }
        }
        (near.0.sqrt(), near.1.normalize_or(best.1))
    }
    fn holds(&self, p: Vec2) -> bool {
        self.near(p, 0.) && self.gap(p).0 <= 0.
    }
    fn near(&self, p: Vec2, by: f32) -> bool {
        (p + by).cmpge(self.from).all() && (p - by).cmple(self.to).all()
    }
    /// Where a line enters, with the way out there. At 0 when it starts inside.
    fn crossed(&self, from: Vec2, dir: Vec2, len: f32) -> Option<(f32, Vec2)> {
        if let [(at, _)] = self.sides[..] {
            let to = at - from;
            let mid = to.dot(dir);
            let half = self.round * self.round - (to - dir * mid).length_squared();
            if half <= 0. || mid + half.sqrt() < 0. || mid - half.sqrt() > len {
                return None;
            }
            let t = (mid - half.sqrt()).max(0.);
            return Some((t, (from + dir * t - at).normalize_or(-dir)));
        }
        let (mut enter, mut leave, mut normal) = (0., len, -dir);
        for &(a, out) in &self.sides {
            let (gap, pace) = ((from - a).dot(out), dir.dot(out));
            if pace.abs() < 1e-6 {
                if gap > 0. {
                    return None;
                }
            } else if pace < 0. {
                let t = -gap / pace;
                if t > enter {
                    (enter, normal) = (t, out);
                }
            } else {
                leave = f32::min(leave, -gap / pace);
            }
            if enter > leave {
                return None;
            }
        }
        Some((enter, normal))
    }
}

/// A slope: a flight of stairs, or a bridge, whose height follows its arch.
#[derive(Clone, Copy, Debug)]
struct Slope {
    at: Vec2,
    way: Vec2,
    length: f32,
    half: f32,
    base: f32,
    deck: Option<Deck>,
}
impl Slope {
    fn rise(&self, along: f32) -> f32 {
        match self.deck {
            Some(deck) => deck.rise(along),
            // Half a tread ahead, so that feet meet the edges of the steps.
            None => self.base + (along * STOREY / (2. * CELL) + 0.15).min(STOREY),
        }
    }
    fn height(&self, p: Vec2) -> Option<f32> {
        let at = p - self.at;
        let (along, side) = (at.dot(self.way), self.way.perp_dot(at));
        ((0. ..=self.length).contains(&along) && side.abs() <= self.half).then(|| self.rise(along))
    }
}

/// A door, a gate, the foot or the head of a stair, or the end of a bridge.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Opening {
    pub at: Vec2,
    /// The way through.
    pub way: Vec2,
    pub half: f32,
    pub low: f32,
    /// A door or a gate. Only the tests ask.
    #[cfg(test)]
    pub door: bool,
}

#[derive(Default)]
struct Cell {
    under: bool,
    passage: bool,
    columns: Vec<u32>,
    slopes: Vec<u32>,
    openings: Vec<u32>,
    paving: Vec<u32>,
}

pub struct Solid {
    pub(crate) columns: Vec<Column>,
    slopes: Vec<Slope>,
    pub(crate) openings: Vec<Opening>,
    paving: Vec<&'static Patch>,
    cells: Vec<Cell>,
    size: (usize, usize),
    pub low: Vec2,
    pub high: Vec2,
}
impl std::fmt::Debug for Solid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Solid({} columns)", self.columns.len())
    }
}

/// All that is solid in the world.
pub static WORLD: LazyLock<Solid> = LazyLock::new(|| {
    let mut s = Solid::empty(TERRAIN.low, TERRAIN.high);
    let mut props = HashMap::new();
    for place in TOWN.iter() {
        s.building(place, &mut props);
    }
    s.terrain();
    s.caves();
    s.circles();
    s.index();
    s
});

/// Solid blocks of a prop: outline, bottom and top.
type Blocks = Vec<(Vec<Vec2>, f32, f32)>;

/// The outline round some points.
fn hull(mut points: Vec<Vec2>) -> Vec<Vec2> {
    points.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    points.dedup_by(|a, b| a.distance(*b) < 1e-3);
    if points.len() < 3 {
        return points;
    }
    let mut out: Vec<Vec2> = vec![];
    for turn in 0..2 {
        let first = out.len();
        for &p in &points {
            while out.len() >= first + 2 {
                let (a, b) = (out[out.len() - 2], out[out.len() - 1]);
                if (b - a).perp_dot(p - b) > 1e-6 {
                    break;
                }
                out.pop();
            }
            out.push(p);
        }
        out.pop();
        if turn == 0 {
            points.reverse();
        }
    }
    out
}
/// What of a prop stops a body. Every closed piece of its mesh counts; pieces that stand over each
/// other make one block.
fn blocks(kind: Kind) -> Blocks {
    if kind.hung() || matches!(kind, Kind::Rug(_) | Kind::Candle | Kind::Plant(_)) {
        return vec![];
    }
    let mesh = Recipe::Prop(kind).mesh();
    if let Kind::Craft(craft) = kind {
        let Some((middle, half)) = craft.solid() else {
            return vec![];
        };
        let high = mesh.corners.iter().map(|c| c.position[1]);
        let high = high.fold(STEP + 0.2, f32::max);
        let box_ = rectangle(middle - half, middle + half).to_vec();
        return vec![(box_, 0., high)];
    }
    let mut ids: HashMap<[i32; 3], usize> = HashMap::new();
    let mut of: Vec<usize> = vec![];
    let mut points: Vec<glam::Vec3> = vec![];
    for c in &mesh.corners {
        let next = ids.len();
        let id = *ids
            .entry(c.position.map(|v| (v * 500.).round() as i32))
            .or_insert(next);
        if id == points.len() {
            points.push(c.position.into());
        }
        of.push(id);
    }
    let mut parent: Vec<usize> = (0..points.len()).collect();
    fn root(parent: &mut [usize], mut i: usize) -> usize {
        while parent[i] != i {
            parent[i] = parent[parent[i]];
            i = parent[i];
        }
        i
    }
    for t in mesh.indices.chunks(3) {
        let [a, b, c] = [t[0], t[1], t[2]].map(|i| root(&mut parent, of[i as usize]));
        parent[b] = a;
        let c = root(&mut parent, c);
        parent[c] = a;
    }
    let mut pieces: HashMap<usize, Vec<glam::Vec3>> = HashMap::new();
    for (i, p) in points.iter().enumerate() {
        pieces.entry(root(&mut parent, i)).or_default().push(*p);
    }
    let mut out: Vec<(Vec<Vec2>, f32, f32)> = pieces
        .into_values()
        .map(|p| {
            let low = p.iter().map(|p| p.y).fold(f32::MAX, f32::min);
            let high = p.iter().map(|p| p.y).fold(f32::MIN, f32::max);
            (p.iter().map(|p| p.xz()).collect(), low, high)
        })
        .filter(|(_, low, high): &(Vec<Vec2>, f32, f32)| *low < TALL - 0.1 && *high > 0.03)
        .collect();
    let bounds = |p: &[Vec2]| {
        (
            p.iter().copied().reduce(Vec2::min).unwrap(),
            p.iter().copied().reduce(Vec2::max).unwrap(),
        )
    };
    let mut i = 0;
    while i < out.len() {
        let (a, b) = bounds(&out[i].0);
        let other = (i + 1..out.len()).find(|&j| {
            let (c, d) = bounds(&out[j].0);
            (a - 0.01).cmple(d).all() && (c - 0.01).cmple(b).all()
        });
        let Some(j) = other else {
            i += 1;
            continue;
        };
        let (points, low, high) = out.swap_remove(j);
        let into = &mut out[i];
        into.0.extend(points);
        (into.1, into.2) = (into.1.min(low), into.2.max(high));
        i = 0;
    }
    out.sort_by(|a, b| {
        a.0[0]
            .x
            .total_cmp(&b.0[0].x)
            .then(a.0[0].y.total_cmp(&b.0[0].y))
    });
    let out = out.into_iter().filter_map(|(points, low, high)| {
        let (a, b) = bounds(&points);
        if (b - a).max_element() < 0.12 {
            return None;
        }
        // Nobody walks over a bench or through a fire. A doorstep is there to be stepped on.
        let least = match kind {
            Kind::Step => 0.,
            Kind::Campfire => 1.,
            _ => STEP + 0.2,
        };
        Some((hull(points), low, high.max(least)))
    });
    out.collect()
}

fn rectangle(a: Vec2, b: Vec2) -> [Vec2; 4] {
    [a, vec2(b.x, a.y), b, vec2(a.x, b.y)]
}

impl Solid {
    fn empty(low: Vec2, high: Vec2) -> Self {
        Self {
            columns: vec![],
            slopes: vec![],
            openings: vec![],
            paving: vec![],
            cells: vec![],
            size: (0, 0),
            low,
            high,
        }
    }
    fn building(&mut self, place: &'static Place, props: &mut HashMap<Kind, Blocks>) {
        self.paving
            .extend(place.patches.iter().filter(|p| p.soil.paved()));
        for part in &place.house.parts {
            let spin = Vec2::from_angle(-part.turn);
            let to = |p: Vec2| place.site.to_world(part.at.xz() + spin.rotate(p));
            let way = |p: Vec2| (to(p) - to(Vec2::ZERO)).normalize();
            let y = part.at.y;
            let mut add = |points: &[Vec2], low: f32, high: f32, open: bool| {
                let points: Vec<Vec2> = points.iter().map(|p| to(*p)).collect();
                self.columns
                    .extend(Column::new(&points, (y + low, y + high), open));
            };
            match &part.recipe {
                Recipe::Run(run) => {
                    let half = run.bands.iter().map(|b| b.of().thick).fold(0., f32::max) / 2.;
                    // One can shoot over the low teeth of a battlement.
                    let top = run.height() - if run.crenels { COURSE } else { 0. };
                    let length = run.length as f32 / 100.;
                    let ruin = run.left(length);
                    let mut add = |[a, b]: [f32; 2], low: f32, high: f32| {
                        let mut piece = |a: f32, b: f32, high: f32| {
                            if b - a > 0.01 && high > low + 0.05 {
                                let box_ = rectangle(vec2(a, -half), vec2(b, half));
                                add(&box_, low, high, false);
                            }
                        };
                        if ruin.is_empty() {
                            piece(a, b, high);
                        }
                        for &(from, to, left) in &ruin {
                            // Whole courses stand or fall.
                            let left = (left / COURSE).floor() * COURSE + COURSE;
                            piece(a.max(from), b.min(to), high.min(left));
                        }
                    };
                    let mut from = 0.;
                    for &(x, hole) in &run.holes {
                        let (wide, low, high) = hole.size();
                        let x = x as f32 / 100.;
                        if low > 0. {
                            continue;
                        }
                        add([from, x - wide], 0., top);
                        from = x + wide;
                        add([x - wide, x + wide], high, top);
                        self.openings.push(Opening {
                            at: to(vec2(x, 0.)),
                            way: way(Vec2::Y),
                            half: wide,
                            low: y,
                            #[cfg(test)]
                            door: matches!(
                                hole,
                                crate::build::plan::Hole::Door
                                    | crate::build::plan::Hole::Open
                                    | crate::build::plan::Hole::Gate
                            ),
                        });
                    }
                    add([from, length], 0., top);
                }
                Recipe::Corner(corner) => {
                    let high = corner.bands.last().map_or(0, |b| b.high);
                    let top = f32::from(high) * COURSE - if corner.crenels { COURSE } else { 0. };
                    let round = corner.thick as f32 / 200.;
                    self.columns
                        .push(Column::disc(to(Vec2::ZERO), round, (y, y + top)));
                }
                Recipe::Floor(floor) => {
                    let under = if floor.raised { -0.12 } else { -0.05 };
                    for piece in &floor.pieces {
                        add(&roof::convex(piece), under, 0.1, true);
                    }
                }
                Recipe::Rail(length) | Recipe::Rope(length) => {
                    let length = *length as f32 / 100.;
                    let box_ = rectangle(vec2(0., -0.065), vec2(length, 0.065));
                    add(&box_, 0., 1.02, true);
                }
                Recipe::Post(height) => {
                    let box_ = rectangle(Vec2::splat(-0.14), Vec2::splat(0.14));
                    add(&box_, 0., *height as f32 / 100., false);
                }
                Recipe::Chimney(courses, _) => {
                    let box_ = rectangle(Vec2::splat(-0.45), Vec2::splat(0.45));
                    add(&box_, 0., f32::from(*courses) * COURSE, false);
                }
                Recipe::Stairs(kind) => {
                    // Wooden flights are open below, so that they can stand over each other.
                    let name = FLOORS[usize::from(*kind)].0;
                    let hollow = matches!(name, "plank" | "slats" | "oak");
                    let slope = Slope {
                        at: to(Vec2::ZERO),
                        way: way(Vec2::X),
                        length: 2. * CELL,
                        // Broad flights join side by side.
                        half: if name == "slab" { 1. } else { 0.8 },
                        base: y,
                        deck: None,
                    };
                    let slices = 20;
                    for i in 0..slices {
                        let a = i as f32 * slope.length / slices as f32;
                        let b = a + slope.length / slices as f32;
                        let box_ = rectangle(vec2(a, -slope.half), vec2(b, slope.half));
                        let top = slope.rise(a);
                        let low = if hollow { (top - 0.3).max(y) } else { y };
                        let tread = Column::new(&box_.map(to), (low, top), true);
                        self.columns.extend(tread.map(|c| Column {
                            ease: SIDEWAYS + 0.075,
                            ..c
                        }));
                    }
                    for (x, up) in [(0., 0.), (slope.length, STOREY)] {
                        self.openings.push(Opening {
                            at: to(vec2(x, 0.)),
                            way: slope.way,
                            half: slope.half,
                            low: y + up,
                            #[cfg(test)]
                            door: false,
                        });
                    }
                    self.slopes.push(slope);
                }
                Recipe::Prop(kind) => {
                    let floor = f32::from(part.level) * STOREY;
                    // What lies on a table is no obstacle of its own.
                    if y - floor > 0.4 {
                        continue;
                    }
                    for (points, low, high) in props.entry(*kind).or_insert_with(|| blocks(*kind)) {
                        add(
                            points,
                            *low,
                            *high,
                            *kind == Kind::Step || *kind == Kind::Fence,
                        );
                    }
                }
                Recipe::Gable(_)
                | Recipe::Roof(_)
                | Recipe::Beam(_)
                | Recipe::Bank(_)
                | Recipe::Paving(_)
                | Recipe::Treads(_)
                | Recipe::Rim(_)
                | Recipe::Mound(_)
                | Recipe::Plant(..) => {}
            }
        }
    }
    /// The stones of the teleport circles stop everything, as boulders do. One walks over the floor.
    fn circles(&mut self) {
        for circle in teleport::rings() {
            for foot in circle.stones() {
                let stone = Column::new(&foot, (0., teleport::STONE), false);
                self.columns
                    .extend(stone.map(|s| Column { cover: 0.5, ..s }));
            }
            self.columns.push(Column {
                open: true,
                ..Column::disc(circle.at, teleport::FLOOR, (0., PAVED))
            });
        }
    }
    fn landmark(&mut self, m: Landmark) {
        let mut block = |x: [f32; 2], z: [f32; 2], low: f32, high: f32| {
            let points = rectangle(vec2(x[0], z[0]), vec2(x[1], z[1])).map(|v| m.place(v));
            self.columns
                .extend(Column::new(&points, (low * m.size, high * m.size), false));
        };
        match m.site {
            Site::Local(id, _) => {
                use crate::terrain::Footprint;
                for &foot in &TERRAIN.models[id].feet {
                    let column = match foot {
                        Footprint::Box(a, b, low, high) => {
                            let vertices = rectangle(a, b).map(|p| m.place(p));
                            Column::new(&vertices, (low * m.size, high * m.size), false)
                        }
                        Footprint::Post(at, r, low, high) => Some(Column::disc(
                            m.place(at),
                            r * m.size,
                            (low * m.size, high * m.size),
                        )),
                    };
                    // The low flags across an entrance give way to the stair.
                    self.columns.extend(
                        column.filter(|c| c.high > 0.1 || !cave::mouths().any(|p| p == m.at)),
                    );
                }
            }
            Site::Tomb => {
                for side in [-1., 1.] {
                    let span = |a: f32, b: f32| if side < 0. { [-b, -a] } else { [a, b] };
                    block(span(1.79, 3.46), [-2.96, 0.84], 0., 5.1);
                    block(span(3.44, 6.15), [-2.86, 0.36], 0., 4.);
                }
                block([-3.48, 3.48], [-2.96, 0.84], 4.07, 5.99);
                block([-1.8, 1.8], [-2.96, -2.52], 0.5, 4.08);
                for i in 0..4 {
                    let top = 2.8 - i as f32 * 0.64;
                    block([-1.79, 1.79], [top - 0.64, top], 0., 0.1 * (i + 1) as f32);
                }
            }
            Site::Caravan => {
                block([-2.08, 2.08], [-1.52, 1.52], 0., 2.69);
                for x in [-2.5, 2.5] {
                    for z in [-1.52, 2.05] {
                        self.columns.push(Column::disc(
                            m.place(vec2(x, z)),
                            0.1 * m.size,
                            (0., 1.3 * m.size),
                        ));
                    }
                }
            }
            Site::Urn => self
                .columns
                .push(Column::disc(m.at, 0.46 * m.size, (0., 0.97 * m.size))),
            Site::SunRock => {
                let ring = std::array::from_fn::<_, 10, _>(|i| {
                    let unit = Vec2::from_angle(i as f32 * std::f32::consts::TAU / 10.);
                    m.place(unit * vec2(2.4, 1.62))
                });
                self.columns
                    .extend(Column::new(&ring, (0., 2.61 * m.size), false));
            }
        }
    }
    fn terrain(&mut self) {
        let buried = TERRAIN
            .buried
            .iter()
            .map(|m| (*m, cave::ground(m.at, cave::FLOOR)));
        let landmarks = TERRAIN.landmarks.iter().map(|m| (*m, m.foot()));
        for (site, foot) in landmarks.chain(buried) {
            let first = self.columns.len();
            self.landmark(site);
            for c in &mut self.columns[first..] {
                (c.low, c.high) = (c.low + foot, c.high + foot);
            }
        }
        for cliff in &TERRAIN.cliffs {
            for (i, &a) in cliff.rim.iter().enumerate() {
                let b = cliff.rim[(i + 1) % cliff.rim.len()];
                let side = (b - a).perp().normalize_or_zero();
                let middle = a.lerp(b, 0.5);
                let side = if within(&cliff.rim, middle + side * 0.05) {
                    side
                } else {
                    -side
                };
                let points = [a, b, b + side * 0.6, a + side * 0.6];
                self.columns
                    .extend(Column::new(&points, (-1., cliff.height), false));
            }
        }
        // One can jump into the pit but not climb its walls.
        for (corners, low, high) in TERRAIN.pit.iter().flat_map(|b| b.blocks()) {
            self.columns
                .extend(Column::new(&corners, (low - 0.6, high), false));
        }
        // Lamp posts, benches and the like. Spells pass over them.
        for (at, round) in TERRAIN.posts() {
            let foot = (TERRAIN.deck(at)).map_or_else(|| TERRAIN.rest(at, round), |d| d.1);
            self.columns.push(Column {
                open: true,
                ..Column::disc(at, round, (foot, foot + 1.))
            });
        }
        for b in &TERRAIN.boats {
            let (long, wide) = if b.sail { (5.2, 0.92) } else { (3.6, 0.66) };
            let way = Vec2::from_angle(b.turn.to_radians());
            // Stern, the broad middle, and the bow.
            let rim = [(-0.5, 0.74), (0.1, 1.), (0.35, 0.7), (0.52, 0.1)];
            let side = |k: f32| rim.map(|(x, z)| b.at + way * x * long + way.perp() * z * k * wide);
            let mut points = side(1.).to_vec();
            points.extend(side(-1.).into_iter().rev());
            self.columns.extend(Column::new(&points, (-1., 0.75), true));
        }
        for w in TERRAIN.fences.iter().flat_map(|f| f.windows(2)) {
            let side = (w[1] - w[0]).perp().normalize_or_zero() * 0.07;
            let (middle, long) = (w[0].midpoint(w[1]), w[0].distance(w[1]));
            // On a hill a fence goes up in short steps.
            let hill = TERRAIN.hills.iter();
            let n = if hill
                .map(|h| h.at.distance(middle) - h.foot)
                .any(|d| d < long / 2. + 3.)
            {
                long.ceil().max(1.)
            } else {
                1.
            };
            for i in 0..n as usize {
                let (a, b) = (i as f32 / n, (i + 1) as f32 / n);
                let (a, b) = (w[0].lerp(w[1], a), w[0].lerp(w[1], b));
                let (low, high) = (TERRAIN.hill(a), TERRAIN.hill(b));
                let points = [a - side, b - side, b + side, a + side];
                let span = (low.min(high), low.max(high) + 1.);
                self.columns.extend(Column::new(&points, span, true));
            }
        }
        for deck in &TERRAIN.decks {
            let length = deck.length();
            let way = (deck.b - deck.a).normalize_or(Vec2::X);
            let half = deck.width / 2.;
            let n = (length / 0.4).ceil();
            for i in 0..n as usize {
                let (a, b) = (i as f32 * length / n, (i + 1) as f32 * length / n);
                let (low, high) = (deck.rise(a), deck.rise(b));
                let (low, high) = (low.min(high), low.max(high));
                let mut add = |from: f32, to: f32, top: f32| {
                    let points = rectangle(vec2(a, from), vec2(b, to))
                        .map(|p| deck.a + way * p.x + way.perp() * p.y);
                    self.columns
                        .extend(Column::new(&points, (low - 0.25, top), true));
                };
                add(-half, half, low);
                if deck.span != Span::Dock {
                    add(-half, 0.12 - half, high + 1.);
                    add(half - 0.12, half, high + 1.);
                }
            }
            for (at, low) in [(deck.a, deck.rise(0.)), (deck.b, deck.rise(length))] {
                self.openings.push(Opening {
                    at,
                    way,
                    half,
                    low,
                    #[cfg(test)]
                    door: false,
                });
            }
            self.slopes.push(Slope {
                at: deck.a,
                way,
                length,
                half,
                base: 0.,
                deck: Some(*deck),
            });
        }
    }
    fn caves(&mut self) {
        let mut block = |a, b, low, high, open| {
            self.columns
                .extend(Column::new(&rectangle(a, b), (low, high), open));
        };
        for &(a, b) in &cave::PLAN.walls {
            block(a, b, cave::FLOOR - 0.5, 0., false);
        }
        for &(at, floor) in &cave::PLAN.rims {
            let (a, b) = (at - cave::PITCH / 2., at + cave::PITCH / 2.);
            block(a, b, cave::FLOOR - cave::DROP - 0.5, floor, false);
            // Nobody falls over the edge.
            if !cave::on_bridge(at) {
                block(a, b, floor, floor + 0.6, true);
            }
        }
        let half = cave::HALF;
        for door in cave::mouths() {
            let top = cave::top(door);
            let foot = cave::foot(door);
            for side in [-1., 1.] {
                let edge = side * half;
                block(
                    foot + vec2(edge, 0.),
                    top + vec2(edge + side * 0.3, 0.),
                    cave::FLOOR,
                    0.8,
                    false,
                );
            }
            block(
                top + vec2(-half, 0.),
                top + vec2(half, 0.5),
                cave::FLOOR,
                0.,
                true,
            );
            // There is room beneath the hill, but not under the steps.
            for i in 0..16 {
                let z = i as f32 * 0.25;
                let height = cave::tread(door, cave::LENGTH - z - 0.125);
                block(
                    foot + vec2(-half, z),
                    foot + vec2(half, z + 0.25),
                    cave::FLOOR - 0.3,
                    height,
                    true,
                );
            }
            if door == cave::MINE {
                block(door + vec2(-2., -3.), door + vec2(2., -2.5), 0., 3.2, false);
                block(
                    door + vec2(-2., -2.5),
                    door + vec2(2., 1.5),
                    2.6,
                    3.2,
                    false,
                );
                for x in [-2., 1.5] {
                    block(
                        door + vec2(x, -2.5),
                        door + vec2(x + 0.5, 1.5),
                        0.,
                        2.6,
                        false,
                    );
                }
            }
            for (at, low) in [(foot, cave::FLOOR), (top, 0.)] {
                self.openings.push(Opening {
                    at,
                    way: Vec2::Y,
                    half,
                    low,
                    #[cfg(test)]
                    door: false,
                });
            }
        }
    }
    fn index(&mut self) {
        let size = ((self.high - self.low + 2. * ROOM) / GRID).ceil();
        self.size = (size.x as usize, size.y as usize);
        let mut cells: Vec<Cell> = vec![];
        cells.resize_with(self.size.0 * self.size.1, Cell::default);
        let (origin, (wide, deep)) = (self.low - ROOM, self.size);
        let mut list = |low: Vec2, high: Vec2, put: &dyn Fn(&mut Cell)| {
            let a = ((low - MARGIN - origin) / GRID).floor().max(Vec2::ZERO);
            let b = ((high + MARGIN - origin) / GRID).floor();
            if b.min_element() < 0. {
                return;
            }
            for z in a.y as usize..=(b.y as usize).min(deep - 1) {
                for x in a.x as usize..=(b.x as usize).min(wide - 1) {
                    put(&mut cells[z * wide + x]);
                }
            }
        };
        for &(a, b) in &cave::PLAN.ground {
            list(a, b, &|c| c.under = true);
        }
        for door in cave::mouths() {
            let by = Vec2::X * cave::HALF;
            list(cave::foot(door) - by, cave::top(door) + by, &|c| {
                c.passage = true
            });
        }
        for (i, c) in self.columns.iter().enumerate() {
            list(c.from, c.to, &|cell| cell.columns.push(i as u32));
        }
        for (i, s) in self.slopes.iter().enumerate() {
            let side = s.way.perp() * s.half;
            let ends = [s.at + side, s.at - side].map(|p| [p, p + s.way * s.length]);
            let low = ends.iter().flatten().copied().reduce(Vec2::min).unwrap();
            let high = ends.iter().flatten().copied().reduce(Vec2::max).unwrap();
            list(low, high, &|cell| cell.slopes.push(i as u32));
        }
        for (i, o) in self.openings.iter().enumerate() {
            let reach = Vec2::splat(AHEAD + o.half);
            list(o.at - reach, o.at + reach, &|cell| {
                cell.openings.push(i as u32)
            });
        }
        for (i, p) in self.paving.iter().enumerate() {
            let (low, high) = p.shape.bounds();
            list(low, high, &|cell| cell.paving.push(i as u32));
        }
        self.cells = cells;
    }
    fn cell(&self, p: Vec2) -> Option<&Cell> {
        let at = (p - self.low + ROOM) / GRID;
        if at.min_element() < 0. {
            return None;
        }
        let (x, z) = (at.x as usize, at.y as usize);
        (x < self.size.0 && z < self.size.1).then(|| &self.cells[z * self.size.0 + x])
    }
    fn columns(&self, p: Vec2) -> impl Iterator<Item = &Column> {
        let ids = self.cell(p).map_or(&[][..], |c| &c.columns);
        ids.iter().map(|i| &self.columns[*i as usize])
    }

    /// The highest surface at this place that is not above `y`. In water it is the water.
    pub fn floor(&self, p: Vec2, y: f32) -> f32 {
        self.surface(p, y, 0.)
    }
    /// A throw can lift the hips through the height of the ceiling. Only a stair
    /// connects the two floors, even where the surface is under water.
    pub(super) fn fallen(&self, p: Vec2, lift: f32, hips: f32) -> f32 {
        let y = if lift < -0.2 {
            hips.min(-0.21)
        } else {
            hips.max(0.)
        };
        self.floor(p, y)
    }
    fn surface(&self, p: Vec2, y: f32, sideways: f32) -> f32 {
        let Some(cell) = self.cell(p) else { return 0. };
        if cell.passage
            && y < 2.
            && let Some(y) = cave::ramp(p)
        {
            return y;
        }
        if y < -0.2 && cell.under && cave::PLAN.under(p) {
            return cave::ground(p, y);
        }
        let mut best = TERRAIN.soil(p).height;
        for s in cell.slopes.iter().map(|i| &self.slopes[*i as usize]) {
            let more = if s.deck.is_none() { sideways } else { 0. };
            best = best.max(s.height(p).filter(|h| *h <= y + more).unwrap_or(0.));
        }
        for c in cell.columns.iter().map(|i| &self.columns[*i as usize]) {
            if c.high > best && c.high <= y && c.holds(p) {
                best = c.high;
            }
        }
        if best < PAVED {
            let mut paving = cell.paving.iter().map(|i| self.paving[*i as usize]);
            if paving.any(|patch| patch.distance(p) < 0.) {
                best = PAVED;
            }
        }
        best
    }
    /// What a body stands on here, when its feet are at `lift` now.
    pub fn stand(&self, p: Vec2, lift: f32) -> f32 {
        // On a hill the ground itself has lifted the feet before they take a step.
        let feet = if lift > -0.2 {
            lift.max(TERRAIN.hill(p))
        } else {
            lift
        };
        self.surface(p, feet + step(p, lift) + 0.001, SIDEWAYS)
    }

    /// Every height at which something carries feet here, the ground first.
    pub(crate) fn surfaces(&self, p: Vec2) -> Vec<f32> {
        let mut all = vec![self.floor(p, PAVED)];
        if let Some(cell) = self.cell(p) {
            if cell.under && cave::PLAN.under(p) && !(cell.passage && cave::ramp(p).is_some()) {
                all.push(cave::ground(p, cave::FLOOR));
                if cave::on_bridge(p) && cave::drop(p) > 0. {
                    all.push(cave::FLOOR - cave::drop(p));
                }
            }
            let slopes = cell.slopes.iter().map(|i| &self.slopes[*i as usize]);
            all.extend(slopes.filter_map(|s| s.height(p)));
            let columns = self.columns(p).filter(|c| c.high > 0. && c.holds(p));
            all.extend(columns.map(|c| c.high));
        }
        all
    }
    /// Whether only the ground is within a step of this place.
    pub(crate) fn bare(&self, p: Vec2) -> bool {
        (self.cell(p)).is_some_and(|c| c.columns.is_empty() && c.slopes.is_empty())
    }
    /// Do feet at this height stand on a flight of stairs?
    pub(crate) fn on_stair(&self, p: Vec2, lift: f32) -> bool {
        if lift < 0. && cave::ramp(p).is_some() {
            return true;
        }
        let slopes = self.cell(p).map_or(&[][..], |c| &c.slopes);
        let mut stairs =
            (slopes.iter().map(|i| &self.slopes[*i as usize])).filter(|s| s.deck.is_none());
        stairs.any(|s| s.height(p).is_some_and(|h| (h - lift).abs() < 0.1))
    }

    /// Moves a round thing out of all that stops it. Gives the way out of the first contact, and how
    /// far it still is inside.
    fn free(
        &self,
        p: &mut Vec2,
        round: f32,
        heights: (f32, f32),
        open: bool,
    ) -> (Option<Vec2>, f32) {
        let mut first = None;
        for _ in 0..8 {
            *p = p.clamp(self.low + round, self.high - round);
            let mut worst = (0.0005, Vec2::ZERO);
            for c in self.columns(*p) {
                if c.stops(heights, open) && c.near(*p, round) {
                    let (gap, out) = c.gap(*p);
                    if round - gap > worst.0 {
                        worst = (round - gap, out);
                    }
                }
            }
            if worst.1 == Vec2::ZERO {
                return (first, 0.);
            }
            first = first.or(Some(worst.1));
            *p += worst.1 * worst.0;
        }
        // Between two things that are too close to each other.
        let inside = self
            .columns(*p)
            .filter(|c| c.stops(heights, open) && c.near(*p, round))
            .map(|c| round - c.gap(*p).0)
            .fold(0., f32::max);
        (first, inside)
    }
    /// Moves a small thing out of walls and furniture, for things that lie or fly.
    pub(crate) fn clear_of(
        &self,
        p: Vec2,
        round: f32,
        low: f32,
        high: f32,
    ) -> (Vec2, Option<Vec2>) {
        let mut at = p;
        let (out, _) = self.free(&mut at, round, (low, high), true);
        (at, out)
    }
    fn fits(&self, p: Vec2, lift: f32) -> bool {
        let mut at = p;
        let (_, inside) = self.free(&mut at, GIRTH, body(p, lift), true);
        inside < 0.01 && at.distance(p) < 0.02
    }
    /// Is there room for a body here?
    pub fn room(&self, p: Vec2, lift: f32) -> bool {
        self.fits(p, lift)
            && if cave::below(p, lift) {
                cave::PLAN.under(p)
            } else {
                TERRAIN.cliff(p).is_none()
            }
    }
    /// The way of a body from one place to the next, along what stops it. Gives the way out of the
    /// first thing it touched.
    pub fn slide(&self, from: Vec2, to: Vec2, lift: f32) -> (Vec2, Option<Vec2>) {
        let way = to - from;
        let n = (way.length() / 0.1).ceil().max(1.);
        let (mut p, mut touched) = (from, None);
        for _ in 0..n as usize {
            let last = p;
            p += way / n;
            let aim = p;
            // Feet follow a stair, but can only take one step up in this tick.
            let feet = self.stand(p, lift).clamp(lift, lift + FOLLOW * DT);
            let heights = body(p, feet);
            let (out, inside) = self.free(&mut p, GIRTH, heights, true);
            touched = touched.or(out);
            // Pushed far away means that the way led into something, not along it.
            let far = p.distance(aim) > PUSH;
            if inside > 0.01 || far {
                let mut back = last;
                let (_, before) = self.free(&mut back, GIRTH, body(last, lift), true);
                // If a body already overlaps furniture, ease it out a piece at a time.
                if (before < inside || far && before < 0.01) && self.clear(last, back, lift) {
                    p = last + (back - last).clamp_length_max(PUSH);
                } else if far || !self.clear(last, p, feet) {
                    p = last;
                }
                break;
            }
            // Never through a wall to its other side.
            if p.distance(last) > FURTHEST || !self.clear(last, p, feet) {
                p = last;
                break;
            }
        }
        (p, touched)
    }
    /// Where a blink to this place ends in height. None if a wall, a cliff or another floor is
    /// between, or if there is no room.
    pub(crate) fn blink(&self, from: Vec2, to: Vec2, lift: f32) -> Option<f32> {
        if !self.clear(from, to, lift) {
            return None;
        }
        let n = (from.distance(to) / 0.2).ceil().max(1.);
        let mut feet = lift;
        for i in 1..=n as usize {
            let ground = self.stand(from.lerp(to, i as f32 / n), feet);
            if feet - ground > 0.7 || ground - feet > STEP + SIDEWAYS + 0.01 {
                return None;
            }
            feet = ground;
        }
        (self.room(to, feet)
            && (feet >= lift || self.clear(from, to, feet))
            && self.leaves(to, feet))
        .then_some(feet)
    }
    /// Can a body walk away from here, or is it a gap that it only fits into from above?
    fn leaves(&self, p: Vec2, lift: f32) -> bool {
        (0..16).any(|i| {
            let way = Vec2::from_angle(i as f32 * std::f32::consts::TAU / 16.) * 0.6;
            self.slide(p, p + way, lift).0.distance(p) > 0.45
        })
    }
    /// Columns around a place, near this height, by number.
    pub(super) fn near(&self, at: Vec2, by: f32, height: f32) -> Vec<u32> {
        let ((a, b), mut out) = ((at - by, at + by), vec![]);
        let n = (2. * by / GRID).ceil() as usize;
        for z in 0..=n {
            for x in 0..=n {
                let p = (a + vec2(x as f32, z as f32) * GRID).min(b);
                out.extend(self.cell(p).iter().flat_map(|c| &c.columns));
            }
        }
        out.sort_unstable();
        out.dedup();
        out.retain(|i| {
            let c = &self.columns[*i as usize];
            c.near(at, by) && c.low < height + 3. && c.high > height - 4.
        });
        out
    }
    /// How far a column is from a place.
    pub(super) fn away(&self, i: u32, at: Vec2) -> f32 {
        self.columns[i as usize].gap(at).0
    }
    /// Whether a square of ground is flat, dry and unpaved.
    pub(super) fn plain(&self, middle: Vec2, side: f32) -> bool {
        let n = (side / 0.5).round() as i32;
        let at = |k: i32| k as f32 * 0.5 - side / 2.;
        (0..=n).all(|z| {
            (0..=n).all(|x| {
                let p = middle + vec2(at(x), at(z));
                self.cell(p).is_none_or(|c| c.paving.is_empty())
                    && depth_at(p, 0.) == 0.
                    && TERRAIN.soil(p).height == 0.
                    && !self.cell(p).is_some_and(|c| c.passage)
            })
        })
    }
    /// Outline, roundness, bottom and top of a column, for things that fall. A cliff goes on
    /// upward, so that nothing is thrown over its edge.
    pub(super) fn block(&self, i: u32) -> (Vec<Vec2>, f32, f32, f32) {
        let c = &self.columns[i as usize];
        let outline = c.sides.iter().map(|s| s.0).collect();
        let high = if c.low == -1. && c.high > 0. {
            c.high + 12.
        } else {
            c.high
        };
        (outline, c.round, c.low, high)
    }
    /// The closest place with room for a body on the same floor, or else on one below it.
    pub(crate) fn beside(&self, at: Vec2, lift: f32) -> Option<Vec2> {
        let mut around =
            (0..500).map(|i| at + Vec2::from_angle(i as f32 * 2.4) * (0.1 * (i as f32).sqrt()));
        let open = |p: Vec2| {
            let ground = self.stand(p, lift);
            self.room(p, lift)
                && self.passes(at, p, lift)
                && (ground == lift || self.room(p, ground) && self.passes(at, p, ground))
        };
        around
            .clone()
            .find(|&p| open(p) && (self.stand(p, lift) - lift).abs() < 0.7)
            .or_else(|| around.find(|&p| open(p)))
    }
    /// The first wall on a line at this height, with how far it is and the way out of it.
    pub fn ray(&self, from: Vec2, dir: Vec2, len: f32, height: f32) -> Option<(f32, Vec2)> {
        self.first(from, dir, len, |c| c.low < height && height < c.high)
    }
    /// The first of these columns on a line that is not open.
    fn first(
        &self,
        from: Vec2,
        dir: Vec2,
        len: f32,
        tall: impl Fn(&Column) -> bool,
    ) -> Option<(f32, Vec2)> {
        let mut best: Option<(f32, Vec2)> = None;
        // From cell to cell along the line.
        let at = (from - self.low + ROOM) / GRID;
        let mut cell = at.floor();
        let ahead = vec2(1f32.copysign(dir.x), 1f32.copysign(dir.y));
        let pace = GRID / dir.abs().max(Vec2::splat(1e-6));
        let edge = |at: f32, cell: f32, ahead: f32| {
            if ahead > 0. {
                cell + 1. - at
            } else {
                at - cell
            }
        };
        let mut next = vec2(edge(at.x, cell.x, ahead.x), edge(at.y, cell.y, ahead.y)) * pace;
        loop {
            let inside = cell.min_element() >= 0.
                && (cell.x as usize) < self.size.0
                && (cell.y as usize) < self.size.1;
            if inside {
                let here = &self.cells[cell.y as usize * self.size.0 + cell.x as usize];
                for c in here.columns.iter().map(|i| &self.columns[*i as usize]) {
                    if c.open || !tall(c) {
                        continue;
                    }
                    let end = best.map_or(len, |b| b.0);
                    if let Some(hit) = c.crossed(from, dir, end)
                        && best.is_none_or(|b| hit.0 < b.0)
                    {
                        best = Some(hit);
                    }
                }
            }
            let t = next.min_element();
            if t > best.map_or(len, |b| b.0) {
                return best;
            }
            if next.x < next.y {
                cell.x += ahead.x;
                next.x += pace.x;
            } else {
                cell.y += ahead.y;
                next.y += pace.y;
            }
        }
    }
    /// Is there no wall between two places, for someone whose feet are at `lift`?
    pub fn clear(&self, a: Vec2, b: Vec2, lift: f32) -> bool {
        let len = a.distance(b);
        len < 1e-3 || self.reach(a, (b - a) / len, len, lift).is_none()
    }
    /// The same for something wider than a line, which could slip through the joint of two walls.
    pub(crate) fn passes(&self, a: Vec2, b: Vec2, lift: f32) -> bool {
        let side = (b - a).normalize_or_zero().perp() * 0.1;
        [Vec2::ZERO, side, -side]
            .into_iter()
            .all(|s| self.clear(a + s, b + s, lift))
    }
    /// How far a spell or a weapon gets along a line before a wall.
    pub(crate) fn reach(&self, from: Vec2, dir: Vec2, len: f32, lift: f32) -> Option<(f32, Vec2)> {
        let height = lift + AIM;
        self.first(from, dir, len, |c| {
            c.low < height && height < c.high + c.cover
        })
    }

    /// Bends a way toward the middle of an opening that it aims at.
    fn guided(&self, p: Vec2, lift: f32, way: Vec2) -> Vec2 {
        let pace = way.length();
        let Some(cell) = self
            .cell(p)
            .filter(|c| !c.openings.is_empty() && pace > 0.1)
        else {
            return way;
        };
        let mut best = (AHEAD, way);
        for o in cell.openings.iter().map(|i| &self.openings[*i as usize]) {
            let through = o.way * way.dot(o.way).signum();
            let (ahead, toward) = ((o.at - p).dot(through), way.dot(through));
            if !(-0.35..best.0).contains(&ahead)
                || (o.low - lift).abs() > 0.8
                || toward < 0.3 * pace
            {
                continue;
            }
            let along = through.perp();
            let time = ahead.max(0.) / toward;
            let there = (p - o.at).dot(along) + way.dot(along) * time;
            if there.abs() > o.half + 0.35 {
                continue;
            }
            let room = (o.half - GIRTH - 0.05).max(0.);
            let error = there.clamp(-room, room) - there;
            let pull = (error / time.max(0.06)).clamp(-0.6 * pace, 0.6 * pace);
            best = (ahead, (way + along * pull).normalize_or_zero() * pace);
        }
        best.1
    }
    /// One tick of walking, rolling or being pushed. Gives the way out of what stopped it.
    pub(super) fn walk(&self, p: &mut Actor) -> Option<Vec2> {
        let flow = TERRAIN.current(p.at);
        let way = p.velocity + p.locomotion + flow;
        if way.length_squared() < 1e-8 {
            // Something may have come to stand where the body is.
            let (at, out) = self.slide(p.at, p.at, p.lift);
            p.at = at;
            return out;
        }
        let up = way.normalize() * 0.2;
        let climb = (self.stand(p.at + up, p.lift) - self.stand(p.at, p.lift)) / 0.2;
        let slow = if climb > 0.5 && climb < 1.2 {
            CLIMBING
        } else {
            let soil = TERRAIN.soil(p.at);
            if p.lift < 0. || p.lift > soil.height + 0.12 || TERRAIN.depth(p.at) > 0. {
                1.
            } else if TERRAIN.area(p.at) == crate::terrain::Area::Swamp {
                1. - 0.28 * (1. - soil.trail)
            } else if p.kind == super::Body::Beast(super::Beast::Camel) {
                1.
            } else {
                1. - 0.25 * soil.sand * (1. - soil.trail)
            }
        };
        p.locomotion *= slow;
        let way = self.guided(p.at, p.lift, p.velocity + p.locomotion + flow);
        let (mut at, out) = self.slide(p.at, p.at + way * DT, p.lift);
        if let Some(n) = out {
            p.velocity -= n * p.velocity.dot(n).min(0.);
            let more = super::motion::skirt(p.locomotion, n);
            at = self.slide(at, at + more * DT, p.lift).0;
        }
        // Whoever walks against the sides of a gap without a way out squeezes past them.
        if out.is_some()
            && p.locomotion.length_squared() > 1.
            && at.distance_squared(p.at) < 1e-5
            && !self.leaves(at, p.lift)
        {
            at = self.escape(at, p.lift);
        }
        p.at = at;
        p.locomotion /= slow;
        p.speed *= slow;
        out
    }
    /// The closest place on this floor, not behind a wall, from which one can walk away.
    fn escape(&self, at: Vec2, lift: f32) -> Vec2 {
        (1..400)
            .map(|i| at + Vec2::from_angle(i as f32 * 2.4) * (0.08 * (i as f32).sqrt()))
            .find(|&p| {
                self.room(p, lift)
                    && (self.stand(p, lift) - lift).abs() < 0.7
                    && self.passes(at, p, lift)
                    && self.leaves(p, lift)
            })
            .unwrap_or(at)
    }
    /// Over a gap that is too narrow a body moves on to the closest place where it can stand.
    fn slip(&self, p: &mut Actor) {
        let to = (1..600)
            .map(|i| p.at + Vec2::from_angle(i as f32 * 2.4) * (0.08 * (i as f32).sqrt()))
            .find(|&q| {
                let ground = self.stand(q, p.lift);
                ground <= p.lift
                    && self.fits(q, p.lift)
                    && self.fits(q, ground)
                    && self.clear(p.at, q, p.lift)
            });
        if let Some(to) = to {
            // Clear the lip before the next stride can put the body back over the gap.
            let way = (to - p.at).clamp_length_max(PUSH);
            p.at = self.slide(p.at, p.at + way, p.lift).0;
        }
    }
    /// Feet follow the ground, or the body falls to it.
    pub(super) fn settle(&self, p: &mut Actor) {
        let ground = self.stand(p.at, p.lift);
        let drop = p.lift - ground;
        if drop == 0. {
            p.fall = 0.;
        } else if drop < 0. {
            // Someone who is knocked up a stair is faster than feet are.
            let up = p.lift + (-drop).min(FOLLOW * DT).max(-drop - 0.25);
            // A tabletop can be less than a body's height below the next storey.
            if self.fits(p.at, up) {
                p.lift = up;
            } else {
                self.slip(p);
            }
            p.fall = 0.;
        } else if p.fall == 0. && drop <= STEP {
            // Lower down a wall may be thicker, or a gap too narrow.
            let low = p.lift - drop.min(FOLLOW * DT);
            let at = self.slide(p.at, p.at, low).0;
            if self.fits(at, low) || !self.fits(p.at, p.lift) {
                (p.at, p.lift) = (at, low);
            } else {
                self.slip(p);
            }
        } else {
            p.fall += GRAVITY * DT;
            let low = (p.lift - p.fall * DT).max(ground);
            // Half over an edge one slips off it first.
            let mut at = p.at;
            self.free(&mut at, GIRTH, body(p.at, low), true);
            let out = (at - p.at).clamp_length_max(SLIP);
            if out != Vec2::ZERO {
                p.at = self.slide(p.at, p.at + out, p.lift).0;
            }
            if !self.fits(p.at, low) {
                p.fall = 0.;
                self.slip(p);
                return;
            }
            p.lift = low;
            if low <= ground {
                p.fall = 0.;
            }
        }
        if p.lift.abs() < 0.001 {
            p.lift = 0.;
        }
    }
}
/// The furthest that a wall moves a body on one short piece of its way.
const PUSH: f32 = 0.35;
/// The furthest that a body gets on such a piece, with its push.
const FURTHEST: f32 = 0.5;
/// Metres in a tick that someone slips who stands half over an edge.
const SLIP: f32 = 0.08;
/// Pace left on the way up a stair.
const CLIMBING: f32 = 0.84;
/// How far before an opening its pull begins.
const AHEAD: f32 = 1.3;

fn step(p: Vec2, lift: f32) -> f32 {
    if depth_at(p, lift) > 0.3 { CLIMB } else { STEP }
}
/// The heights between which something stops a body: over a step, under the head. Someone in deep
/// water has only the head and the arms above it.
fn body(p: Vec2, lift: f32) -> (f32, f32) {
    let deep = depth_at(p, lift);
    let step = if deep > 0.3 { CLIMB } else { STEP };
    (lift + step + 0.002, lift + (TALL - deep).max(0.45))
}

#[cfg(test)]
mod tests;
