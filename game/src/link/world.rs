//! A saved world while it runs: who lives in it, what their authors ask, and when it is kept.
//! `before` and `after` stand around every tick and never wait for anything.
use super::{
    script::{Script, Shared},
    sheet::{self, Folder, Ground, Sheet, clock},
    shelves,
    spar::{Foe, Job, Ring},
    told::Tale,
};
use crate::{
    bots::{Bots, Temper, arena::Entrant, brains, shown, way},
    sim::{DT, Pad, Part, Server, items, rules::START_RUNES},
};
use bellward_gate::{
    Against, Ask, Asked, Door, Gate, Happening, Keepsakes, Kind, Memory, Notes, Refusal, Reply,
    Script as Text, ScriptChoice, Settings, Tokens, VersionInfo,
};
use bellward_mind::{Draft, Mind, Problem};
use glam::{Vec2, vec2};
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    io,
    sync::{Arc, Mutex, mpsc},
    thread::JoinHandle,
    time::{Duration, Instant},
};

pub const PORT: u16 = 46250;
/// The window can draw no more, with the player among them.
pub const PEOPLE: usize = 11;
pub const PLAYER: &str = "player";
/// Ticks from one saving of a character to the next.
const KEEP: u32 = 600;
/// Ticks until the fallen get up. LIFE puts ghosts and graves in its place.
const LIE: u32 = 1200;
/// Asks are answered for this long in one tick, the rest in the next.
const ASKS: Duration = Duration::from_millis(1);
/// Printed lines in one entry of the history.
const PRINTED: usize = 20;

struct Soul {
    sheet: Sheet,
    id: usize,
    lead: Shared,
    tale: Tale,
    /// The number of the last line that went into the history.
    line: u64,
    printed: Vec<String>,
    fell: Option<u32>,
    /// Something was written that must not get lost.
    urgent: bool,
}
struct Written {
    who: String,
    draft: Result<Draft, Problem>,
    based_on: u32,
    why: String,
    reply: Reply<u32>,
}
enum Paper {
    Sheet(Box<Sheet>),
    Ground(Ground),
}

pub struct World {
    folder: Arc<Folder>,
    ground: Ground,
    /// Seconds it had run before this start.
    since: f64,
    tick: u32,
    pub bots: Bots,
    names: Vec<String>,
    souls: Vec<Soul>,
    gate: Option<Gate>,
    door: Door,
    history: Arc<Memory>,
    kept: Arc<Keepsakes>,
    ring: Ring,
    /// Texts are compiled beside the game.
    compile: mpsc::Sender<Box<dyn FnOnce() + Send>>,
    done: Mutex<mpsc::Receiver<Written>>,
    compiled: mpsc::Sender<Written>,
    /// Files are written beside it too.
    paper: Option<mpsc::SyncSender<Paper>>,
    scribe: Option<JoinHandle<()>>,
    told: u32,
    player_fell: Option<u32>,
    /// What to tell the user about the files.
    pub news: Vec<String>,
}

/// The land and where everybody stands. LIFE puts another land here.
fn ground(seed: u32, sheets: &[Sheet], player: bool) -> Server {
    let mut parts: Vec<Part> = vec![];
    if player {
        let usual = Entrant::named("fighter", 0).map_or(vec![], |e| e.kit);
        parts.push(Part {
            name: PLAYER.into(),
            at: vec2(0., 6.),
            dir: -Vec2::Y,
            team: free_team(sheets),
            human: 0,
            kit: usual,
            runes: START_RUNES,
        });
    }
    for s in sheets {
        // The name decides, so that a newcomer moves nobody.
        let mut luck = crate::bots::Dice::new(seed ^ sheet::seed(&s.name));
        let mut at = Vec2::ZERO;
        for _ in 0..64 {
            let turn = Vec2::from_angle(luck.roll() * std::f32::consts::TAU);
            at = way::dry(vec2(0., 4.) + turn * (3. + 9. * luck.roll()));
            if parts.iter().all(|p| p.at.distance(at) > 2.) {
                break;
            }
        }
        parts.push(Part {
            name: s.name.clone(),
            at,
            dir: vec2(0., 4.) - at,
            team: s.team,
            human: s.human,
            kit: kit(s),
            runes: START_RUNES,
        });
    }
    Server::crowd(seed, &parts)
}
/// A team that nobody has, so that its owner is everybody's foe.
pub fn free_team(sheets: &[Sheet]) -> u8 {
    (1..=u8::MAX)
        .find(|t| sheets.iter().all(|s| s.team != *t))
        .unwrap_or(0)
}
fn kit(sheet: &Sheet) -> Vec<&'static str> {
    (sheet.kit.iter())
        .filter_map(|id| Some(items::ITEMS[usize::from(items::index(id)?)].id))
        .collect()
}

impl World {
    /// `what` tells the next one who holds the world.
    pub fn open(name: &str, what: &str, port: u16, player: bool) -> io::Result<(Self, Server)> {
        let folder = Arc::new(Folder::open(name, what, false)?);
        let (ground_file, mut sheets, mut news) = folder.load()?;
        if sheets.len() > PEOPLE {
            for s in sheets.drain(PEOPLE..) {
                news.push(format!("{} has no room: a world holds {PEOPLE}", s.name));
            }
        }
        let ground_file = ground_file.unwrap_or_else(|| Ground {
            seed: sheet::seed(name),
            ..Ground::default()
        });
        let since = ground_file.clock.max(0.);
        let server = ground(ground_file.seed, &sheets, player);
        let play = server.snapshot().play.as_ref();
        let names: Vec<_> = play
            .map(|p| p.fighters.iter().map(|f| f.name.clone()).collect())
            .unwrap_or_default();

        let (history, kept) = (Arc::new(Memory::default()), Arc::new(Keepsakes::default()));
        let tokens = Tokens::load(sheets.iter().filter_map(|s| s.token.clone()).collect());
        let mut bots = Bots::default();
        let mut souls = vec![];
        for (i, mut sheet) in sheets.into_iter().enumerate() {
            let id = i + usize::from(player);
            if let Some(diary) = sheet.diary.take() {
                history.import(&sheet.name, diary);
            }
            kept.import(&sheet.name, std::mem::take(&mut sheet.kept));
            let seed = u64::from(ground_file.seed ^ sheet::seed(&sheet.name));
            let printed = sheet.script.as_ref().map_or(0, |s| s.printed);
            let mind = match sheet.script.take() {
                Some(saved) => Mind::restore(saved, since),
                None => Mind::new(seed),
            };
            let lead = Shared::new(mind, since);
            let brain = Box::new(Script::new(lead.clone()));
            bots.add(id, Temper::default(), seed as u32, brain);
            // Lines go on being counted from the last life.
            let line = printed;
            souls.push(Soul {
                sheet,
                id,
                lead,
                tale: Tale::default(),
                line,
                printed: vec![],
                fell: None,
                urgent: false,
            });
        }
        bots.spread();

        let settings = Settings {
            port,
            yardsticks: (brains::NAMES.iter())
                .filter(|n| **n != "careful")
                .map(|n| n.to_string())
                .collect(),
            look: shelves::look(),
            shelves: shelves::shelves(),
            ..Settings::default()
        };
        let (gate, door) = Gate::open(
            settings,
            Arc::new(tokens),
            history.clone(),
            kept.clone(),
            shelves::handbook(),
        )
        .map_err(|e| match e.kind() {
            io::ErrorKind::AddrInUse => io::Error::other(format!(
                "port {port} is taken, perhaps by another world. Choose one with --port"
            )),
            _ => e,
        })?;

        let (compile, texts) = mpsc::channel::<Box<dyn FnOnce() + Send>>();
        std::thread::Builder::new()
            .name("compile".into())
            .spawn(move || texts.into_iter().for_each(|job| job()))?;
        let (compiled, done) = mpsc::channel();
        let (paper, papers) = mpsc::sync_channel::<Paper>(64);
        let desk = (folder.clone(), history.clone(), kept.clone());
        let scribe = std::thread::Builder::new()
            .name("scribe".into())
            .spawn(move || write(papers, &desk.0, &desk.1, &desk.2))?;
        let world = Self {
            folder,
            ground: ground_file,
            since,
            tick: server.snapshot().tick,
            bots,
            names,
            souls,
            gate: Some(gate),
            door,
            history,
            kept,
            ring: Ring::new()?,
            compile,
            done: Mutex::new(done),
            compiled,
            paper: Some(paper),
            scribe: Some(scribe),
            told: 0,
            player_fell: None,
            news,
        };
        Ok((world, server))
    }
    pub fn url(&self) -> String {
        self.gate.as_ref().map_or(String::new(), Gate::url)
    }
    pub fn characters(&self) -> impl Iterator<Item = &str> {
        self.souls.iter().map(|s| s.sheet.name.as_str())
    }
    fn now(&self) -> f64 {
        self.since + f64::from(self.tick) * f64::from(DT)
    }

    /// Answer what was asked, and what everybody does in the next tick.
    pub fn before(&mut self, server: &Server) -> Vec<Pad> {
        self.listen(server);
        self.bots.pads(server.snapshot())
    }
    /// Answer what was asked. Enough while the world stands still.
    pub fn listen(&mut self, server: &Server) {
        // A new script costs some time, so there is one in a tick.
        let new = (self.done.get_mut())
            .unwrap_or_else(|e| e.into_inner())
            .try_recv();
        if let Ok(w) = new {
            self.change(w);
        }
        let began = Instant::now();
        while began.elapsed() < ASKS {
            let Some(asked) = self.door.take(1).pop() else {
                break;
            };
            self.answer(asked, server);
        }
    }

    fn change(&mut self, w: Written) {
        let now = self.now();
        let Some(soul) = self.souls.iter_mut().find(|s| s.sheet.name == w.who) else {
            return;
        };
        if w.reply.gone() {
            return;
        }
        let mut lead = soul.lead.lock();
        let current = lead.mind.version();
        if w.based_on != current {
            w.reply.refuse(Refusal::Stale { current });
            return;
        }
        match w.draft {
            Ok(draft) => {
                let version = lead.mind.change(draft, &w.why, now);
                soul.urgent = true;
                w.reply.ok(version);
            }
            Err(p) => {
                w.reply.refuse(Refusal::DoesNotCompile {
                    line: p.line.unwrap_or(0),
                    message: super::problem(&p),
                });
            }
        }
    }

    fn answer(&mut self, Asked { who, ask }: Asked, server: &Server) {
        let s = server.snapshot();
        let Some(soul) = self.souls.iter_mut().find(|o| o.sheet.name == who) else {
            return;
        };
        match ask {
            Ask::Look(reply) => {
                match self
                    .bots
                    .view(soul.id, s)
                    .map(|v| soul.look(v, s.actors[soul.id].hp))
                {
                    Some(look) => reply.ok(look),
                    None => {
                        reply.refuse(Refusal::No("The world has just begun. Look again".into()))
                    }
                };
            }
            Ask::ReadScript(number, reply) => {
                let lead = soul.lead.lock();
                let current = lead.mind.version();
                let number = number.unwrap_or(current);
                match lead.mind.versions().iter().find(|v| v.number == number) {
                    Some(v) => reply.ok(Text {
                        version: number,
                        current,
                        text: v.text.to_string(),
                        why: v.note.clone(),
                    }),
                    None if number == 0 => reply.ok(Text::default()),
                    None => reply.refuse(no_version(number)),
                };
            }
            Ask::Versions { limit, reply } => {
                let lead = soul.lead.lock();
                let all = lead.mind.versions().iter().rev().take(limit);
                reply.ok(all
                    .map(|v| VersionInfo {
                        version: v.number,
                        why: v.note.clone(),
                        lines: v.text.lines().count() as u32,
                    })
                    .collect());
            }
            Ask::WriteScript {
                text,
                based_on,
                why,
                reply,
            } => {
                let current = soul.lead.lock().mind.version();
                if based_on != current {
                    reply.refuse(Refusal::Stale { current });
                    return;
                }
                let done = self.compiled.clone();
                let _ = self.compile.send(Box::new(move || {
                    let _ = done.send(Written {
                        who,
                        draft: Draft::new(&text),
                        based_on,
                        why,
                        reply,
                    });
                }));
            }
            Ask::Say(text, reply) => {
                let most = crate::bots::TEXT_MOST;
                let no = if s.actors[soul.id].hp <= 0. {
                    "You have fallen and cannot speak".into()
                } else if text.chars().count() > most {
                    format!("At most {most} letters at once")
                } else if !self.bots.speak(s, soul.id, &text) {
                    "You have just said a lot. Wait a few seconds".into()
                } else {
                    reply.ok(());
                    return;
                };
                reply.refuse(Refusal::No(no));
            }
            Ask::Shelf { shelf, name, reply } => {
                match shelves::look_up(&shelf, name.as_deref(), &soul.sheet.met, clock()) {
                    Some(v) => reply.ok(v),
                    None => {
                        let name = name.unwrap_or_default();
                        reply.refuse(Refusal::NotFound(format!("There is no {name} in {shelf}")))
                    }
                };
            }
            Ask::Notes(reply) => {
                reply.ok(soul.sheet.notes.clone());
            }
            Ask::WriteNotes {
                text,
                based_on,
                reply,
            } => {
                let current = soul.sheet.notes.version;
                if based_on != current {
                    reply.refuse(Refusal::Stale { current });
                    return;
                }
                soul.sheet.notes = Notes {
                    version: current + 1,
                    text,
                };
                soul.urgent = true;
                reply.ok(current + 1);
            }
            Ask::Spar {
                script,
                against,
                fights,
                reply,
            } => {
                let lead = soul.lead.lock();
                let current = lead.mind.version();
                let text = |n: u32| {
                    let v = lead.mind.versions().iter().find(|v| v.number == n);
                    v.map(|v| (n, v.text.clone())).ok_or(no_version(n))
                };
                let mine = match script {
                    ScriptChoice::Current => text(current),
                    ScriptChoice::Version(n) => text(n),
                    ScriptChoice::Draft(t) => Ok((current + 1, t.into())),
                };
                let foe = match against {
                    Against::Yardstick(name) => Ok(Foe::Yardstick(name)),
                    Against::MyVersion(n) => text(n).map(|t| Foe::Script(t.1)),
                };
                match (mine, foe) {
                    (Ok((version, script)), Ok(foe)) => self.ring.ask(Job {
                        name: who,
                        kit: kit(&soul.sheet),
                        script,
                        version,
                        state: lead.mind.state(),
                        foe,
                        fights,
                        reply,
                        asked: Instant::now(),
                    }),
                    (Err(why), _) | (_, Err(why)) => {
                        reply.refuse(why);
                    }
                }
            }
        }
    }

    /// Look at the tick that has just passed: tell the authors, raise the fallen, keep what is new.
    pub fn after(&mut self, server: &mut Server) {
        let s = server.snapshot();
        self.tick = s.tick;
        let Some(gate) = &self.gate else {
            return;
        };
        let names = &self.names;
        let name = |i: usize| names.get(i).cloned().unwrap_or_else(|| "somebody".into());
        let words: Vec<_> = (self.bots.spoken.iter())
            .filter(|w| w.tick >= self.told)
            .cloned()
            .collect();
        self.told = s.tick;
        let ms = clock();
        let count = self.souls.len() as u32;
        let mut raise = vec![];
        for (i, soul) in self.souls.iter_mut().enumerate() {
            let who = &soul.sheet.name;
            for w in &words {
                if w.by == soul.id {
                    gate.record(who, Happening::new(Kind::Said, &w.text));
                } else if w.heard.contains(&soul.id) {
                    let by = name(w.by);
                    let kind = if meant(&w.text, who, w.heard.len()) {
                        Kind::SpokenTo
                    } else {
                        Kind::Heard
                    };
                    soul.sheet.met.entry(by.clone()).or_default().words += 1;
                    gate.record(who, Happening::new(kind, &w.text).by(by));
                }
            }
            for h in soul.tale.tick(s, soul.id, &name) {
                if h.kind == Kind::Hurt
                    && h.wakes
                    && let Some(by) = &h.by
                {
                    soul.sheet.met.entry(by.clone()).or_default().fights += 1;
                }
                gate.record(who, h);
            }
            {
                let mut lead = soul.lead.lock();
                for f in lead.failures.drain(..) {
                    let help = f.help.map_or(String::new(), |h| format!(". {h}"));
                    let failure = bellward_gate::Failure {
                        version: f.version,
                        line: f.line.unwrap_or(0),
                        message: format!("{}{help}", f.message),
                        trace: f.trace,
                        view: shelves::tidy(f.view),
                        last_orders: shelves::tidy(f.orders),
                        count: 1,
                    };
                    gate.record(who, Happening::failed(&failure));
                }
                for text in lead.asks.drain(..) {
                    gate.record(who, Happening::new(Kind::Asked, text));
                }
                let new = lead.mind.lines().filter(|l| l.number > soul.line);
                soul.printed.extend(new.map(|l| l.text.clone()));
                soul.line = lead.mind.lines().last().map_or(soul.line, |l| l.number);
            }
            // The lines of a second are one entry, or a chatty script would push out the rest.
            if (s.tick + i as u32).is_multiple_of(60) && !soul.printed.is_empty() {
                let more = soul.printed.len().saturating_sub(PRINTED);
                let mut text = soul.printed.split_off(more).join("\n");
                if more > 0 {
                    text = format!("({more} lines left out)\n{text}");
                }
                soul.printed.clear();
                gate.record(who, Happening::new(Kind::Printed, text));
            }
            let me = &s.actors[soul.id];
            if (s.tick + i as u32).is_multiple_of(30) && me.hp > 0. {
                let near = (0..names.len()).filter(|&j| {
                    j != soul.id && shown(me.at, s.actors[j].at) && !names[j].is_empty()
                });
                for j in near {
                    let team = s.play.as_ref().map_or(0, |p| p.fighters[j].team);
                    let met = soul.sheet.met.entry(names[j].clone()).or_default();
                    if met.first == 0 {
                        met.first = ms;
                    }
                    (met.team, met.last) = (team, ms);
                }
            }
            if (s.tick + i as u32 * KEEP / count).is_multiple_of(KEEP) {
                soul.urgent = true;
            }
        }
        let now = self.now();
        if let Some(paper) = &self.paper {
            if let Some(soul) = self.souls.iter_mut().find(|s| s.urgent) {
                let sheet = Box::new(soul.keep(now));
                // A slow disk only means later.
                soul.urgent = paper.try_send(Paper::Sheet(sheet)).is_err();
            }
            if s.tick.is_multiple_of(KEEP) {
                self.ground.clock = now;
                let _ = paper.try_send(Paper::Ground(self.ground.clone()));
            }
        }
        for id in 0..names.len() {
            let down = s.actors[id].hp <= 0.;
            let soul = self.souls.iter_mut().find(|o| o.id == id);
            let fell = match soul {
                Some(soul) => &mut soul.fell,
                None => &mut self.player_fell,
            };
            match (down, *fell) {
                (true, None) => *fell = Some(s.tick),
                (true, Some(t)) if s.tick - t > LIE => raise.push(id),
                (false, Some(_)) => *fell = None,
                _ => {}
            }
        }
        for id in raise {
            server.raise(id, START_RUNES);
        }
    }

    /// Close the port and write everything down.
    fn shut(&mut self) {
        let Some(gate) = self.gate.take() else {
            return;
        };
        gate.close();
        self.paper = None;
        if let Some(scribe) = self.scribe.take() {
            let _ = scribe.join();
        }
        let now = self.now();
        self.ground.clock = now;
        let mut wrong = self.folder.save_ground(&self.ground).err();
        for soul in &mut self.souls {
            let mut sheet = soul.keep(now);
            fill(&mut sheet, &self.history, &self.kept);
            wrong = self.folder.save(&sheet).err().or(wrong);
        }
        if let Some(e) = wrong {
            super::complain!("The world could not be saved: {e}");
        }
    }
}
impl Drop for World {
    fn drop(&mut self) {
        self.shut();
    }
}
fn no_version(n: u32) -> Refusal {
    Refusal::NotFound(match n {
        0 => "There is no script yet".into(),
        n => format!("There is no version {n}. The last 50 are kept"),
    })
}
/// Whether a text is for `who`: nobody else hears it, or it has the name in it.
fn meant(text: &str, who: &str, ears: usize) -> bool {
    ears == 1
        || (text.split(|c: char| !c.is_ascii_alphanumeric() && c != '-'))
            .any(|word| word.eq_ignore_ascii_case(who))
}

impl Soul {
    fn look(&self, view: crate::bots::View, health: f32) -> Value {
        let mut look = shelves::tidy(serde_json::to_value(view).unwrap_or_default());
        let Some(all) = look.as_object_mut() else {
            return look;
        };
        all.remove("events");
        let lead = self.lead.lock();
        let version = lead.mind.version();
        let failures: Vec<_> = (lead.mind.failures())
            .filter(|f| f.version == version)
            .map(|f| json!({ "line": f.line.unwrap_or(0), "message": f.message, "count": f.count }))
            .collect();
        let lines: Vec<_> = lead.mind.lines().map(|l| &l.text).collect();
        let doing = match (health <= 0., lead.guard) {
            (true, _) => "fallen",
            (_, true) => "guarding",
            _ => "running",
        };
        all.insert("name".into(), json!(self.sheet.name));
        all.insert(
            "script".into(),
            json!({
                "version": version,
                "doing": doing,
                "failures": failures[failures.len().saturating_sub(5)..],
                "printed": lines[lines.len().saturating_sub(5)..],
            }),
        );
        look
    }
    /// All that the game itself knows. The scribe adds what the gate keeps.
    fn keep(&mut self, now: f64) -> Sheet {
        let script = self.lead.lock().mind.save(now);
        Sheet {
            script: Some(script),
            ..self.sheet.clone()
        }
    }
}
fn fill(sheet: &mut Sheet, history: &Memory, kept: &Keepsakes) {
    sheet.diary = history.export(&sheet.name);
    sheet.kept = kept.export(&sheet.name);
}
fn write(papers: mpsc::Receiver<Paper>, folder: &Folder, history: &Memory, kept: &Keepsakes) {
    let mut last: HashMap<String, Vec<u8>> = HashMap::new();
    let mut trouble = false;
    for paper in papers {
        let done = match paper {
            Paper::Ground(ground) => folder.save_ground(&ground),
            Paper::Sheet(mut sheet) => {
                fill(&mut sheet, history, kept);
                sheet::text(&sheet).and_then(|text| {
                    if last.get(&sheet.name) != Some(&text) {
                        folder.save_text(&sheet.name, &text)?;
                        last.insert(sheet.name.clone(), text);
                    }
                    Ok(())
                })
            }
        };
        if let Err(e) = &done
            && !trouble
        {
            super::complain!("The world cannot be saved now: {e}");
        }
        trouble = done.is_err();
    }
}
