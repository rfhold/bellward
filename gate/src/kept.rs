use crate::{door::SparResult, history::Kind, tools::QUIET_MINUTES};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, HashMap, VecDeque},
    sync::{Arc, Mutex, MutexGuard},
};
use tokio::sync::watch;

const SPARS: usize = 10;

/// What a character learned and wrote down as a skill of its own.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Lesson {
    /// When to load it.
    pub about: String,
    pub text: String,
}

/// What shall wake a character's author.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Attention {
    pub wake_on: Vec<Kind>,
    /// After how many minutes without any waking `quiet` wakes.
    pub quiet_minutes: u32,
    /// When it was chosen, in milliseconds since 1970.
    pub since: u64,
    /// All that there was to choose from then.
    #[serde(default = "first")]
    pub offered: Vec<Kind>,
}
/// What there was to choose from before that was kept.
fn first() -> Vec<Kind> {
    use Kind::*;
    vec![Asked, Failed, Died, Risen, Hurt, SpokenTo, Won, Quiet]
}

impl Default for Attention {
    fn default() -> Self {
        Self {
            wake_on: Kind::WAKING.to_vec(),
            quiet_minutes: 10,
            since: 0,
            offered: Kind::WAKING.to_vec(),
        }
    }
}

impl Attention {
    /// Nobody can choose to sleep for ever.
    pub(crate) fn wants(&self, kind: Kind) -> bool {
        kind.urgent() || kind == Kind::Quiet || self.wake_on.contains(&kind)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Spar {
    pub id: u32,
    /// Milliseconds since 1970.
    pub at: u64,
    pub script: String,
    pub against: String,
    #[serde(flatten)]
    pub result: SparResult,
}

/// What the gate itself keeps for one character; save it as it is.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Kept {
    pub lessons: BTreeMap<String, Lesson>,
    pub attention: Attention,
    pub spars: VecDeque<Arc<Spar>>,
    pub spars_made: u32,
}

#[derive(Default)]
struct One {
    kept: Kept,
    lessons_changed: u64,
}

/// Lessons, attention and the last spars of all characters.
#[derive(Default)]
pub struct Keepsakes {
    all: Mutex<HashMap<String, One>>,
    changed: watch::Sender<u64>,
}

impl Keepsakes {
    pub fn export(&self, who: &str) -> Kept {
        self.read(who, Kept::clone)
    }
    pub fn import(&self, who: &str, mut kept: Kept) {
        // Never chosen: the usual one of today, not of the day it was saved.
        if kept.attention.since == 0 {
            kept.attention = Attention::default();
        }
        let a = &mut kept.attention;
        let (least, most) = QUIET_MINUTES.into_inner();
        a.quiet_minutes = a.quiet_minutes.clamp(least, most);
        // Nobody has turned off what was not there to choose. It wakes until they do.
        let new = Kind::WAKING.into_iter().filter(|k| !a.offered.contains(k));
        a.wake_on.extend(new);
        a.offered = Kind::WAKING.to_vec();
        self.write(who, |one| {
            one.kept = kept;
            one.lessons_changed += 1;
        });
    }
    /// Goes up with every change, so that a game knows when to save.
    pub fn changes(&self) -> u64 {
        *self.changed.borrow()
    }

    pub(crate) fn read<T>(&self, who: &str, f: impl FnOnce(&Kept) -> T) -> T {
        match self.lock().get(who) {
            Some(one) => f(&one.kept),
            None => f(&Kept::default()),
        }
    }
    pub(crate) fn attention(&self, who: &str) -> Attention {
        self.read(who, |k| k.attention.clone())
    }
    pub(crate) fn set_attention(&self, who: &str, a: Attention) {
        self.write(who, |one| one.kept.attention = a);
    }
    pub(crate) fn lessons<T>(
        &self,
        who: &str,
        f: impl FnOnce(&mut BTreeMap<String, Lesson>) -> T,
    ) -> T {
        self.write(who, |one| {
            let before = one.kept.lessons.clone();
            let out = f(&mut one.kept.lessons);
            one.lessons_changed += u64::from(before != one.kept.lessons);
            out
        })
    }
    pub(crate) fn lessons_changed(&self, who: &str) -> u64 {
        self.lock().get(who).map_or(0, |one| one.lessons_changed)
    }
    /// Keeps the last ten and returns the number of this one.
    pub(crate) fn spar(&self, who: &str, mut spar: Spar) -> u32 {
        self.write(who, |one| {
            let k = &mut one.kept;
            k.spars_made += 1;
            spar.id = k.spars_made;
            k.spars.push_back(Arc::new(spar));
            while k.spars.len() > SPARS {
                k.spars.pop_front();
            }
            k.spars_made
        })
    }
    pub(crate) fn watch(&self) -> watch::Receiver<u64> {
        self.changed.subscribe()
    }

    fn write<T>(&self, who: &str, f: impl FnOnce(&mut One) -> T) -> T {
        let out = f(self.lock().entry(who.into()).or_default());
        self.changed.send_modify(|n| *n += 1);
        out
    }
    fn lock(&self) -> MutexGuard<'_, HashMap<String, One>> {
        self.all.lock().unwrap_or_else(|e| e.into_inner())
    }
}
