//! Turns a plan into parts. Everything that follows from the plan is decided here: corners, sills,
//! posts, rails, stair holes, chimneys and battlements. Nobody places those by hand.
use super::{
    CELL, COURSE, COURSES, Recipe, STOREY,
    crafts::Craft,
    land::Soil,
    material::*,
    plan::{
        Cells, Edge, Hole, Plan, Point, Prop, QUARTERS, Stairs, Storey, Top, Wall, border, covers,
        edge, step, way,
    },
    props::Kind,
    roof::{Limits, Roof, convex, split},
    shape::*,
    wall::{Band, Corner, Gable, Run, Sill, sill},
};
use glam::{Vec2, Vec3, Vec3Swizzles, vec2, vec3};
use std::collections::{BTreeMap, BTreeSet};
use std::f32::consts::{FRAC_PI_4, TAU};

/// What happens to a part when someone looks into its storey from above.
#[derive(Clone, Debug, PartialEq)]
pub enum Cut {
    Keep,
    /// Goes low when one of these ways, from the wall into a room, leads away from the viewer.
    Wall(Vec<Vec2>),
    /// Goes low when all of these parts do.
    With(Vec<usize>),
}
#[derive(Clone, Debug)]
pub struct Part {
    pub recipe: Recipe,
    /// Takes its place when the part goes low. Without one the part goes altogether.
    pub low: Option<Recipe>,
    pub cut: Cut,
    /// In metres from grid point 0,0.
    pub at: Vec3,
    /// Radians, anticlockwise as seen from above.
    pub turn: f32,
    /// Hidden while the viewer is in a lower storey.
    pub level: u8,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lamp {
    pub at: Vec3,
    pub power: f32,
    pub level: u8,
    /// Seen only when the storey is open.
    pub inside: bool,
}
#[derive(Clone, Debug, Default)]
pub struct House {
    pub parts: Vec<Part>,
    pub lamps: Vec<Lamp>,
}
/// Height of the floor above the start of a storey, and the thickness of an upper floor.
const FLOOR: f32 = 0.1;
/// How far the posts of a low deck stand over its boards.
const MOORING: f32 = 0.42;
const SLAB: f32 = 0.22;
/// Courses that stay when a wall goes low.
const LOW: u8 = 2;

/// All of one kind of floor in a storey.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Floor {
    pub kind: u8,
    pub pieces: Vec<Limits>,
    pub raised: bool,
}
impl Floor {
    pub fn build(&self, m: &mut Mason) {
        let (_, color, by, (short, long)) = FLOORS[usize::from(self.kind)];
        let color = tone(color);
        let shapes: Vec<Vec<Vec2>> = self.pieces.iter().map(convex).collect();
        let under = if self.raised { FLOOR - SLAB } else { -0.02 };
        let bed = if long > 0. { 0.55 } else { 1. };
        let roped = is_roped(self.kind);
        for shape in shapes.iter().filter(|_| !roped) {
            let top = if long > 0. {
                FLOOR - 0.03
            } else {
                FLOOR - 0.04
            };
            m.column(shape, (under, top), color * bed, 0.);
        }
        if long == 0. {
            return;
        }
        let ends = shapes.iter().flatten();
        let low = ends.clone().copied().reduce(Vec2::min).unwrap_or_default();
        let high = ends.copied().reduce(Vec2::max).unwrap_or_default();
        let deep = if long > 2. { 0.5 } else { short };
        let mut z = low.y;
        while z < high.y - 0.01 {
            let mut x = low.x - m.random(0., if roped { 0. } else { short * 0.8 });
            while x < high.x {
                let end = x + if roped { long } else { m.random(short, long) };
                let color = m.tint(color, by);
                let gap = if roped { m.random(0.02, 0.045) } else { 0.008 };
                let part = rectangle(vec2(x + gap, z + gap), vec2(end - gap, z + deep - gap));
                for shape in &shapes {
                    let part = overlap(part.clone(), shape);
                    if !part.is_empty() {
                        m.column(&part, (FLOOR - 0.05, FLOOR), color, 0.);
                    }
                }
                x = end;
            }
            z += deep;
        }
    }
}
fn overlap(mut a: Vec<Vec2>, b: &[Vec2]) -> Vec<Vec2> {
    let middle = b.iter().sum::<Vec2>() / b.len() as f32;
    for (i, p) in b.iter().enumerate() {
        let n = (b[(i + 1) % b.len()] - *p).perp().normalize_or_zero();
        let n = if n.dot(middle - *p) > 0. { -n } else { n };
        a = clip(&a, n, n.dot(*p));
    }
    a
}

fn metres(p: Point) -> Vec2 {
    vec2(p.0 as f32, p.1 as f32) * CELL
}
fn middle(e: Edge) -> Vec2 {
    (metres(e.0) + metres(e.1)) / 2.
}
/// Which of the eight ways an edge runs in, from its first point.
fn heading(e: Edge) -> usize {
    (0..8)
        .find(|&w| step(e.0, w, 1) == e.1)
        .expect("an edge joins neighbours")
}
/// Turn of something whose x axis goes this way.
fn facing(along: Vec2) -> f32 {
    f32::atan2(-along.y, along.x)
}
fn on(cells: &Cells, metres: Vec2) -> bool {
    covers(cells, metres / CELL)
}
/// A few variants are enough; more would only mean fewer shared meshes.
fn variant(p: Point) -> u8 {
    (p.0.wrapping_mul(7) + p.1.wrapping_mul(13)).rem_euclid(3) as u8
}

/// What two walls must have in common to be one run.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Style {
    bands: Vec<Band>,
    sill: Sill,
    crenels: bool,
    worn: bool,
}
impl Style {
    fn rank(&self) -> u8 {
        self.bands.iter().map(|b| b.of().rank).max().unwrap_or(0)
    }
    fn thick(&self) -> f32 {
        self.bands.iter().map(|b| b.of().thick).fold(0., f32::max)
    }
}
/// One storey of walls, or the battlements round a flat roof.
struct Walls<'a> {
    edges: BTreeMap<Edge, Style>,
    holes: &'a BTreeMap<Point, Hole>,
    /// Courses left at both points of the edges of broken walls.
    worn: BTreeMap<Edge, (u8, u8)>,
    rooms: &'a Cells,
    base: f32,
    level: u8,
}
impl Walls<'_> {
    /// The walls that meet at a point, as ways.
    fn at(&self, p: Point) -> Vec<(usize, &Style)> {
        (0..8)
            .filter_map(|w| Some((w, self.edges.get(&edge(p, w))?)))
            .collect()
    }
    /// The pair of equal walls that goes straight through a point, if the others just end there.
    /// Only the first of its two ways is given, 0 to 3.
    fn through(&self, p: Point) -> Option<usize> {
        let ways = self.at(p);
        ways.iter()
            .find(|(w, style)| {
                *w < 4
                    && ways.iter().any(|o| o.0 == w + 4 && o.1 == *style)
                    && ways.iter().all(|o| o.1.rank() <= style.rank())
            })
            .map(|w| w.0)
    }
    fn build(&self, out: &mut House) {
        let mut touching: BTreeMap<Point, Vec<usize>> = BTreeMap::new();
        let mut done = BTreeSet::new();
        for (&first, style) in &self.edges {
            if done.contains(&first) {
                continue;
            }
            let w = heading(first);
            // Edges come lowest first, so this one starts its run, unless a corner pattern split it.
            let mut a = first.0;
            while self.through(a) == Some(w % 4) && !done.contains(&edge(a, w + 4)) {
                a = step(a, w + 4, 1);
            }
            let mut b = a;
            let mut n = 0;
            loop {
                done.insert(edge(b, w));
                b = step(b, w, 1);
                n += 1;
                if self.through(b) != Some(w % 4) {
                    break;
                }
            }
            let mut along = (metres(b) - metres(a)).normalize();
            let side = |s: f32| {
                let normal = vec2(-along.y, along.x) * s;
                on(self.rooms, middle(edge(a, w)) + normal * 0.3).then_some(normal)
            };
            let rooms: Vec<Vec2> = [side(1.), side(-1.)].into_iter().flatten().collect();
            let (mut from, mut to) = (a, b);
            if side(1.).is_some() && side(-1.).is_none() {
                (from, to) = (b, a);
                along = -along;
            }
            // Where it only runs into another wall, it stops inside that wall.
            let trim = |p: Point| {
                self.through(p)
                    .map(|t| self.edges[&edge(p, t)].thick() / 2. - 0.06)
                    .unwrap_or(0.)
            };
            let (start, end) = (trim(from), trim(to));
            let unit = CELL
                * if w % 2 == 0 {
                    1.
                } else {
                    std::f32::consts::SQRT_2
                };
            let length = unit * n as f32 - start - end;
            let origin = metres(from) + along * start;
            let mut holes = vec![];
            for k in 0..=2 * n {
                let d = way(w) * k;
                let key = (a.0 * 2 + d.x, a.1 * 2 + d.y);
                // A gate stands on a grid point, everything else on the middle of an edge.
                if let Some(&hole) = self.holes.get(&key)
                    && (k % 2 == 1) != (hole == Hole::Gate)
                {
                    let p = vec2(key.0 as f32, key.1 as f32) / 2. * CELL;
                    holes.push((((p - origin).dot(along) * 100.).round() as i32, hole));
                }
            }
            holes.sort_by_key(|h| h.0);
            let mut worn: Vec<u8> = vec![];
            if style.worn {
                for k in 0..n {
                    let (x, y) = self.worn[&edge(step(a, w, k), w)];
                    worn.extend([x, y]);
                }
                if from != a {
                    worn.reverse();
                }
            }
            let run = Run {
                bands: style.bands.clone(),
                sill: style.sill,
                length: (length * 100.).round() as i32,
                holes,
                crenels: style.crenels,
                cut: None,
                worn,
                seed: variant(from),
            };
            for p in [a, b] {
                touching.entry(p).or_default().push(out.parts.len());
            }
            out.parts.push(Part {
                low: (!style.crenels).then(|| {
                    Recipe::Run(Run {
                        cut: Some(LOW),
                        ..run.clone()
                    })
                }),
                recipe: Recipe::Run(run),
                cut: Cut::Wall(rooms),
                at: vec3(origin.x, self.base, origin.y),
                turn: facing(along),
                level: self.level,
            });
        }
        for (p, runs) in touching {
            if self.through(p).is_none() {
                self.corner(out, p, runs);
            }
        }
    }
    fn corner(&self, out: &mut House, p: Point, runs: Vec<usize>) {
        let walls = self.at(p);
        let mut bands: Vec<Band> = vec![];
        // A broken wall ends as high as the tallest of its stumps here.
        let left = |w: usize| {
            let e = edge(p, w);
            let (a, b) = *self.worn.get(&e)?;
            Some(if e.0 == p { a } else { b })
        };
        let high = walls.iter().map(|w| left(w.0).unwrap_or(COURSES)).max();
        for course in 0..high.unwrap_or(COURSES) {
            let owner = walls
                .iter()
                .flat_map(|w| &w.1.bands)
                .filter(|b| b.low <= course && course < b.high)
                .max_by_key(|b| b.of().rank);
            let Some(owner) = owner else { continue };
            match bands.last_mut() {
                Some(b) if b.material == owner.material => b.high = course + 1,
                _ => bands.push(Band {
                    material: owner.material,
                    low: course,
                    high: course + 1,
                }),
            }
        }
        if bands.is_empty() {
            return;
        }
        // Equal corners get equal recipes, however they are turned.
        let ways = walls.iter().fold(0u8, |bits, w| bits | 1 << w.0);
        let turn = (0..8).min_by_key(|&r| ways.rotate_right(r)).unwrap();
        let corner = Corner {
            ways: ways.rotate_right(turn),
            bands,
            sill: walls.iter().map(|w| w.1.sill).max().unwrap(),
            thick: (walls.iter().map(|w| w.1.thick()).fold(0., f32::max) * 100.).round() as i32,
            crenels: walls.iter().any(|w| w.1.crenels),
            cut: None,
        };
        let at = metres(p);
        out.parts.push(Part {
            low: (!corner.crenels).then(|| {
                Recipe::Corner(Corner {
                    cut: Some(LOW),
                    ..corner.clone()
                })
            }),
            recipe: Recipe::Corner(corner),
            cut: Cut::With(runs),
            at: vec3(at.x, self.base, at.y),
            turn: -(turn as f32) * FRAC_PI_4,
            level: self.level,
        });
    }
}

fn bands(wall: Wall) -> Vec<Band> {
    let foot = wall
        .foot
        .filter(|f| f.1 > 0 && f.1 < COURSES && f.0 != wall.material);
    let from = foot.map_or(0, |f| f.1);
    let mut out = vec![];
    if let Some((material, high)) = foot {
        out.push(Band {
            material,
            low: 0,
            high,
        });
    }
    out.push(Band {
        material: wall.material,
        low: from,
        high: COURSES,
    });
    out
}
/// Both cells of a stair, and the edge where it arrives.
fn flight(s: &Stairs) -> ([Point; 2], Edge) {
    let next = step(s.cell, s.way, 1);
    let (x, z) = next;
    let arrival = match s.way {
        0 => edge((x + 1, z), 2),
        2 => edge((x, z + 1), 0),
        4 => edge((x, z), 2),
        _ => edge((x, z), 0),
    };
    ([s.cell, next], arrival)
}
fn keep(cells: &Cells, by: impl Fn(Vec2) -> bool) -> Cells {
    cells
        .iter()
        .filter_map(|(&p, &(mask, floor))| {
            let left = (0..4)
                .filter(|&q| {
                    let (u, v) = QUARTERS[q];
                    let at = metres(p) + vec2(u as f32, v as f32) / 6. * CELL;
                    mask & 1 << q != 0 && by(at)
                })
                .fold(0, |m, q| m | 1 << q);
            (left != 0).then_some((p, (left, floor)))
        })
        .collect()
}
/// Joins edges that follow each other in one line and face the same way.
fn lines(edges: &[(Edge, Vec2)]) -> Vec<(Vec2, Vec2, Vec2)> {
    let mut left: Vec<_> = edges.to_vec();
    left.sort_by_key(|e| e.0);
    let mut out = vec![];
    while !left.is_empty() {
        let (first, n) = left.remove(0);
        let w = heading(first);
        let mut b = first.1;
        while let Some(i) = left
            .iter()
            .position(|e| e.0 == edge(b, w) && e.1.distance(n) < 0.1)
        {
            left.remove(i);
            b = step(b, w, 1);
        }
        out.push((metres(first.0), metres(b), n));
    }
    out
}

pub fn resolve(plan: &Plan) -> House {
    let mut out = House::default();
    let none = Storey {
        top: Top::None,
        ..Storey::default()
    };
    let of = |s: usize| plan.storeys.get(s).unwrap_or(&none);
    // Posts in the water go down to its bed.
    let bed = if plan.ground == Some(Soil::Water) {
        -2.2
    } else {
        0.
    };
    for (s, storey) in plan.storeys.iter().enumerate() {
        let level = s as u8;
        let base = s as f32 * STOREY;
        let below = s.checked_sub(1).map(|b| &plan.storeys[b]);
        let edges = storey
            .walls
            .iter()
            .map(|(&e, &wall)| {
                let bands = bands(wall);
                let under = below.and_then(|b| b.walls.get(&e)).map(|w| w.material);
                let sill = sill(bands[0].material, under);
                let crenels = false;
                (
                    e,
                    Style {
                        bands,
                        sill,
                        crenels,
                        worn: wall.worn.is_some(),
                    },
                )
            })
            .collect();
        Walls {
            edges,
            holes: &storey.holes,
            worn: storey
                .walls
                .iter()
                .filter_map(|(e, w)| Some((*e, w.worn?)))
                .collect(),
            rooms: &storey.rooms,
            base,
            level,
        }
        .build(&mut out);
        floors(&mut out, storey, below, level, bed);
        for stairs in &storey.stairs {
            let d = way(stairs.way).as_vec2();
            let at = metres(stairs.cell) + Vec2::splat(CELL / 2.) - d * CELL / 2.;
            out.parts.push(Part {
                recipe: Recipe::Stairs(stairs.floor),
                low: None,
                cut: Cut::Keep,
                at: vec3(at.x, base + FLOOR, at.y),
                turn: facing(d),
                level,
            });
        }
        let roof = cover(&mut out, storey, of(s + 1), level);
        // Nobody lays a door stone into the water.
        steps(&mut out, storey, level, bed == 0.);
        for prop in &storey.props {
            let at = prop.at * CELL;
            let indoors = on(&storey.rooms, at);
            let laid = on(&super::land::floors(storey), at);
            let floor = if laid { FLOOR } else { 0. };
            let at = vec3(at.x, base + floor + prop.lift, at.y);
            let turn = prop.turn.to_radians();
            let recipe = match prop.kind {
                Kind::Plant(plant) => {
                    let key = (prop.at * 10.).round().as_ivec2();
                    Recipe::Plant(plant, (key.x * 3 + key.y).rem_euclid(4) as u8)
                }
                kind => Recipe::Prop(kind),
            };
            // What hangs on a wall goes with it.
            let cut = if prop.kind.on_wall() {
                let front = glam::Quat::from_rotation_y(turn) * Vec3::Z;
                let ways = [front.xz(), -front.xz()];
                let room = |way: &Vec2| on(&storey.rooms, at.xz() + *way * 0.7);
                Cut::Wall(ways.into_iter().filter(room).collect())
            } else {
                Cut::Keep
            };
            out.parts.push(Part {
                recipe,
                low: None,
                cut,
                at,
                turn,
                level: level + u8::from(prop.kind.hung()),
            });
            if let Some((lamp, power)) = prop.kind.lamp() {
                out.lamps.push(Lamp {
                    at: at + glam::Quat::from_rotation_y(turn) * lamp,
                    power,
                    level,
                    inside: indoors && !prop.kind.shines(),
                });
            }
            // A furnace needs one too, unless its smoke has a stack of its own.
            let stack = |p: &Prop| p.kind == Kind::Craft(Craft::Stack);
            let furnace = prop.kind == Kind::Craft(Craft::Furnace);
            if prop.kind == Kind::Hearth || furnace && !storey.props.iter().any(stack) {
                chimney(&mut out, plan, prop, s, &roof);
            }
        }
    }
    out.parts.extend(super::grounds::beside(plan));
    out
}
/// `bed` is the height where posts on the ground end.
fn floors(out: &mut House, storey: &Storey, below: Option<&Storey>, level: u8, bed: f32) {
    let base = f32::from(level) * STOREY;
    let flights: Vec<_> = below.iter().flat_map(|b| &b.stairs).map(flight).collect();
    let open = |p: Vec2| {
        let cell = (p / CELL).floor();
        flights
            .iter()
            .any(|f| f.0.contains(&(cell.x as i32, cell.y as i32)))
    };
    let rooms = keep(&storey.rooms, |p| !open(p));
    // A gallery may be given as one outline with a room in its middle.
    let decks = keep(&storey.decks, |p| !open(p) && !on(&storey.rooms, p));
    for kind in (0..FLOORS.len()).filter(|k| is_laid(*k as u8)) {
        for cells in [&rooms, &decks] {
            let some: Cells = cells
                .iter()
                .filter(|c| usize::from(c.1.1) == kind)
                .map(|(p, c)| (*p, *c))
                .collect();
            let Some(&(x, _)) = some.keys().min() else {
                continue;
            };
            let z = some.keys().map(|p| p.1).min().unwrap();
            let moved = some
                .into_iter()
                .map(|(p, c)| ((p.0 - x, p.1 - z), c))
                .collect();
            let at = metres((x, z));
            out.parts.push(Part {
                recipe: Recipe::Floor(Floor {
                    kind: kind as u8,
                    pieces: split(&moved),
                    raised: level > 0,
                }),
                low: None,
                cut: Cut::Keep,
                at: vec3(at.x, base, at.y),
                turn: 0.,
                level,
            });
        }
    }
    let Some(below) = below else {
        // A deck in the water stands on posts that end above its boards.
        if bed < 0. {
            let points: BTreeSet<Point> = (border(&decks).iter())
                .flat_map(|(e, _)| [e.0, e.1])
                .collect();
            for p in points {
                let inward: Vec2 = (0..8)
                    .map(|i| Vec2::from_angle((i as f32 + 0.5) * TAU / 8.) * 0.2)
                    .filter(|d| on(&decks, metres(p) + *d))
                    .sum();
                let at = metres(p) + inward.normalize_or_zero() * 0.12;
                out.parts.push(Part {
                    recipe: Recipe::Post(((base + FLOOR + MOORING - bed) * 100.).round() as i32),
                    low: None,
                    cut: Cut::Keep,
                    at: vec3(at.x, bed, at.y),
                    turn: 0.,
                    level,
                });
            }
        }
        return;
    };
    let floor = |p: Vec2| on(&rooms, p) || on(&decks, p);
    let mut rails: Vec<(Edge, Vec2)> = border(&decks);
    // Around a stair hole every side but the last step gets a rail, in rooms too.
    rails.extend(
        border(&rooms)
            .into_iter()
            .filter(|(e, n)| open(middle(*e) + *n * 0.1)),
    );
    rails.retain(|(e, n)| {
        !storey.walls.contains_key(e)
            && !storey.gaps.contains(e)
            && !floor(middle(*e) + *n * 0.1)
            && !flights.iter().any(|f| f.1 == *e)
    });
    let roped = |(a, b, n): &(Vec2, Vec2, Vec2)| {
        let cell = ((a.lerp(*b, 0.5) - *n * 0.2) / CELL).floor();
        let deck = decks.get(&(cell.x as i32, cell.y as i32));
        deck.is_some_and(|c| is_roped(c.1))
    };
    for line in lines(&rails) {
        let rope = roped(&line);
        let (a, b, n) = line;
        let a = a - n * 0.08;
        let length = ((b + n * -0.08 - a).length() * 100.).round() as i32;
        out.parts.push(Part {
            recipe: if rope {
                Recipe::Rope(length)
            } else {
                Recipe::Rail(length)
            },
            low: None,
            cut: Cut::Keep,
            at: vec3(a.x, base + FLOOR, a.y),
            turn: facing((b - n * 0.08 - a).normalize()),
            level,
        });
    }
    if storey.hangs {
        return;
    }
    // A post under every outer point that nothing holds up.
    let mut all = decks.clone();
    for (p, c) in &rooms {
        all.entry(*p).or_insert(*c).0 |= c.0;
    }
    let mut points = BTreeSet::new();
    for (e, _) in border(&all) {
        points.extend([e.0, e.1]);
    }
    for p in points {
        let at = metres(p);
        let near = |cells: &Cells| {
            (0..8)
                .map(|i| Vec2::from_angle((i as f32 + 0.5) * TAU / 8.) * 0.2)
                .filter(|d| on(cells, at + *d))
                .sum::<Vec2>()
        };
        let held = on(&below.rooms, at + near(&all).normalize_or_zero() * 0.2)
            || (0..8).any(|w| below.walls.contains_key(&edge(p, w)));
        let inward = near(&all).normalize_or_zero();
        if held || open(at + inward * 0.3) {
            continue;
        }
        let rests = near(&below.decks) != Vec2::ZERO;
        let foot = if rests { base - STOREY } else { bed };
        let at = at + inward * 0.2;
        out.parts.push(Part {
            recipe: Recipe::Post(((base + FLOOR - SLAB - foot) * 100.).round() as i32),
            low: None,
            cut: Cut::Keep,
            at: vec3(at.x, foot, at.y),
            turn: 0.,
            level,
        });
    }
}
/// The roof of a storey, with its gables or battlements.
fn cover(out: &mut House, storey: &Storey, next: &Storey, level: u8) -> Option<Roof> {
    let base = f32::from(level + 1) * STOREY;
    let open = keep(&storey.rooms, |p| {
        !on(&next.rooms, p) && !on(&next.decks, p)
    });
    if open.is_empty() {
        return None;
    }
    // The wall material that a wing mostly stands on.
    let mostly = |limits: &Limits| -> Option<u8> {
        let shape = convex(limits);
        let mut count = BTreeMap::new();
        for (e, wall) in &storey.walls {
            let p = middle(*e);
            let near = (0..shape.len()).any(|i| {
                let (a, b) = (shape[i], shape[(i + 1) % shape.len()]);
                let t = ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0., 1.);
                a.lerp(b, t).distance(p) < 0.1
            });
            if near {
                *count.entry(wall.material).or_insert(0) += 1;
            }
        }
        count.into_iter().max_by_key(|c| c.1).map(|c| c.0)
    };
    if storey.top != Top::None {
        props_up(out, storey, &open, level);
    }
    match storey.top {
        Top::None => None,
        Top::Flat => {
            battlements(out, storey, next, &open, level);
            None
        }
        Top::Skirt(cover) => {
            let roof = Roof::skirt(&storey.rooms, &next.rooms, cover);
            lay_roof(out, &roof, base, level);
            Some(roof)
        }
        Top::Pitched(named, hip) => {
            let pick = |limits: &Limits| {
                named
                    .or_else(|| cover_of(mostly(limits)?))
                    .unwrap_or_default()
            };
            let roof = Roof::over(&open, &next.rooms, hip, &pick);
            for end in roof.gables() {
                let along = (end.b - end.a).normalize();
                let wall = storey.walls.iter().find(|(e, _)| {
                    let p = middle(**e) - end.a;
                    p.perp_dot(along).abs() < 0.1
                        && p.dot(along) > 0.
                        && p.dot(along) < end.a.distance(end.b)
                });
                let under =
                    wall.map_or_else(|| super::material::wall(PLAIN).unwrap(), |w| w.1.material);
                let material = storey.gable.unwrap_or(under);
                out.parts.push(Part {
                    recipe: Recipe::Gable(Gable {
                        material,
                        outline: end
                            .outline
                            .iter()
                            .map(|p| ((p.x * 100.).round() as i32, (p.y * 100.).round() as i32))
                            .collect(),
                        sill: sill(material, Some(under)),
                    }),
                    low: None,
                    cut: Cut::Keep,
                    at: vec3(end.a.x, base, end.a.y),
                    turn: facing(along),
                    level: level + 1,
                });
            }
            lay_roof(out, &roof, base, level);
            Some(roof)
        }
    }
}
fn lay_roof(out: &mut House, roof: &Roof, base: f32, level: u8) {
    let (settled, p) = roof.clone().settled();
    let at = metres(p);
    out.parts.push(Part {
        recipe: Recipe::Roof(settled),
        low: None,
        cut: Cut::Keep,
        at: vec3(at.x, base, at.y),
        turn: 0.,
        level: level + 1,
    });
}
/// Posts and beams where a roof has no wall under its edge.
fn props_up(out: &mut House, storey: &Storey, open: &Cells, level: u8) {
    let base = f32::from(level) * STOREY;
    let bare: Vec<(Edge, Vec2)> = border(open)
        .into_iter()
        .filter(|(e, n)| !storey.walls.contains_key(e) && !on(&storey.rooms, middle(*e) + *n * 0.1))
        .collect();
    let mut points: BTreeMap<Point, (Vec2, bool)> = BTreeMap::new();
    for (e, n) in &bare {
        for p in [e.0, e.1] {
            let at = points.entry(p).or_insert((*n, true));
            // Along a straight side every second point is enough.
            at.1 &=
                at.0.distance(*n) < 0.1 && (0..8).all(|w| !storey.walls.contains_key(&edge(p, w)));
            if at.0.distance(*n) > 0.1 {
                at.0 = (at.0 + *n).normalize_or_zero() * std::f32::consts::SQRT_2;
            }
        }
    }
    for (p, (n, straight)) in &points {
        let ends = bare.iter().filter(|(e, _)| e.0 == *p || e.1 == *p).count() < 2;
        let walled = (0..8).any(|w| storey.walls.contains_key(&edge(*p, w)));
        if walled || (*straight && !ends && (p.0 + p.1).rem_euclid(2) == 1) {
            continue;
        }
        let at = metres(*p) - *n * 0.15;
        out.parts.push(Part {
            recipe: Recipe::Post(((STOREY - 0.2) * 100.) as i32),
            low: None,
            cut: Cut::Keep,
            at: vec3(at.x, base, at.y),
            turn: 0.,
            level,
        });
    }
    for (a, b, n) in lines(&bare) {
        let a = a - n * 0.15;
        let b = b - n * 0.15;
        out.parts.push(Part {
            recipe: Recipe::Beam((a.distance(b) * 100.).round() as i32),
            low: None,
            cut: Cut::Keep,
            at: vec3(a.x, base + STOREY, a.y),
            turn: facing((b - a).normalize()),
            level: level + 1,
        });
    }
}
fn cover_of(material: u8) -> Option<u8> {
    super::material::cover(MATERIALS[usize::from(material)].cover)
}
fn battlements(out: &mut House, storey: &Storey, next: &Storey, open: &Cells, level: u8) {
    let stone = floor("flag").unwrap();
    let plank = floor("plank").unwrap();
    let mut edges = BTreeMap::new();
    let mut kind = plank;
    for (e, n) in border(open) {
        if on(&next.rooms, middle(e) + n * 0.1) || next.walls.contains_key(&e) {
            continue;
        }
        let Some(wall) = storey.walls.get(&e) else {
            continue;
        };
        let of = &MATERIALS[usize::from(wall.material)];
        if of.family == Family::Hard {
            kind = stone;
        }
        edges.insert(
            e,
            Style {
                bands: vec![Band {
                    material: wall.material,
                    low: 0,
                    high: 3,
                }],
                sill: match of.family {
                    Family::Hard => Sill::Ledge(wall.material),
                    _ => Sill::Beam,
                },
                crenels: true,
                worn: false,
            },
        );
    }
    let mut top = Storey::default();
    top.decks = open.iter().map(|(p, c)| (*p, (c.0, kind))).collect();
    let base = f32::from(level + 1) * STOREY;
    let moved: Cells = top.decks;
    let (x, z) = (
        moved.keys().map(|p| p.0).min().unwrap(),
        moved.keys().map(|p| p.1).min().unwrap(),
    );
    let at = metres((x, z));
    out.parts.push(Part {
        recipe: Recipe::Floor(Floor {
            kind,
            pieces: split(
                &moved
                    .into_iter()
                    .map(|(p, c)| ((p.0 - x, p.1 - z), c))
                    .collect(),
            ),
            raised: true,
        }),
        low: None,
        cut: Cut::Keep,
        at: vec3(at.x, base, at.y),
        turn: 0.,
        level: level + 1,
    });
    Walls {
        edges,
        holes: &BTreeMap::new(),
        worn: BTreeMap::new(),
        rooms: open,
        base,
        level: level + 1,
    }
    .build(out);
}
/// A stone before every outer door, and light that falls out of the windows.
fn steps(out: &mut House, storey: &Storey, level: u8, stones: bool) {
    if level > 0 {
        return;
    }
    for (&(x, z), &hole) in &storey.holes {
        let p = vec2(x as f32, z as f32) / 2. * CELL;
        for (e, wall) in &storey.walls {
            if middle(*e).distance(p) > 0.1 {
                continue;
            }
            let d = (metres(e.1) - metres(e.0)).normalize();
            for n in [d.perp(), -d.perp()] {
                let half = MATERIALS[usize::from(wall.material)].thick / 2.;
                let outside = p + n * 0.4;
                if on(&storey.rooms, outside)
                    || !on(&storey.rooms, p - n * 0.4)
                    || on(&storey.decks, outside)
                {
                    continue;
                }
                match hole {
                    Hole::Door | Hole::Open if stones => {
                        let at = p + n * (half + 0.3);
                        out.parts.push(Part {
                            recipe: Recipe::Prop(Kind::Step),
                            low: None,
                            cut: Cut::Keep,
                            at: vec3(at.x, 0., at.y),
                            turn: facing(-n.perp()),
                            level,
                        });
                    }
                    Hole::Window | Hole::Lancet => {
                        let at = p + n * (half + 0.55);
                        out.lamps.push(Lamp {
                            at: vec3(at.x, 1.35, at.y),
                            power: 0.3,
                            level,
                            inside: false,
                        });
                    }
                    _ => {}
                }
            }
        }
    }
}
/// From the hearth through every storey above it and out of the roof.
fn chimney(out: &mut House, plan: &Plan, prop: &Prop, from: usize, roof: &Option<Roof>) {
    let turn = prop.turn.to_radians();
    let back = Vec2::from_angle(-turn).rotate(vec2(0., 0.32));
    let at = prop.at * CELL + back;
    let mut top = from;
    while let Some(next) = plan.storeys.get(top + 1).filter(|n| on(&n.rooms, at)) {
        top += 1;
        let _ = next;
        out.parts.push(Part {
            recipe: Recipe::Chimney(COURSES, false),
            low: None,
            cut: Cut::Keep,
            at: vec3(at.x, top as f32 * STOREY, at.y),
            turn,
            level: top as u8,
        });
    }
    let storey = &plan.storeys[top];
    let over = if top == from {
        roof.as_ref().and_then(|r| r.height(at))
    } else {
        match storey.top {
            Top::Skirt(cover) => {
                let next = plan.storeys.get(top + 1);
                let taller = next.map(|n| n.rooms.clone()).unwrap_or_default();
                Roof::skirt(&storey.rooms, &taller, cover).height(at)
            }
            Top::Pitched(..) => {
                let next = plan.storeys.get(top + 1);
                let taller = next.map(|n| n.rooms.clone()).unwrap_or_default();
                let open = keep(&storey.rooms, |p| !on(&taller, p));
                let Top::Pitched(named, hip) = storey.top else {
                    unreachable!()
                };
                let edge = |_: &Limits| {
                    named
                        .or_else(|| cover_of(storey.walls.values().next()?.material))
                        .unwrap_or_default()
                };
                Roof::over(&open, &taller, hip, &edge).height(at)
            }
            _ => None,
        }
    };
    let courses = ((over.unwrap_or(0.6) + 1.) / COURSE).ceil() as u8;
    out.parts.push(Part {
        recipe: Recipe::Chimney(courses, true),
        low: None,
        cut: Cut::Keep,
        at: vec3(at.x, (top + 1) as f32 * STOREY, at.y),
        turn,
        level: top as u8 + 1,
    });
}
