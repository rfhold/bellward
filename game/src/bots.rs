//! Bots: characters that a brain plays through the same buttons a player has.
//!
//! `Bots::pads` looks at the newest state and returns one `Pad` for each character. What a bot
//! sees (`View`) is late by its reaction time and cut to the picture of a player. What it wants
//! (`Orders`) becomes a `Pad` in every tick. The simulation cannot tell a bot from a player.
pub mod arena;
pub mod bonds;
pub mod brains;
mod decision;
#[cfg(feature = "minds")]
pub mod fights;
mod orders;
mod parrots;
mod sight;
pub mod spots;
mod tactics;
mod view;
pub mod way;
use crate::sim::{DT, Pad, Server, Snapshot, items, stay};
pub use bonds::{Bond, Bonds, Friends, Parties};
pub use decision::{Decision, Flank, Perception, Response, Tactics};
pub use orders::{Buttons, Change, Goods, Hands, Once, Orders, Target, Walk, Word};
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, VecDeque},
    sync::Mutex,
};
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
pub struct ItemId(items::ItemIndex);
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
    /// Trial settings for the built-in fighters. Scripts retain their own policy.
    fn tactics(&mut self, _trial: Tactics) {}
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
    /// Whether its texts are spoken aloud. Only for people of the game itself: whoever has an author
    /// talks through that author, whatever the script sends.
    fn voice(&self) -> bool {
        false
    }
    /// This number belongs to somebody else from now on.
    fn forget(&mut self, _id: usize) {}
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
    fallback: bool,
    last_thought: Option<u32>,
    temper: Temper,
    brain: Box<dyn Brain>,
    orders: Orders,
    body: orders::Body,
    dice: Dice,
    /// Not everybody thinks in the same tick.
    phase: u32,
    events: Vec<Event>,
}
/// What a bot sees, and what it wants of others if it has just thought.
struct Thought {
    view: View,
    words: Vec<Word>,
    bonds: Vec<Bond>,
    reports: Vec<Report>,
}
impl Bot {
    /// Look, and think if it is time. It changes nothing that another bot looks at in this tick.
    /// `None`: this one lies there and waits.
    fn think(
        &mut self,
        s: &Snapshot,
        frames: &VecDeque<view::Frame>,
        said: &[Said],
        bonds: &Bonds,
    ) -> Option<Thought> {
        // A world that just began is seen as it began.
        let late = ticks(self.temper.reaction);
        let newest = frames.len() - 1;
        let at = newest.saturating_sub(late as usize);
        let then = &frames[at];
        // The last pictures of a trance can reach it after it wakes.
        if unaware(s, self.id) || then.ridden.contains(&self.id) {
            self.orders = Orders::default();
            self.events.clear();
            return None;
        }
        if at > 0 && !frames[at - 1].ridden.contains(&self.id) {
            view::notice(&mut self.events, self.id, &frames[at - 1], then);
        }
        let new = said.iter().filter(|w| w.tick + late == s.tick);
        for w in new.filter(|w| w.to.contains(&self.id)) {
            self.events.push(w.event.clone());
        }
        let mut thought = Thought {
            view: View::of(self.id, then, s, &*self.brain),
            words: vec![],
            bonds: vec![],
            reports: vec![],
        };
        let view = &mut thought.view;
        if view.me.health <= 0. && s.actors[self.id].hp <= 0. && !self.brain.haunts() {
            self.orders = Orders::default();
            self.events.clear();
            return None;
        }
        let pause = ticks(self.temper.think).max(1);
        if s.tick % pause != self.phase % pause {
            return Some(thought);
        }
        view.events = std::mem::take(&mut self.events);
        self.last_thought = Some(s.tick);
        view.know(then, &*self.brain, bonds);
        let mut report = |reason, message, line, orders: &Orders| {
            thought.reports.push(Report {
                reason,
                bot: self.id,
                time: s.tick as f32 * DT,
                message,
                line,
                view: view.clone(),
                orders: orders.clone(),
            });
        };
        self.orders.response = None;
        if let Err(fault) = (self.brain).think(view, &mut self.orders, &mut self.dice) {
            report(Reason::Failed, fault.message, fault.line, &self.orders);
            self.brain = Box::new(brains::Careful::default());
            self.brain.tactics(self.body.trial);
            self.fallback = true;
            self.orders = Orders::default();
        }
        if let Some(message) = self.orders.ask.take() {
            report(Reason::Asked, message, 0, &self.orders);
        }
        thought.words = std::mem::take(&mut self.orders.say);
        thought.bonds = std::mem::take(&mut self.orders.bonds);
        Some(thought)
    }
}
/// Fewer bots than this think one after the other.
const MANY: usize = 16;
/// What each bot thinks, in their order. Whoever has nothing to do takes the next bot, so a few slow
/// scripts do not hold up the others.
fn side_by_side(
    bots: &mut [Bot],
    hands: usize,
    think: impl Fn(&mut Bot) -> Option<Thought> + Sync,
) -> Vec<Option<Thought>> {
    if hands < 2 || bots.len() < MANY {
        return bots.iter_mut().map(think).collect();
    }
    let mut out: Vec<_> = bots.iter().map(|_| None).collect();
    let queue = Mutex::new(bots.iter_mut().zip(&mut out));
    let work = || {
        let next = || queue.lock().unwrap().next();
        while let Some((bot, out)) = next() {
            *out = think(bot);
        }
    };
    std::thread::scope(|all| {
        (1..hands).for_each(|_| drop(all.spawn(work)));
        work();
    });
    out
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
    /// Only the local window needs to know who spoke through this body.
    #[serde(skip)]
    pub leader: Option<usize>,
}
impl Spoken {
    pub fn includes(&self, id: usize) -> bool {
        self.leader.unwrap_or(self.by) == id || self.heard.contains(&id)
    }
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
#[derive(Clone, Copy, PartialEq)]
enum Voice {
    Public,
    Signal,
    Repeat,
}
/// Letters in one text.
pub const TEXT_MOST: usize = 200;
/// Nobody says more texts than this within as many seconds.
const TEXTS: (usize, f32) = (4, 8.);
/// Changes of friends and party in one thought.
const BONDS: usize = 50;
/// Why nobody hears a word.
pub const NO_VOICE: &str = "a light has no voice";
pub const NO_WORDS: &str = "an animal has no words";
/// Whether a place is under a roof. Whoever is outside does not see in, but is seen from there.
pub fn indoors(at: glam::Vec2, lift: f32) -> bool {
    sight::room(at, lift).is_some()
}
/// Who leads this body in the place of its owner.
pub(crate) fn leader(s: &Snapshot, id: usize) -> Option<usize> {
    s.play.as_ref()?.fighters.get(id)?.ridden
}
pub(crate) fn unaware(s: &Snapshot, id: usize) -> bool {
    s.play
        .as_ref()
        .and_then(|p| p.fighters.get(id))
        .is_some_and(|f| f.unaware())
}
/// An animal that nobody leads. Its senses do not count.
fn dumb(s: &Snapshot, id: usize) -> bool {
    s.actors[id].kind.beast().is_some() && leader(s, id).is_none()
}
/// It flies about as a wisp.
fn light(s: &Snapshot, id: usize) -> bool {
    let f = s.play.as_ref().and_then(|p| p.fighters.get(id));
    f.is_some_and(|f| f.wisp.is_some())
}
/// Whether `id` sees `by`, also a ghost, but no wisp. Animals do not count.
pub fn sees(s: &Snapshot, id: usize, by: usize) -> bool {
    let nobody = |i: usize| {
        let play = s.play.as_ref();
        play.is_some_and(|p| stay::empty(&s.actors[i], &p.fighters[i]))
    };
    if id == by || dumb(s, id) || light(s, by) || nobody(id) || nobody(by) {
        return false;
    }
    let (me, other) = (s.self_of(id), s.self_of(by));
    // Most are far away, and to look for the room takes longest.
    let eyes = || sight::Eyes::new(s.solid().is_some(), me.at, me.lift);
    shown(me.at, other.at) && eyes().see(other.at, other.lift)
}
/// Whether `id` would hear `by` near by: one of them sees the other. Whoever is in a house sees out
/// and is not seen, and words go both ways, or half of a talk would be lost. The dead talk and hear
/// like the living. A wisp only hears.
pub fn hears(s: &Snapshot, id: usize, by: usize) -> bool {
    s.leads(id) == id && !dumb(s, id) && !light(s, by) && (sees(s, id, by) || sees(s, by, id))
}
/// Whether `id` meets `by`: it sees them, but the living do not meet a ghost.
pub fn meets(s: &Snapshot, id: usize, by: usize) -> bool {
    let ghost = |i: usize| (s.play.as_ref()).is_some_and(|p| p.fighters[i].ghost.is_some());
    (ghost(id) || !ghost(by)) && sees(s, id, by)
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
    parrots: std::collections::BTreeMap<usize, parrots::Line>,
    pub bonds: Bonds,
    /// The parties that the rules know, and how many had come into the world by then.
    banded: (Vec<Vec<String>>, u32),
    /// New invitations, by whom and to whom. Whoever tells of them takes them out.
    pub invitations: Vec<(usize, usize)>,
    /// Failures and questions, oldest first. Whoever answers them takes them out.
    pub reports: Vec<Report>,
    /// Finds ways in the world. The field does without.
    ways: Option<Box<way::Ways>>,
    /// So many bots may think at once. What they do is the same as one after the other.
    pub hands: usize,
}
const REPORTS: usize = 64;

impl Bots {
    pub fn add(&mut self, id: usize, temper: Temper, seed: u32, brain: Box<dyn Brain>) {
        let reaction = temper.reaction.max(QUICKEST);
        let mut dice = Dice::new(seed.wrapping_mul(31).wrapping_add(id as u32));
        self.bots.push(Bot {
            id,
            fallback: false,
            last_thought: None,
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
    /// Select the controls to compare for one entrant before the trial begins.
    pub fn set_tactics(&mut self, id: usize, trial: Tactics) -> bool {
        let Some(bot) = self.bots.iter_mut().find(|b| b.id == id) else {
            return false;
        };
        bot.body.trial = trial;
        bot.brain.tactics(trial);
        true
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
    /// The number belongs to somebody else from now on.
    pub fn forget(&mut self, id: usize) {
        self.parrots
            .retain(|&bird, line| bird != id && line.by != id);
        self.said.iter_mut().for_each(|w| w.to.retain(|i| *i != id));
        self.spoken.retain(|w| w.by != id && w.leader != Some(id));
        self.spoken
            .iter_mut()
            .for_each(|w| w.heard.retain(|i| *i != id));
        self.invitations.retain(|(by, to)| *by != id && *to != id);
        for b in &mut self.bots {
            b.orders.forget(id);
            b.body.forget(id);
            b.brain.forget(id);
        }
    }
    /// What a bot sees now, without its events.
    pub fn view(&self, id: usize, s: &Snapshot) -> Option<View> {
        let b = self.bots.iter().find(|b| b.id == id)?;
        let late = ticks(b.temper.reaction) as usize;
        let newest = self.frames.len().checked_sub(1)?;
        let then = &self.frames[newest.saturating_sub(late)];
        (id < then.people.len() && !unaware(s, id) && !then.ridden.contains(&id)).then(|| {
            let mut view = View::of(id, then, s, &*b.brain);
            view.know(then, &*b.brain, &self.bonds);
            view
        })
    }
    /// The speaker learns which people heard it, never who leads them.
    pub fn speak(
        &mut self,
        s: &Snapshot,
        by: usize,
        text: &str,
        to: To,
    ) -> Result<Vec<usize>, &'static str> {
        self.say(s, by, text, to, Voice::Public)
    }
    fn say(
        &mut self,
        s: &Snapshot,
        by: usize,
        text: &str,
        to: To,
        voice: Voice,
    ) -> Result<Vec<usize>, &'static str> {
        let me = bonds::name(s, by);
        let parties = &self.bonds.parties;
        if voice != Voice::Repeat && s.actors.get(by).is_some_and(|a| a.kind.beast().is_some()) {
            return Err(NO_WORDS);
        }
        if s.leads(by) != by || to == To::Near && light(s, by) {
            return Err(NO_VOICE);
        }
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
                    s.leads(*i) == *i
                        && s.actors[*i].kind.beast().is_none()
                        && parties.together(&me, &bonds::name(s, *i))
                };
                ((0..people).filter(with).collect(), word, at)
            }
        };
        // Whoever leads a body hears with its ears and speaks with its mouth.
        let mind = |i: usize| leader(s, i).unwrap_or(i);
        let seen = heard
            .iter()
            .copied()
            .filter(|&i| s.actors[i].kind.beast().is_none() && (to != To::Near || !light(s, i)))
            .collect();
        let mut heard: Vec<_> = heard.into_iter().map(mind).collect();
        heard.retain(|i| *i != mind(by));
        heard.sort_unstable();
        heard.dedup();
        if voice == Voice::Public && to == To::Near {
            self.listen(s, by, &text);
        }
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
            signal: voice == Voice::Signal,
            leader: leader(s, by),
            place,
            heard,
        });
        Ok(seen)
    }
    /// Tell the rules who is in one party with whom, if that has changed or somebody came. They know
    /// each party by a number and nothing else about it.
    pub fn band(&mut self, server: &mut Server) {
        let play = server.field().1;
        let groups = self.bonds.parties.groups();
        if self.banded.1 == play.lives && self.banded.0 == groups {
            return;
        }
        self.banded = (groups.to_vec(), play.lives);
        let all = groups.iter().zip(1..);
        let numbers: HashMap<&str, u32> = all
            .flat_map(|(group, n)| group.iter().map(move |name| (name.as_str(), n)))
            .collect();
        for f in &mut play.fighters {
            f.party = numbers.get(f.name.as_str()).copied().unwrap_or(0);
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
        self.pads_traced(s, &[]).0
    }
    /// One tick, in bot order. No history is retained. An empty selection disables sampling.
    /// Missing or unconscious bots without a view produce no row.
    pub fn pads_traced(&mut self, s: &Snapshot, selected: &[usize]) -> (Vec<Pad>, Vec<Decision>) {
        let mut rows = Vec::new();
        let slowest = self.bots.iter().map(|b| ticks(b.temper.reaction)).max();
        let slowest = slowest.unwrap_or(0) as usize;
        let who: Vec<_> = self.bots.iter().map(|b| b.id).collect();
        self.frames.push_back(view::Frame::of(s, &who));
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
        let (frames, said, bonds) = (&self.frames, &self.said, &self.bonds);
        let thoughts = side_by_side(&mut self.bots, self.hands, |b| {
            (b.id < count).then(|| b.think(s, frames, said, bonds))?
        });
        let (mut texts, mut wishes) = (vec![], vec![]);
        for (b, thought) in self.bots.iter_mut().zip(thoughts) {
            let Some(thought) = thought else { continue };
            if selected.contains(&b.id) {
                rows.push(Decision::capture(s, b, &thought));
            }
            self.reports.extend(thought.reports);
            let more = self.reports.len().saturating_sub(REPORTS);
            self.reports.drain(..more);
            for word in thought.words {
                let word = match word {
                    Word::Text(text) => {
                        let voice = b.brain.voice();
                        texts.push((b.id, text, To::Near, voice));
                        continue;
                    }
                    Word::Party { text, at } => {
                        texts.push((b.id, text, To::Party(at), false));
                        continue;
                    }
                    word => word,
                };
                self.said.push(Said {
                    tick: s.tick,
                    event: Event::Said { by: b.id, word },
                    to: (0..count).filter(|i| sees(s, *i, b.id)).collect(),
                });
            }
            wishes.extend(thought.bonds.into_iter().map(|w| (b.id, w)));
            let guide = self.ways.as_mut().map(|ways| way::Guide {
                ways,
                actors: &s.actors,
                who: b.id,
            });
            let (dice, events) = (&mut b.dice, &mut b.events);
            let gear = s.play.as_ref().map(|p| &p.fighters[b.id].gear);
            let view = &thought.view;
            pads[b.id] = (b.body).pad(&mut b.orders, view, gear, &b.temper, dice, events, guide);
            pads[b.id].check_recipe = b.orders.check_recipe.take().map(|i| i.0);
        }
        if let Some(ways) = self.ways.as_mut() {
            ways.work(&s.actors);
        }
        for (by, text, to, aloud) in texts {
            let voice = if aloud { Voice::Public } else { Voice::Signal };
            // Too much is not spoken, and the handbook says so.
            let _ = self.say(s, by, &text, to, voice);
        }
        for (by, wish) in wishes {
            // A script was told already, from what it could see.
            let _ = self.bond(s, by, wish);
        }
        self.parrots(s, &mut pads);
        for row in &mut rows {
            row.finish(pads[row.who]);
        }
        (pads, rows)
    }
}

#[cfg(test)]
mod tests;
