//! One life of a script: its machine, its main loop and its handlers.
//!
//! Only the newest task runs. A handler starts at once and goes on top of what was running;
//! when it is finished, the one below goes on where it was.
use crate::{
    draft::{Draft, compiler},
    help::{self, Names},
    state,
    tape::{self, Tape},
    watch::{self, Stop},
};
use mlua::{
    Function, Lua, LuaOptions, LuaSerdeExt, StdLib, Table, Thread, Value, chunk::ChunkMode,
    serde::DeserializeOptions,
};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::Value as Json;
use std::{collections::VecDeque, sync::OnceLock};

/// Lines a script can print in one think.
pub(crate) const LINES_MOST: usize = 20;
/// Events that wait while a think was cut short.
const EVENTS_MOST: usize = 64;
/// Clocks add up small errors.
const HAIR: f64 = 1e-4;

/// What went wrong, before it is known whether it is new.
#[derive(Clone, Debug)]
pub(crate) struct Fault {
    pub during: String,
    pub line: Option<u32>,
    pub message: String,
    pub help: Option<String>,
    pub trace: Vec<(u32, String)>,
    /// A stop comes at any line of a loop, so the line does not tell two of them apart.
    pub stop: bool,
    /// The main loop is over.
    pub ends: bool,
}
impl Fault {
    pub fn plain(during: &str, message: String) -> Self {
        Self {
            during: during.into(),
            line: None,
            message,
            help: None,
            trace: vec![],
            stop: false,
            ends: false,
        }
    }
}
enum When {
    Event(String),
    Every {
        gap: f64,
        next: f64,
    },
    Becomes {
        condition: Function,
        check: Thread,
        was: bool,
    },
}
struct Handler {
    name: String,
    when: When,
    run: Function,
    busy: bool,
    /// The last event that came while it was busy.
    missed: Option<Value>,
}
struct Task {
    thread: Thread,
    /// None is the main loop.
    handler: Option<usize>,
    wake: f64,
    /// The think it last ran in.
    ran: u64,
    /// What it did since its last wait.
    trail: watch::Trail,
}
pub(crate) struct Machine {
    kit: Table,
    env: Table,
    look: Function,
    out: Function,
    builder: Function,
    tape: Tape,
    made: Table,
    lines: Table,
    asks: Table,
    handlers: Vec<Handler>,
    tasks: Vec<Task>,
    events: VecDeque<(String, Value)>,
    last: Option<Table>,
    thinks: u64,
    now: f64,
    text: std::sync::Arc<str>,
    pub faults: Vec<Fault>,
    // Everything above points into it, so it goes last.
    lua: Lua,
}

fn library(name: &str) -> &'static [u8] {
    static CODE: OnceLock<[Vec<u8>; 2]> = OnceLock::new();
    let code = CODE.get_or_init(|| {
        [include_str!("library.luau"), include_str!("prelude.luau")]
            .map(|text| compiler().compile(text).expect("our own Luau compiles"))
    });
    &code[usize::from(name == "prelude")]
}

impl Machine {
    pub fn new(draft: &Draft, kept: &Json, seed: u64, now: f64) -> mlua::Result<Self> {
        let libs = StdLib::TABLE
            | StdLib::STRING
            | StdLib::BIT
            | StdLib::UTF8
            | StdLib::MATH
            | StdLib::DEBUG
            | StdLib::COROUTINE;
        // The catching `pcall` of mlua cannot be waited in, and no Rust code panics below it.
        let options = LuaOptions::new().catch_rust_panics(false);
        // SAFETY: `debug` stays with library.luau, which hands none of it to scripts.
        let lua = unsafe { Lua::unsafe_new_with(libs, options) };
        watch::install(&lua)?;
        let load = |name: &'static str| {
            let chunk = lua.load(library(name)).set_mode(ChunkMode::Binary);
            chunk.set_name(format!("={name}"))
        };
        let near = lua.create_function(|_, (word, names): (String, Vec<String>)| {
            Ok(help::nearest(&word, names.iter().map(String::as_str)).map(str::to_string))
        })?;
        let kit: Table = load("library").call((near, LINES_MOST))?;
        kit.raw_set("now", now)?;
        kit.raw_set("book", crate::book::reader(&lua)?)?;
        load("prelude").call::<()>(&kit)?;
        kit.get::<Function>("close")?.call::<()>(())?;
        let math: Table = lua.globals().get("math")?;
        math.get::<Function>("randomseed")?
            .call::<()>((seed >> 33) as i32)?;
        lua.sandbox(true)?;
        let kept = match state::bring(&lua, kept)? {
            Value::Table(t) => t,
            _ => lua.create_table()?,
        };
        let env: Table = kit.get::<Function>("room")?.call(kept)?;
        let main = (lua.load(&draft.code[..]).set_mode(ChunkMode::Binary))
            .set_name("=script")
            .set_environment(env.clone())
            .into_function()?;
        let thread = lua.create_thread(main)?;
        watch::follow(&thread);
        Ok(Self {
            look: kit.get("look")?,
            out: kit.get("out")?,
            builder: tape::builder(&lua)?,
            tape: Tape::default(),
            made: kit.get("made")?,
            lines: kit.get("lines")?,
            asks: kit.get("asks")?,
            kit,
            env,
            handlers: vec![],
            tasks: vec![Task {
                thread,
                handler: None,
                wake: now,
                ran: 0,
                trail: Default::default(),
            }],
            events: VecDeque::new(),
            last: None,
            thinks: 0,
            now,
            text: draft.text.clone(),
            faults: vec![],
            lua,
        })
    }

    pub fn think<V: Serialize, E: Serialize, O: DeserializeOwned>(
        &mut self,
        now: f64,
        view: &V,
        events: &[E],
    ) -> Option<O> {
        self.now = now;
        self.thinks += 1;
        watch::fresh();
        if let Err(e) = self.see(view, events) {
            self.fault("view", &e, None);
            return None;
        }
        self.run();
        self.orders().unwrap_or_else(|e| {
            self.fault("orders", &e, None);
            None
        })
    }
    /// This number belongs to somebody else from now on, who may be out of sight.
    pub fn forget(&mut self, id: usize) {
        let forget = self.kit.get::<Function>("forget");
        if let Err(e) = forget.and_then(|f| f.call::<()>(id)) {
            self.fault("view", &e, None);
        }
    }
    fn see<V: Serialize, E: Serialize>(&mut self, view: &V, events: &[E]) -> mlua::Result<()> {
        self.kit.raw_set("now", self.now)?;
        let view = self.tape.give(view, &self.builder)?;
        let events = self.tape.give(&events, &self.builder)?;
        let events: Table = self.look.call((view, events))?;
        for e in events.sequence_values::<Table>() {
            let e = e?;
            if self.events.len() < EVENTS_MOST {
                let kind = e.raw_get("kind")?;
                self.events.push_back((kind, Value::Table(e)));
            }
        }
        Ok(())
    }
    fn orders<O: DeserializeOwned>(&mut self) -> mlua::Result<Option<O>> {
        let Some(orders) = self.out.call::<Option<Table>>(())? else {
            return Ok(None);
        };
        self.last = Some(orders.clone());
        let options = DeserializeOptions::new().deny_unsupported_types(false);
        self.lua
            .from_value_with(Value::Table(orders), options)
            .map(Some)
    }

    fn run(&mut self) {
        if self.thinks == 1 {
            self.go(0, None);
        }
        while watch::stopped().is_none() {
            let Some((kind, event)) = self.events.pop_front() else {
                break;
            };
            for i in 0..self.handlers.len() {
                if matches!(&self.handlers[i].when, When::Event(name) if *name == kind) {
                    self.start(i, Some(event.clone()));
                }
            }
        }
        for i in 0..self.handlers.len() {
            if watch::stopped().is_some() {
                return;
            }
            if self.due(i) {
                self.start(i, None);
            }
        }
        while watch::stopped().is_none() {
            let Some(top) = self.tasks.last() else {
                return;
            };
            if top.wake > self.now + HAIR || top.ran == self.thinks {
                return;
            }
            self.go(self.tasks.len() - 1, None);
        }
    }
    fn due(&mut self, i: usize) -> bool {
        let handler = &mut self.handlers[i];
        let check = match &mut handler.when {
            When::Event(_) => return false,
            When::Every { gap, next } => {
                if *next > self.now + HAIR {
                    return false;
                }
                *next = (*next + *gap).max(self.now);
                return !handler.busy;
            }
            When::Becomes {
                condition, check, ..
            } => {
                let condition = condition.clone();
                watch::during(|| check.resume::<Value>(condition))
            }
        };
        let is = match check {
            _ if watch::stopped().is_some() => Err(None),
            Ok(Value::Boolean(is)) => Ok(is),
            Ok(_) => Err(Some(mlua::Error::runtime(
                "The condition of `when` cannot wait. Only look at values there.",
            ))),
            Err(e) => Err(Some(e)),
        };
        let busy = handler.busy;
        let When::Becomes { check, was, .. } = &mut handler.when else {
            return false;
        };
        match is {
            Ok(is) => {
                // While it is busy the change is not lost, it only comes later.
                let begins = is && !*was && !busy;
                *was = is && (*was || begins);
                begins
            }
            Err(error) => {
                let thread = check.clone();
                let fresh = checker(&self.lua, &self.kit);
                if let Ok(fresh) = fresh {
                    *check = fresh;
                }
                let error = error.unwrap_or_else(|| mlua::Error::runtime(""));
                self.fault("condition of when", &error, Some(&thread));
                false
            }
        }
    }
    fn start(&mut self, i: usize, event: Option<Value>) {
        let handler = &mut self.handlers[i];
        if handler.busy {
            handler.missed = event;
            return;
        }
        match self.lua.create_thread(handler.run.clone()) {
            Ok(thread) => {
                watch::follow(&thread);
                handler.busy = true;
                self.tasks.push(Task {
                    thread,
                    handler: Some(i),
                    wake: self.now,
                    ran: 0,
                    trail: Default::default(),
                });
                self.go(self.tasks.len() - 1, event);
            }
            Err(e) => {
                let name = handler.name.clone();
                self.fault(&name, &e, None);
            }
        }
    }
    /// Run a task until it waits, ends or fails.
    fn go(&mut self, i: usize, event: Option<Value>) {
        let task = &mut self.tasks[i];
        task.ran = self.thinks;
        let thread = task.thread.clone();
        let result = watch::during(|| match event {
            Some(e) => thread.resume::<Value>(e),
            None => thread.resume::<Value>(()),
        });
        // A verb that goes on waiting runs none of the author's lines.
        let trail = watch::trail();
        if trail[0] > 0 {
            task.trail = trail;
        }
        if let Err(e) = self.adopt() {
            self.fault("handlers", &e, None);
        }
        if watch::stopped().is_none()
            && let Ok(value) = &result
            && thread.is_resumable()
        {
            self.tasks[i].wake = self.now + state::number(value).unwrap_or(0.);
            return;
        }
        let task = self.tasks.remove(i);
        let name = match task.handler {
            Some(h) => self.handlers[h].name.clone(),
            None => "main loop".into(),
        };
        let failed = watch::stopped().is_some() || result.is_err();
        if failed {
            let error = result.err().unwrap_or_else(|| mlua::Error::runtime(""));
            self.fault(&name, &error, Some(&thread));
        }
        match task.handler {
            Some(h) => {
                self.handlers[h].busy = false;
                if let Some(event) = self.handlers[h].missed.take() {
                    // It has its turn as if it came now.
                    if let When::Event(kind) = &self.handlers[h].when {
                        self.again(h, kind.clone(), event);
                    }
                }
            }
            None if failed => {
                if let Some(f) = self.faults.last_mut() {
                    f.ends = true;
                }
            }
            None if self.handlers.is_empty() => {
                let mut fault = Fault::plain(
                    &name,
                    "The script reached its end and has no handlers, so it does nothing more."
                        .into(),
                );
                fault.help =
                    Some("Put what it should do into `while true do ... wait(0.1) end`.".into());
                self.faults.push(fault);
            }
            None => {}
        }
    }
    /// Only the one handler that missed it, in this think if there is time.
    fn again(&mut self, h: usize, kind: String, event: Value) {
        if watch::stopped().is_none() {
            self.start(h, Some(event));
        } else if self.events.len() < EVENTS_MOST {
            self.events.push_front((kind, event));
        }
    }
    /// Take over the handlers the script has just named.
    fn adopt(&mut self) -> mlua::Result<()> {
        let count = self.made.raw_len();
        if count == 0 {
            return Ok(());
        }
        for i in 1..=count {
            let made: Table = self.made.raw_get(i)?;
            let kind: String = made.raw_get("kind")?;
            let when = match kind.as_str() {
                "on" => When::Event(made.raw_get("value")?),
                "every" => {
                    let gap = made.raw_get("value")?;
                    When::Every {
                        gap,
                        next: self.now + gap,
                    }
                }
                _ => {
                    let condition: Function = made.raw_get("value")?;
                    When::Becomes {
                        check: checker(&self.lua, &self.kit)?,
                        condition,
                        was: false,
                    }
                }
            };
            self.handlers.push(Handler {
                name: made.raw_get("name")?,
                when,
                run: made.raw_get("run")?,
                busy: false,
                missed: None,
            });
        }
        self.made.clear()
    }

    fn fault(&mut self, during: &str, error: &mlua::Error, thread: Option<&Thread>) {
        let trace = thread.and_then(|t| self.trace(t).ok()).unwrap_or_default();
        let stop = watch::stopped().filter(|_| thread.is_some());
        let first = trace.first().map(|t| t.0);
        let (line, message, help) = match (stop, error) {
            (Some(Stop::Memory), _) | (None, mlua::Error::MemoryError(_)) => (
                first,
                format!(
                    "Stopped: the script uses more than {} MB of memory.",
                    watch::MEMORY_MOST >> 20
                ),
                "Some table or text grows without an end. Remove old entries.".into(),
            ),
            (Some(stop), _) => {
                let what = match stop {
                    Stop::Steps => format!("{} steps", watch::STEPS_MOST),
                    _ => format!("{} ms", watch::TIME_MOST.as_micros() as f32 / 1000.),
                };
                let message = format!("Stopped: {what} without a `wait`.");
                let help = "Every loop that goes on needs a `wait(0.1)` or a verb that waits. \
                            A function that calls itself needs an end.";
                (first, message, help.into())
            }
            (None, error) => {
                let said = match error {
                    mlua::Error::RuntimeError(s) => s.clone(),
                    e => e.to_string(),
                };
                let (line, message) = help::place(&said);
                let line = line.or(first);
                let code = line.and_then(|n| help::code(&self.text, n));
                let names = self.names().unwrap_or_default();
                let help = help::running(&message, code.as_deref().unwrap_or(""), &names);
                (line, message, help.unwrap_or_default())
            }
        };
        self.faults.push(Fault {
            during: during.into(),
            line,
            message: message.chars().take(600).collect(),
            help: (!help.is_empty()).then_some(help),
            trace,
            stop: stop.is_some(),
            ends: false,
        });
    }
    fn trace(&self, thread: &Thread) -> mlua::Result<Vec<(u32, String)>> {
        let found: Table = self.kit.get::<Function>("trace")?.call(thread)?;
        found
            .sequence_values::<Table>()
            .map(|t| t.and_then(|t| Ok((t.raw_get("line")?, t.raw_get("name")?))))
            .collect()
    }
    fn names(&self) -> mlua::Result<Names> {
        let known: Vec<String> = self.kit.get::<Function>("known")?.call(())?;
        let mut names = Names {
            built_in: known.into_iter().collect(),
            ..Names::default()
        };
        self.env.for_each(|k: Value, _: Value| {
            if let Value::String(s) = k
                && names.own.len() < 500
            {
                names.own.insert(s.to_string_lossy());
            }
            Ok(())
        })?;
        Ok(names)
    }

    /// The author's lines that ran since the last wait. It waits at the first of them.
    pub fn trail(&self) -> Option<watch::Trail> {
        (self.tasks.last()).map(|t| t.trail).filter(|t| t[0] > 0)
    }
    /// The script still has something to run.
    pub fn alive(&self) -> bool {
        !self.tasks.is_empty() || !self.handlers.is_empty()
    }
    pub fn state(&self) -> state::Kept {
        match self.env.raw_get::<Value>("state") {
            Ok(Value::Table(t)) => state::keep(&t),
            _ => state::Kept {
                json: Json::Object(Default::default()),
                lost: vec!["state is no longer a table and cannot be kept".into()],
            },
        }
    }
    pub fn last_orders(&self) -> Json {
        (self.last.as_ref()).map_or(Json::Null, |t| serde_json::to_value(t).unwrap_or_default())
    }
    pub fn lines(&self) -> Vec<String> {
        drain(&self.lines)
    }
    pub fn asks(&self) -> Vec<String> {
        drain(&self.asks)
    }
}
fn drain(table: &Table) -> Vec<String> {
    if table.raw_len() == 0 {
        return vec![];
    }
    let texts = table.sequence_values::<mlua::LuaString>();
    let texts = texts.flatten().map(|s| s.to_string_lossy()).collect();
    let _ = table.clear();
    texts
}
fn checker(lua: &Lua, kit: &Table) -> mlua::Result<Thread> {
    let thread = lua.create_thread(kit.get("checker")?)?;
    watch::follow(&thread);
    Ok(thread)
}
