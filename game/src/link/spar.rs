//! Fights that a character only imagines: a script against a yardstick or against an older self,
//! on threads of their own that stay behind everything else.
use super::{
    script::{Script, Shared},
    told::word,
};
use crate::{
    bots::{
        Friends, Temper,
        arena::{self, Entrant, Outcome, Score},
    },
    sim::{Action, DT, Skills, rules::START_RUNES},
};
use bellward_gate::{Refusal, Reply, SparResult};
use bellward_mind::{Draft, Mind, Saved, Version};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    panic::{AssertUnwindSafe, catch_unwind},
    sync::{Arc, Mutex, mpsc},
    time::{Duration, Instant},
};

/// Seconds of one fight.
const LONGEST: f32 = 60.;
/// The asker waits 180 s.
const PATIENCE: Duration = Duration::from_secs(150);
const THREADS: usize = 2;
/// Lines in the course of the worst fight.
const COURSE: usize = 40;

pub enum Opponent {
    Yardstick(String),
    Script(Arc<str>),
}
pub struct Job {
    pub name: String,
    pub kit: Vec<&'static str>,
    /// Both sides are as good as the character, a yardstick too. Nothing they learn is kept.
    pub skills: Skills,
    pub script: Arc<str>,
    pub version: u32,
    /// Both sides begin with a copy of what the character keeps.
    pub state: Value,
    /// Also a copy.
    pub friends: Friends,
    pub opponent: Opponent,
    pub fights: u32,
    pub reply: Reply<SparResult>,
    pub asked: Instant,
}

/// The threads end with it, each after the tick it is in.
pub struct Ring {
    jobs: mpsc::Sender<Job>,
    over: Arc<std::sync::atomic::AtomicBool>,
}
impl Ring {
    pub fn new() -> std::io::Result<Self> {
        let (jobs, todo) = mpsc::channel::<Job>();
        let todo = Arc::new(Mutex::new(todo));
        let over = Arc::new(std::sync::atomic::AtomicBool::new(false));
        for i in 0..THREADS {
            let (todo, over) = (todo.clone(), over.clone());
            std::thread::Builder::new()
                .name(format!("spar {i}"))
                .spawn(move || {
                    step_back();
                    loop {
                        let job = todo.lock().unwrap_or_else(|e| e.into_inner()).recv();
                        let Ok(job) = job else { return };
                        run(job, &|| over.load(std::sync::atomic::Ordering::Relaxed));
                    }
                })?;
        }
        Ok(Self { jobs, over })
    }
    pub fn ask(&self, job: Job) {
        // Without threads the reply is dropped, which the asker is told.
        let _ = self.jobs.send(job);
    }
}
impl Drop for Ring {
    fn drop(&mut self) {
        self.over.store(true, std::sync::atomic::Ordering::Relaxed);
    }
}
/// Only run when nobody else wants the processor.
fn step_back() {
    #[cfg(target_os = "linux")]
    // SAFETY: a plain system call. 0 is the calling thread on Linux.
    unsafe {
        libc::setpriority(libc::PRIO_PROCESS, 0, 19);
    }
}

fn run(job: Job, over: &dyn Fn() -> bool) {
    let refusal = match Draft::new(&job.script) {
        Err(p) => Some(Refusal::DoesNotCompile {
            line: p.line.unwrap_or(0),
            message: super::problem(&p),
        }),
        Ok(_) => match &job.opponent {
            Opponent::Yardstick(name) if Entrant::named(name, 2).is_none() => {
                Some(Refusal::NotFound(format!("There is no yardstick {name}")))
            }
            _ => None,
        },
    };
    if let Some(why) = refusal {
        job.reply.refuse(why);
        return;
    }
    let stop = || over() || job.reply.gone() || job.asked.elapsed() > PATIENCE;
    match catch_unwind(AssertUnwindSafe(|| spar(&job, &stop))) {
        Ok(result) if result.fights > 0 => job.reply.ok(result),
        Ok(_) => job.reply.refuse(Refusal::No(
            "There was no time for a single fight. Try again later".into(),
        )),
        Err(_) => job.reply.refuse(Refusal::No(
            "The fight could not be played to its end".into(),
        )),
    };
}

struct Bout {
    outcome: Outcome,
    /// My seat.
    me: usize,
    names: [String; 2],
    failures: Vec<bellward_mind::Failure>,
    /// Health that I lost, by whom and by what.
    lost: BTreeMap<(usize, Action), f32>,
    course: Vec<String>,
}
impl Bout {
    /// The lower, the worse for me.
    fn worth(&self) -> f32 {
        let p = &self.outcome.people;
        p[self.me].health - p[1 - self.me].health
    }
}

fn spar(job: &Job, stop: &dyn Fn() -> bool) -> SparResult {
    let mut r = SparResult::default();
    let mut endings: BTreeMap<String, u32> = BTreeMap::new();
    let mut hurt: BTreeMap<String, f32> = BTreeMap::new();
    let mut failures: BTreeMap<(Option<u32>, String), (u32, Option<String>)> = BTreeMap::new();
    let mut worst: Option<(u32, Bout)> = None;
    let luck = super::sheet::clock() as u32;
    for n in 0..job.fights {
        let seed = luck.wrapping_add(n.wrapping_mul(7919));
        let Some(bout) = bout(job, seed, n % 2 == 1, stop) else {
            break;
        };
        r.fights += 1;
        let (me, rival) = (bout.me, 1 - bout.me);
        let mine = bout.outcome.people[me].side;
        let last = bout.outcome.deaths.last();
        let by = |d: &arena::Death| match (d.by, d.with) {
            (Some(by), _) if by == d.who => "its own spell".into(),
            (_, Some(with)) => word(with),
            _ => "the pond".to_string(),
        };
        let how = match (bout.outcome.winner, last) {
            (Some(t), Some(d)) if t == mine => {
                r.wins += 1;
                format!("won with {}", by(d))
            }
            (Some(_), Some(d)) => {
                r.losses += 1;
                format!("lost to {}", by(d))
            }
            (_, Some(_)) => {
                r.draws += 1;
                "both fell".into()
            }
            _ => {
                r.draws += 1;
                format!("nobody fell in {LONGEST} s")
            }
        };
        *endings.entry(how).or_default() += 1;
        for (what, health) in bout.taken(rival) {
            *hurt.entry(what).or_default() += health;
        }
        for f in &bout.failures {
            let one = failures.entry((f.line, f.message.clone())).or_default();
            one.0 += 1;
            one.1 = f.help.clone();
        }
        if worst.as_ref().is_none_or(|(_, w)| bout.worth() < w.worth()) {
            worst = Some((n + 1, bout));
        }
    }
    r.endings = endings.into_iter().collect();
    r.endings.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    // In the mean of all fights, so that it can be held against 100.
    r.hurt_most = (hurt.into_iter())
        .map(|(what, sum)| (what, sum / r.fights as f32))
        .collect();
    r.hurt_most.sort_by(|a, b| b.1.total_cmp(&a.1));
    let mut all: Vec<_> = failures.into_iter().collect();
    all.sort_by_key(|(_, (n, _))| std::cmp::Reverse(*n));
    r.failures = (all.into_iter().take(10))
        .map(|((line, message), (n, help))| {
            let line = line.map_or(String::new(), |l| format!("line {l}: "));
            let help = help.map_or(String::new(), |h| format!(" {h}"));
            format!("{line}{message} ({n} of {} fights){help}", r.fights)
        })
        .collect();
    r.worst = worst.map_or(Value::Null, |(n, bout)| bout.tell(n));
    r
}

impl Bout {
    /// What the other one (and I myself) took from me, by what did it.
    fn taken(&self, rival: usize) -> Vec<(String, f32)> {
        self.lost
            .iter()
            .map(|((by, with), sum)| match *by == rival {
                true => (word(*with), *sum),
                false => (format!("my own {}", word(*with)), *sum),
            })
            .collect()
    }
    fn tell(self, number: u32) -> Value {
        let side = |i: usize| {
            let t = &self.outcome.people[i];
            let casts: BTreeMap<_, _> = t.casts.iter().map(|(a, n)| (word(*a), *n)).collect();
            json!({
                "name": self.names[i],
                "health_left": t.health.round() as i64,
                "damage_done": t.damage.round() as i64,
                "healed": (t.healed + t.own).round() as i64,
                "casts": casts,
                "out_of_reach": t.wasted,
            })
        };
        let skipped = self.course.len().saturating_sub(COURSE);
        let mut course = self.course.clone();
        if course.is_empty() {
            course.push("Nobody touched anybody".into());
        }
        if skipped > 0 {
            // The beginning and above all the end tell why.
            course.splice(
                8..8 + skipped + 1,
                [format!("... {} lines left out", skipped + 1)],
            );
        }
        json!({
            "fight": number,
            "seconds": (self.outcome.seconds * 10.).round() as f64 / 10.,
            "me": side(self.me),
            "opponent": side(1 - self.me),
            "course": course,
        })
    }
}

/// A blow, a stream or a healing, summed up while it goes on.
struct Open {
    from: u32,
    last: u32,
    sum: f32,
    left: f32,
}
/// Ticks without more of it after which a line is closed.
const GAP: u32 = 45;

/// One fight. `None` when it was stopped.
fn bout(job: &Job, seed: u32, swapped: bool, stop: &dyn Fn() -> bool) -> Option<Bout> {
    let me = usize::from(swapped);
    let lead = |text: &Arc<str>, version, seed: u32| {
        let saved = Saved {
            seed: u64::from(seed),
            lives: 0,
            versions: vec![Version {
                number: version,
                text: text.clone(),
                note: String::new(),
                since: 0.,
            }],
            state: job.state.clone(),
            printed: 0,
        };
        Shared::new(Mind::restore(saved, 0.), 0.)
    };
    let own = |name: String, side, shared: &Shared| Entrant {
        name,
        side,
        brain: Some(Box::new(Script::new(shared.clone()))),
        temper: Temper::default(),
        kit: job.kit.clone(),
        runes: START_RUNES,
        skills: job.skills,
        mob: None,
    };
    let opponent = match &job.opponent {
        Opponent::Yardstick(name) => Entrant {
            skills: job.skills,
            ..Entrant::named(name, 2)?
        },
        Opponent::Script(text) => own(
            format!("old-{}", job.name),
            2,
            &lead(text, 0, seed.wrapping_add(1)),
        ),
    };
    let mine = lead(&job.script, job.version, seed);
    let mut entrants = vec![own(job.name.clone(), 1, &mine), opponent];
    if swapped {
        entrants.reverse();
    }
    let names = [entrants[0].name.clone(), entrants[1].name.clone()];
    let sides = [entrants[0].side, entrants[1].side];
    let (mut server, mut bots) = arena::stage(seed, entrants);
    for name in &names {
        let friends = &mut bots.bonds.friends;
        friends.insert(name.clone(), job.friends.clone());
    }
    let mut score = Score::new(&sides);
    let start = server.snapshot().tick;
    let mut open: BTreeMap<(usize, usize, Action, bool), Open> = BTreeMap::new();
    let mut lines: Vec<(u32, String)> = vec![];
    let mut sums: BTreeMap<(usize, Action), f32> = BTreeMap::new();
    let mut failures: Vec<bellward_mind::Failure> = vec![];
    let mut down = [false; 2];
    let close = |key: (usize, usize, Action, bool), o: Open, lines: &mut Vec<(u32, String)>| {
        let (id, by, with, heals) = key;
        let did = match (heals, id == by) {
            (true, true) => format!("{} heals itself with", names[by]),
            (true, false) => format!("{} heals {} with", names[by], names[id]),
            (false, true) => format!("{} hurts itself with", names[by]),
            (false, false) => format!("{} hits {} with", names[by], names[id]),
        };
        lines.push((
            o.from,
            format!(
                "{did} {}: {:.0}, {} has {:.0} left",
                word(with),
                o.sum,
                names[id],
                o.left.max(0.)
            ),
        ));
    };
    while score.standing(&server).len() > 1 {
        let tick = server.snapshot().tick - start;
        if tick as f32 * DT > LONGEST {
            break;
        }
        if tick.is_multiple_of(30) && stop() {
            return None;
        }
        let pads = bots.pads(server.snapshot());
        server.play_step(pads);
        score.count(&server, start);
        let s = server.snapshot();
        let play = s.play.as_ref()?;
        for t in play.touches.iter().filter(|t| t.id < 2 && t.by < 2) {
            let left = s.actors[t.id].hp;
            let o = (open.entry((t.id, t.by, t.with, t.amount < 0.))).or_insert(Open {
                from: tick,
                last: tick,
                sum: 0.,
                left,
            });
            (o.last, o.left) = (tick, left);
            o.sum += t.amount.abs();
            if t.id == me && t.amount > 0. {
                *sums.entry((t.by, t.with)).or_default() += t.amount;
            }
        }
        let old: Vec<_> = (open.iter())
            .filter(|(_, o)| tick - o.last > GAP)
            .map(|(k, _)| *k)
            .collect();
        for key in old {
            let o = open.remove(&key)?;
            close(key, o, &mut lines);
        }
        for f in mine.lock().failures.drain(..) {
            let line = f.line.map_or(String::new(), |l| format!(" in line {l}"));
            lines.push((tick, format!("{} fails{line}: {}", job.name, f.message)));
            failures.push(f);
        }
        mine.lock().asks.clear();
        for i in 0..2 {
            let now = s.actors[i].hp <= 0.;
            if now && !down[i] {
                lines.push((tick + 1, format!("{} falls", names[i])));
            }
            down[i] = now;
        }
    }
    for (key, o) in open {
        close(key, o, &mut lines);
    }
    lines.sort_by_key(|l| l.0);
    Some(Bout {
        outcome: score.end(&server, start),
        me,
        names: names.clone(),
        failures,
        lost: sums,
        course: (lines.iter())
            .map(|(tick, text)| format!("{:.1} s: {text}", *tick as f32 * DT))
            .collect(),
    })
}
