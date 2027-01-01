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
        teleport::{self, rings},
    },
    terrain::TERRAIN,
};
use glam::{IVec2, Quat, Vec2, Vec3, Vec3Swizzles, vec2, vec3};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::{
    collections::{BTreeMap, HashMap},
    sync::LazyLock,
};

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
    /// Which buildings stood when this was saved. Files from before the mansion have none.
    #[serde(default, skip_serializing_if = "zero")]
    built: u32,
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
    /// It still learns on the island. Without this it has finished.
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
/// What somebody has done on the island in the sky, by the words of `bell::Step`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Learning {
    #[serde(default)]
    pub first: bool,
    #[serde(default)]
    pub done: Vec<String>,
    /// Which gifts it had. Nobody has this who learned in the Old Bell.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub given: Option<u8>,
    #[serde(default)]
    pub plucked: u8,
    /// Where it used the tablet of the island, and how high that is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub back: Option<(f32, f32, f32)>,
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
/// Whether nobody gets to this place below: it is rock, or a gap that things close off.
fn cut_off(at: Vec2, lift: f32) -> bool {
    let reached = |p| foot::reached(p, foot::storey(lift));
    let side = |i| at + Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_4) * 0.5;
    let open = || reached(at) || (0..8).any(|i| reached(side(i)));
    crate::terrain::cave::below(at, lift)
        && depth_at(at, lift) <= 0.
        && !(crate::terrain::cave::PLAN.under(at) && open())
}
/// The same, on ground that may have been raised since then.
fn risen(at: Vec2, saved: f32) -> f32 {
    let lift = height(saved);
    if lift > -0.2 {
        lift.max(TERRAIN.hill(at))
    } else if crate::terrain::cave::PLAN.under(at) {
        lift.max(crate::terrain::cave::ground(at, lift))
    } else {
        lift
    }
}
/// Herds that live elsewhere since then: the old middle and the new one.
const MOVED: [(Beast, Vec2, Vec2); 4] = [
    (Beast::Dracula, vec2(-505., -236.), vec2(-549.9, -227.2)),
    (Beast::Imp, vec2(-262., -134.), vec2(-268., -128.)),
    (Beast::Imp, vec2(-175., -145.), vec2(-175., -143.)),
    (Beast::Spider, vec2(-452., -8.), vec2(-450., -26.)),
];
/// Where the herd with this middle lives now.
fn home_now(kind: &str, home: Vec2) -> Vec2 {
    let old = |m: &&(Beast, Vec2, Vec2)| m.0.name() == kind && m.1.distance(home) < 1.;
    MOVED.iter().find(old).map_or(home, |m| m.2)
}
/// Where somebody who was about to return comes back now.
fn coming_now(mut c: beasts::Coming, old: Vec2, home: Vec2) -> beasts::Coming {
    (c.at, c.lift) = if old == home {
        settled(inside(c.at), c.lift)
    } else {
        let below = beasts::HERDS.iter().any(|h| h.at == home && h.lift < 0.);
        let lift = if below {
            crate::terrain::cave::FLOOR
        } else {
            0.
        };
        foot::dry(home, lift, |_| true).unwrap_or((home, lift))
    };
    c
}
/// Where something lies that was saved here. Out of a wall that is new it comes to the nearest open
/// place, for nobody could reach it there.
fn settled(at: Vec2, saved: f32) -> (Vec2, f32) {
    let ground = risen(at, saved);
    let changed = crate::terrain::cave::below(at, ground)
        || ground > -0.2 && TERRAIN.pit.as_ref().is_some_and(|p| p.covers(at));
    // What lies a little above the floor may lie in the middle of something low.
    let room = |lift| WORLD.room(at, lift);
    if !changed || !cut_off(at, ground) && room(ground) && room(WORLD.stand(at, ground)) {
        return (at, ground);
    }
    foot::dry(at, ground, |_| true).unwrap_or((at, ground))
}
/// The ground that is new since files with `built` 0, in tiles of a quarter of a metre with a bit for each
/// metre of height.
static REBUILT: LazyLock<HashMap<IVec2, u32>> = LazyLock::new(|| {
    let text = include_str!("../../assets/land/rebuilt.txt");
    let mut all = HashMap::new();
    for line in text.lines().filter(|l| !l.starts_with(['#', '='])) {
        let mut words = line.split(' ');
        let z = words.next().unwrap().parse().unwrap();
        for word in words {
            let (run, bits) = word.split_once(':').unwrap_or((word, "1"));
            let (from, more) = run.split_once('+').unwrap_or((run, "0"));
            let (from, more): (i32, i32) = (from.parse().unwrap(), more.parse().unwrap());
            let bits = u32::from_str_radix(bits, 16).unwrap();
            all.extend((from..=from + more).map(|x| (IVec2::new(x, z), bits)));
        }
    }
    all
});
/// Whether the ground so many metres round this place is new.
fn rebuilt(at: Vec2, saved: f32, far: f32) -> bool {
    let lift = height(saved);
    if lift <= -0.2 {
        return false;
    }
    let lift = lift.max(TERRAIN.hill(at)).clamp(0., 31.);
    let bits = 1 << lift.floor() as u32 | 1 << lift.ceil() as u32;
    let [low, high] = [at - far, at + far].map(|p| (p * 4.).floor().as_ivec2());
    let mut tiles = (low.y..=high.y).flat_map(|z| (low.x..=high.x).map(move |x| IVec2::new(x, z)));
    tiles.any(|t| REBUILT.get(&t).is_some_and(|b| b & bits != 0))
}
/// Before the portal of the mansion.
const ROUND: Vec2 = vec2(-552., -196.4);
/// Whether the mansion stands here. It was a wood before.
fn haunted(at: Vec2, lift: f32) -> bool {
    const HOUSE: [Vec2; 2] = [vec2(-572., -245.), vec2(-531., -204.)];
    !crate::terrain::cave::below(at, lift) && at.cmpge(HOUSE[0]).all() && at.cmple(HOUSE[1]).all()
}
/// Where something from an old file lies now that much was built. What lay on a floor that is gone comes
/// down, and out from under one that is new. Out of a wall, and from where nobody gets any more, it
/// comes to the nearest place within reach. Where nothing was built it stays, wherever that is.
fn resettled(at: Vec2, saved: f32) -> (Vec2, f32) {
    if !rebuilt(at, saved, 1.) {
        return (at, saved);
    }
    let here = rebuilt(at, saved, 0.);
    let lift = height(saved).max(TERRAIN.hill(at));
    // A step can lead to the next.
    let up = |lift: &f32| Some(WORLD.stand(at, *lift)).filter(|y| *y > *lift);
    let floor = std::iter::successors(Some(WORLD.stand(at, lift)), up);
    let floor = floor.take(9).last().unwrap();
    // Boards lie a little above their storey, which is no new floor.
    let ground = if here && !(-0.4..=0.12).contains(&(floor - lift)) {
        floor
    } else {
        lift
    };
    // What lies a little above the floor may lie in the middle of something low.
    let room = |lift| WORLD.room(at, lift);
    let stands = WORLD.stand(at, ground);
    let walled = here && !(room(ground) && room(stands));
    // A hand reaches onto a table but not onto a ledge, and not through a wall that is hollow.
    let hand = |p, y: f32| (y - ground).abs() < 1.2 && WORLD.passes(at, p, ground);
    let dry = depth_at(at, ground) <= 0.;
    if walled || dry && foot::close(at, ground, 1.05, hand).is_none() {
        foot::near(at, stands, |_| true).unwrap_or((at, ground))
    } else if ground == lift {
        (at, saved)
    } else {
        (at, ground)
    }
}
/// The same for somebody who has to walk on from there, or whom others have to get to on foot. A corner
/// may have room and no way out. Files can be older than the ground that the map knows, so the living
/// also come out of what stood before.
fn standing(at: Vec2, saved: f32, lives: bool) -> (Vec2, f32) {
    let lift = height(saved).max(TERRAIN.hill(at));
    let lives = lives && height(saved) > -0.2 && depth_at(at, lift) <= 0.;
    let floor = WORLD.stand(at, lift);
    let mut built = rebuilt(at, saved, 1.);
    // Nobody hangs in the air where a floor was.
    let saved = if lives && lift - floor > 0.4 {
        built |= rebuilt(at, floor, 1.);
        floor
    } else {
        saved
    };
    let (p, lift) = resettled(at, saved);
    let walked = || {
        let near = foot::close(p, lift, 0.6, |q, _| WORLD.passes(p, q, lift));
        WORLD.room(p, lift) && near.is_some_and(|(_, y)| (y - lift).abs() < 0.45)
    };
    let closed = || built && depth_at(p, lift) <= 0. && !walked();
    let floor = WORLD.stand(p, lift.max(TERRAIN.hill(p)));
    if lives && !WORLD.room(p, floor) || closed() {
        // From the boards, for a step can lead on from there.
        let from = if built { floor } else { lift };
        foot::near(p, from, |_| true).unwrap_or((p, lift))
    } else {
        (p, lift)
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
    let known = rings().iter().enumerate().filter(|(i, _)| f.knows(*i));
    let odd = strange.circles.get(&f.name).into_iter().flatten().cloned();
    known.map(|(_, c)| c.name.into()).chain(odd).collect()
}
impl Body {
    /// It stands at another place, well and awake.
    pub(super) fn settle(&mut self, at: Vec2) {
        (self.at, self.height) = (at, 0.);
        (self.ghost, self.pose) = (None, None);
        self.health = self.health.max(100.);
    }
    /// Somebody as they are now, with all they carry or with what lies in their grave.
    fn of(s: &Snapshot, play: &Play, id: usize, strange: &Strange, grave: Option<&Grave>) -> Self {
        let f = &play.fighters[id];
        // A light is no body. What is kept is the one that comes back.
        let back = play.landing(id, &s.actors);
        let a = back.as_ref().unwrap_or(&s.actors[id]);
        // Whoever falls from the island has landed already.
        let (at, lift) = f.leap.map_or((a.at, a.lift), |l| l.landing());
        let gear = grave.map_or(&f.gear, |g| &g.gear);
        let (worn, pack) = unwear(&f.name, gear, strange);
        Self {
            at: grave.map_or(at, |g| g.at),
            height: lift,
            arrives: false,
            facing: a.dir,
            health: a.hp.max(0.),
            reputation: f.reputation,
            pupil: f.pupil.map(|p| Learning {
                first: p.first,
                done: (Step::ALL.iter().filter(|s| p.has(**s)))
                    .map(|s| s.word().into())
                    .collect(),
                given: Some(p.given()),
                plucked: p.plucked,
                back: f.back.map(|(at, lift)| (at.x, at.y, lift)),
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
            built: 1,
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
            built: 1,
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
    /// Finds a place for everything in a file from before the mansion, once. Afterwards all lies where
    /// it was left. Whoever is away comes back to a world that no longer counts as old, so they are here
    /// too, with their animals.
    fn look_after(&mut self) {
        let round = foot::near(ROUND, 0., |_| true).unwrap_or((ROUND, 0.));
        for body in self.people.values_mut() {
            let lives = body.health > 0. && body.pose.is_none();
            // Whoever rested in the wood does not wake up with its new master.
            let (at, lift) = if haunted(body.at, body.height) {
                round
            } else {
                standing(inside(body.at), body.height, lives)
            };
            if at != body.at || lift != body.height {
                (body.at, body.height, body.pose) = (at, lift, None);
            }
            if let Some(g) = &mut body.ghost
                && rebuilt(g.at, g.height, 0.)
            {
                g.height = g.height.max(WORLD.stand(inside(g.at), height(g.height)));
            }
        }
        for m in &mut self.mounts {
            (m.at, m.height) = if haunted(m.at, m.height) {
                round
            } else {
                standing(inside(m.at), m.height, m.health > 0.)
            };
        }
        for l in &mut self.lives {
            if let Some(u) = &mut l.undead {
                (u.at, u.height) = standing(inside(u.at), u.height, u.health > 0.);
            }
        }
        for c in self.herds.iter_mut().filter_map(|h| h.coming.as_mut()) {
            (c.at, c.lift) = standing(inside(c.at), c.lift, true);
        }
        // The world lays its own goods into corners too, and counts them there.
        let own = start::goods(&Numbers::default());
        for l in &mut self.things {
            let same = |p: &Loose| {
                p.info().id == l.thing.id
                    && p.at.distance(l.at) < 0.01
                    && (p.lift - l.height).abs() < 0.01
            };
            if l.age != 0 || !own.iter().any(same) {
                (l.at, l.height) = resettled(inside(l.at), l.height);
            }
        }
        for c in &mut self.drops {
            let (at, lift) = resettled(inside(c.at), c.height);
            if at != c.at || lift != c.height {
                // The middle of a log lies above the floor.
                (c.at, c.height) = (at, lift + 0.18);
            }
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
        let mut this = self.moved();
        if this.built == 0 {
            this.look_after();
        }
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
            // A furnace may have moved with its house. If there is none near by its heat is gone.
            let far = |b: &Bench| b.at.xz().distance(h.at);
            let all = BENCHES.iter().enumerate();
            let near = all.filter(|(_, b)| b.station == Station::Furnace && far(b) < 30.);
            if let Some((bench, _)) = near.min_by(|a, b| far(a.1).total_cmp(&far(b.1))) {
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
                            && b.mind.as_ref().is_some_and(|m| {
                                near(play.herds[m.home].at)
                                    == near(home_now(&saved.kind, saved.home))
                            })
                    })
            });
            let (at, lift) = settled(inside(saved.at), saved.height);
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
            .map(|l| {
                (
                    (l.kind.as_str(), near(home_now(&l.kind, l.home)), l.member),
                    l,
                )
            })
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
                (p.at, p.lift) = settled(inside(u.at), u.height);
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
                let home = home_now(&lost.kind, lost.at);
                let coming = lost.coming.map(|c| coming_now(c, lost.at, home));
                let fighters = &mut play.fighters;
                beasts::lose(
                    actors,
                    fighters,
                    &play.herds,
                    n,
                    kind,
                    home,
                    lost.member,
                    back,
                    coming,
                );
            }
        }
        play.land.drops = (this.drops.into_iter())
            .map(|c| {
                let y = if c.height.is_finite() { c.height } else { 0. };
                let (at, lift) = settled(inside(c.at), y);
                let y = y.max(lift);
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
            let (at, lift) = settled(inside(l.at), l.height);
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
        Pupil::resumed(p.first, done).had(p.given.unwrap_or(0), p.plucked)
    });
    let back = body.pupil.as_ref().and_then(|p| p.back);
    f.back = back.map(|(x, y, lift)| (inside(Vec2::new(x, y)), lift));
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
    // The lessons were in the Old Bell before.
    let moves = body.pupil.as_ref().is_some_and(|p| p.given.is_none())
        && health > 0.
        && crate::sim::bell::inside(body.at);
    let apart = |p: Vec2| actors.iter().all(|a| a.hp <= 0. || a.at.distance(p) > 1.2);
    let up = foot::nearest(crate::sim::bell::WAKE, apart).filter(|_| moves);
    let at = up.map_or(inside(body.at), |p| p.0);
    let dir = unit(body.facing);
    let mut a = Actor::new(at, dir, Shape::Person);
    (a.hp, a.lift) = (health, up.map_or_else(|| risen(at, body.height), |p| p.1));
    if let Some(ghost) = free.filter(|_| health <= 0.) {
        // Something may stand there that did not when its owner left.
        let at = grave_place(at, Vec2::Y, actors, &play.graves, &play.land);
        let mut g = Ghost::new(&a, f, inside(ghost.at), false);
        (g.me.dir, g.me.lift) = (unit(ghost.facing), risen(g.me.at, ghost.height));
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
        // A body keeps its place, even against a rock. But where the caves are closed now nobody finds it.
        let free = |p: Vec2| crate::sim::stay::clear_at(p, a.lift, &play.land, actors);
        let walled = cut_off(at, a.lift);
        let room = !walled && WORLD.room(at, a.lift) && (a.lift > 1. || free(at));
        if (body.pose.is_none() || walled) && !room {
            let beside = WORLD
                .beside(at, a.lift)
                .filter(|p| free(*p) && !cut_off(*p, a.lift));
            let beside = beside.map(|p| (p, WORLD.stand(p, a.lift)));
            (a.at, a.lift) = (beside.or_else(|| foot::dry(at, a.lift, free)))
                .unwrap_or((START, WORLD.stand(START, 0.)));
        }
        if health <= 0. {
            let ghost = body.ghost.as_ref().filter(|_| !walled);
            let from = ghost.map_or(a.at, |g| inside(g.at));
            let mut g = Ghost::new(&a, f, from, true);
            if let Some(ghost) = ghost {
                (g.me.dir, g.me.lift) = (unit(ghost.facing), risen(g.me.at, ghost.height));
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

#[cfg(test)]
mod ground;
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{build::TOWN, sim::beasts::HERDS, terrain::CRATER};
    use std::f32::consts::TAU;

    /// Whether somebody on foot gets there on its own floor, above ground or below.
    fn reached(p: Vec2, lift: f32) -> bool {
        WORLD.room(p, lift)
            && foot::dry(p, lift, |_| true)
                .is_some_and(|(q, there)| q.distance(p) < 0.7 && (there - lift).abs() < 0.45)
    }
    /// Only for houses that were rebuilt: `reached` knows no floor above the ground, and they have some.
    fn reached_in_a_house(p: Vec2, lift: f32) -> bool {
        WORLD.room(p, lift)
            && foot::near(p, lift, |_| true)
                .is_some_and(|(q, there)| q.distance(p) < 0.7 && (there - lift).abs() < 0.45)
    }
    /// Things and logs there may also lie on a table. Whoever lives, and the undead, stand on foot.
    fn fetched_or_reached_in_a_house(what: &str, p: Vec2, lift: f32) -> bool {
        reached_in_a_house(p, lift)
            || matches!(what, "thing" | "log") && lift > -0.2 && at_hand(p, lift)
    }
    /// A hand reaches onto a table.
    fn at_hand(p: Vec2, lift: f32) -> bool {
        let level = |_, y| crate::sim::solid::level(y, lift);
        foot::close(p, lift, items::PICKUP_REACH, level).is_some()
    }
    /// Everything that a save can hold lies at these places, and has to come out where it can be
    /// reached. Gives how many of them lie in rock now.
    fn wakes(places: &[Vec2], height: f32, most: f32) -> usize {
        woken(places, height, most, 1, |_, p, lift| reached(p, lift))
    }
    /// The same from a file with this `built`, and with a check of its own for where they come out.
    fn woken(
        places: &[Vec2],
        height: f32,
        most: f32,
        built: u32,
        there: fn(&str, Vec2, f32) -> bool,
    ) -> usize {
        const MANY: usize = 8;
        let homes = |kind: Beast| -> Vec<(Vec2, usize)> {
            let herds = HERDS.iter().filter(|h| h.kind == kind);
            herds.flat_map(|h| (0..4).map(|m| (h.at, m))).collect()
        };
        let (donkeys, zombies) = (homes(Beast::Donkey), homes(Beast::Zombie));
        let parts: Vec<Part> = (0..MANY)
            .map(|i| Part {
                name: format!("Ash {i}"),
                at: START,
                dir: Vec2::X,
                human: i,
                kit: vec![],
                runes: 0,
                skills: Default::default(),
            })
            .collect();
        let blank = Moment::of(
            Server::river(&parts).snapshot(),
            &Ages::default(),
            &Strange::default(),
        );
        let mut walled = 0;
        for some in places.chunks(MANY) {
            let mut m = blank.clone();
            m.built = built;
            for (i, &at) in some.iter().enumerate() {
                walled += usize::from(!WORLD.room(at, risen(at, height)));
                m.drops.push(Chunk {
                    wood: true,
                    at,
                    height: height + 0.2,
                    angle: 0.,
                    age: 0,
                });
                m.things.push(Lying {
                    at,
                    height,
                    age: 0,
                    thing: Item {
                        id: "Z05".into(),
                        count: 1,
                        ..Default::default()
                    },
                });
                m.mounts.push(Companion {
                    owner: parts[i].name.clone(),
                    kind: Beast::Donkey.name().into(),
                    member: Some(donkeys[i].1),
                    home: donkeys[i].0,
                    at,
                    facing: Vec2::X,
                    height,
                    health: 20.,
                    stamina: 10.,
                    metres: 0.,
                    fallen: 0,
                    rest: 0,
                    following: false,
                    pack: vec![],
                });
                m.lives.push(Life {
                    kind: Beast::Zombie.name().into(),
                    home: zombies[i].0,
                    member: zombies[i].1,
                    lot: 1,
                    wary: 0,
                    undead: Some(Undead {
                        bones: Default::default(),
                        at,
                        height,
                        health: 0.,
                        dead: 0.1,
                    }),
                });
                let body = m.people.get_mut(&parts[i].name).unwrap();
                (body.at, body.height, body.health) = (at, height, 0.);
                body.arrives = false;
                body.pupil = None;
                body.ghost = Some(Spirit {
                    kind: Haunt::Free,
                    at,
                    height,
                    facing: Vec2::X,
                });
            }
            let server = m.wake(parts.clone(), MANY).0;
            let s = server.snapshot();
            let play = s.play.as_ref().unwrap();
            let mut farthest = 0_f32;
            // Animals and people do not wake up in the mansion.
            let home = |at| if haunted(at, height) { ROUND } else { at };
            let is_near = |what: &str, p: Vec2, lift: f32, at: Vec2, most: f32| {
                assert!(there(what, p, lift), "{what} {at}: {p} {lift}");
                let below = |lift| crate::terrain::cave::below(p, lift);
                assert_eq!(below(lift), below(height), "{what} {at}: {p} {lift}");
                assert!(p.distance(at) < most, "{what} {at}: {p}");
            };
            assert_eq!(play.land.drops.len(), some.len());
            // Other things of the world lie among them.
            let mine = |l: &&items::Loose| l.thing.item == items::index("Z05").unwrap();
            let things: Vec<_> = play.items.iter().filter(mine).collect();
            assert_eq!(things.len(), some.len());
            for (i, &at) in some.iter().enumerate() {
                let log = play.land.drops[i].at;
                is_near("log", log.xz(), WORLD.stand(log.xz(), log.y), at, most);
                if height == 0. {
                    assert!(log.y >= TERRAIN.hill(log.xz()), "log {at}: {log}");
                }
                let thing = things[i];
                is_near("thing", thing.at, thing.lift, at, most);
                let mount = |f: &crate::sim::Fighter| {
                    f.mount.as_ref().is_some_and(|m| m.owner == parts[i].name)
                };
                let id = play.fighters.iter().position(mount).unwrap();
                is_near("mount", s.actors[id].at, s.actors[id].lift, home(at), most);
                let dead = |f: &crate::sim::Fighter| {
                    f.beast.as_ref().is_some_and(|b| {
                        b.kind == Beast::Zombie
                            && b.member == zombies[i].1
                            && play.herds[b.mind.as_ref().unwrap().home].at == zombies[i].0
                    })
                };
                let id = play.fighters.iter().position(dead).unwrap();
                is_near("undead", s.actors[id].at, s.actors[id].lift, at, most);
                let grave = play.graves.iter().find(|g| g.owner == i).unwrap();
                let before = grave.stand();
                // It needs open and level ground, and lies under the sky wherever somebody fell.
                let lift = WORLD.stand(before, 0.);
                assert!(reached(before, lift) && lift > -0.2, "grave {at}: {before}");
                // Over the caves the hills are steep, and the next level place can be far.
                let far = before.distance(home(at));
                assert!(height < 0. || far < most + 12., "grave {at}: {before}");
                assert!(far < 90., "grave {at}: {before}");
                farthest = farthest.max(far);
            }
            println!("farthest grave {farthest:.0} m");
        }
        walled
    }
    fn round_the_pit() -> Vec<Vec2> {
        let pit = TERRAIN.pit.as_ref().unwrap();
        let at = |i| {
            let angle = i as f32 * TAU / 24.;
            let s = pit.spoke(angle);
            [s.foot + 0.7, s.foot + 1.9, s.back() + 0.7, s.back() + 1.9]
                .map(|far| CRATER + Vec2::from_angle(angle) * far)
        };
        (0..24).flat_map(at).collect()
    }
    /// A ghost goes through walls, but nobody should see one sunk in the ground.
    #[test]
    fn ghosts_come_out_of_the_walls_of_the_pit() {
        let (parts, blank) = one();
        let mut raised = 0;
        let mut sunk = vec![];
        for at in round_the_pit() {
            let ground = TERRAIN.hill(at);
            raised += usize::from(ground > 0.5);
            for kind in [Haunt::Free, Haunt::Bound] {
                let mut m = blank.clone();
                let body = m.people.get_mut("Ash").unwrap();
                (body.at, body.height, body.health) = (at, 0., 0.);
                body.arrives = false;
                body.pupil = None;
                body.ghost = Some(Spirit {
                    kind,
                    at,
                    height: 0.,
                    facing: Vec2::X,
                });
                let mut server = m.wake(parts.clone(), 1).0;
                for t in 0..30 {
                    let s = server.snapshot();
                    let g = s.play.as_ref().unwrap().fighters[0].ghost.as_ref().unwrap();
                    let deep = TERRAIN.hill(g.me.at) - g.me.lift;
                    if deep > 0.05 {
                        sunk.push((matches!(kind, Haunt::Bound), at, t, deep));
                    }
                    server.play_step([crate::sim::Pad::default()]);
                }
            }
        }
        assert!(raised > 40, "only {raised} places were raised");
        assert!(
            sunk.is_empty(),
            "{} moments, {:?}",
            sunk.len(),
            &sunk[..9.min(sunk.len())]
        );
    }
    /// The land was level where the walls and the rim of the pit are now.
    #[test]
    fn mounts_undead_logs_and_graves_come_out_of_the_walls_of_the_pit() {
        let walled = wakes(&round_the_pit(), 0., 6.);
        assert!(walled > 40, "only {walled} places lie in a wall");
    }
    /// The caves had other ways and halls before, and much of them is rock now.
    #[test]
    fn graves_things_mounts_and_undead_come_out_of_the_new_rock_below() {
        use crate::terrain::cave::{FLOOR, PLAN};
        const WAYS: &[&[[f32; 2]]] = &[
            &[
                [-132., -12.],
                [-165., -60.],
                [-215., -105.],
                [-262., -150.],
                [-318., -190.],
            ],
            &[
                [-318., -190.],
                [-300., -262.],
                [-262., -330.],
                [-250., -372.],
            ],
            &[
                [-318., -190.],
                [-385., -212.],
                [-452., -222.],
                [-505., -236.],
            ],
            &[[-318., -190.], [-352., -120.], [-415., -60.], [-452., -8.]],
            &[[-215., -105.], [-238., -40.], [-262., 30.], [-276., 84.]],
            &[[-276., 84.], [-300., 92.], [-326., 112.]],
        ];
        // Their middles, and how far they went.
        const HALLS: &[([f32; 2], f32)] = &[
            ([-318., -190.], 30.),
            ([-215., -105.], 15.),
            ([-250., -372.], 22.),
            ([-505., -236.], 15.),
            ([-452., -8.], 15.),
            ([-276., 84.], 14.),
            ([-385., -212.], 12.),
            ([-262., 30.], 10.),
            ([-326., 112.], 11.),
        ];
        let along = WAYS.iter().flat_map(|w| w.windows(2)).flat_map(|w| {
            let [a, b] = [w[0], w[1]].map(Vec2::from);
            let n = (a.distance(b) / 5.) as usize;
            (0..n).map(move |i| a.lerp(b, i as f32 / n as f32))
        });
        let round = HALLS.iter().flat_map(|&(at, far)| {
            (0..32).map(move |i| {
                let far = far * [0.94, 0.7][i % 2];
                Vec2::from(at) + Vec2::from_angle(i as f32 * TAU / 32.) * far
            })
        });
        let places: Vec<Vec2> = along.chain(round).filter(|p| !PLAN.under(*p)).collect();
        println!("{} places that are rock now", places.len());
        assert!(places.len() > 60);
        assert_eq!(wakes(&places, FLOOR, 26.), places.len());
    }

    fn one() -> (Vec<Part>, Moment) {
        let parts = vec![Part {
            name: "Ash".into(),
            at: START,
            dir: Vec2::X,
            human: 0,
            kit: vec![],
            runes: 0,
            skills: Default::default(),
        }];
        let server = Server::river(&parts);
        let m = Moment::of(server.snapshot(), &Ages::default(), &Strange::default());
        (parts, m)
    }
    /// The members of the herd that lives here, by their numbers in the world.
    fn members(s: &crate::sim::Snapshot, kind: Beast, home: Vec2) -> Vec<usize> {
        let play = s.play.as_ref().unwrap();
        let of = |f: &crate::sim::Fighter| {
            f.beast.as_ref().is_some_and(|b| {
                b.kind == kind && (b.mind.as_ref()).is_some_and(|m| play.herds[m.home].at == home)
            })
        };
        let all = play.fighters.iter().enumerate();
        all.filter(|(_, f)| of(f)).map(|(i, _)| i).collect()
    }
    #[test]
    fn herds_that_moved_keep_their_lives_and_their_deaths() {
        let (parts, blank) = one();
        for (kind, old, new) in MOVED {
            let herd = HERDS.iter().find(|h| h.kind == kind && h.at == new);
            let below = herd.expect("it lives there").lift < 0.;
            assert!(!HERDS.iter().any(|h| h.kind == kind && h.at == old));
            // Alive: an old save knows how often each has come back.
            let mut m = blank.clone();
            m.lives.retain(|l| l.home.distance(new) > 1.);
            m.lives.push(Life {
                kind: kind.name().into(),
                home: old,
                member: 0,
                lot: 7,
                wary: 0,
                undead: None,
            });
            let server = m.wake(parts.clone(), 1).0;
            let s = server.snapshot();
            let all = members(s, kind, new);
            assert!(!all.is_empty());
            for &i in &all {
                let a = &s.actors[i];
                assert!(a.hp > 0. && a.at.distance(new) < 18., "{kind:?} {a:?}");
                assert_eq!(crate::terrain::cave::below(a.at, a.lift), below);
                assert!(WORLD.room(a.at, a.lift));
            }
            let again = Moment::of(s, &Ages::default(), &Strange::default());
            let kept = |l: &&Life| l.home.distance(new) < 1. && l.kind == kind.name();
            assert!(again.lives.iter().filter(kept).any(|l| l.lot == 7));
            // Dead, first long before the return and then on the way back at the old place.
            for coming in [false, true] {
                let mut m = blank.clone();
                m.herds.push(Lost {
                    kind: kind.name().into(),
                    at: old,
                    member: Some(0),
                    back: if coming { 0 } else { 9000 },
                    coming: coming.then_some(beasts::Coming {
                        at: old + Vec2::X,
                        lift: crate::terrain::cave::FLOOR,
                        way: Vec2::Y,
                        wait: 60,
                        age: 0,
                        delayed: false,
                        skull: None,
                    }),
                });
                let mut server = m.wake(parts.clone(), 1).0;
                let s = server.snapshot();
                let dead = |s: &crate::sim::Snapshot| {
                    let gone = |i: &usize| s.actors[*i].hp <= 0.;
                    members(s, kind, new).into_iter().filter(gone).count()
                };
                assert_eq!(dead(s), 1, "{kind:?} {coming}");
                if !coming {
                    continue;
                }
                for _ in 0..1200 {
                    server.play_step([crate::sim::Pad::default()]);
                }
                let s = server.snapshot();
                assert_eq!(dead(s), 0, "{kind:?} never came back");
                for i in members(s, kind, new) {
                    let a = &s.actors[i];
                    assert!(a.at.distance(new) < 24., "{kind:?} {a:?}");
                    assert_eq!(crate::terrain::cave::below(a.at, a.lift), below);
                }
            }
        }
    }
    #[test]
    fn whoever_fell_in_new_rock_lies_where_friends_get_to_them() {
        use crate::terrain::cave::{self, FLOOR, PLAN};
        let (parts, blank) = one();
        let server = Server::river(&parts);
        let s = server.snapshot();
        let me = &s.actors[0];
        let stands = s.play.as_ref().unwrap().fighters[0].joints(me, s.tick);
        for at in [
            vec2(-350., -201.),
            vec2(-345., -138.),
            vec2(-292.2, -171.5),
            // This one is free, and the body stays where it was.
            vec2(-318., -190.),
        ] {
            let walled = !PLAN.under(at);
            assert_eq!(walled, at != vec2(-318., -190.), "{at}");
            let mut m = blank.clone();
            let body = m.people.get_mut("Ash").unwrap();
            (body.at, body.height, body.health) = (at, FLOOR, 0.);
            body.arrives = false;
            body.pupil = None;
            body.ghost = Some(Spirit {
                kind: Haunt::Bound,
                at,
                height: FLOOR,
                facing: Vec2::X,
            });
            let off = vec3(at.x - me.at.x, FLOOR - me.lift + 0.02, at.y - me.at.y);
            body.pose = Some(Pose {
                joints: stands.iter().map(|j| (*j + off).to_array()).collect(),
                head: [0., 0., 0., 1.],
                still: false,
            });
            let mut server = m.wake(parts.clone(), 1).0;
            for _ in 0..180 {
                let s = server.snapshot();
                let me = &s.actors[0];
                assert!(
                    PLAN.under(me.at) && cave::below(me.at, me.lift),
                    "{at}: {me:?}"
                );
                assert!(
                    me.at.distance(at) < if walled { 26. } else { 2. },
                    "{at}: {me:?}"
                );
                let ghost = s.play.as_ref().unwrap().fighters[0].ghost.as_ref().unwrap();
                assert!(PLAN.under(ghost.me.at), "{at}: {}", ghost.me.at);
                server.play_step([crate::sim::Pad::default()]);
            }
            let me = &server.snapshot().actors[0];
            assert!(reached(me.at, WORLD.stand(me.at, me.lift)), "{at}: {me:?}");
        }
    }
    /// Places at and in everything that stands below, for the floor was free there before.
    fn at_things_below() -> Vec<Vec2> {
        let round = |m: &crate::terrain::Landmark| {
            let (at, far) = (m.at, m.radius());
            let side = (0..6).map(move |i| Vec2::from_angle(i as f32 * TAU / 6.));
            std::iter::once(at).chain(side.map(move |d| at + d * far * 0.55))
        };
        let all = TERRAIN.buried.iter().filter(|m| m.radius() > 0.6);
        let all = all.flat_map(round).filter(|p| {
            crate::terrain::cave::PLAN.under(*p) && crate::terrain::cave::drop(*p) == 0.
        });
        all.collect()
    }
    #[test]
    fn everything_saved_comes_out_of_what_stands_below_now() {
        let places = at_things_below();
        let walled = wakes(&places, crate::terrain::cave::FLOOR, 16.);
        println!("{} places, {walled} of them blocked", places.len());
        assert!(walled > 100, "only {walled} places are blocked");
    }
    #[test]
    fn whoever_was_saved_where_something_stands_now_wakes_beside_it() {
        use crate::terrain::cave;
        let (parts, blank) = one();
        let mut stuck = vec![];
        for at in at_things_below().into_iter().step_by(3) {
            let mut m = blank.clone();
            let body = m.people.get_mut("Ash").unwrap();
            (body.at, body.height) = (at, cave::FLOOR);
            body.arrives = false;
            body.pupil = None;
            let server = m.wake(parts.clone(), 1).0;
            let me = &server.snapshot().actors[0];
            let free = cave::below(me.at, me.lift) && WORLD.room(me.at, me.lift);
            if !free || !reached(me.at, WORLD.stand(me.at, me.lift)) || me.at.distance(at) > 16. {
                stuck.push((at, me.at, me.lift));
            }
        }
        assert!(stuck.is_empty(), "{stuck:?}");
    }
    #[test]
    fn whoever_was_saved_in_new_rock_wakes_in_a_passage() {
        use crate::terrain::cave;
        let (parts, blank) = one();
        // The old middle lines of the caves, and places in halls that are smaller now.
        let mut walled = 0;
        for at in [
            vec2(-320., -249.),
            vec2(-418., -218.),
            vec2(-350., -201.),
            vec2(-303., -178.),
            vec2(-345., -138.),
            vec2(-252., 0.),
            vec2(-270., 57.),
            vec2(-512., -260.),
            vec2(-452., -222.),
            vec2(-318., -168.),
        ] {
            walled += usize::from(!cave::PLAN.under(at));
            let mut m = blank.clone();
            let body = m.people.get_mut("Ash").unwrap();
            (body.at, body.height) = (at, cave::FLOOR);
            body.arrives = false;
            body.pupil = None;
            m.drops.push(Chunk {
                wood: true,
                at,
                height: cave::FLOOR + 0.2,
                angle: 0.,
                age: 0,
            });
            let server = m.wake(parts.clone(), 1).0;
            let s = server.snapshot();
            let me = &s.actors[0];
            assert!(
                cave::below(me.at, me.lift) && WORLD.room(me.at, me.lift),
                "{at}: {me:?}"
            );
            assert!(me.at.distance(at) < 26., "{at}: {}", me.at);
            let log = s.play.as_ref().unwrap().land.drops[0].at;
            assert!(cave::PLAN.under(log.xz()) && log.y < -1.75, "{at}: {log}");
        }
        assert!(walled > 2, "only {walled} places lie in rock");
    }
    /// Pit and cave once more from an old file, with the same strict check.
    #[test]
    fn everything_from_an_old_file_comes_out_of_the_pit_and_what_stands_below() {
        let strict = |_: &str, p: Vec2, lift: f32| reached(p, lift);
        woken(&round_the_pit(), 0., 6., 0, strict);
        let below = crate::terrain::cave::FLOOR;
        woken(&at_things_below(), below, 16., 0, strict);
    }
    /// Every place on a grid over a stretch of land where something was built, on every floor.
    fn grid(low: Vec2, high: Vec2, pace: f32, floors: usize) -> Vec<(Vec2, f32)> {
        let n = ((high - low) / pace).as_ivec2();
        let all = (0..=n.x).flat_map(|x| (0..=n.y).map(move |z| vec2(x as f32, z as f32)));
        let all: Vec<_> = all.map(|p| low + (p + 0.37) * pace).collect();
        let open = |p: &&Vec2| TERRAIN.cliff(**p).is_none() && depth_at(**p, 0.) == 0.;
        let floor = |f| (all.iter().filter(open)).map(move |p| (*p, f as f32 * 3.));
        let built = |p: &(Vec2, f32)| rebuilt(p.0, p.1, 1.);
        (0..floors).flat_map(floor).filter(built).collect()
    }
    const CASTLE: [Vec2; 2] = [vec2(79., -22.5), vec2(123., 15.)];
    const MANSION: [Vec2; 2] = [vec2(-580., -247.), vec2(-520., -186.)];
    fn houses() -> impl Iterator<Item = (String, Vec<(Vec2, f32)>)> {
        let others = TOWN
            .iter()
            .filter(|t| t.is_building() && t.label != "mansion");
        let others = others.map(|t| {
            let far = Vec2::splat(t.reach.min(24.));
            let floors = t.site.plan.storeys.len() + 1;
            let all = grid(t.middle() - far, t.middle() + far, 0.8, floors);
            (t.label.clone(), all)
        });
        [("castle", CASTLE, 7), ("mansion", MANSION, 4)]
            .into_iter()
            .map(|(n, [low, high], floors)| (n.to_string(), grid(low, high, 0.6, floors)))
            .chain(others)
    }
    /// By hand, for these are things only, and they lie on tables and shelves too.
    #[test]
    fn whatever_lay_at_a_house_can_be_fetched() {
        let mut wrong = vec![];
        for (name, places) in houses() {
            let (mut moved, mut farthest) = (0, (0_f32, Vec2::ZERO));
            for &(at, height) in &places {
                let (p, lift) = resettled(at, height);
                let far = p.distance(at);
                moved += usize::from(far > 0.01);
                farthest = if far > farthest.0 {
                    (far, at)
                } else {
                    farthest
                };
                let still = resettled(p, lift);
                let rests = still.0.distance(p) < 0.01 && (still.1 - lift).abs() < 0.2;
                if !at_hand(p, lift) || far > 9. || !rests {
                    wrong.push((name.clone(), at, height, p, lift, still));
                }
            }
            println!(
                "{name}: {} places, {moved} moved, {farthest:?}",
                places.len()
            );
        }
        assert!(
            wrong.is_empty(),
            "{}: {:?}",
            wrong.len(),
            &wrong[..wrong.len().min(12)]
        );
    }
    /// The wider check, for both have upper floors and tables.
    #[test]
    fn logs_mounts_undead_and_graves_come_out_of_the_castle_and_the_mansion() {
        for ([low, high], floors) in [(CASTLE, 7), (MANSION, 4)] {
            for f in 0..floors {
                let all = grid(low, high, if f < 3 { 5. } else { 9. }, floors);
                let all = all.into_iter().filter(|p| p.1 == f as f32 * 3.);
                let places: Vec<_> = all.map(|p| p.0).collect();
                let there = fetched_or_reached_in_a_house;
                let walled = woken(&places, f as f32 * 3., 24., 0, there);
                println!(
                    "floor {f}: {} places, {walled} of them blocked",
                    places.len()
                );
            }
        }
    }
    /// The wider check, for there are upper floors. Nobody here may pass by a hand's reach.
    #[test]
    fn slain_and_living_stand_on_foot_all_over_the_castle_and_the_mansion() {
        let mut wrong = vec![];
        for (name, [low, high], floors) in [("castle", CASTLE, 7), ("mansion", MANSION, 4)] {
            let all = grid(low, high, 0.6, floors);
            for (who, lives) in [("living", true), ("slain", false)] {
                let (mut n, mut moved, mut far) = (0, 0, 0_f32);
                // Only the slain undead stay in the mansion.
                for &(at, height) in all.iter().filter(|p| !lives || !haunted(p.0, p.1)) {
                    let (p, lift) = standing(at, height, lives);
                    n += 1;
                    moved += usize::from(p != at || (lift - height).abs() > 0.12);
                    far = far.max(p.distance(at));
                    if !reached_in_a_house(p, lift) || p.distance(at) > 9. {
                        wrong.push((name, who, at, height, p, lift));
                    }
                }
                println!("{name}, {who}: {n} places, {moved} moved, farthest {far:.1} m");
                assert!(n > 900);
            }
        }
        assert!(
            wrong.is_empty(),
            "{}: {:?}",
            wrong.len(),
            &wrong[..wrong.len().min(12)]
        );
    }
    /// The wider check, for there are upper floors. Then the bodies fall for three seconds and may roll
    /// against a wall, and a friend on foot has to raise them there. That takes time, so only every
    /// seventh place of the same grid.
    #[test]
    fn friends_get_to_whoever_is_down_in_the_castle_and_the_mansion() {
        use crate::sim::{Action, Spell};
        const MANY: usize = 60;
        // Staff, book and pages.
        const FULL: [&str; 3] = ["A03", "G02", "X04"];
        let (one, blank) = one();
        let server = Server::river(&one);
        let s = server.snapshot();
        let me = &s.actors[0];
        let stands = s.play.as_ref().unwrap().fighters[0].joints(me, s.tick);
        let mut wrong = vec![];
        for (name, [low, high], floors) in [("castle", CASTLE, 7), ("mansion", MANSION, 4)] {
            let places: Vec<_> = grid(low, high, 0.6, floors)
                .into_iter()
                .step_by(7)
                .collect();
            assert!(places.len() > 500);
            let (mut tried, mut farthest) = (0, 0_f32);
            // Far from each other, for one Revive raises all who lie near.
            let groups = places.len().div_ceil(MANY);
            for group in 0..groups {
                let mut some: Vec<_> = places.iter().copied().skip(group).step_by(groups).collect();
                // All who were in the mansion come to one place.
                let mut first = true;
                some.retain(|p| !haunted(p.0, p.1) || std::mem::take(&mut first));
                let n = some.len();
                tried += n;
                let part = |i: usize| Part {
                    name: format!("Ash {i}"),
                    kit: if i < n { vec![] } else { FULL.to_vec() },
                    runes: if i < n { 0 } else { 100 },
                    ..one[0].clone()
                };
                let parts: Vec<Part> = (0..2 * n).map(part).collect();
                let mut m = blank.clone();
                m.built = 0;
                let body = m.people.remove("Ash").unwrap();
                for (p, &(at, height)) in parts.iter().zip(&some) {
                    let off = vec3(at.x - me.at.x, height - me.lift + 0.02, at.y - me.at.y);
                    let body = Body {
                        at,
                        height,
                        health: 0.,
                        arrives: false,
                        pupil: None,
                        ghost: Some(Spirit {
                            kind: Haunt::Bound,
                            at,
                            height,
                            facing: Vec2::X,
                        }),
                        pose: Some(Pose {
                            joints: stands.iter().map(|j| (*j + off).to_array()).collect(),
                            head: [0., 0., 0., 1.],
                            still: false,
                        }),
                        ..body.clone()
                    };
                    m.people.insert(p.name.clone(), body);
                }
                let mut server = m.wake(parts, 2 * n).0;
                for (&(at, height), a) in some.iter().zip(&server.snapshot().actors) {
                    assert!(a.hp <= 0., "{at} {height}: {a:?}");
                    if !reached_in_a_house(a.at, WORLD.stand(a.at, a.lift)) {
                        wrong.push((name, "wakes", at, height, a.at, a.lift));
                    }
                }
                let idle = vec![crate::sim::Pad::default(); 2 * n];
                for _ in 0..180 {
                    server.play_step(idle.clone());
                }
                let (actors, play) = server.stage();
                for i in 0..n {
                    let (at, lift) = (actors[i].at, actors[i].lift);
                    let level = |q, y: f32| (y - lift).abs() < 0.45 && WORLD.passes(at, q, lift);
                    let Some((q, y)) = foot::close(at, lift, 0.7, level) else {
                        wrong.push((name, "nobody gets there", some[i].0, some[i].1, at, lift));
                        continue;
                    };
                    farthest = farthest.max(q.distance(at));
                    (actors[n + i].at, actors[n + i].lift) = (q, y);
                    play.fighters[n + i].previous_at = q;
                    play.fighters[n + i].pupil = None;
                }
                for _ in 0..60 {
                    let mut pads = idle.clone();
                    for i in 0..n {
                        pads[n + i].aim = server.snapshot().actors[i].at;
                        pads[n + i].action = Some(Action::Cast(Spell::Revive));
                        pads[n + i].power = 1;
                    }
                    server.play_step(pads);
                }
                for (&(at, height), a) in some.iter().zip(&server.snapshot().actors) {
                    if a.hp <= 0. {
                        wrong.push((name, "stays down", at, height, a.at, a.lift));
                    }
                }
            }
            println!("{name}, down: {tried} places, friends stand at most {farthest:.2} m away");
        }
        assert!(
            wrong.is_empty(),
            "{}: {:?}",
            wrong.len(),
            &wrong[..wrong.len().min(12)]
        );
    }
    /// Many people, each saved at one of these places.
    fn sleepers(places: &[(Vec2, f32)], built: u32) -> Vec<(Vec2, f32, Actor)> {
        let mut woken = vec![];
        for some in places.chunks(120) {
            let (one, blank) = one();
            let part = |i| Part {
                name: format!("Ash {i}"),
                ..one[0].clone()
            };
            let parts: Vec<Part> = (0..some.len()).map(part).collect();
            let mut m = blank.clone();
            m.built = built;
            let body = Body {
                arrives: false,
                pupil: None,
                ..m.people.remove("Ash").unwrap()
            };
            for (p, &(at, height)) in parts.iter().zip(some) {
                let body = Body {
                    at,
                    height,
                    ..body.clone()
                };
                m.people.insert(p.name.clone(), body);
            }
            let mut server = m.wake(parts, some.len()).0;
            let first = server.snapshot().actors[..some.len()].to_vec();
            for _ in 0..40 {
                server.play_step(vec![crate::sim::Pad::default(); some.len()]);
            }
            for ((&(at, height), a), b) in some.iter().zip(first).zip(&server.snapshot().actors) {
                assert!(a.lift - b.lift < 0.5, "{at} {height} falls: {a:?} {b:?}");
                woken.push((at, height, a));
            }
        }
        woken
    }
    #[test]
    fn whoever_slept_at_a_house_wakes_where_one_can_walk_away() {
        let mut wrong = vec![];
        for (name, places) in houses() {
            let step = if places.len() > 4000 { 9 } else { 5 };
            let some: Vec<_> = places.into_iter().step_by(step).collect();
            for (at, height, a) in sleepers(&some, 0) {
                let floor = WORLD.stand(a.at, a.lift);
                let home = if haunted(at, height) { ROUND } else { at };
                // One steps down from a block.
                let off = |_, y: f32| (y - floor).abs() < 0.7;
                if foot::close(a.at, floor, 0.7, off).is_none() || a.at.distance(home) > 9. {
                    wrong.push((name.clone(), at, height, a.at, a.lift));
                }
            }
        }
        assert!(
            wrong.is_empty(),
            "{}: {:?}",
            wrong.len(),
            &wrong[..wrong.len().min(12)]
        );
    }
    /// The wood where the mansion stands was a good place to rest.
    #[test]
    fn whoever_slept_where_the_mansion_stands_now_wakes_before_its_portal() {
        let [low, high] = MANSION;
        let house = TOWN.iter().find(|t| t.label == "mansion").unwrap();
        let indoors = |p| house.inside(p, 0);
        let mut inside = 0;
        for (at, _, a) in sleepers(&grid(low, high, 3., 1), 0) {
            let house = haunted(at, 0.);
            inside += usize::from(house);
            assert!(!indoors(a.at), "{at}: {}", a.at);
            assert!(!house || !haunted(a.at, a.lift), "{at}: {}", a.at);
            let far = a.at.distance(if house { ROUND } else { at });
            assert!(far < 9., "{at}: {}", a.at);
        }
        assert!(inside > 60, "{inside}");
        // Who rests there today stays.
        let hall = [(vec2(-549.9, -227.2), 0.)];
        assert!(indoors(sleepers(&hall, 1)[0].2.at));
    }
    /// The world lays its goods on tables and into corners, and they stay there.
    #[test]
    fn goods_of_the_world_stay_where_it_puts_them() {
        let (parts, blank) = one();
        let list = start::goods(&Numbers::default());
        let mut m = Moment {
            people: blank.people,
            built: 0,
            ..Moment::new()
        };
        for _ in 0..2 {
            let (server, ages, strange, _) = m.wake(parts.clone(), 1);
            let s = server.snapshot();
            let items = &s.play.as_ref().unwrap().items;
            assert_eq!(items.len(), list.len());
            for l in &list {
                let same = |t: &&Loose| t.item == l.item && t.at == l.at && t.lift == l.lift;
                let there = items.iter().find(same);
                assert_eq!(there.map(|t| ages.of(t)), Some(0), "{} {}", l.at, l.lift);
            }
            let text = serde_json::to_string(&Moment::of(s, &ages, &strange)).unwrap();
            m = serde_json::from_str(&text).unwrap();
        }
    }
    /// Not even by the height of a floorboard, and not out of a stone either.
    #[test]
    fn whatever_lies_where_nothing_was_built_stays() {
        let (parts, blank) = one();
        let mut places = vec![(vec2(83.09, 19.31), 0.)];
        let round = |mid: Vec2, far: f32, floors: usize| {
            let n = (far / 0.7) as i32;
            let all = (-n..=n).flat_map(move |x| (-n..=n).map(move |z| vec2(x as f32, z as f32)));
            all.map(move |p| mid + p * 0.7 + 0.21)
                .flat_map(move |p| (0..floors).map(move |f| (p, f as f32 * 3.)))
        };
        for t in TOWN.iter().filter(|t| t.is_building()) {
            places.extend(round(t.middle(), t.reach, t.site.plan.storeys.len()));
        }
        places.extend(rings().iter().flat_map(|c| round(c.at, 4., 1)));
        let boards = |(p, y): (Vec2, f32)| [(p, y), (p, WORLD.stand(p, y))];
        let same = |p: &(Vec2, f32)| {
            let free = !TERRAIN.pit.as_ref().is_some_and(|q| q.covers(p.0));
            free && !rebuilt(p.0, p.1, 1.) && p.1 >= TERRAIN.hill(p.0)
        };
        let places: Vec<_> = places.into_iter().flat_map(boards).filter(same).collect();
        println!("{} places", places.len());
        assert!(places.len() > 20_000);
        for &(at, lift) in &places {
            assert_eq!(resettled(at, lift), (at, lift));
        }
        // The same with a whole file, for old ones and for those that this game wrote.
        for built in [0, 1] {
            let some: Vec<_> = places.iter().step_by(1 + places.len() / 400).collect();
            let mut m = blank.clone();
            m.built = built;
            let lying = |&&(at, height): &&(Vec2, f32)| Lying {
                at,
                height,
                age: 5,
                thing: Item {
                    id: "Z05".into(),
                    count: 1,
                    ..Default::default()
                },
            };
            m.things = some.iter().map(lying).collect();
            let server = m.wake(parts.clone(), 1).0;
            let items = &server.snapshot().play.as_ref().unwrap().items;
            for &&(at, lift) in &some {
                let there = items.iter().any(|t| t.at == at && t.lift == lift);
                assert!(there, "{built} {at} {lift}");
            }
        }
    }
    /// A world can be older than the ground that the map knows. Nothing says what stood there then.
    #[test]
    fn nobody_from_a_much_older_world_wakes_in_stone() {
        let mut places = vec![];
        for t in TOWN.iter().filter(|t| t.is_building()) {
            let n = (t.reach / 0.9) as i32;
            let all = (-n..=n).flat_map(|x| (-n..=n).map(move |z| vec2(x as f32, z as f32)));
            for p in all.map(|p| t.middle() + p * 0.9 + 0.17) {
                places.extend((0..=t.site.plan.storeys.len()).map(|f| (p, f as f32 * 3.)));
            }
        }
        let odd = |(p, y): &(Vec2, f32)| {
            let floor = WORLD.stand(*p, *y);
            let dry = depth_at(*p, *y) == 0. && TERRAIN.cliff(*p).is_none();
            dry && !rebuilt(*p, *y, 1.) && (!WORLD.room(*p, floor) || y - floor > 0.4)
        };
        let places: Vec<_> = places.into_iter().filter(odd).collect();
        let some: Vec<_> = (places.iter().copied())
            .step_by(1 + places.len() / 2400)
            .collect();
        println!("{} places in stone or in the air", places.len());
        assert!(some.len() > 1000);
        for &(at, height) in &places {
            let (p, lift) = standing(at, height, true);
            assert!(WORLD.room(p, WORLD.stand(p, lift)), "{at} {height}: {p}");
            assert!(
                lift - WORLD.stand(p, lift) <= 0.4,
                "{at} {height}: {p} {lift}"
            );
        }
        for (at, height, a) in sleepers(&some, 0) {
            assert!(
                WORLD.room(a.at, a.lift),
                "{at} {height}: {} {}",
                a.at,
                a.lift
            );
            assert!(a.hp > 0., "{at} {height}");
        }
    }
    /// The file counts as new once somebody has opened it, and others come back only later.
    #[test]
    fn whoever_is_away_when_an_old_world_opens_wakes_safely_later() {
        let (parts, blank) = one();
        let body = blank.people["Ash"].clone();
        // A wall of the castle, a place where the old one had a floor, and the mansion.
        for (at, height) in [
            (vec2(118.63, -6.87), 0.),
            (vec2(83.9, -14.4), 3.1),
            (vec2(-551., -225.), 0.),
        ] {
            let mut m = blank.clone();
            m.built = 0;
            let away = Body {
                at,
                height,
                arrives: false,
                pupil: None,
                ..body.clone()
            };
            m.people.insert("Bo".into(), away);
            let (server, ages, strange, _) = m.wake(parts.clone(), 1);
            let text = Moment::of(server.snapshot(), &ages, &strange);
            let text = serde_json::to_string(&text).unwrap();
            let m: Moment = serde_json::from_str(&text).unwrap();
            assert_eq!(m.built, 1);
            let bo = Part {
                name: "Bo".into(),
                ..parts[0].clone()
            };
            let server = m.wake(vec![parts[0].clone(), bo], 2).0;
            let a = &server.snapshot().actors[1];
            // One of them slept upstairs, so the wider check.
            assert!(
                reached_in_a_house(a.at, a.lift),
                "{at} {height}: {} {}",
                a.at,
                a.lift
            );
            assert!(!haunted(a.at, a.lift), "{at}: {}", a.at);
        }
    }
    /// Trees stood where the walls are now, and the old smithy had its furnace a little farther on.
    #[test]
    fn felled_trees_stay_away_and_furnaces_stay_hot() {
        let (parts, blank) = one();
        let before = Server::river(&parts).snapshot().actors.len();
        let furnace = BENCHES.iter().position(|b| b.station == Station::Furnace);
        let furnace = furnace.unwrap();
        let mut m = blank;
        let places: Vec<_> = grid(CASTLE[0], CASTLE[1], 4., 1);
        m.rooted = (places.iter())
            .map(|&(at, height)| Rooted {
                kind: Kind::Tree,
                at,
                height,
                facing: Vec2::X,
                health: 40.,
                heat: 0.,
                charred: 0.,
                fall: 0,
                logs: 0,
                cuts: vec![],
                pieces: 0,
                gone: 0,
            })
            .collect();
        m.hearths = vec![Hearth {
            at: BENCHES[furnace].at.xz() + vec2(0.4, -0.3),
            pieces: 5,
        }];
        let server = m.wake(parts, 1).0;
        let s = server.snapshot();
        assert_eq!(s.actors.len(), before);
        assert_eq!(s.play.as_ref().unwrap().heat(furnace), 5);
        for a in s.actors.iter().filter(|a| a.kind.rooted()) {
            let [low, high] = CASTLE;
            let castle = a.at.cmpge(low).all() && a.at.cmple(high).all();
            assert!(!castle || a.hp == 100. && WORLD.room(a.at, a.lift), "{a:?}");
        }
    }
}
