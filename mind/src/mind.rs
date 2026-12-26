use crate::{
    draft::Draft,
    failure::Failure,
    help,
    machine::{Fault, LINES_MOST, Machine},
    spent::{Clock, Spent},
};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value as Json;
use std::{collections::VecDeque, sync::Arc};

/// Seconds before the main loop starts again after a failure.
const PAUSES: [f64; 6] = [1., 2., 4., 8., 16., 30.];
/// After this long without one the pauses begin anew.
const CALM: f64 = 60.;
const LINES_KEPT: usize = 10 * LINES_MOST;
const FAILURES_KEPT: usize = 32;
/// Older versions are forgotten.
const VERSIONS_KEPT: usize = 50;

/// A text that was accepted once.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Version {
    pub number: u32,
    pub text: Arc<str>,
    pub note: String,
    pub since: f64,
}
/// Something the script printed. Numbers go on for as long as the character lives.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Line {
    pub number: u64,
    pub time: f64,
    pub text: String,
}
/// What came of one think.
#[derive(Clone, Debug)]
pub struct Thought<O> {
    /// What changed. None keeps the orders as they are.
    pub orders: Option<O>,
    /// The script does nothing now. The game uses its safe behavior.
    pub guard: bool,
    /// Only those that wake the author: each one the first time in a version.
    pub failures: Vec<Failure>,
    pub asks: Vec<String>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Saved {
    pub seed: u64,
    pub lives: u64,
    pub versions: Vec<Version>,
    pub state: Json,
    pub printed: u64,
}
/// The script of one character with all its versions.
pub struct Mind {
    seed: u64,
    /// Machines so far.
    lives: u64,
    versions: Vec<Version>,
    draft: Option<Draft>,
    machine: Option<Machine>,
    state: Json,
    failures: Vec<(Failure, bool)>,
    fresh: Vec<Failure>,
    lines: VecDeque<Line>,
    printed: u64,
    restart: Option<f64>,
    fails: usize,
    since: f64,
    clock: Clock,
}
const _: () = {
    const fn sent<T: Send>() {}
    sent::<Mind>();
};

impl Mind {
    pub fn new(seed: u64) -> Self {
        Self {
            seed,
            lives: 0,
            versions: vec![],
            draft: None,
            machine: None,
            state: Json::Object(Default::default()),
            failures: vec![],
            fresh: vec![],
            lines: VecDeque::new(),
            printed: 0,
            restart: None,
            fails: 0,
            since: 0.,
            clock: Clock::default(),
        }
    }
    /// Stop the old text and start this one from its top. `state` stays. Gives the new version.
    pub fn change(&mut self, draft: Draft, note: &str, now: f64) -> u32 {
        // What the old text could not keep is still its own failure.
        self.keep(now);
        let number = self.version() + 1;
        self.versions.push(Version {
            number,
            text: draft.text.clone(),
            note: note.into(),
            since: now,
        });
        let old = self.versions.len().saturating_sub(VERSIONS_KEPT);
        self.versions.drain(..old);
        self.draft = Some(draft);
        self.fails = 0;
        self.clock = Clock::default();
        self.start(now);
        number
    }
    pub fn think<V: Serialize, E: Serialize, O: DeserializeOwned>(
        &mut self,
        now: f64,
        view: &V,
        events: &[E],
    ) -> Thought<O> {
        if self.restart.is_some_and(|at| now >= at) {
            self.keep(now);
            self.start(now);
        }
        let mut orders = None;
        let mut asks = vec![];
        let mut trail = None;
        if self.restart.is_none()
            && let Some(machine) = &mut self.machine
            && machine.alive()
        {
            orders = machine.think(now, view, events);
            asks = machine.asks();
            trail = machine.trail();
            let lines = machine.lines();
            let faults = std::mem::take(&mut machine.faults);
            self.print(lines, now);
            for fault in faults {
                self.fail(fault, now, Some(view));
            }
        }
        self.clock
            .waits(trail.filter(|_| self.restart.is_none()), now);
        if self.fails > 0 && self.restart.is_none() && now - self.since > CALM {
            self.fails = 0;
        }
        let runs = self.machine.as_ref().is_some_and(Machine::alive);
        let guard = !runs || self.restart.is_some();
        Thought {
            // A script that has just failed has nothing left to say about its body.
            orders: orders.filter(|_| self.restart.is_none()),
            guard,
            failures: std::mem::take(&mut self.fresh),
            asks,
        }
    }
    /// This number belongs to somebody else from now on, who may be out of sight.
    pub fn forget(&mut self, id: usize) {
        if let Some(machine) = &mut self.machine {
            machine.forget(id);
        }
    }
    /// Everything that is worth keeping on disk.
    pub fn save(&mut self, now: f64) -> Saved {
        self.keep(now);
        Saved {
            seed: self.seed,
            lives: self.lives,
            versions: self.versions.clone(),
            state: self.state.clone(),
            printed: self.printed,
        }
    }
    /// The last version starts from its top with its `state`.
    pub fn restore(saved: Saved, now: f64) -> Self {
        let mut mind = Self::new(saved.seed);
        mind.lives = saved.lives;
        mind.printed = saved.printed;
        mind.state = saved.state;
        mind.versions = saved.versions;
        if let Some(last) = mind.versions.last() {
            match Draft::new(&last.text) {
                Ok(draft) => {
                    mind.draft = Some(draft);
                    mind.start(now);
                }
                Err(p) => {
                    let mut fault = Fault::plain("start", p.message);
                    (fault.line, fault.help) = (p.line, p.help);
                    mind.fail(fault, now, None::<&()>);
                }
            }
        }
        mind
    }
    /// The number of the current version, 0 before the first.
    pub fn version(&self) -> u32 {
        self.versions.last().map_or(0, |v| v.number)
    }
    pub fn versions(&self) -> &[Version] {
        &self.versions
    }
    pub fn failures(&self) -> impl Iterator<Item = &Failure> {
        self.failures.iter().map(|f| &f.0)
    }
    /// The newest lines, oldest first.
    pub fn lines(&self) -> impl Iterator<Item = &Line> {
        self.lines.iter()
    }
    /// Where this version waited in the last ten minutes, the longest first.
    pub fn spent(&self) -> Vec<Spent> {
        self.clock
            .most(self.versions.last().map_or("", |v| &v.text))
    }
    /// `state` as it would be saved now.
    pub fn state(&self) -> Json {
        (self.machine.as_ref()).map_or_else(|| self.state.clone(), |m| m.state().json)
    }

    fn keep(&mut self, now: f64) {
        let Some(machine) = &self.machine else {
            return;
        };
        let kept = machine.state();
        self.state = kept.json;
        for lost in kept.lost {
            self.fail(Fault::plain("state", lost), now, None::<&()>);
        }
    }
    fn start(&mut self, now: f64) {
        self.machine = None;
        self.restart = None;
        self.since = now;
        self.lives += 1;
        let Some(draft) = &self.draft else {
            return;
        };
        // Another life has other luck, but the same one every time it is played.
        let mut seed = self.seed ^ self.lives.wrapping_mul(0x9e37_79b9_7f4a_7c15);
        seed = (seed ^ seed >> 30).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        seed = (seed ^ seed >> 27).wrapping_mul(0x94d0_49bb_1331_11eb);
        match Machine::new(draft, &self.state, seed ^ seed >> 31, now) {
            Ok(machine) => self.machine = Some(machine),
            Err(e) => self.fail(Fault::plain("start", e.to_string()), now, None::<&()>),
        }
    }
    fn print(&mut self, lines: Vec<String>, now: f64) {
        for text in lines {
            self.printed += 1;
            self.lines.push_back(Line {
                number: self.printed,
                time: now,
                text,
            });
        }
        while self.lines.len() > LINES_KEPT {
            self.lines.pop_front();
        }
    }
    fn fail<V: Serialize>(&mut self, fault: Fault, now: f64, view: Option<&V>) {
        let restart = fault.ends.then(|| {
            let pause = PAUSES[self.fails.min(PAUSES.len() - 1)];
            self.fails += 1;
            self.restart = Some(now + pause);
            pause
        });
        let version = self.version();
        let same = |(f, stop): &&mut (Failure, bool)| {
            f.version == version
                && f.message == fault.message
                && (f.line == fault.line || *stop && fault.stop)
        };
        if let Some((known, _)) = self.failures.iter_mut().find(same) {
            known.count += 1;
            known.last = now;
            known.restart = restart;
            return;
        }
        let text = self.versions.last().map_or("", |v| &v.text);
        let code = |n| help::code(text, n);
        let failure = Failure {
            version,
            during: fault.during,
            line: fault.line,
            code: fault.line.and_then(code),
            message: fault.message,
            help: fault.help,
            trace: (fault.trace.into_iter())
                .map(|(n, name)| {
                    let place = match name.as_str() {
                        "" => format!("line {n}"),
                        name => format!("line {n} in {name}"),
                    };
                    code(n).map_or(place.clone(), |c| format!("{place}: {c}"))
                })
                .collect(),
            view: view.map_or(Json::Null, |v| serde_json::to_value(v).unwrap_or_default()),
            orders: (self.machine.as_ref()).map_or(Json::Null, Machine::last_orders),
            count: 1,
            first: now,
            last: now,
            restart,
        };
        // A text whose failures differ every time must not wake its author without an end.
        let many = |f: &&(Failure, bool)| f.0.version == version;
        if self.failures.iter().filter(many).count() >= FAILURES_KEPT {
            return;
        }
        if self.failures.len() >= 2 * FAILURES_KEPT {
            self.failures.remove(0);
        }
        self.fresh.push(failure.clone());
        self.failures.push((failure, fault.stop));
    }
}
