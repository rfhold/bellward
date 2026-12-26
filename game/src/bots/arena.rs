//! Fights without a window, for tests, tables and scripts that spar.
use super::{Bots, Brain, Temper, brains, view, way};
use crate::sim::{
    Action, Balance, DT, Numbers, Part, Server, Skills,
    beasts::{Animal, Beast, Haunt},
    land::POND,
    skills::Skill,
};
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
    /// Not a character but a wild one of this kind, that has a mind of its own.
    pub mob: Option<Beast>,
}
impl Entrant {
    /// One of `brains::NAMES` with its usual gear, or a mob by the name of its kind. `fighter@25` has
    /// every skill at level 25 and gear of the metal that belongs to it.
    pub fn named(name: &str, side: u8) -> Option<Self> {
        let (name, level) = match name.split_once('@') {
            Some((name, level)) => (name, Some(level.parse().ok()?)),
            None => (name, None),
        };
        let mob = Beast::named(name);
        let numbers = Numbers::default();
        Some(Self {
            name: name.replace('_', "-"),
            side,
            brain: match mob {
                Some(_) => None,
                None => Some(brains::named(name)?),
            },
            temper: Temper::default(),
            kit: match (mob, level) {
                (Some(_), _) => vec![],
                (None, Some(level)) => kit_at(name, level, &numbers),
                (None, None) => kit(name),
            },
            runes: RUNES,
            skills: level.map_or(Skills::default(), |level| skills(level, &numbers)),
            mob,
        })
    }
}
/// Every skill at this level.
fn skills(level: u8, n: &Balance) -> Skills {
    let mut skills = Skills::default();
    for skill in Skill::ALL {
        skills.set(skill, n.levels.start(level));
    }
    skills
}
/// The gear of a brain in the best metal for somebody of this level.
fn kit_at(name: &str, level: u8, n: &Balance) -> Vec<&'static str> {
    let tier = (n.metals.iter()).rposition(|m| m.level <= level);
    let tier = tier.unwrap_or(0).min(4);
    let metal = |kinds: [&'static str; 5]| kinds[tier];
    let better = |id: &'static str| match id {
        "A01" | "A03" | "A04" => metal(["A01", "A02", "A03", "A04", "A05"]),
        "H01" | "H04" => metal(["H01", "H02", "H03", "H04", "H05"]),
        "J01" | "J04" => metal(["J01", "J02", "J03", "J04", "J05"]),
        "K01" | "K04" => metal(["K01", "K02", "K03", "K04", "K05"]),
        "L01" | "L04" => metal(["L01", "L02", "L03", "L04", "L05"]),
        "M04" if tier < 2 => "M01",
        "F02" => metal(["F01", "F02", "F03", "F03", "F03"]),
        id => id,
    };
    kit(name).into_iter().map(better).collect()
}
pub const RUNES: u16 = 40;
/// The gear a brain is meant for.
pub fn kit(name: &str) -> Vec<&'static str> {
    match name {
        "swordsman" => vec!["A01", "H01", "J01", "K01", "L01", "M01"],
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
    let angle = dice.roll() * std::f32::consts::TAU;
    let first = entrants.first().map_or(0, |e| e.side);
    let banks = |e: &&Entrant| e.mob.is_some_and(|kind| kind.haunt() == Haunt::Bank);
    let (middle, across) = match entrants.iter().find(banks) {
        // Whoever lives at the water stands there, and the others come from the field.
        Some(e) => {
            let out = Vec2::from_angle(0.6 + angle / std::f32::consts::TAU * 2.);
            let side = if e.side == first { 1. } else { -1. };
            (POND + out * 10., out * side)
        }
        None => (vec2(0., 6.), Vec2::from_angle(angle)),
    };
    let mut lines = BTreeMap::new();
    let parts: Vec<_> = (entrants.iter().enumerate())
        .map(|(i, e)| {
            let place: &mut f32 = lines.entry(e.side).or_default();
            let side = if e.side == first { -1. } else { 1. };
            let at = middle + across * (side * 5.) + across.perp() * *place;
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
    let mut server = Server::crowd(seed, &parts);
    let mut bots = Bots::default();
    let sides: Vec<_> = entrants.iter().map(|e| e.side).collect();
    let mut packs: BTreeMap<(u8, &str), (Beast, Vec<usize>)> = BTreeMap::new();
    for (id, (side, kind)) in
        (entrants.iter().enumerate()).filter_map(|(id, e)| Some((id, (e.side, e.mob?))))
    {
        let pack = packs.entry((side, kind.name())).or_insert((kind, vec![]));
        pack.1.push(id);
    }
    for (kind, ids) in packs.into_values() {
        server.loose(kind, &ids);
    }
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
    /// Sides with somebody on their feet, or whose bones will get up again.
    pub fn standing(&self, server: &Server) -> Vec<u8> {
        let s = server.snapshot();
        let fighters = &s.play.as_ref().unwrap().fighters;
        let rises = |id: usize| (fighters[id].beast.as_deref()).is_some_and(Animal::rises);
        let mut sides: Vec<_> = (self.people.iter().zip(&s.actors).enumerate())
            .filter(|(id, (_, p))| p.hp > 0. || rises(*id))
            .map(|(_, (t, _))| t.side)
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
