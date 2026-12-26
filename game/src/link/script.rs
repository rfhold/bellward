//! A character that is moved by its script.
use crate::{
    bots::{Brain, Change, Dice, Fault, Haunt, Once, Orders, View, Walk, brains::Careful},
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
}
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
        })))
    }
    pub fn lock(&self) -> MutexGuard<'_, Lead> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }
}
/// A failure never leaves it as a `Fault`, because the script comes back by itself.
pub struct Script {
    lead: Shared,
    careful: Careful,
    guard: bool,
    afterlife: Afterlife,
    /// Only in a practice fight.
    rival: Option<usize>,
}
impl Script {
    pub fn new(lead: Shared) -> Self {
        bellward_mind::know(super::recipes::book);
        Self {
            lead,
            careful: Careful::default(),
            guard: false,
            afterlife: Afterlife::default(),
            rival: None,
        }
    }
}
/// Seconds a ghost waits for its script to decide.
const WAIT: f32 = 60.;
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
            *self = Self::default();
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
            Haunt::Bound if late && !self.chosen => {
                self.lost = true;
                orders.once = vec![Once::GiveUp];
            }
            Haunt::Free if !self.chosen && (self.lost || late) => {
                self.lost = true;
                (orders.walk, orders.run) = (Walk::Rise, true);
            }
            _ => {}
        }
    }
}
/// Unread failures and asks of one script.
const UNREAD: usize = 32;
impl Brain for Script {
    fn haunts(&self) -> bool {
        true
    }
    fn sides(&mut self, _: &[usize], others: &[usize]) {
        self.rival = others.first().copied();
    }
    fn rival(&self) -> Option<usize> {
        self.rival
    }
    fn think(&mut self, view: &View, orders: &mut Orders, dice: &mut Dice) -> Result<(), Fault> {
        let mut lead = self.lead.lock();
        let lead = &mut *lead;
        let now = lead.since + f64::from((view.time / DT).round()) * f64::from(DT);
        // The library is written in C++ and runs what others wrote.
        let thought = catch_unwind(AssertUnwindSafe(|| {
            lead.mind.think::<_, _, Change>(now, view, &view.events)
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
        Ok(())
    }
}
