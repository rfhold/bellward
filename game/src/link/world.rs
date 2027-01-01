//! A saved world while it runs: who lives in it, what their authors ask, and when it is kept.
//! `before` and `after` stand around every tick and never wait for anything.
use super::{
    folk,
    goods::{Ages, Goods},
    moment::{self, Country, Moment, Strange, newcomer},
    places,
    race::Standing,
    script::{STAYS, Script, Shared, Talk},
    sheet::{self, Folder, Ground, School, Sheet, clock},
    shelves,
    spar::{Job, Opponent, Ring},
    told::Tale,
};
use crate::{
    bots::{
        Bonds, Bots, NO_PARTY, Spoken, TEXT_MOST, Temper, To, arena::Entrant, brains, meets, sees,
        spots, way,
    },
    sim::{
        DT, Pad, Part, Play, Server, Snapshot, WORLD,
        bell::Pupil,
        items,
        rules::{Event, START_RUNES},
        start::START,
    },
};
use bellward_gate::{
    Against, Ask, Asked, Door, Gate, Happening, Keepsakes, Kind, Memory, Notes, Refusal, Reply,
    Script as Text, ScriptChoice, Settings, Tokens, VersionInfo,
};
use bellward_mind::{Draft, Mind, Problem};
use glam::Vec2;
use serde_json::{Value, json};
use std::{
    collections::{BTreeSet, HashMap},
    io,
    sync::{Arc, Mutex, mpsc},
    thread::JoinHandle,
    time::{Duration, Instant},
};

pub const PORT: u16 = 46250;
/// Places for people in a world, including the player.
pub const ROOM: usize = 1000;
/// Places left for other people when the player joins.
pub const PEOPLE: usize = ROOM - 1;
/// So many scripts may run at once.
const HANDS: usize = 6;
/// Ticks from one saving of a character to the next.
const KEEP: u32 = 600;
/// Things on the ground in one look, the nearest first.
const ITEMS_SEEN: usize = 12;
/// Spots in a look, and how many of them can be of one kind: there are trees everywhere.
const SPOTS_SEEN: usize = 12;
const SPOTS_ALIKE: usize = 3;
/// Who keeps within so many metres of a spot has not left it, also when pacing or circling.
const PLACE: f32 = 10.;
/// Asks are answered for this long in one tick, the rest in the next.
const ASKS: Duration = Duration::from_millis(1);
/// For those who lived in the small field.
const MOVED: &str = "You are in another land now, the River road. You begin near its start with all \
    that you owned. Places in your old script and notes mean nothing here: look shows how far the \
    land goes and what is near, and bellward://places has its main places";
pub const ORE_NEWS: &str = "A raven brings word: Mithril and Adamant now lie only in the Volcanic wasteland. \
    Watch the red edges in your pack. You lose those things if you fall there.";
/// For the author of somebody whom somebody else leads.
const DAZED: &str = "You are far away, as in a dream, and your body does not answer you. It passes";
/// Metres around a character in which a look names places.
const NEAR: f32 = 44.;
/// Printed lines in one entry of the history.
const PRINTED: usize = 20;
/// Ticks after which a near text without a name is no longer for whom one talked with.
const TALKS: u32 = 3600;
/// Ticks for which whoever asked somebody by name is woken by what they say next.
const WAITS: u32 = 3600;
/// Words of whoever was asked that wake whoever asked. The first is often only `I'll have a look`.
const ANSWERS: u8 = 2;

struct Soul {
    sheet: Sheet,
    id: usize,
    lead: Shared,
    tale: Tale,
    /// The number of the last line that went into the history.
    line: u64,
    printed: Vec<String>,
    /// Something was written that must not get lost.
    urgent: bool,
    spot: Spot,
    calm: folk::Calm,
}
/// Where a body keeps to, and since which tick.
#[derive(Default)]
struct Spot(Option<(Vec2, u32)>);
impl Spot {
    fn keep(&mut self, at: Vec2, tick: u32) {
        if self.0.is_none_or(|(spot, _)| spot.distance(at) > PLACE) {
            self.0 = Some((at, tick));
        }
    }
    fn seconds(&self, tick: u32) -> u32 {
        self.0
            .map_or(0, |(_, since)| tick.saturating_sub(since) / 60)
    }
}
/// Files on their way to the disk.
const WAITING: usize = 64;
/// Hands over what is due. The file of the world goes first, for all bodies and things are in it.
/// The characters take turns after `last`, so that nobody is left out, and so many in a tick that
/// all have had theirs before they are due again. `send` gets nobody for the world and fails while
/// the disk is behind. That only means later.
fn hand_over<T>(
    world: &mut bool,
    souls: &mut [T],
    last: &mut usize,
    due: impl Fn(&mut T) -> &mut bool,
    mut send: impl FnMut(Option<&mut T>) -> bool,
) {
    if *world && !send(None) {
        return;
    }
    *world = false;
    let count = souls.len();
    for _ in 0..count.div_ceil(KEEP as usize) {
        let mut turns = (1..=count).map(|k| (*last + k) % count);
        let Some(i) = turns.find(|&i| *due(&mut souls[i])) else {
            return;
        };
        if !send(Some(&mut souls[i])) {
            return;
        }
        *due(&mut souls[i]) = false;
        *last = i;
    }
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
    Ground(Box<(Ground, Snapshot, Ages, Strange)>),
    Flush,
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
    windows: Vec<Sheet>,
    /// Whose file was written last.
    saved: usize,
    gate: Option<Gate>,
    door: Door,
    ring: Ring,
    /// Texts are compiled beside the game.
    compile: mpsc::Sender<Box<dyn FnOnce() + Send>>,
    done: Mutex<mpsc::Receiver<Written>>,
    compiled: mpsc::Sender<Written>,
    /// Files are written beside it too.
    paper: Option<mpsc::SyncSender<Paper>>,
    scribe: Option<JoinHandle<io::Result<()>>>,
    told: u32,
    /// Whom whoever plays talks with near by, and the tick of the last word.
    partner: Option<(usize, u32)>,
    /// Who asked whom, when, and how many of their words still wake whoever asked.
    waiting: Vec<(usize, usize, u32, u8)>,
    goods: Goods,
    strange: Strange,
    standing: Option<Standing>,
    /// The world file has something new that must not get lost.
    urgent: bool,
    /// What the user should see now. The window takes it out.
    pub notices: Vec<String>,
    /// What to tell the user about the files.
    pub news: Vec<String>,
}

fn kit(sheet: &Sheet) -> Vec<&'static str> {
    (sheet.kit.iter())
        .filter_map(|id| Some(items::ITEMS[usize::from(items::index(id)?)].id))
        .collect()
}

impl World {
    /// A world with those who live in it. `what` tells the next one who holds it.
    pub fn open(name: &str, what: &str, port: u16, player: bool) -> io::Result<(Self, Server)> {
        Self::open_to(name, what, port, player, None)
    }
    /// The same with so many places for people, who come and go while it runs.
    pub fn open_to(
        name: &str,
        what: &str,
        port: u16,
        player: bool,
        room: Option<usize>,
    ) -> io::Result<(Self, Server)> {
        let folder = Arc::new(Folder::open(name, what, false)?);
        let (mut ground_file, sheets, mut news) = folder.load()?;
        if let Some(g) = &mut ground_file
            && g.ore_news.is_none()
        {
            g.ore_news = Some(g.names(&sheets).cloned().collect());
        }
        let (windows, mut sheets): (Vec<_>, Vec<_>) = sheets.into_iter().partition(|s| s.window);
        let most = room.unwrap_or(ROOM).saturating_sub(usize::from(player));
        if sheets.len() > most {
            for s in sheets.drain(most..) {
                news.push(format!("{} has no room: a world holds {most}", s.name));
            }
        }
        let mut ground_file = ground_file.unwrap_or_else(|| Ground {
            seed: sheet::seed(name),
            ..Ground::default()
        });
        let since = ground_file.clock.max(0.);
        let mut parts = vec![];
        if player {
            parts.push(Part {
                name: ground_file.player.clone(),
                at: START,
                dir: Vec2::Y,
                human: 0,
                kit: Entrant::named("fighter", 0).map_or(vec![], |e| e.kit),
                runes: START_RUNES,
                skills: Default::default(),
            });
        }
        let mut moment = ground_file.moment.take().unwrap_or_else(Moment::new);
        let moved = folk::move_up(&mut sheets, &mut moment);
        parts.extend(sheets.iter().map(newcomer));
        let known: BTreeSet<_> = moment.people.keys().cloned().collect();
        let room = room.unwrap_or(parts.len());
        let (mut server, ages, strange, unknown) =
            moment.wake_seeded(parts, room, ground_file.seed);
        news.extend(unknown);
        way::prepare();
        let play = server.snapshot().play.as_ref();
        let names: Vec<_> = play
            .map(|p| p.fighters.iter().map(|f| f.name.clone()).collect())
            .unwrap_or_default();

        let (history, kept) = (Arc::new(Memory::default()), Arc::new(Keepsakes::default()));
        let tokens = Tokens::load(sheets.iter().filter_map(|s| s.token.clone()).collect());
        let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
        let mut bots = Bots::default();
        bots.hands = cores.min(HANDS);
        bots.bonds.parties = ground_file.parties.clone();
        for folk in folk::ALL.iter() {
            let here = |n: &String| sheets.iter().any(|s| s.planted && s.name == *n);
            let band: Vec<_> = folk.band().into_iter().filter(here).collect();
            if band.len() > 1 {
                bots.bonds.parties.gather(band);
            }
        }
        let mut friends = |name: &str, all| bots.bonds.friends.insert(name.into(), all);
        friends(&ground_file.player, ground_file.friends.clone());
        for s in &mut sheets {
            friends(&s.name, std::mem::take(&mut s.friends));
        }
        for s in &windows {
            friends(&s.name, s.friends.clone());
        }
        bots.band(&mut server);
        let play = server.field().1;
        for (id, who) in names.iter().enumerate() {
            if !play.mark(id, ground_file.admins.contains(who)) {
                news.push(format!(
                    "The pack of {who} has no room for what comes with the mark of the world"
                ));
            }
        }
        let mut souls = vec![];
        for (i, mut sheet) in sheets.into_iter().enumerate() {
            let id = i + usize::from(player);
            if let Some(diary) = sheet.diary.take() {
                history.import(&sheet.name, diary);
            }
            kept.import(&sheet.name, std::mem::take(&mut sheet.kept));
            let seed = u64::from(ground_file.seed ^ sheet::seed(&sheet.name));
            let printed = sheet.script.as_ref().map_or(0, |s| s.printed);
            let folk = folk::find(&sheet.name).filter(|_| sheet.planted);
            let mind = match sheet.script.take() {
                // Theirs comes from the game each time, so it never gets old in a save.
                _ if folk.is_some() => folk.unwrap().mind(seed),
                Some(saved) => Mind::restore(saved, since),
                None => Mind::new(seed),
            };
            let lead = Shared::new(mind, since);
            if !known.contains(&sheet.name) {
                play.fighters[id].pupil = sheet.school.map(|s| Pupil::new(s == School::First));
            }
            let mut brain = Script::new(lead.clone());
            if let Some(folk) = folk {
                brain = brain.aloud();
                play.fighters[id].keeper = folk.keeper();
                if folk.role == folk::Role::Outlaw {
                    brain = brain.away(folk::GONE);
                    play.fighters[id].outlaw = true;
                    play.fighters[id].reputation = -3;
                }
                if !known.contains(&sheet.name) || moved.contains(&sheet.name) {
                    folk.stock(&mut play.fighters[id]);
                }
                if folk.role == folk::Role::Guard {
                    play.seal(id);
                }
            }
            let brain = Box::new(brain);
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
                urgent: false,
                spot: Spot::default(),
                calm: Default::default(),
            });
        }
        bots.spread();

        let settings = Settings {
            port,
            branch: Some(match ground_file.more.get("branch") {
                Some(Value::String(id)) => id.clone(),
                Some(_) => return Err(io::Error::other("Expected a public string branch ID")),
                None => format!("{name}:{}", ground_file.seed),
            }),
            yardsticks: (brains::NAMES.iter())
                .filter(|n| **n != "careful")
                .map(|n| n.to_string())
                .collect(),
            say: TEXT_MOST,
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

        for soul in &mut souls {
            if std::mem::replace(&mut soul.sheet.country, Country::RiverRoad) == Country::Field {
                gate.record(&soul.sheet.name, Happening::new(Kind::Risen, MOVED));
                soul.urgent = true;
            }
            if let Some(waiting) = &mut ground_file.ore_news
                && waiting.remove(&soul.sheet.name)
            {
                gate.record(&soul.sheet.name, Happening::new(Kind::Learned, ORE_NEWS));
                soul.urgent = true;
            }
        }

        let (compile, texts) = mpsc::channel::<Box<dyn FnOnce() + Send>>();
        std::thread::Builder::new()
            .name("compile".into())
            .spawn(move || texts.into_iter().for_each(|job| job()))?;
        let (compiled, done) = mpsc::channel();
        let (paper, papers) = mpsc::sync_channel::<Paper>(WAITING);
        let ring = Ring::new()?;
        let desk = folder.clone();
        let scribe = std::thread::Builder::new()
            .name("scribe".into())
            .spawn(move || write(papers, &desk, &history, &kept))?;
        let mut world = Self {
            folder,
            ground: ground_file,
            since,
            tick: server.snapshot().tick,
            bots,
            names,
            souls,
            windows,
            saved: 0,
            gate: Some(gate),
            door,
            ring,
            compile,
            done: Mutex::new(done),
            compiled,
            paper: Some(paper),
            scribe: Some(scribe),
            told: 0,
            partner: None,
            waiting: vec![],
            goods: Goods::new(ages),
            strange,
            standing: None,
            urgent: false,
            notices: vec![],
            news,
        };
        if player && world.take_ore_news(&world.ground.player.clone()) {
            world.notices.push(ORE_NEWS.into());
        }
        world.count(&server);
        Ok((world, server))
    }
    pub(crate) fn awaits_ore_news(&self, name: &str) -> bool {
        self.ground
            .ore_news
            .as_ref()
            .is_some_and(|waiting| waiting.contains(name))
    }
    pub fn take_ore_news(&mut self, name: &str) -> bool {
        self.ground
            .ore_news
            .as_mut()
            .is_some_and(|waiting| waiting.remove(name))
    }
    pub(crate) fn directory(&self) -> &std::path::Path {
        &self.folder.path
    }
    pub(crate) fn window_tokens(&self) -> Tokens {
        let rows = self
            .windows
            .iter()
            .filter_map(|s| s.token.as_ref().filter(|r| r.who == s.name).cloned());
        Tokens::load(rows.collect())
    }
    pub(crate) fn admit(&mut self, server: &mut Server, name: &str) -> Option<usize> {
        let part = newcomer(self.windows.iter().find(|s| s.name == name)?);
        let id = self.join(server, &part)?;
        self.bots.band(server);
        Some(id)
    }
    /// Somebody comes in to play, as they left this world or as a newcomer.
    /// `None`: they are here already, or the world is full.
    pub fn join(&mut self, server: &mut Server, part: &Part) -> Option<usize> {
        let play = server.snapshot().play.as_ref()?;
        if play.fighters.iter().any(|f| f.name == part.name) {
            return None;
        }
        let new = !self.strange.away.contains_key(&part.name);
        let id = moment::enter(server, part, &mut self.strange)?;
        let sheet = self.windows.iter().find(|s| s.name == part.name);
        if let Some(school) = sheet.and_then(|s| s.school).filter(|_| new) {
            server.field().1.fighters[id].pupil = Some(Pupil::new(school == School::First));
        }
        let marked = self.ground.admins.contains(&part.name);
        server.field().1.mark(id, marked);
        // The number was somebody else's.
        self.names[id].clone_from(&part.name);
        self.bots.forget(id);
        self.souls.iter_mut().for_each(|s| s.tale.forget(id));
        self.end_talk(id);
        Some(id)
    }
    /// Nobody waits for the next word of this one.
    fn end_talk(&mut self, id: usize) {
        self.partner = self.partner.filter(|p| p.0 != id);
        self.waiting.retain(|w| w.0 != id && w.1 != id);
        for soul in &self.souls {
            let mut lead = soul.lead.lock();
            lead.talk = lead.talk.take().filter(|t| t.who != id);
        }
    }
    /// Somebody who came to play goes. All that is theirs waits for them.
    pub fn leave(&mut self, server: &mut Server, name: &str) {
        let play = server.snapshot().play.as_ref();
        let id = play.and_then(|p| p.fighters.iter().position(|f| f.name == name));
        if let Some(id) = id.filter(|id| self.souls.iter().all(|s| s.id != *id)) {
            moment::exit(server, id, &mut self.strange);
            self.souls.iter_mut().for_each(|s| s.tale.gone(id));
            self.end_talk(id);
            self.urgent = true;
        }
    }
    pub fn url(&self) -> String {
        self.gate.as_ref().map_or(String::new(), Gate::url)
    }
    pub fn characters(&self) -> impl Iterator<Item = &str> {
        self.souls.iter().map(|s| s.sheet.name.as_str())
    }
    /// Of the race, if there is one.
    pub fn standing(&self) -> Option<&Standing> {
        self.standing.as_ref()
    }
    /// Count the points of the race. The first team that has all of them has won.
    fn count(&mut self, server: &Server) {
        let now = self.now();
        let (Some(race), Some(play)) = (&mut self.ground.race, &server.snapshot().play) else {
            return;
        };
        let away = &self.strange.away;
        let mut standing = race.standing(&play.balance, |who| {
            let here = play.fighters.iter().find(|f| f.name == who);
            (here.map(|f| f.skills)).or_else(|| Some(away.get(who)?.skills()))
        });
        let won = race.finish(&mut standing, now);
        self.standing = Some(standing);
        let (Some(team), Some(gate)) = (won, &self.gate) else {
            return;
        };
        let text = format!("Team {team} has won the race: it has the top level in every skill");
        for soul in &self.souls {
            let entry = Happening::new(Kind::Won, format!("{text}. The world goes on"));
            gate.record(&soul.sheet.name, entry);
        }
        self.notices.push(text);
        self.urgent = true;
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
        let led = crate::bots::unaware(s, soul.id);
        match ask {
            Ask::Look(reply) if led => {
                reply.refuse(Refusal::No(DAZED.into()));
            }
            Ask::Say { reply, .. } if led => {
                reply.refuse(Refusal::No(DAZED.into()));
            }
            Ask::Look(reply) => {
                match self
                    .bots
                    .view(soul.id, s)
                    .map(|v| soul.look(v, s, self.standing.as_ref()))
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
            Ask::Say { text, party, reply } => {
                let to = if party { To::Party(None) } else { To::Near };
                match self.bots.speak(s, soul.id, &text, to) {
                    Ok(heard) => reply.ok((heard.iter()).map(|i| self.names[*i].clone()).collect()),
                    Err(why) => reply.refuse(Refusal::No(match why {
                        NO_PARTY => "You are in no party".into(),
                        crate::bots::NO_VOICE => "A light has no voice".into(),
                        _ => "You have just said a lot. Wait a few seconds".into(),
                    })),
                };
            }
            Ask::Shelf { shelf, name, reply } => {
                let eyes = shelves::Eyes {
                    me: &who,
                    met: &soul.sheet.met,
                    bonds: &self.bots.bonds,
                    now: clock(),
                    race: self.standing.as_ref(),
                };
                match shelves::look_up(&shelf, name.as_deref(), &eyes) {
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
                let opponent = match against {
                    Against::Yardstick(name) => Ok(Opponent::Yardstick(name)),
                    Against::MyVersion(n) => text(n).map(|t| Opponent::Script(t.1)),
                };
                match (mine, opponent) {
                    (Ok((version, script)), Ok(opponent)) => self.ring.ask(Job {
                        friends: (self.bots.bonds.friends.get(&who).cloned()).unwrap_or_default(),
                        name: who,
                        kit: kit(&soul.sheet),
                        skills: (s.play.as_ref())
                            .map_or_else(Default::default, |p| p.fighters[soul.id].skills),
                        script,
                        version,
                        state: lead.mind.state(),
                        opponent,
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

    /// Look at the tick that has just passed: tell the authors, keep what is new.
    pub fn after(&mut self, server: &mut Server) {
        self.tick = server.snapshot().tick;
        self.bots.band(server);
        // A new balance changes levels too, and tells nobody.
        if self.ground.race.is_some() && (self.tick.is_multiple_of(KEEP) || risen(server)) {
            self.count(server);
        }
        let s = server.snapshot();
        let Some(gate) = &self.gate else {
            return;
        };
        let names = &self.names;
        let play = s.play.as_ref();
        let name = |i: usize| {
            let animal = play.and_then(|p| p.fighters.get(i)?.beast.as_ref());
            if let Some(b) = animal {
                return format!("a {}", b.kind.name());
            }
            names.get(i).cloned().unwrap_or_else(|| "somebody".into())
        };
        let words: Vec<_> = (self.bots.spoken.iter())
            .filter(|w| w.tick >= self.told)
            .cloned()
            .collect();
        let people: Vec<_> = (self.souls.iter())
            .map(|o| (o.id, o.sheet.name.clone()))
            .collect();
        let folk: Vec<_> = (self.souls.iter())
            .filter(|o| o.sheet.planted)
            .map(|o| o.id)
            .collect();
        let player = &self.ground.player;
        let mut woken = vec![];
        for w in &words {
            let mut all = answers(w, &people, &folk, player, self.partner, s);
            let planted = folk.contains(&w.by);
            self.partner = partner(w, &all, player, self.partner, s);
            if !w.signal {
                let (mut askers, mut first) = (vec![], vec![]);
                self.waiting.retain_mut(|(who, whom, tick, left)| {
                    if s.tick - *tick >= WAITS {
                        return false;
                    }
                    if *whom == w.by && w.heard.contains(who) {
                        askers.push(*who);
                        if *left == ANSWERS {
                            first.push(*who);
                        }
                        *left -= 1;
                    }
                    *left > 0
                });
                let mut asked = vec![];
                if w.text.contains('?') && !planted {
                    asked.extend(w.heard.iter().copied().filter(|&i| {
                        (names.get(i)).is_some_and(|n| !n.is_empty() && named(&w.text, n))
                    }));
                    if asked.is_empty() && w.party {
                        // A question back goes to whoever asked, else two would wake all for ever.
                        let back = if first.is_empty() { &w.heard } else { &first };
                        asked.clone_from(back);
                    }
                }
                (self.waiting).retain(|&(who, whom, ..)| who != w.by || !asked.contains(&whom));
                self.waiting
                    .extend(asked.iter().map(|&i| (w.by, i, s.tick, ANSWERS)));
                for i in askers.into_iter().chain(asked) {
                    if !all.contains(&i) {
                        all.push(i);
                    }
                }
            }
            woken.push(all);
        }
        let until = s.tick as f32 * DT + STAYS;
        self.told = s.tick;
        let invitations = std::mem::take(&mut self.bots.invitations);
        let ms = clock();
        let count = self.souls.len() as u32;
        for (i, soul) in self.souls.iter_mut().enumerate() {
            let who = &soul.sheet.name;
            // While somebody else leads this body, its owner learns nothing of what it does.
            let led = crate::bots::unaware(s, soul.id);
            for (w, woken) in words.iter().zip(&woken) {
                if led || w.by == soul.id && w.leader.is_some() {
                    continue;
                }
                let entry = |kind| {
                    let entry = Happening::new(kind, &w.text).to_party(w.party);
                    match w.place {
                        Some(at) => entry.detail(json!({ "place": { "x": at.x, "y": at.y } })),
                        None => entry,
                    }
                };
                if w.by == soul.id {
                    gate.record(who, entry(Kind::Said));
                    let mut lead = soul.lead.lock();
                    let talk = lead.talk.as_mut().filter(|t| w.heard.contains(&t.who));
                    if let Some(talk) = talk.filter(|_| !w.party) {
                        talk.until = until;
                    }
                } else if w.heard.contains(&soul.id) {
                    let by = name(w.by);
                    let kind = if woken.contains(&soul.id) {
                        Kind::SpokenTo
                    } else {
                        Kind::Heard
                    };
                    let mut lead = soul.lead.lock();
                    let known = lead.talk.as_ref().is_some_and(|t| t.who == w.by);
                    if !w.party && (known || kind == Kind::SpokenTo) {
                        lead.talk = Some(Talk {
                            who: w.by,
                            name: by.clone(),
                            until,
                            dead: (s.play.as_ref())
                                .is_some_and(|p| p.fighters[w.by].ghost.is_some()),
                            hidden: (!sees(s, soul.id, w.by)).then(|| s.self_of(w.by).at),
                        });
                    }
                    drop(lead);
                    soul.sheet.met.entry(by.clone()).or_default().words += 1;
                    gate.record(who, entry(kind).by(by));
                }
            }
            for (by, _) in invitations.iter().filter(|i| i.1 == soul.id && !led) {
                let text = format!("{} invites you into their party", name(*by));
                gate.record(who, Happening::new(Kind::SpokenTo, text).by(name(*by)));
            }
            for h in soul.tale.tick(s, soul.id, &name) {
                if h.kind == Kind::Hurt
                    && h.wakes
                    && let Some(by) = h.by.as_ref().filter(|by| names.contains(by))
                {
                    soul.sheet.met.entry(by.clone()).or_default().fights += 1;
                }
                gate.record(who, h);
            }
            let own = play.filter(|_| !led);
            for told in own.iter().flat_map(|p| &p.fighters[soul.id].events) {
                let crate::sim::Event::Made { item, skill, .. } = told else {
                    continue;
                };
                let item = &crate::sim::items::ITEMS[usize::from(*item)];
                if soul.sheet.made.insert(item.id.into()) {
                    let text = format!("You made something for the first time: {}", item.name);
                    let detail = json!({ "item": item.id, "skill": spots::word(*skill) });
                    gate.record(who, Happening::new(Kind::Learned, text).detail(detail));
                }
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
            let me = s.self_of(soul.id);
            if !led && (s.tick + i as u32).is_multiple_of(30) {
                soul.spot.keep(me.at, s.tick);
                let near =
                    (0..names.len()).filter(|&j| meets(s, soul.id, j) && !names[j].is_empty());
                for j in near {
                    let met = soul.sheet.met.entry(names[j].clone()).or_default();
                    if met.first == 0 {
                        met.first = ms;
                    }
                    met.last = ms;
                }
            }
            if (s.tick + i as u32 * KEEP / count).is_multiple_of(KEEP) {
                soul.urgent = true;
            }
        }
        self.urgent |= s.tick.is_multiple_of(KEEP);
        let mut souls = std::mem::take(&mut self.souls);
        let (mut world, mut last) = (self.urgent, self.saved);
        if let Some(paper) = &self.paper {
            let send = |soul: Option<&mut Soul>| {
                let next = match soul {
                    Some(soul) => Paper::Sheet(Box::new(soul.keep(self.now(), &self.bots.bonds))),
                    None => self.moment(server),
                };
                paper.try_send(next).is_ok()
            };
            hand_over(&mut world, &mut souls, &mut last, |s| &mut s.urgent, send);
            if s.tick.is_multiple_of(KEEP) {
                for sheet in &mut self.windows {
                    let friends = self.bots.bonds.friends.get(&sheet.name);
                    if let Some(friends) = friends.filter(|f| **f != sheet.friends) {
                        let mut changed = sheet.clone();
                        changed.friends.clone_from(friends);
                        if paper.try_send(Paper::Sheet(Box::new(changed))).is_err() {
                            break;
                        }
                        sheet.friends.clone_from(friends);
                    }
                }
            }
        }
        (self.souls, self.urgent, self.saved) = (souls, world, last);
        self.goods.tick(server);
        if self.tick.is_multiple_of(60) {
            let (actors, play) = server.field();
            for soul in self.souls.iter_mut().filter(|o| o.sheet.planted) {
                let most = play.most_health(soul.id);
                soul.calm.heal(&mut actors[soul.id].hp, most);
            }
        }
        if self.tick.is_multiple_of(folk::RESTOCK) {
            let play = server.field().1;
            for soul in self.souls.iter().filter(|o| o.sheet.planted) {
                if let Some(folk) = folk::find(&soul.sheet.name) {
                    folk.deliver(&mut play.fighters[soul.id]);
                }
            }
        }
    }
    /// The world file as it is now.
    fn moment(&self, server: &Server) -> Paper {
        let ground = Ground {
            clock: self.now(),
            parties: self.bots.bonds.parties.clone(),
            friends: (self.bots.bonds.friends.get(&self.ground.player).cloned())
                .unwrap_or_default(),
            ..self.ground.clone()
        };
        Paper::Ground(Box::new((
            ground,
            server.snapshot().clone(),
            self.goods.ages.clone(),
            self.strange.clone(),
        )))
    }

    /// Close the port and write everything down. Without this, the last moment that was kept
    /// stays, as after a crash.
    pub fn close(self, server: &Server) {
        if let Err(e) = self.try_close(server) {
            super::complain!("The world could not be saved: {e}");
        }
    }
    pub fn try_close(mut self, server: &Server) -> io::Result<()> {
        let ground = self.moment(server);
        self.shut(Some(ground))
    }
    fn shut(&mut self, ground: Option<Paper>) -> io::Result<()> {
        let Some(gate) = self.gate.take() else {
            return Ok(());
        };
        gate.close();
        let now = self.now();
        let paper = self.paper.take().unwrap();
        let _ = paper.send(Paper::Flush);
        if let Some(ground) = ground {
            let _ = paper.send(ground);
        }
        for soul in &mut self.souls {
            let sheet = soul.keep(now, &self.bots.bonds);
            if paper.send(Paper::Sheet(Box::new(sheet))).is_err() {
                break;
            }
        }
        for mut sheet in std::mem::take(&mut self.windows) {
            if let Some(friends) = self.bots.bonds.friends.get(&sheet.name) {
                sheet.friends.clone_from(friends);
            }
            if paper.send(Paper::Sheet(Box::new(sheet))).is_err() {
                break;
            }
        }
        drop(paper);
        self.scribe
            .take()
            .unwrap()
            .join()
            .map_err(|_| io::Error::other("the scribe stopped"))?
    }
}
impl Drop for World {
    fn drop(&mut self) {
        if let Err(e) = self.shut(None) {
            super::complain!("The world could not be saved: {e}");
        }
    }
}
fn no_version(n: u32) -> Refusal {
    Refusal::NotFound(match n {
        0 => "There is no script yet".into(),
        n => format!("There is no version {n}. The last 50 are kept"),
    })
}
/// Whether somebody has reached a new level in this tick.
fn risen(server: &Server) -> bool {
    let play: Option<&Play> = server.snapshot().play.as_ref();
    let level = |e: &Event| matches!(e, Event::Level(..));
    play.is_some_and(|p| p.fighters.iter().any(|f| f.events.iter().any(level)))
}
/// Whether a text has the name in it.
fn named(text: &str, who: &str) -> bool {
    (text.split(|c: char| !c.is_ascii_alphanumeric() && c != '-'))
        .any(|word| word.eq_ignore_ascii_case(who))
}
/// The place of whoever plays among all.
fn seat(s: &Snapshot, player: &str) -> Option<usize> {
    s.play
        .as_ref()?
        .fighters
        .iter()
        .position(|f| f.name == player)
}
/// Whom whoever plays talks with after this text, which woke `woken`.
fn partner(
    w: &Spoken,
    woken: &[usize],
    player: &str,
    now: Option<(usize, u32)>,
    s: &Snapshot,
) -> Option<(usize, u32)> {
    let me = seat(s, player)?;
    let now = now.filter(|(_, tick)| s.tick - tick < TALKS);
    if w.party {
        return now;
    }
    if w.by == me {
        return woken.first().map(|id| (*id, s.tick)).or(now);
    }
    let answers = match now {
        Some((id, _)) => id == w.by,
        None => named(&w.text, player),
    };
    if answers && w.heard.contains(&me) {
        return Some((w.by, s.tick));
    }
    now
}
/// Whose authors a text wakes, of these: whoever is named, or the only one who hears it. One to
/// the party has to name somebody or ask, see `World::after`. The player always gets an answer: from whoever they talk with,
/// else from the nearest one.
fn answers(
    w: &Spoken,
    people: &[(usize, String)],
    folk: &[usize],
    player: &str,
    partner: Option<(usize, u32)>,
    s: &Snapshot,
) -> Vec<usize> {
    // A greeting at a stall must not cost a turn. Whoever asked one of them is woken by the answer.
    if w.signal || folk.contains(&w.by) {
        return vec![];
    }
    let hears = |p: &&(usize, String)| w.heard.contains(&p.0);
    let all: Vec<_> = people.iter().filter(hears).collect();
    let called: Vec<_> = (all.iter())
        .filter(|p| named(&w.text, &p.1))
        .map(|p| p.0)
        .collect();
    if !called.is_empty() {
        return called;
    }
    if seat(s, player) == Some(w.by) {
        let talks = |(id, tick): &(usize, u32)| {
            !w.party && s.tick - tick < TALKS && all.iter().any(|p| p.0 == *id)
        };
        if let Some((id, _)) = partner.filter(talks) {
            return vec![id];
        }
        let far = |id: usize| s.self_of(id).at.distance(s.self_of(w.by).at);
        let nearest = all.iter().min_by(|a, b| far(a.0).total_cmp(&far(b.0)));
        return nearest.map(|p| p.0).into_iter().collect();
    }
    // Two who talk beside a stall are still among themselves.
    let mut heard: Vec<_> = (w.heard.iter().copied())
        .filter(|i| !folk.contains(i))
        .collect();
    if heard.is_empty() {
        heard.clone_from(&w.heard);
    }
    match heard[..] {
        [only] if !w.party => vec![only],
        _ => vec![],
    }
}

const INDOORS: &str = "You are inside a house. You see out, but nobody outside sees you, your party neither. They hear what you say near";
const OUTDOORS: &str = "You are outside. Whoever is in a house sees you, and you do not see them";

/// Keep the nearest spots, but of every kind only some. Gives how many went.
fn few(spots: &mut Vec<spots::Spot>) -> usize {
    let all = spots.len();
    let mut alike: HashMap<&str, usize> = HashMap::new();
    spots.retain(|s| {
        let n = alike.entry(s.kind.0.slug()).or_default();
        *n += 1;
        *n <= SPOTS_ALIKE
    });
    spots.truncate(SPOTS_SEEN);
    all - spots.len()
}

impl Soul {
    fn look(&self, mut view: crate::bots::View, s: &Snapshot, race: Option<&Standing>) -> Value {
        let (me, inside) = (view.me.at, view.me.indoors);
        view.me.talking = (self.lead.lock().talk.as_ref())
            .filter(|t| s.tick as f32 * DT < t.until)
            .map(|t| t.name.clone());
        (view.items).sort_by(|a, b| a.at.distance(me).total_cmp(&b.at.distance(me)));
        let more = view.items.len().saturating_sub(ITEMS_SEEN);
        view.items.truncate(ITEMS_SEEN);
        let more_spots = few(&mut view.spots);
        view.stations.retain(|s| s.distance < NEAR);
        let mut look = shelves::tidy(serde_json::to_value(view).unwrap_or_default());
        let Some(all) = look.as_object_mut() else {
            return look;
        };
        all.remove("events");
        let things = all.get_mut("items").and_then(Value::as_array_mut);
        for thing in things.into_iter().flatten() {
            thing["name"] = shelves::name_of(thing["id"].as_str().unwrap_or_default()).into();
        }
        all.insert("same_place_for".into(), json!(self.spot.seconds(s.tick)));
        let lift = f64::from(s.self_of(self.id).lift);
        all["me"]["height"] = shelves::tidy(json!(lift));
        if let Some(skills) = all["me"]["skills"].as_object_mut() {
            // Every author pays for fifteen lines of nothing.
            skills.retain(|_, g| g["level"] != 1 || g["share"] != 0.);
        }
        all.insert("more_spots".into(), json!(more_spots));
        // The author sees the belt.
        if let Some(me) = all["me"].as_object_mut() {
            me.remove("tools");
            // In words, and always: nobody took notice of a mere `true`, or knew what none means.
            let said = if inside { INDOORS } else { OUTDOORS };
            me.insert("indoors".into(), said.into());
        }
        if let Some(race) = race {
            all.insert("race".into(), race.brief(&self.sheet.name));
        }
        let (from, to) = (WORLD.low, WORLD.high);
        let near = places::near(me, NEAR).map(places::Spot::brief);
        all.insert("places".into(), near.collect());
        all.insert(
            "land".into(),
            json!({ "from": { "x": from.x, "y": from.y }, "to": { "x": to.x, "y": to.y } }),
        );
        let lead = self.lead.lock();
        let version = lead.mind.version();
        let failures: Vec<_> = (lead.mind.failures())
            .filter(|f| f.version == version)
            .map(|f| json!({ "line": f.line.unwrap_or(0), "message": f.message, "count": f.count }))
            .collect();
        let spent: Vec<_> = (lead.mind.spent().into_iter())
            .map(|s| json!({ "line": s.line, "seconds": s.seconds.round() as u32, "code": s.code }))
            .collect();
        let lines: Vec<_> = lead.mind.lines().map(|l| &l.text).collect();
        let doing = if lead.guard { "guarding" } else { "running" };
        all.insert("more_items".into(), json!(more));
        all.insert("name".into(), json!(self.sheet.name));
        all.insert(
            "script".into(),
            json!({
                "version": version,
                "doing": doing,
                "spent": spent,
                "failures": failures[failures.len().saturating_sub(5)..],
                "printed": lines[lines.len().saturating_sub(5)..],
            }),
        );
        look
    }
    /// All that the game itself knows. The scribe adds what the gate keeps.
    fn keep(&mut self, now: f64, bonds: &Bonds) -> Sheet {
        let mut lead = self.lead.lock();
        Sheet {
            script: Some(lead.mind.save(now)),
            friends: (bonds.friends.get(&self.sheet.name).cloned()).unwrap_or_default(),
            ..self.sheet.clone()
        }
    }
}
fn fill(sheet: &mut Sheet, history: &Memory, kept: &Keepsakes) {
    sheet.diary = history.export(&sheet.name);
    sheet.kept = kept.export(&sheet.name);
}
fn write(
    papers: mpsc::Receiver<Paper>,
    folder: &Folder,
    history: &Memory,
    kept: &Keepsakes,
) -> io::Result<()> {
    let mut result = Ok(());
    for paper in papers {
        let done = match paper {
            Paper::Flush => {
                result = Ok(());
                continue;
            }
            Paper::Ground(snapshot) => {
                let (mut ground, snapshot, ages, strange) = *snapshot;
                ground.moment = Some(Moment::of(&snapshot, &ages, &strange));
                folder.save_ground(&ground)
            }
            Paper::Sheet(mut sheet) => {
                if !sheet.window {
                    fill(&mut sheet, history, kept);
                }
                folder.save_owned(*sheet)
            }
        };
        if let Err(e) = &done
            && result.is_ok()
        {
            super::complain!("The world cannot be saved now: {e}");
        }
        result = result.and(done);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::Sort;
    use std::collections::VecDeque;

    #[test]
    fn only_leaving_the_place_counts() {
        let mut spot = Spot::default();
        assert_eq!(spot.seconds(500), 0);
        for t in 0..=20 {
            spot.keep(Vec2::new((t % 9) as f32, 0.), 60 * t);
        }
        assert_eq!(spot.seconds(1230), 20);
        spot.keep(Vec2::new(11., 0.), 1260);
        assert_eq!((spot.seconds(1260), spot.seconds(1500)), (0, 4));
    }
    /// The disk takes so many ticks for each file. All that is due reaches it in time, and nobody
    /// is left out if it takes longer than a round of all.
    #[test]
    fn everything_is_saved_in_time_however_many_there_are_and_however_slow_the_disk() {
        for (count, cost) in [
            (0, 0.),
            (1, 0.),
            (15, 0.),
            (600, 0.3),
            (601, 0.3),
            (1000, 0.3),
            (1000, 0.78),
            (1000, 1.4),
        ] {
            let mut world = false;
            let behind = WAITING as f32 * cost + 10.;
            let round = KEEP as f32 + behind;
            let all = (count + 5) as f32 * cost;
            // Whoever is not yet due when their turn comes waits for the next one.
            let turn = round + if all > KEEP as f32 { all } else { 0. };
            // Whether it is due, and its number.
            let mut souls: Vec<_> = (0..count).map(|i| (false, i)).collect();
            let (mut last, mut queue, mut busy) = (0, VecDeque::new(), 0.);
            // When each was written, the world behind all others.
            let mut saved = vec![0; count + 1];
            for t in 1..KEEP * 12 {
                world |= t.is_multiple_of(KEEP);
                for (i, soul) in souls.iter_mut().enumerate() {
                    soul.0 |= (t + (i as u32 * KEEP) / count as u32).is_multiple_of(KEEP);
                }
                busy = f32::max(busy - 1., 0.);
                while busy < 1.
                    && let Some(i) = queue.pop_front()
                {
                    saved[i] = t;
                    busy += cost;
                }
                let send = |soul: Option<&mut (bool, usize)>| {
                    let room = queue.len() < WAITING;
                    if room {
                        queue.push_back(soul.map_or(count, |s| s.1));
                    }
                    room
                };
                hand_over(&mut world, &mut souls, &mut last, |s| &mut s.0, send);
                for (i, s) in saved.iter().enumerate() {
                    let most = if i == count { round } else { turn };
                    let late = t - s;
                    assert!(
                        late as f32 <= most,
                        "{i} of {count} at {cost}: {late} ticks"
                    );
                }
            }
        }
    }
    #[test]
    fn a_look_has_the_nearest_spots_of_many_kinds() {
        let spot = |(i, sort): (usize, &Sort)| {
            let spot = json!({ "kind": sort.slug(), "at": { "x": 0., "y": 0. }, "distance": i,
                "radius": 0.5, "ripe": true, "skill": "mining", "level": 1, "tool": null, "can": true });
            serde_json::from_value::<spots::Spot>(spot).unwrap()
        };
        let trees = [Sort::Tree; 9];
        let mut spots: Vec<_> = (trees.iter().chain(&Sort::ALL))
            .enumerate()
            .map(spot)
            .collect();
        let all = spots.len();
        assert_eq!(few(&mut spots), all - SPOTS_SEEN);
        assert_eq!(spots.len(), SPOTS_SEEN);
        let trees = spots.iter().filter(|s| s.kind.0 == Sort::Tree);
        assert_eq!(trees.map(|s| s.distance).collect::<Vec<_>>(), [0., 1., 2.]);
    }
}
