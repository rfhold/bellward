//! What a player at one character could see and know. All of it is plain data: numbers, names
//! and lists, with nothing that points back into the simulation.
use super::{
    Bonds, Brain, Element, ItemId,
    orders::Word,
    sight::{Eyes, MAGPIE},
    spots::{self, Belt, Circle, Craft, Practice, Spot, Stand, Teleporting, Tool},
};
use crate::sim::{
    Action, BURST_RADIUS, Beast, Body, DT, Effect, Event as Told, Kind, NOVA_RADIUS, NOVA_TRAVEL,
    Near, Skill, Snapshot,
    Spell::{self, *},
    beasts,
    items::{self, ALL_PAGES, OFF},
    land::{self, depth_at},
    size,
    solid::{level, reaches},
    stay,
    teleport::rings,
};
use glam::{Vec2, Vec3Swizzles, vec2};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Shoal {
    pub item: ItemId,
    #[serde(with = "super::point")]
    pub at: Vec2,
    pub distance: f32,
    pub can: bool,
}

/// Half of the picture a player has at the usual zoom, in metres on the ground.
pub const PICTURE: Vec2 = vec2(9.45, 7.95);
/// Whether a place is inside the picture around `me`.
pub fn shown(me: Vec2, at: Vec2) -> bool {
    (at - me).abs().cmple(PICTURE).all()
}
pub(super) const BODY: f32 = 0.38;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Mark {
    #[serde(with = "super::point")]
    pub at: Vec2,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct View {
    /// Seconds since the world began.
    pub time: f32,
    /// How old everything but `me` is, in seconds.
    pub lag: f32,
    pub me: Me,
    pub others: Vec<Person>,
    /// Animals in sight. They are no persons and never among the others.
    pub animals: Vec<Animal>,
    pub spells: Vec<Flying>,
    pub wards: Vec<Ward>,
    /// Items on the ground.
    pub items: Vec<Lying>,
    /// Glints on the map from the Magpie charm.
    pub marks: Vec<Mark>,
    /// Trees and rocks.
    pub solids: Vec<Solid>,
    /// Where something can be gathered, the nearest first.
    pub spots: Vec<Spot>,
    #[serde(default)]
    pub shoals: Vec<Shoal>,
    /// Every station of the land, the nearest first.
    pub stations: Vec<Stand>,
    /// Since the last look, oldest first.
    pub events: Vec<Event>,
    /// Who did something without being in sight.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub known: Vec<Known>,
    /// Whom I call a friend, by name.
    pub friends: Vec<String>,
    /// The others in my party.
    pub party: Vec<String>,
    /// Who waits for my answer to an invitation, and whose answer I wait for.
    pub invited_by: Vec<String>,
    pub invited: Vec<String>,
    /// My opponent in a practice fight.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sparring: Option<usize>,
    /// What the herald calls out at the Oath Ring, for whoever is near enough to hear.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duel: Option<Bout>,
    /// Seconds between the press of a Strike and its hit.
    #[serde(rename = "strike_warning")]
    pub(super) warning: f32,
    #[serde(skip)]
    pub(super) walls: Walls,
    /// The bodies of the animals, for whatever aims at somebody or walks around them.
    #[serde(skip)]
    pub(super) bodies: Vec<Person>,
}
/// A duel in the Oath Ring as everybody around it knows it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bout {
    pub names: [String; 2],
    /// `called`, `begun` or `over`.
    pub phase: String,
    /// Until the start, then until it is a draw.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seconds: Option<f32>,
    /// Missing after a draw.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub winner: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rules: Option<crate::sim::duel::Rules>,
    /// Ids of what each has put up.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stakes: Option<[Vec<ItemId>; 2]>,
}
impl Bout {
    fn heard(play: &crate::sim::Play, at: Vec2) -> Option<Self> {
        if at.distance(crate::sim::duel::MIDDLE) > crate::sim::duel::HEARD {
            return None;
        }
        if let Some(d) = &play.duel {
            let waits = d.count > 0;
            let ids = |s: &Vec<items::Thing>| s.iter().map(|t| ItemId(t.item)).collect();
            return Some(Self {
                names: d.names.clone(),
                phase: if waits { "called" } else { "begun" }.into(),
                seconds: Some(if waits { d.count } else { d.left } as f32 * DT),
                winner: None,
                rules: Some(d.rules),
                stakes: Some([ids(&d.stake[0]), ids(&d.stake[1])]),
            });
        }
        play.verdict.as_ref().map(|v| Self {
            names: v.names.clone(),
            phase: "over".into(),
            seconds: None,
            winner: v.winner.map(|w| v.names[w].clone()),
            rules: None,
            stakes: None,
        })
    }
}
/// The walls of the world. The field has none.
#[derive(Clone, Copy, Default)]
pub(super) struct Walls(pub Option<&'static crate::sim::Solid>);
impl std::fmt::Debug for Walls {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(if self.0.is_some() { "walls" } else { "none" })
    }
}
/// They are the same in every view of a world.
impl PartialEq for Walls {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}
impl Walls {
    /// Whether what is at one place reaches the other, both with a height.
    fn clear(self, a: Vec2, high_a: f32, b: Vec2, high_b: f32) -> bool {
        self.0.is_none() || reaches(self.0, a, high_a, b, high_b)
    }
}
/// Somebody of whom only the name is known now.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Known {
    pub id: usize,
    pub name: String,
    /// What kind of animal it is, if it is one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub animal: Option<String>,
}
/// What is left of somebody whose health is 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Haunt {
    /// Tied to the body. Anybody can revive it.
    Bound,
    /// It gave up, and only its own grave brings it back.
    Free,
}
fn haunt(f: &crate::sim::Fighter) -> Option<Haunt> {
    let bound = f.ghost.as_ref()?.bound;
    Some(if bound { Haunt::Bound } else { Haunt::Free })
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Me {
    /// -3..-1 red, 0 neutral, 1..3 opposite.
    #[serde(default)]
    pub reputation: i8,
    /// What I still have to learn on the island in the sky. None if I have rung its bell or never was there.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to_learn: Option<Vec<String>>,
    #[cfg(feature = "minds")]
    #[serde(skip_serializing_if = "serde_json::Value::is_null")]
    pub trade: serde_json::Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub saddle: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rope: Option<usize>,
    pub mount_reply: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mount_error: Option<String>,
    pub id: usize,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub animal: bool,
    pub name: String,
    #[serde(with = "super::point")]
    pub at: Vec2,
    /// Metres of my feet above the ground outdoors.
    pub height: f32,
    /// Under a roof: I see out, but nobody outside sees me.
    pub indoors: bool,
    #[serde(with = "super::point")]
    pub speed: Vec2,
    #[serde(with = "super::point")]
    pub facing: Vec2,
    /// Seen as late as everything else.
    pub health: f32,
    pub most_health: f32,
    pub stamina: f32,
    /// Seconds left of an Endurance potion.
    pub enduring: f32,
    pub poisoned: f32,
    /// From the rim (1) to the crater (5). Zero elsewhere.
    pub wasteland: u8,
    pub stakes: Vec<ItemId>,
    pub runes: Runes,
    /// What a cast with one, two and three runes takes.
    pub costs: [u16; 3],
    /// How many runes at once my skills allow for each element.
    pub most_runes: Runes,
    /// Spells with a page in the held book.
    pub pages: Vec<Page>,
    pub doing: Option<Doing>,
    pub weapons: Weapons,
    pub pack: Vec<ItemId>,
    /// Pieces in the pack, by item.
    pub counts: BTreeMap<String, u16>,
    pub belt: Belt,
    /// Kinds of tools in my hands or at my belt.
    pub tools: Vec<Tool>,
    /// What is on the body. A thing for both hands is there once.
    pub worn: Vec<ItemId>,
    pub skills: Practice,
    /// I work at a spot.
    pub working: bool,
    #[serde(default)]
    pub fortified: f32,
    #[serde(default)]
    pub meal: u8,
    /// My work at a station.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub making: Option<spots::Making>,
    /// The teleport that I cast.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub teleporting: Option<Teleporting>,
    /// The teleport circles in which I have stood.
    pub circles: Vec<Circle>,
    /// The name of whoever talks with me near by. My body stays for it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub talking: Option<String>,
    /// My script may speak. See `Brain::voice`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub voice: bool,
    pub can_roll: bool,
    /// Seconds until an element can be cast on myself again.
    pub own_rest: f32,
    /// The guard gave way.
    pub broken: bool,
    pub rolling: bool,
    pub wet: bool,
    /// Down, thrown over or frozen.
    pub helpless: bool,
    /// Seconds until a push has worn off, such as the recoil of my Inferno. No guard rises before.
    pub sliding: f32,
    pub ghost: Option<Haunt>,
    /// Where my body or my grave lies.
    #[serde(with = "super::point::maybe")]
    pub body: Option<Vec2>,
}
impl Me {
    pub fn has_page(&self, spell: Spell) -> bool {
        spell.page().is_none() || self.pages.iter().any(|p| p.spell == spell)
    }
    /// Whether runes and pages allow it. With too little practice it goes out with fewer runes.
    pub fn can(&self, spell: Spell, power: u8) -> bool {
        let element = Element::ALL[spell.element()];
        let power = u16::from(power)
            .min(self.most_runes.of(element))
            .clamp(1, 3);
        self.has_page(spell)
            && self.runes.of(element) >= self.costs[usize::from(power) - 1]
            && !(spell == Shield && self.broken)
    }
}
/// Runes that I carry. 999 never run out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Runes {
    pub arcane: u16,
    pub fire: u16,
    pub storm: u16,
    pub ward: u16,
    pub life: u16,
    pub wind: u16,
    pub ice: u16,
}
impl Runes {
    /// In the order of `items::RUNES`.
    pub(crate) fn new([arcane, fire, storm, ward, life, wind, ice]: [u16; 7]) -> Self {
        Self {
            arcane,
            fire,
            storm,
            ward,
            life,
            wind,
            ice,
        }
    }
    pub(crate) fn all(self) -> [u16; 7] {
        Element::ALL.map(|e| self.of(e))
    }
    pub fn of(&self, element: Element) -> u16 {
        match element {
            Element::Arcane => self.arcane,
            Element::Fire => self.fire,
            Element::Storm => self.storm,
            Element::Ward => self.ward,
            Element::Life => self.life,
            Element::Wind => self.wind,
            Element::Ice => self.ice,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Page {
    pub spell: Spell,
    pub uses: u8,
}
/// What the main and the off hand would do.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Weapons {
    pub main: Option<Action>,
    pub off: Option<Action>,
}
impl Weapons {
    pub fn of(&self, off: bool) -> Option<Action> {
        if off { self.off } else { self.main }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Doing {
    pub action: Action,
    /// Seconds since it began.
    pub since: f32,
    /// 1 once it takes effect, or is gathered in full.
    pub gathered: f32,
    pub power: u8,
}
impl Doing {
    pub fn spell(&self) -> Option<Spell> {
        match self.action {
            Action::Cast(s) => Some(s),
            _ => None,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Person {
    #[serde(default)]
    pub reputation: i8,
    /// It learns on the island in the sky, and still has to do this.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub pupil: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub to_learn: Vec<String>,
    #[serde(default)]
    pub life: u32,
    pub id: usize,
    pub name: String,
    /// Whether whoever looks calls it a friend, or is in a party with it.
    #[serde(default)]
    pub friend: bool,
    #[serde(default)]
    pub party: bool,
    #[serde(with = "super::point")]
    pub at: Vec2,
    #[serde(default)]
    pub height: f32,
    #[serde(with = "super::point")]
    pub speed: Vec2,
    #[serde(with = "super::point")]
    pub facing: Vec2,
    pub health: f32,
    pub down: bool,
    pub doing: Option<Doing>,
    pub weapons: Weapons,
    pub rolling: bool,
    pub chilled: bool,
    pub frozen: bool,
    /// The teleport that it casts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub teleporting: Option<Teleporting>,
    /// A bound one is where its body lies, a free one where it walks.
    #[serde(default)]
    pub ghost: Option<Haunt>,
    /// Not somebody but an animal, and what it is busy with. Nothing once its body is gone.
    #[serde(skip)]
    pub(super) animal: Option<Mob>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Mob {
    kind: Beast,
    buried: bool,
    doing: Option<beasts::Doing>,
    whole: f32,
    motion: Option<(&'static str, f32)>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Animal {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mount: Option<MountView>,
    #[serde(default)]
    pub wary: f32,
    pub id: usize,
    /// Such as "stag".
    pub kind: String,
    #[serde(with = "super::point")]
    pub at: Vec2,
    #[serde(default)]
    pub height: f32,
    #[serde(with = "super::point")]
    pub speed: Vec2,
    #[serde(with = "super::point")]
    pub facing: Vec2,
    /// Metres from me.
    pub distance: f32,
    /// Share of its full health, 1 to 0.
    pub health: f32,
    pub down: bool,
    /// standing, eating, walking, watching, fleeing, fighting or down.
    pub doing: String,
    /// Name in the table of moves, while its clip plays.
    #[serde(default, rename = "move", skip_serializing_if = "Option::is_none")]
    pub motion: Option<String>,
    /// From 0 to 1, repeating the held part as long as the move lasts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub progress: Option<f32>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MountView {
    pub mine: bool,
    pub level: u8,
    pub metres: f32,
    pub capacity: usize,
    pub stamina: f32,
    pub pack: Vec<ItemId>,
    pub remaining: f32,
}
impl Animal {
    fn of(p: &Person, me: Vec2, play: &crate::sim::play::Play, id: usize) -> Option<Self> {
        let mob = p.animal?;
        let f = play.fighters.get(p.id)?;
        let mount = f.mount.as_ref().map(|m| {
            let mine = play.owns_mount(id, p.id);
            MountView {
                mine,
                level: m.level(),
                metres: m.metres,
                capacity: m.capacity(mob.kind),
                stamina: f.stamina,
                pack: if mine {
                    m.pack.iter().map(|t| ItemId(t.item)).collect()
                } else {
                    vec![]
                },
                remaining: crate::sim::mounts::LAST.saturating_sub(m.fallen) as f32 * DT,
            }
        });
        Some(Self {
            mount,
            wary: f.wary as f32 * DT,
            id: p.id,
            kind: mob.kind.name().into(),
            at: p.at,
            height: p.height,
            speed: p.speed,
            facing: p.facing,
            distance: p.at.distance(me),
            health: p.health / mob.whole,
            down: p.down,
            doing: mob.doing?.name().into(),
            motion: mob.motion.map(|m| m.0.into()),
            progress: mob.motion.map(|m| m.1),
        })
    }
}
impl Person {
    /// Metres from there to the body, as the blow of a weapon counts them.
    pub(super) fn gap(&self, from: Vec2) -> f32 {
        let body = self.animal.map_or(Body::Person, |a| Body::Beast(a.kind));
        let line = body.closest(self.at, self.facing, from);
        (line.distance(from) - body.radius() * 0.62).max(0.)
    }
    /// Whether `at` lies in front, within an angle given by its cosine.
    pub fn faces(&self, at: Vec2, cos: f32) -> bool {
        self.facing.dot((at - self.at).normalize_or_zero()) >= cos
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Shape {
    /// Flies on for this many metres.
    Ball { left: f32 },
    /// A held stream ends here.
    Stream {
        #[serde(with = "super::point")]
        to: Vec2,
    },
    /// Grows from its middle up to `size`.
    Ring,
    /// Stays and pulls.
    Whirl,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Flying {
    /// A spell, or `Bow` for an arrow.
    pub what: Action,
    pub owner: usize,
    #[serde(with = "super::point")]
    pub at: Vec2,
    /// Of the feet of whoever sent it.
    #[serde(skip)]
    pub(super) height: f32,
    #[serde(with = "super::point")]
    pub speed: Vec2,
    pub size: f32,
    pub shape: Shape,
    /// Seconds.
    pub age: f32,
    /// Seconds from now until it reaches me if I stand still.
    pub meets: Option<f32>,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Ward {
    pub spell: Spell,
    pub owner: usize,
    #[serde(with = "super::point")]
    pub at: Vec2,
    #[serde(skip)]
    height: f32,
    #[serde(with = "super::point")]
    pub facing: Vec2,
    pub size: f32,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Lying {
    pub id: ItemId,
    #[serde(with = "super::point")]
    pub at: Vec2,
    #[serde(default)]
    pub height: f32,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Solid {
    #[serde(with = "super::point")]
    pub at: Vec2,
    pub radius: f32,
    /// The person or animal it is.
    #[serde(skip)]
    pub who: Option<usize>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Event {
    /// Summed up since the last look.
    Hurt {
        by: usize,
        with: Action,
        amount: f32,
    },
    Healed {
        by: usize,
        amount: f32,
    },
    /// `by` hurt somebody else in sight. Once in a look for the same two.
    OtherHurt {
        id: usize,
        by: usize,
    },
    /// Somebody else in sight fell.
    OtherDown {
        id: usize,
    },
    /// Somebody started a cast toward me.
    CastAtMe {
        by: usize,
        spell: Spell,
    },
    OutOfRunes {
        element: Element,
    },
    StaminaEmpty,
    /// My own cast ended before I let go.
    Broken {
        what: Action,
    },
    Refused {
        /// In plain words, if it is about a level, a tool or room.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        why: Option<String>,
    },
    /// I reached a new level.
    Level {
        skill: Craft,
        level: u8,
    },
    /// What my work brought. Nothing was in it if there is no item.
    Found {
        item: Option<ItemId>,
        count: u8,
        skill: Craft,
    },
    /// A piece that I made at a station. `lies`: it is on the ground, because the pack is full.
    Made {
        item: ItemId,
        count: u16,
        skill: Craft,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        lies: bool,
    },
    /// The making of `item` went wrong and one piece of `lost` is gone.
    Lost {
        item: ItemId,
        lost: ItemId,
        /// In plain words.
        how: String,
    },
    /// I stand in this circle for the first time and can teleport to it from now on.
    NewCircle {
        circle: Circle,
    },
    /// I did one of the things that pupils have to do.
    Lesson {
        what: String,
    },
    /// I rang the bell of the island and got so many soul runes.
    Rang {
        souls: u16,
    },
    /// My duel in the Oath Ring: called, begun, won, lost or drawn.
    Duel {
        turn: String,
    },
    /// My teleport ended before its time.
    TeleportBroke {
        to: Circle,
        /// In plain words.
        why: String,
    },
    /// I stand in this circle now. `by`: who took me along, if I did not cast it myself.
    Teleported {
        to: Circle,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        by: Option<usize>,
    },
    /// What the hands did has taken effect and is over.
    Done {
        what: Action,
    },
    /// I have let go of so many.
    Dropped {
        item: ItemId,
        count: u16,
    },
    /// Of anybody who could be seen from here, or of somebody in my party.
    Said {
        by: usize,
        word: Word,
    },
    /// Into the party of this one.
    Invited {
        by: usize,
    },
    /// I am a ghost now.
    Died {
        by: Option<usize>,
    },
    /// I live again, by somebody of this name or at my grave.
    Risen {
        by: Option<String>,
    },
    /// My walk has ended, because nothing leads there.
    NoWay {
        /// The place lies in deep water.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        deep: bool,
    },
    /// My walk goes on, but somebody has stood in the way for a while.
    Blocked {
        by: usize,
    },
}

/// The world in one tick as anybody could see it, before it is cut down to one bot.
#[derive(Clone, Debug, Default)]
pub(super) struct Frame {
    tick: u32,
    pub(super) people: Vec<Person>,
    pub(super) ridden: Vec<usize>,
    /// The number of each one's stay in the world. None for a place that nobody has.
    stays: Vec<Option<u32>>,
    spells: Vec<Flying>,
    wards: Vec<Ward>,
    items: std::sync::Arc<crate::sim::Places>,
    solids: Vec<(Solid, f32)>,
    spots: Vec<spots::Seen>,
    people_by_place: Option<Near>,
    solids_by_place: Option<Near>,
    spots_by_place: Option<Near>,
    /// Who, by whom, with what and how much.
    touches: Vec<(usize, usize, Action, f32)>,
    /// Runes that ran out, empty stamina and refusals, by character.
    told: Vec<(usize, Event)>,
    walls: Walls,
}
/// How much further than the picture trees are kept, for whoever moves until the frame is seen.
const MARGIN: f32 = 4.;

/// Shares one search grid among all the eyes that use this picture, including delayed looks.
fn by_place<T>(list: &[T], eyes: usize, at: fn(&T) -> Vec2) -> Option<Near> {
    if eyes < 8 || list.len() < 128 {
        return None;
    }
    let mut grid = Near::default();
    grid.fill(list.iter().enumerate().map(|(i, t)| {
        let p = at(t);
        (i, p, p)
    }));
    Some(grid)
}

fn nearby<'a, T>(list: &'a [T], grid: &Option<Near>, at: Vec2) -> impl Iterator<Item = &'a T> {
    let mut ids = vec![];
    let all = match grid {
        None => list,
        Some(grid) => {
            grid.find(at, at, PICTURE.max_element().next_up(), &mut ids);
            &[]
        }
    };
    all.iter().chain(ids.into_iter().map(|i| &list[i]))
}

pub(crate) fn reach(spell: Spell) -> f32 {
    match spell {
        Beam | Chain | Link | Inferno | Lance => 12.,
        Fire | Breath | Ice | Push => 8.85,
        Strike => 10.,
        Vortex => 8.,
        Spark | Orb => 30.,
        Wall => 6.,
        Burst => BURST_RADIUS,
        Nova | Flash | Gust => NOVA_RADIUS,
        Mend | Revive => 4.1,
        Shield | Dome => 0.,
    }
}
/// Metres in a second of what leaves the hand. 0 for what is there at once.
pub(super) fn pace(what: Action) -> f32 {
    match what {
        Action::Cast(Orb) => 40.,
        Action::Cast(Spark) => 21.,
        Action::Cast(Inferno) => 14.,
        Action::Cast(Lance) => 24.,
        Action::Cast(Beam) => 55.,
        Action::Cast(Fire | Breath | Ice | Push) => 24.,
        Action::Bow => 32.,
        _ => 0.,
    }
}
pub(super) fn doing(f: &crate::sim::Fighter) -> Option<Doing> {
    if let Some(b) = f.clips() {
        let (action, since, gathered) = b.stroke()?;
        return Some(Doing {
            action,
            since,
            gathered,
            power: 1,
        });
    }
    let h = f.gesture;
    let action = h.action.filter(|_| h.release == 0)?;
    Some(Doing {
        action,
        since: h.age as f32 * DT,
        gathered: f
            .progress()
            .unwrap_or(if h.age >= h.due.min(12) { 1. } else { 0. }),
        power: h.power.max(1),
    })
}
fn weapons(f: &crate::sim::Fighter) -> Weapons {
    Weapons {
        main: f.gear.action(0),
        off: f.gear.action(1),
    }
}

/// Others see the body of a bound one.
fn seen(s: &Snapshot, id: usize, ghost: Option<Haunt>) -> &crate::sim::Actor {
    match ghost {
        Some(Haunt::Free) => s.self_of(id),
        _ => &s.actors[id],
    }
}

fn speed(s: &Snapshot, f: &crate::sim::Fighter, p: &crate::sim::Actor) -> Vec2 {
    let moving = f.saddle.and_then(|j| s.actors.get(j)).unwrap_or(p);
    moving.velocity + moving.locomotion
}

fn to_learn(f: &crate::sim::Fighter) -> Option<Vec<String>> {
    (f.pupil).map(|p| p.left().map(|s| s.word().into()).collect())
}
impl Frame {
    /// `who` looks through it. Trees, rocks and plants are only those near them.
    pub(super) fn of(s: &Snapshot, who: &[usize]) -> Self {
        let play = s.play.as_ref().expect("bots need the training grounds");
        let people: Vec<_> = (play.fighters.iter().zip(&s.actors).enumerate())
            .map(|(id, (f, p))| (id, f, p, haunt(f)))
            .map(|(id, f, p, ghost)| (id, f, p, ghost, seen(s, id, ghost)))
            .map(|(id, f, p, ghost, q)| Person {
                reputation: f.reputation,
                pupil: f.pupil.is_some(),
                to_learn: to_learn(f).unwrap_or_default(),
                life: f.life,
                id,
                name: f.name.clone(),
                friend: false,
                party: false,
                at: q.at,
                height: q.lift,
                speed: speed(s, f, q),
                facing: q.dir,
                health: p.hp,
                down: p.hp <= 0.,
                doing: doing(f),
                weapons: weapons(f),
                rolling: f.roll != 0,
                chilled: p.chill > 0.,
                frozen: f.frozen > 0.,
                teleporting: f.travel.as_ref().map(Teleporting::of),
                ghost,
                animal: f.beast.as_ref().map(|b| {
                    let activity = (p.kind != Body::Gone).then_some(b.doing);
                    let motion = b
                        .current()
                        .zip(b.act)
                        .map(|(m, act)| {
                            let duration = b.model().length(act.clip);
                            (m.name, (act.time / duration.max(DT)).clamp(0., 1.))
                        })
                        .or_else(|| {
                            let d = doing(f)?;
                            let m = b.kind.row().moves.iter().find(
                                |m| matches!(m.what, beasts::What::Arm(a) if a == d.action),
                            )?;
                            Some((m.name, d.gathered))
                        });
                    Mob {
                        kind: b.kind,
                        buried: b.buried(),
                        doing: activity,
                        whole: f.most_health(&play.balance),
                        motion,
                    }
                }),
            })
            .collect();
        let stays = (s.actors.iter().zip(&play.fighters))
            .map(|(p, f)| (!stay::empty(p, f) && f.wisp.is_none()).then_some(f.life))
            .collect();
        let mut frame = Self {
            tick: s.tick,
            stays,
            ridden: play
                .fighters
                .iter()
                .enumerate()
                .filter_map(|(i, f)| f.unaware().then_some(i))
                .collect(),
            walls: Walls(play.land.solid),
            ..Self::default()
        };
        for v in &s.effects {
            frame.effect(v, s.tick);
        }
        // A breath leaves the moving mouth only during the held part of the clip.
        for flame in s
            .fire_history
            .iter()
            .rev()
            .take_while(|f| f.ray.born == s.tick)
        {
            let v = &flame.ray;
            let f = &play.fighters[v.owner];
            if f.clips().is_none() {
                continue;
            }
            let wall = play
                .land
                .solid
                .and_then(|w| w.reach(v.a, flame.dir, reach(Fire), v.lift));
            let far = wall.map_or(reach(Fire), |w| w.0);
            frame.spells.push(Flying {
                what: Action::Cast(Fire),
                owner: v.owner,
                at: v.a,
                height: v.lift,
                speed: Vec2::ZERO,
                size: 0.12 * size(v.stack),
                shape: Shape::Stream {
                    to: v.a + flame.dir * far,
                },
                age: people[v.owner].doing.map_or(0., |d| d.since),
                meets: None,
            });
        }
        for p in people
            .iter()
            .filter(|p| !p.down && play.fighters[p.id].clips().is_none())
        {
            // Streams are judged by the hands that hold them.
            let Some(d) = p.doing.filter(|d| d.gathered >= 1.) else {
                continue;
            };
            if let Some(spell) = d.spell().filter(|s| s.stream()) {
                let wall =
                    (play.land.solid).and_then(|w| w.reach(p.at, p.facing, reach(spell), p.height));
                let far = wall.map_or(reach(spell), |w| w.0);
                frame.spells.push(Flying {
                    what: d.action,
                    owner: p.id,
                    at: p.at,
                    height: p.height,
                    speed: Vec2::ZERO,
                    size: 0.12 * size(d.power),
                    shape: Shape::Stream {
                        to: p.at + p.facing * far,
                    },
                    age: d.since,
                    meets: None,
                });
            }
        }
        // The mark of a Strike is a danger from the press on, and all of it is hit at once.
        for (owner, f) in play.fighters.iter().enumerate() {
            let h = f.gesture;
            if let Some((at, height, _)) = h.warns() {
                frame.spells.push(Flying {
                    what: Action::Cast(Strike),
                    owner,
                    at,
                    height,
                    speed: Vec2::ZERO,
                    size: crate::sim::STRIKE_RADIUS * size(h.power),
                    shape: Shape::Ring,
                    age: h.age as f32 * DT,
                    meets: Some((h.due - h.age) as f32 * DT),
                });
            }
        }
        let live = |a: &&crate::sim::Arrow| a.rest.is_none() && !a.spent;
        for a in play.arrows.iter().filter(live) {
            frame.spells.push(Flying {
                what: Action::Bow,
                owner: a.owner,
                at: a.at.xz(),
                height: a.at.y - 1.2,
                speed: a.velocity.xz(),
                size: 0.,
                shape: Shape::Ball { left: 14. },
                age: a.age as f32 * DT,
                meets: None,
            });
        }
        frame.items = play.items.picture();
        // In the world only those that one of them can see, however many there are.
        let far = PICTURE.x + MARGIN;
        let places: Vec<Vec2> = (who.iter())
            .flat_map(|&id| {
                let ghost = play.fighters[id].ghost.as_ref();
                [Some(s.actors[id].at), ghost.map(|g| g.me.at)]
            })
            .flatten()
            .collect();
        let around = |p: &Vec2| land::around(Some(&play.land), s.actors.len(), *p, *p, far);
        let mut near: Vec<_> = match play.land.grove {
            Some(_) => places.iter().flat_map(around).collect(),
            None => (0..s.actors.len()).collect(),
        };
        near.sort_unstable();
        near.dedup();
        frame.spots = spots::around(s, play, &near, &places, far);
        frame.solids = (near.into_iter().map(|i| &s.actors[i]))
            .filter(|a| a.kind.rooted() && a.hp > 0.)
            .map(|a| {
                (
                    Solid {
                        at: a.at,
                        radius: a.radius(),
                        who: None,
                    },
                    a.lift,
                )
            })
            .collect();
        frame.touches = (play.touches.iter())
            .map(|t| (t.id, t.by, t.with, t.amount))
            .collect();
        for (id, f) in play.fighters.iter().enumerate() {
            for e in &f.events {
                let event = match e {
                    Told::RanOut(e) => Event::OutOfRunes {
                        element: Element::ALL[*e],
                    },
                    Told::GuardBroke => Event::StaminaEmpty,
                    Told::Refused(why) => Event::Refused {
                        why: spots::words(*why, &play.balance),
                    },
                    Told::Level(skill, level) => Event::Level {
                        skill: Craft(*skill),
                        level: *level,
                    },
                    Told::Found {
                        item, count, skill, ..
                    } => Event::Found {
                        item: item.map(ItemId),
                        count: *count,
                        skill: Craft(*skill),
                    },
                    Told::Made {
                        item,
                        count,
                        skill,
                        lies,
                        ..
                    } => Event::Made {
                        item: ItemId(*item),
                        count: *count,
                        skill: Craft(*skill),
                        lies: *lies,
                    },
                    Told::Lost { item, lost, how } => Event::Lost {
                        item: ItemId(*item),
                        lost: ItemId(*lost),
                        how: how.words(*item, *lost),
                    },
                    Told::NewCircle(circle) => Event::NewCircle {
                        circle: Circle(*circle),
                    },
                    Told::Lesson(step) => Event::Lesson {
                        what: step.word().into(),
                    },
                    Told::Rang { souls } => Event::Rang { souls: *souls },
                    Told::Duel(turn) => Event::Duel {
                        turn: turn.word().into(),
                    },
                    Told::TeleportBroke(to, why) => Event::TeleportBroke {
                        to: Circle(*to),
                        why: why.words(*to),
                    },
                    Told::Teleported { to, by } => Event::Teleported {
                        to: Circle(*to),
                        by: *by,
                    },
                    Told::Crumbled(_) | Told::Fewer(..) => continue,
                    // Only somebody who plays the game does this.
                    Told::Possessed(_) | Told::Woke(_) => continue,
                };
                frame.told.push((id, event));
            }
        }
        frame.people = people;
        frame.people_by_place = by_place(&frame.people, who.len(), |p| p.at);
        frame.solids_by_place = by_place(&frame.solids, who.len(), |(s, _)| s.at);
        frame.spots_by_place = by_place(&frame.spots, who.len(), |s| s.at);
        frame
    }
    fn effect(&mut self, v: &Effect, tick: u32) {
        let (spell, shape, reach, speed) = match v.kind {
            Kind::Ward(spell) => {
                self.wards.push(Ward {
                    spell,
                    owner: v.owner,
                    at: v.a,
                    height: v.lift,
                    facing: v.b,
                    size: v.radius(),
                });
                return;
            }
            Kind::Shot(s) => {
                let left = match s {
                    Inferno | Lance => 12. - v.flight,
                    _ => (v.life - v.age).max(0.) * pace(Action::Cast(s)),
                };
                let speed = v.b * pace(Action::Cast(s));
                (s, Shape::Ball { left }, 0.1 + 0.2 * v.charge, speed)
            }
            Kind::Wave(Vortex) => (Vortex, Shape::Whirl, 2.5 * v.size(), Vec2::ZERO),
            Kind::Wave(s) => (s, Shape::Ring, reach(s) * v.size(), Vec2::ZERO),
            _ => return,
        };
        self.spells.push(Flying {
            what: Action::Cast(spell),
            owner: v.owner,
            at: v.a,
            height: v.lift,
            speed,
            size: reach,
            shape,
            age: tick.saturating_sub(v.born) as f32 * DT,
            meets: None,
        });
    }
}
impl Flying {
    /// Seconds until it touches somebody who stands at `me`, as seen.
    fn meeting(&self, me: Vec2, height: f32, solids: &[Solid], walls: Walls) -> Option<f32> {
        if walls.0.is_some()
            && !level(
                crate::terrain::TERRAIN.over(self.at, self.height),
                crate::terrain::TERRAIN.over(me, height),
            )
        {
            return None;
        }
        let to = me - self.at;
        match self.shape {
            Shape::Ball { left } => {
                let dir = self.speed.normalize_or_zero();
                let pace = self.speed.length().max(1.);
                let (along, side) = (to.dot(dir), to.perp_dot(dir).abs());
                let wall = solids.iter().filter_map(|s| {
                    let to = s.at - self.at;
                    let ahead = to.dot(dir);
                    (ahead > 0. && to.perp_dot(dir).abs() < s.radius).then_some(ahead)
                });
                let left = wall.fold(left, f32::min);
                let stop = walls
                    .0
                    .and_then(|w| w.reach(self.at, dir, left, self.height));
                let (left, past) = stop.map_or((left, 0.4), |stop| (stop.0, 0.));
                let splash = match self.what {
                    Action::Cast(Inferno) => 2.4,
                    Action::Cast(Spark) => 1.2,
                    _ => 0.,
                };
                let direct = side < BODY + self.size + 0.12 && along > -BODY && along < left + past;
                let end = self.at + dir * left;
                let near = end.distance(me) < splash + BODY
                    && walls.clear(end - dir * 0.1, self.height, me, height);
                (direct || near).then(|| along.clamp(0., left) / pace)
            }
            Shape::Stream { to: end } => {
                let axis = end - self.at;
                let along = to.dot(axis.normalize_or_zero());
                let side = to.perp_dot(axis.normalize_or_zero()).abs();
                (side < BODY + self.size && along > 0. && along < axis.length() + BODY)
                    .then_some(0.)
            }
            Shape::Ring if self.what == Action::Cast(Strike) => {
                self.meets.filter(|_| to.length() < self.size + BODY)
            }
            Shape::Ring => {
                let share = to.length() / self.size;
                let full = match self.what {
                    Action::Cast(Nova) => NOVA_TRAVEL,
                    Action::Cast(Burst) => 5. * DT,
                    Action::Cast(Mend | Revive) => 0.67,
                    _ => 0.78,
                };
                let when = full * (1. - (1. - share).max(0.).sqrt()) - self.age;
                (share < 1. && when > 0. && walls.clear(self.at, self.height, me, height))
                    .then_some(when)
            }
            Shape::Whirl => (to.length() < self.size
                && walls.clear(self.at, self.height, me, height))
            .then_some(0.),
        }
    }
}

impl View {
    /// `then` is the frame of the senses, `now` the present, of which only `me` is known.
    /// A brain that does not go on as a ghost stays with the body when it dies.
    pub(super) fn of(id: usize, then: &Frame, now: &Snapshot, brain: &dyn Brain) -> Self {
        let play = now.play.as_ref().unwrap();
        let f = &play.fighters[id];
        let ghost = f.ghost.as_ref().filter(|_| brain.haunts());
        let p = ghost.map_or(&now.actors[id], |g| &g.me);
        let lag = (now.tick - then.tick) as f32 * DT;
        let pages = (f.gear.book.iter())
            .filter_map(|page| {
                let id = items::ITEMS[usize::from(page.item)].id;
                let i = ALL_PAGES.iter().position(|p| *p == id)?;
                Some(Page {
                    spell: Spell::BY_PAGE[i],
                    uses: page.uses,
                })
            })
            .collect();
        let n = &play.balance;
        let (wasteland, stakes) = if p.hp > 0.
            && f.ghost.is_none()
            && let Some((ring, loss)) = play.risk(id, p)
        {
            (ring, loss.marked(&f.gear).into_iter().map(ItemId).collect())
        } else {
            (0, vec![])
        };
        let me = Me {
            reputation: f.reputation,
            to_learn: to_learn(f),
            #[cfg(feature = "minds")]
            trade: f.trade.view(&f.gear, p.at, p.lift),
            saddle: f.saddle,
            rope: f.rope.map(|r| r.target),
            mount_reply: f.mount_reply.0,
            mount_error: f.mount_reply.1.map(String::from),
            id,
            animal: f.beast.is_some(),
            name: f.name.clone(),
            at: p.at,
            height: p.lift,
            indoors: super::indoors(p.at, p.lift),
            speed: speed(now, f, p),
            facing: p.dir,
            health: then.people[id].health,
            most_health: f.most_health(n),
            stamina: f.stamina,
            enduring: f.endurance as f32 * DT,
            poisoned: f
                .ails
                .get(crate::sim::ails::Ail::Poison)
                .map_or(0., |b| b.left as f32 * DT),
            wasteland,
            stakes,
            runes: Runes::new(if f.endless { [999; 7] } else { f.gear.runes() }),
            costs: [1, 2, 3].map(|power| n.rune_cost(power)),
            most_runes: Runes::new(std::array::from_fn(|e| {
                f.most_runes(Skill::of_element(e), n).into()
            })),
            pages,
            doing: doing(f),
            weapons: weapons(f),
            pack: f.gear.pack.iter().map(|t| ItemId(t.item)).collect(),
            counts: f.gear.pack.iter().fold(BTreeMap::new(), |mut all, t| {
                let n: &mut u16 = all.entry(ItemId(t.item).into()).or_default();
                *n = n.saturating_add(t.count);
                all
            }),
            tools: (0..items::BELT.len())
                .filter(|place| f.at_hand(*place).is_some())
                .map(Tool)
                .collect(),
            belt: Belt::of(f),
            worn: (f.gear.worn.iter().enumerate())
                .filter(|(slot, _)| *slot != OFF || !f.gear.two_handed())
                .filter_map(|(_, i)| i.map(ItemId))
                .collect(),
            skills: Practice::of(f, n),
            working: f.toil.is_some() || f.gathering.is_some(),
            fortified: f.meal.left as f32 * DT,
            meal: f.meal.peak,
            making: f.making.as_ref().map(spots::Making::of),
            teleporting: f.travel.as_ref().map(Teleporting::of),
            circles: (0..rings().len())
                .filter(|i| f.knows(*i))
                .map(Circle)
                .collect(),
            talking: None,
            voice: brain.voice(),
            can_roll: f.roll_cd == 0
                && !f.bursting()
                && f.stamina >= n.stamina.roll * f.effort(n)
                && f.depth < 1.1,
            own_rest: f.self_cd as f32 * DT,
            broken: f.broken,
            rolling: f.bursting(),
            wet: f.wet > 0.,
            helpless: p.hp <= 0. || f.doll.is_some() || f.frozen > 0. || f.stagger > 0,
            // A push loses a tenth each tick, and a guard needs less than 0.05.
            sliding: (p.velocity.length() / 0.05).max(1.).ln() / -0.9f32.ln() * DT,
            ghost: ghost.and_then(|_| haunt(f)),
            body: ghost.map(|_| now.actors[id].at),
        };
        let eyes = Eyes::new(then.walls.0.is_some(), p.at, p.lift);
        let solids: Vec<_> = nearby(&then.solids, &then.solids_by_place, p.at)
            .filter_map(|&(s, h)| eyes.see(s.at, h).then_some(s))
            .collect();
        let spells = then.spells.iter().filter_map(|v| {
            let end = match v.shape {
                Shape::Stream { to } => to,
                _ => v.at,
            };
            if !eyes.see(v.at, v.height) && !eyes.see(end, v.height) {
                return None;
            }
            let mut v = *v;
            if v.owner != id && ghost.is_none() {
                v.meets = v.meeting(p.at, p.lift, &solids, then.walls).and_then(|t| {
                    let left = t - lag;
                    let stays = matches!(v.shape, Shape::Stream { .. } | Shape::Whirl);
                    (stays || left > -0.05).then_some(left.max(0.))
                });
            }
            Some(v)
        });
        let (bodies, others): (Vec<_>, Vec<_>) = nearby(&then.people, &then.people_by_place, p.at)
            .filter(|q| q.id != id && then.stays[q.id].is_some() && eyes.see(q.at, q.height))
            .filter(|q| {
                q.animal.is_none_or(|a| {
                    a.doing.is_some()
                        && (!a.buried || f.reveals(&now.actors[id], q.at, q.height, then.walls.0))
                })
            })
            .cloned()
            .partition(|q| q.animal.is_some());
        Self {
            time: now.tick as f32 * DT,
            lag,
            warning: n.holding.warning as f32 * DT,
            duel: Bout::heard(play, p.at),
            others,
            animals: (bodies.iter())
                .filter_map(|q| Animal::of(q, p.at, play, id))
                .collect(),
            bodies,
            spells: spells.collect(),
            wards: (then.wards.iter())
                .filter(|w| eyes.see(w.at, w.height))
                .copied()
                .collect(),
            items: then
                .items
                .nearby(p.at, PICTURE.max_element())
                .filter(|&(_, at, height)| eyes.see(at, height))
                .map(|(id, at, height)| Lying {
                    id: ItemId(id),
                    at,
                    height,
                })
                .collect(),
            shoals: crate::sim::food::SHOALS
                .iter()
                .filter(|t| {
                    play.land.solid.is_some()
                        && n.harvest.contains_key(&t.item)
                        && eyes.see(t.at, t.lift)
                })
                .map(|t| Shoal {
                    item: ItemId(t.item),
                    at: t.at,
                    distance: p.at.distance(t.at),
                    can: t.can(f),
                })
                .collect(),
            marks: if now.actors[id].hp > 0. && f.magpie() {
                then.items
                    .nearby(p.at, MAGPIE)
                    .filter(|&(_, at, height)| eyes.marked(p.lift, at, height, MAGPIE))
                    .map(|(_, at, _)| Mark { at })
                    .collect()
            } else {
                vec![]
            },
            spots: spots::seen(
                nearby(&then.spots, &then.spots_by_place, p.at),
                p.at,
                f,
                n,
                eyes,
            ),
            stations: spots::stations(play, p.at, |at, height| eyes.see(at, height)),
            me,
            solids,
            walls: then.walls,
            ..Self::default()
        }
    }
    /// Friends and party, and names for everybody in the events and behind the spells who is not
    /// in sight.
    pub(super) fn know(&mut self, then: &Frame, brain: &dyn Brain, bonds: &Bonds) {
        let me = &self.me.name;
        let owned = |names: &mut dyn Iterator<Item = &str>| names.map(String::from).collect();
        self.friends = (bonds.friends.get(me)).map_or(vec![], |f| f.all().to_vec());
        self.party = bonds.parties.with(me).cloned().collect();
        self.invited_by = owned(&mut bonds.parties.invited_by(me));
        self.invited = owned(&mut bonds.parties.invited(me));
        for p in &mut self.others {
            (p.friend, p.party) = (self.friends.contains(&p.name), self.party.contains(&p.name));
        }
        self.sparring = brain.rival();
        let mut ids: Vec<_> = self.spells.iter().map(|v| v.owner).collect();
        ids.extend(self.sparring);
        for e in &self.events {
            match e {
                Event::OtherHurt { id, by } => ids.extend([*id, *by]),
                Event::OtherDown { id } => ids.push(*id),
                Event::Hurt { by, .. }
                | Event::Healed { by, .. }
                | Event::CastAtMe { by, .. }
                | Event::Invited { by } => ids.push(*by),
                Event::Said { by, word } => {
                    ids.push(*by);
                    if let Word::Attack(id) | Word::Coming(id) = word {
                        ids.push(*id);
                    }
                }
                Event::Died { by } | Event::Teleported { by, .. } => ids.extend(by),
                _ => {}
            }
        }
        ids.sort_unstable();
        ids.dedup();
        ids.retain(|i| *i != self.me.id && self.person(*i).is_none());
        self.known = (ids.iter().filter_map(|i| then.people.get(*i)))
            .filter(|p| then.stays[p.id].is_some())
            .map(|p| Known {
                id: p.id,
                name: p.name.clone(),
                animal: p.animal.map(|m| m.kind.name().into()),
            })
            .collect();
    }
    /// Whoever has this id, be it a person or an animal.
    pub fn person(&self, id: usize) -> Option<&Person> {
        let mut all = self.others.iter().chain(&self.bodies);
        all.find(|p| p.id == id)
    }
    /// Whether no wall and no floor is between me and a place.
    pub(super) fn open(&self, at: Vec2, height: f32) -> bool {
        let me = &self.me;
        self.walls.clear(me.at, me.height, at, height)
    }
    /// The nearest place on dry ground, in the world one with room for a body.
    pub(super) fn dry(&self, at: Vec2) -> Vec2 {
        self.dry_on(at, self.me.height)
    }
    /// The same on another floor.
    pub(super) fn dry_on(&self, at: Vec2, height: f32) -> Vec2 {
        let Some(walls) = self.walls.0 else {
            return super::way::dry(at);
        };
        let at = at.clamp(walls.low + 0.5, walls.high - 0.5);
        let around = |i: usize| at + Vec2::from_angle(i as f32 * 2.4) * (0.35 * (i as f32).sqrt());
        let fits = |p: &Vec2| {
            let lift = walls.stand(*p, height);
            depth_at(*p, lift) == 0. && walls.room(*p, lift)
        };
        (0..200).map(around).find(fits).unwrap_or(self.me.at)
    }
    /// The middle of all that I care for: of the field, or in the world where I am.
    pub(super) fn middle(&self) -> Vec2 {
        self.walls.0.map_or(Vec2::ZERO, |_| self.me.at)
    }
    /// Where somebody is by now if they went on as seen.
    pub fn guess(&self, p: &Person, seconds: f32) -> Vec2 {
        let speed = if p.down { Vec2::ZERO } else { p.speed };
        p.at + speed.clamp_length_max(8.) * (self.lag + seconds)
    }
}

/// Attackers of the same one in one look. So everybody who is hurt is told of, in any crowd.
const OTHERS: usize = 2;
/// Add what one frame tells a bot. `before` is the frame ahead of it.
pub(super) fn notice(events: &mut Vec<Event>, id: usize, before: &Frame, new: &Frame) {
    let me = &new.people[id];
    let eyes = Eyes::new(new.walls.0.is_some(), me.at, me.height);
    let see = |p: &Person| eyes.see(p.at, p.height);
    // What befalls animals is not told. Whoever wants to know looks at them.
    let other = |p: &Person| p.animal.is_none() && new.stays[p.id].is_some() && see(p);
    for &(hurt, by, with, amount) in &new.touches {
        if hurt == id && amount > 0. {
            let same = events.iter_mut().find_map(|e| match e {
                Event::Hurt {
                    by: b,
                    with: w,
                    amount,
                } if (*b, *w) == (by, with) => Some(amount),
                _ => None,
            });
            match same {
                Some(sum) => *sum += amount,
                None => events.push(Event::Hurt { by, with, amount }),
            }
        } else if hurt == id {
            let same = events.iter_mut().find_map(|e| match e {
                Event::Healed { by: b, amount } if *b == by => Some(amount),
                _ => None,
            });
            match same {
                Some(sum) => *sum -= amount,
                None => events.push(Event::Healed {
                    by,
                    amount: -amount,
                }),
            }
        } else if amount > 0. && by != hurt && (new.people.get(hurt)).is_some_and(other) {
            let event = Event::OtherHurt { id: hurt, by };
            let same = |e: &&Event| matches!(e, Event::OtherHurt { id, .. } if *id == hurt);
            if !events.contains(&event) && events.iter().filter(same).count() < OTHERS {
                events.push(event);
            }
        }
    }
    for p in nearby(&new.people, &new.people_by_place, me.at) {
        let Some(was) = before.people.get(p.id) else {
            continue;
        };
        if p.id == id || before.stays[p.id] != new.stays[p.id] || !other(p) {
            continue;
        }
        if p.down && !was.down {
            events.push(Event::OtherDown { id: p.id });
        }
        if let Some(d) = p.doing
            && let Some(spell) = d.spell()
            && was.doing.is_none_or(|o| o.since > d.since)
            && (p.faces(me.at, 0.9)
                || new.spells.iter().any(|v| {
                    // Whoever aims ahead of a runner looks past them.
                    (v.owner, v.what) == (p.id, Action::Cast(Strike))
                        && v.at.distance(me.at) < v.size + 3.
                }))
        {
            events.push(Event::CastAtMe { by: p.id, spell });
        }
    }
    let of_me = |hurts: bool| {
        let mine = move |t: &&(usize, usize, Action, f32)| t.0 == id && (t.3 > 0.) == hurts;
        new.touches.iter().rfind(mine).map(|t| t.1)
    };
    match (before.people[id].down, me.down) {
        (false, true) => events.push(Event::Died { by: of_me(true) }),
        (true, false) => events.push(Event::Risen {
            by: of_me(false).map(|i| new.people[i].name.clone()),
        }),
        _ => {}
    }
    let mine = new.told.iter().filter(|t| t.0 == id);
    events.extend(mine.map(|t| t.1.clone()));
}

#[test]
fn the_riders_speed_is_the_mounts_speed_in_each_picture() {
    use crate::sim::{Beast, Pad, Server, items::Pick, mounts::Order};
    let mut s = Server::sandbox(35);
    s.loose(Beast::Donkey, &[1]);
    let (a, p) = s.stage();
    a[1].at = a[0].at + Vec2::X * 1.5;
    a[1].dir = Vec2::Y;
    p.fighters[0].name = "Elm".into();
    p.fighters[1].mount.get_or_insert_with(Box::default).owner = "Elm".into();
    s.play_step([Pad {
        pick: Some(Pick::Mount(Order::Ride(1))),
        ..Default::default()
    }]);
    assert_eq!(s.snapshot().controlled().saddle, Some(1));
    let ride = Pad {
        movement: Vec2::Y,
        aim: Vec2::Y * 10.,
        sprint: true,
        ..Default::default()
    };
    for _ in 0..24 {
        s.play_step([ride]);
    }
    let before = s.snapshot().actors[0].at;
    s.play_step([ride]);
    let moving = Frame::of(s.snapshot(), &[0]);
    let speed = moving.people[0].speed;
    assert!(speed.length() > 1.);
    assert_eq!(speed, moving.people[1].speed);
    assert!((s.snapshot().actors[0].at - before - speed * DT).length() < 0.001);
    let brain = super::brains::Careful::default();
    assert_eq!(View::of(0, &moving, s.snapshot(), &brain).me.speed, speed);
    s.play_step([Pad {
        pick: Some(Pick::Mount(Order::Dismount)),
        ..Default::default()
    }]);
    for _ in 0..30 {
        s.play_step([Pad::default()]);
    }
    assert_eq!(
        View::of(0, &moving, s.snapshot(), &brain).me.speed,
        Vec2::ZERO
    );
    assert_eq!(moving.people[0].speed, speed);
}

#[test]
fn magpie_glints_use_the_last_picture_and_give_no_item_names() {
    use crate::sim::{
        Part, Server,
        items::{Loose, Thing},
    };
    for charm in ["Q01", "Q09"] {
        let mut server = Server::crowd(
            5,
            &[Part {
                name: "Ash".into(),
                at: Vec2::ZERO,
                dir: Vec2::X,
                human: 0,
                kit: vec![charm],
                runes: 0,
                skills: Default::default(),
            }],
        );
        let (a, p) = server.stage();
        let at = a[0].at;
        p.items.clear();
        for (x, lift) in [(1., 0.), (24., 0.), (15., 4.), (60., 0.)] {
            p.items.push(Loose {
                at: at + Vec2::X * x,
                lift,
                thing: Thing::new(0),
            });
        }
        let frame = Frame::of(server.snapshot(), &[0]);
        let expected: Vec<_> = server.snapshot().item_marks(0, MAGPIE).collect();
        server.stage().1.items.clear();
        let view = View::of(
            0,
            &frame,
            server.snapshot(),
            &super::brains::Careful::default(),
        );
        assert_eq!(view.items.len(), 1);
        if charm == "Q09" {
            assert_eq!(view.marks.len(), 2);
            assert_eq!(
                view.marks.iter().map(|m| m.at).collect::<Vec<_>>(),
                expected
            );
            #[cfg(feature = "minds")]
            {
                let mark = serde_json::to_value(view.marks[1]).unwrap();
                assert_eq!(mark.as_object().unwrap().len(), 1);
                assert!(mark.get("at").is_some());
            }
        } else {
            assert!(view.marks.is_empty());
        }
    }
}

#[test]
fn reputation_follows_visible_people_only() {
    let mut server = crate::sim::Server::sandbox(1);
    let (a, play) = server.stage();
    play.fighters[0].reputation = 3;
    play.fighters[1].reputation = -2;
    play.fighters[2].reputation = -3;
    a[2].at = Vec2::X * 1000.;
    let s = server.snapshot();
    let frame = Frame::of(s, &[0]);
    let view = View::of(0, &frame, s, &super::brains::Careful::default());
    assert_eq!(view.me.reputation, 3);
    assert_eq!(
        view.others.iter().find(|q| q.id == 1).unwrap().reputation,
        -2
    );
    assert!(!view.others.iter().any(|q| q.id == 2));
}

#[test]
fn many_eyes_see_the_same_things_and_events_in_the_same_order() {
    use crate::sim::{Part, Server, beasts::HERDS};
    let people: Vec<_> = HERDS
        .iter()
        .flat_map(|h| h.spots.iter().take(2))
        .enumerate()
        .map(|(i, &at)| Part {
            name: format!("Walker{i}"),
            at,
            dir: Vec2::X,
            human: 0,
            kit: vec![],
            runes: 0,
            skills: Default::default(),
        })
        .collect();
    let ids: Vec<_> = (0..people.len()).collect();
    let server = Server::river(&people);
    let s = server.snapshot();
    let before = Frame::of(s, &ids);
    let mut shared = before.clone();
    for p in shared.people.iter_mut().take(ids.len()).step_by(2) {
        p.down = true;
    }
    let mut direct = shared.clone();
    assert!(direct.people_by_place.take().is_some());
    assert!(direct.spots_by_place.take().is_some());
    assert!(direct.solids_by_place.take().is_some());
    let brain = super::brains::Careful::default();
    for id in ids {
        let see = |f| {
            let mut news = vec![];
            notice(&mut news, id, &before, f);
            (View::of(id, f, s, &brain), news)
        };
        assert_eq!(see(&shared), see(&direct), "observer {id}");
    }
}
