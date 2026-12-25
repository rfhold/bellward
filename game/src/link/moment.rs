//! Everything in a world that has a place, as one moment: the land, the things on it, and each
//! body with its gear, its ghost and its grave. One file holds it, so no thing is lost or doubled.
//! Spells in flight are not kept. A body lies again as it lay, but one still falling loses its speed.
use super::{sheet, stand_in::Ages};
use crate::{
    bots::{Haunt, Runes, point},
    sim::{
        Actor, Body as Shape, DT, Ghost, Grave, Part, Server, Snapshot,
        ghost::{grave_place, start_place},
        items::{self, Gear, ITEMS, Loose, MAIN, OFF, PACK_SLOTS, Page, RINGS, Slot, Thing},
        land::{BREAKUP, Damage, Drop, depth},
        rules::{STAMINA, START_RUNES},
    },
};
use glam::{Quat, Vec2, Vec3, vec3};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::BTreeMap;

/// Trees and rocks of one world. With 12 people there was one bit for each in `Effect::affected`.
const ROOTED: usize = 52;
/// Logs and stones on the ground.
const DROPS: usize = 2000;
/// Age in ticks of a grave and of a ghost that were there before: they do not appear anew, but
/// the player is told once more what happened.
const OLD: u32 = 3600;
const THERE: u32 = 60;
const WORN: [&str; 12] = [
    "main", "off", "ammo", "head", "chest", "legs", "feet", "hands", "cape", "ring", "necklace",
    "ring_2",
];

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Moment {
    pub rooted: Vec<Rooted>,
    pub things: Vec<Lying>,
    /// Logs and stones.
    pub drops: Vec<Chunk>,
    /// Seconds since a place in the rows of the grounds was emptied, by item.
    #[serde(default)]
    pub empty: BTreeMap<String, u32>,
    /// By name, also those who are not here now.
    pub people: BTreeMap<String, Body>,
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
    /// Seconds since it was felled.
    #[serde(default, skip_serializing_if = "zero")]
    pub gone: u32,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Lying {
    #[serde(with = "point")]
    pub at: Vec2,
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
    #[serde(with = "point")]
    pub facing: Vec2,
    pub health: f32,
    pub stamina: f32,
    /// What it carries, or what lies in its grave: worn by place, and the pack.
    pub worn: BTreeMap<String, Item>,
    pub pack: Vec<Item>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ghost: Option<Spirit>,
    /// How it lies on the ground.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pose: Option<Pose>,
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
        at.clamp(Vec2::splat(-21.), Vec2::splat(21.))
    } else {
        start_place()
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
fn fits(slot: usize, item: u8) -> bool {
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
    /// Those who are not here now.
    away: BTreeMap<String, Body>,
}
impl Strange {
    fn names(&self) -> Vec<String> {
        let mut count = BTreeMap::<&str, u32>::new();
        let worn = self.worn.values().flat_map(BTreeMap::values);
        let all = (self.things.iter().map(|l| &l.thing))
            .chain(worn)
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

fn wear(who: &str, body: &Body, strange: &mut Strange) -> Gear {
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
fn unwear(who: &str, gear: &Gear, strange: &Strange) -> (BTreeMap<String, Item>, Vec<Item>) {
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

impl Moment {
    /// What stands in the world now. It has to be quick, a tick waits for it.
    pub fn of(s: &Snapshot, ages: &Ages, strange: &Strange) -> Self {
        let mut m = Self {
            people: strange.away.clone(),
            empty: ages.empty.clone(),
            ..Self::default()
        };
        let Some(play) = &s.play else {
            return m;
        };
        for (id, a) in s.actors.iter().enumerate() {
            let kind = match a.kind {
                Shape::Post => Kind::Tree,
                Shape::Rock => Kind::Rock,
                Shape::Person | Shape::Gone => continue,
            };
            let d = play.land.damage.get(id).copied().unwrap_or_default();
            let cuts = d.cuts.iter().take_while(|c| **c != Vec2::ZERO);
            m.rooted.push(Rooted {
                kind,
                at: a.at,
                facing: a.dir,
                health: a.hp,
                heat: d.heat,
                charred: d.charred,
                fall: d.fall,
                logs: d.logs as u16,
                cuts: cuts.map(|c| c.to_array()).collect(),
                gone: ages.gone.get(&id).copied().unwrap_or(0),
            });
        }
        m.things = (play.items.iter())
            .map(|l| Lying {
                at: l.at,
                age: ages.of(l),
                thing: Item::of(&l.thing),
            })
            .chain(strange.things.iter().cloned())
            .collect();
        m.drops = (play.land.drops.iter())
            .map(|d| Chunk {
                wood: d.wood,
                at: Vec2::new(d.at.x, d.at.z),
                height: d.at.y,
                angle: d.angle,
                age: d.age,
            })
            .collect();
        for (id, f) in play.fighters.iter().enumerate() {
            if f.name.is_empty() {
                continue;
            }
            let a = &s.actors[id];
            let grave = play.grave_of(id);
            let gear = grave.map_or(&f.gear, |g| &g.gear);
            let (worn, pack) = unwear(&f.name, gear, strange);
            let body = Body {
                at: grave.map_or(a.at, |g| g.at),
                facing: a.dir,
                health: a.hp.max(0.),
                stamina: f.stamina,
                worn,
                pack,
                ghost: f.ghost.as_ref().map(|g| Spirit {
                    kind: if g.bound { Haunt::Bound } else { Haunt::Free },
                    at: g.me.at,
                    facing: g.me.dir,
                }),
                pose: f.doll.as_ref().map(|d| Pose {
                    joints: d.joints.iter().map(|j| j.to_array()).collect(),
                    head: d.head.to_array(),
                    still: d.resting(),
                }),
            };
            m.people.insert(f.name.clone(), body);
        }
        m
    }
    /// The training grounds before anybody was there. LAND puts another land here.
    pub fn new(seed: u32) -> Self {
        let empty = Server::crowd(seed, &[]);
        let mut m = Self::of(empty.snapshot(), &Ages::default(), &Strange::default());
        m.rooted.truncate(ROOTED);
        m
    }
    /// Put everybody where they were. `parts` who are not in it are new and begin at the start.
    pub fn wake(self, seed: u32, parts: Vec<Part>) -> (Server, Ages, Strange, Vec<String>) {
        let mut strange = Strange {
            away: self.people,
            ..Strange::default()
        };
        let known: Vec<_> = (parts.iter())
            .map(|p| strange.away.remove(&p.name))
            .collect();
        let mut server = Server::crowd(seed, &parts);
        let mut ages = Ages {
            empty: self.empty,
            ..Ages::default()
        };
        let (actors, play) = server.stage();
        actors.truncate(parts.len());
        let mut damage = vec![Damage::default(); parts.len()];
        for r in self.rooted.into_iter().take(ROOTED) {
            let id = actors.len();
            let kind = match r.kind {
                Kind::Tree => Shape::Post,
                Kind::Rock => Shape::Rock,
            };
            let mut a = Actor::new(inside(r.at), unit(r.facing), kind);
            a.hp = share(r.health, 100.);
            a.heat = share(r.heat, 1.);
            let mut d = Damage {
                heat: a.heat,
                charred: share(r.charred, 1.),
                fall: r.fall.min(BREAKUP + 37),
                logs: usize::from(r.logs.min(4)),
                ..Damage::default()
            };
            for (to, from) in d.cuts.iter_mut().zip(r.cuts) {
                *to = Vec2::from_array(from).normalize_or_zero();
            }
            if a.hp <= 0. {
                ages.gone.insert(id, r.gone);
            }
            actors.push(a);
            damage.push(d);
        }
        play.land.damage = damage;
        play.land.drops = (self.drops.into_iter().take(DROPS))
            .map(|c| {
                let at = inside(c.at);
                let height = if c.height.is_finite() { c.height } else { 0. };
                let mut d = Drop::resting(c.wood, vec3(at.x, height.clamp(-2.5, 9.), at.y));
                d.angle = if c.angle.is_finite() { c.angle } else { 0. };
                d.age = c.age;
                d
            })
            .collect();
        play.items.clear();
        for l in self.things {
            let mut pages = vec![];
            let Some(thing) = l.thing.thing(&mut pages) else {
                strange.things.push(l);
                continue;
            };
            let at = inside(l.at);
            let lost = pages.into_iter().map(|thing| Lying { at, age: 0, thing });
            strange.things.extend(lost);
            let loose = Loose {
                thing,
                at,
                lift: 0.,
            };
            ages.put(&loose, l.age);
            play.items.push(loose);
        }

        // The living first, so that newcomers find room beside them.
        for (id, body) in known.iter().enumerate() {
            let Some(body) = body else { continue };
            let f = &mut play.fighters[id];
            f.gear = wear(&parts[id].name, body, &mut strange);
            f.stamina = share(body.stamina, STAMINA);
            let free = body.ghost.as_ref().filter(|g| g.kind == Haunt::Free);
            let health = share(body.health, 100.);
            let at = inside(body.at);
            let dir = unit(body.facing);
            let mut a = Actor::new(at, dir, Shape::Person);
            a.hp = health;
            if let Some(ghost) = free.filter(|_| health <= 0.) {
                // Something may stand there that did not when its owner left.
                let at = grave_place(at, Vec2::Y, actors, &play.graves);
                let mut g = Ghost::new(&a, f, inside(ghost.at), false);
                g.me.dir = unit(ghost.facing);
                g.age = THERE;
                f.ghost = Some(g);
                (a.at, a.kind) = (at, Shape::Gone);
                play.graves.push(Grave {
                    owner: id,
                    at,
                    dir: Vec2::Y,
                    gear: std::mem::take(&mut f.gear),
                    age: OLD,
                });
            } else {
                // A body keeps its place, even against a rock.
                a.at = if body.pose.is_some() {
                    at
                } else {
                    room(at, 0., &actors[parts.len()..], &[])
                };
                if health <= 0. {
                    let from = body.ghost.as_ref().map_or(a.at, |g| inside(g.at));
                    let mut g = Ghost::new(&a, f, from, true);
                    if let Some(ghost) = &body.ghost {
                        g.me.dir = unit(ghost.facing);
                    }
                    g.age = THERE;
                    f.ghost = Some(g);
                }
            }
            f.previous_at = a.at;
            f.depth = depth(a.at);
            actors[id] = a;
        }
        let mut taken: Vec<Vec2> = (0..parts.len())
            .filter(|&i| known[i].is_some())
            .map(|i| actors[i].at)
            .collect();
        for id in (0..parts.len()).filter(|&i| known[i].is_none()) {
            let at = room(start_place(), 1.2, &actors[parts.len()..], &taken);
            taken.push(at);
            actors[id].at = at;
            (play.fighters[id].previous_at, play.fighters[id].depth) = (at, 0.);
        }
        for (id, body) in known.iter().enumerate() {
            let Some(pose) = body.as_ref().and_then(|b| b.pose.as_ref()) else {
                continue;
            };
            let joints = pose.joints.iter().map(|&j| Vec3::from_array(j));
            if let Ok(joints) = <[Vec3; 17]>::try_from(joints.collect::<Vec<_>>())
                && server.snapshot().actors[id].kind == Shape::Person
            {
                // One that is no pose falls again from standing.
                server.lay(id, joints, Quat::from_array(pose.head), pose.still);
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
/// The nearest place that no tree or rock covers, `apart` from others. Newcomers also stay dry.
fn room(at: Vec2, apart: f32, rooted: &[Actor], taken: &[Vec2]) -> Vec2 {
    let fits = |p: &Vec2| {
        (rooted.iter()).all(|a| a.hp <= 0. || a.at.distance(*p) > a.radius() + 0.4)
            && taken.iter().all(|t| t.distance(*p) >= apart)
            && (apart == 0. || depth(*p) == 0.)
    };
    (0..4000)
        .map(|i| at + Vec2::from_angle(i as f32 * 2.4) * (0.15 * (i as f32).sqrt()))
        .map(inside)
        .find(fits)
        .unwrap_or(at)
}
/// A character as it first comes into a world.
pub fn newcomer(s: &sheet::Sheet) -> Part {
    Part {
        name: s.name.clone(),
        at: start_place(),
        dir: Vec2::Y,
        human: s.human,
        kit: (s.kit.iter())
            .filter_map(|id| Some(ITEMS[usize::from(items::index(id)?)].id))
            .collect(),
        runes: START_RUNES,
    }
}
