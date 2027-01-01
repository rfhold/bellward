//! What the land is: river, sea, cliffs, bridges, docks, woods and fields, from `assets/world.txt`.
//! The rules, the drawing and the map all ask here, so they agree.
mod area;
pub mod cave;
mod habitat;
pub mod isle;
pub mod pit;
mod relief;
use crate::{
    build::land::wave,
    sim::{Beast, Sort},
};
pub use area::{Area, CRATER, FALLS, Footprint, LAVA, Model, TIDE, lava};
use glam::{Vec2, vec2};
pub use habitat::{Habitat, Haunt, Within};
pub use isle::Isle;
pub use pit::{PIECES, Pit};
pub use relief::Soil;
use std::sync::{LazyLock, OnceLock};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Span {
    Wood,
    Stone,
    Dock,
}
/// A bridge or a dock: flat boards or stones from `a` to `b`.
#[derive(Clone, Copy, Debug)]
pub struct Deck {
    pub span: Span,
    pub width: f32,
    pub a: Vec2,
    pub b: Vec2,
}
impl Deck {
    pub fn length(&self) -> f32 {
        self.a.distance(self.b)
    }
    /// Metres from `a` along the deck, and to the side of its middle line.
    pub fn along(&self, p: Vec2) -> Vec2 {
        let way = (self.b - self.a).normalize_or(Vec2::X);
        vec2((p - self.a).dot(way), way.perp_dot(p - self.a))
    }
    /// Height of the walking surface, `along` metres from `a`. Bridges rise in the middle, a dock
    /// stays level once it has left the bank.
    pub fn rise(&self, along: f32) -> f32 {
        let t = (along / self.length()).clamp(0., 1.);
        let ramp = |d: f32| (d / 2.2).clamp(0., 1.);
        match self.span {
            Span::Dock => 0.04 + 0.4 * ramp(along),
            Span::Wood => 0.04 + 0.85 * (std::f32::consts::PI * t).sin(),
            Span::Stone => 0.04 + 1.25 * (std::f32::consts::PI * t).sin(),
        }
    }
    pub fn height(&self, p: Vec2) -> Option<f32> {
        let at = self.along(p);
        ((0. ..=self.length()).contains(&at.x) && at.y.abs() <= self.width / 2.)
            .then(|| self.rise(at.x))
    }
}
#[derive(Clone, Debug)]
pub struct Cliff {
    pub height: f32,
    pub rim: Vec<Vec2>,
    bounds: [Vec2; 2],
}
impl Cliff {
    pub fn contains(&self, p: Vec2) -> bool {
        p.cmpge(self.bounds[0]).all() && p.cmple(self.bounds[1]).all() && within(&self.rim, p)
    }
    pub fn near(&self, p: Vec2, d: f32) -> bool {
        p.cmpge(self.bounds[0] - d).all()
            && p.cmple(self.bounds[1] + d).all()
            && to_rim(&self.rim, p) > -d
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Boat {
    pub at: Vec2,
    pub turn: f32,
    pub sail: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tree {
    Pine,
    Oak,
    /// A birch in autumn leaves.
    Gold,
    Fruit,
}
#[derive(Clone, Debug)]
pub struct Wood {
    pub share: f32,
    pub trees: Vec<Tree>,
    pub rim: Vec<Vec2>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Crop {
    Wheat,
    Green,
    Cabbage,
    Soil,
}
#[derive(Clone, Copy, Debug)]
pub struct Field {
    pub crop: Crop,
    pub at: Vec2,
    pub size: Vec2,
    pub turn: f32,
}
impl Field {
    /// Place in the field, its middle at 0. The rows run along x.
    pub fn local(&self, p: Vec2) -> Vec2 {
        Vec2::from_angle(self.turn.to_radians()).rotate(p - self.at)
    }
    /// Metres inside the field, less than zero outside.
    pub fn inside(&self, p: Vec2) -> f32 {
        (self.size / 2. - self.local(p).abs()).min_element()
    }
}
/// What open ground is made of where it is not plain turf.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Skin {
    Stony,
    Dry,
    Mossy,
}
#[derive(Clone, Copy, Debug)]
pub enum Site {
    Tomb,
    Caravan,
    Urn,
    SunRock,
    Local(usize, f32),
}
#[derive(Clone, Copy, Debug)]
pub struct Landmark {
    pub site: Site,
    pub at: Vec2,
    pub turn: f32,
    pub size: f32,
}
impl Landmark {
    pub fn radius(self) -> f32 {
        self.size
            * match self.site {
                Site::Tomb => 7.2,
                Site::Caravan => 3.4,
                Site::Urn => 0.7,
                Site::SunRock => 2.8,
                Site::Local(_, radius) => radius,
            }
    }
    /// How high it stands on a hill.
    pub fn foot(self) -> f32 {
        TERRAIN.rest(self.at, self.radius() * 0.6)
    }
    pub fn place(self, local: Vec2) -> Vec2 {
        self.at + Vec2::from_angle(-self.turn).rotate(local * self.size)
    }
}
/// Raised ground with a flat top that one walks up from every side.
#[derive(Clone, Copy, Debug)]
pub struct Hill {
    pub at: Vec2,
    /// Metres from the middle to where the top ends, and to where the ground is flat again.
    pub top: f32,
    pub foot: f32,
    pub height: f32,
}
impl Hill {
    /// Its rim wanders in and out by less than this.
    const STRAY: f32 = 3.;
    fn covers(&self, p: Vec2) -> bool {
        p.distance_squared(self.at) < (self.foot + Self::STRAY).powi(2)
    }
}
pub struct Terrain {
    pub low: Vec2,
    pub high: Vec2,
    pub grove: [Vec2; 2],
    pub landmarks: Vec<Landmark>,
    /// The same in the caves, and the lamps there.
    pub buried: Vec<Landmark>,
    pub lamps: Vec<Vec2>,
    pub models: Vec<Model>,
    pub districts: Vec<(Area, Vec<Vec2>)>,
    pub trails: Vec<(f32, Vec<Vec2>)>,
    pub hills: Vec<Hill>,
    pub pit: Option<Pit>,
    pub isle: Option<Isle>,
    /// Furrows of a large claw: where it came down and where it let go.
    pub claws: Vec<[Vec2; 2]>,
    /// Tongues of lava that cool: half width and middle line. One can walk over them.
    pub cooling: Vec<(f32, Vec<Vec2>)>,
    pub pools: Vec<Vec<Vec2>>,
    pub coast: Vec<Vec2>,
    still: Vec<bool>,
    relief: relief::Relief,
    posts: OnceLock<Vec<(Vec2, f32)>>,
    /// Middle line of the river with its half width.
    pub river: Vec<(Vec2, f32)>,
    pub sea: Vec<Vec2>,
    pub cliffs: Vec<Cliff>,
    pub decks: Vec<Deck>,
    pub boats: Vec<Boat>,
    pub woods: Vec<Wood>,
    pub fields: Vec<Field>,
    /// Fruit trees in rows.
    pub orchard: Vec<Vec2>,
    /// Lamps on posts. The village has its own.
    pub lanterns: Vec<Vec2>,
    /// Light from fires that have a model of their own.
    pub fires: Vec<Vec2>,
    /// Low fences, each a line of posts.
    pub fences: Vec<Vec<Vec2>>,
    /// Seats with the turn of their front, in degrees.
    pub benches: Vec<(Vec2, f32)>,
    pub scarecrows: Vec<Vec2>,
    /// Rings of rune stones: name, middle and turn. See `sim::teleport`.
    pub circles: Vec<(String, Vec2, f32)>,
    /// Animals: kind, how many, and where they stay.
    pub herds: Vec<(Beast, usize, Vec2, f32, f32)>,
    /// Where one can wade through the river: middle, reach and the way the water runs there.
    pub fords: Vec<(Vec2, f32, Vec2)>,
    /// Round pieces of other ground: middle and radius.
    pub skins: Vec<(Skin, Vec2, f32)>,
    /// The homes of herds, which change the land around them.
    pub habitats: Vec<Habitat>,
    /// Rocks, ancient trees and plants to work at. Common trees and boulders grow by themselves.
    pub spots: Vec<(Sort, Vec2)>,
    pub(crate) clearings: Vec<Vec2>,
    pub below: Vec<(Sort, Vec2)>,
    /// The river without its small bends: a place and the metres from the source.
    flow: Vec<(Vec2, f32)>,
    /// Metres from the shore, more than zero in the water. See `shore`.
    shore: Vec<f32>,
    size: (usize, usize),
}
/// Cells of the shore map per metre, how far it reaches past the bounds, and what counts as far.
const FINE: f32 = 2.;
/// No river is wider than twice this at a ford.
const BANK_TO_BANK: f32 = 11.;
const ROOM: f32 = 24.;
const FAR: f32 = 12.;

/// A round line through the points, about one point a metre.
pub fn curve(points: &[Vec2], closed: bool) -> Vec<Vec2> {
    let n = points.len() as i32;
    let get = |i: i32| {
        let i = if closed {
            i.rem_euclid(n)
        } else {
            i.clamp(0, n - 1)
        };
        points[i as usize]
    };
    let mut out = vec![];
    for i in 0..if closed { n } else { n - 1 } {
        let [a, b, c, d] = [-1, 0, 1, 2].map(|k| get(i + k));
        let steps = b.distance(c).ceil().max(1.);
        for k in 0..steps as usize {
            let t = k as f32 / steps;
            out.push(
                (2. * b
                    + (c - a) * t
                    + (2. * a - 5. * b + 4. * c - d) * t * t
                    + (3. * b - a - 3. * c + d) * t * t * t)
                    / 2.,
            );
        }
    }
    if !closed {
        out.push(get(n - 1));
    }
    out
}
/// Is the place inside the outline?
fn trees(names: &str) -> Option<Vec<Tree>> {
    let named = |t| match t {
        "pine" => Some(Tree::Pine),
        "oak" => Some(Tree::Oak),
        "gold" => Some(Tree::Gold),
        _ => None,
    };
    names.split(',').map(named).collect()
}
pub fn within(rim: &[Vec2], p: Vec2) -> bool {
    let mut inside = false;
    for (i, a) in rim.iter().enumerate() {
        let b = rim[(i + 1) % rim.len()];
        if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x {
            inside = !inside;
        }
    }
    inside
}
pub(crate) fn to_segment(p: Vec2, a: Vec2, b: Vec2) -> (f32, f32) {
    let t = ((p - a).dot(b - a) / a.distance_squared(b).max(1e-6)).clamp(0., 1.);
    (p.distance(a.lerp(b, t)), t)
}
/// Metres to the outline, more than zero inside.
pub fn to_rim(rim: &[Vec2], p: Vec2) -> f32 {
    let far = (0..rim.len())
        .map(|i| to_segment(p, rim[i], rim[(i + 1) % rim.len()]).0)
        .fold(f32::MAX, f32::min);
    if within(rim, p) { far } else { -far }
}
/// Bends a line like something that grew.
fn stray(line: Vec<Vec2>, by: f32) -> Vec<Vec2> {
    let shift = |p: Vec2, salt| wave(p * 0.14, salt) + 0.5 * wave(p * 0.4, salt + 2);
    line.into_iter()
        .map(|p| p + by * vec2(shift(p, 41), shift(p, 42)))
        .collect()
}

impl Terrain {
    fn parse(text: &str) -> Result<Self, String> {
        let mut out = Self {
            low: Vec2::ZERO,
            high: Vec2::ZERO,
            grove: [Vec2::ZERO; 2],
            landmarks: vec![],
            buried: vec![],
            lamps: vec![],
            models: vec![],
            districts: vec![],
            trails: vec![],
            hills: vec![],
            pit: None,
            isle: None,
            claws: vec![],
            cooling: vec![],
            pools: vec![],
            coast: vec![],
            still: vec![],
            relief: relief::Relief::default(),
            posts: OnceLock::new(),
            river: vec![],
            sea: vec![],
            cliffs: vec![],
            decks: vec![],
            boats: vec![],
            woods: vec![],
            fields: vec![],
            orchard: vec![],
            lanterns: vec![],
            fires: vec![],
            fences: vec![],
            benches: vec![],
            scarecrows: vec![],
            circles: vec![],
            herds: vec![],
            fords: vec![],
            skins: vec![],
            habitats: vec![],
            spots: vec![],
            clearings: vec![],
            below: vec![],
            flow: vec![],
            shore: vec![],
            size: (0, 0),
        };
        let rows = text.lines().map(|l| l.split('#').next().unwrap().trim());
        for row in rows.filter(|l| !l.is_empty()) {
            out.read(row).ok_or(format!("bad row: {row}"))?;
        }
        out.bake();
        out.bake_sky();
        out.relief = relief::Relief::bake(&out);
        Ok(out)
    }
    fn read(&mut self, row: &str) -> Option<()> {
        let words: Vec<&str> = row.split_whitespace().collect();
        let number = |i: usize| words.get(i)?.parse::<f32>().ok();
        let place = |t: &str| {
            let (x, z) = t.split_once(',')?;
            Some(vec2(x.parse().ok()?, z.parse().ok()?))
        };
        let places = |from: usize| -> Option<Vec<Vec2>> {
            words.get(from..)?.iter().map(|t| place(t)).collect()
        };
        match words[0] {
            "bounds" => {
                [self.low, self.high] = places(1)?.try_into().ok()?;
                if self.grove[0] == self.grove[1] {
                    self.grove = [self.low, self.high];
                }
            }
            "coast" => self.coast.extend(places(1)?),
            "pool" => self.pools.push(stray(curve(&places(1)?, true), 0.62)),
            "area" => self.districts.push((
                Area::ALL
                    .into_iter()
                    .find(|a| Some(&a.key()) == words.get(1))?,
                curve(&places(2)?, true),
            )),
            "trail" => self.trails.push((number(1)?, curve(&places(2)?, false))),
            "hill" => {
                let (at, top, foot, height) =
                    (place(words.get(1)?)?, number(2)?, number(3)?, number(4)?);
                if top < 0. || foot <= top || height <= 0. {
                    return None;
                }
                self.hills.push(Hill {
                    at,
                    top,
                    foot,
                    height,
                });
            }
            "pit" => {
                let rows = words.get(2..)?.iter().map(|w| w.parse().ok());
                let rows = rows.collect::<Option<Vec<f32>>>()?;
                self.pit = Some(Pit::new(place(words.get(1)?)?, &rows)?);
            }
            "sky" => {
                let [low, high] = places(1)?.try_into().ok()?;
                self.isle = Some(Isle::new(low, high));
            }
            "spot" => {
                let name = words.get(1)?.to_string();
                self.isle.as_mut()?.spots.push((name, *places(2)?.first()?));
            }
            "station" => {
                let row = (words.get(1)?.to_string(), place(words.get(2)?)?, number(3)?);
                self.isle.as_mut()?.stations.push(row);
            }
            "brook" => {
                let line = isle::flows(&places(2)?);
                self.isle.as_mut()?.waters.push((number(1)?, line));
            }
            "lump" => {
                let lump = (*places(3)?.first()?, number(1)?, number(2)?);
                self.isle.as_mut()?.lumps.push(lump);
            }
            "piece" => self.isle.as_mut()?.piece(words.get(1)?, &places(2)?),
            "way" => {
                let half = number(2)?;
                self.isle.as_mut()?.bridge(words[1], half, &places(3)?)?;
            }
            "claw" => self.claws.push(places(1)?.try_into().ok()?),
            "cooling" => self.cooling.push((number(1)?, places(2)?)),
            "model" => {
                let name = *words.get(1)?;
                let color = *words.get(4)?;
                if self.models.iter().any(|m| m.name == name) {
                    return None;
                }
                self.models.push(Model {
                    name: name.into(),
                    radius: number(2)?,
                    height: number(3)?,
                    color: if color == "-" {
                        None
                    } else {
                        Some(u32::from_str_radix(color, 16).ok()?)
                    },
                    feet: vec![],
                });
            }
            "box" | "post" => {
                let name = *words.get(1)?;
                let m = self.models.iter_mut().find(|m| m.name == name)?;
                let (a, low, high) = (place(words.get(2)?)?, number(4)?, number(5)?);
                if high <= low {
                    return None;
                }
                m.feet.push(if words[0] == "box" {
                    Footprint::Box(a, place(words.get(3)?)?, low, high)
                } else {
                    Footprint::Post(a, number(3)?, low, high)
                });
            }
            "landmark" | "buried" => {
                let all = if words[0] == "buried" {
                    &mut self.buried
                } else {
                    &mut self.landmarks
                };
                all.push(Landmark {
                    site: match *words.get(1)? {
                        "tomb" => Site::Tomb,
                        "caravan" => Site::Caravan,
                        "urn" => Site::Urn,
                        "sun-rock" => Site::SunRock,
                        name => {
                            let i = self.models.iter().position(|m| m.name == name)?;
                            Site::Local(i, self.models[i].radius)
                        }
                    },
                    at: place(words.get(2)?)?,
                    turn: number(3)?.to_radians(),
                    size: number(4)?,
                })
            }
            "source" => {
                let mut line = stray(curve(&places(2)?, false), 0.85);
                line.pop()?;
                let width = number(1)? * 0.5;
                self.river.splice(..0, line.into_iter().map(|p| (p, width)));
            }
            "river" => {
                let (from, to) = (number(1)?, number(2)?);
                let line = stray(curve(&places(3)?, false), 1.2);
                let last = (line.len() - 1) as f32;
                self.river = line
                    .into_iter()
                    .enumerate()
                    .map(|(i, p)| {
                        let wide = from + (to - from) * i as f32 / last;
                        (p, wide / 2. * (1. + 0.14 * wave(p * 0.11, 7)))
                    })
                    .collect();
            }
            "sea" => self.sea = stray(curve(&places(1)?, true), 1.4),
            "cliff" => {
                let rim = stray(curve(&places(2)?, true), 1.);
                let bounds = [
                    rim.iter().copied().reduce(Vec2::min)?,
                    rim.iter().copied().reduce(Vec2::max)?,
                ];
                self.cliffs.push(Cliff {
                    height: number(1)?,
                    rim,
                    bounds,
                });
            }
            "bridge" | "dock" => {
                let dock = words[0] == "dock";
                let span = match words[1] {
                    _ if dock => Span::Dock,
                    "wood" => Span::Wood,
                    "stone" => Span::Stone,
                    _ => return None,
                };
                let first = if dock { 1 } else { 2 };
                let [a, b] = places(first + 1)?.try_into().ok()?;
                let width = number(first)?;
                self.decks.push(Deck { span, width, a, b });
            }
            "boat" => self.boats.push(Boat {
                at: place(words.get(1)?)?,
                turn: number(2)?,
                sail: words.get(3) == Some(&"sail"),
            }),
            "herd" => self.herds.push((
                Beast::named(words.get(1)?)?,
                number(2)? as usize,
                place(words.get(3)?)?,
                number(4)?,
                match &words[5..] {
                    [] => 0.,
                    ["below"] => cave::FLOOR,
                    _ => return None,
                },
            )),
            "wood" => self.woods.push(Wood {
                share: number(1)?,
                trees: trees(words.get(2)?)?,
                rim: places(3)?,
            }),
            "field" => self.fields.push(Field {
                crop: match words[1] {
                    "wheat" => Crop::Wheat,
                    "green" => Crop::Green,
                    "cabbage" => Crop::Cabbage,
                    "soil" => Crop::Soil,
                    _ => return None,
                },
                at: place(words.get(2)?)?,
                size: vec2(number(3)?, number(4)?),
                turn: number(5)?,
            }),
            "orchard" => {
                let (at, n) = (place(words.get(1)?)?, vec2(number(2)?, number(3)?));
                let turn = Vec2::from_angle(-number(4)?.to_radians());
                for i in 0..n.x as i32 {
                    for j in 0..n.y as i32 {
                        let p = (vec2(i as f32, j as f32) - (n - 1.) / 2.) * 4.2;
                        self.orchard.push(at + turn.rotate(p));
                    }
                }
            }
            "lantern" => self.lanterns.extend(places(1)?),
            "lamps" => self.lamps.extend(places(1)?),
            "glow" => self.fires.extend(places(1)?),
            "ford" => self
                .fords
                .push((place(words.get(1)?)?, number(2)?, Vec2::ZERO)),
            "clearing" => self.clearings.extend(places(1)?),
            "fence" => self.fences.push(places(1)?),
            "bench" => self.benches.push((place(words.get(1)?)?, number(2)?)),
            "ground" => self.skins.push((
                match words[1] {
                    "stony" => Skin::Stony,
                    "dry" => Skin::Dry,
                    "mossy" => Skin::Mossy,
                    _ => return None,
                },
                place(words.get(2)?)?,
                number(3)?,
            )),
            "habitat" => self.habitats.push(Habitat {
                haunt: Haunt::named(words.get(1)?)?,
                at: place(words.get(2)?)?,
                radius: number(3)?,
                trees: words.get(4).map_or(Some(vec![]), |t| trees(t))?,
            }),
            "scarecrow" => self.scarecrows.extend(places(1)?),
            "circle" => {
                self.circles
                    .push((words.get(1)?.to_string(), place(words.get(2)?)?, number(3)?))
            }
            "spots" | "below" => {
                let sort = Sort::named(words.get(1)?)?;
                let all = if words[0] == "below" {
                    &mut self.below
                } else {
                    &mut self.spots
                };
                all.extend(places(2)?.into_iter().map(|p| (sort, p)));
            }
            _ => return None,
        }
        Some(())
    }
    fn bake(&mut self) {
        let mut along = 0.;
        let middle = |i: usize| {
            let near = &self.river[i.saturating_sub(9)..(i + 10).min(self.river.len())];
            near.iter().map(|r| r.0).sum::<Vec2>() / near.len() as f32
        };
        for i in (0..self.river.len()).step_by(3) {
            let p = middle(i);
            along += self.flow.last().map_or(0., |l| l.0.distance(p));
            self.flow.push((p, along));
        }
        for (at, _, run) in &mut self.fords {
            let far = |p: &(Vec2, f32)| p.0.distance_squared(*at);
            let near = (self.flow.iter().enumerate()).min_by(|a, b| far(a.1).total_cmp(&far(b.1)));
            let i = near.map_or(0, |n| n.0);
            let (a, b) = (i.saturating_sub(1), (i + 1).min(self.flow.len() - 1));
            *run = (self.flow[b].0 - self.flow[a].0).normalize_or(Vec2::Y);
        }
        let n = ((self.high - self.low + 2. * ROOM) * FINE).ceil();
        self.size = (n.x as usize + 1, n.y as usize + 1);
        self.shore = vec![-FAR; self.size.0 * self.size.1];
        let from = self.low - ROOM;
        let mut stamp = |low: Vec2, high: Vec2, of: &dyn Fn(Vec2) -> f32| {
            let a = ((low - FAR - from) * FINE).floor().max(Vec2::ZERO);
            let b = ((high + FAR - from) * FINE).ceil().max(Vec2::ZERO);
            for z in a.y as usize..(b.y as usize).min(self.size.1) {
                for x in a.x as usize..(b.x as usize).min(self.size.0) {
                    let p = from + vec2(x as f32, z as f32) / FINE;
                    let old = &mut self.shore[z * self.size.0 + x];
                    *old = old.max(of(p).min(FAR));
                }
            }
        };
        for w in self.river.windows(2) {
            let [(a, r), (b, s)] = [w[0], w[1]];
            stamp(a.min(b), a.max(b), &|p| {
                let (d, t) = to_segment(p, a, b);
                r + (s - r) * t - d
            });
        }
        self.still = vec![false; self.shore.len()];
        if !self.coast.is_empty() {
            let map = relief::outline(&self.coast, from, self.size, 1. / FINE, FAR);
            for (i, (old, v)) in self.shore.iter_mut().zip(map).enumerate() {
                // The old port has its own shore down to the line of the two docks.
                let p = from + vec2((i % self.size.0) as f32, (i / self.size.0) as f32) / FINE;
                let port = if self.sea.is_empty() {
                    0.
                } else {
                    (50. - p.distance(vec2(102., 80.))).clamp(0., FAR)
                };
                *old = old.max(-v - port);
            }
        }
        for (k, rim) in std::iter::once(&self.sea).chain(&self.pools).enumerate() {
            if rim.is_empty() {
                continue;
            }
            let low = rim.iter().copied().reduce(Vec2::min).unwrap();
            let high = rim.iter().copied().reduce(Vec2::max).unwrap();
            let a = ((low - FAR - from) * FINE)
                .floor()
                .max(Vec2::ZERO)
                .as_uvec2();
            let b = ((high + FAR - from) * FINE)
                .ceil()
                .max(Vec2::ZERO)
                .as_uvec2();
            let (w, h) = ((b.x - a.x + 1) as usize, (b.y - a.y + 1) as usize);
            let map = relief::outline(rim, from + a.as_vec2() / FINE, (w, h), 1. / FINE, FAR);
            for (j, row) in map
                .chunks_exact(w)
                .take(self.size.1.saturating_sub(a.y as usize))
                .enumerate()
            {
                let offset = (j + a.y as usize) * self.size.0 + a.x as usize;
                for (i, &v) in row
                    .iter()
                    .take(self.size.0.saturating_sub(a.x as usize))
                    .enumerate()
                {
                    if v > self.shore[offset + i] {
                        self.shore[offset + i] = v;
                        self.still[offset + i] = k != 0;
                    }
                }
            }
        }
    }
    /// The edge of the island in the sky takes the place of the shore there.
    fn bake_sky(&mut self) {
        let Some(isle) = &self.isle else { return };
        let from = self.low - ROOM;
        let a = ((isle.low - from) * FINE).floor().max(Vec2::ZERO);
        let b = ((isle.high - from) * FINE).ceil().max(Vec2::ZERO);
        for z in a.y as usize..=(b.y as usize).min(self.size.1 - 1) {
            for x in a.x as usize..=(b.x as usize).min(self.size.0 - 1) {
                let p = from + vec2(x as f32, z as f32) / FINE;
                self.shore[z * self.size.0 + x] = isle.edge(p).clamp(-FAR, FAR);
            }
        }
    }
    /// How much a hill raises the ground here. Dunes are too low to matter to anybody.
    pub fn hill(&self, p: Vec2) -> f32 {
        if self.hills.iter().any(|h| h.covers(p)) || self.pit.as_ref().is_some_and(|b| b.covers(p))
        {
            self.soil(p).height
        } else {
            0.
        }
    }
    /// The highest that a hill gets near here.
    pub fn summit(&self, p: Vec2, reach: f32) -> f32 {
        let hills = (self.hills.iter()).filter(|h| h.at.distance(p) < h.foot + reach);
        let pit = (self.pit.iter()).filter(|b| b.near(p, reach));
        hills
            .map(|h| h.height)
            .chain(pit.map(Pit::highest))
            .fold(0., f32::max)
    }
    /// Where the foot of something this wide stands on a hill: at the lowest ground below it, so
    /// that the slope covers its upper side and nothing hangs in the air.
    pub fn rest(&self, p: Vec2, round: f32) -> f32 {
        let here = self.hill(p);
        if here == 0. {
            return 0.;
        }
        (0..8)
            .map(|i| Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_4) * round)
            .map(|d| self.hill(p + d))
            .fold(here, f32::min)
    }
    /// Height over the ground, for a hill lifts whoever stands on it. There are none in the caves.
    pub fn over(&self, p: Vec2, lift: f32) -> f32 {
        if lift < -0.2 {
            return lift;
        }
        // Whoever stands on a wall of the pit is as high as the land behind it.
        let cap = self.pit.as_ref().and_then(|b| b.cap(p));
        lift - (cap.filter(|h| lift > h - 0.6)).unwrap_or_else(|| self.hill(p))
    }
    /// The height at another place that is as far over the ground.
    pub fn follow(&self, from: Vec2, lift: f32, to: Vec2) -> f32 {
        if lift < -0.2 {
            lift
        } else {
            self.over(from, lift) + self.hill(to)
        }
    }
    pub fn soil(&self, p: Vec2) -> Soil {
        self.relief.at(p)
    }
    pub fn trail(&self, p: Vec2) -> f32 {
        self.relief.path(p)
    }
    /// Metres from the shore of the river or the sea, more than zero in the water, up to 12.
    pub fn shore(&self, p: Vec2) -> f32 {
        let q = (p - self.low + ROOM) * FINE;
        if q.min_element() < 0. || q.x + 1. >= self.size.0 as f32 || q.y + 1. >= self.size.1 as f32
        {
            return if self.coast.is_empty() { -FAR } else { FAR };
        }
        let cell = q.as_ivec2();
        let f = q - cell.as_vec2();
        let i = cell.y as usize * self.size.0 + cell.x as usize;
        let row = |i: usize| self.shore[i] + (self.shore[i + 1] - self.shore[i]) * f.x;
        let (a, b) = (row(i), row(i + self.size.0));
        a + (b - a) * f.y
    }
    /// Depth of the river and the sea. `sim::land::depth` adds the pond.
    pub fn depth(&self, p: Vec2) -> f32 {
        if self.sky(p) {
            return 0.;
        }
        (self.sounding(p) * 0.8).clamp(0., 2.)
    }
    /// How much of a ford is here: 1 in its middle, 0 in the deep river.
    pub fn shoal(&self, p: Vec2) -> f32 {
        let far = |&(at, r, run): &(Vec2, f32, Vec2)| {
            let along = (p - at).dot(run).abs();
            let beyond = (p.distance(at) - BANK_TO_BANK).max(0.);
            (1.4 - 0.7 * (along + beyond) / r).clamp(0., 1.)
        };
        self.fords.iter().map(far).fold(0., f32::max)
    }
    /// The way to the shore as far as the bed goes down on it. It stays low in a ford.
    pub fn sounding(&self, p: Vec2) -> f32 {
        let shore = self.shore(p);
        let shoal = if shore > 0.4 { self.shoal(p) } else { 0. };
        shore + (shore.min(0.4) - shore) * shoal
    }
    pub fn by_pool(&self, p: Vec2) -> bool {
        let q = ((p - self.low + ROOM) * FINE).round().as_uvec2();
        q.x < self.size.0 as u32
            && q.y < self.size.1 as u32
            && self.still[q.y as usize * self.size.0 + q.x as usize]
    }
    /// How much of the water at or near this place is sea: 0 in a river or pool, 1 in the sea.
    pub fn salt(&self, p: Vec2) -> f32 {
        if self.by_pool(p) || self.sky(p) {
            return 0.;
        }
        if !self.coast.is_empty() && p.distance_squared(vec2(94., 80.)) > 42. * 42. {
            return if self.ocean(p) > -12. { 1. } else { 0. };
        }
        let river = self.river.windows(2).map(|w| {
            let (d, t) = to_segment(p, w[0].0, w[1].0);
            w[0].1 + (w[1].1 - w[0].1) * t - d
        });
        let more = to_rim(&self.sea, p) - river.fold(f32::MIN, f32::max);
        let t = ((more + 4.) / 9.).clamp(0., 1.);
        t * t * (3. - 2. * t)
    }
    /// Place in the river: metres from the source, and to the right of its middle.
    pub fn stream(&self, p: Vec2) -> Vec2 {
        let last = self.flow.len().saturating_sub(2);
        let legs = self.flow.windows(2).enumerate().map(|(i, w)| {
            let [(a, from), (b, _)] = [w[0], w[1]];
            let long = a.distance(b);
            let way = (b - a) / long;
            let ahead = (p - a).dot(way).max(0.);
            // The river runs on into the sea.
            let ahead = if i == last { ahead } else { ahead.min(long) };
            let off = p - a - way * ahead;
            (off.length(), vec2(from + ahead, way.perp_dot(p - a)))
        });
        legs.min_by(|a, b| a.0.total_cmp(&b.0))
            .map_or(Vec2::ZERO, |l| l.1)
    }
    /// Small things of the land that a body should not walk through, with their radius: lamp
    /// posts, benches, scarecrows, mooring posts, mossy stones and the feet of ancient trees.
    pub fn posts(&self) -> Vec<(Vec2, f32)> {
        let mut out: Vec<_> = self.lanterns.iter().map(|p| (*p, 0.14)).collect();
        for (at, turn) in &self.benches {
            let side = Vec2::from_angle(-turn.to_radians());
            out.extend([-0.5, 0., 0.5].map(|x| (*at + side * x, 0.25)));
        }
        out.extend(self.scarecrows.iter().map(|p| (*p, 0.14)));
        out.extend(self.moorings().map(|p| (p, 0.13)));
        out.extend((self.spots.iter()).filter_map(|(sort, p)| Some((*p, sort.foot()?))));
        out
    }
    /// Metres to the nearest of `posts` or to a fence.
    pub fn clutter(&self, p: Vec2) -> f32 {
        let posts = self
            .posts
            .get_or_init(|| self.posts())
            .iter()
            .map(|(at, r)| at.distance(p) - r);
        let rails = self.fences.iter().flat_map(|f| f.windows(2));
        let rails = rails.map(|w| to_segment(p, w[0], w[1]).0);
        posts.chain(rails).fold(f32::MAX, f32::min)
    }
    /// The posts of docks that boats are tied to.
    pub fn moorings(&self) -> impl Iterator<Item = Vec2> + '_ {
        let docks = self.decks.iter().filter(|d| d.span == Span::Dock);
        docks.flat_map(|d| {
            let way = (d.b - d.a).normalize_or(Vec2::X);
            let long = d.length();
            [
                (long - 0.16, 1.),
                (long - 0.16, -1.),
                (long * 0.55, 1.),
                (long * 0.55, -1.),
            ]
            .map(|(x, side)| d.a + way * x + way.perp() * side * (d.width / 2. - 0.02))
        })
    }
    /// The bridge or dock over or under this place, with the height of its surface.
    pub fn deck(&self, p: Vec2) -> Option<(&Deck, f32)> {
        self.decks.iter().find_map(|d| Some((d, d.height(p)?)))
    }
    /// The cliff this place lies in.
    pub fn cliff(&self, p: Vec2) -> Option<&Cliff> {
        self.cliffs.iter().find(|c| c.contains(p))
    }
    pub fn field(&self, p: Vec2) -> Option<&Field> {
        self.fields.iter().find(|f| f.inside(p) > 0.)
    }
    /// The wood that says how many trees stand here, and which.
    pub fn wood(&self, p: Vec2) -> Option<&Wood> {
        if self.sky(p) {
            return None;
        }
        let area = self.flora(p);
        if area != Area::Road {
            return area.wood();
        }
        if self.soil(p).sand > 0.1 {
            return None;
        }
        self.woods.iter().rev().find(|w| within(&w.rim, p))
    }
}
/// The text of another land in place of the game's, for measurements. It counts only before
/// anybody asked for the land.
pub static OTHER: OnceLock<String> = OnceLock::new();
pub static TERRAIN: LazyLock<Terrain> = LazyLock::new(|| {
    let own = concat!(
        include_str!("../assets/world.txt"),
        "\n",
        include_str!("../assets/land/coast.txt"),
        "\n",
        include_str!("../assets/land/island.txt"),
        "\n",
        include_str!("../assets/land/desert.txt"),
        "\n",
        include_str!("../assets/land/beach.txt"),
        "\n",
        include_str!("../assets/land/meadows.txt"),
        "\n",
        include_str!("../assets/land/hills.txt"),
        "\n",
        include_str!("../assets/land/swamp.txt"),
        "\n",
        include_str!("../assets/land/tundra.txt"),
        "\n",
        include_str!("../assets/land/haunted.txt"),
        "\n",
        include_str!("../assets/land/waste.txt"),
        "\n",
        include_str!("../assets/land/caves.txt"),
        "\n",
        include_str!("../assets/land/herds.txt"),
        "\n",
        include_str!("../assets/land/wild.txt"),
        "\n",
        include_str!("../assets/land/towns.txt"),
        "\n",
        include_str!("../assets/land/bell.txt"),
        "\n",
        include_str!("../assets/land/road.txt"),
        "\n",
        include_str!("../assets/land/ring.txt"),
        "\n",
        include_str!("../assets/land/sandgate.txt"),
        "\n",
        include_str!("../assets/land/toll.txt"),
        "\n",
        include_str!("../assets/land/keep.txt"),
        "\n",
        include_str!("../assets/land/ember.txt"),
        "\n",
        include_str!("../assets/land/sunken.txt"),
        "\n",
        include_str!("../assets/land/millbrook.txt"),
        "\n",
        include_str!("../assets/land/stilltown.txt"),
        "\n",
        include_str!("../assets/land/trappers.txt"),
        "\n",
        include_str!("../assets/land/lantern.txt"),
        "\n",
        include_str!("../assets/land/north.txt"),
        "\n",
        include_str!("../assets/land/cove.txt"),
        "\n",
        include_str!("../assets/land/finds.txt"),
        "\n",
        include_str!("../assets/land/deep.txt"),
        "\n",
        include_str!("../assets/land/isle.txt"),
    );
    Terrain::parse(OTHER.get().map_or(own, String::as_str)).expect("assets/world.txt")
});

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_island_has_over_four_hundred_and_twenty_thousand_square_metres_of_dry_land() {
        let t = &*TERRAIN;
        let mut metres = [0u32; Area::ALL.len()];
        for z in t.low.y as i32..t.high.y as i32 {
            for x in t.low.x as i32..t.high.x as i32 {
                let p = vec2(x as f32, z as f32) + 0.5;
                if crate::sim::land::depth(p) == 0. {
                    metres[t.area(p) as usize] += 1;
                }
            }
        }
        let all = metres.iter().sum::<u32>();
        println!("{all} square metres, by district {metres:?}");
        assert!(all >= 420_000, "{metres:?}");
        assert!(metres.iter().all(|&n| n > 8_000));
    }

    #[test]
    fn the_river_reaches_the_sea_and_every_bridge_both_banks() {
        let t = &*TERRAIN;
        assert!(t.river.iter().all(|(p, _)| t.shore(*p) > 2.));
        assert!(t.shore(t.river.last().unwrap().0) > 5.);
        for d in &t.decks {
            let middle = d.a.lerp(d.b, 0.5);
            assert!(t.depth(middle) > 1., "no water under {d:?}");
            assert_eq!(t.depth(d.a), 0., "{d:?} starts in the water");
            assert_eq!(t.depth(d.b) == 0., d.span != Span::Dock, "{d:?}");
            assert!(t.deck(middle).unwrap().1 > 0.4);
        }
        assert!(t.boats.iter().all(|b| t.depth(b.at) > 0.9));
    }
    #[test]
    fn every_ford_can_be_waded_from_bank_to_bank() {
        let t = &*TERRAIN;
        assert!(t.fords.len() > 2);
        for &(at, reach, run) in &t.fords {
            let across = run.perp();
            for side in [-1., 1.] {
                let way = (0..60).map(|k| at + across * side * k as f32 * 0.25);
                let mut wet = way.clone().take_while(|p| t.shore(*p) > 0.);
                assert!(
                    wet.all(|p| t.depth(p) < 0.45),
                    "deep water in the ford {at}"
                );
                let bank = way.clone().find(|p| t.shore(*p) < -0.8);
                assert!(
                    bank.is_some_and(crate::sim::foot::walkable),
                    "no bank at the ford {at}"
                );
            }
            assert!(t.shoal(at + run * reach * 2.1) == 0.);
        }
    }
    #[test]
    fn land_is_land() {
        let t = &*TERRAIN;
        // The field for rule tests, and every building but the ones on the bank.
        for i in 0..42 {
            for j in 0..42 {
                assert_eq!(t.depth(vec2(i as f32, j as f32) - 21.), 0.);
            }
        }
        for f in &t.fields {
            assert_eq!(t.depth(f.at), 0.);
            assert!(t.cliff(f.at).is_none());
        }
        assert!(t.cliff(vec2(-145., -30.)).is_some());
        assert!(t.wood(vec2(-120., 70.)).unwrap().share > 0.7);
    }
}
