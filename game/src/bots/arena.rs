//! Fights without a window, for tests, tables and scripts that spar.
use super::{Bots, Brain, Temper, brains, view, way};
use crate::sim::{Action, DT, Part, Server, Skills};
use glam::{Vec2, vec2};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// One character in a fight.
pub struct Entrant {
    pub name: String,
    /// Only the fight knows the sides. The world has none.
    pub side: u8,
    /// Without one the pads come from somewhere else, or it stands still.
    pub brain: Option<Box<dyn Brain>>,
    pub temper: Temper,
    /// Catalog IDs.
    pub kit: Vec<&'static str>,
    /// Of each element.
    pub runes: u16,
    pub skills: Skills,
}
impl Entrant {
    /// One of `brains::NAMES` with its usual gear.
    pub fn named(name: &str, side: u8) -> Option<Self> {
        Some(Self {
            name: name.replace('_', "-"),
            side,
            brain: Some(brains::named(name)?),
            temper: Temper::default(),
            kit: kit(name),
            runes: RUNES,
            skills: Skills::default(),
        })
    }
}
pub const RUNES: u16 = 40;
/// The gear a brain is meant for.
pub fn kit(name: &str) -> Vec<&'static str> {
    match name {
        "healer" => vec![
            "F02", "G02", "X04", "X03", "X02", "J06", "K06", "L06", "M03",
        ],
        "guard" => vec!["A04", "H04", "J04", "K04", "L04", "M04"],
        _ => vec![
            "A03", "G02", "X01", "X02", "X06", "J07", "K07", "L07", "M01",
        ],
    }
}

/// How a fight went. The lists are in the order of the entrants.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Outcome {
    /// `None` when the time ran out or nobody was left.
    pub winner: Option<u8>,
    pub seconds: f32,
    pub people: Vec<Tally>,
    /// In the order of time. Somebody who was raised can fall again.
    pub deaths: Vec<Death>,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Tally {
    pub side: u8,
    pub health: f32,
    /// Done to the other side, and to my own.
    pub damage: f32,
    pub friendly: f32,
    /// Given to my side, and to myself.
    pub healed: f32,
    pub own: f32,
    /// Spells and weapon blows that took effect.
    pub casts: BTreeMap<Action, u32>,
    /// Attacks that took effect while nobody of the other side was within their reach.
    pub wasted: u32,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Death {
    pub who: usize,
    pub seconds: f32,
    /// Missing for the current of the pond.
    pub by: Option<usize>,
    pub with: Option<Action>,
}

/// The world and the bots of a fight at its start. They stand in two lines.
pub fn stage(seed: u32, entrants: Vec<Entrant>) -> (Server, Bots) {
    let mut dice = super::Dice::new(seed);
    let across = Vec2::from_angle(dice.roll() * std::f32::consts::TAU);
    let mut lines = BTreeMap::new();
    let first = entrants.first().map_or(0, |e| e.side);
    let parts: Vec<_> = (entrants.iter().enumerate())
        .map(|(i, e)| {
            let place: &mut f32 = lines.entry(e.side).or_default();
            let side = if e.side == first { -1. } else { 1. };
            let at = vec2(0., 6.) + across * (side * 5.) + across.perp() * *place;
            // To the left and to the right of the first one, in turns.
            *place = if *place > 0. { -*place } else { 1.8 - *place };
            // The second of a name is told apart by a number.
            let same = entrants[..i].iter().filter(|o| o.name == e.name).count();
            Part {
                name: match same {
                    0 => e.name.clone(),
                    n => format!("{}-{}", e.name, n + 1),
                },
                at: way::dry(at),
                dir: -across * side,
                human: i,
                kit: e.kit.clone(),
                runes: e.runes,
                skills: e.skills,
            }
        })
        .collect();
    let server = Server::crowd(seed, &parts);
    let mut bots = Bots::default();
    let sides: Vec<_> = entrants.iter().map(|e| e.side).collect();
    for (id, e) in entrants.into_iter().enumerate() {
        if let Some(mut brain) = e.brain {
            let (mine, others): (Vec<_>, Vec<_>) =
                (0..sides.len()).partition(|i| sides[*i] == e.side);
            brain.sides(&mine, &others);
            bots.add(id, e.temper, seed, brain);
        }
    }
    (server, bots)
}

/// One fight, as fast as it goes. The same seed and the same entrants give the same outcome.
pub fn fight(seed: u32, most_seconds: f32, entrants: Vec<Entrant>) -> Outcome {
    let sides: Vec<_> = entrants.iter().map(|e| e.side).collect();
    let (mut server, mut bots) = stage(seed, entrants);
    let mut score = Score::new(&sides);
    let most = (most_seconds / DT) as u32;
    let start = server.snapshot().tick;
    while score.standing(&server).len() > 1 && server.snapshot().tick - start < most {
        let pads = bots.pads(server.snapshot());
        server.play_step(pads);
        score.count(&server, start);
    }
    score.end(&server, start)
}

/// Adds up a fight tick by tick.
pub struct Score {
    people: Vec<Tally>,
    deaths: Vec<Death>,
    /// Whether it was down, and what its hands had done, a tick ago.
    before: Vec<(bool, Option<view::Doing>)>,
}
impl Score {
    pub fn new(sides: &[u8]) -> Self {
        let tally = |side: &u8| Tally {
            side: *side,
            ..Tally::default()
        };
        Self {
            people: sides.iter().map(tally).collect(),
            deaths: vec![],
            before: vec![(false, None); sides.len()],
        }
    }
    /// Sides with somebody on their feet.
    pub fn standing(&self, server: &Server) -> Vec<u8> {
        let mut sides: Vec<_> = (self.people.iter().zip(&server.snapshot().actors))
            .filter(|(_, p)| p.hp > 0.)
            .map(|(t, _)| t.side)
            .collect();
        sides.sort_unstable();
        sides.dedup();
        sides
    }
    pub fn count(&mut self, server: &Server, start: u32) {
        let s = server.snapshot();
        let play = s.play.as_ref().unwrap();
        for t in &play.touches {
            if t.id >= self.people.len() || t.by >= self.people.len() {
                continue;
            }
            let friend = self.people[t.id].side == self.people[t.by].side;
            let by = &mut self.people[t.by];
            let sum = match (t.amount > 0., t.id == t.by) {
                (true, _) if friend => &mut by.friendly,
                (true, _) => &mut by.damage,
                (false, true) => &mut by.own,
                (false, false) => &mut by.healed,
            };
            *sum += t.amount.abs();
        }
        let fallen: Vec<_> = self.before.iter().map(|b| b.0).collect();
        for i in 0..self.people.len() {
            let (p, was) = (&s.actors[i], self.before[i]);
            let now = view::doing(&play.fighters[i]);
            let down = p.hp <= 0.;
            if down && !was.0 {
                let touch = play.touches.iter().rfind(|t| t.id == i && t.amount > 0.);
                self.deaths.push(Death {
                    who: i,
                    seconds: (s.tick - start) as f32 * DT,
                    by: touch.map(|t| t.by),
                    with: touch.map(|t| t.with),
                });
            }
            if let Some(d) = now.filter(|d| d.gathered >= 1.) {
                let same =
                    |o: view::Doing| o.action == d.action && o.gathered >= 1. && o.since <= d.since;
                if !was.1.is_some_and(same) {
                    *self.people[i].casts.entry(d.action).or_default() += 1;
                    let helps = matches!(d.spell(), Some(s) if view::reach(s) == 0.
                        || matches!(s.element(), 3 | 4 | 5));
                    let reach = d.spell().map_or(3., view::reach) + 0.6;
                    // The one who falls in this very tick was still a target.
                    let near = (0..self.people.len())
                        .filter(|&j| {
                            self.people[j].side != self.people[i].side
                                && (s.actors[j].hp > 0. || !fallen[j])
                        })
                        .map(|j| s.actors[j].at.distance(p.at))
                        .min_by(f32::total_cmp);
                    if !helps && near.is_some_and(|d| d > reach) {
                        self.people[i].wasted += 1;
                    }
                }
            }
            self.before[i] = (down, now);
        }
    }
    pub fn end(mut self, server: &Server, start: u32) -> Outcome {
        let standing = self.standing(server);
        let s = server.snapshot();
        for (t, p) in self.people.iter_mut().zip(&s.actors) {
            t.health = p.hp.max(0.);
        }
        Outcome {
            winner: (standing.len() == 1).then(|| standing[0]),
            seconds: (s.tick - start) as f32 * DT,
            people: self.people,
            deaths: self.deaths,
        }
    }
}
