//! What bots see of work: the places to gather, their own skills, and the belt.
//! Kinds, skills and tools go by their names, never by a place in a list.
use super::{ItemId, view::shown};
use crate::sim::{Actor, Balance, Fighter, Play, Refusal, Skill, Snapshot, Sort, items::BELT};
use glam::Vec2;
use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error, ser::SerializeMap};
use std::collections::BTreeMap;

/// Something that can be worked, as whoever looks at it sees it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Spot {
    pub kind: Kind,
    #[serde(with = "super::point")]
    pub at: Vec2,
    pub distance: f32,
    pub radius: f32,
    /// There is something to take. If not, it comes back with time.
    pub ripe: bool,
    pub skill: Craft,
    /// The level it needs.
    pub level: u8,
    /// None: bare hands.
    pub tool: Option<Tool>,
    /// Whether I have the level and the tool.
    pub can: bool,
}

/// A name on the wire for something that the simulation numbers.
macro_rules! named {
    ($name:ident, $inner:ty, $what:literal, $write:expr, $read:expr) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub struct $name(pub $inner);
        impl Serialize for $name {
            fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
                s.serialize_str($write(self.0))
            }
        }
        impl<'a> Deserialize<'a> for $name {
            fn deserialize<D: Deserializer<'a>>(d: D) -> Result<Self, D::Error> {
                let name = String::deserialize(d)?;
                let found: Option<$inner> = $read(&name);
                (found.map(Self)).ok_or_else(|| D::Error::custom(format!("no {} {name}", $what)))
            }
        }
    };
}
named!(Kind, Sort, "spot", |s: Sort| s.slug(), Sort::named);
named!(Craft, Skill, "skill", word, crafted);
named!(Tool, usize, "tool", |t: usize| BELT[t].0, |name: &str| {
    BELT.iter().position(|b| b.0 == name)
});

/// A skill as scripts write it.
pub fn word(skill: Skill) -> &'static str {
    const WORDS: [&str; 15] = [
        "health",
        "strength",
        "defense",
        "archery",
        "arcana",
        "devotion",
        "mining",
        "forestry",
        "foraging",
        "smithing",
        "fletching",
        "tailoring",
        "goldsmithing",
        "enchanting",
        "alchemy",
    ];
    WORDS[skill as usize]
}
fn crafted(name: &str) -> Option<Skill> {
    Skill::ALL.into_iter().find(|s| word(*s) == name)
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Grade {
    pub level: u8,
    /// The way to the next level, 0 to 1.
    pub share: f32,
}
impl Default for Grade {
    fn default() -> Self {
        Self {
            level: 1,
            share: 0.,
        }
    }
}
/// In the order of `Skill::ALL`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Practice([Grade; 15]);
impl Practice {
    pub(super) fn of(f: &Fighter, n: &Balance) -> Self {
        Self(Skill::ALL.map(|s| {
            let has = f.skills.experience(s);
            Grade {
                level: n.levels.of(has),
                share: n.levels.share(has),
            }
        }))
    }
    pub fn grade(&self, skill: Skill) -> Grade {
        self.0[skill as usize]
    }
}
impl Serialize for Practice {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_map(Skill::ALL.map(|k| (word(k), self.grade(k))))
    }
}
impl<'a> Deserialize<'a> for Practice {
    fn deserialize<D: Deserializer<'a>>(d: D) -> Result<Self, D::Error> {
        let mut all = Self::default();
        for (name, grade) in BTreeMap::<String, Grade>::deserialize(d)? {
            let skill = crafted(&name);
            let skill = skill.ok_or_else(|| D::Error::custom(format!("no skill {name}")))?;
            all.0[skill as usize] = grade;
        }
        Ok(all)
    }
}
/// The tools that hang on the belt, in the order of `items::BELT`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Belt([Option<ItemId>; 7]);
impl Belt {
    pub(super) fn of(f: &Fighter) -> Self {
        Self(f.gear.belt.map(|t| t.map(ItemId)))
    }
    pub fn has(&self, item: ItemId) -> bool {
        self.0.contains(&Some(item))
    }
}
impl Serialize for Belt {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut map = s.serialize_map(None)?;
        for (place, item) in BELT.iter().zip(&self.0) {
            if let Some(item) = item {
                map.serialize_entry(place.0, item)?;
            }
        }
        map.end()
    }
}
impl<'a> Deserialize<'a> for Belt {
    fn deserialize<D: Deserializer<'a>>(d: D) -> Result<Self, D::Error> {
        let mut all = Self::default();
        for (name, item) in BTreeMap::<String, ItemId>::deserialize(d)? {
            let place = BELT.iter().position(|b| b.0 == name);
            let place = place.ok_or_else(|| D::Error::custom(format!("no tool {name}")))?;
            all.0[place] = Some(item);
        }
        Ok(all)
    }
}

/// A tool of the belt in a sentence.
pub fn a_tool(place: usize) -> String {
    let name = BELT[place].0;
    let article = if name.starts_with('a') { "an" } else { "a" };
    format!("{article} {name}")
}
/// A refusal in plain words. None if the script finds out by itself what is missing.
pub(super) fn words(why: Refusal, n: &Balance) -> Option<String> {
    Some(match why {
        Refusal::Level(sort) => {
            let work = n.work(sort);
            format!("needs {} {}", work.skill.name(), work.level)
        }
        Refusal::Tool(sort) => format!("needs {}", a_tool(n.work(sort).tool?)),
        Refusal::PackFull => "the pack is full".into(),
        Refusal::BookFull => "the book is full".into(),
        _ => return None,
    })
}

/// A spot as anybody could see it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Seen {
    sort: Sort,
    at: Vec2,
    radius: f32,
    ripe: bool,
}
/// Half the width of a plant.
const PLANT: f32 = 0.4;

/// The trees and rocks of these ids, and the plants that lie near anybody.
pub(super) fn around(s: &Snapshot, play: &Play, ids: &[usize], near: f32) -> Vec<Seen> {
    let rooted = |id: &usize| {
        let a: &Actor = &s.actors[*id];
        let sort = play.land.sort(*id, a.kind)?;
        Some(Seen {
            sort,
            at: a.at,
            radius: sort.foot().unwrap_or(a.radius()),
            ripe: a.hp > 0.,
        })
    };
    let mut all: Vec<_> = ids.iter().filter_map(rooted).collect();
    let people = &s.actors[..play.fighters.len()];
    let watched = |at: Vec2| {
        (people.iter().map(|p| p.at))
            .chain(
                play.fighters
                    .iter()
                    .filter_map(|f| Some(f.ghost.as_ref()?.me.at)),
            )
            .any(|p| (p - at).abs().max_element() < near)
    };
    all.extend(
        (play.plants.iter())
            .filter(|p| watched(p.at))
            .map(|p| Seen {
                sort: p.sort,
                at: p.at,
                radius: PLANT,
                ripe: p.gone.is_none(),
            }),
    );
    all
}
/// What of it one character sees, the nearest first.
pub(super) fn seen(all: &[Seen], me: Vec2, f: &Fighter, n: &Balance) -> Vec<Spot> {
    let mut known: [Option<bool>; Sort::ALL.len()] = Default::default();
    let mut spots: Vec<_> = (all.iter())
        .filter(|s| shown(me, s.at))
        .map(|s| {
            let work = n.work(s.sort);
            let can = known[s.sort as usize].get_or_insert_with(|| f.means(s.sort, n).is_ok());
            Spot {
                kind: Kind(s.sort),
                at: s.at,
                distance: s.at.distance(me),
                radius: s.radius,
                ripe: s.ripe,
                skill: Craft(work.skill),
                level: work.level,
                tool: work.tool.map(Tool),
                can: *can,
            }
        })
        .collect();
    spots.sort_by(|a, b| a.distance.total_cmp(&b.distance));
    spots
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::items;
    #[test]
    fn everything_goes_by_its_name() {
        for skill in Skill::ALL {
            assert_eq!(word(skill), skill.name().to_lowercase());
        }
        let mut practice = Practice::default();
        practice.0[Skill::Mining as usize] = Grade {
            level: 7,
            share: 0.5,
        };
        let mut belt = Belt::default();
        belt.0[0] = items::index("I01").map(ItemId);
        let text = serde_json::to_value((practice, belt)).unwrap();
        assert_eq!(text[0]["mining"]["level"], 7);
        assert_eq!(text[1], serde_json::json!({ "axe": "I01" }));
        assert_eq!(
            serde_json::from_value::<(Practice, Belt)>(text).unwrap(),
            (practice, belt)
        );
        let spot = serde_json::json!({ "kind": "berry-bush", "at": { "x": 1., "y": 2. },
            "distance": 1., "radius": 0.5, "ripe": true, "skill": "foraging", "level": 12,
            "tool": null, "can": false });
        let read: Spot = serde_json::from_value(spot.clone()).unwrap();
        assert_eq!(read.kind.0, Sort::Berries);
        assert_eq!(serde_json::to_value(read).unwrap(), spot);
    }
}
