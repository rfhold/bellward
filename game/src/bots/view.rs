//! What a player at one character could see and know. All of it is plain data: numbers, names
//! and lists, with nothing that points back into the simulation.
use super::{Brain, Element, ItemId, Tie, orders::Word};
use crate::sim::{
    Action, BURST_RADIUS, DT, Effect, Event as Told, Kind, NOVA_RADIUS, NOVA_TRAVEL, Snapshot,
    Spell::{self, *},
    items::{self, PAGES},
    rules::ROLL_COST,
    size,
};
use glam::{Vec2, Vec3Swizzles, vec2};
use serde::{Deserialize, Serialize};

/// Half of the picture a player has at the usual zoom, in metres on the ground.
pub const PICTURE: Vec2 = vec2(9.45, 7.95);
/// Whether a place is inside the picture around `me`.
pub fn shown(me: Vec2, at: Vec2) -> bool {
    (at - me).abs().cmple(PICTURE).all()
}
pub(super) const BODY: f32 = 0.38;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct View {
    /// Seconds since the world began.
    pub time: f32,
    /// How old everything but `me` is, in seconds.
    pub lag: f32,
    pub me: Me,
    pub others: Vec<Person>,
    pub spells: Vec<Flying>,
    pub wards: Vec<Ward>,
    /// Items on the ground.
    pub items: Vec<Lying>,
    /// Trees and rocks.
    pub solids: Vec<Solid>,
    /// Since the last look, oldest first.
    pub events: Vec<Event>,
    /// Who did something without being in sight.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub known: Vec<Known>,
}
/// Somebody of whom only the name is known now.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Known {
    pub id: usize,
    pub name: String,
    pub team: u8,
    pub kind: Tie,
}
/// What is left of somebody whose health is 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Haunt {
    /// Tied to the body. A friend can revive it.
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
    pub id: usize,
    pub name: String,
    pub team: u8,
    #[serde(with = "super::point")]
    pub at: Vec2,
    #[serde(with = "super::point")]
    pub speed: Vec2,
    #[serde(with = "super::point")]
    pub facing: Vec2,
    /// Seen as late as everything else.
    pub health: f32,
    pub stamina: f32,
    pub runes: Runes,
    /// Spells with a page in the held book.
    pub pages: Vec<Page>,
    pub doing: Option<Doing>,
    pub weapons: Weapons,
    pub pack: Vec<ItemId>,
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
    /// Whether runes and pages allow it.
    pub fn can(&self, spell: Spell, power: u8) -> bool {
        self.has_page(spell)
            && self.runes.of(Element::ALL[spell.element()]) >= crate::sim::rules::rune_cost(power)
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
    pub id: usize,
    pub name: String,
    pub team: u8,
    /// Who it is to whoever looks.
    #[serde(default)]
    pub kind: Tie,
    #[serde(with = "super::point")]
    pub at: Vec2,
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
    /// A bound one is where its body lies, a free one where it walks.
    #[serde(default)]
    pub ghost: Option<Haunt>,
}
impl Person {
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
    pub team: u8,
    /// Who its owner is to whoever looks.
    #[serde(default)]
    pub kind: Tie,
    #[serde(with = "super::point")]
    pub at: Vec2,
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
    pub team: u8,
    #[serde(with = "super::point")]
    pub at: Vec2,
    #[serde(with = "super::point")]
    pub facing: Vec2,
    pub size: f32,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Lying {
    pub id: ItemId,
    #[serde(with = "super::point")]
    pub at: Vec2,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Solid {
    #[serde(with = "super::point")]
    pub at: Vec2,
    pub radius: f32,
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
    AllyHurt {
        id: usize,
        by: usize,
    },
    AllyDown {
        id: usize,
    },
    FoeDown {
        id: usize,
    },
    /// Somebody who is no ally started a cast toward me.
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
    Refused,
    /// What the hands did has taken effect and is over.
    Done {
        what: Action,
    },
    /// Words of a friend, or a text of anybody who could be seen from here.
    Said {
        by: usize,
        word: Word,
    },
    /// I am a ghost now.
    Died {
        by: Option<usize>,
    },
    /// I live again, by the name of a friend or at my grave.
    Risen {
        by: Option<String>,
    },
}

/// The world in one tick as anybody could see it, before it is cut down to one bot.
#[derive(Clone, Debug, Default)]
pub(super) struct Frame {
    tick: u32,
    pub(super) people: Vec<Person>,
    spells: Vec<Flying>,
    wards: Vec<Ward>,
    items: Vec<Lying>,
    solids: Vec<Solid>,
    /// Who, by whom, with what and how much.
    touches: Vec<(usize, usize, Action, f32)>,
    /// Runes that ran out, empty stamina and refusals, by character.
    told: Vec<(usize, Event)>,
}

pub(crate) fn reach(spell: Spell) -> f32 {
    match spell {
        Beam | Chain | Link | Inferno | Lance => 12.,
        Fire | Ice | Push => 8.85,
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
        Action::Cast(Fire | Ice | Push) => 24.,
        Action::Bow => 32.,
        _ => 0.,
    }
}
pub(super) fn doing(f: &crate::sim::Fighter) -> Option<Doing> {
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

impl Frame {
    /// Who `other` is to a brain of the team `mine`.
    fn kind(&self, other: usize, mine: u8, brain: &dyn Brain) -> Tie {
        let p = self.people.get(other);
        p.map_or(Tie::Stranger, |p| brain.kind(mine, &p.name, p.team))
    }
    pub(super) fn of(s: &Snapshot) -> Self {
        let play = s.play.as_ref().expect("bots need the training grounds");
        let team = |id: usize| play.fighters.get(id).map_or(0, |f| f.team);
        let people: Vec<_> = (play.fighters.iter().zip(&s.actors).enumerate())
            .map(|(id, (f, p))| (id, f, p, haunt(f)))
            .map(|(id, f, p, ghost)| (id, f, p, ghost, seen(s, id, ghost)))
            .map(|(id, f, p, ghost, q)| Person {
                id,
                name: f.name.clone(),
                team: f.team,
                kind: Tie::Stranger,
                at: q.at,
                speed: q.velocity + q.locomotion,
                facing: q.dir,
                health: p.hp,
                down: p.hp <= 0.,
                doing: doing(f),
                weapons: weapons(f),
                rolling: f.roll != 0,
                chilled: p.chill > 0.,
                frozen: f.frozen > 0.,
                ghost,
            })
            .collect();
        let mut frame = Self {
            tick: s.tick,
            ..Self::default()
        };
        for v in &s.effects {
            frame.effect(v, s.tick, team(v.owner));
        }
        for p in people.iter().filter(|p| !p.down) {
            // Streams are judged by the hands that hold them.
            let Some(d) = p.doing.filter(|d| d.gathered >= 1.) else {
                continue;
            };
            if let Some(spell) = d.spell().filter(|s| s.stream()) {
                frame.spells.push(Flying {
                    what: d.action,
                    owner: p.id,
                    team: p.team,
                    kind: Tie::Stranger,
                    at: p.at,
                    speed: Vec2::ZERO,
                    size: 0.12 * size(d.power),
                    shape: Shape::Stream {
                        to: p.at + p.facing * reach(spell),
                    },
                    age: d.since,
                    meets: None,
                });
            }
        }
        let live = |a: &&crate::sim::Arrow| a.rest.is_none() && !a.spent;
        for a in play.arrows.iter().filter(live) {
            frame.spells.push(Flying {
                what: Action::Bow,
                owner: a.owner,
                team: team(a.owner),
                kind: Tie::Stranger,
                at: a.at.xz(),
                speed: a.velocity.xz(),
                size: 0.,
                shape: Shape::Ball { left: 14. },
                age: a.age as f32 * DT,
                meets: None,
            });
        }
        frame.items = (play.items.iter())
            .map(|l| Lying {
                id: ItemId(l.item),
                at: l.at,
            })
            .collect();
        frame.solids = (s.actors.iter())
            .filter(|a| a.kind.rooted() && a.hp > 0.)
            .map(|a| Solid {
                at: a.at,
                radius: a.radius(),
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
                    Told::Refused(_) => Event::Refused,
                    Told::Crumbled(_) => continue,
                };
                frame.told.push((id, event));
            }
        }
        frame.people = people;
        frame
    }
    fn effect(&mut self, v: &Effect, tick: u32, team: u8) {
        let (spell, shape, reach, speed) = match v.kind {
            Kind::Ward(spell) => {
                self.wards.push(Ward {
                    spell,
                    owner: v.owner,
                    team,
                    at: v.a,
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
            team,
            kind: Tie::Stranger,
            at: v.a,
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
    fn meeting(&self, me: Vec2, solids: &[Solid]) -> Option<f32> {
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
                let splash = match self.what {
                    Action::Cast(Inferno) => 2.4,
                    Action::Cast(Spark) => 1.2,
                    _ => 0.,
                };
                let direct = side < BODY + self.size + 0.12 && along > -BODY && along < left + 0.4;
                let near = (self.at + dir * left).distance(me) < splash + BODY;
                (direct || near).then(|| along.clamp(0., left) / pace)
            }
            Shape::Stream { to: end } => {
                let axis = end - self.at;
                let along = to.dot(axis.normalize_or_zero());
                let side = to.perp_dot(axis.normalize_or_zero()).abs();
                (side < BODY + self.size && along > 0. && along < axis.length() + BODY)
                    .then_some(0.)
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
                (share < 1. && when > 0.).then_some(when)
            }
            Shape::Whirl => (to.length() < self.size).then_some(0.),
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
                let i = PAGES.iter().position(|p| p.0 == id)?;
                Some(Page {
                    spell: [Inferno, Strike, Dome, Revive, Vortex, Lance][i],
                    uses: page.uses,
                })
            })
            .collect();
        let me = Me {
            id,
            name: f.name.clone(),
            team: f.team,
            at: p.at,
            speed: p.velocity + p.locomotion,
            facing: p.dir,
            health: then.people[id].health,
            stamina: f.stamina,
            runes: Runes::new(if f.endless { [999; 7] } else { f.gear.runes() }),
            pages,
            doing: doing(f),
            weapons: weapons(f),
            pack: f.gear.pack.iter().map(|t| ItemId(t.item)).collect(),
            can_roll: f.roll_cd == 0 && !f.bursting() && f.stamina >= ROLL_COST && f.depth < 1.1,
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
        let solids: Vec<_> = (then.solids.iter())
            .filter(|s| shown(p.at, s.at))
            .copied()
            .collect();
        let spells = then.spells.iter().filter_map(|v| {
            let end = match v.shape {
                Shape::Stream { to } => to,
                _ => v.at,
            };
            if !shown(p.at, v.at) && !shown(p.at, end) {
                return None;
            }
            let mut v = *v;
            v.kind = then.kind(v.owner, f.team, brain);
            if v.owner != id && ghost.is_none() {
                v.meets = v.meeting(p.at, &solids).and_then(|t| {
                    let left = t - lag;
                    let stays = matches!(v.shape, Shape::Stream { .. } | Shape::Whirl);
                    (stays || left > -0.05).then_some(left.max(0.))
                });
            }
            Some(v)
        });
        Self {
            time: now.tick as f32 * DT,
            lag,
            others: (then.people.iter())
                .filter(|q| q.id != id && shown(p.at, q.at))
                .map(|q| Person {
                    kind: then.kind(q.id, f.team, brain),
                    ..q.clone()
                })
                .collect(),
            spells: spells.collect(),
            wards: (then.wards.iter())
                .filter(|w| shown(p.at, w.at))
                .copied()
                .collect(),
            items: (then.items.iter())
                .filter(|l| shown(p.at, l.at))
                .copied()
                .collect(),
            me,
            solids,
            events: vec![],
            known: vec![],
        }
    }
    /// Names for everybody in the events and behind the spells who is not in sight.
    pub(super) fn name_unseen(&mut self, then: &Frame, brain: &dyn Brain) {
        let mut ids: Vec<_> = self.spells.iter().map(|v| v.owner).collect();
        for e in &self.events {
            match e {
                Event::AllyHurt { id, by } => ids.extend([*id, *by]),
                Event::AllyDown { id } | Event::FoeDown { id } => ids.push(*id),
                Event::Hurt { by, .. } | Event::Healed { by, .. } | Event::CastAtMe { by, .. } => {
                    ids.push(*by)
                }
                Event::Said { by, word } => {
                    ids.push(*by);
                    if let Word::Attack(id) | Word::Coming(id) = word {
                        ids.push(*id);
                    }
                }
                Event::Died { by } => ids.extend(by),
                _ => {}
            }
        }
        ids.sort_unstable();
        ids.dedup();
        ids.retain(|i| *i != self.me.id && self.others.iter().all(|p| p.id != *i));
        self.known = (ids.iter().filter_map(|i| then.people.get(*i)))
            .map(|p| Known {
                id: p.id,
                name: p.name.clone(),
                team: p.team,
                kind: then.kind(p.id, self.me.team, brain),
            })
            .collect();
    }
    pub fn person(&self, id: usize) -> Option<&Person> {
        self.others.iter().find(|p| p.id == id)
    }
    /// Standing people of another team.
    pub fn foes(&self) -> impl Iterator<Item = &Person> {
        let mine = self.me.team;
        (self.others.iter()).filter(move |p| p.team != 0 && p.team != mine && !p.down)
    }
    /// People of my team, also those who are down.
    pub fn allies(&self) -> impl Iterator<Item = &Person> {
        let mine = self.me.team;
        (self.others.iter()).filter(move |p| mine != 0 && p.team == mine)
    }
    /// Where somebody is by now if they went on as seen.
    pub fn guess(&self, p: &Person, seconds: f32) -> Vec2 {
        let speed = if p.down { Vec2::ZERO } else { p.speed };
        p.at + speed.clamp_length_max(8.) * (self.lag + seconds)
    }
}

/// Add what one frame tells a bot. `before` is the frame ahead of it.
pub(super) fn notice(
    events: &mut Vec<Event>,
    id: usize,
    before: &Frame,
    new: &Frame,
    brain: &dyn Brain,
) {
    let me = &new.people[id];
    let kind = |other: usize| new.kind(other, me.team, brain);
    let see = |at: Vec2| shown(me.at, at);
    for &(hurt, by, with, amount) in &new.touches {
        let friend = hurt != id && kind(hurt) == Tie::Ally;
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
        } else if friend && amount > 0. && by != hurt && see(new.people[hurt].at) {
            let event = Event::AllyHurt { id: hurt, by };
            if !events.contains(&event) {
                events.push(event);
            }
        }
    }
    for (p, was) in new.people.iter().zip(&before.people) {
        if p.id == id || !see(p.at) {
            continue;
        }
        let friend = kind(p.id) == Tie::Ally;
        if p.down && !was.down {
            match kind(p.id) {
                Tie::Ally => events.push(Event::AllyDown { id: p.id }),
                Tie::Foe => events.push(Event::FoeDown { id: p.id }),
                Tie::Stranger => {}
            }
        }
        if let Some(d) = p.doing
            && let Some(spell) = d.spell()
            && was.doing.is_none_or(|o| o.since > d.since)
            && !friend
            && p.faces(me.at, 0.9)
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
