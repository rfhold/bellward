//! A character that is moved by its script.
use crate::{
    bots::{
        Brain, Change, Dice, Event, Fault, Hands, Haunt, Once, Orders, Target, View, Walk,
        brains::Careful,
    },
    sim::DT,
};
use bellward_mind::{Failure, Mind};
use std::{
    panic::{AssertUnwindSafe, catch_unwind},
    sync::{Arc, Mutex, MutexGuard},
};

/// A mind and what it had to say since somebody last asked.
pub struct Lead {
    pub mind: Mind,
    /// Seconds the world had run when this simulation began.
    pub since: f64,
    pub failures: Vec<Failure>,
    pub asks: Vec<String>,
    /// The script does nothing now, so `Careful` plays.
    pub guard: bool,
    /// Whom it talks with near by.
    pub talk: Option<Talk>,
}
/// Somebody who talks with a character, which stays for it.
#[derive(Clone, Debug, PartialEq)]
pub struct Talk {
    pub who: usize,
    pub name: String,
    /// In the time of a `View`.
    pub until: f32,
    /// They were a ghost when they last spoke. Whoever dies in the middle of a talk ends it.
    pub dead: bool,
    /// Where they last spoke, if they were out of sight there, as in a house.
    pub hidden: Option<glam::Vec2>,
}
impl Talk {
    fn place(&self, view: &View) -> Option<glam::Vec2> {
        view.person(self.who).map(|p| p.at).or(self.hidden)
    }
}
/// Seconds a body stays after the last word.
pub const STAYS: f32 = 20.;
/// Whoever is so many metres away does not want to talk.
const AWAY: f32 = 12.;
/// Seconds after a blow in which nobody stands still for a talk.
const ALARM: f32 = 10.;
/// The world and the brain hold the same one. Only one thread uses it, so nobody waits.
#[derive(Clone)]
pub struct Shared(Arc<Mutex<Lead>>);
impl Shared {
    pub fn new(mind: Mind, since: f64) -> Self {
        Self(Arc::new(Mutex::new(Lead {
            mind,
            since,
            failures: vec![],
            asks: vec![],
            guard: true,
            talk: None,
        })))
    }
    pub fn lock(&self) -> MutexGuard<'_, Lead> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }
}
/// A failure never leaves it as a `Fault`, because the script comes back by itself.
pub struct Script {
    lead: Shared,
    /// It belongs to the game and speaks for itself.
    voice: bool,
    version: Option<u32>,
    careful: Careful,
    guard: bool,
    afterlife: Afterlife,
    manners: Manners,
    /// Only in a practice fight.
    rival: Option<usize>,
    /// Numbers given away since its last thought. It hears of them with the next one, or everybody
    /// who comes would cost a call into each script of the world.
    gone: Vec<usize>,
}
impl Script {
    pub fn new(lead: Shared) -> Self {
        bellward_mind::know(super::recipes::book);
        Self {
            lead,
            voice: false,
            version: None,
            careful: Careful::default(),
            guard: false,
            afterlife: Afterlife::default(),
            manners: Manners::default(),
            rival: None,
            gone: vec![],
        }
    }
    /// Dead, it comes back only after so many seconds.
    pub fn away(mut self, seconds: f32) -> Self {
        self.afterlife.away = seconds;
        self
    }
    /// For people of the game, who have no author to talk for them.
    pub fn aloud(self) -> Self {
        Self {
            voice: true,
            ..self
        }
    }
}
/// Lets the body stay while somebody talks with it. What the script wants of it waits.
#[derive(Default)]
struct Manners {
    /// Walk, run and face of the script, for when the talk is over.
    kept: Option<(Walk, bool, Target)>,
    hurt: Option<f32>,
    version: u32,
}
impl Manners {
    /// Before the script thinks: whom it talks with, if the talk still goes on.
    fn begin(&mut self, lead: &mut Lead, view: &View, orders: &mut Orders) -> Option<Talk> {
        if let Some(kept) = self.kept.take() {
            (orders.walk, orders.run, orders.face) = kept;
        }
        if (view.events.iter()).any(|e| matches!(e, Event::Hurt { .. })) {
            self.hurt = Some(view.time);
        }
        let version = lead.mind.version();
        let new = std::mem::replace(&mut self.version, version) != version;
        let alarm = self.hurt.is_some_and(|t| view.time - t < ALARM);
        let here = |t: &Talk| {
            let fell = view.person(t.who).is_some_and(|p| p.down && !t.dead);
            !fell && (t.place(view)).is_some_and(|at| at.distance(view.me.at) < AWAY)
        };
        let goes_on = |t: &Talk| view.time < t.until && here(t);
        if new || alarm || view.me.ghost.is_some() || !lead.talk.as_ref().is_some_and(goes_on) {
            lead.talk = None;
        }
        lead.talk.clone()
    }
    /// After it. Whoever fights does not stay, and a walk to the other one or around them goes on.
    fn end(&mut self, talk: Option<Talk>, lead: &mut Lead, view: &View, orders: &mut Orders) {
        let Some(talk) = talk else {
            return;
        };
        if matches!(
            orders.hands,
            Hands::Cast { .. } | Hands::Strike { .. } | Hands::Block { .. }
        ) {
            lead.talk = None;
            return;
        }
        let to_them = match orders.walk {
            Walk::To { at, .. } => talk.place(view).is_some_and(|p| p.distance(at) < 3.),
            Walk::Around { who, .. } => who == talk.who,
            _ => false,
        };
        if !to_them {
            self.kept = Some((orders.walk, orders.run, orders.face));
            (orders.walk, orders.run) = (Walk::Stay, false);
            orders.face = match (view.person(talk.who), talk.hidden) {
                (None, Some(at)) => Target::Place(at),
                _ => Target::Who(talk.who),
            };
        }
    }
}
/// Seconds a ghost waits for its script to decide.
const WAIT: f32 = 60.;
/// Seconds after which a bound one gives up, whatever its script says.
const LONGEST: f32 = 120.;
/// The way back for a ghost whose script does nothing about it.
#[derive(Default)]
struct Afterlife {
    /// What it is, and since when.
    now: Option<(Haunt, f32)>,
    /// The script has decided itself.
    chosen: bool,
    /// It gave up without the script, so it also walks back without it.
    lost: bool,
    /// The walk of the script, for when it lives again.
    walk: (Walk, bool),
    /// Seconds that a free one of the game itself stays away. 0 for all others.
    away: f32,
}
impl Afterlife {
    /// Before the script thinks.
    fn begin(&mut self, view: &View, orders: &mut Orders) {
        let was = self.now.map(|n| n.0);
        if was == view.me.ghost {
            return;
        }
        if was.is_none() {
            *orders = Orders::default();
            *self = Self {
                away: self.away,
                ..Self::default()
            };
        }
        if view.me.ghost.is_none() && self.lost {
            (orders.walk, orders.run) = self.walk;
            self.lost = false;
        }
        self.chosen &= view.me.ghost.is_none();
        self.now = view.me.ghost.map(|g| (g, view.time));
    }
    /// What the script has just asked for.
    fn hear(&mut self, change: &Change, orders: &mut Orders) {
        let Some((now, _)) = self.now else {
            return;
        };
        self.chosen |= match now {
            Haunt::Bound => {
                (change.once.iter()).any(|o| matches!(o, Once::GiveUp | Once::StayBound))
            }
            Haunt::Free => change.walk == Some(Walk::Rise),
        };
        if self.chosen && now == Haunt::Bound {
            orders.once.clear();
        }
        self.walk = (
            change.walk.unwrap_or(self.walk.0),
            change.run.unwrap_or(self.walk.1),
        );
    }
    /// After it, with the last word.
    fn end(&mut self, view: &View, orders: &mut Orders) {
        let Some((now, since)) = self.now else {
            return;
        };
        let late = view.time - since >= WAIT;
        match now {
            Haunt::Bound if view.time - since >= LONGEST || late && !self.chosen => {
                self.lost = true;
                orders.once = vec![Once::GiveUp];
            }
            Haunt::Free if view.time - since < self.away => {}
            Haunt::Free if !self.chosen && (self.lost || late) => {
                self.lost = true;
                (orders.walk, orders.run) = (Walk::Rise, true);
            }
            _ => {}
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_keeps_the_number_of_who_left() {
        let after = |who| Walk::Around {
            who,
            near: 0.,
            far: 2.,
            turn: 0.,
        };
        for (gone, left) in [(4, true), (5, false)] {
            let mut script = Script::new(Shared::new(bellward_mind::Mind::new(1), 0.));
            script.manners.kept = Some((after(4), true, Target::Who(4)));
            script.afterlife.walk = (after(4), true);
            script.forget(gone);
            let same = script.manners.kept == Some((after(4), true, Target::Who(4)))
                && script.afterlife.walk == (after(4), true);
            let none = script.manners.kept == Some((Walk::Stay, true, Target::Ahead))
                && script.afterlife.walk == (Walk::Stay, true);
            assert_eq!((none, same), (left, !left));
        }
    }
}
/// Unread failures and asks of one script.
const UNREAD: usize = 32;
impl Brain for Script {
    fn haunts(&self) -> bool {
        true
    }
    fn voice(&self) -> bool {
        self.voice
    }
    fn sides(&mut self, _: &[usize], others: &[usize]) {
        self.rival = others.first().copied();
    }
    fn rival(&self) -> Option<usize> {
        self.rival
    }
    fn forget(&mut self, id: usize) {
        self.careful.forget(id);
        self.afterlife.walk.0.forget(id);
        if let Some((walk, _, face)) = &mut self.manners.kept {
            walk.forget(id);
            face.forget(id);
        }
        if !self.gone.contains(&id) {
            self.gone.push(id);
        }
    }
    fn think(&mut self, view: &View, orders: &mut Orders, dice: &mut Dice) -> Result<(), Fault> {
        let mut lead = self.lead.lock();
        let lead = &mut *lead;
        let version = lead.mind.version();
        if self
            .version
            .replace(version)
            .is_some_and(|old| old != version)
        {
            *orders = Orders::default();
            self.manners = Manners::default();
            self.afterlife = Afterlife::default();
        }
        for id in self.gone.drain(..) {
            lead.mind.forget(id);
        }
        let now = lead.since + f64::from((view.time / DT).round()) * f64::from(DT);
        let talk = self.manners.begin(lead, view, orders);
        let told = talk.as_ref().map(|t| {
            let mut view = view.clone();
            view.me.talking = Some(t.name.clone());
            view
        });
        let seen = told.as_ref().unwrap_or(view);
        // The library is written in C++ and runs what others wrote.
        let thought = catch_unwind(AssertUnwindSafe(|| {
            lead.mind.think::<_, _, Change>(now, seen, &view.events)
        }));
        let mut change = None;
        let mut guard = true;
        if let Ok(thought) = thought {
            lead.failures.extend(thought.failures);
            lead.asks.extend(thought.asks);
            lead.failures.truncate(UNREAD);
            lead.asks.truncate(UNREAD);
            (guard, change) = (thought.guard, thought.orders);
        }
        self.afterlife.begin(view, orders);
        // Whoever takes over does not go on with the wishes of the other.
        if guard != self.guard {
            *orders = Orders::default();
            self.guard = guard;
        }
        lead.guard = guard;
        if guard && view.me.ghost.is_none() {
            return self.careful.think(view, orders, dice);
        }
        if let Some(change) = change {
            self.afterlife.hear(&change, orders);
            orders.change(change);
        }
        self.afterlife.end(view, orders);
        self.manners.end(talk, lead, view, orders);
        Ok(())
    }
}
