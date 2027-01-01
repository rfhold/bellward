//! The buildings of the world, from the text files in `assets/buildings/`.
use super::{
    CELL, STOREY, grounds,
    land::{Cover, Patch, doors},
    material::Wear,
    plan::{Edge, Plan, Point, Site, Storey, border},
    resolve::{House, Part, resolve},
};
use glam::{Vec2, Vec3, Vec3Swizzles, vec2};
use std::{
    cell::Cell,
    sync::{LazyLock, OnceLock},
};

macro_rules! plans {
    ($($name:literal),* $(,)?) => {
        [$(($name, include_str!(concat!("../../assets/buildings/", $name, ".txt")))),*]
    };
}
pub static PLANS: &[(&str, &str)] = &plans![
    "inn",
    "cottage",
    "tower",
    "townhouse",
    "smithy",
    "market",
    "square",
    "cabin",
    "barn",
    "fieldbarn",
    "stilts",
    "castle",
    "castle-gate",
    "castle-north",
    "castle-south",
    "castle-yard",
    "headframe",
    "smelter",
    "minerow",
    "abbey",
    "sawmill",
    "lodge",
    "hut",
    "treehouse",
    "watermill",
    "stilltown",
    "herbhouse",
    "ferryhouse",
    "reedhouse",
    "windmill",
    "farmhouse",
    "longbarn",
    "granary",
    "guildhall",
    "warehouse",
    "stonerow",
    "timberrow",
    "fishhouse",
    "boathouse",
    "netshed",
    "beacon",
    "bell-kitchen",
    "bell-craft",
    "bell-trade",
    "bell-runes",
    "green",
    "stable",
    "mansion",
    "samples",
    "covers",
    "noble",
    "paths",
];

pub struct Place {
    /// Empty for the ground: all paving, and the paths between the buildings.
    pub name: &'static str,
    /// What paths in town.txt call it. The name of the plan, if the row gives no other.
    pub label: String,
    pub site: Site,
    pub house: House,
    /// Everything that covers the ground. Only the place without a name has them.
    pub patches: Vec<Patch>,
    middle: Vec2,
    pub reach: f32,
    /// Height of all storeys with room for a roof, in metres.
    pub tall: f32,
}
pub fn plan(name: &str) -> Result<Plan, String> {
    let text = PLANS
        .iter()
        .find(|p| p.0 == name)
        .ok_or(format!("no plan {name}"))?;
    Plan::parse(text.1).map_err(|e| format!("{name}, {e}"))
}
impl Place {
    /// `middle` is where the middle of the plan goes, so a turn keeps a building on its plot.
    fn new(name: &'static str, plan: Plan, middle: Vec2, turn: f32) -> Self {
        let mut site = Site {
            plan,
            at: Vec2::ZERO,
            turn,
        };
        // Outlines of the floors, and the walls, some of which stand alone.
        let edges = |s: &Storey| -> Vec<Edge> {
            let floors = [&s.rooms, &s.decks, &s.fills].into_iter().flat_map(border);
            floors
                .map(|(e, _)| e)
                .chain(s.walls.keys().copied())
                .collect()
        };
        let place = |site: &Site, p: Point| site.to_world(vec2(p.0 as f32, p.1 as f32) * CELL);
        let all: Vec<Vec2> = site
            .plan
            .storeys
            .iter()
            .flat_map(edges)
            .flat_map(|e| [place(&site, e.0), place(&site, e.1)])
            .collect();
        let all = if all.is_empty() {
            let covers = site.plan.covers.iter().flat_map(|c| c.shape.points());
            covers.map(|p| site.to_world(*p)).collect()
        } else {
            all
        };
        let low = all.iter().copied().reduce(Vec2::min).unwrap_or_default();
        let high = all.iter().copied().reduce(Vec2::max).unwrap_or_default();
        site.at = middle - (low + high) / 2.;
        Self {
            name,
            label: name.to_string(),
            middle,
            reach: low.distance(high) / 2. + 3.,
            tall: STOREY * site.plan.storeys.len() as f32 + 6.,
            house: resolve(&site.plan),
            patches: vec![],
            site,
        }
    }
    /// The ground of all buildings and the paths between them, as one.
    fn ground(covers: Vec<Cover>, buildings: &[Place]) -> Self {
        let paths = Plan {
            covers,
            ..Plan::default()
        };
        let mut patches = grounds::patches(&paths, |p| p);
        let mut blocks = vec![];
        for b in buildings {
            let to = |p| b.site.to_world(p);
            let plan = b.site.plan.whole();
            patches.extend(grounds::patches(&plan, to));
            blocks.extend(grounds::blocks(&plan, &b.house.parts, to));
        }
        grounds::fade(&mut patches, &blocks);
        let bounds = patches.iter().map(|p| p.shape.bounds());
        let (low, high) = bounds
            .reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)))
            .unwrap_or_default();
        Self {
            name: "",
            label: String::new(),
            middle: (low + high) / 2.,
            reach: low.distance(high) / 2.,
            tall: 1.,
            house: House {
                parts: grounds::pave(&patches, &blocks),
                lamps: vec![],
                wear: Wear::Kept,
            },
            patches,
            site: Site {
                plan: paths,
                at: Vec2::ZERO,
                turn: 0.,
            },
        }
    }
    pub fn is_building(&self) -> bool {
        !self.name.is_empty()
    }
    pub fn middle(&self) -> Vec2 {
        self.middle
    }
    /// Radius of the circle by which it is drawn, from the space of each part's mesh in turn. Its
    /// rooms alone are not enough: a yard is wider than they are.
    pub fn drawn(&self, spaces: impl Iterator<Item = [Vec3; 2]>) -> f32 {
        let far = |(part, space): (&Part, [Vec3; 2])| {
            let size = space[0].abs().max(space[1].abs()).xz().length();
            self.site.to_world(part.at.xz()).distance(self.middle) + size
        };
        let parts = self.house.parts.iter().zip(spaces).map(far);
        parts.fold(self.reach, f32::max)
    }
    /// The corners of all it may cover on the ground.
    pub fn bounds(&self) -> (Vec2, Vec2) {
        let all = self.patches.iter().map(|p| p.shape.bounds());
        all.reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)))
            .unwrap_or((self.middle - self.reach, self.middle + self.reach))
    }
    /// Whether this is a flight of stairs that begins on a storey, or less than `by` metres from it.
    pub fn on_stairs(&self, p: Vec2, storey: usize, by: f32) -> bool {
        let p = self.site.to_plan(p);
        let flights = self.site.plan.storeys.get(storey).map(|s| &s.stairs);
        flights.into_iter().flatten().any(|s| {
            super::resolve::flight(s).0.iter().any(|c| {
                let low = vec2(c.0 as f32, c.1 as f32) * CELL;
                (p - p.clamp(low, low + CELL)).length() < by
            })
        })
    }
    /// Has this storey a floor at this place in the world?
    pub fn inside(&self, p: Vec2, storey: usize) -> bool {
        let p = self.site.to_plan(p) / CELL;
        let storey = self.site.plan.storeys.get(storey);
        storey.is_some_and(|s| super::plan::covers(&s.rooms, p))
    }
    /// Where a path starts: an outer door by its number from 1, or a place `@x,z` in the plan.
    fn way_in(&self, which: &str) -> Option<Vec<Vec2>> {
        let world = |p: Vec2| self.site.to_world(p);
        if let Some((x, z)) = which.strip_prefix('@').and_then(|t| t.split_once(',')) {
            return Some(vec![world(vec2(x.parse().ok()?, z.parse().ok()?) * CELL)]);
        }
        let n: usize = if which.is_empty() {
            1
        } else {
            which.strip_prefix(':')?.parse().ok()?
        };
        let doors = doors(self.site.plan.storeys.first()?);
        let (p, n, _) = doors.get(n.checked_sub(1)?)?;
        Some(vec![world(*p + *n * 0.5), world(*p + *n * 1.9)])
    }
}
/// A plan that stands nowhere, put on empty land for a picture: a row as in town.txt, and its wear.
/// Only the capture tool sets it, before anything looks at `TOWN`.
pub static GUEST: OnceLock<(String, Wear)> = OnceLock::new();
pub static TOWN: LazyLock<Vec<Place>> = LazyLock::new(|| {
    let mut text = include_str!("../../assets/buildings/town.txt").to_string();
    if let Some((row, _)) = GUEST.get() {
        text += row;
    }
    layout(&text).expect("assets/buildings/town.txt")
});
/// Buildings first, then the ground they stand on.
fn layout(text: &str) -> Result<Vec<Place>, String> {
    let rows = text.lines().map(|l| l.split('#').next().unwrap().trim());
    let mut out: Vec<Place> = vec![];
    let mut paths = vec![];
    for row in rows.filter(|l| !l.is_empty()) {
        let bad = || format!("bad row: {row}");
        let words: Vec<&str> = row.split_whitespace().collect();
        let place = |t: &str| -> Result<Vec2, String> {
            let (x, z) = t.split_once(',').ok_or_else(bad)?;
            Ok(vec2(
                x.parse().map_err(|_| bad())?,
                z.parse().map_err(|_| bad())?,
            ))
        };
        let first = Cell::new(true);
        let places = |t: &str| -> Result<Vec<Vec2>, String> {
            let first = first.replace(false);
            if let Ok(p) = place(t) {
                return Ok(vec![p]);
            }
            let end = t.find([':', '@']).unwrap_or(t.len());
            let building = out.iter().find(|b| b.label == t[..end]);
            let way = building.and_then(|b| b.way_in(&t[end..]));
            let mut way = way.ok_or(format!("{t} is no place, in {row}"))?;
            // A path leaves the first door and arrives at the others.
            if !first {
                way.reverse();
            }
            Ok(way)
        };
        if let Some(cover) = Cover::read(words[0], &words[1..], &places) {
            paths.push(cover.map_err(|e| format!("{e}, in {row}"))?);
            continue;
        }
        let [name, at, turn] = words[..] else {
            return Err(bad());
        };
        let (label, name) = name.split_once('=').unwrap_or((name, name));
        let name = PLANS.iter().find(|p| p.0 == name).ok_or_else(bad)?.0;
        let turn = turn.parse().map_err(|_| bad())?;
        let mut what = plan(name)?;
        if let Some((_, wear)) = GUEST.get().filter(|_| label == "guest") {
            what.wear = *wear;
        }
        let mut new = Place::new(name, what, place(at)?, turn);
        new.label = label.to_string();
        out.push(new);
    }
    let ground = Place::ground(paths, &out);
    out.push(ground);
    Ok(out)
}
