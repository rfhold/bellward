//! Furnaces, anvils, cauldrons, workbenches and rune tables, and where one stands to work at them.
//!
//! They are things in the building files. Moving such a line moves the station with everything
//! that belongs to it.
use super::{WORLD, foot, solid};
use crate::{
    build::{Recipe, TOWN, crafts::Craft, props::Kind},
    terrain::TERRAIN,
};
use glam::{Vec2, Vec3, Vec3Swizzles, vec2, vec3};
use std::sync::LazyLock;

/// Whoever is this near to a place to stand can work there.
pub const REACH: f32 = 1.3;

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum Station {
    Furnace,
    Anvil,
    Cauldron,
    Workbench,
    RuneTable,
    Stove,
    LogFire,
    Millstones,
}
impl Station {
    pub const ALL: [Station; 8] = [
        Station::Furnace,
        Station::Anvil,
        Station::Cauldron,
        Station::Workbench,
        Station::RuneTable,
        Station::Stove,
        Station::LogFire,
        Station::Millstones,
    ];
    pub fn recipes(self) -> Self {
        if self == Self::LogFire {
            Self::Stove
        } else {
            self
        }
    }
    /// As in `assets/balance.txt` and on the screen.
    pub fn name(self) -> &'static str {
        match self {
            Station::Furnace => "Furnace",
            Station::Anvil => "Anvil",
            Station::Cauldron => "Cauldron",
            Station::Workbench => "Workbench",
            Station::Stove => "Stove",
            Station::LogFire => "Log fire",
            Station::Millstones => "Millstones",
            Station::RuneTable => "Rune table",
        }
    }
    /// As in saves, scripts and building files.
    pub fn slug(self) -> &'static str {
        match self {
            Station::Furnace => "furnace",
            Station::Anvil => "anvil",
            Station::Cauldron => "cauldron",
            Station::Workbench => "workbench",
            Station::Stove => "stove",
            Station::LogFire => "log-fire",
            Station::Millstones => "millstones",
            Station::RuneTable => "rune-table",
        }
    }
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.name() == name)
    }
    pub fn of(kind: Kind) -> Option<Self> {
        Some(match kind {
            Kind::Hearth => Station::Stove,
            Kind::Campfire => Station::LogFire,
            Kind::Craft(Craft::Millstones) => Station::Millstones,
            Kind::Anvil => Station::Anvil,
            Kind::Craft(Craft::Furnace) => Station::Furnace,
            Kind::Craft(Craft::Cauldron) => Station::Cauldron,
            Kind::Craft(Craft::Workbench) => Station::Workbench,
            Kind::Craft(Craft::RuneTable) => Station::RuneTable,
            _ => return None,
        })
    }
    /// Where the piece in work lies. The front of a station is toward +z.
    fn work(self) -> Vec3 {
        match self {
            Station::Furnace => vec3(0., 0.16, 2.72),
            Station::Stove => vec3(0., 0.53, 0.94),
            Station::LogFire => vec3(0., 0.45, 0.),
            Station::Millstones => vec3(0., 0.86, 0.),
            Station::Anvil => vec3(0., 0.79, 0.),
            Station::Cauldron => vec3(0., 0.79, 0.),
            Station::Workbench => vec3(0., 0.9, 0.2),
            Station::RuneTable => vec3(0., 0.892, 0.),
        }
    }
    /// Metres that somebody walks further for a place that comes first in `sides`. In front of a
    /// furnace one hides the metal.
    pub(super) fn fussy(self) -> f32 {
        if self == Station::Furnace { 0.8 } else { 0.2 }
    }
    /// Places for the feet, the best first.
    fn sides(self) -> &'static [Vec2] {
        const FURNACE: [Vec2; 3] = [vec2(0.86, 2.72), vec2(-0.86, 2.72), vec2(0., 3.42)];
        const STOVE: [Vec2; 9] = [
            vec2(0., 1.85),
            vec2(0.55, 1.85),
            vec2(-0.55, 1.85),
            vec2(0., 2.1),
            vec2(0.7, 2.1),
            vec2(-0.7, 2.1),
            vec2(0., 1.5),
            vec2(0.5, 1.5),
            vec2(-0.5, 1.5),
        ];
        const MILL: [Vec2; 8] = [
            vec2(0., 1.3),
            vec2(1.3, 0.),
            vec2(-1.3, 0.),
            vec2(0., -1.3),
            vec2(0.7, 1.25),
            vec2(-0.7, 1.25),
            vec2(1.35, 0.6),
            vec2(-1.35, 0.6),
        ];
        const ANVIL: [Vec2; 4] = [
            vec2(0., 0.66),
            vec2(0., -0.66),
            vec2(0.92, 0.),
            vec2(-0.92, 0.),
        ];
        const CAULDRON: [Vec2; 4] = [
            vec2(0., 0.95),
            vec2(0.95, 0.),
            vec2(-0.95, 0.),
            vec2(0., -0.95),
        ];
        const WORKBENCH: [Vec2; 3] = [vec2(0., 0.78), vec2(0.62, 0.78), vec2(-0.62, 0.78)];
        match self {
            Station::Furnace => &FURNACE,
            Station::Anvil => &ANVIL,
            Station::Stove => &STOVE,
            Station::Millstones | Station::LogFire => &MILL,
            Station::Cauldron | Station::RuneTable => &CAULDRON,
            Station::Workbench => &WORKBENCH,
        }
    }
}

/// One station in the world.
#[derive(Clone, Debug)]
pub struct Bench {
    pub station: Station,
    /// Its building, as an index of `TOWN` or `SKY`, and the storey.
    pub house: usize,
    pub level: u8,
    /// Grid point of the thing itself, on its floor.
    pub at: Vec3,
    /// Radians, anticlockwise as seen from above.
    pub turn: f32,
    /// Where the piece in work lies.
    pub work: Vec3,
    /// Where one gets on foot and has room, the best first.
    pub stands: Vec<Vec2>,
}
impl Bench {
    fn new(station: Station, (house, level): (usize, u8), at: Vec3, turn: f32) -> Self {
        let mut bench = Self {
            station,
            house,
            level,
            at,
            turn,
            work: Vec3::ZERO,
            stands: vec![],
        };
        bench.work = bench.to_world(station.work());
        let free = |p: &Vec2| {
            let ground = WORLD.stand(*p, at.y);
            (ground - at.y).abs() < 0.3
                && WORLD.room(*p, ground)
                && foot::reached(*p, foot::storey_at(*p, ground))
        };
        let places = station.sides().iter();
        let places = places.map(|s| bench.to_world(vec3(s.x, 0., s.y)).xz());
        bench.stands = places.filter(free).collect();
        bench
    }
    /// From metres off the thing, with its front toward +z, to the world.
    pub fn to_world(&self, p: Vec3) -> Vec3 {
        let flat = Vec2::from_angle(-self.turn).rotate(p.xz());
        self.at + vec3(flat.x, p.y, flat.y)
    }
    /// The nearest place to stand and how far it is.
    pub fn nearest(&self, p: Vec2) -> Option<(Vec2, f32)> {
        let all = self.stands.iter().map(|s| (*s, s.distance(p)));
        all.min_by(|a, b| a.1.total_cmp(&b.1))
    }
    /// Can one who stands here work at it?
    pub fn within_reach(&self, p: Vec2, lift: f32) -> bool {
        let near = |s: &Vec2| {
            s.distance(p) < REACH && solid::reaches(Some(&WORLD), p, lift, *s, self.at.y)
        };
        self.stands.iter().any(near)
    }
}

/// The `house` of a station that stands in the open on the island in the sky.
pub const SKY: usize = usize::MAX;

/// All of the River road, in the order of the building files, then those of `assets/land/isle.txt`.
pub static BENCHES: LazyLock<Vec<Bench>> = LazyLock::new(|| {
    let mut all = vec![];
    for (house, place) in TOWN.iter().enumerate() {
        for part in &place.house.parts {
            let Recipe::Prop(kind) = part.recipe else {
                continue;
            };
            let Some(station) = Station::of(kind) else {
                continue;
            };
            let at = place.site.to_world(part.at.xz());
            let at = vec3(at.x, part.at.y, at.y);
            let turn = place.site.turn.to_radians() + part.turn;
            let bench = Bench::new(station, (house, part.level), at, turn);
            // Some domestic hearths have furniture across their fronts.
            if station != Station::Stove || !bench.stands.is_empty() {
                all.push(bench);
            }
        }
    }
    for (slug, at, turn) in TERRAIN.isle.iter().flat_map(|i| &i.stations) {
        let station = Station::ALL.into_iter().find(|s| s.slug() == slug);
        let station = station.unwrap_or_else(|| panic!("no station is called {slug}"));
        let at = vec3(at.x, WORLD.stand(*at, 0.), at.y);
        all.push(Bench::new(station, (SKY, 0), at, turn.to_radians()));
    }
    all
});

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_station_stands_twice_and_can_be_reached() {
        for b in BENCHES.iter() {
            let label = TOWN.get(b.house).map_or("island", |h| &h.label);
            println!(
                "{:10} {label:9} storey {} at {:.1} work {:.1} stands {:.1?}",
                b.station.name(),
                b.level,
                b.at,
                b.work,
                b.stands
            );
            assert!(!b.stands.is_empty(), "{:?} in {label}", b.station);
            for s in &b.stands {
                assert!(b.within_reach(*s, b.at.y), "{:?} in {label}", b.station);
            }
        }
        for station in Station::ALL {
            let of = BENCHES.iter().filter(|b| b.station == station);
            let mut houses: Vec<usize> = of.map(|b| b.house).collect();
            houses.dedup();
            assert!(houses.len() >= 2, "{station:?}");
            assert_eq!(Station::named(station.name()), Some(station));
        }
    }
}
