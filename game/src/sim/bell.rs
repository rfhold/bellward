//! The school on the island in the sky, and the Old Bell, the walled headland that was the school before.
//!
//! New characters wake on the island and learn there. Its last lesson done, the bell brings a pupil
//! down to the village for good. Whoever leaves the edge before that comes down as well, see `sim::isle`,
//! and gets a tablet that leads back. On the island no person hurts another and nobody dies.
//! Whoever has never been a pupil counts as finished: all of an older save, of tests and of the arena.
//! Everybody can walk in and out of the Old Bell, and people cannot hurt each other there.
use super::{
    Actor, Event, Play, Refusal, Skill, food,
    items::{self, Gear, ItemIndex, Kind, Thing},
    level,
    play::{Deed, Fighter},
};
use crate::terrain::TERRAIN;
use glam::{Vec2, vec2};

#[cfg(test)]
mod tests;

/// Where new characters wake up, and the bell. Both are places of `assets/land/isle.txt`.
pub const WAKE: Vec2 = vec2(296.18, -445.03);
pub const BELL: Vec2 = vec2(284.60, -446.20);
/// Metres from which the bell can be rung.
pub const REACH: f32 = 2.2;
/// Soul runes for the first character of a player.
pub const SOULS: u16 = 8;
pub const SOUL: &str = "Z50";
/// On the island nobody has less health than this.
const LEAST: f32 = 25.;
/// What a pupil gets for a lesson: where, how near, the lesson, and what. It is lent until the lesson is
/// done: until then it goes to nobody else, into no chest and not down from the island, see `Pupil::keeps`.
/// What was used up comes again.
const GIFTS: [(&str, f32, Step, &str, u16); 8] = [
    ("garden", 11., Step::Cook, "Z39", 3),
    ("works", 9., Step::Craft, "Z02", 2),
    ("ring", 7., Step::Block, "H01", 1),
    // For whoever lost everything below, see `Pupil::lacks`.
    ("garden", 11., Step::Gather, "I11", 1),
    ("works", 9., Step::Craft, "I21", 1),
    ("works", 9., Step::Trade, "Z02", 1),
    ("works", 9., Step::Store, "Z02", 1),
    ("runes", 9., Step::Cast, "R02", 10),
];
/// Ticks without a step ahead after which a pupil gets a hint.
pub const SLOW: u32 = 20 * 60;
/// Metres from the middle of the garden at which the first lesson begins.
const GARDEN: f32 = 13.;
/// So many pieces the plants of the island give each pupil.
pub const PLUCKS: u8 = 8;
/// Ticks until the same gift comes again.
const AGAIN: u32 = 60 * 60;
/// The Old Bell: the middle of its wall and the gate, then a line over the sea. `wall.py` built the wall from it.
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
            Self::Trade => "Trade with Marit",
            Self::Store => "Put something in the chest",
            Self::Block => "Block a blow with your shield",
            Self::Roll => "Roll out of the way",
            Self::Hit => "Beat the skeleton",
            Self::Cast => "Cast a spell",
        }
    }
    /// Where on the island it is learnt.
    pub fn yard(self) -> &'static str {
        match self {
            Self::Gather | Self::Cook => "The garden",
            Self::Craft | Self::Trade | Self::Store => "The works",
            Self::Block | Self::Roll | Self::Hit => "The ring",
            Self::Cast => "The bowls",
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
    #[serde(skip)]
    told: u16,
    /// The first character of its player, who gets the soul runes.
    pub first: bool,
    /// Which gifts it had, a bit for each, and ticks until one can come again.
    #[serde(skip)]
    given: u8,
    #[serde(skip)]
    wait: u32,
    /// Ticks it has stood in the ring.
    #[serde(skip)]
    pub(super) ring: u32,
    /// Braziers that it has lit, a bit for each.
    pub lit: u8,
    /// Ticks since it got on.
    pub idle: u32,
    /// It has come from the place where it woke to the first lesson.
    pub arrived: bool,
    /// Pieces it has gathered on the island.
    #[serde(skip)]
    pub plucked: u8,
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
            ..Self::default()
        }
    }
    pub fn note(&mut self, step: Step) {
        if !self.has(step) {
            self.idle = 0;
        }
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
    /// The soul runes have no room.
    Full,
}
impl Why {
    pub fn text(self) -> &'static str {
        match self {
            Self::Far => "The bell is too far away",
            Self::Lessons => "Finish every lesson before you ring the bell",
            Self::Rung => "The bell rings only for those who learn here",
            Self::Full => "Your pack has no room for the soul runes. Put something in the chest",
        }
    }
}

/// Whether this place is behind the wall of the Old Bell.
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
}

/// The braziers that show a spell: a pupil lights them.
pub fn braziers() -> impl Iterator<Item = Vec2> {
    ["fire-one", "fire-two"]
        .into_iter()
        .filter_map(|n| TERRAIN.piece(n))
}
/// Metres round a brazier in which a spell lights it.
const KINDLES: f32 = 1.6;

impl Play {
    pub(super) fn whereabouts(&self, actors: &[Actor]) -> Vec<Was> {
        let all = self.fighters.iter().zip(actors);
        all.map(|(f, a)| Was {
            at: a.at,
            lift: a.lift,
            lay: f.doll.is_some(),
        })
        .collect()
    }
    /// What is left of a blow, or None where the island and the Old Bell do not mind.
    pub(super) fn sheltered(
        &mut self,
        by: usize,
        target: usize,
        hp: f32,
        damage: f32,
    ) -> Option<f32> {
        let (source, victim) = (self.fighters.get(by)?, self.fighters.get(target)?);
        // Nothing reaches those who fall from the island, and they reach nobody.
        if [source, victim]
            .iter()
            .any(|f| f.leap.is_some_and(|l| l.busy()))
        {
            return Some(0.);
        }
        let high = |f: &Fighter| f.pupil.is_some() && TERRAIN.sky(f.previous_at);
        let left = |damage: f32| damage.min((hp - LEAST).max(0.));
        if let Some(t) = source.trial {
            let own = t.whom == target;
            return Some(if own {
                left(damage.min(super::foe::HARM))
            } else {
                0.
            });
        }
        if let Some(t) = victim.trial {
            return if t.whom == by { None } else { Some(0.) };
        }
        if by == target {
            return high(victim).then(|| left(damage));
        }
        if source.beast.is_some() || victim.beast.is_some() {
            return None;
        }
        let peace = [source, victim]
            .iter()
            .any(|f| f.keeper || high(f) || inside(f.previous_at));
        peace.then_some(0.)
    }
    pub(super) fn learnt(&mut self, id: usize, step: Step) {
        if let Some(p) = &mut self.fighters[id].pupil {
            p.note(step);
        }
    }
    /// A spell of this one goes from here to there. On the island it has to light the braziers.
    pub(super) fn kindle(&mut self, id: usize, at: Vec2, to: Vec2) {
        let Some(p) = &mut self.fighters[id].pupil else {
            return;
        };
        if !TERRAIN.sky(at) {
            p.note(Step::Cast);
            return;
        }
        let (mut all, near) = (0, |c: Vec2| {
            let far = c.distance(at);
            far < 14. && (at + (to - at).clamp_length_max(far)).distance(c) < KINDLES
                || to.distance(c) < KINDLES && far < 14.
        });
        for (i, c) in braziers().enumerate() {
            all |= 1 << i;
            p.lit |= u8::from(near(c)) << i;
        }
        if p.lit == all {
            p.note(Step::Cast);
        }
    }
    /// At the end of a tick: who did what they came for, and who gets something.
    pub(super) fn school(&mut self, actors: &mut [Actor]) {
        for (f, p) in self.fighters.iter_mut().zip(actors) {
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
            if f.roll == 1 && f.leap.is_none() {
                pupil.note(Step::Roll);
            }
            for step in Step::ALL {
                if pupil.has(step) && pupil.told & step.bit() == 0 {
                    f.events.push(Event::Lesson(step));
                }
            }
            pupil.told = pupil.done;
            if !TERRAIN.sky(p.at) || f.leap.is_some() {
                pupil.returns(f);
            }
            pupil.idle = pupil.idle.saturating_add(1);
            let garden = TERRAIN.piece("garden");
            if !pupil.arrived && garden.is_some_and(|g| g.distance(p.at) < GARDEN) {
                (pupil.arrived, pupil.idle) = (true, 0);
            }
            if p.hp > 0. && f.ghost.is_none() && f.wisp.is_none() && f.leap.is_none() {
                if TERRAIN.sky(p.at) {
                    // Poison and fire end in time.
                    p.hp = p.hp.max(LEAST);
                    pupil.gifts(f, p.at);
                } else {
                    let has = f.gear.owned(items::index(items::ISLAND).unwrap());
                    give(f, items::ISLAND, 1 - has.min(1));
                }
            }
            f.pupil = Some(pupil);
        }
    }
    pub(super) fn hold(&mut self, id: usize, at: Vec2, lift: f32, actors: &mut [Actor]) {
        let p = &mut actors[id];
        (p.at, p.lift, p.fall) = (at, lift, 0.);
        (p.velocity, p.locomotion) = (Vec2::ZERO, Vec2::ZERO);
        self.fighters[id].previous_at = at;
        self.land.stray(id);
    }
    /// The end of the school: the bell brings this one down, and nothing leads back.
    pub(super) fn ring_bell(&mut self, id: usize, p: &Actor) {
        let f = &mut self.fighters[id];
        let why = match f.pupil {
            _ if !at_bell(p.at, p.lift) => Some(Why::Far),
            None => Some(Why::Rung),
            Some(pupil) if pupil.left().next().is_some() => Some(Why::Lessons),
            Some(_) => None,
        };
        let souls = f.pupil.filter(|p| p.first).map_or(0, |_| SOULS);
        // Its place in the pack is free for the runes.
        let tablet = f
            .gear
            .pack
            .iter()
            .position(|t| t.info().id == items::ISLAND);
        let tablet = tablet
            .filter(|_| why.is_none())
            .map(|i| f.gear.pack.remove(i));
        let why = why.or_else(|| {
            let runes = Thing {
                count: souls,
                ..Thing::new(items::index(SOUL).unwrap())
            };
            (souls > 0 && f.gear.pick_up(runes).is_err()).then_some(Why::Full)
        });
        if let Some(why) = why {
            f.gear.pack.extend(tablet);
            f.events.push(Event::Refused(Refusal::Bell(why)));
            return;
        }
        (f.pupil, f.back) = (None, None);
        f.events.push(Event::Rang { souls });
        f.leap = Some(super::isle::Leap::rung(p));
    }
}
/// Gives so many to whoever has room.
fn give(f: &mut Fighter, id: &str, count: u16) -> bool {
    let item = items::index(id).unwrap();
    let thing = Thing {
        count,
        ..Thing::new(item)
    };
    let shield = id == "H01"
        && f.gear
            .item(items::OFF)
            .is_some_and(|i| i.kind == Kind::Shield);
    let gets = !shield && count > 0 && f.gear.pick_up(thing).is_ok();
    if gets {
        f.tell(Deed::Took, item);
    }
    gets
}
impl Pupil {
    fn gifts(&mut self, f: &mut Fighter, at: Vec2) {
        self.wait = self.wait.saturating_sub(1);
        for (i, (place, near, step, item, count)) in GIFTS.into_iter().enumerate() {
            let kind = items::index(item).unwrap();
            let new = self.given & 1 << i == 0;
            let here = !self.has(step)
                && (new || self.wait == 0)
                && TERRAIN.piece(place).is_some_and(|p| p.distance(at) < near)
                && self.lacks(step, kind, &f.gear);
            // What it has for other lessons does not count.
            let has = |f: &Fighter| f.gear.owned(kind).saturating_sub(self.lent(kind, &[step]));
            if !here || has(f) >= count {
                continue;
            }
            // The first time all of it, so that its own things stay its own.
            let more = if new { count } else { count - has(f) };
            if give(f, item, more) {
                self.given |= 1 << i;
                self.wait = AGAIN;
            }
        }
    }
    /// Nothing that it has would do for this lesson.
    fn lacks(&self, step: Step, gift: ItemIndex, gear: &Gear) -> bool {
        if let Some(place) = items::belt_place(gift) {
            // A better tool does as well, wherever it is.
            let same = |i: &ItemIndex| items::belt_place(*i) == Some(place);
            let mut hands = gear.worn.iter().flatten();
            return gear.tool(place).is_none()
                && !hands.any(same)
                && !gear.pack.iter().any(|t| same(&t.item));
        }
        match step {
            // Before that it has to make the rope.
            Step::Trade => self.has(Step::Craft) && gear.owned(items::index("U01").unwrap()) == 0,
            Step::Store => !(0..gear.pack.len()).any(|i| {
                let mut rest = gear.clone();
                let one = rest.pack.remove(i);
                if one.count > 1 {
                    let count = one.count - 1;
                    rest.pack.push(Thing { count, ..one });
                }
                gear.pack[i].info().kind != Kind::Relic
                    && self.keeps(gear, &rest, &[Step::Store]).is_none()
            }),
            Step::Cast => gear.runes().iter().all(|n| *n < 5),
            _ => true,
        }
    }
    /// So many of these are lent to it, but for these lessons.
    pub(super) fn lent(&self, item: ItemIndex, but: &[Step]) -> u16 {
        let open = |i: usize, step| self.given & 1 << i != 0 && !self.has(step);
        (GIFTS.iter().enumerate())
            .filter(|(i, g)| open(*i, g.2) && !but.contains(&g.2))
            .filter(|(_, g)| items::index(g.3) == Some(item))
            .map(|(_, g)| g.4)
            .sum()
    }
    /// The lent thing that it would give away if this became of its gear, but for these lessons.
    pub(super) fn keeps(&self, was: &Gear, now: &Gear, but: &[Step]) -> Option<ItemIndex> {
        (GIFTS.iter().filter_map(|g| items::index(g.3))).find(|item| {
            let left = now.owned(*item);
            left < was.owned(*item) && left < self.lent(*item, but)
        })
    }
    /// What is still lent stays on the island, and comes again at its place.
    fn returns(&mut self, f: &mut Fighter) {
        let mut some = false;
        for (i, (_, _, step, id, count)) in GIFTS.into_iter().enumerate() {
            if self.given & 1 << i == 0 || self.has(step) {
                continue;
            }
            self.given &= !(1 << i);
            let item = items::index(id).unwrap();
            let mut left = count.min(f.gear.owned(item));
            while left > 0
                && let Some(t) = (f.gear.letting_go(item, left)).and_then(|p| f.gear.drop_pick(p))
            {
                left = left.saturating_sub(t.count);
                some = true;
            }
        }
        if some {
            f.note("What the teachers lent you stays on the island.");
        }
    }
    /// Which gifts it had, for saves.
    pub fn given(&self) -> u8 {
        self.given
    }
    pub fn had(mut self, given: u8, plucked: u8) -> Self {
        (self.given, self.wait, self.plucked) = (given, AGAIN, plucked);
        self
    }
}
impl Fighter {
    /// The gear of a pupil before it changes, for `regains`.
    pub(super) fn lends(&self) -> Option<Gear> {
        self.pupil.map(|_| self.gear.clone())
    }
    /// Takes the change back if something lent went with it, and says what.
    pub(super) fn regains(&mut self, was: Option<Gear>) -> Option<ItemIndex> {
        let was = was?;
        let item = self.pupil?.keeps(&was, &self.gear, &[])?;
        self.gear = was;
        Some(item)
    }
}
