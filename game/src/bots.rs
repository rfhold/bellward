//! Bots: characters that a brain plays through the same buttons a player has.
//!
//! `Bots::pads` looks at the newest state and returns one `Pad` for each character. What a bot
//! sees (`View`) is late by its reaction time and cut to the picture of a player. What it wants
//! (`Orders`) becomes a `Pad` in every tick. The simulation cannot tell a bot from a player.
pub mod arena;
pub mod brains;
mod orders;
mod view;
pub mod way;
use crate::sim::{DT, Pad, Snapshot, items};
pub use orders::{Buttons, Change, Hands, Once, Orders, Target, Walk, Word};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
pub use view::{
    Doing, Event, Flying, Lying, Me, PICTURE, Page, Person, Runes, Shape, Solid, View, Ward,
    Weapons, shown,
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
mod point {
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
/// Every bot of a world.
#[derive(Default)]
pub struct Bots {
    bots: Vec<Bot>,
    /// The newest last. It reaches back as far as the slowest reaction.
    frames: VecDeque<view::Frame>,
    /// Tick, speaker and word of what was said, until everybody has heard it.
    said: Vec<(u32, usize, Word)>,
    /// Failures and questions, oldest first. Whoever answers them takes them out.
    pub reports: Vec<Report>,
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
        let teams: Vec<_> = (self.frames.back().unwrap().people.iter())
            .map(|p| p.team)
            .collect();
        self.said.retain(|w| s.tick - w.0 <= slowest as u32);
        for b in self.bots.iter_mut().filter(|b| b.id < count) {
            // A world that just began is seen as it began.
            let late = ticks(b.temper.reaction);
            let newest = self.frames.len() - 1;
            let at = newest.saturating_sub(late as usize);
            let then = &self.frames[at];
            if at > 0 {
                view::notice(&mut b.events, b.id, &self.frames[at - 1], then);
            }
            for &(tick, by, word) in &self.said {
                let friend = by != b.id && teams[b.id] != 0 && teams[by] == teams[b.id];
                if friend && tick + late == s.tick {
                    b.events.push(Event::Said { by, word });
                }
            }
            let mut view = View::of(b.id, then, s, vec![]);
            if view.me.health <= 0. && s.actors[b.id].hp <= 0. {
                b.orders = Orders::default();
                continue;
            }
            let pause = ticks(b.temper.think).max(1);
            if s.tick % pause == b.phase % pause {
                view.events = std::mem::take(&mut b.events);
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
                let words = b.orders.say.drain(..).map(|w| (s.tick, b.id, w));
                self.said.extend(words);
            }
            pads[b.id] = b
                .body
                .pad(&mut b.orders, &view, &b.temper, &mut b.dice, &mut b.events);
        }
        pads
    }
}

#[cfg(test)]
mod tests;
