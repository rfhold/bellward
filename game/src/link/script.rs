//! A character that is moved by its script.
use crate::{
    bots::{Brain, Change, Dice, Fault, Orders, View, brains::Careful},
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
}
impl Script {
    pub fn new(lead: Shared) -> Self {
        Self {
            lead,
            careful: Careful::default(),
            guard: false,
        }
    }
}
/// Unread failures and asks of one script.
const UNREAD: usize = 32;
impl Brain for Script {
    fn think(&mut self, view: &View, orders: &mut Orders, dice: &mut Dice) -> Result<(), Fault> {
        let mut lead = self.lead.lock();
        let lead = &mut *lead;
        let now = lead.since + f64::from((view.time / DT).round()) * f64::from(DT);
        // The library is written in C++ and runs what strangers wrote.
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
        // Whoever takes over does not go on with the wishes of the other.
        if guard != self.guard {
            *orders = Orders::default();
            self.guard = guard;
        }
        lead.guard = guard;
        if guard {
            return self.careful.think(view, orders, dice);
        }
        if let Some(change) = change {
            orders.change(change);
        }
        Ok(())
    }
}
