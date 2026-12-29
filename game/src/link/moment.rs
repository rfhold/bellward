//! Everything in a world that has a place, as one moment: the land, the things on it, and each
//! body with its gear, its ghost and its grave. One file holds it, so no thing is lost or doubled.
//! Spells in flight are not kept. A body lies again as it lay, but one still falling loses its speed.
use super::{folk, goods::Ages, sheet};
use crate::sim::items::ItemIndex;
use crate::{
    bots::{Haunt, Runes, point},
    sim::{
        Actor, BENCHES, Beast, Bench, Body as Shape, DT, Fighter, Ghost, Grave, Numbers, Part,
        Plant as Spot, Server, Skill, Skills, Snapshot, Sort, Station, WORLD, beasts,
        bell::{Pupil, Step},
        foot,
        ghost::grave_place,
        items::{self, BELT, Gear, ITEMS, Loose, MAIN, OFF, PACK_SLOTS, Page, RINGS, Slot, Thing},
        land::{BREAKUP, Damage, Drop, depth_at},
        play::Play,
        rules::START_RUNES,
        start::{self, START},
        stay::clear,
        teleport::{self, CIRCLES},
    },
};
use glam::{Quat, Vec2, Vec3, Vec3Swizzles, vec3};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, HashMap};

/// Age in ticks of a grave and of a ghost that were there before: they do not appear anew, but
/// the player is told once more what happened.
const OLD: u32 = 3600;
const THERE: u32 = 60;
const WORN: [&str; 12] = [
    "main", "off", "ammo", "head", "chest", "legs", "feet", "hands", "cape", "ring", "necklace",
    "ring_2",
];

/// In which land places are meant. Files before form 4 have none: that was the small field.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Country {
    #[default]
    Field,
    RiverRoad,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Moment {
    #[serde(default)]
    pub country: Country,
    /// Trees and rocks that somebody has touched. The others stand as they grew.
    pub rooted: Vec<Rooted>,
    pub things: Vec<Lying>,
    /// Logs and stones.
    pub drops: Vec<Chunk>,
    /// Plants that somebody has touched.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub plants: Vec<Plant>,
    /// Where the luck of the ore has got to.
    #[serde(default, skip_serializing_if = "zero")]
    pub dice: u64,
    /// Furnaces that are still hot.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hearths: Vec<Hearth>,
    /// Seconds since a place of one of the goods was emptied, by item.
    #[serde(default)]
    pub empty: BTreeMap<String, u32>,
    /// Animals that are dead. All others are at home when the world opens.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub herds: Vec<Lost>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mounts: Vec<Companion>,
    /// Later lives and undead who have fallen or lost their power to rise.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    lives: Vec<Life>,
    /// By name, also those who are not here now.
    pub people: BTreeMap<String, Body>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Companion {
    pub owner: String,
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub member: Option<usize>,
    #[serde(with = "point")]
    pub home: Vec2,
    #[serde(with = "point")]
    pub at: Vec2,
    #[serde(with = "point")]
    pub facing: Vec2,
    pub height: f32,
    pub health: f32,
    pub stamina: f32,
    pub metres: f32,
    pub fallen: u32,
    pub rest: u32,
    pub following: bool,
    pub pack: Vec<Item>,
}
/// A dead animal: its herd by kind and middle, and the seconds until another one comes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Lost {
    pub kind: String,
    #[serde(with = "point")]
    pub at: Vec2,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub member: Option<usize>,
    pub back: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coming: Option<beasts::Coming>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Life {
    kind: String,
    #[serde(with = "point")]
    home: Vec2,
    member: usize,
    lot: u32,
    #[serde(default, skip_serializing_if = "zero")]
    wary: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    undead: Option<Undead>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Undead {
    bones: beasts::Bones,
    #[serde(with = "point")]
    at: Vec2,
    height: f32,
    health: f32,
    dead: f32,
}
/// A hot furnace by its place, and for how many pieces the heat lasts.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Hearth {
    #[serde(with = "point")]
    pub at: Vec2,
    pub pieces: u16,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Tree,
    Rock,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Rooted {
    pub kind: Kind,
    #[serde(with = "point")]
    pub at: Vec2,
    #[serde(default, skip_serializing_if = "none")]
    pub height: f32,
    #[serde(with = "point")]
    pub facing: Vec2,
    pub health: f32,
    #[serde(default, skip_serializing_if = "none")]
    pub heat: f32,
    #[serde(default, skip_serializing_if = "none")]
    pub charred: f32,
    /// Ticks since it began to fall.
    #[serde(default, skip_serializing_if = "zero")]
    pub fall: u16,
    /// Logs that are still in it.
    #[serde(default, skip_serializing_if = "zero")]
    pub logs: u16,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cuts: Vec<[f32; 2]>,
    /// Quarters that are off a rock.
    #[serde(default, skip_serializing_if = "zero")]
    pub pieces: u8,
    /// Seconds since it was felled.
    #[serde(default, skip_serializing_if = "zero")]
    pub gone: u32,
}
/// A plant that somebody worked at.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Plant {
    /// Its name in `world.txt`.
    pub kind: String,
    #[serde(with = "point")]
    pub at: Vec2,
    #[serde(default, skip_serializing_if = "none")]
    pub height: f32,
    /// Share of the work that is done.
    #[serde(default, skip_serializing_if = "none")]
    pub done: f32,
    /// Seconds since it was picked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gone: Option<u32>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Lying {
    #[serde(with = "point")]
    pub at: Vec2,
    #[serde(default, skip_serializing_if = "none")]
    pub height: f32,
    /// Seconds it has been there.
    #[serde(default, skip_serializing_if = "zero")]
    pub age: u32,
    #[serde(flatten)]
    pub thing: Item,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Chunk {
    pub wood: bool,
    #[serde(with = "point")]
    pub at: Vec2,
    pub height: f32,
    pub angle: f32,
    #[serde(default, skip_serializing_if = "zero")]
    pub age: u32,
}
/// A thing with all in it. One that this game does not know keeps every field it had.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Item {
    pub id: String,
    #[serde(default = "one", skip_serializing_if = "is_one")]
    pub count: u16,
    #[serde(default, skip_serializing_if = "zero")]
    pub uses: u8,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pages: Vec<Leaf>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub runes: Option<Runes>,
    /// Seconds until a ring works again.
    #[serde(default, skip_serializing_if = "none")]
    pub rest: f32,
    #[serde(flatten)]
    pub more: Map<String, Value>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Leaf {
    pub id: String,
    pub uses: u8,
}
/// Somebody, dead or alive.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Body {
    /// Of the grave, if there is one.
    #[serde(with = "point")]
    pub at: Vec2,
    /// Of the feet.
    #[serde(default, skip_serializing_if = "none")]
    pub height: f32,
    /// It has yet to come into this land, and its place means nothing.
    #[serde(default, skip_serializing_if = "zero")]
    pub arrives: bool,
    #[serde(with = "point")]
    pub facing: Vec2,
    pub health: f32,
    pub stamina: f32,
    #[serde(default, skip_serializing_if = "zero")]
    pub reputation: i8,
    /// It still learns in First Bell. Without this it has finished.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pupil: Option<Learning>,
    /// Seconds left of an Endurance potion.
    #[serde(default, skip_serializing_if = "none")]
    pub endurance: f32,
    /// Original meal strength and ticks still to run.
    #[serde(default, skip_serializing_if = "zero")]
    pub meal: (u8, u32),
    #[serde(default, skip_serializing_if = "zero")]
    pub(crate) powers: crate::sim::Powers,
    /// What it carries, or what lies in its grave: worn by place, and the pack.
    pub worn: BTreeMap<String, Item>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub chest: Vec<Item>,
    /// What the steward of the Oath Ring keeps, and the stake of a duel that goes on.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub owed: Vec<Item>,
    pub pack: Vec<Item>,
    /// By place, as `items::BELT` names them.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub belt: BTreeMap<String, Item>,
    /// It has had the belt of tools that everybody starts with.
    #[serde(default, skip_serializing_if = "zero")]
    pub tooled: bool,
    /// By name of the skill. Levels follow from it and stand nowhere.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub experience: BTreeMap<String, f64>,
    /// The teleport circles it has stood in, by name.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub circles: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ghost: Option<Spirit>,
    /// How it lies on the ground.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pose: Option<Pose>,
}
/// What somebody has done in First Bell, by the words of `bell::Step`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Learning {
    #[serde(default)]
    pub first: bool,
    #[serde(default)]
    pub done: Vec<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Pose {
    pub joints: Vec<[f32; 3]>,
    pub head: [f32; 4],
    /// It had come to rest.
    pub still: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Spirit {
    pub kind: Haunt,
    #[serde(with = "point")]
    pub at: Vec2,
    #[serde(default, skip_serializing_if = "none")]
    pub height: f32,
    #[serde(with = "point")]
    pub facing: Vec2,
}

fn one() -> u16 {
    1
}
fn is_one(n: &u16) -> bool {
    *n == 1
}
fn zero<T: Default + PartialEq>(n: &T) -> bool {
    *n == T::default()
}
fn none(n: &f32) -> bool {
    *n == 0.
}
fn seconds(ticks: u32) -> f32 {
    ticks as f32 * DT
}
fn ticks(seconds: f32) -> u32 {
    // A cast of a float never overflows. An hour is more than any rest.
    (seconds / DT).round().min(216_000.) as u32
}
/// Files come from anywhere, so no place in one is trusted.
fn inside(at: Vec2) -> Vec2 {
    if at.is_finite() {
        at.clamp(WORLD.low, WORLD.high)
    } else {
        START
    }
}
/// No roof is higher.
fn height(h: f32) -> f32 {
    use crate::terrain::cave;
    if h.is_finite() {
        h.clamp(cave::FLOOR - cave::DROP, 90.)
    } else {
        0.
    }
}
fn unit(dir: Vec2) -> Vec2 {
    dir.normalize_or(Vec2::Y)
}
fn share(n: f32, most: f32) -> f32 {
    if n.is_finite() { n.clamp(0., most) } else { 0. }
}

impl Item {
    fn of(t: &Thing) -> Self {
        Self {
            runes: (t.runes != [0; 7]).then(|| Runes::new(t.runes)),
            rest: seconds(t.rest),
            count: t.count,
            uses: t.uses,
            pages: leaves(&t.pages),
            id: t.info().id.into(),
            more: Map::new(),
        }
    }
    /// `None`: this game does not know it. Pages it does not know go to `strange`.
    fn thing(&self, strange: &mut Vec<Item>) -> Option<Thing> {
        let item = items::index(&self.id)?;
        let mut pages = vec![];
        for leaf in &self.pages {
            match items::index(&leaf.id) {
                Some(item) if pages.len() < items::book_limit_of(item, &self.id) => {
                    pages.push(Page {
                        item,
                        uses: leaf.uses,
                    })
                }
                _ => strange.push(Item {
                    id: leaf.id.clone(),
                    count: 1,
                    uses: leaf.uses,
                    ..Item::default()
                }),
            }
        }
        Some(Thing {
            item,
            count: self.count.max(1),
            uses: self.uses,
            pages,
            runes: self.runes.map_or([0; 7], Runes::all),
            rest: ticks(self.rest),
        })
    }
}
fn leaves(pages: &[Page]) -> Vec<Leaf> {
    (pages.iter())
        .map(|p| Leaf {
            id: ITEMS[usize::from(p.item)].id.into(),
            uses: p.uses,
        })
        .collect()
}
/// Whether an item can be worn there.
fn fits(slot: usize, item: ItemIndex) -> bool {
    let kind = ITEMS[usize::from(item)].slot;
    match kind {
        Slot::Both | Slot::Main => slot == MAIN,
        Slot::Off => slot == OFF,
        Slot::Either => slot == MAIN || slot == OFF,
        Slot::Ammo => slot == items::AMMO,
        Slot::Head => slot == items::HEAD,
        Slot::Chest => slot == items::CHEST,
        Slot::Legs => slot == items::LEGS,
        Slot::Feet => slot == items::FEET,
        Slot::Hands => slot == items::HANDS,
        Slot::Cape => slot == items::CAPE,
        Slot::Ring => RINGS.contains(&slot),
        Slot::Necklace => slot == items::NECKLACE,
        Slot::Pack => false,
    }
}
/// Things that have no place in this game. They wait in the file for one that knows them.
#[derive(Clone, Debug, Default)]
pub struct Strange {
    things: Vec<Lying>,
    worn: BTreeMap<String, BTreeMap<String, Item>>,
    packs: BTreeMap<String, Vec<Item>>,
    chests: BTreeMap<String, Vec<Item>>,
    experience: BTreeMap<String, BTreeMap<String, f64>>,
    circles: BTreeMap<String, Vec<String>>,
    /// Those who are not here now.
    pub(super) away: BTreeMap<String, Body>,
}
impl Strange {
    fn names(&self) -> Vec<String> {
        let mut count = BTreeMap::<&str, u32>::new();
        let worn = self.worn.values().flat_map(BTreeMap::values);
        let all = (self.things.iter().map(|l| &l.thing))
            .chain(worn)
            .chain(self.chests.values().flatten())
            .chain(self.packs.values().flatten());
        // Only what is unknown is worth a word, the rest had no room.
        for item in all.filter(|i| items::index(&i.id).is_none()) {
            *count.entry(&item.id).or_default() += 1;
        }
        (count.iter())
            .map(|(id, n)| format!("{:?} ({n})", id.chars().take(24).collect::<String>()))
            .take(12)
            .collect()
    }
}

pub(super) fn wear(who: &str, body: &Body, strange: &mut Strange) -> Gear {
    let mut gear = Gear::default();
    let (mut odd, mut spare) = (BTreeMap::new(), vec![]);
    for (place, item) in &body.worn {
        let slot = WORN.iter().position(|w| w == place);
        let known = items::index(&item.id);
        let Some((slot, index)) = slot.zip(known).filter(|&(slot, i)| fits(slot, i)) else {
            odd.insert(place.clone(), item.clone());
            continue;
        };
        // `main` comes before `off`, and a bow leaves no hand free.
        if gear.worn[slot].is_some() {
            spare.push(item.clone());
            continue;
        }
        let Some(thing) = item.thing(&mut spare) else {
            continue;
        };
        gear.worn[slot] = Some(index);
        if ITEMS[usize::from(index)].slot == Slot::Both {
            gear.worn[OFF] = Some(index);
        }
        if slot == OFF {
            gear.book = thing.pages;
        }
        if let Some(ring) = RINGS.iter().position(|&r| r == slot) {
            gear.rests[ring] = thing.rest;
        }
    }
    for (place, item) in &body.belt {
        let place = BELT.iter().position(|b| b.0 == place);
        let index = items::index(&item.id);
        match index.filter(|&i| place.is_some() && items::belt_place(i) == place) {
            Some(index) => gear.belt[place.unwrap()] = Some(index),
            None => spare.push(item.clone()),
        }
    }
    for item in &body.pack {
        let room = gear.pack.len() < PACK_SLOTS;
        match room.then(|| item.thing(&mut spare)).flatten() {
            Some(thing) => gear.pack.push(thing),
            None => spare.push(item.clone()),
        }
    }
    if !odd.is_empty() {
        strange.worn.insert(who.into(), odd);
    }
    if !spare.is_empty() {
        strange.packs.insert(who.into(), spare);
    }
    gear
}
pub(super) fn unwear(
    who: &str,
    gear: &Gear,
    strange: &Strange,
) -> (BTreeMap<String, Item>, Vec<Item>) {
    let mut worn = BTreeMap::new();
    for (slot, item) in gear.worn.iter().enumerate() {
        let Some(item) = *item else { continue };
        if slot == OFF && ITEMS[usize::from(item)].slot == Slot::Both {
            continue;
        }
        let mut it = Item::of(&Thing::new(item));
        if slot == OFF {
            it.pages = leaves(&gear.book);
        }
        if let Some(ring) = RINGS.iter().position(|&r| r == slot) {
            it.rest = seconds(gear.rests[ring]);
        }
        worn.insert(WORN[slot].to_string(), it);
    }
    let mut pack: Vec<_> = gear.pack.iter().map(Item::of).collect();
    pack.extend(strange.packs.get(who).into_iter().flatten().cloned());
    for (place, item) in strange.worn.get(who).into_iter().flatten() {
        // Something else may be worn there by now.
        if worn.contains_key(place) {
            pack.push(item.clone());
        } else {
            worn.insert(place.clone(), item.clone());
        }
    }
    (worn, pack)
}
pub(super) fn hung(gear: &Gear) -> BTreeMap<String, Item> {
    (BELT.iter().zip(gear.belt))
        .filter_map(|(place, tool)| Some((place.0.into(), Item::of(&Thing::new(tool?)))))
        .collect()
}
fn learned(who: &str, skills: &Skills, strange: &Strange) -> BTreeMap<String, f64> {
    let mut out = strange.experience.get(who).cloned().unwrap_or_default();
    for skill in Skill::ALL {
        let points = skills.experience(skill);
        if points > 0. {
            // A thousandth of a point is finer than anything counts it.
            out.insert(skill.name().into(), (points * 1000.).round() / 1000.);
        }
    }
    out
}
fn seen(f: &Fighter, strange: &Strange) -> Vec<String> {
    let known = CIRCLES.iter().enumerate().filter(|(i, _)| f.knows(*i));
    let odd = strange.circles.get(&f.name).into_iter().flatten().cloned();
    known.map(|(_, c)| c.name.into()).chain(odd).collect()
}
impl Body {
    /// Somebody as they are now, with all they carry or with what lies in their grave.
    fn of(s: &Snapshot, play: &Play, id: usize, strange: &Strange, grave: Option<&Grave>) -> Self {
        let f = &play.fighters[id];
        // A light is no body. What is kept is the one that comes back.
        let back = play.landing(id, &s.actors);
        let a = back.as_ref().unwrap_or(&s.actors[id]);
        let gear = grave.map_or(&f.gear, |g| &g.gear);
        let (worn, pack) = unwear(&f.name, gear, strange);
        Self {
            at: grave.map_or(a.at, |g| g.at),
            height: a.lift,
            arrives: false,
            facing: a.dir,
            health: a.hp.max(0.),
            reputation: f.reputation,
            pupil: f.pupil.map(|p| Learning {
                first: p.first,
                done: (Step::ALL.iter().filter(|s| p.has(**s)))
                    .map(|s| s.word().into())
                    .collect(),
            }),
            stamina: f.stamina,
            endurance: seconds(f.endurance),
            meal: (f.meal.peak, f.meal.left),
            powers: f.powers,
            worn,
            pack,
            chest: f
                .trade
                .chest
                .iter()
                .map(Item::of)
                .chain(strange.chests.get(&f.name).into_iter().flatten().cloned())
                .collect(),
            owed: (f.trade.owed.iter())
                .chain(
                    play.duel
                        .iter()
                        .flat_map(|d| Some(&d.stake[d.side(id)?]))
                        .flatten(),
                )
                .map(Item::of)
                .collect(),
            belt: hung(gear),
            tooled: true,
            experience: learned(&f.name, &f.skills, strange),
            circles: seen(f, strange),
            ghost: f.ghost.as_ref().map(|g| Spirit {
                kind: if g.bound { Haunt::Bound } else { Haunt::Free },
                at: g.me.at,
                height: g.me.lift,
                facing: g.me.dir,
            }),
            pose: f.doll.as_ref().map(|d| Pose {
                joints: d.joints.iter().map(|j| j.to_array()).collect(),
                head: d.head.to_array(),
                still: d.resting(),
            }),
        }
    }
    pub fn skills(&self) -> Skills {
        skilled("", self, &mut Strange::default())
    }
}
fn skilled(who: &str, body: &Body, strange: &mut Strange) -> Skills {
    let mut skills = Skills::default();
    for (name, &points) in &body.experience {
        match Skill::named(name) {
            Some(skill) if points.is_finite() => skills.set(skill, points),
            Some(_) => {}
            None => {
                let odd = strange.experience.entry(who.into()).or_default();
                odd.insert(name.clone(), points);
            }
        }
    }
    skills
}

impl Moment {
    /// What stands in the world now. It has to be quick, a tick waits for it.
    pub fn of(s: &Snapshot, ages: &Ages, strange: &Strange) -> Self {
        let mut m = Self {
            country: Country::RiverRoad,
            people: strange.away.clone(),
            empty: ages.empty.clone(),
            ..Self::default()
        };
        let Some(play) = &s.play else {
            return m;
        };
        for (id, a) in s.actors.iter().enumerate().skip(play.fighters.len()) {
            let kind = match a.kind {
                Shape::Post => Kind::Tree,
                Shape::Rock => Kind::Rock,
                Shape::Person | Shape::Beast(_) | Shape::Gone => continue,
            };
            let d = play.land.damage.get(id).copied().unwrap_or_default();
            let worn = d.heat > 0. || d.charred > 0. || d.cuts[0] != Vec2::ZERO;
            if a.hp >= 100. && a.dir == Vec2::X && !worn {
                continue;
            }
            let cuts = d.cuts.iter().take_while(|c| **c != Vec2::ZERO);
            m.rooted.push(Rooted {
                kind,
                at: a.at,
                height: a.lift,
                facing: a.dir,
                health: a.hp,
                heat: d.heat,
                charred: d.charred,
                fall: d.fall,
                logs: d.logs as u16,
                cuts: cuts.map(|c| c.to_array()).collect(),
                gone: d.gone,
                pieces: d.pieces,
            });
        }
        m.things = (play.items.iter())
            .map(|l| Lying {
                at: l.at,
                height: l.lift,
                age: ages.of(l),
                thing: Item::of(&l.thing),
            })
            .chain(strange.things.iter().cloned())
            .collect();
        // Live animals start at home with empty bills. A death can also fall between
        // the last move and this save. Let anything still carried fall in the copy.
        let dropped = |l: Loose| Lying {
            at: l.at,
            height: l.lift,
            age: 1,
            thing: Item::of(&l.thing),
        };
        m.things.extend(beasts::carried(s).into_iter().map(dropped));
        for (id, f) in play.fighters.iter().enumerate() {
            let Some(mount) = &f.mount else { continue };
            let b = f.beast.as_ref().unwrap();
            let a = s.actors[id];
            m.mounts.push(Companion {
                owner: mount.owner.clone(),
                kind: b.kind.name().into(),
                member: Some(b.member),
                home: play.herds[b.mind.as_ref().unwrap().home].at,
                at: a.at,
                facing: a.dir,
                height: a.lift,
                health: a.hp,
                stamina: f.stamina,
                metres: mount.metres,
                fallen: mount.fallen,
                rest: mount.rest,
                following: mount.following,
                pack: mount.pack.iter().map(Item::of).collect(),
            });
        }
        for (f, p) in play.fighters.iter().zip(&s.actors) {
            let Some(b) = &f.beast else { continue };
            let Some(mind) = &b.mind else { continue };
            let pending = p.kind != Shape::Gone && p.hp <= 0. && b.rises();
            let spent = p.hp > 0. && b.kind.row().gathers > 0. && !b.rises();
            let wary = if p.hp > 0. { f.wary } else { 0 };
            if b.renewed || pending || spent || wary > 0 {
                m.lives.push(Life {
                    kind: b.kind.name().into(),
                    home: play.herds[mind.home].at,
                    member: b.member,
                    lot: b.lot as u32,
                    wary,
                    undead: (pending || spent).then_some(Undead {
                        bones: b.bones,
                        at: p.at,
                        height: p.lift,
                        health: p.hp,
                        dead: if pending { b.dead } else { 0. },
                    }),
                });
            }
        }
        for (herd, member, back, coming, given) in beasts::lost(s) {
            m.herds.push(Lost {
                kind: herd.kind.name().into(),
                at: herd.at,
                member: Some(member),
                back: back.round() as u32,
                coming,
            });
            // Dropped just now. With 0 it would belong to the world and lie there for ever.
            m.things.extend(given.into_iter().map(dropped));
        }
        m.drops = (play.land.drops.iter())
            .map(|d| Chunk {
                wood: d.wood,
                at: Vec2::new(d.at.x, d.at.z),
                height: d.at.y,
                angle: d.angle,
                age: d.age,
            })
            .collect();
        m.plants = (play.plants.iter())
            .filter(|p| p.done > 0. || p.gone.is_some())
            .map(|p| Plant {
                kind: p.sort.slug().into(),
                at: p.at,
                height: p.lift,
                done: p.done,
                gone: p.gone,
            })
            .collect();
        m.dice = play.dice;
        m.hearths = (BENCHES.iter().enumerate())
            .map(|(i, b)| Hearth {
                at: b.at.xz(),
                pieces: play.heat(i),
            })
            .filter(|h| h.pieces > 0)
            .collect();
        let mut graves = vec![None; play.fighters.len()];
        for grave in &play.graves {
            if let Some(slot) = graves.get_mut(grave.owner) {
                slot.get_or_insert(grave);
            }
        }
        for (id, f) in play.fighters.iter().enumerate() {
            if !f.name.is_empty() {
                let body = Body::of(s, play, id, strange, graves[id]);
                m.people.insert(f.name.clone(), body);
            }
        }
        m
    }
    /// The River road before anybody was there.
    pub fn new() -> Self {
        let whole = |l: &Loose| Lying {
            at: l.at,
            height: l.lift,
            age: 0,
            thing: Item::of(&l.thing),
        };
        Self {
            country: Country::RiverRoad,
            things: (start::goods(&Numbers::default()).iter())
                .map(whole)
                .collect(),
            ..Self::default()
        }
    }
    /// Out of the small field. Everybody comes along alive with all they own, also what lay in
    /// their graves. What lay on the ground stays behind.
    fn moved(self) -> Self {
        if self.country == Country::RiverRoad {
            return self;
        }
        let fresh = |b: Body| Body {
            at: START,
            height: 0.,
            arrives: true,
            health: 100.,
            stamina: Numbers::default().stamina.all,
            ghost: None,
            pose: None,
            ..b
        };
        Self {
            people: (self.people.into_iter())
                .map(|(n, b)| (n, fresh(b)))
                .collect(),
            ..Self::new()
        }
    }
    /// Put everybody where they were. `parts` who are not in it are new and begin at the start.
    /// The world has `room` places for people, or as many as there are parts.
    pub fn wake(self, parts: Vec<Part>, room: usize) -> (Server, Ages, Strange, Vec<String>) {
        self.wake_seeded(parts, room, 0)
    }
    pub(crate) fn wake_seeded(
        self,
        parts: Vec<Part>,
        room: usize,
        seed: u32,
    ) -> (Server, Ages, Strange, Vec<String>) {
        let this = self.moved();
        let mut strange = Strange {
            away: this.people,
            ..Strange::default()
        };
        let known: Vec<_> = (parts.iter())
            .map(|p| strange.away.remove(&p.name))
            .collect();
        let mut server = Server::open_to(&parts, room);
        let mut ages = Ages {
            empty: this.empty,
            ..Ages::default()
        };
        let (actors, play) = server.stage();
        let near = |at: Vec2| (at * 20.).round().as_ivec2();
        let site = |at: Vec2, lift: f32| (near(at), lift < -1.5);
        let grown: HashMap<_, _> = actors
            .iter()
            .enumerate()
            .skip(play.fighters.len())
            .map(|(i, a)| (site(a.at, a.lift), (i, a.kind)))
            .collect();
        let mut damage = vec![Damage::default(); actors.len()];
        for r in this.rooted {
            let shape = match r.kind {
                Kind::Tree => Shape::Post,
                Kind::Rock => Shape::Rock,
            };
            // One that does not grow there any more is forgotten.
            let Some(&(id, _)) = grown.get(&site(r.at, r.height)).filter(|g| g.1 == shape) else {
                continue;
            };
            let a = &mut actors[id];
            a.dir = unit(r.facing);
            a.hp = share(r.health, 100.);
            a.heat = share(r.heat, 1.);
            let mut d = Damage {
                heat: a.heat,
                charred: share(r.charred, 1.),
                fall: r.fall.min(BREAKUP + 37),
                logs: usize::from(r.logs.min(20)),
                gone: r.gone,
                pieces: r.pieces,
                ..Damage::default()
            };
            for (to, from) in d.cuts.iter_mut().zip(r.cuts) {
                *to = Vec2::from_array(from).normalize_or_zero();
            }
            damage[id] = d;
        }
        play.land.damage = damage;
        play.dice = this.dice;
        for p in this.plants {
            let sort = Sort::named(&p.kind);
            let same =
                |q: &&mut Spot| Some(q.sort) == sort && site(q.at, q.lift) == site(p.at, p.height);
            if let Some(plant) = play.plants.iter_mut().find(same) {
                (plant.done, plant.gone) = (share(p.done, 1.), p.gone);
            }
        }
        for h in &this.hearths {
            // The heat of a furnace that somebody moved in its building file is gone.
            let same = |b: &Bench| b.station == Station::Furnace && near(b.at.xz()) == near(h.at);
            if let Some(bench) = BENCHES.iter().position(same) {
                play.warm(bench, h.pieces);
            }
        }
        for saved in this.mounts {
            let slot = play.fighters.iter().position(|f| {
                f.mount.is_none()
                    && f.beast.as_ref().is_some_and(|b| {
                        b.kind.name() == saved.kind
                            && saved.member.is_none_or(|m| b.member == m)
                            && b.kind.taming().is_some()
                            && b.mind
                                .as_ref()
                                .is_some_and(|m| near(play.herds[m.home].at) == near(saved.home))
                    })
            });
            let at = inside(saved.at);
            let lift = height(saved.height);
            let mut spare = vec![];
            if let Some(id) = slot {
                let hp = saved.health.clamp(0., play.most_health(id));
                let f = &mut play.fighters[id];
                let b = f.beast.as_mut().unwrap();
                b.rouse();
                let mut mount = Box::<crate::sim::mounts::Mount>::default();
                mount.owner = saved.owner;
                mount.metres = saved.metres.clamp(0., 19. * crate::sim::mounts::LEVEL);
                mount.rest = saved.rest;
                mount.fallen = saved.fallen;
                mount.following = saved.following;
                for t in saved.pack {
                    if let Some(thing) = t.thing(&mut spare) {
                        mount.pack.push(thing);
                    } else {
                        spare.push(t);
                    }
                }
                f.mount = Some(mount);
                f.stamina = saved.stamina.clamp(0., f.stamina_limit(&play.balance));
                f.previous_at = at;
                f.depth = depth_at(at, lift);
                let p = &mut actors[id];
                (p.at, p.dir, p.lift, p.hp) = (at, unit(saved.facing), lift, hp);
                play.land.stray(id);
            } else {
                spare = saved.pack;
            }
            strange.things.extend(spare.into_iter().map(|thing| Lying {
                at,
                height: lift,
                age: 1,
                thing,
            }));
        }
        let lives: HashMap<_, _> = this
            .lives
            .iter()
            .map(|l| ((l.kind.as_str(), near(l.home), l.member), l))
            .collect();
        for (id, f) in play.fighters.iter_mut().enumerate() {
            let Some(b) = &mut f.beast else { continue };
            let Some(mind) = &b.mind else { continue };
            let key = (b.kind.name(), near(play.herds[mind.home].at), b.member);
            let Some(saved) = lives.get(&key) else {
                b.lot ^= seed.wrapping_mul(0x85eb_ca6b) as usize;
                continue;
            };
            b.renewed = true;
            b.lot = saved.lot as usize;
            f.wary = saved.wary.min(3600);
            if let Some(u) = &saved.undead
                && b.kind.row().gathers > 0.
            {
                let p = &mut actors[id];
                p.at = inside(u.at);
                p.lift = height(u.height);
                p.hp = share(u.health, play.balance.animal(b.kind).health);
                b.bones = u.bones;
                b.dead = share(u.dead, b.kind.row().gathers);
                f.previous_at = p.at;
                f.depth = depth_at(p.at, p.lift);
                play.land.stray(id);
            }
        }
        for lost in &this.herds {
            if let Some(kind) = Beast::named(&lost.kind) {
                let (n, back) = (&play.balance, lost.back as f32);
                let fighters = &mut play.fighters;
                beasts::lose(
                    actors,
                    fighters,
                    &play.herds,
                    n,
                    kind,
                    lost.at,
                    lost.member,
                    back,
                    lost.coming,
                );
            }
        }
        play.land.drops = (this.drops.into_iter())
            .map(|c| {
                let at = inside(c.at);
                let y = if c.height.is_finite() { c.height } else { 0. };
                let mut d = Drop::resting(
                    c.wood,
                    vec3(at.x, y.clamp(crate::terrain::cave::FLOOR - 5.3, 90.), at.y),
                );
                d.angle = if c.angle.is_finite() { c.angle } else { 0. };
                d.age = c.age;
                d
            })
            .collect();
        play.items.clear();
        for l in this.things {
            let mut pages = vec![];
            let Some(thing) = l.thing.thing(&mut pages) else {
                strange.things.push(l);
                continue;
            };
            let (at, lift) = (inside(l.at), height(l.height));
            let lost = pages.into_iter().map(|thing| Lying {
                at,
                height: lift,
                age: l.age,
                thing,
            });
            strange.things.extend(lost);
            let loose = Loose { thing, at, lift };
            ages.put(&loose, l.age);
            play.items.push(loose);
        }

        // The living first, so that newcomers find room beside them.
        let here: Vec<bool> = (known.iter().zip(&parts).enumerate())
            .map(|(id, (body, part))| {
                restore(id, &part.name, body.as_ref(), actors, play, &mut strange)
            })
            .collect();
        let mut taken: Vec<Vec2> = (0..parts.len())
            .filter(|i| here[*i])
            .map(|i| actors[i].at)
            .collect();
        for id in (0..parts.len()).filter(|i| !here[*i]) {
            let free = |p: Vec2| {
                clear(p, &play.land, actors) && taken.iter().all(|t| t.distance(p) >= 1.2)
            };
            let (at, lift) = foot::nearest(inside(parts[id].at), free)
                .unwrap_or((START, WORLD.stand(START, 0.)));
            taken.push(at);
            (actors[id].at, actors[id].lift) = (at, lift);
            (play.fighters[id].previous_at, play.fighters[id].depth) = (at, 0.);
        }
        for (id, body) in known.iter().enumerate() {
            if let Some(body) = body {
                lay(&mut server, id, body);
            }
        }
        let names = strange.names();
        let mut news = vec![];
        if !names.is_empty() {
            news.push(format!(
                "This game does not know {}. The world keeps them",
                names.join(", ")
            ));
        }
        (server, ages, strange, news)
    }
}
/// Somebody gets back what they own, and the place where they were. `false`: they have none in
/// this land yet.
fn restore(
    id: usize,
    who: &str,
    body: Option<&Body>,
    actors: &mut [Actor],
    play: &mut Play,
    strange: &mut Strange,
) -> bool {
    let f = &mut play.fighters[id];
    let Some(body) = body else {
        f.gear.belt = items::first_belt();
        return false;
    };
    f.gear = wear(who, body, strange);
    let mut spare = Vec::new();
    for item in &body.chest {
        match item.thing(&mut spare) {
            Some(t) => f.trade.chest.push(t),
            None => spare.push(item.clone()),
        }
    }
    for item in &body.owed {
        match item.thing(&mut spare) {
            Some(t) => f.trade.owed.push(t),
            None => spare.push(item.clone()),
        }
    }
    if !spare.is_empty() {
        strange.chests.insert(who.into(), spare);
    }
    // Without a hammer nobody can forge one. Whoever lived before there were belts gets
    // one too, but only once.
    if !body.tooled && !f.gear.any_tool() {
        f.gear.belt = items::first_belt();
    }
    f.skills = skilled(who, body, strange);
    f.reputation = body.reputation.clamp(-3, 3);
    f.pupil = body.pupil.as_ref().map(|p| {
        let done = p.done.iter().filter_map(|word| Step::named(word));
        Pupil::resumed(p.first, done)
    });
    let known = |name: &String| teleport::named(name);
    (body.circles.iter().filter_map(known)).for_each(|i| f.circles |= 1 << i);
    let odd = body.circles.iter().filter(|name| known(name).is_none());
    let odd: Vec<String> = odd.cloned().collect();
    if !odd.is_empty() {
        strange.circles.insert(who.into(), odd);
    }
    f.stamina = share(body.stamina, play.balance.stamina.all);
    f.endurance = ticks(body.endurance).min(play.balance.potions.endurance);
    f.powers = body.powers.restored();
    if body.arrives {
        return false;
    }
    let (peak, left) = body.meal;
    if (10..=50).contains(&peak) && left > 0 && body.health > 0. {
        f.meal = crate::sim::food::Meal {
            peak,
            left: left.min(crate::sim::food::LASTS),
        };
    }
    let free = body.ghost.as_ref().filter(|g| g.kind == Haunt::Free);
    let health = share(body.health, f.most_health(&play.balance));
    let at = inside(body.at);
    let dir = unit(body.facing);
    let mut a = Actor::new(at, dir, Shape::Person);
    (a.hp, a.lift) = (health, height(body.height));
    if let Some(ghost) = free.filter(|_| health <= 0.) {
        // Something may stand there that did not when its owner left.
        let learns = f.pupil.is_some();
        let at = grave_place(at, Vec2::Y, actors, &play.graves, &play.land, learns);
        let mut g = Ghost::new(&a, f, inside(ghost.at), false);
        (g.me.dir, g.me.lift) = (unit(ghost.facing), height(ghost.height));
        g.age = THERE;
        f.ghost = Some(g);
        (a.at, a.lift, a.kind) = (at, 0., Shape::Gone);
        play.graves.push(Grave {
            owner: id,
            at,
            dir: Vec2::Y,
            gear: std::mem::take(&mut f.gear),
            age: OLD,
        });
    } else {
        // A body keeps its place, even against a rock.
        let free = |p: Vec2| crate::sim::stay::clear_at(p, a.lift, &play.land, actors);
        if body.pose.is_none() && !(WORLD.room(at, a.lift) && (a.lift > 1. || free(at))) {
            let beside = WORLD.beside(at, a.lift).filter(|p| free(*p));
            let beside = beside.map(|p| (p, WORLD.stand(p, a.lift)));
            (a.at, a.lift) = (beside.or_else(|| foot::dry(at, a.lift, free)))
                .unwrap_or((START, WORLD.stand(START, 0.)));
        }
        if health <= 0. {
            let from = body.ghost.as_ref().map_or(a.at, |g| inside(g.at));
            let mut g = Ghost::new(&a, f, from, true);
            if let Some(ghost) = &body.ghost {
                (g.me.dir, g.me.lift) = (unit(ghost.facing), height(ghost.height));
            }
            g.age = THERE;
            f.ghost = Some(g);
        }
    }
    f.previous_at = a.at;
    f.depth = depth_at(a.at, a.lift);
    actors[id] = a;
    true
}
/// A body lies again as it lay.
fn lay(server: &mut Server, id: usize, body: &Body) {
    let Some(pose) = &body.pose else { return };
    let joints = pose.joints.iter().map(|&j| Vec3::from_array(j));
    if let Ok(joints) = <[Vec3; 17]>::try_from(joints.collect::<Vec<_>>())
        && server.snapshot().actors[id].kind == Shape::Person
    {
        // One that is no pose falls again from standing.
        server.lay(id, joints, Quat::from_array(pose.head), pose.still);
    }
}
/// Somebody comes into a world that runs, as they left it. `None`: it is full.
pub(super) fn enter(server: &mut Server, part: &Part, strange: &mut Strange) -> Option<usize> {
    let id = server.join(&Part {
        at: inside(part.at),
        ..part.clone()
    })?;
    let body = strange.away.remove(&part.name);
    let (actors, play) = server.field();
    restore(id, &part.name, body.as_ref(), actors, play, strange);
    play.land.stray(id);
    if let Some(body) = &body {
        lay(server, id, body);
    }
    Some(id)
}
/// Somebody leaves it. All that is theirs waits in `strange` until they are back.
pub(super) fn exit(server: &mut Server, id: usize, strange: &mut Strange) {
    // The stake must be settled before anything is written down.
    server.forfeit(id);
    let s = server.snapshot();
    let play = s.play.as_ref().expect("nobody plays here");
    let name = play.fighters[id].name.clone();
    let body = Body::of(s, play, id, strange, play.grave_of(id));
    // What this game does not know is in the body now.
    strange.worn.remove(&name);
    strange.packs.remove(&name);
    strange.chests.remove(&name);
    strange.experience.remove(&name);
    strange.away.insert(name, body);
    server.leave(id);
}
/// A character as it first comes into a world.
pub fn newcomer(s: &sheet::Sheet) -> Part {
    Part {
        name: s.name.clone(),
        at: s.start.unwrap_or(START),
        dir: Vec2::Y,
        human: s.human,
        kit: (s.kit.iter())
            .filter_map(|id| Some(ITEMS[usize::from(items::index(id)?)].id))
            .collect(),
        runes: START_RUNES,
        skills: (folk::find(&s.name).filter(|_| s.planted))
            .map_or_else(Default::default, folk::Folk::skills),
    }
}
