//! First Bell, the walled headland where new characters learn. A pupil cannot leave before it has done
//! every lesson and rung the bell, or skipped them all, and nobody else can come in. No person can hurt another in there.
//! Whoever has never been a pupil counts as finished: all of an older save, of tests and of the arena.
use super::{
    Actor, Event, Play, Refusal, Skill, food, foot,
    items::{self, Thing},
    level,
};
use glam::{Vec2, vec2};

#[cfg(test)]
mod tests;

/// Where new characters wake up, beside the pond.
pub const WAKE: Vec2 = vec2(237., -93.);
pub const BELL: Vec2 = vec2(261., -38.5);
/// Metres from which the bell can be rung.
pub const REACH: f32 = 2.6;
/// Soul runes for the first character of a player.
pub const SOULS: u16 = 8;
pub const SOUL: &str = "Z50";
/// How much harder a Warden hits than anybody else with the same sword.
const WARDEN: f32 = 12.;
/// The middle of the wall and the gate, then a line over the sea. `wall.py` built the wall from it.
const BORDER: [Vec2; 13] = [
    vec2(234., -118.),
    vec2(226., -106.),
    vec2(221., -86.),
    vec2(219., -66.),
    vec2(219.5, -44.),
    vec2(224., -31.),
    vec2(235.4, -25.),
    vec2(244.6, -25.),
    vec2(254., -27.),
    vec2(274., -19.5),
    vec2(300., -19.5),
    vec2(300., -140.),
    vec2(234., -140.),
];

/// What a pupil has to do once, in the order of the yards.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Step {
    Gather,
    Cook,
    Craft,
    Trade,
    Store,
    Block,
    Roll,
    Hit,
    Cast,
}
impl Step {
    pub const ALL: [Self; 9] = [
        Self::Gather,
        Self::Cook,
        Self::Craft,
        Self::Trade,
        Self::Store,
        Self::Block,
        Self::Roll,
        Self::Hit,
        Self::Cast,
    ];
    /// For scripts and saves.
    pub fn word(self) -> &'static str {
        match self {
            Self::Gather => "gather",
            Self::Cook => "cook",
            Self::Craft => "craft",
            Self::Trade => "trade",
            Self::Store => "store",
            Self::Block => "block",
            Self::Roll => "roll",
            Self::Hit => "hit",
            Self::Cast => "cast",
        }
    }
    pub fn named(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.word() == word)
    }
    /// For players, as something still to be done.
    pub fn text(self) -> &'static str {
        match self {
            Self::Gather => "Gather something that grows",
            Self::Cook => "Cook a meal at a fire",
            Self::Craft => "Make something at a station",
            Self::Trade => "Trade with a teacher",
            Self::Store => "Put something in the chest",
            Self::Block => "Block a blow",
            Self::Roll => "Roll out of the way",
            Self::Hit => "Hit the sparring teacher",
            Self::Cast => "Cast a spell",
        }
    }
    fn bit(self) -> u16 {
        1 << self as u16
    }
}

/// Somebody who still learns here.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Pupil {
    done: u16,
    /// What an event has told already.
    told: u16,
    /// The first character of its player, who gets the soul runes.
    pub first: bool,
}
impl Pupil {
    pub fn new(first: bool) -> Self {
        Self {
            first,
            ..Self::default()
        }
    }
    /// One from a save, which told all of it before.
    pub fn resumed(first: bool, done: impl IntoIterator<Item = Step>) -> Self {
        let done = done.into_iter().fold(0, |all, s| all | s.bit());
        Self {
            done,
            told: done,
            first,
        }
    }
    pub fn note(&mut self, step: Step) {
        self.done |= step.bit();
    }
    pub fn has(&self, step: Step) -> bool {
        self.done & step.bit() != 0
    }
    pub fn left(&self) -> impl Iterator<Item = Step> + '_ {
        Step::ALL.into_iter().filter(|s| !self.has(*s))
    }
}

/// Why the bell stays silent.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Why {
    Far,
    Lessons,
    /// It rings once for everybody.
    Rung,
}
impl Why {
    pub fn text(self) -> &'static str {
        match self {
            Self::Far => "The bell is too far away",
            Self::Lessons => "Finish every lesson before you ring the bell",
            Self::Rung => "The bell rings only for those who learn here",
        }
    }
}

/// Whether this place is behind the wall.
pub fn inside(p: Vec2) -> bool {
    if p.x < 219. || p.x > 300. || p.y < -140. || p.y > -19.5 {
        return false;
    }
    let mut within = false;
    let mut a = BORDER[BORDER.len() - 1];
    for b in BORDER {
        if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) / (b.y - a.y) * (b.x - a.x) {
            within = !within;
        }
        a = b;
    }
    within
}
pub fn at_bell(at: Vec2, lift: f32) -> bool {
    at.distance(BELL) <= REACH && level(lift, 0.)
}

/// Where everybody was before a tick.
#[derive(Clone, Copy)]
pub(super) struct Was {
    pub(super) at: Vec2,
    pub(super) lift: f32,
    /// It was thrown over and lay on the ground.
    pub(super) lay: bool,
    /// It flew as a light, which no wall stops.
    light: bool,
}

impl Play {
    pub(super) fn whereabouts(&self, actors: &[Actor]) -> Vec<Was> {
        let all = self.fighters.iter().zip(actors);
        all.map(|(f, a)| Was {
            at: a.at,
            lift: a.lift,
            lay: f.doll.is_some(),
            light: f.wisp.is_some(),
        })
        .collect()
    }
    /// What is left of a blow between two people, or None where nobody minds.
    pub(super) fn sheltered(&mut self, by: usize, target: usize, damage: f32) -> Option<f32> {
        if by == target {
            return None;
        }
        let (source, victim) = (self.fighters.get(by)?, self.fighters.get(target)?);
        if source.beast.is_some() || victim.beast.is_some() {
            return None;
        }
        let behind = inside(victim.previous_at);
        if source.keeper {
            let spared = victim.keeper || victim.pupil.is_some() || behind;
            return Some(if spared { 0. } else { damage * WARDEN });
        }
        if victim.keeper {
            if damage > 0.
                && let Some(p) = &mut self.fighters[by].pupil
            {
                p.note(Step::Hit);
            }
            return Some(0.);
        }
        let learns = source.pupil.is_some() || victim.pupil.is_some();
        (learns || behind || inside(source.previous_at)).then_some(0.)
    }
    pub(super) fn learnt(&mut self, id: usize, step: Step) {
        if let Some(p) = &mut self.fighters[id].pupil {
            p.note(step);
        }
    }
    /// At the end of a tick: who did what they came for, and who stands on the wrong side.
    pub(super) fn school(&mut self, was: &[Was], actors: &mut [Actor]) {
        for f in &mut self.fighters {
            let Some(mut pupil) = f.pupil else { continue };
            for event in &f.events {
                match event {
                    Event::Found { item: Some(_), .. } => pupil.note(Step::Gather),
                    Event::Made { item, .. } if food::edible(*item) => pupil.note(Step::Cook),
                    // Flour is on the way to a meal.
                    Event::Made { skill, .. } if *skill != Skill::Cooking => {
                        pupil.note(Step::Craft);
                    }
                    _ => {}
                }
            }
            if f.roll == 1 {
                pupil.note(Step::Roll);
            }
            for step in Step::ALL {
                if pupil.has(step) && pupil.told & step.bit() == 0 {
                    f.events.push(Event::Lesson(step));
                }
            }
            pupil.told = pupil.done;
            f.pupil = Some(pupil);
        }
        for (id, was) in was.iter().enumerate() {
            let (f, p) = (&self.fighters[id], &actors[id]);
            // Whoever lies there is put right once it is back on its feet.
            let waits = p.hp <= 0. || f.doll.is_some() || f.wisp.is_some();
            if f.beast.is_some() || f.keeper || waits {
                continue;
            }
            let (learns, now) = (f.pupil.is_some(), inside(p.at));
            if learns == now {
                continue;
            }
            let from = if was.lay { f.fell.0 } else { was.at };
            // Where a light was, there may be no ground.
            let beside = was.light.then(|| {
                let free = |q: Vec2| {
                    let clear = |(i, a): (usize, &Actor)| i == id || a.at.distance(q) > 1.2;
                    inside(q) == learns && actors.iter().enumerate().all(clear)
                };
                foot::nearest(p.at, free)
            });
            let (at, lift) = if let Some(Some(ground)) = beside {
                ground
            } else if inside(from) == learns {
                (from, if was.lay { f.fell.1 } else { was.lift })
            } else if learns {
                (WAKE, self.land.solid.map_or(0., |s| s.stand(WAKE, 0.)))
            } else {
                // It has just rung the bell and may stay until it leaves.
                continue;
            };
            let mount = f.saddle.and_then(|j| Some((j, self.fighters.get(j)?)));
            if let Some((j, _)) = mount {
                self.hold(j, at, lift, actors);
            }
            self.hold(id, at, lift, actors);
        }
    }
    pub(super) fn hold(&mut self, id: usize, at: Vec2, lift: f32, actors: &mut [Actor]) {
        let p = &mut actors[id];
        (p.at, p.lift, p.fall) = (at, lift, 0.);
        (p.velocity, p.locomotion) = (Vec2::ZERO, Vec2::ZERO);
        self.fighters[id].previous_at = at;
        self.land.stray(id);
    }
    /// Whether this one can go to the village now without the lessons. It gets no soul runes then.
    pub fn may_skip(&self, id: usize, p: &Actor) -> bool {
        let f = &self.fighters[id];
        f.pupil.is_some() && p.hp > 0. && f.ghost.is_none() && f.wisp.is_none()
    }
    /// The end of the school: the gate lets this one out and never in again.
    pub(super) fn ring_bell(&mut self, id: usize, p: &Actor) {
        let f = &mut self.fighters[id];
        let why = match f.pupil {
            _ if !at_bell(p.at, p.lift) => Some(Why::Far),
            None => Some(Why::Rung),
            Some(pupil) if pupil.left().next().is_some() => Some(Why::Lessons),
            Some(_) => None,
        };
        if let Some(why) = why {
            f.events.push(Event::Refused(Refusal::Bell(why)));
            return;
        }
        let souls = if f.pupil.unwrap().first { SOULS } else { 0 };
        if souls > 0 {
            let runes = Thing {
                count: souls,
                ..Thing::new(items::index(SOUL).unwrap())
            };
            if f.gear.pick_up(runes).is_err() {
                f.events.push(Event::Refused(Refusal::PackFull));
                return;
            }
        }
        f.pupil = None;
        f.events.push(Event::Rang { souls });
    }
}
