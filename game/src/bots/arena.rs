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

/// Two lines for a duel, or one line per side around the centre.
pub fn stage(seed: u32, entrants: Vec<Entrant>) -> (Server, Bots) {
    arrange(seed, entrants, false)
}

fn arrange(seed: u32, entrants: Vec<Entrant>, wall: bool) -> (Server, Bots) {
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
    let mut seats = vec![];
    for e in &entrants {
        if !seats.contains(&e.side) {
            seats.push(e.side);
        }
    }
    let mut lines = BTreeMap::new();
    let parts: Vec<_> = (entrants.iter().enumerate())
        .map(|(i, e)| {
            let place: &mut f32 = lines.entry(e.side).or_default();
            let side = if e.side == first { -1. } else { 1. };
            let (at, dir) = if wall {
                use crate::build::{CELL, TOWN};
                let inn = TOWN.iter().find(|b| b.label == "inn").unwrap();
                let centre = inn.site.to_world(vec2(3. * CELL, -0.85));
                let along = inn.site.to_world(vec2(3. * CELL + 1., -0.85)) - centre;
                (centre + along * (side * 4.), -along * side)
            } else if seats.len() > 2 {
                let seat = seats.iter().position(|&s| s == e.side).unwrap();
                let turn = std::f32::consts::TAU / seats.len() as f32;
                let radial = Vec2::from_angle(angle + turn * seat as f32);
                let radius = 5. / (turn / 2.).sin();
                (
                    way::dry(middle + radial * radius + radial.perp() * *place),
                    -radial,
                )
            } else {
                (
                    way::dry(middle + across * (side * 5.) + across.perp() * *place),
                    -across * side,
                )
            };
            // To the left and to the right of the first one, in turns.
            *place = if *place > 0. { -*place } else { 1.8 - *place };
            // The second of a name is told apart by a number.
            let same = entrants[..i].iter().filter(|o| o.name == e.name).count();
            Part {
                name: match same {
                    0 => e.name.clone(),
                    n => format!("{}-{}", e.name, n + 1),
                },
                at,
                dir,
                human: i,
                kit: e.kit.clone(),
                runes: e.runes,
                skills: e.skills,
            }
        })
        .collect();
    let mut server = Server::crowd(seed, &parts);
    if wall {
        let s = server.snapshot();
        let people = s
            .actors
            .iter()
            .copied()
            .zip(s.play.as_ref().unwrap().fighters.iter().cloned());
        server = Server::populate(people.collect());
    }
    let bots = enlist(&mut server, seed, entrants);
    (server, bots)
}
/// Those who stand there already get their minds, and learn who is on their side.
pub(crate) fn enlist(server: &mut Server, seed: u32, entrants: Vec<Entrant>) -> Bots {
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
    bots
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

/// Short, isolated trials. An input tape always begins at spawn.
#[cfg(feature = "minds")]
pub mod trial {
    use super::*;
    use crate::{
        bots::{Decision, Tactics},
        link::script::{Script, Shared},
        sim::{Pad, Touch},
    };
    use bellward_mind::{Draft, Mind, Saved, Version};
    use std::{
        hash::{DefaultHasher, Hash, Hasher},
        time::Instant,
    };

    #[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
    #[serde(deny_unknown_fields)]
    pub struct Match {
        pub scene: Scene,
        pub sides: Vec<Vec<String>>,
        pub seed: u32,
        pub start: Vec<u8>,
        pub ticks: u32,
    }

    #[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
    #[serde(rename_all = "snake_case")]
    pub enum Scene {
        Field,
        Wall,
    }

    pub fn starts(sides: usize) -> Result<Vec<Vec<u8>>, String> {
        match sides {
            2 => Ok(vec![vec![1, 2], vec![2, 1]]),
            3 => Ok(vec![
                vec![1, 2, 3],
                vec![1, 3, 2],
                vec![2, 1, 3],
                vec![2, 3, 1],
                vec![3, 1, 2],
                vec![3, 2, 1],
            ]),
            _ => Err("expected two or three sides".into()),
        }
    }

    /// Only the first member of side one changes controllers. Gear stays with the seat.
    pub enum Policy {
        Rust(String),
        Variant { brain: String, tactics: Tactics },
        Luau { version: u32, source: String },
    }

    pub fn fingerprint(value: impl Hash) -> String {
        let mut h = DefaultHasher::new();
        value.hash(&mut h);
        format!("{:016x}", h.finish())
    }

    impl Policy {
        pub fn id(&self) -> String {
            match self {
                Self::Rust(name) => format!("rust:{name}"),
                Self::Variant { brain, tactics } => format!("rust:{brain}:{tactics:?}"),
                Self::Luau { version, source } => format!("luau:{version}:{}", fingerprint(source)),
            }
        }
    }

    #[derive(Debug, Serialize, Deserialize, PartialEq)]
    pub struct Spawn {
        side: u8,
        name: String,
        life: u32,
        at: Vec2,
        dir: Vec2,
        kit: Vec<String>,
        runes: u16,
        skills: Skills,
        temper: Temper,
    }

    #[derive(Debug, Serialize, Deserialize)]
    pub struct Pose {
        at: Vec2,
        dir: Vec2,
        velocity: Vec2,
        hp: f32,
        stamina: f32,
        doing: Option<view::Doing>,
    }

    #[derive(Debug, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct Frame {
        pub tick: u32,
        pub pads: Vec<Pad>,
        state: String,
        people: Vec<Pose>,
        touches: Vec<Touch>,
    }

    #[derive(Debug, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct Tape {
        pub fixture: Match,
        pub policy: String,
        pub spawn: Vec<Spawn>,
        pub initial: String,
        pub frames: Vec<Frame>,
        pub decisions: Vec<Vec<Decision>>,
        pub outcome: Outcome,
        pub timeout: bool,
        pub faults: usize,
        pub fallback_ticks: Vec<u32>,
        pub wall_us: u128,
    }

    fn checkpoint(server: &Server) -> String {
        let s = server.snapshot();
        let p = s.play.as_ref().unwrap();
        fingerprint(format!(
            "{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}",
            &s.actors[..p.fighters.len()],
            p.fighters,
            s.effects,
            p.arrows,
            p.cues,
            p.missiles,
            p.touches,
            p.blows,
            p.dice
        ))
    }

    pub fn record(fixture: &Match, policy: &Policy, hands: usize) -> Result<Tape, String> {
        run(fixture, Some(policy), hands, None, true)
    }

    pub fn repeat(fixture: &Match, policy: &Policy, hands: usize) -> Result<Tape, String> {
        run(fixture, Some(policy), hands, None, false)
    }

    /// Rebuild the fixture and apply recorded controls. Never start a script or ask a brain.
    pub fn replay(tape: &Tape) -> Result<(), String> {
        run(&tape.fixture, None, 1, Some(tape), false).map(|_| ())
    }

    pub fn divergence(a: &Tape, b: &Tape) -> Option<u32> {
        if a.fixture != b.fixture || a.spawn != b.spawn || a.initial != b.initial {
            return Some(0);
        }
        for (x, y) in a.frames.iter().zip(&b.frames) {
            if serde_json::to_vec(x).unwrap() != serde_json::to_vec(y).unwrap() {
                return Some(x.tick);
            }
        }
        if a.frames.len() != b.frames.len() {
            return Some(a.frames.len().min(b.frames.len()) as u32 + 1);
        }
        (a.outcome != b.outcome
            || a.timeout != b.timeout
            || a.faults != b.faults
            || a.fallback_ticks != b.fallback_ticks)
            .then_some(a.frames.len() as u32)
    }

    fn run(
        m: &Match,
        policy: Option<&Policy>,
        hands: usize,
        tape: Option<&Tape>,
        trace: bool,
    ) -> Result<Tape, String> {
        let begun = Instant::now();
        let n = m.sides.iter().map(Vec::len).sum::<usize>();
        if !starts(m.sides.len())?.contains(&m.start)
            || !(1..=480).contains(&m.ticks)
            || !(1..=12).contains(&hands)
            || m.sides.iter().any(|s| s.is_empty() || s.len() > 8)
        {
            return Err("invalid starts, side size, worker count or tick limit".into());
        }
        if n != 2 && (m.scene == Scene::Wall || matches!(policy, Some(Policy::Luau { .. }))) {
            return Err("wall and Luau trials require a duel".into());
        }
        let mut lead = None;
        let mut entrants = vec![];
        for &side in &m.start {
            for (i, role) in m.sides[side as usize - 1].iter().enumerate() {
                let mut e =
                    Entrant::named(role, side).ok_or_else(|| format!("unknown role {role}"))?;
                if e.mob.is_some() {
                    return Err("matched starts require human roles".into());
                }
                e.name = format!("side-{side}-{}", i + 1);
                if tape.is_some() {
                    e.brain = None;
                } else if side == 1 && i == 0 {
                    e.brain = Some(match policy.unwrap() {
                        Policy::Rust(name) | Policy::Variant { brain: name, .. } => {
                            brains::named(name).ok_or_else(|| format!("unknown brain {name}"))?
                        }
                        Policy::Luau { version, source } => {
                            Draft::new(source).map_err(|p| p.message)?;
                            let saved = Saved {
                                seed: m.seed.into(),
                                lives: 0,
                                printed: 0,
                                state: serde_json::json!({}),
                                versions: vec![Version {
                                    number: *version,
                                    text: source.as_str().into(),
                                    note: String::new(),
                                    since: 0.,
                                }],
                            };
                            let shared = Shared::new(Mind::restore(saved, 0.), 0.);
                            // No fallback has run before the first delayed thought.
                            shared.lock().guard = false;
                            lead = Some(shared.clone());
                            Box::new(Script::new(shared))
                        }
                    });
                }
                entrants.push(e);
            }
        }
        let mut spawn: Vec<_> = entrants
            .iter()
            .map(|e| Spawn {
                side: e.side,
                name: e.name.clone(),
                life: 0,
                at: Vec2::ZERO,
                dir: Vec2::ZERO,
                kit: e.kit.iter().map(|s| s.to_string()).collect(),
                runes: e.runes,
                skills: e.skills,
                temper: e.temper,
            })
            .collect();
        let mut score = Score::new(&spawn.iter().map(|s| s.side).collect::<Vec<_>>());
        let (mut server, mut bots) = arrange(m.seed, entrants, m.scene == Scene::Wall);
        let subject = spawn.iter().position(|a| a.side == 1).unwrap();
        let rival = spawn.iter().position(|a| a.side == 2).unwrap();
        if let Some(Policy::Variant { tactics, .. }) = policy {
            if !bots.set_tactics(subject, *tactics) {
                return Err("missing subject".into());
            }
        }
        bots.hands = hands;
        let s = server.snapshot();
        for (i, slot) in spawn.iter_mut().enumerate() {
            let a = s.actors[i];
            slot.at = a.at;
            slot.dir = a.dir;
            slot.life = s.play.as_ref().unwrap().fighters[i].life;
            if s.solid().is_some_and(|solid| !solid.room(a.at, a.lift))
                || s.actors[..i].iter().any(|b| b.at.distance(a.at) < 1.)
            {
                return Err(format!("obstructed spawn {i}"));
            }
        }
        let initial = checkpoint(&server);
        if tape.is_some_and(|t| t.initial != initial || t.spawn != spawn) {
            return Err("divergence at tick 0".into());
        }
        let start = s.tick;
        let mut frames = vec![];
        let mut decisions = vec![];
        let mut fallback_ticks = vec![];
        while score.standing(&server).len() > 1 && frames.len() < m.ticks as usize {
            let tick = frames.len() as u32 + 1;
            let expected = tape.and_then(|t| t.frames.get(frames.len()));
            let pads = if tape.is_some() {
                expected
                    .filter(|f| f.tick == tick && f.pads.len() == n)
                    .ok_or_else(|| format!("missing input at tick {tick}"))?
                    .pads
                    .clone()
            } else if trace {
                let (pads, rows) = bots.pads_traced(server.snapshot(), &[subject, rival]);
                decisions.push(rows);
                pads
            } else {
                bots.pads(server.snapshot())
            };
            if lead.as_ref().is_some_and(|l| l.lock().guard) || bots.bots.iter().any(|b| b.fallback)
            {
                fallback_ticks.push(tick);
            }
            server.play_step(&pads);
            score.count(&server, start);
            let s = server.snapshot();
            let p = s.play.as_ref().unwrap();
            let people = s
                .actors
                .iter()
                .zip(&p.fighters)
                .map(|(a, f)| Pose {
                    at: a.at,
                    dir: a.dir,
                    velocity: a.velocity,
                    hp: a.hp,
                    stamina: f.stamina,
                    doing: view::doing(f),
                })
                .collect();
            let frame = Frame {
                tick,
                pads,
                state: checkpoint(&server),
                people,
                touches: p.touches.clone(),
            };
            if expected.is_some_and(|f| {
                serde_json::to_vec(f).unwrap() != serde_json::to_vec(&frame).unwrap()
            }) {
                return Err(format!("divergence at tick {tick}"));
            }
            frames.push(frame);
        }
        let timeout = score.standing(&server).len() > 1;
        let outcome = score.end(&server, start);
        if tape.is_some_and(|t| {
            t.frames.len() != frames.len() || t.outcome != outcome || t.timeout != timeout
        }) {
            return Err(format!("terminal divergence at tick {}", frames.len()));
        }
        Ok(Tape {
            fixture: m.clone(),
            policy: policy.map_or_else(String::new, Policy::id),
            spawn,
            initial,
            frames,
            decisions,
            outcome,
            timeout,
            faults: lead.map_or(0, |l| l.lock().failures.len())
                + bots.bots.iter().filter(|b| b.fallback).count(),
            fallback_ticks,
            wall_us: begun.elapsed().as_micros(),
        })
    }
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
    pub fn people(&self) -> &[Tally] {
        &self.people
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
