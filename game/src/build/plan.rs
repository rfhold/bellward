//! What stands where. A plan is also what a player's house would be saved as: an edit changes one
//! cell, one wall, one opening or one prop. Plans in `assets/buildings/` use the text form below.
//!
//! ```text
//! storey                            starts the next storey, from the ground up
//!  room plank field 0,0 6,0 6,4 0,4 floor, wall material, then the outline in grid points
//!  room plank hewn/field:2 ...      timber on a stone foot of two courses
//!  fill rough 0,4 1,4 1,9 0,9       walls round a solid inside that is no room: thick walls, a terrace
//!  wall hewn 3,0 3,4                walls inside
//!  none 0,4 6,4                     takes walls away again
//!  ruin field 6 2 0,0 5,0           a broken wall: courses left at its first and at its last point
//!  deck plank 2,4 5,4 5,5 2,5       a floor outside, with rails and posts where they are needed
//!  gap 2,4.5                        leaves the rail or the battlement out here
//!  rail 0,4 6,4                     a rail instead of battlements along this side of a flat roof
//!  hang                             no posts under this storey, something else holds it
//!  door 2.5,4                       an opening in the middle of a wall edge: door, open, pass, arch,
//!                                   window, dark, slit, lancet, tall, hollow; also gate at a grid point
//!  stairs plank 1,1 e               first cell, then the way up; takes two cells
//!  roof slate hip                   covering, `flat` or `none`; `hip` slopes the ends too, `skirt`
//!                                   is a low ledge of roof round a narrower storey above;
//!                                   `flat slab` names the floor of a flat roof
//!  gable hewn                       material of the pointed ends
//!  cover straw 6,1                  another covering for the wing of the roof over this cell
//!  brow 2.5,4                       the eave swings up over this place of a wall
//!  lean 1.6                         a wing that leans on a taller wall rises no more metres than this, and
//!                                   ends in front of that wall under a weather board
//!  window-lit 0.5,4                 also -dim, -dark, -shut and -cold, for window, lancet and tall;
//!                                   without one of them the place decides
//!  flue brick                       chimneys over this storey: field, pots, brick, plain, forge, noble
//!  wear snowy                       the whole building: mossy, snowy, sandy, burnt or ruined
//!  lair dracula                     these animals go through all rooms at the ground, and nobody is
//!                                   sheltered from them here; houses without it keep all of them out
//!  ground gravel                    at the foot of all outer walls; with points, only along that line;
//!                                   `water` lets walls stand on stones, and all posts reach the bed
//!  bed flowers stones 0,4.1 2,4.1 2,4.6 0,4.6   plants, what holds it, outline
//!  path flags 1.2 2.5,4.4 2.5,6     what it is made of, width in metres, points
//!  yard cobbles 0,4 6,4 6,8 0,8     the same as an area; `cobbles fitted` shows no soil in its joints
//!  table 2,1.5 90 0.8               a prop: place, turn in degrees, height in metres
//!  rug-red-star 2,3                cloth has a dye, and a rug a weave: diamonds, stripes, checks, braid,
//!                                   star, frames, zigzag or hide
//! ```
//! x runs to the right and z toward the viewer. Lines between points go straight or at 45 degrees.
use super::{
    CELL,
    land::{Cover, Soil},
    material::{self, Flue, Wear},
    props::Kind,
};
use crate::sim::beasts::Beast;
use glam::{IVec2, Vec2, ivec2, vec2};
use std::collections::{BTreeMap, BTreeSet};

pub type Point = (i32, i32);
/// Two neighbouring grid points, the lower one first.
pub type Edge = (Point, Point);
/// The eight ways from a grid point, clockwise from +x as seen from above.
pub const WAYS: [(i32, i32); 8] = [
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
    (-1, 0),
    (-1, -1),
    (0, -1),
    (1, -1),
];
pub fn way(i: usize) -> IVec2 {
    let (x, z) = WAYS[i % 8];
    ivec2(x, z)
}
pub fn step(p: Point, w: usize, n: i32) -> Point {
    let d = way(w) * n;
    (p.0 + d.x, p.1 + d.y)
}
pub fn edge(a: Point, w: usize) -> Edge {
    let b = step(a, w, 1);
    (a.min(b), a.max(b))
}

/// The covered quarters of a cell: north 1, east 2, south 4, west 8. A cut cell has two of them.
pub type Mask = u8;
pub const FULL: Mask = 15;
/// Centres of the quarters in sixths of a cell.
pub const QUARTERS: [(i32, i32); 4] = [(3, 1), (5, 3), (3, 5), (1, 3)];
/// Cells with their covered quarters and floor.
pub type Cells = BTreeMap<Point, (Mask, u8)>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Wall {
    pub material: u8,
    /// Another material for the lowest courses, and how many.
    pub foot: Option<(u8, u8)>,
    /// Of a broken wall: the courses left at both points of the edge.
    pub worn: Option<(u8, u8)>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Hole {
    Door,
    /// A door that stands open.
    Open,
    /// A wide opening with no door.
    Pass,
    Window(Light),
    Slit,
    Gate,
    /// A way through under pointed stones, with no door.
    Arch,
    /// A tall pointed window.
    Lancet(Light),
    /// The same, from knee to ceiling.
    Tall(Light),
    /// The same with its glass gone.
    Hollow,
}
/// What is behind a window.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Light {
    /// Chosen by its place, so that few windows of a house are bright.
    Any,
    Lit,
    /// A cloth before a small light.
    Dim,
    Dark,
    /// Behind closed shutters.
    Shut,
    /// A pale light that no fire gives.
    Cold,
}
impl Light {
    fn named(name: &str) -> Option<Self> {
        Some(match name {
            "lit" => Light::Lit,
            "dim" => Light::Dim,
            "dark" => Light::Dark,
            "shut" => Light::Shut,
            "cold" => Light::Cold,
            _ => return None,
        })
    }
}
impl Hole {
    /// What closes it, if it is a window.
    pub fn light(self) -> Option<Light> {
        match self {
            Hole::Window(l) | Hole::Lancet(l) | Hole::Tall(l) => Some(l),
            _ => None,
        }
    }
    pub fn with(self, light: Light) -> Self {
        match self {
            Hole::Window(_) => Hole::Window(light),
            Hole::Lancet(_) => Hole::Lancet(light),
            Hole::Tall(_) => Hole::Tall(light),
            other => other,
        }
    }
    fn named(name: &str) -> Option<Self> {
        if let Some((name, light)) = name.split_once('-') {
            let hole = Hole::named(name).filter(|h| h.light().is_some())?;
            return Some(hole.with(Light::named(light)?));
        }
        Some(match name {
            "door" => Hole::Door,
            "open" => Hole::Open,
            "pass" => Hole::Pass,
            "window" => Hole::Window(Light::Any),
            "dark" => Hole::Window(Light::Dark),
            "slit" => Hole::Slit,
            "gate" => Hole::Gate,
            "arch" => Hole::Arch,
            "lancet" => Hole::Lancet(Light::Any),
            "tall" => Hole::Tall(Light::Any),
            "hollow" => Hole::Hollow,
            _ => return None,
        })
    }
    /// Half the width, the bottom and the top.
    pub fn size(self) -> (f32, f32, f32) {
        match self {
            Hole::Door | Hole::Open => (0.6, 0., 2.5),
            Hole::Pass => (0.85, 0., 2.5),
            Hole::Window(_) => (0.6, 1., 2.),
            Hole::Slit => (0.16, 1., 2.5),
            Hole::Gate => (1.5, 0., 3.),
            Hole::Arch => (0.85, 0., 2.5),
            Hole::Lancet(_) | Hole::Hollow => (0.5, 1., 2.5),
            Hole::Tall(_) => (0.55, 0.5, 2.9),
        }
    }
    /// People walk through it.
    pub fn is_way(self) -> bool {
        self.size().1 == 0.
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Top {
    /// Covering in `material::COVERS`, and whether the ends slope too.
    Pitched(Option<u8>, bool),
    /// A floor with battlements, by its row in `material::FLOORS` if the plan names one.
    Flat(Option<u8>),
    /// A low slope all round, up to the walls of a narrower storey.
    Skirt(u8),
    None,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Prop {
    pub kind: Kind,
    /// In cells.
    pub at: Vec2,
    pub turn: f32,
    pub lift: f32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stairs {
    pub floor: u8,
    pub cell: Point,
    /// Index in `WAYS`: 0, 2, 4 or 6.
    pub way: usize,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Storey {
    pub rooms: Cells,
    pub decks: Cells,
    /// Solid parts between walls. Nobody gets in, so they are no rooms.
    pub fills: Cells,
    pub walls: BTreeMap<Edge, Wall>,
    /// Openings by place in half cells.
    pub holes: BTreeMap<Point, Hole>,
    /// Edges with no rail or battlement.
    pub gaps: BTreeSet<Edge>,
    /// Edges of a flat roof that get a rail.
    pub rails: BTreeSet<Edge>,
    pub stairs: Vec<Stairs>,
    pub props: Vec<Prop>,
    pub top: Top,
    pub gable: Option<u8>,
    /// Coverings of single wings, by a cell under them.
    pub covers: Vec<(Point, u8)>,
    /// Where the eave swings up, in cells.
    pub brows: Vec<Vec2>,
    /// How far a wing rises that leans on a taller wall, in metres. It ends in front of that wall.
    pub lean: Option<f32>,
    /// The kind of its chimneys, if the plan names one.
    pub flue: Option<Flue>,
    /// No posts hold this storey up.
    pub hangs: bool,
}
impl Default for Storey {
    fn default() -> Self {
        Self {
            rooms: default(),
            decks: default(),
            fills: default(),
            walls: default(),
            holes: default(),
            gaps: default(),
            rails: default(),
            stairs: vec![],
            props: vec![],
            top: Top::Pitched(None, false),
            gable: None,
            covers: vec![],
            brows: vec![],
            lean: None,
            flue: None,
            hangs: false,
        }
    }
}
fn default<T: Default>() -> T {
    T::default()
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plan {
    pub storeys: Vec<Storey>,
    /// Paths, yards and beds. In metres.
    pub covers: Vec<Cover>,
    /// What the ground is like along all outer walls, and along some of them.
    pub ground: Option<Soil>,
    pub along: BTreeMap<Edge, Soil>,
    pub wear: Wear,
    /// The animals that live in it. Its walls shelter nobody from them.
    pub lair: Vec<Beast>,
}
/// A building in the world: any place, any turn.
#[derive(Clone, Debug)]
pub struct Site {
    pub plan: Plan,
    /// Where grid point 0,0 lies, in metres.
    pub at: Vec2,
    /// Degrees, anticlockwise as seen from above.
    pub turn: f32,
}
impl Site {
    pub fn to_world(&self, p: Vec2) -> Vec2 {
        Vec2::from_angle(-self.turn.to_radians()).rotate(p) + self.at
    }
    /// A way in the world, as a way in the plan.
    pub fn turned(&self, way: Vec2) -> Vec2 {
        Vec2::from_angle(self.turn.to_radians()).rotate(way)
    }
    pub fn to_plan(&self, p: Vec2) -> Vec2 {
        Vec2::from_angle(self.turn.to_radians()).rotate(p - self.at)
    }
}

/// Is a place, in cells, on one of these cells?
pub fn covers(cells: &Cells, p: Vec2) -> bool {
    let cell = p.floor();
    let Some(&(mask, _)) = cells.get(&(cell.x as i32, cell.y as i32)) else {
        return false;
    };
    mask & quarter(p - cell) != 0
}
/// Which quarter a place within a cell is in.
fn quarter(f: Vec2) -> Mask {
    match (f.x > f.y, f.x + f.y < 1.) {
        (true, true) => 1,
        (true, false) => 2,
        (false, false) => 4,
        (false, true) => 8,
    }
}
/// The cells an outline covers.
pub fn fill(outline: &[Point], floor: u8) -> Cells {
    let low = outline
        .iter()
        .fold((i32::MAX, i32::MAX), |a, p| (a.0.min(p.0), a.1.min(p.1)));
    let high = outline
        .iter()
        .fold((i32::MIN, i32::MIN), |a, p| (a.0.max(p.0), a.1.max(p.1)));
    let mut out = Cells::new();
    for x in low.0..high.0 {
        for z in low.1..high.1 {
            let mut mask = 0;
            for (q, (u, v)) in QUARTERS.into_iter().enumerate() {
                let (px, pz) = (x * 6 + u, z * 6 + v);
                let mut inside = false;
                for (i, a) in outline.iter().enumerate() {
                    let b = outline[(i + 1) % outline.len()];
                    let (a, b) = ((a.0 * 6, a.1 * 6), (b.0 * 6, b.1 * 6));
                    if (a.1 > pz) != (b.1 > pz) {
                        let at = a.0 as f32
                            + (b.0 - a.0) as f32 * (pz - a.1) as f32 / (b.1 - a.1) as f32;
                        inside ^= (px as f32) < at;
                    }
                }
                mask |= u8::from(inside) << q;
            }
            if mask != 0 {
                out.insert((x, z), (mask, floor));
            }
        }
    }
    out
}
/// The edges along a line through grid points.
fn line(points: &[Point], closed: bool) -> Result<Vec<Edge>, String> {
    let mut out = vec![];
    let n = points.len();
    for i in 0..n - usize::from(!closed) {
        let (a, b) = (points[i], points[(i + 1) % n]);
        let d = ivec2(b.0 - a.0, b.1 - a.1);
        let long = d.abs().max_element();
        if long == 0 || !(d.x == 0 || d.y == 0 || d.x.abs() == d.y.abs()) {
            return Err(format!("{a:?} to {b:?} is neither straight nor 45 degrees"));
        }
        let w = (0..8).find(|&w| way(w) * long == d).unwrap();
        out.extend((0..long).map(|k| edge(step(a, w, k), w)));
    }
    Ok(out)
}

impl Plan {
    /// The same plan with its solid parts among the rooms, for what is built from it.
    pub fn whole(&self) -> Plan {
        let mut out = self.clone();
        for s in &mut out.storeys {
            for (p, (mask, floor)) in std::mem::take(&mut s.fills) {
                s.rooms.entry(p).or_insert((0, floor)).0 |= mask;
            }
        }
        out
    }
    pub fn parse(text: &str) -> Result<Plan, String> {
        let mut plan = Plan::default();
        for (n, row) in text.lines().enumerate() {
            let row = row.split('#').next().unwrap().trim();
            if !row.is_empty() {
                plan.line(row).map_err(|e| format!("line {}: {e}", n + 1))?;
            }
        }
        Ok(plan)
    }
    fn line(&mut self, row: &str) -> Result<(), String> {
        let mut words = row.split_whitespace();
        let word = words.next().unwrap();
        if word == "storey" {
            self.storeys.push(Storey::default());
            return Ok(());
        }
        let rest: Vec<&str> = words.collect();
        if let Some(cover) = Cover::read(word, &rest, &|t| {
            let cells = t
                .split_once(',')
                .and_then(|(x, z)| Some(vec2(x.parse().ok()?, z.parse().ok()?)));
            cells
                .map(|p| vec![p * CELL])
                .ok_or(format!("{t} is not a place"))
        }) {
            self.covers.push(cover?);
            return Ok(());
        }
        if word == "wear" {
            let name = rest.first().copied().unwrap_or_default();
            self.wear = Wear::named(name).ok_or(format!("no wear {name}"))?;
            return Ok(());
        }
        if word == "lair" {
            for name in rest {
                self.lair
                    .push(Beast::named(name).ok_or(format!("no animal {name}"))?);
            }
            return Ok(());
        }
        // The ground belongs to the whole plan, so it may come before the first storey.
        let mut none = Storey::default();
        let s = match self.storeys.last_mut() {
            Some(s) => s,
            None if word == "ground" => &mut none,
            None => return Err("no storey yet".into()),
        };
        let place = |t: &str| -> Result<Vec2, String> {
            let (x, z) = t.split_once(',').ok_or(format!("{t} is not a place"))?;
            Ok(vec2(
                x.parse().map_err(|_| format!("{t} is not a place"))?,
                z.parse().map_err(|_| format!("{t} is not a place"))?,
            ))
        };
        let points = |from: usize| -> Result<Vec<Point>, String> {
            rest[from.min(rest.len())..]
                .iter()
                .map(|t| {
                    let p = place(t)?;
                    (p == p.round())
                        .then_some((p.x as i32, p.y as i32))
                        .ok_or(format!("{t} is not a grid point"))
                })
                .collect()
        };
        let get = |i: usize| rest.get(i).copied().ok_or(format!("{word} needs more"));
        let floor = |t: &str| material::floor(t).ok_or(format!("no floor {t}"));
        let wall = |t: &str| -> Result<Wall, String> {
            let (name, foot) = t.split_once('/').map_or((t, None), |(a, b)| (a, Some(b)));
            let find = |t: &str| material::wall(t).ok_or(format!("no material {t}"));
            let foot = foot
                .map(|f| {
                    let (name, courses) = f.split_once(':').unwrap_or((f, "2"));
                    let courses = courses.parse().map_err(|_| format!("bad foot {f}"))?;
                    Ok::<_, String>((find(name)?, courses))
                })
                .transpose()?;
            Ok(Wall {
                material: find(name)?,
                foot,
                worn: None,
            })
        };
        match word {
            "room" => {
                let outline = points(2)?;
                let w = wall(get(1)?)?;
                s.rooms.extend(fill(&outline, floor(get(0)?)?));
                for e in line(&outline, true)? {
                    // A wall that is already there serves both rooms.
                    s.walls.entry(e).or_insert(w);
                }
            }
            "fill" => {
                let outline = points(1)?;
                let w = wall(get(0)?)?;
                s.fills.extend(fill(&outline, floor("fill")?));
                for e in line(&outline, true)? {
                    s.walls.entry(e).or_insert(w);
                }
            }
            "deck" => {
                // Two decks of one kind may share a cell that a slanted edge cuts.
                for (p, (mask, kind)) in fill(&points(1)?, floor(get(0)?)?) {
                    let there = s.decks.get(&p).filter(|c| c.1 == kind);
                    let mask = mask | there.map_or(0, |c| c.0);
                    s.decks.insert(p, (mask, kind));
                }
            }
            "wall" => {
                let w = wall(get(0)?)?;
                for e in line(&points(1)?, false)? {
                    s.walls.insert(e, w);
                }
            }
            "ruin" => {
                let w = wall(get(0)?)?;
                let left = |i: usize| -> Result<f32, String> {
                    get(i)?
                        .parse()
                        .map_err(|_| "a ruin needs two heights".into())
                };
                let (from, to) = (left(1)?, left(2)?);
                let points = points(3)?;
                let edges = line(&points, false)?;
                let n = edges.len() as f32;
                let mut at = points[0];
                for (i, e) in edges.into_iter().enumerate() {
                    let high = |i: usize| (from + (to - from) * i as f32 / n).round() as u8;
                    let (a, b) = (high(i), high(i + 1));
                    let ahead = e.0 == at;
                    at = if ahead { e.1 } else { e.0 };
                    let worn = Some(if ahead { (a, b) } else { (b, a) });
                    s.walls.insert(e, Wall { worn, ..w });
                }
            }
            "hang" => s.hangs = true,
            "none" => {
                for e in line(&points(0)?, false)? {
                    s.walls.remove(&e);
                }
            }
            "ground" => {
                let soil = match get(0)? {
                    "water" => Soil::Water,
                    name => Soil::named(name)?,
                };
                if rest.len() == 1 {
                    self.ground = Some(soil);
                } else {
                    self.along
                        .extend(line(&points(1)?, false)?.into_iter().map(|e| (e, soil)));
                }
            }
            "gap" => {
                for t in &rest {
                    let p = place(t)?;
                    s.gaps.extend(edges_at(p));
                }
            }
            "rail" => s.rails.extend(line(&points(0)?, false)?),
            "stairs" => {
                let cell = points(1).or_else(|_| {
                    place(get(1)?).map(|p| vec![(p.x.floor() as i32, p.y.floor() as i32)])
                })?[0];
                let way = match get(2)? {
                    "e" => 0,
                    "s" => 2,
                    "w" => 4,
                    "n" => 6,
                    t => return Err(format!("no way {t}")),
                };
                let floor = floor(get(0)?)?;
                s.stairs.push(Stairs { floor, cell, way });
            }
            "roof" => {
                s.top = match get(0)? {
                    "flat" => Top::Flat(get(1).ok().map(floor).transpose()?),
                    "none" => Top::None,
                    t if get(1) == Ok("skirt") => {
                        Top::Skirt(material::cover(t).ok_or(format!("no roof {t}"))?)
                    }
                    "auto" => Top::Pitched(None, get(1) == Ok("hip")),
                    t => Top::Pitched(
                        Some(material::cover(t).ok_or(format!("no roof {t}"))?),
                        get(1) == Ok("hip"),
                    ),
                }
            }
            "cover" => {
                let of = material::cover(get(0)?).ok_or(format!("no roof {}", rest[0]))?;
                s.covers.extend(points(1)?.into_iter().map(|p| (p, of)));
            }
            "brow" => {
                for t in &rest {
                    s.brows.push(place(t)?);
                }
            }
            "lean" => s.lean = Some(get(0)?.parse().map_err(|_| "how high does it lean?")?),
            "flue" => s.flue = Some(Flue::named(get(0)?).ok_or(format!("no flue {}", rest[0]))?),
            "gable" => s.gable = Some(wall(get(0)?)?.material),
            _ => {
                if let Some(hole) = Hole::named(word) {
                    for t in &rest {
                        let p = place(t)?;
                        let mid = (p * 2.).round();
                        let known = if hole == Hole::Gate {
                            p == p.round()
                        } else {
                            edges_at(p).iter().any(|e| s.walls.contains_key(e))
                        };
                        if mid != p * 2. || !known {
                            return Err(format!("no wall for {word} {t}"));
                        }
                        s.holes.insert((mid.x as i32, mid.y as i32), hole);
                    }
                    return Ok(());
                }
                let kind = Kind::named(word).ok_or(format!("no such thing as {word}"))?;
                let number = |i: usize| {
                    rest.get(i).map_or(Ok(0.), |t| {
                        t.parse::<f32>().map_err(|_| format!("{t} is not a number"))
                    })
                };
                s.props.push(Prop {
                    kind,
                    at: place(get(0)?)?,
                    turn: number(1)?,
                    lift: number(2)?,
                });
            }
        }
        Ok(())
    }
}
/// The edges whose middle is here: one straight edge, or both diagonals of a cell.
pub fn edges_at(p: Vec2) -> Vec<Edge> {
    let f = p.floor();
    let c = (f.x as i32, f.y as i32);
    match (p.x != f.x, p.y != f.y) {
        (true, false) => vec![edge(c, 0)],
        (false, true) => vec![edge(c, 2)],
        (true, true) => vec![edge(c, 1), edge((c.0 + 1, c.1), 3)],
        _ => vec![],
    }
}
/// The edges round some cells, each with the way out.
pub fn border(cells: &Cells) -> Vec<(Edge, Vec2)> {
    let mut out = vec![];
    for (&(x, z), &(mask, _)) in cells {
        let sides = [
            (edge((x, z), 0), Vec2::NEG_Y),
            (edge((x + 1, z), 2), Vec2::X),
            (edge((x, z + 1), 0), Vec2::Y),
            (edge((x, z), 2), Vec2::NEG_X),
        ];
        for (q, (e, n)) in sides.into_iter().enumerate() {
            if mask & 1 << q != 0 && !covers(cells, middle(e) + n * 0.1) {
                out.push((e, n));
            }
        }
        // A cut cell has its slanted edge between a quarter that is there and one that is not.
        if mask != FULL {
            for (e, n, side) in [
                (edge((x, z), 1), vec2(1., -1.), 3),
                (edge((x + 1, z), 3), vec2(1., 1.), 6),
            ] {
                let n = n.normalize();
                match [mask & side == side, mask & !side & FULL == !side & FULL] {
                    [true, false] => out.push((e, -n)),
                    [false, true] => out.push((e, n)),
                    _ => {}
                }
            }
        }
    }
    out
}
/// The middle of an edge, in cells.
pub fn middle(e: Edge) -> Vec2 {
    let (a, b) = e;
    vec2((a.0 + b.0) as f32, (a.1 + b.1) as f32) / 2.
}
