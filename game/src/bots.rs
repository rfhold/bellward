//! Bots: characters that a brain plays through the same buttons a player has.
//!
//! `Bots::pads` looks at the newest state and returns one `Pad` for each character. What a bot
//! sees (`View`) is late by its reaction time and cut to the picture of a player. What it wants
//! (`Orders`) becomes a `Pad` in every tick. The simulation cannot tell a bot from a player.
pub mod arena;
pub mod bonds;
pub mod brains;
mod orders;
mod sight;
pub mod spots;
mod view;
pub mod way;
use crate::sim::{DT, Pad, Server, Snapshot, items};
pub use bonds::{Bond, Bonds, Friends, Parties};
pub use orders::{Buttons, Change, Goods, Hands, Once, Orders, Target, Walk, Word};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
#[cfg(feature = "minds")]
pub(crate) use view::reach;
pub use view::{
    Doing, Event, Flying, Haunt, Known, Lying, Me, PICTURE, Page, Person, Runes, Shape, Solid,
    View, Ward, Weapons, shown,
};

/// How good a bot is with eyes and hands. Being clever is up to the brain.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Temper {
    /// Seconds until it knows what happened. Never below `QUICKEST`.
    pub reaction: f32,
    /// Largest error of the aim in radians, and as a share of the distance.
    pub error: f32,
    /// How fast the aim comes round, in radians a second.
    pub turn: f32,
    /// Seconds from one thought to the next.
    pub think: f32,
}
/// No reaction is faster than a tenth of a second.
pub const QUICKEST: f32 = 0.1;
impl Default for Temper {
    fn default() -> Self {
        Self {
            reaction: 0.2,
            error: 0.05,
            turn: 9.,
            think: 0.1,
        }
    }
}

fn ticks(seconds: f32) -> u32 {
    (seconds / DT).round() as u32
}
/// Places are written as x and y.
pub(crate) mod point {
    use super::*;
    #[derive(Serialize, Deserialize)]
    struct Point {
        x: f32,
        y: f32,
    }
    pub fn serialize<S: serde::Serializer>(v: &glam::Vec2, s: S) -> Result<S::Ok, S::Error> {
        Point { x: v.x, y: v.y }.serialize(s)
    }
    pub fn deserialize<'a, D: serde::Deserializer<'a>>(d: D) -> Result<glam::Vec2, D::Error> {
        Point::deserialize(d).map(|p| glam::vec2(p.x, p.y))
    }
    pub mod maybe {
        use super::*;
        pub fn serialize<S: serde::Serializer>(
            v: &Option<glam::Vec2>,
            s: S,
        ) -> Result<S::Ok, S::Error> {
            v.map(|v| Point { x: v.x, y: v.y }).serialize(s)
        }
        pub fn deserialize<'a, D: serde::Deserializer<'a>>(
            d: D,
        ) -> Result<Option<glam::Vec2>, D::Error> {
            let p = Option::<Point>::deserialize(d)?;
            Ok(p.map(|p| glam::vec2(p.x, p.y)))
        }
    }
}
/// An item of the catalog, written as its ID, such as `A03`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct ItemId(u8);
impl ItemId {
    pub fn info(self) -> &'static items::Item {
        &items::ITEMS[usize::from(self.0)]
    }
}
impl From<ItemId> for String {
    fn from(id: ItemId) -> Self {
        id.info().id.into()
    }
}
impl TryFrom<String> for ItemId {
    type Error = String;
    fn try_from(id: String) -> Result<Self, String> {
        items::index(&id).map(Self).ok_or(format!("no item {id}"))
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Element {
    Arcane,
    Fire,
    Storm,
    Ward,
    Life,
    Wind,
    Ice,
}
impl Element {
    /// In the order of `items::RUNES`.
    pub const ALL: [Self; 7] = [
        Self::Arcane,
        Self::Fire,
        Self::Storm,
        Self::Ward,
        Self::Life,
        Self::Wind,
        Self::Ice,
    ];
}

/// Numbers from a seed, so that the same seed gives the same fight.
#[derive(Clone, Debug)]
pub struct Dice(u32);
impl Dice {
    pub fn new(seed: u32) -> Self {
        Self(seed.wrapping_mul(0x9e3779b9) ^ 0x5bd1e995)
    }
    /// 0 to 1.
    pub fn roll(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.0 >> 8) as f32 / 16777216.
    }
    /// -1 to 1.
    pub fn spread(&mut self) -> f32 {
        self.roll() * 2. - 1.
    }
}

/// Why a brain could not go on, and where.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Fault {
    pub message: String,
    pub line: u32,
}
impl Fault {
    #[track_caller]
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            line: std::panic::Location::caller().line(),
        }
    }
}
pub trait Brain: Send + Sync {
    /// Look, then change the orders. Orders that stay as they are go on.
    fn think(&mut self, view: &View, orders: &mut Orders, dice: &mut Dice) -> Result<(), Fault>;
    /// Whether it goes on as a ghost. The others lie there until somebody revives them.
    fn haunts(&self) -> bool {
        false
    }
    /// Told once before a staged fight: who stands on my side, me included, and whom I fight.
    fn sides(&mut self, _mine: &[usize], _others: &[usize]) {}
    /// The one I practise against, for scripts.
    fn rival(&self) -> Option<usize> {
        None
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Reason {
    /// The brain hit an error. A safe one plays on in its place.
    Failed,
    /// The brain named a condition with `Orders::ask` and goes on.
    Asked,
}
/// All that somebody needs to write a better brain.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Report {
    pub reason: Reason,
    pub bot: usize,
    /// Seconds since the world began.
    pub time: f32,
    pub message: String,
    /// 0 when the brain asked.
    pub line: u32,
    pub view: View,
    pub orders: Orders,
}

struct Bot {
    id: usize,
    temper: Temper,
    brain: Box<dyn Brain>,
    orders: Orders,
    body: orders::Body,
    dice: Dice,
    /// Not everybody thinks in the same tick.
    phase: u32,
    events: Vec<Event>,
}
/// A text in the air, for the window and for the history of whoever heard it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Spoken {
    pub tick: u32,
    pub by: usize,
    pub text: String,
    /// It went to the party, and to nobody else.
    pub party: bool,
    /// A script sent it, for other scripts. It wakes nobody and is not shown.
    #[serde(default)]
    pub signal: bool,
    /// The place that it is about.
    #[serde(with = "point::maybe")]
    pub place: Option<glam::Vec2>,
    /// Everybody who could see the speaker, or the others in its party. Near, a ghost is heard
    /// only by ghosts.
    pub heard: Vec<usize>,
}
/// For whom a text is.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum To {
    /// Whoever can see the speaker.
    #[default]
    Near,
    /// The others in the party, wherever they are, dead or alive. It may be about a place.
    Party(Option<glam::Vec2>),
}
/// Why a text was not spoken.
pub const NO_PARTY: &str = "no party";
pub const TOO_MUCH: &str = "too much";
struct Said {
    tick: u32,
    event: Event,
    to: Vec<usize>,
}
/// Letters in one text.
pub const TEXT_MOST: usize = 200;
/// Nobody says more texts than this within as many seconds.
const TEXTS: (usize, f32) = (4, 8.);
/// Changes of friends and party in one thought.
const BONDS: usize = 50;
/// Whether `id` would hear `by` near by: nothing stands between them. The dead talk and hear like
/// the living. Animals do not count.
pub fn hears(s: &Snapshot, id: usize, by: usize) -> bool {
    if s.actors[id].kind.beast().is_some() {
        return false;
    }
    let (me, other) = (s.self_of(id), s.self_of(by));
    let eyes = || sight::Eyes::new(s.solid().is_some(), me.at, me.lift);
    id != by && eyes().see(other.at, other.lift)
}
/// Whether `id` meets `by`: as `hears`, but the living do not meet a ghost.
pub fn meets(s: &Snapshot, id: usize, by: usize) -> bool {
    let ghost = |i: usize| (s.play.as_ref()).is_some_and(|p| p.fighters[i].ghost.is_some());
    (ghost(id) || !ghost(by)) && hears(s, id, by)
}

/// Every bot of a world.
#[derive(Default)]
pub struct Bots {
    bots: Vec<Bot>,
    /// The newest last. It reaches back as far as the slowest reaction.
    frames: VecDeque<view::Frame>,
    /// What was said, until everybody has heard it.
    said: Vec<Said>,
    /// The texts of the last seconds, oldest first.
    pub spoken: VecDeque<Spoken>,
    pub bonds: Bonds,
    /// New invitations, by whom and to whom. Whoever tells of them takes them out.
    pub invitations: Vec<(usize, usize)>,
    /// Failures and questions, oldest first. Whoever answers them takes them out.
    pub reports: Vec<Report>,
    /// Finds ways in the world. The field does without.
    ways: Option<Box<way::Ways>>,
}
const REPORTS: usize = 64;

impl Bots {
    pub fn add(&mut self, id: usize, temper: Temper, seed: u32, brain: Box<dyn Brain>) {
        let reaction = temper.reaction.max(QUICKEST);
        let mut dice = Dice::new(seed.wrapping_mul(31).wrapping_add(id as u32));
        self.bots.push(Bot {
            id,
            temper: Temper { reaction, ..temper },
            brain,
            orders: Orders::default(),
            body: orders::Body::new(glam::Vec2::ZERO),
            phase: (dice.roll() * 60.) as u32,
            dice,
            events: vec![],
        });
    }
    pub fn is_empty(&self) -> bool {
        self.bots.is_empty()
    }
    pub fn plays(&self, id: usize) -> bool {
        self.bots.iter().any(|b| b.id == id)
    }
    /// What a bot wants now.
    pub fn orders(&self, id: usize) -> Option<&Orders> {
        self.bots.iter().find(|b| b.id == id).map(|b| &b.orders)
    }
    /// Let everybody think in a tick of its own, as far as there are enough.
    pub fn spread(&mut self) {
        for (i, b) in self.bots.iter_mut().enumerate() {
            b.phase = i as u32;
        }
    }
    /// What a bot sees now, without its events.
    pub fn view(&self, id: usize, s: &Snapshot) -> Option<View> {
        let b = self.bots.iter().find(|b| b.id == id)?;
        let late = ticks(b.temper.reaction) as usize;
        let newest = self.frames.len().checked_sub(1)?;
        let then = &self.frames[newest.saturating_sub(late)];
        (id < then.people.len()).then(|| {
            let mut view = View::of(id, then, s, &*b.brain);
            view.know(then, &*b.brain, &self.bonds);
            view
        })
    }
    /// Say something, and who hears it, or why it was not spoken.
    pub fn speak(
        &mut self,
        s: &Snapshot,
        by: usize,
        text: &str,
        to: To,
    ) -> Result<Vec<usize>, &'static str> {
        let me = bonds::name(s, by);
        let parties = &self.bonds.parties;
        if to != To::Near && parties.with(&me).next().is_none() {
            return Err(NO_PARTY);
        }
        let plain: String = text
            .chars()
            .map(|c| if c.is_control() { ' ' } else { c })
            .collect();
        let text: String = plain.trim().chars().take(TEXT_MOST).collect();
        let since = |w: &Spoken| (s.tick - w.tick) as f32 * DT;
        self.spoken.retain(|w| since(w) < 2. * TEXTS.1);
        let lately = self.spoken.iter().filter(|w| w.by == by);
        if lately.filter(|w| since(w) < TEXTS.1).count() >= TEXTS.0 {
            return Err(TOO_MUCH);
        }
        let people = s.play.as_ref().map_or(0, |p| p.fighters.len());
        if text.is_empty() || by >= people {
            return Ok(vec![]);
        }
        let (heard, word, place): (Vec<_>, _, _) = match to {
            To::Near => (
                (0..people).filter(|i| hears(s, *i, by)).collect(),
                Word::Text(text.clone()),
                None,
            ),
            To::Party(at) => {
                let at = at.filter(|p| p.is_finite());
                let word = Word::Party {
                    text: text.clone(),
                    at,
                };
                let with = |i: &usize| {
                    s.actors[*i].kind.beast().is_none()
                        && parties.together(&me, &bonds::name(s, *i))
                };
                ((0..people).filter(with).collect(), word, at)
            }
        };
        self.said.push(Said {
            tick: s.tick,
            event: Event::Said { by, word },
            to: heard.clone(),
        });
        self.spoken.push_back(Spoken {
            tick: s.tick,
            by,
            text,
            party: to != To::Near,
            signal: false,
            place,
            heard: heard.clone(),
        });
        Ok(heard)
    }
    /// Tell the rules who is in one party with whom. They know each party by a number and nothing
    /// else about it.
    pub fn band(&self, server: &mut Server) {
        let fighters = &mut server.field().1.fighters;
        let numbers: Vec<_> = (fighters.iter().enumerate())
            .map(|(i, f)| {
                let mut others = self.bonds.parties.with(&f.name).peekable();
                others.peek()?;
                let place = |name: &String| fighters.iter().position(|f| f.name == *name);
                Some(1 + others.filter_map(place).fold(i, usize::min) as u32)
            })
            .collect();
        for (f, number) in fighters.iter_mut().zip(numbers) {
            f.party = number.unwrap_or(0);
        }
    }
    /// Change the friends or the party of `by`, or say why not.
    pub fn bond(&mut self, s: &Snapshot, by: usize, bond: Bond) -> Result<(), &'static str> {
        let me = bonds::name(s, by);
        let parties = &mut self.bonds.parties;
        match bond {
            Bond::Befriend(name) if name == me => return Err("that is you"),
            Bond::Befriend(name) => self.bonds.friends.entry(me).or_default().add(&name),
            Bond::Unfriend(name) => self.bonds.friends.entry(me).or_default().drop(&name),
            Bond::Invite(name) => {
                let people = s.play.as_ref().map_or(0, |p| p.fighters.len());
                let to = (0..people)
                    .find(|i| meets(s, *i, by) && bonds::name(s, *i) == name)
                    .ok_or("not in sight")?;
                parties.invite(&me, &name, s.tick)?;
                self.said.push(Said {
                    tick: s.tick,
                    event: Event::Invited { by },
                    to: vec![to],
                });
                self.invitations.push((by, to));
                let old = self.invitations.len().saturating_sub(REPORTS);
                self.invitations.drain(..old);
            }
            Bond::Join(name) => parties.join(&me, &name, s.tick)?,
            Bond::Leave if parties.with(&me).next().is_none() => return Err("no party"),
            Bond::Leave => parties.leave(&me),
        }
        Ok(())
    }
    /// One pad for each character. Those without a bot stand still.
    pub fn pads(&mut self, s: &Snapshot) -> Vec<Pad> {
        let slowest = self.bots.iter().map(|b| ticks(b.temper.reaction)).max();
        let slowest = slowest.unwrap_or(0) as usize;
        self.frames.push_back(view::Frame::of(s));
        while self.frames.len() > slowest + 2 {
            self.frames.pop_front();
        }
        let count = self.frames.back().unwrap().people.len();
        let mut pads: Vec<_> = (s.actors.iter().take(count))
            .map(|p| Pad {
                aim: p.at + p.dir * 10.,
                ground: p.at + p.dir * 10.,
                ..Pad::default()
            })
            .collect();
        let world = s.solid().is_some() && !self.bots.is_empty();
        if world {
            (self.ways.get_or_insert_with(|| Box::new(way::Ways::new()))).renew(&s.actors);
        }
        self.bonds.parties.lapse(s.tick);
        self.said.retain(|w| s.tick - w.tick <= slowest as u32);
        let (mut texts, mut wishes) = (vec![], vec![]);
        for b in self.bots.iter_mut().filter(|b| b.id < count) {
            // A world that just began is seen as it began.
            let late = ticks(b.temper.reaction);
            let newest = self.frames.len() - 1;
            let at = newest.saturating_sub(late as usize);
            let then = &self.frames[at];
            if at > 0 {
                view::notice(&mut b.events, b.id, &self.frames[at - 1], then);
            }
            let new = self.said.iter().filter(|w| w.tick + late == s.tick);
            for w in new.filter(|w| w.to.contains(&b.id)) {
                b.events.push(w.event.clone());
            }
            let mut view = View::of(b.id, then, s, &*b.brain);
            if view.me.health <= 0. && s.actors[b.id].hp <= 0. && !b.brain.haunts() {
                b.orders = Orders::default();
                b.events.clear();
                continue;
            }
            let pause = ticks(b.temper.think).max(1);
            if s.tick % pause == b.phase % pause {
                view.events = std::mem::take(&mut b.events);
                view.know(then, &*b.brain, &self.bonds);
                if let Err(fault) = b.brain.think(&view, &mut b.orders, &mut b.dice) {
                    self.reports.push(Report {
                        reason: Reason::Failed,
                        bot: b.id,
                        time: s.tick as f32 * DT,
                        message: fault.message,
                        line: fault.line,
                        view: view.clone(),
                        orders: b.orders.clone(),
                    });
                    b.brain = Box::new(brains::Careful::default());
                    b.orders = Orders::default();
                }
                if let Some(message) = b.orders.ask.take() {
                    self.reports.push(Report {
                        reason: Reason::Asked,
                        bot: b.id,
                        time: s.tick as f32 * DT,
                        message,
                        line: 0,
                        view: view.clone(),
                        orders: b.orders.clone(),
                    });
                }
                let more = self.reports.len().saturating_sub(REPORTS);
                self.reports.drain(..more);
                for word in b.orders.say.drain(..) {
                    let word = match word {
                        Word::Text(text) => {
                            texts.push((b.id, text, To::Near));
                            continue;
                        }
                        Word::Party { text, at } => {
                            texts.push((b.id, text, To::Party(at)));
                            continue;
                        }
                        word => word,
                    };
                    self.said.push(Said {
                        tick: s.tick,
                        event: Event::Said { by: b.id, word },
                        to: (0..count).filter(|i| hears(s, *i, b.id)).collect(),
                    });
                }
                wishes.extend(b.orders.bonds.drain(..).map(|w| (b.id, w)));
            }
            let guide = self.ways.as_mut().map(|ways| way::Guide {
                ways,
                actors: &s.actors,
                who: b.id,
            });
            let (dice, events) = (&mut b.dice, &mut b.events);
            let gear = s.play.as_ref().map(|p| &p.fighters[b.id].gear);
            pads[b.id] = (b.body).pad(&mut b.orders, &view, gear, &b.temper, dice, events, guide);
        }
        if let Some(ways) = self.ways.as_mut() {
            ways.work(&s.actors);
        }
        for (by, text, to) in texts {
            // Too much is not spoken, and the handbook says so.
            if self.speak(s, by, &text, to).is_ok()
                && let Some(last) = self.spoken.back_mut()
                && (last.by, last.tick) == (by, s.tick)
            {
                last.signal = true;
            }
        }
        for (by, wish) in wishes {
            // A script was told already, from what it could see.
            let _ = self.bond(s, by, wish);
        }
        pads
    }
}

#[cfg(test)]
mod tests;
