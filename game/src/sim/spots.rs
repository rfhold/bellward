//! Everything in the world that can be worked: trees, rocks and plants. Where they stand, and how
//! they come back. `work.rs` has the work itself.
use super::{Action, Actor, Body, Server, Snapshot, land::Land, play::Play};
use glam::Vec2;

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum Sort {
    Tree,
    Ancient,
    Boulder,
    Sandstone,
    Slate,
    Quartz,
    Greenstone,
    Basalt,
    Hemp,
    Flax,
    Heartleaf,
    Quickroot,
    Berries,
    Moss,
    Mussels,
    Reeds,
    Bush,
    DatePalm,
    Cactus,
    CoconutPalm,
    Shell,
    SeaMussels,
    Wheat,
    Hive,
    Mushrooms,
    SwampHerbs,
    Lichen,
    Nightshade,
}
impl Sort {
    pub const ALL: [Self; 28] = [
        Self::Tree,
        Self::Ancient,
        Self::Boulder,
        Self::Sandstone,
        Self::Slate,
        Self::Quartz,
        Self::Greenstone,
        Self::Basalt,
        Self::Hemp,
        Self::Flax,
        Self::Heartleaf,
        Self::Quickroot,
        Self::Berries,
        Self::Moss,
        Self::Mussels,
        Self::Reeds,
        Self::Bush,
        Self::DatePalm,
        Self::Cactus,
        Self::CoconutPalm,
        Self::Shell,
        Self::SeaMussels,
        Self::Wheat,
        Self::Hive,
        Self::Mushrooms,
        Self::SwampHerbs,
        Self::Lichen,
        Self::Nightshade,
    ];
    /// As the label says it. Rocks have the same name in the balance.
    pub fn name(self) -> &'static str {
        match self {
            Self::Tree => "Tree",
            Self::Ancient => "Ancient tree",
            Self::Boulder => "Boulder",
            Self::Sandstone => "Sandstone",
            Self::Slate => "Slate",
            Self::Quartz => "Quartz",
            Self::Greenstone => "Greenstone",
            Self::Basalt => "Basalt",
            Self::Hemp => "Hemp",
            Self::Flax => "Flax",
            Self::Heartleaf => "Heartleaf",
            Self::Quickroot => "Quickroot",
            Self::Berries => "Berry bush",
            Self::Moss => "Mossy stone",
            Self::Mussels => "Mussels",
            Self::Reeds => "Reeds",
            Self::Bush => "Bush",
            Self::DatePalm => "Date palm",
            Self::Cactus => "Cactus",
            Self::CoconutPalm => "Coconut palm",
            Self::Shell => "Shell",
            Self::SeaMussels => "Sea mussels",
            Self::Wheat => "Wheat",
            Self::Hive => "Hive",
            Self::Mushrooms => "Mushrooms",
            Self::SwampHerbs => "Swamp herbs",
            Self::Lichen => "Lichen",
            Self::Nightshade => "Nightshade",
        }
    }
    /// Its name in `world.txt`, in saved worlds, for scripts and as a folder of models.
    pub fn slug(self) -> &'static str {
        match self {
            Self::Tree => "tree",
            Self::Ancient => "ancient-tree",
            Self::Boulder => "boulder",
            Self::Sandstone => "sandstone",
            Self::Slate => "slate",
            Self::Quartz => "quartz",
            Self::Greenstone => "greenstone",
            Self::Basalt => "basalt",
            Self::Hemp => "hemp",
            Self::Flax => "flax",
            Self::Heartleaf => "heartleaf",
            Self::Quickroot => "quickroot",
            Self::Berries => "berry-bush",
            Self::Moss => "mossy-stone",
            Self::Mussels => "mussels",
            Self::Reeds => "reeds",
            Self::Bush => "bush",
            Self::DatePalm => "date-palm",
            Self::Cactus => "cactus",
            Self::CoconutPalm => "coconut-palm",
            Self::Shell => "shell",
            Self::SeaMussels => "sea-mussels",
            Self::Wheat => "wheat",
            Self::Hive => "hive",
            Self::Mushrooms => "mushrooms",
            Self::SwampHerbs => "swamp-herbs",
            Self::Lichen => "lichen",
            Self::Nightshade => "nightshade",
        }
    }
    pub fn named(slug: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.slug() == slug)
    }
    pub fn plant(self) -> bool {
        !self.rock() && !self.tree()
    }
    /// The body of one that stands in the way. Plants have none.
    pub(crate) fn body(self) -> Option<Body> {
        match self {
            _ if self.tree() => Some(Body::Post),
            _ if self.rock() => Some(Body::Rock),
            _ => None,
        }
    }
    pub fn rock(self) -> bool {
        matches!(
            self,
            Self::Boulder
                | Self::Sandstone
                | Self::Slate
                | Self::Quartz
                | Self::Greenstone
                | Self::Basalt
        )
    }
    /// Radius of the part on the ground that no body walks through, beyond that of an actor.
    pub fn foot(self) -> Option<f32> {
        match self {
            Self::Moss | Self::DatePalm | Self::CoconutPalm | Self::Lichen => Some(0.36),
            Self::Hive => Some(0.4),
            Self::Cactus => Some(0.19),
            Self::Ancient => Some(0.85),
            _ => None,
        }
    }
    pub fn tree(self) -> bool {
        matches!(self, Self::Tree | Self::Ancient)
    }
    /// The item that it always gives. Luck decides for a rock.
    pub fn gives(self) -> Option<&'static str> {
        Some(match self {
            Self::Tree => "U05",
            Self::Ancient => "Z01",
            Self::Hemp => "Z02",
            Self::Reeds => "Z03",
            Self::Bush => "Z04",
            Self::Heartleaf => "Z05",
            Self::Flax => "Z06",
            Self::Quickroot => "Z07",
            Self::Moss => "Z08",
            Self::Berries => "Z09",
            Self::Mussels => "Z10",
            Self::DatePalm => "Z44",
            Self::Cactus => "Z45",
            Self::CoconutPalm => "Z43",
            Self::Shell => "Z31",
            Self::SeaMussels => "T25",
            Self::Wheat => "Z38",
            Self::Hive => "Z40",
            Self::Mushrooms => "Z42",
            Self::SwampHerbs => "Z46",
            Self::Lichen => "Z47",
            Self::Nightshade => "Z48",
            _ => return None,
        })
    }
}

/// One of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Spot {
    /// A tree or a rock, by actor.
    Rooted(usize),
    /// In `Play::plants`.
    Plant(usize),
}
/// A plant picked in place. Its footprint, if any, stays after picking.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Plant {
    pub sort: Sort,
    pub at: Vec2,
    pub lift: f32,
    /// Share of the work that is done.
    pub done: f32,
    /// Seconds since it was picked.
    pub gone: Option<u32>,
}
impl Plant {
    pub(crate) fn new(sort: Sort, at: Vec2) -> Self {
        Self {
            sort,
            at,
            lift: crate::terrain::TERRAIN.rest(at, 0.2),
            done: 0.,
            gone: None,
        }
    }
}
/// How far everybody has to be from something that comes back, and graves.
pub const FAR: f32 = 15.;
const GRAVE: f32 = 3.;

impl Land {
    /// What an actor is as a spot. People are none.
    pub fn sort(&self, id: usize, kind: Body) -> Option<Sort> {
        let common = match kind {
            Body::Post => Sort::Tree,
            Body::Rock => Sort::Boulder,
            _ => return None,
        };
        Some(self.special.get(&id).copied().unwrap_or(common))
    }
}
impl Play {
    /// Sort and place of a spot.
    pub fn spot_at(&self, spot: Spot, actors: &[Actor]) -> Option<(Sort, Vec2)> {
        match spot {
            Spot::Rooted(id) => {
                let a = actors.get(id)?;
                Some((self.land.sort(id, a.kind)?, a.at))
            }
            Spot::Plant(i) => self.plants.get(i).map(|p| (p.sort, p.at)),
        }
    }
    /// Whether there is something to get.
    pub fn ripe(&self, spot: Spot, actors: &[Actor]) -> bool {
        match spot {
            Spot::Rooted(id) => actors.get(id).is_some_and(|a| a.kind.rooted() && a.hp > 0.),
            Spot::Plant(i) => self.plants.get(i).is_some_and(|p| p.gone.is_none()),
        }
    }
}
impl Play {
    /// As if somebody had done this share of the work, for scenes and tests.
    pub fn wear_down(&mut self, spot: Spot, share: f32, actors: &mut [Actor]) {
        match spot {
            Spot::Plant(i) => {
                let p = &mut self.plants[i];
                (p.done, p.gone) = (share % 1., (share >= 1.).then_some(0));
            }
            Spot::Rooted(id) => {
                let tool = match self.land.sort(id, actors[id].kind) {
                    Some(sort) if sort.tree() => Action::Axe,
                    _ => Action::Pick,
                };
                let n = self.balance.clone();
                self.land.hit(actors, id, tool, Vec2::X, share * 100., &n);
            }
        }
    }
}
impl Server {
    /// Once a second: what was felled, broken or picked is back after its time, if nobody is near.
    pub(super) fn grow_back(&mut self) {
        let s = &mut self.state;
        let Snapshot { actors, play, .. } = s;
        let play = play.as_mut().unwrap();
        let n = play.balance.clone();
        let count = play.fighters.len();
        // Animals do not keep anything from growing.
        let mut people = vec![];
        let all = play.fighters.iter().zip(actors.iter());
        for (f, a) in all.filter(|(f, _)| f.beast.is_none()) {
            people.extend(f.ghost.as_ref().map(|g| (g.me.at, g.me.lift)));
            if a.kind != Body::Gone {
                people.push((a.at, a.lift));
            }
        }
        let graves: Vec<Vec2> = play.graves.iter().map(|g| g.at).collect();
        let alone = |at: Vec2, lift: f32| {
            let below = crate::terrain::cave::below(at, lift);
            people
                .iter()
                .all(|&(p, y)| p.distance(at) >= FAR || below != crate::terrain::cave::below(p, y))
                && (below || graves.iter().all(|g| g.distance(at) >= GRAVE))
        };
        for p in &mut play.plants {
            let Some(gone) = &mut p.gone else { continue };
            *gone = gone.saturating_add(1);
            if *gone >= n.work(p.sort).back && alone(p.at, p.lift) {
                (p.done, p.gone) = (0., None);
            }
        }
        let mut back = vec![];
        play.land.damage.resize(actors.len(), Default::default());
        for (id, a) in actors.iter().enumerate().skip(count) {
            if a.hp > 0. || !a.kind.rooted() {
                continue;
            }
            let Some(sort) = play.land.sort(id, a.kind) else {
                continue;
            };
            let gone = &mut play.land.damage[id].gone;
            *gone = gone.saturating_add(1);
            if *gone >= n.work(sort).back && alone(a.at, a.lift) {
                back.push(id);
            }
        }
        self.regrow(&back);
    }
}
