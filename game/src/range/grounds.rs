use super::*;
use crate::{
    keys::{Act, CASTS, ELEMENTS, LEADS, Now, Press, Table, WALK},
    ui::{
        LOG_TIME, Lie, REACH, RING_KEYS, demo,
        layout::{self, Case, Menu, Plan, SCREENS, Screen, Spot, View},
        page::Page,
        state,
        station::{self, Counter},
    },
};
use bellward_effects::sim::items::ItemIndex;
use bellward_effects::sim::{
    Action,
    Action::*,
    BENCHES, Beast, DT, Deed, Event, Gear, MAX_STACK, Make,
    Natural::*,
    Numbers, Pad, Refusal, Server, Skill, Snapshot, Spell,
    Spell::*,
    WORLD,
    beasts::{Button, Place},
    bell,
    items::{
        self, BLINK_RING, ITEMS, Kind, MAIN, OFF, Pick as Choice, RINGS, RUNE_PILE, RUNES, Shelf,
        Slot, book_limit, element,
    },
    mounts::{self, Order as MountOrder},
    rules::BLINK_TICKS,
    teleport::{self, CIRCLES},
    trade,
};
use bellward_effects::{
    bots::{
        Bots, bonds,
        way::{Walk, pointed},
    },
    link::{World, race::Standing},
};
use bevy::input::keyboard::KeyboardInput;
use serde_json::Value;
use std::{
    io::{ErrorKind::NotFound, Write},
    path::{Path, PathBuf},
    sync::Mutex,
};

/// The last one only stands for planted people.
pub const HUMANS: [&str; 7] = [
    "Reed Cutter",
    "Potter",
    "Drover",
    "Ferryman",
    "Ratcatcher",
    "Hearth Tender",
    "Goblin Smith",
];
pub const DRILLS: [&str; 10] = [
    "Rest", "Beam", "Orb", "Wind", "Guard", "Inferno", "Sword", "Ice", "Fire", "Heal",
];
pub fn label(action: Action) -> &'static str {
    match action {
        Sword => "Sword",
        Knife => "Knife",
        Axe => "Axe",
        Pick => "Pick",
        Punch => "Punch",
        Staff => "Staff",
        Wand => "Wand",
        Bow => "Bow",
        Block => "Block",
        Natural(with) => match with {
            Butt => "Butt",
            Kick => "Kick",
            Bite => "Bite",
            Peck => "Peck",
            Tail => "Tail",
            Slam => "Slam",
            Web => "Web",
            Spit => "Spit",
            Pincers => "Pincers",
            Talons => "Silent dive",
            Paw => "Swipe",
            Roar => "Roar",
            Sting => "Sting",
            Stab => "Stab",
            Club => "Club",
            Claw => "Claw",
            Grab => "Grab",
            ColdTouch => "Cold touch",
            Drink => "Drink",
            FireBurst => "Fire burst",
            ThrownKnife => "Thrown knife",
            Boulder => "Boulder",
            FireDart => "Fire dart",
            Wail => "Wail",
        },
        Cast(spell) => match spell {
            Beam => "Beam",
            Orb => "Orb",
            Nova => "Nova",
            Fire => "Fire",
            Breath => "Breath",
            Spark => "Bolt",
            Inferno => "Inferno",
            Chain => "Chain",
            Strike => "Strike",
            Burst => "Burst",
            Shield => "Guard",
            Wall => "Wall",
            Dome => "Dome",
            Link => "Heal",
            Revive => "Revive",
            Mend => "Mend",
            Push => "Push",
            Vortex => "Vortex",
            Gust => "Gust",
            Ice => "Ice",
            Lance => "Lance",
            Flash => "Frost",
        },
    }
}
pub const BASES: [&str; 7] = ["Arcane", "Fire", "Storm", "Ward", "Life", "Wind", "Ice"];
pub const FORMS: [[Spell; 3]; BASES.len()] = [
    [Beam, Orb, Nova],
    [Fire, Spark, Inferno],
    [Chain, Burst, Strike],
    [Shield, Wall, Dome],
    [Link, Mend, Revive],
    [Push, Gust, Vortex],
    [Ice, Flash, Lance],
];
pub fn forms(base: usize, gear: &Gear) -> [Spell; 3] {
    let mut forms = FORMS[base];
    if forms[2] == Inferno && gear.page_for(Breath).is_some() {
        forms[2] = Breath;
    }
    forms
}
const DEFAULT: [usize; 5] = [0, 1, 6, 4, 5];
/// Seconds the line of keys stays after the start.
const TIP: f32 = 30.;

/// What the log says when something is refused.
pub fn reason(why: Refusal) -> String {
    match why {
        Refusal::Runes(e) => format!("Not enough {} runes", BASES[e].to_lowercase()),
        Refusal::Page(s) => format!("No {} page in the book you hold", label(Cast(s))),
        Refusal::Guard => {
            let again = Numbers::default().stamina.again;
            format!("Your guard is broken. It needs {again} stamina")
        }
        Refusal::Tired => "Not enough stamina".into(),
        Refusal::PackFull => "Your pack is full".into(),
        Refusal::BookFull => "No room in that book".into(),
        Refusal::Bell(why) => why.text().into(),
        Refusal::Share => "Leave some for those who come after you".into(),
        Refusal::SelfCast(e) => format!("{} does nothing on yourself", BASES[e]),
        Refusal::Needless(4) => "Your health is already full".into(),
        Refusal::Needless(_) => "You are dry and warm".into(),
        Refusal::Tool(sort) => {
            let tool = Numbers::default().work(sort).tool.unwrap_or(0);
            format!(
                "{} needs {}, on your belt or in your hand",
                sort.name(),
                bellward_effects::bots::spots::a_tool(tool)
            )
        }
        Refusal::Level(sort) => {
            let n = Numbers::default();
            let work = n.work(sort);
            format!("{} needs {} {}", sort.name(), work.skill.name(), work.level)
        }
        Refusal::Full => "Your last meal is at least as strong".into(),
        Refusal::Rod => "Hold a Fishing rod to fish here".into(),
        Refusal::Lacks(why) => large(&why.words(&Numbers::default())),
        Refusal::Nowhere(to) => match to {
            Place::Ground => "There is no place to land here",
            Place::Air => "You can only take off under the open sky",
            Place::Thread => "There is nothing here to climb",
            Place::Under => "The water is not deep enough to dive",
            Place::Sand => "You need dry, open ground to dig",
        }
        .into(),
        Refusal::Teleport(to, why) => large(&why.words(to)),
        Refusal::Clings(item) => {
            let name = ITEMS[usize::from(item)].name;
            format!("The {name} stays with you")
        }
        Refusal::Possess(why) => large(&why.words("Possession tablet")),
        Refusal::Wisp(why) => large(&why.words("Wisp lantern")),
    }
}
/// What the log calls a body.
pub fn title(s: &Snapshot, id: usize) -> String {
    let f = &s.play.as_ref().unwrap().fighters[id];
    let animal = f.beast.as_ref().map(|b| format!("the {}", b.kind.name()));
    animal.unwrap_or_else(|| bonds::name(s, id))
}
/// The same with a capital letter.
fn large(text: &str) -> String {
    text[..1].to_uppercase() + &text[1..]
}
/// What the log says about a piece of work.
fn found(item: Option<ItemIndex>, count: u8, skill: Skill, gain: u16) -> String {
    let what = match item.map(|i| ITEMS[usize::from(i)].name) {
        None => "Nothing in it".into(),
        Some(name) if count > 1 => format!("{count} {name}"),
        Some(name) => name.to_string(),
    };
    format!("{what}, +{gain} {}", skill.name())
}

fn valid(slots: &[usize; 5]) -> bool {
    slots
        .iter()
        .enumerate()
        .all(|(i, b)| *b < BASES.len() && !slots[..i].contains(b))
}

/// Where the settings were before they had a file of their own. `cargo clean` deletes it.
const OLD: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/target/grounds-bases.json");
/// `$XDG_CONFIG_HOME/bellward/settings.json`, or the same below `~/.config`.
pub fn settings_path(set: impl Fn(&str) -> Option<std::ffi::OsString>) -> Option<PathBuf> {
    let folder = |name| set(name).map(PathBuf::from).filter(|f| f.is_absolute());
    let config = folder("XDG_CONFIG_HOME").or_else(|| Some(folder("HOME")?.join(".config")));
    Some(config?.join("bellward/settings.json"))
}
/// What the user has chosen, as it is in the file.
#[derive(Clone, Debug, PartialEq)]
struct Settings {
    slots: [usize; 5],
    turning: bool,
    roofless: bool,
    dark_wisp: bool,
    keys: Table,
}
impl Settings {
    /// What is missing or unknown stays as at the start.
    fn read(all: &Value) -> Self {
        let base = |name: &Value| BASES.iter().position(|b| name.as_str() == Some(*b));
        let slots = all["elements"].as_array();
        let slots = slots.and_then(|s| s.iter().map(base).collect::<Option<Vec<_>>>());
        let slots = slots.and_then(|s| s.try_into().ok());
        Self::new(all, slots, Table::read(&all["keys"]))
    }
    /// The old file: a bare list of elements, or that list under `keys`.
    fn read_old(data: &[u8]) -> Self {
        let all: Value = serde_json::from_slice(data).unwrap_or_default();
        let slots = all.get("keys").unwrap_or(&all).clone();
        Self::new(&all, serde_json::from_value(slots).ok(), default())
    }
    fn new(all: &Value, slots: Option<[usize; 5]>, keys: Table) -> Self {
        let on = |name: &str| all[name].as_bool().unwrap_or(false);
        Self {
            slots: slots.filter(valid).unwrap_or(DEFAULT),
            turning: on("map_turns"),
            roofless: on("roofs_off"),
            dark_wisp: on("dark_wisp"),
            keys,
        }
    }
    fn write(&self) -> Value {
        serde_json::json!({
            "elements": self.slots.map(|base| BASES[base]),
            "map_turns": self.turning,
            "roofs_off": self.roofless,
            "dark_wisp": self.dark_wisp,
            "keys": self.keys.write(),
        })
    }
    /// Puts into a file what is not the same as in `old`, and leaves the rest of it alone.
    fn merge(&self, old: &Self, file: &mut Value) {
        let (was, is) = (old.write(), self.write());
        for name in ["elements", "map_turns", "roofs_off", "dark_wisp"] {
            if was[name] != is[name] {
                file[name] = is[name].clone();
            }
        }
        let keys = Table::read(&file["keys"]).changed(&old.keys, &self.keys);
        keys.write_to(&mut file["keys"]);
    }
}
/// What a settings file says, or what is wrong with it.
pub fn parse(data: &[u8]) -> Result<Value, String> {
    let blank = data.trim_ascii().is_empty();
    match serde_json::from_slice(if blank { b"{}" } else { data }) {
        Ok(all @ Value::Object(_)) => Ok(all),
        Ok(_) => Err("there are no names in it".into()),
        Err(e) => Err(e.to_string()),
    }
}
/// Write a file in one step. After a crash it is the old or the new one, and never a part.
pub fn replace(path: &Path, data: &[u8]) -> std::io::Result<()> {
    std::fs::create_dir_all(path.parent().unwrap_or(path))?;
    // A link stays a link.
    let path = path.canonicalize().unwrap_or(path.into());
    let part = path.with_extension(format!("{}.part", std::process::id()));
    let write = || {
        let mut file = std::fs::File::create(&part)?;
        file.write_all(data)?;
        file.sync_all()?;
        std::fs::rename(&part, &path)
    };
    write().inspect_err(|_| drop(std::fs::remove_file(&part)))
}

/// What a capture draws over the world.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Overlay {
    Clean,
    Hits,
    Full,
}
impl Overlay {
    pub fn parse(name: Option<&str>) -> Self {
        match name {
            Some("hits") => Self::Hits,
            Some("hud") => Self::Full,
            _ => Self::Clean,
        }
    }
}

/// Something pressed on the panel. It moves once the mouse does.
#[derive(Clone, Copy, Debug)]
pub struct Drag {
    pub from: Spot,
    pub item: ItemIndex,
    start: Vec2,
    pub moved: bool,
}
/// Page units the mouse moves before a press becomes a drag.
const DRAG_START: f32 = 5.;
/// Seconds "No page" stays red after a refusal.
const DENIED: f32 = 0.9;

#[derive(Clone, Copy)]
struct CastPress {
    input: usize,
    held: bool,
    action: Action,
    element: Option<usize>,
    stack: u8,
    seq: u64,
}

#[derive(Resource)]
pub struct Session {
    pub slots: [usize; 5],
    pub queued: Option<usize>,
    /// Runes stacked on the queued element, 1 to 3.
    pub stack: u8,
    /// Runes spent on the cast in progress.
    pub power: u8,
    /// Runes of a cast on oneself.
    stack_used: u8,
    pub active: Option<(usize, Action)>,
    /// A second button can arrive before the world confirms a roll interrupted the first.
    active_since: u64,
    following: Option<CastPress>,
    /// The open tab of the side panel.
    pub screen: Option<Screen>,
    /// The part of the UI under the mouse. It takes the mouse from the world.
    pub hover: Option<Spot>,
    /// The right-click list.
    pub menu: Option<Menu>,
    lasso: Option<usize>,
    /// The open book or bag: its place in the pack and its item.
    pub open: Option<(usize, ItemIndex)>,
    /// The station whose panel is open, as a place in `BENCHES`, and what is picked on it.
    pub bench: Option<usize>,
    pub counter: Counter,
    /// A capture shows where the mouse is.
    pub pointer: bool,
    /// What the mouse holds on the panel.
    pub drag: Option<Drag>,
    /// Space found no page: the key, the level, and how long ago.
    pub denied: Option<(usize, u8, f32)>,
    /// The element key being changed on the elements tab.
    pub slot: usize,
    /// Zoom step of the map.
    pub zoom: usize,
    /// The map turns with the camera. Otherwise north is up.
    pub turning: bool,
    /// Whether all buildings are always drawn without their roofs and upper storeys.
    pub roofless: bool,
    pub dark_wisp: bool,
    pub keys: Table,
    /// The settings are kept here, and this is what was last read from there or written to it.
    /// Tests and captures have no file.
    file: Option<(PathBuf, Settings)>,
    /// The cell of the tab Keys that waits for a key.
    pub asks: Option<(Act, usize)>,
    /// Keys and buttons that do nothing until they are let go.
    pub off: Vec<Press>,
    /// Shows the test world for timing on the map.
    pub large: bool,
    pub paused: bool,
    /// The window has lost the keyboard. The world goes on, and the player stands still.
    pub away: bool,
    /// What happened, with the age of each line in seconds.
    pub log: Vec<(String, f32)>,
    /// Seconds left for the line of keys at the top.
    pub tip: f32,
    pub human: usize,
    pub drill: usize,
    /// The small field of the rule tests and capture scenes, instead of the world.
    pub field: bool,
    /// Of the small field and the matches of bots on it.
    pub seed: u32,
    pub hud: bool,
    pub damage_only: bool,
    /// A capture script steps the world and the UI at a fixed rate.
    pub scripted: bool,
    elapsed: f32,
    /// The tick before the newest one, to draw the way between them.
    before: Option<Snapshot>,
    /// The direction key pressed last on each axis.
    latest: [i32; 2],
    pad: Pad,
    tap: Option<Action>,
    /// The newest key for a mob that the player leads, and whether it is still down.
    lead: Option<(Act, Button, bool)>,
    /// Inputs that must be let go before they act again.
    wait: [bool; 3],
    /// Age of the last item notice that went into the log.
    noted: Option<u32>,
    drill_start: u32,
    /// Bots against each other and the player, if the start asked for them.
    pub sides: Option<crate::bouts::Sides>,
    /// The animal that the player is, if the start asked for one.
    pub animal: Option<Beast>,
    pub bots: Bots,
    /// A saved world. It goes on through everything that sets the grounds back.
    pub world: Option<World>,
    pub remote: Option<bellward_effects::net::Remote>,
    pub disconnected: Option<String>,
    /// What the player types and hears.
    pub chat: crate::chat::Chat,
    pub trade: Option<crate::ui::trade::Panel>,
    /// The chest that is open.
    pub store: Option<crate::ui::chest::Window>,
    /// The window at a shopkeeper.
    pub shop: Option<crate::ui::shop::Window>,
    /// The window at the table of the Oath Ring.
    pub stake: Option<crate::ui::stake::Window>,
    /// Of a capture scene, which has no saved world.
    pub race: Option<Standing>,
    /// Seconds that P has been held over nobody.
    pub leaving: Option<f32>,
    /// The walk to the cursor, and whether its key is down.
    pub walk: Walk,
    pub walks: bool,
    /// The start screen and the fight that somebody picked on it.
    pub launcher: Option<crate::launcher::Launcher>,
}
impl Default for Session {
    fn default() -> Self {
        Self {
            slots: DEFAULT,
            queued: None,
            stack: 1,
            power: 1,
            stack_used: 1,
            active: None,
            active_since: 0,
            following: None,
            screen: None,
            hover: None,
            menu: None,
            lasso: None,
            open: None,
            bench: None,
            counter: default(),
            pointer: false,
            drag: None,
            denied: None,
            slot: 0,
            zoom: 1,
            turning: false,
            roofless: false,
            dark_wisp: false,
            keys: default(),
            file: None,
            asks: None,
            off: vec![],
            large: false,
            paused: false,
            away: false,
            log: vec![],
            tip: TIP,
            human: 0,
            drill: 0,
            field: cfg!(test),
            seed: 35,
            hud: true,
            damage_only: false,
            scripted: false,
            elapsed: 0.,
            before: None,
            latest: [0; 2],
            pad: default(),
            tap: None,
            lead: None,
            wait: [false; 3],
            noted: None,
            drill_start: 0,
            sides: None,
            animal: None,
            bots: default(),
            world: None,
            remote: None,
            disconnected: None,
            chat: default(),
            trade: None,
            store: None,
            shop: None,
            stake: None,
            race: None,
            leaving: None,
            walk: default(),
            walks: false,
            launcher: None,
        }
    }
}
/// Where the cursor is on a place at this height.
fn seen_at(g: &Range, at: Vec2, height: f32) -> Vec2 {
    let cam = &g.frame.cam;
    let middle = cam.mouse(Vec2::ZERO, height);
    let part = |axis: Vec2| {
        let one = cam.mouse(axis, height) - middle;
        (at - middle).dot(one) / one.length_squared()
    };
    Vec2::new(part(Vec2::X), part(Vec2::Y))
}
/// The window plays on while the map for the way finder is made.
pub fn find_ways(game: Res<Game>, mut play: ResMut<Session>) {
    play.walk.prepare(game.0.server.snapshot());
}
pub fn start(mut game: ResMut<Game>, mut play: ResMut<Session>, capture: Option<Res<Capture>>) {
    let g = &mut game.0;
    g.scene = LIVE;
    play.reset(g);
    g.frame.cam.update(LIVE, g.server.snapshot());
    g.frame.cam.zoom = 1.;
    // Captures step the world themselves.
    g.playing = capture.is_none();
    crate::launcher::frame(&play, g);
    if let Ok(spec) = std::env::var("GROUNDS_POSE") {
        let mut parts = spec.split(',');
        let spell = parts.next().unwrap_or("");
        let ticks = parts.next().and_then(|v| v.parse().ok()).unwrap_or(25);
        g.frame.cam.zoom = parts.next().and_then(|v| v.parse().ok()).unwrap_or(1.);
        g.frame.cam.yaw = parts.next().and_then(|v| v.parse().ok()).unwrap_or(0.);
        let overlay = parts.next();
        play.hud = overlay != Some("hide");
        play.damage_only = overlay == Some("hits");
        play.human = parts
            .next()
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(0)
            .min(5);
        g.server.choose_human(play.human);
        play.tip = 0.;
        g.playing = false;
        for tick in 0..ticks {
            play.study(g, spell, tick);
        }
    }
}
/// Pages in a book, and how many fit.
fn pages(gear: &Gear, shelf: Shelf) -> Option<(&[items::Page], usize)> {
    let (all, limit) = match shelf {
        Shelf::Held => (&gear.book, gear.held_limit()),
        Shelf::Packed(i) => {
            let t = gear.pack.get(i)?;
            (&t.pages, book_limit(t.item))
        }
    };
    (limit > 0).then_some((&all[..], limit))
}
/// A two-handed item is moved from the main hand.
fn body(gear: &Gear, slot: usize) -> usize {
    if slot == OFF && gear.two_handed() {
        MAIN
    } else {
        slot
    }
}
/// The smallest zoom shows about 50 by 38 metres.
const FARTHEST: f32 = 0.395;
impl Session {
    pub fn reset(&mut self, g: &mut Range) {
        if self.launcher.is_some() {
            crate::launcher::begin(self, g);
            g.server.choose_human(self.human);
        } else if self.world.is_none() && self.remote.is_none() {
            g.server = if self.field {
                Server::grounds(self.seed)
            } else {
                Server::world()
            };
            self.bots = default();
            if let Some(sides) = self.sides {
                crate::bouts::begin(self, g, sides, true);
            }
            g.server.choose_human(self.human);
            if let Some(kind) = self.animal {
                g.server.become_beast(kind);
            }
        }
        self.pad = default();
        self.elapsed = 0.;
        self.before = None;
        g.shown = None;
        self.tap = None;
        self.lead = None;
        self.active = None;
        self.active_since = 0;
        self.following = None;
        self.queued = None;
        self.stack = 1;
        self.power = 1;
        self.drill_start = 0;
        self.menu = None;
        self.open = None;
        self.bench = None;
        self.drag = None;
        self.denied = None;
        self.asks = None;
        self.noted = None;
        self.walk.end();
    }
    pub fn overlay(&mut self, overlay: Overlay) {
        self.hud = overlay != Overlay::Clean;
        self.damage_only = overlay == Overlay::Hits;
        self.screen = None;
        self.hover = None;
        self.menu = None;
        self.zoom = 1;
        self.pointer = false;
        self.turning = false;
        self.roofless = false;
        self.dark_wisp = false;
        self.large = false;
        self.paused = false;
        self.log.clear();
        self.chat = default();
        self.trade = None;
        self.store = None;
        self.shop = None;
        self.stake = None;
        self.tip = 0.;
        self.slots = DEFAULT;
        self.keys = default();
        self.asks = None;
    }
    /// The same element again adds a rune. A different one starts over.
    pub fn queue(&mut self, slot: usize) {
        self.stack = if self.queued == Some(slot) {
            (self.stack + 1).min(MAX_STACK)
        } else {
            1
        };
        self.queued = Some(slot);
    }
    fn clear(&mut self) {
        self.queued = None;
        self.stack = 1;
    }
    /// What Left, Right or Space does now.
    fn binding(&self, input: usize, gear: &Gear) -> Option<Action> {
        match self.queued {
            Some(slot) => Some(Cast(forms(self.slots[slot], gear)[input])),
            None if input < 2 => gear.action(input),
            None => None,
        }
    }
    fn start_press(&mut self, press: CastPress) {
        self.power = if press.element.is_some() {
            press.stack
        } else {
            1
        };
        self.pad.off = press.element.is_none() && press.input == 1;
        if (self.queued, self.stack) == (press.element, press.stack) {
            self.clear();
        }
        self.tap = Some(press.action);
        self.active = press.held.then_some((press.input, press.action));
        self.active_since = press.seq;
        self.following = None;
        self.walk.stop();
    }
    fn cast_press(&mut self, i: usize, held: bool, gear: &Gear, seq: u64) {
        if let Some(action) = self.binding(i, gear) {
            let press = CastPress {
                input: i,
                held,
                action,
                element: self.queued,
                stack: self.stack,
                seq,
            };
            if self.active.is_none() {
                self.start_press(press);
            } else if seq != 0 {
                self.following = Some(press);
            }
        } else if i == 2 && self.active.is_none() {
            self.tell(&self.unqueued());
        }
    }
    fn hand_update(&mut self, ack: u64, stopped: u64, next: u64) {
        if self.active_since != 0 && self.active_since <= stopped {
            self.active = None;
            self.active_since = 0;
            if let Some(press) = self.following.take().filter(|p| p.seq > stopped) {
                self.start_press(CastPress { seq: next, ..press });
            }
        } else if self.following.is_some_and(|p| p.seq <= ack) {
            self.following = None;
        }
    }
    /// Add a line to the log. The same line again only becomes new.
    pub fn tell(&mut self, text: &str) {
        self.log.retain(|(old, _)| old != text);
        self.log.push((text.into(), 0.));
        if self.log.len() > 5 {
            self.log.remove(0);
        }
    }
    pub fn unqueued(&self) -> String {
        let keys = self.keys.several(&ELEMENTS);
        let keys = keys.map_or(String::new(), |keys| format!(": {keys}"));
        format!("Queue an element first{keys}")
    }
    pub fn ringless(&self, n: usize) -> String {
        let key = self.keys.name(RING_KEYS[n]);
        key.map_or("No ring there".into(), |key| {
            format!("No ring in slot {key}")
        })
    }
    pub fn age(&mut self, dt: f32) {
        self.tip = (self.tip - dt).max(0.);
        for (_, age) in &mut self.log {
            *age += dt;
        }
        self.log.retain(|(_, age)| *age < LOG_TIME);
        self.denied = self
            .denied
            .map(|(slot, level, age)| (slot, level, age + dt))
            .filter(|d| d.2 < DENIED);
    }
    /// Write what the simulation says about items into the log.
    pub fn listen(&mut self, g: &Range) {
        let s = g.server.snapshot();
        let f = s.controlled();
        if let Some((msg, 150)) = f.mount_note {
            self.tell(msg);
        }
        let leader = (s.you() != s.local).then(|| &s.play.as_ref().unwrap().fighters[s.local]);
        let entry = leader
            .into_iter()
            .flat_map(|leader| leader.events.iter())
            .filter(|e| matches!(e, Event::Possessed(_)));
        for &event in entry.chain(&f.events) {
            if let Event::Refused(Refusal::Page(spell)) = event {
                let slot = self.slots.iter().position(|&b| b == spell.element());
                self.denied = slot.map(|slot| (slot, self.power, 0.));
            }
            let text = match event {
                Event::Refused(why) => reason(why),
                Event::RanOut(e) => format!("You ran out of {} runes", BASES[e].to_lowercase()),
                Event::Crumbled(page) => {
                    format!("Your {} crumbles", ITEMS[usize::from(page)].name)
                }
                Event::GuardBroke => "Your guard breaks".into(),
                Event::Fewer(skill, level) => {
                    let runes = match f.most_runes(skill, &g.server.snapshot().balance()) {
                        1 => "Two",
                        _ => "Three",
                    };
                    format!("{runes} runes need {} {level}", skill.name())
                }
                Event::Level(skill, level) => format!("{} is now {level}", skill.name()),
                Event::Found {
                    item,
                    count,
                    skill,
                    gain,
                } => found(item, count, skill, gain),
                Event::Made {
                    item, count, lies, ..
                } => {
                    let name = items::several(item, count);
                    let place = if lies { ". It lies on the ground" } else { "" };
                    format!("{name} made{place}")
                }
                Event::Lost { item, lost, how } => how.words(item, lost),
                Event::NewCircle(i) => format!("You know the {} circle now", CIRCLES[i].name),
                Event::Lesson(step) => format!("Done: {}", step.text()),
                Event::Duel(turn) => turn.text().into(),
                Event::Rang { souls: 0 } => "The bell brings you down to the village".into(),
                Event::Rang { souls } => {
                    format!("The bell brings you down to the village, with {souls} soul runes")
                }
                Event::TeleportBroke(to, why) => {
                    format!("Your teleport broke: {}", why.words(to))
                }
                Event::Possessed(whom) => {
                    format!("You lead {} now", title(g.server.snapshot(), whom))
                }
                Event::Woke(end) => end.words().into(),
                Event::Teleported { to, by } => {
                    let there = CIRCLES[to].name;
                    match by
                        .filter(|_| to != teleport::island())
                        .map(|id| bonds::name(g.server.snapshot(), id))
                    {
                        Some(who) => format!("{who} took you along to the {there} circle"),
                        None if to == teleport::island() => "You are back on the island".into(),
                        None => format!("You stand in the {there} circle"),
                    }
                }
            };
            self.tell(&text);
        }
        if self.remote.is_some() {
            return;
        }
        let last = self.noted;
        self.noted = f.notice.map(|n| n.age);
        let Some(n) = f.notice.filter(|n| last.is_none_or(|age| n.age <= age)) else {
            return;
        };
        self.item_notice(f, n);
    }
    fn item_notice(
        &mut self,
        f: &bellward_effects::sim::Fighter,
        n: bellward_effects::sim::Notice,
    ) {
        let name = ITEMS[usize::from(n.item)].name;
        let ring = (0..2).find(|&i| f.gear.worn[RINGS[i]] == Some(n.item));
        let text = match (n.deed, ring) {
            (Deed::Took, Some(i)) => match self.keys.name(RING_KEYS[i]) {
                Some(key) if f.gear.blinks(i) => format!("Took {name}. {key} blinks"),
                Some(key) if f.gear.webs(i) => format!("Took {name}. {key} casts a web"),
                _ => format!("Took {name}, {}", self.keys.ring_slot(i)),
            },
            (Deed::Took, None) => format!("Took {name}"),
            (Deed::Dropped, _) => format!("Dropped {name}"),
            (Deed::Ate, _) if bellward_effects::sim::food::raw(n.item) => {
                format!("Ate raw {name}. Lost 4 health")
            }
            (Deed::Ate, _) => format!("Ate {name}. Healing halved"),
            (Deed::Drank, _) => format!("Drank {name}"),
        };
        self.tell(&text);
    }
    /// What the UI shows now, for its layout.
    pub fn view(&self, g: &Range, size: Vec2) -> View<'_> {
        let s = state(g);
        let f = s.controlled();
        let chips = crate::ui::chips(s, f);
        View {
            size,
            screen: self.screen,
            pack: f.gear.pack.len(),
            leaves: f.gear.held_limit(),
            open: self
                .opened(&f.gear)
                .map(|i| (i, book_limit(f.gear.pack[i].item))),
            bench: station::board(self, g),
            chips: (chips.len(), chips.iter().filter(|c| c.1.is_some()).count()),
            menu: self.menu.as_ref(),
            tip: self.tip > 0. && f.beast.is_none() && f.wisp.is_none() && s.you() == s.local,
            north: Lie::new(self.turning, &g.frame.cam).north(),
            animal: f.beast.is_some(),
            teams: self.standing().map_or(0, |r| r.teams.len()),
        }
    }
    /// How the race stands, if there is one.
    pub fn standing(&self) -> Option<&Standing> {
        if let Some(remote) = &self.remote {
            return remote.standing();
        }
        (self.world.as_ref()).map_or(self.race.as_ref(), World::standing)
    }
    /// Let go of everything. Inputs still down must be released before they act.
    pub fn let_go(&mut self, g: &mut Range) {
        self.pad = default();
        self.tap = None;
        self.lead = None;
        self.active = None;
        self.active_since = 0;
        self.following = None;
        self.wait = [true; 3];
        self.asks = None;
        self.menu = None;
        self.drag = None;
        self.hover = None;
        self.walk.end();
        self.walks = false;
        self.lasso = None;
        if let Some(remote) = &mut self.remote {
            remote.cancel_hand();
        } else {
            g.server.cancel_hand(g.server.snapshot().you());
        }
    }
    pub fn pause(&mut self, g: &mut Range) {
        self.let_go(g);
        g.playing = false;
        self.elapsed = 0.;
        self.paused = true;
    }
    pub fn resume(&mut self, g: &mut Range) {
        g.playing = true;
        self.paused = false;
    }
    /// Open a tab, or close the panel if that tab is open. The game goes on.
    fn toggle(&mut self, screen: Screen) {
        self.menu = None;
        self.drag = None;
        self.screen = (self.screen != Some(screen)).then_some(screen);
        self.hud = true;
        if self.screen.is_none() {
            self.leave();
        }
    }
    /// What the player wants of the station, from the next tick on.
    pub fn order(&mut self, make: Make) {
        self.pad.make = Some(make);
    }
    /// The panel closes when the player has gone.
    fn at_station(&mut self, g: &Range) {
        let Some(bench) = self.bench else { return };
        let p = &g.server.snapshot().actors[g.server.snapshot().you()];
        if p.hp <= 0. || !BENCHES[bench].within_reach(p.at, p.lift) {
            self.leave();
        }
    }
    /// Put an element on the chosen key. One that has a key trades places.
    fn assign(&mut self, base: usize) {
        let old = self.slots[self.slot];
        if let Some(other) = self.slots.iter().position(|&b| b == base) {
            self.slots[other] = old;
        }
        self.slots[self.slot] = base;
        self.clear();
        self.save();
    }
    fn settings(&self) -> Settings {
        Settings {
            slots: self.slots,
            turning: self.turning,
            roofless: self.roofless,
            dark_wisp: self.dark_wisp,
            keys: self.keys.clone(),
        }
    }
    /// Into the file goes only what this session has changed. What another one has changed since
    /// stays, and so does what this version does not know.
    fn save(&mut self) {
        let new = self.settings();
        let Some((path, old)) = &mut self.file else {
            return;
        };
        let now = std::fs::read(&*path);
        let broken = now.as_ref().is_ok_and(|data| parse(data).is_err());
        let all = match now {
            Ok(data) => match parse(&data) {
                Ok(mut all) => {
                    new.merge(old, &mut all);
                    all
                }
                Err(_) => new.write(),
            },
            Err(e) if e.kind() == NotFound => new.write(),
            // Whatever is in there must not be lost.
            Err(e) => {
                warn!("The settings in {} cannot be read: {e}", path.display());
                return;
            }
        };
        // What somebody has written by hand is worth more than a missing comma.
        let kept = path.with_extension("json.broken");
        let done = if broken {
            std::fs::copy(&*path, &kept).map(drop)
        } else {
            Ok(())
        };
        // People may want to change it by hand.
        let data = serde_json::to_vec_pretty(&all).unwrap();
        match done.and_then(|()| replace(path, &data)) {
            Ok(()) => *old = new,
            Err(e) => {
                warn!("The settings cannot be written to {}: {e}", path.display());
                return;
            }
        }
        if broken {
            self.tell("Your old settings are in settings.json.broken");
        }
    }
    /// Take the settings of the user, and keep them from now on. Only the window does this.
    pub fn load(&mut self) {
        match settings_path(|name| std::env::var_os(name)) {
            Some(path) => self.load_from(path, Path::new(OLD)),
            None => warn!("Neither XDG_CONFIG_HOME nor HOME names a folder for the settings"),
        }
    }
    fn load_from(&mut self, path: PathBuf, old: &Path) {
        let (new, before) = match std::fs::read(&path) {
            Ok(data) => match parse(&data) {
                Ok(all) => (Settings::read(&all), false),
                Err(e) => {
                    warn!("The settings in {} have a mistake: {e}", path.display());
                    self.tell("Your settings file has a mistake: all is as at the start");
                    (self.settings(), false)
                }
            },
            // The old file stays. With the new one in place nobody reads it again.
            Err(e) if e.kind() == NotFound => match std::fs::read(old) {
                Ok(data) => (Settings::read_old(&data), true),
                Err(_) => (self.settings(), false),
            },
            // Whatever is in there must not be lost, so nothing is saved.
            Err(e) => {
                warn!("The settings in {} cannot be read: {e}", path.display());
                return;
            }
        };
        (self.slots, self.turning, self.roofless) = (new.slots, new.turning, new.roofless);
        self.dark_wisp = new.dark_wisp;
        self.keys = new.keys;
        self.file = Some((path, self.settings()));
        if before {
            self.save();
        }
    }
    /// The cell of the tab Keys that waits takes the next key or button, which does nothing else.
    /// True while it has them all.
    fn answer(&mut self, keys: &ButtonInput<KeyCode>, mouse: &ButtonInput<MouseButton>) -> bool {
        let Some((act, place)) = self.asks else {
            return false;
        };
        if keys.just_pressed(KeyCode::Escape) {
            self.asks = None;
        } else if let Some(new) = crate::keys::pressed(keys, mouse) {
            self.keys.set(act, place, new);
            self.asks = None;
            self.off.push(new);
            self.save();
        }
        true
    }
    /// Place of the open book or bag. Things before it may have come and gone.
    pub fn opened(&self, gear: &Gear) -> Option<usize> {
        let (place, item) = self.open?;
        (0..gear.pack.len())
            .filter(|&i| gear.pack[i].item == item)
            .min_by_key(|i| i.abs_diff(place))
    }
    /// Item and page uses of what lies at a part of the panel.
    pub fn held_by(gear: &Gear, spot: Spot) -> Option<(ItemIndex, u8)> {
        match spot {
            Spot::Packed(i) => gear.pack.get(i).map(|t| (t.item, t.uses)),
            Spot::Worn(slot) => gear.worn[slot].map(|item| (item, 0)),
            Spot::Belt(tool) => gear.belt[tool].map(|item| (item, 0)),
            Spot::Leaf(shelf, i) => pages(gear, shelf)?.0.get(i).map(|p| (p.item, p.uses)),
            Spot::Rune(e) if gear.runes()[e] > 0 => items::index(RUNES[e]).map(|i| (i, 0)),
            _ => None,
        }
    }
    /// Put the page at a place into a book. No steps if the book is full.
    fn bind(gear: &Gear, place: usize, into: Shelf) -> Vec<Choice> {
        let room = pages(gear, into).is_some_and(|(all, limit)| all.len() < limit);
        room.then_some(Choice::Shelve { place, into })
            .into_iter()
            .collect()
    }
    /// What letting go of a dragged thing does. No steps means there is no room.
    pub fn landing(
        &self,
        gear: &Gear,
        from: Spot,
        to: Option<Spot>,
    ) -> Option<(&'static str, Vec<Choice>)> {
        let book = to.and_then(|to| match to {
            Spot::Leaf(shelf, _) | Spot::Case(Case::Book(shelf)) => Some(shelf),
            Spot::Packed(i) if gear.pack.get(i).is_some_and(|t| book_limit(t.item) > 0) => {
                Some(Shelf::Packed(i))
            }
            _ => None,
        });
        let on_body = match to {
            Some(Spot::Worn(_) | Spot::Tab(Screen::Worn) | Spot::Ring(_) | Spot::Ammo) => true,
            Some(Spot::Panel) => self.screen == Some(Screen::Worn),
            _ => false,
        };
        // The hands take a tool too, but only if they are meant.
        let belt = match to {
            Some(Spot::Belt(_) | Spot::Tab(Screen::Worn)) => true,
            Some(Spot::Panel) => on_body,
            _ => false,
        };
        let in_pack = match to {
            Some(Spot::Packed(_) | Spot::Tab(Screen::Pack) | Spot::Case(_) | Spot::Leaf(..)) => {
                true
            }
            Some(Spot::Panel) => self.screen == Some(Screen::Pack),
            _ => false,
        };
        Some(match (from, to) {
            (Spot::Packed(i), _) if gear.pack.get(i)?.info().kind == Kind::Relic => return None,
            (Spot::Packed(i), None) => ("Drop", vec![Choice::DropStack(i)]),
            (Spot::Belt(tool), None) => ("Drop", vec![Choice::DropBelt(tool)]),
            (Spot::Belt(tool), Some(_)) if in_pack => ("Pack", vec![Choice::Unhang(tool)]),
            (Spot::Worn(slot), None) => ("Drop", vec![Choice::DropWorn(body(gear, slot))]),
            (Spot::Rune(e), None) => ("Drop up to 25", vec![Choice::DropRunes(e)]),
            (Spot::Leaf(from, page), None) => ("Drop", vec![Choice::DropPage { from, page }]),
            (Spot::Packed(i), Some(to)) => {
                let info = gear.pack.get(i)?.info();
                match book {
                    Some(into) if info.kind == Kind::Page => {
                        let steps = Self::bind(gear, i, into);
                        let verb = if steps.is_empty() {
                            "No room"
                        } else {
                            "Put in"
                        };
                        (verb, steps)
                    }
                    _ if belt && items::belt_place(gear.pack[i].item).is_some() => {
                        ("Hang", vec![Choice::Hang(i)])
                    }
                    _ if on_body && info.slot != Slot::Pack => ("Wear", vec![Choice::Wear(i)]),
                    _ if to == Spot::Potion && info.kind == Kind::Potion => {
                        ("Drink", vec![Choice::Drink(gear.pack[i].item)])
                    }
                    _ => return None,
                }
            }
            (Spot::Worn(slot), Some(_)) if in_pack => {
                ("Pack", vec![Choice::Stow(body(gear, slot))])
            }
            (Spot::Leaf(from, page), Some(_)) => {
                let out = Choice::Unshelve { from, page };
                match book {
                    Some(into) if into == from => return None,
                    Some(into) => {
                        let (all, limit) = pages(gear, into)?;
                        if all.len() >= limit {
                            return Some(("No room", vec![]));
                        }
                        ("Put in", vec![Choice::Rebind { from, page, into }])
                    }
                    None if in_pack => ("Take out", vec![out]),
                    None => return None,
                }
            }
            _ => return None,
        })
    }
    /// What a left click on a thing does, if it needs no list.
    fn deed(&self, gear: &Gear, spot: Spot) -> Option<Plan> {
        Some(match spot {
            Spot::Packed(i) => {
                let thing = gear.pack.get(i)?;
                match thing.info().kind {
                    _ if bellward_effects::sim::food::edible(thing.item) => {
                        Plan::Do(vec![Choice::Drink(thing.item)])
                    }
                    Kind::Potion => Plan::Do(vec![Choice::Drink(thing.item)]),
                    Kind::Relic if thing.info().id == items::LANTERN => {
                        Plan::Do(vec![Choice::Wisp {
                            dark: self.dark_wisp,
                        }])
                    }
                    Kind::Relic if thing.info().id == items::ISLAND => {
                        Plan::Do(vec![Choice::Travel {
                            tablet: thing.item,
                            party: false,
                        }])
                    }
                    Kind::Book | Kind::Bag => Plan::Open(i),
                    Kind::Page => {
                        // The held book first, then the open one, then any.
                        let mut shelves = vec![Shelf::Held];
                        shelves.extend(self.opened(gear).map(Shelf::Packed));
                        shelves.extend((0..gear.pack.len()).map(Shelf::Packed));
                        shelves.retain(|&s| pages(gear, s).is_some());
                        let mut ways = shelves.iter().map(|&s| Self::bind(gear, i, s));
                        let way = ways.find(|w| !w.is_empty());
                        Plan::Do(way.unwrap_or(vec![Choice::Shelve {
                            place: i,
                            into: *shelves.first()?,
                        }]))
                    }
                    _ if items::belt_place(thing.item).is_some() => Plan::Do(vec![Choice::Hang(i)]),
                    _ if thing.info().slot != Slot::Pack => Plan::Do(vec![Choice::Wear(i)]),
                    _ => return None,
                }
            }
            Spot::Worn(slot) if gear.worn[slot].is_some() => {
                Plan::Do(vec![Choice::Stow(body(gear, slot))])
            }
            Spot::Belt(tool) if gear.belt[tool].is_some() => Plan::Do(vec![Choice::Unhang(tool)]),
            Spot::Leaf(from, page) => Plan::Do(vec![Choice::Unshelve { from, page }]),
            _ => return None,
        })
    }
    /// List what can be done with a thing on the panel.
    pub fn list(&mut self, g: &Range, spot: Spot, at: Vec2) {
        let f = state(g).controlled();
        let gear = &f.gear;
        self.menu = None;
        let Some((item, _)) = Self::held_by(gear, spot) else {
            return;
        };
        let name = || ITEMS[usize::from(item)].name.to_string();
        let mut deeds = vec![];
        let mut add = |verb, what: String, plan| deeds.push((verb, what, plan));
        let one = |c| Plan::Do(vec![c]);
        match spot {
            Spot::Packed(i) => {
                let thing = &gear.pack[i];
                let info = thing.info();
                if info.kind == Kind::Relic {
                    if info.id == items::LANTERN {
                        let verb = if f.wisp.is_some() { "Land" } else { "Fly" };
                        add(
                            verb,
                            name(),
                            one(Choice::Wisp {
                                dark: self.dark_wisp,
                            }),
                        );
                        let light = if self.dark_wisp { "Show" } else { "Hide" };
                        add(light, "light on the next flight".into(), Plan::WispLight);
                        self.menu = Some(Menu { at, deeds });
                    } else if info.id == items::ISLAND {
                        let back = Choice::Travel {
                            tablet: item,
                            party: false,
                        };
                        add("Teleport", "to the island".into(), one(back));
                        self.menu = Some(Menu { at, deeds });
                    } else if info.id == items::SEAL {
                        self.tell("It is bound to you");
                    } else {
                        let key = self
                            .keys
                            .name(Act::Possess)
                            .unwrap_or_else(|| "your Possess key".into());
                        self.tell(&format!("Point at a character and press {key}"));
                    }
                    return;
                }
                if bellward_effects::sim::food::edible(item) {
                    add("Eat", name(), one(Choice::Drink(item)));
                }
                if info.kind == Kind::Potion {
                    add("Drink", name(), one(Choice::Drink(item)));
                }
                let s = state(g);
                let play = s.play.as_ref().unwrap();
                if let Some(j) = play.closest_mount(&s.actors, s.you(), mounts::REACH)
                    && f.saddle.is_none()
                    && s.actors[j].hp > 0.
                {
                    let kind = s.actors[j].kind.beast().unwrap();
                    add(
                        "Pack",
                        format!("on your {}", kind.name()),
                        one(Choice::Mount(MountOrder::Load(j, i))),
                    );
                }
                if let Some(to) = teleport::of(item) {
                    let travel = |party| {
                        one(Choice::Travel {
                            tablet: item,
                            party,
                        })
                    };
                    let there = format!("to the {} circle", CIRCLES[to].name);
                    add("Teleport", there, travel(false));
                    add("Mounts", "within 2 m".into(), one(Choice::Caravan(item)));
                    if f.party > 0 {
                        add("Take", "party and mounts within 4 m".into(), travel(true));
                    }
                }
                if matches!(info.kind, Kind::Book | Kind::Bag) {
                    let verb = if self.opened(gear) == Some(i) {
                        "Close"
                    } else {
                        "Open"
                    };
                    add(verb, name(), Plan::Open(i));
                }
                let tool = items::belt_place(item).is_some();
                if tool {
                    add("Hang", name(), one(Choice::Hang(i)));
                }
                if info.slot != Slot::Pack {
                    let verb = if tool || info.kind == Kind::Book {
                        "Hold"
                    } else {
                        "Wear"
                    };
                    add(verb, name(), one(Choice::Wear(i)));
                }
                if info.kind == Kind::Page {
                    let packed = (0..gear.pack.len()).map(Shelf::Packed);
                    for shelf in std::iter::once(Shelf::Held).chain(packed) {
                        let book = match shelf {
                            Shelf::Held => gear.worn[OFF],
                            Shelf::Packed(b) => Some(gear.pack[b].item),
                        };
                        let Some(book) = book.filter(|&b| book_limit(b) > 0) else {
                            continue;
                        };
                        let into = one(Choice::Shelve {
                            place: i,
                            into: shelf,
                        });
                        add("Put in", ITEMS[usize::from(book)].name.into(), into);
                    }
                }
                match element(item) {
                    Some(e) => {
                        add("Drop 1", name(), one(Choice::DropPack(i)));
                        if thing.count > RUNE_PILE {
                            add("Drop 25", name(), one(Choice::DropRunes(e)));
                        }
                        if thing.count > 1 {
                            add("Drop all", name(), one(Choice::DropStack(i)));
                        }
                    }
                    None => {
                        add("Drop", name(), one(Choice::DropPack(i)));
                        if thing.count > 1 {
                            add("Drop all", name(), one(Choice::DropStack(i)));
                        }
                    }
                }
            }
            Spot::Worn(slot) => {
                let slot = body(gear, slot);
                add("Pack", name(), one(Choice::Stow(slot)));
                add("Drop", name(), one(Choice::DropWorn(slot)));
            }
            Spot::Belt(tool) => {
                add("Pack", name(), one(Choice::Unhang(tool)));
                add("Drop", name(), one(Choice::DropBelt(tool)));
            }
            Spot::Leaf(from, page) => {
                add("Take out", name(), one(Choice::Unshelve { from, page }));
                let packed = (0..gear.pack.len()).map(Shelf::Packed);
                for shelf in std::iter::once(Shelf::Held).chain(packed) {
                    let to = Some(Spot::Case(Case::Book(shelf)));
                    let book = match shelf {
                        Shelf::Held => gear.worn[OFF],
                        Shelf::Packed(b) => Some(gear.pack[b].item),
                    };
                    if let Some(book) = book.filter(|&b| book_limit(b) > 0)
                        && let Some((_, steps)) = self.landing(gear, spot, to)
                    {
                        let book = ITEMS[usize::from(book)].name.into();
                        add("Put in", book, Plan::Do(steps));
                    }
                }
                if let Some((verb, steps)) = self.landing(gear, spot, None) {
                    add(verb, name(), Plan::Do(steps));
                }
            }
            Spot::Rune(e) => {
                let n = gear.runes()[e];
                let verb = if n > RUNE_PILE { "Drop 25" } else { "Drop all" };
                add(verb, name(), one(Choice::DropRunes(e)));
            }
            _ => {}
        }
        self.menu = Some(Menu { at, deeds });
    }
    fn act(&mut self, g: &Range, plan: Plan) {
        if self.paused {
            return;
        }
        let gear = &state(g).controlled().gear;
        let steps = match plan {
            Plan::Do(steps) => steps,
            Plan::WispLight => {
                self.dark_wisp = !self.dark_wisp;
                self.save();
                return;
            }
            Plan::Open(place) => {
                if self.bench.is_some() {
                    self.leave();
                    self.screen = Some(Screen::Pack);
                }
                self.open = if self.opened(gear) == Some(place) {
                    None
                } else {
                    gear.pack.get(place).map(|t| (place, t.item))
                };
                return;
            }
        };
        let Some(&first) = steps.first() else {
            self.tell(&reason(Refusal::BookFull));
            return;
        };
        if let Choice::Drink(item) = first
            && ITEMS[usize::from(item)].id == "T01"
            && state(g).actors[state(g).you()].hp
                >= state(g).play.as_ref().unwrap().most_health(state(g).you())
        {
            self.tell("Your health is already full");
        }
        if matches!(
            first,
            Choice::Travel { .. } | Choice::Caravan(_) | Choice::Mount(_)
        ) {
            // A step would end the cast.
            self.walk.stop();
        }
        self.pad.pick = Some(first);
    }
    /// The step for this tick. A capture script asks for it itself.
    pub fn step(&mut self) -> Option<Choice> {
        self.pad.pick.take()
    }
    /// A press of the mouse on the UI. Things on the panel wait for the release.
    pub fn press(&mut self, g: &Range, spot: Spot, right: bool, at: Vec2) {
        let gear = &state(g).controlled().gear;
        self.drag = None;
        if !right
            && self.menu.is_none()
            && let Some((item, _)) = Self::held_by(gear, spot)
        {
            self.drag = Some(Drag {
                from: spot,
                item,
                start: at,
                moved: false,
            });
            return;
        }
        self.click(g, spot, right, at);
    }
    /// The mouse moved or let go while it holds something.
    pub fn haul(&mut self, g: &Range, down: bool, at: Vec2) {
        let Some(mut d) = self.drag else { return };
        let gear = &state(g).controlled().gear;
        // What it held may be used up or have moved.
        if Self::held_by(gear, d.from).map(|h| h.0) != Some(d.item) {
            self.drag = None;
            return;
        }
        d.moved |= at.distance(d.start) > DRAG_START;
        self.drag = Some(d);
        if down {
            // Holding something over a tab opens it.
            if d.moved
                && let Some(Spot::Tab(to @ (Screen::Pack | Screen::Worn))) = self.hover
            {
                self.screen = Some(to);
            }
            return;
        }
        self.drag = None;
        if d.moved {
            if let Some((_, steps)) = self.landing(gear, d.from, self.hover) {
                self.act(g, Plan::Do(steps));
            }
        } else if let Some(plan) = self.deed(gear, d.from) {
            self.act(g, plan);
        } else if let Spot::Packed(i) = d.from
            && gear.pack[i].info().kind == Kind::Page
        {
            self.tell("You have no book for that page");
        } else {
            self.list(g, d.from, at);
        }
    }
    fn click(&mut self, g: &Range, spot: Spot, right: bool, at: Vec2) {
        if let Some(menu) = self.menu.take() {
            match spot {
                Spot::Deed(i) => return self.act(g, menu.deeds[i].2.clone()),
                Spot::Menu => {
                    self.menu = Some(menu);
                    return;
                }
                _ => {}
            }
        }
        if !right && self.choose(g, spot) {
            return;
        }
        match spot {
            Spot::Packed(_) | Spot::Worn(_) | Spot::Belt(_) | Spot::Leaf(..) | Spot::Rune(_) => {
                if right {
                    self.list(g, spot, at)
                }
            }
            Spot::Cell(act, place) if right => {
                self.keys.empty(act, place);
                self.save();
            }
            _ if right => {}
            Spot::Cell(act, place) => {
                self.asks = Some((act, place));
                self.walk.end();
                // The next key is for the cell alone.
                self.chat.typing = None;
            }
            Spot::Shut => self.open = None,
            Spot::Tab(to) => self.toggle(to),
            Spot::Key(i) => self.slot = i,
            Spot::Base(base) => self.assign(base),
            Spot::Defaults => {
                if self.screen == Some(Screen::Keys) {
                    self.keys = default();
                } else {
                    self.slots = DEFAULT;
                    self.clear();
                }
                self.save();
            }
            Spot::Roofs(off) => {
                self.roofless = off;
                self.save();
            }
            Spot::North | Spot::Bearing(_) => {
                self.turning = match spot {
                    Spot::Bearing(turning) => turning,
                    _ => !self.turning,
                };
                self.save();
            }
            Spot::ZoomIn => self.zoom = self.zoom.saturating_sub(1),
            Spot::ZoomOut => self.zoom = (self.zoom + 1).min(REACH.len() - 1),
            Spot::Tip => self.tip = 0.,
            _ => {}
        }
    }
    fn rival(&self, g: &Range) -> Pad {
        let s = g.server.snapshot();
        let t = (s.tick - self.drill_start) % 149;
        let aim = s.actors[0].at;
        let mut pad = Pad {
            aim,
            ground: aim,
            ..default()
        };
        pad.action = match self.drill {
            1 if (28..105).contains(&t) => Some(Cast(Beam)),
            2 if (25..113).contains(&t) => Some(Cast(Orb)),
            3 if (30..90).contains(&t) => Some(Cast(Push)),
            4 => Some(Cast(Shield)),
            5 if (25..77).contains(&t) => Some(Cast(Inferno)),
            6 if aim.distance(s.actors[1].at) < 1.8 => Some(Sword),
            7..=9 if (18..125).contains(&t) => Some(Cast([Ice, Fire, Link][self.drill - 7])),
            _ => None,
        };
        pad
    }
    fn draw_inputs(&mut self, g: &mut Range) {
        let mut pad = self.pad;
        self.pad.trade = None;
        if let Some(id) = self.lasso {
            pad.pick = Some(Choice::Mount(MountOrder::Lasso(id)));
        }
        let making = &g.server.snapshot().controlled().making;
        if self.remote.is_none() && matches!(pad.make, Some(Make::Stop)) && making.is_none() {
            // Whoever only closes a panel does nothing with the hands, so a cast goes on.
            pad.make = None;
        }
        let fresh = self.tap.is_some();
        pad.action = self
            .tap
            .take()
            .or_else(|| self.active.map(|(_, action)| action));
        pad.press = self.lead.map(|(_, button, _)| button);
        // One that is up again has done its tick.
        self.lead = self.lead.filter(|(.., down)| *down);
        let cam = &g.frame.cam;
        pad.power = if pad.own.is_some() {
            self.stack_used
        } else {
            self.power
        };
        // The cursor points at things on the storey of the player.
        let lift = g.server.snapshot().self_of(g.server.snapshot().you()).lift;
        pad.aim = cam.mouse(g.cursor, lift + 1.);
        let held = if let Some(remote) = &self.remote {
            remote.holds(Cast(Strike))
        } else {
            let gesture = g.server.snapshot().controlled().gesture;
            gesture.action == Some(Cast(Strike)) && gesture.release == 0
        };
        let strike = pad.action == Some(Cast(Strike)) || held;
        pad.ground = if strike && pad.ring.is_none() {
            cam.strike_aim(g.cursor, g.server.snapshot())
        } else {
            cam.mouse(g.cursor, lift)
        };
        pad.movement = cam.walk(pad.movement);
        let state = g.server.snapshot();
        let walk = &mut self.walk;
        if let Some(way) = walk.step(&g.frame, g.cursor, state, self.walks, pad.sprint) {
            pad.movement = way;
        }
        if pad.roll {
            // It still goes in the direction of the walk.
            self.walk.stop();
        }
        let was = (state.you(), state.controlled().wisp.is_some());
        self.before = Some(state.clone());
        if let Some(remote) = &mut self.remote {
            if fresh {
                remote.press();
            }
            let pad = if g.playing {
                pad
            } else {
                Pad::still(&state.actors[state.you()])
            };
            match remote.step(&mut g.server, &mut self.bots.bonds, pad) {
                Ok(lines) => {
                    use bellward_effects::net::Line;
                    for line in lines {
                        match line {
                            Line::Text(message) => self.tell(&message),
                            Line::Item(n) => self.item_notice(g.server.snapshot().controlled(), n),
                        }
                    }
                }
                Err(e) => {
                    warn!("Disconnected: {e}");
                    self.hud = true;
                    self.disconnected = Some(e.to_string());
                    self.before = None;
                    return;
                }
            }
        } else {
            let mut pads = if let Some(world) = &mut self.world {
                world.before(&g.server)
            } else if self.bots.is_empty() && self.launcher.is_some() {
                vec![pad]
            } else if self.bots.is_empty() {
                let mut pads = vec![pad, self.rival(g)];
                self.bots.parrots(state, &mut pads);
                pads
            } else {
                self.bots.pads(state)
            };
            pads[0] = pad;
            if self.drill > 0 {
                pads[1] = self.rival(g);
            }
            g.server.play_step(pads);
            if let Some(l) = &mut self.launcher {
                l.count(&g.server);
            }
            if let Some(world) = &mut self.world {
                world.after(&mut g.server);
                let notices = std::mem::take(&mut world.notices);
                notices.iter().for_each(|n| self.tell(n));
            }
        }
        let state = g.server.snapshot();
        let fighter = state.controlled();
        if self.remote.is_some() && (self.menu.is_some() || self.drag.is_some()) {
            let before = self.before.as_ref().unwrap();
            let changed = |pick| !bellward_effects::net::same_choice(before, state, pick);
            let menu = self.menu.as_ref().is_some_and(|menu| {
                menu.deeds.iter().any(|(_, _, plan)| match plan {
                    Plan::Do(steps) => steps.iter().copied().any(changed),
                    Plan::Open(i) => changed(Choice::DropPack(*i)),
                    Plan::WispLight => false,
                })
            });
            let drag = self.drag.is_some_and(|d| match d.from {
                Spot::Packed(i) => changed(Choice::DropPack(i)),
                Spot::Leaf(from, page) => changed(Choice::DropPage { from, page }),
                Spot::Worn(i) => changed(Choice::Stow(i)),
                Spot::Belt(i) => changed(Choice::Unhang(i)),
                _ => false,
            });
            if menu || drag {
                self.menu = None;
                self.drag = None;
                self.tell("That item changed. Choose it again.");
            }
        }
        if fighter.rope.is_none() && !self.remote.as_ref().is_some_and(|r| r.throwing()) {
            self.lasso = None;
        }
        if was != (state.you(), fighter.wisp.is_some()) {
            self.before = None;
            self.pad = default();
            self.active = None;
            self.active_since = 0;
            self.following = None;
            self.lead = None;
            self.wait = [true; 3];
            self.walk.end();
            self.walks = false;
            self.clear();
            self.menu = None;
            self.drag = None;
            self.open = None;
            self.bench = None;
            self.screen = None;
            self.leaving = None;
            self.denied = None;
            self.noted = None;
            self.chat.typing = None;
            self.trade = None;
            self.store = None;
            self.shop = None;
            self.stake = None;
        }
        let travelled = |e: &Event| matches!(e, Event::Teleported { .. });
        let travelled = fighter.events.iter().any(travelled);
        if travelled {
            // Where a tap led to is far away by now.
            self.walk.stop();
        }
        // An action held before a roll or dash ends with it. One pressed during it goes on after.
        if let Some(remote) = &self.remote {
            let (ack, stopped) = remote.hand();
            self.hand_update(ack, stopped, remote.next_input());
        } else if fighter.roll == 1
            || fighter.dash == 1
            || fighter.blink_cd == BLINK_TICKS
            || travelled
            || fighter.stagger > 0
            || fighter.doll.is_some()
            || fighter.frozen > 0.
            || state.actors[state.you()].hp <= 0.
        {
            self.active = None;
        }
        self.pad.ring = None;
        self.pad.roll = false;
        self.pad.pickup = false;
        self.pad.drop = false;
        self.pad.quaff = false;
        self.pad.own = None;
        self.pad.pick = None;
        self.pad.make = None;
        self.listen(g);
        self.at_station(g);
        let s = g.server.snapshot();
        let bots = self.world.as_ref().map_or(&self.bots, |w| &w.bots);
        self.chat.listen(bots, s.tick, |i| {
            if s.actors.get(i).and_then(|a| a.kind.beast()) == Some(Beast::Parrot) {
                "a parrot".into()
            } else {
                bonds::name(s, i)
            }
        });
        g.frame.cam.update(LIVE, g.server.snapshot());
    }
    pub fn draw(&mut self, g: &mut Range, dt: f32, aspect: f32) {
        g.frame.cam.ratio = aspect.clamp(0.4, 3.5);
        g.frame.cam.update(LIVE, g.server.snapshot());
        if g.playing || self.remote.is_some() {
            // A window that nobody sees may get only one frame a second.
            self.elapsed += dt.min(if self.away && self.remote.is_none() {
                2.5
            } else {
                0.13
            });
            while self.elapsed >= DT && self.disconnected.is_none() {
                self.draw_inputs(g);
                self.elapsed -= DT;
            }
        } else if let Some(world) = &mut self.world {
            world.listen(&g.server);
        }
        let new = g.server.snapshot();
        let old = self.before.as_ref();
        let reach = g.frame.cam.reach();
        g.shown = old.and_then(|old| new.since_near(old, self.elapsed / DT, reach));
        let shown = g.shown.as_ref().unwrap_or(new);
        g.frame.cam.follow(shown);
        g.frame.cam.update(LIVE, shown);
        g.frame.figures.select(shown, shown.local, shown.you());
        g.frame.lamplit = true;
        g.frame.moon_shadows = true;
        g.frame.company = crate::company::circles(self, g);
        (g.frame.goal, g.frame.sign) = (self.walk.goal(), self.walk.sign());
        let new = g.server.snapshot();
        g.frame.paint(g.shown.as_ref().unwrap_or(new));
    }
    /// Inputs held down, for tests.
    #[cfg(test)]
    pub fn hold(&mut self, pad: Pad) {
        self.pad = pad;
        self.active = pad.action.map(|action| (0, action));
    }
    /// Taps the key for a walk to the cursor on one place after another. `goal/37:-6/33:-9/29:3:3.1`
    /// starts at the first one, given as x:z or x:z:height. `run` before a place sprints there, and
    /// `hold:90:33:-9` keeps the key down for 90 ticks.
    fn stroll(&mut self, g: &mut Range, name: &str, t: u32) -> bool {
        // The step, and the tick at which the key goes up.
        static NOW: Mutex<(usize, u32)> = Mutex::new((0, 0));
        let Some(spec) = name.strip_prefix("goal/") else {
            return false;
        };
        let place = |n: &str| {
            let mut n = n.split(':').map(|v| v.parse().expect("x:z:height"));
            let at = Vec2::new(n.next().unwrap(), n.next().unwrap());
            (at, n.next().unwrap_or_else(|| WORLD.stand(at, 0.)))
        };
        let steps: Vec<&str> = spec.split('/').collect();
        let mut now = NOW.lock().unwrap();
        if t == 0 {
            let (at, lift) = place(steps[0]);
            let me = &mut g.server.stage().0[0];
            (me.at, me.lift, g.frame.cam.lift) = (at, lift, lift);
            g.frame.cam.update(LIVE, g.server.snapshot());
            self.walk.wait(g.server.snapshot());
            (*now, self.pad.sprint) = ((1, 0), false);
        } else if t > now.1 && self.walk.goal().is_none() {
            if steps.get(now.0) == Some(&"run") {
                self.pad.sprint = true;
                now.0 += 1;
            }
            if let Some(step) = steps.get(now.0) {
                let hold = step.strip_prefix("hold:").and_then(|s| s.split_once(':'));
                let (ticks, step) = hold.unwrap_or(("6", step));
                let (at, height) = place(step);
                g.cursor = seen_at(g, at, height);
                self.walk.press();
                *now = (now.0 + 1, t + ticks.parse::<u32>().unwrap());
            }
        }
        self.walks = t < now.1;
        self.draw_inputs(g);
        true
    }
    /// Scripted input for captures. `Beam*3` casts with three runes.
    pub fn study(&mut self, g: &mut Range, name: &str, t: u32) {
        self.scripted = true;
        self.before = None;
        // Only scenes about the rules pay for their spells.
        if t == 0 {
            g.server.endless(0, !name.starts_with("rule-"));
        }
        // `by/5/2/line/K03` moves a line-up of characters to that spot.
        if let Some(spec) = name.strip_prefix("by/") {
            let mut parts = spec.splitn(3, '/');
            let mut next = || parts.next().unwrap_or_default();
            let at = [next(), next()].map(|v| v.parse().unwrap_or(0.));
            crate::lineup::scene(g, next(), t);
            if t == 0 {
                let actors = g.server.stage().0;
                let shift = Vec2::from(at) - actors[0].at;
                actors.iter_mut().for_each(|a| a.at += shift);
            }
            return;
        }
        if crate::rules_demo::scene(self, g, name, t)
            || demo::scene(self, g, name, t)
            || crate::lineup::scene(g, name, t)
            || crate::course::scene(g, name, t)
            || crate::casts::scene(g, name, t)
            || crate::looks::scene(g, name, t)
            || crate::bouts::scene(self, g, name, t)
            || crate::launcher::scene(self, g, name, t)
            || crate::worlds::scene(self, g, name, t)
            || crate::deaths::scene(self, g, name, t)
            || crate::company::scene(self, g, name, t)
            || crate::chat::scene(self, g, name, t)
            || crate::gather::scene(self, g, name, t)
            || crate::crafts::scene(self, g, name, t)
            || crate::beasts::scene(self, g, name, t)
            || crate::duels::scene(g, name, t)
            || self.stroll(g, name, t)
        {
            return;
        }
        let (name, power) = name
            .split_once('*')
            .map_or((name, 1), |(name, n)| (name, n.parse().unwrap_or(1)));
        // `wet-` steps to the bank and aims the form at the swimmer.
        let (name, wet) = name
            .strip_prefix("wet-")
            .map_or((name, false), |n| (n, true));
        // `near-` steps up close to the wounded character.
        let (name, near) = name
            .strip_prefix("near-")
            .map_or((name, false), |n| (n, true));
        let aim = g.server.snapshot().actors[if wet { 5 } else { 1 }].at;
        let mut p = Pad {
            aim,
            ground: aim,
            ..default()
        };
        p.action = FORMS
            .iter()
            .flatten()
            .copied()
            .map(Cast)
            .chain([Sword, Knife, Axe, Pick, Punch, Staff, Wand])
            .find(|&action| label(action).eq_ignore_ascii_case(name));
        p.power = power;
        let mut blink = false;
        if wet {
            p.ground = if t == 0 { Vec2::new(1.2, -1.9) } else { aim };
            blink = t == 0;
            p.action = p.action.filter(|_| (12..52).contains(&t));
        }
        if near {
            let to = g.server.snapshot().actors[2].at;
            p.ground = to + Vec2::new(1.45, 0.8);
            blink = t == 0;
            p.action = p.action.filter(|_| t >= 12);
        }
        if t == 0 {
            let kit: &[&str] = match name {
                "Sword" | "swing" => &["A03"],
                "Knife" => &["B03"],
                "offhand" => &["A03", "B05"],
                "Axe" | "cut" => &["I01"],
                "Pick" | "mine" => &["I02"],
                "Staff" => &["E03"],
                "Wand" => &["F03"],
                "bow" | "volley" => &["C01", "D03"],
                "block" | "clang" => &["A03", "H05"],
                _ => &[],
            };
            for id in kit {
                g.server.equip(0, id);
            }
        }
        if matches!(
            name,
            "Sword" | "Knife" | "Punch" | "Staff" | "Wand" | "offhand" | "block"
        ) {
            // Step in next to the first character, then act.
            p.ground = aim - aim.normalize() * 1.25;
            blink = true;
        }
        match name {
            "wind-slot" | "ice-slot" => {
                let base = if name == "wind-slot" { 5 } else { 6 };
                self.queued = self.slots.iter().position(|&id| id == base);
            }
            "eddy" | "whirlpool" => {
                p.ground = if name == "eddy" {
                    Vec2::new(3.56, -1.46)
                } else {
                    Vec2::new(1.14, -3.77)
                };
                p.action = (t == 0).then_some(Cast(Vortex));
            }
            "dart" | "parry" | "distant" | "hail" => {
                p.aim = match name {
                    "distant" => Vec2::new(8., 1.65),
                    "hail" => g.server.snapshot().actors[5].at,
                    _ => aim,
                };
                p.action = (t == 0).then_some(Cast(Lance));
            }
            "duel" | "steam" | "cancel" => {
                p.action = Some(Cast(if name == "steam" { Fire } else { Beam }))
            }
            "burn" | "fell" | "melt" | "cool" | "quench" | "quarry" => {
                let rock = matches!(name, "melt" | "cool" | "quarry");
                p.aim = g.server.snapshot().actors[if rock { 7 } else { 6 }].at;
                p.action = match name {
                    "fell" | "quarry" => Some(Cast(Beam)),
                    "quench" if t >= 70 => (t < 91).then_some(Cast(Ice)),
                    "cool" if t >= 52 => None,
                    _ => Some(Cast(Fire)),
                };
            }
            "offhand" => {
                p.action = Some(Knife);
                p.off = true;
            }
            // A wall seen from the front, for captures.
            "rampart" => {
                p.aim = Vec2::new(0., -2.);
                p.ground = p.aim;
                p.action = (t == 0).then_some(Cast(Wall));
            }
            "bow" => p.action = (t < 52).then_some(Bow),
            "volley" => {
                // One arrow each for a tree, a rock and the ground.
                p.aim = [Vec2::new(-3., 1.), Vec2::new(3., 2.), Vec2::new(-1.5, -1.5)]
                    [(t / 70).min(2) as usize];
                p.action = (t % 70 < 50 && t < 210).then_some(Bow);
            }
            "block" => p.action = Some(Block),
            "layout" => {
                p.aim = Vec2::Y * 12.;
                p.movement = if t < 62 { Vec2::Y } else { Vec2::ZERO };
            }
            "pickup" => {
                p.aim = Vec2::Y * 12.;
                p.movement = if t < 42 { Vec2::Y } else { Vec2::ZERO };
                p.pickup = t == 60;
            }
            // Fire against a guard.
            "scald" => p.action = (t < 40).then_some(Cast(Fire)),
            "batter" => p.action = (t < 40).then_some(Cast(Inferno)),
            "singe" => p.action = (t < 2).then_some(Cast(Spark)),
            "stack" => {
                self.queued = Some(0);
                self.stack = (1 + t / 20).min(3) as u8;
            }
            "miss" => {
                p.aim = Vec2::new(4.2, -1.35);
                p.action = (t < 56).then_some(Cast(Link));
            }
            "deflect" => p.action = Some(Cast(Beam)),
            "scorch" => p.action = (t < 79).then_some(Cast(Beam)),
            "cross" => {
                p.aim = Vec2::new(2., -1.5);
                p.action = (t < 54).then_some(Cast(Beam));
            }
            "sweep" => {
                p.aim = Vec2::from_angle((t as f32 - 27.) * 0.038) * 9.;
                p.action = (t < 48).then_some(Cast(Ice));
            }
            "Heal" => p.aim = g.server.snapshot().actors[2].at,
            // Hold on a character who runs, then let go and pick another.
            "tend" => {
                p.aim = g.server.snapshot().actors[if t < 90 { 1 } else { 2 }].at;
                p.action = (t < 150 && t != 90).then_some(Cast(Link));
            }
            "return" => {
                if t == 0 {
                    let beam = Pad {
                        aim: g.server.snapshot().actors[2].at,
                        action: Some(Cast(Beam)),
                        ..default()
                    };
                    for i in 0..375 {
                        g.server.play_step([
                            if i < 165 { beam } else { Pad::default() },
                            Pad::default(),
                        ]);
                    }
                }
                p.aim = g.server.snapshot().actors[2].at;
                p.action = (t == 0).then_some(Cast(Revive));
            }
            "soak" | "rime" | "thaw" => {
                p.ground = Vec2::new(0., -3.7);
                blink = true;
                if (8..60).contains(&t) || (name == "soak" && t >= 60) {
                    p.movement = Vec2::Y;
                }
                p.aim = Vec2::new(1., 3.);
            }
            "kindle" => {
                if t >= 28 {
                    p.movement = Vec2::Y;
                }
            }
            "floe" => {
                p.aim = g.server.snapshot().actors[5].at;
                p.action = (t < 26).then_some(Cast(Ice));
            }
            "run" | "swim" => {
                p.sprint = true;
                p.movement = if name == "run" {
                    Vec2::X
                } else {
                    Vec2::new(0.16, -1.)
                };
                p.aim = p.movement * 12.;
            }
            "roll" => {
                p.roll = t == 0;
                p.movement = Vec2::X;
            }
            "blink" => blink = true,
            "blast" => p.action = (t < 52).then_some(Cast(Inferno)),
            "death" => p.action = (t < 370).then_some(Cast(Beam)),
            "knock" => p.action = (t < 4).then_some(Cast(Push)),
            "charge" => p.action = (t < 46).then_some(Cast(Inferno)),
            "swing" => {
                let to = p.aim - g.server.snapshot().actors[g.server.snapshot().you()].at;
                if to.length() > 1.24 {
                    p.movement = to.normalize();
                }
                p.action = (to.length() < 1.53).then_some(Sword);
            }
            "cut" | "mine" => {
                p.aim = if name == "cut" {
                    Vec2::new(-3., 1.)
                } else {
                    Vec2::new(3., 2.)
                };
                p.movement = p.aim.normalize();
                p.action = Some(if name == "cut" { Axe } else { Pick });
            }
            _ => {}
        }
        if blink && t == 0 {
            g.server.equip(0, BLINK_RING);
            p.ring = Some(0);
        }
        g.server.play_step([
            p,
            Pad {
                aim: if name == "cross" {
                    Vec2::new(2., -1.5)
                } else {
                    g.server.snapshot().actors[g.server.snapshot().you()].at
                },
                action: match name {
                    "kindle" if t < 43 => Some(Cast(Fire)),
                    "rime" | "thaw" if (64..88).contains(&t) => Some(Cast(Ice)),
                    "thaw" if (110..129).contains(&t) => Some(Cast(Fire)),
                    "block" if t > 20 => Some(Sword),
                    "steam" => Some(Cast(Ice)),
                    "duel" => Some(Cast(Beam)),
                    "cross" => Some(Cast(Beam)),
                    "deflect" | "parry" | "scald" | "batter" | "singe" => Some(Cast(Shield)),
                    "cancel" => Some(Cast(Link)),
                    _ => None,
                },
                movement: match name {
                    "tend" if (20..50).contains(&t) => Vec2::Y,
                    "tend" if (50..85).contains(&t) => -Vec2::Y,
                    _ => Vec2::ZERO,
                },
                ..default()
            },
        ]);
    }
}

/// F at a station opens its panel, or closes it. What lies on the ground is nearer.
fn station_key(p: &mut Session, g: &Range) {
    if p.bench.is_some() && p.screen == Some(Screen::Pack) {
        // It does nothing else then.
        p.pad.pickup = false;
        return p.leave();
    }
    let s = g.server.snapshot();
    let (me, play) = (&s.actors[s.you()], s.play.as_ref().unwrap());
    if me.hp > 0.
        && play.reachable(me.at, me.lift).is_none()
        && let Some(bench) = play.bench(me)
    {
        p.visit(g, bench);
    }
}
/// Whether the key for things opens the chest here: nothing lies underfoot and no station is near.
fn chest_key(g: &Range) -> bool {
    let s = g.server.snapshot();
    let (me, play) = (&s.actors[s.you()], s.play.as_ref().unwrap());
    trade::at_chest(me.at, me.lift)
        && play.reachable(me.at, me.lift).is_none()
        && play.bench(me).is_none()
}
/// Whether the key for things rings the bell of the island here.
fn bell_key(g: &Range) -> bool {
    let s = g.server.snapshot();
    let (me, play) = (&s.actors[s.you()], s.play.as_ref().unwrap());
    s.controlled().pupil.is_some()
        && bell::at_bell(me.at, me.lift)
        && play.reachable(me.at, me.lift).is_none()
}
/// The shopkeeper to whom the key for things goes here. What is underfoot and a station are nearer.
fn shop_key(g: &Range) -> Option<usize> {
    let s = g.server.snapshot();
    let (me, play) = (&s.actors[s.you()], s.play.as_ref().unwrap());
    let free = play.reachable(me.at, me.lift).is_none() && play.bench(me).is_none();
    crate::ui::shop::keeper(s).filter(|_| free)
}
/// With whom somebody could fight for a trade here.
fn stake_key(g: &Range) -> Option<usize> {
    let s = g.server.snapshot();
    let (me, play) = (&s.actors[s.you()], s.play.as_ref().unwrap());
    let free = play.reachable(me.at, me.lift).is_none() && play.bench(me).is_none();
    crate::ui::stake::rival(s).filter(|_| free)
}

pub fn input(
    mut game: ResMut<Game>,
    mut session: ResMut<Session>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    scroll: Res<AccumulatedMouseScroll>,
    time: Res<Time>,
    window: Single<&Window>,
    mut typed: MessageReader<KeyboardInput>,
) {
    let g = &mut game.0;
    let p = &mut *session;
    let table = p.keys.clone();
    let real = Now {
        table: &table,
        keys: &keys,
        mouse: &mouse,
        off: &[],
    };
    p.off = real.down(&p.off);
    let (real, off) = (
        Now {
            off: &p.off.clone(),
            ..real
        },
        time.delta_secs(),
    );
    if crate::launcher::input(p, g, &real, (&keys, &mouse), *window, off) {
        typed.read().for_each(drop);
        return;
    }
    if p.trade.is_some() {
        p.age(time.delta_secs());
        if !window.focused || p.away {
            typed.read().for_each(drop);
            p.away = !window.focused;
            return;
        }
        let panel = p.trade.as_mut().unwrap();
        if panel.keys(g, typed.read(), &mut p.pad.trade) {
            p.trade = None;
        }
        p.off
            .extend(keys.get_just_pressed().map(|&k| Press::Key(k)));
        p.off
            .extend(mouse.get_just_pressed().map(|&b| Press::Mouse(b)));
        return;
    }
    if p.store.is_some() {
        p.age(time.delta_secs());
        typed.read().for_each(drop);
        let s = g.server.snapshot();
        let leaves = [Act::Use, Act::Trade, Act::Pack, Act::Roll];
        let mut all = leaves.into_iter().chain(WALK);
        if !crate::ui::chest::open(s)
            || keys.just_pressed(KeyCode::Escape)
            || all.any(|act| real.just(act))
        {
            p.store = None;
            (p.off).extend(keys.get_just_pressed().map(|&k| Press::Key(k)));
        }
        (p.off).extend(mouse.get_just_pressed().map(|&b| Press::Mouse(b)));
        let size = Page::size(window.width() / window.height().max(1.));
        if let Some((w, xy)) = p.store.as_mut().zip(window.cursor_position()) {
            w.point(size, xy / window.size().max(Vec2::ONE) * size);
            let one = mouse.just_pressed(MouseButton::Right);
            if (one || mouse.just_pressed(MouseButton::Left)) && p.pad.trade.is_none() {
                p.pad.trade = w.click(s, one);
            }
        }
        return;
    }
    if p.shop.is_some() {
        p.age(time.delta_secs());
        typed.read().for_each(drop);
        let s = g.server.snapshot();
        let shop = p.shop.as_mut().unwrap();
        let leaves = [Act::Use, Act::Trade, Act::Pack, Act::Roll];
        let mut all = leaves.into_iter().chain(WALK);
        if !shop.open(s) || keys.just_pressed(KeyCode::Escape) || all.any(|act| real.just(act)) {
            p.pad.trade = shop.close(s);
            p.shop = None;
            (p.off).extend(keys.get_just_pressed().map(|&k| Press::Key(k)));
            (p.off).extend(mouse.get_just_pressed().map(|&b| Press::Mouse(b)));
            return;
        }
        (p.off).extend(mouse.get_just_pressed().map(|&b| Press::Mouse(b)));
        let size = Page::size(window.width() / window.height().max(1.));
        if let Some(xy) = window.cursor_position() {
            shop.point(size, xy / window.size().max(Vec2::ONE) * size);
            let less = mouse.just_pressed(MouseButton::Right);
            if less || mouse.just_pressed(MouseButton::Left) {
                shop.click(s, less);
            }
        }
        if p.pad.trade.is_none() {
            p.pad.trade = shop.tick(s);
        }
        return;
    }
    if p.stake.is_some() {
        p.age(time.delta_secs());
        typed.read().for_each(drop);
        let s = g.server.snapshot();
        let stake = p.stake.as_mut().unwrap();
        let leaves = [Act::Use, Act::Trade, Act::Pack, Act::Roll];
        let mut all = leaves.into_iter().chain(WALK);
        if !stake.open(s) || keys.just_pressed(KeyCode::Escape) || all.any(|act| real.just(act)) {
            p.pad.trade = stake.close(s);
            p.stake = None;
            (p.off).extend(keys.get_just_pressed().map(|&k| Press::Key(k)));
            (p.off).extend(mouse.get_just_pressed().map(|&b| Press::Mouse(b)));
            return;
        }
        (p.off).extend(mouse.get_just_pressed().map(|&b| Press::Mouse(b)));
        let size = Page::size(window.width() / window.height().max(1.));
        if let Some(xy) = window.cursor_position() {
            stake.point(size, xy / window.size().max(Vec2::ONE) * size);
            let less = mouse.just_pressed(MouseButton::Right);
            if less || mouse.just_pressed(MouseButton::Left) {
                stake.click(s, less);
            }
        }
        if p.pad.trade.is_none() {
            p.pad.trade = stake.tick(s);
        }
        return;
    }
    // While somebody types or a cell of the tab Keys waits, the game sees no key at all.
    let (no_key, no_button) = (ButtonInput::default(), ButtonInput::default());
    let typing = window.focused && crate::chat::keys(p, g, typed.read(), &keys);
    let asking = window.focused && p.answer(&keys, &mouse);
    let keys = if typing || asking { &no_key } else { &*keys };
    let mouse = if asking { &no_button } else { &*mouse };
    p.age(time.delta_secs());
    if !window.focused {
        if !p.away {
            p.let_go(g);
        }
        p.away = true;
        p.wait = [true; 3];
        return;
    }
    // The click that comes back to the window does nothing else.
    if std::mem::take(&mut p.away) {
        (p.off).extend(mouse.get_just_pressed().map(|&b| Press::Mouse(b)));
    }
    if let Some(xy) = window.cursor_position() {
        g.cursor = xy / window.size().max(Vec2::ONE) * 2. - Vec2::ONE;
    }
    let size = Page::size(window.width() / window.height().max(1.));
    let at = (g.cursor + Vec2::ONE) * 0.5 * size;
    let over = |p: &Session, g: &Range| {
        let view = p.hud.then(|| p.view(g, size));
        view.and_then(|view| layout::hit(&view, at))
    };
    // On the interface these two always work, whatever they mean in the world. A press there, or
    // one that closes the list, never reaches the world.
    let buttons = [MouseButton::Left, MouseButton::Right];
    let hit = buttons.map(|b| mouse.just_pressed(b) && !p.off.contains(&Press::Mouse(b)));
    if p.menu.is_some() || over(p, g).is_some() {
        let new = buttons.into_iter().zip(hit).filter(|(_, hit)| *hit);
        p.off.extend(new.map(|(b, _)| Press::Mouse(b)));
    }
    let off = p.off.clone();
    let now = Now {
        table: &table,
        keys,
        mouse,
        off: &off,
    };
    // Of two opposite keys the one pressed last counts, so a quick change never stands still.
    for (latest, (more, less)) in p.latest.iter_mut().zip(AXES) {
        *latest = match (now.just(more), now.just(less)) {
            (true, false) => 1,
            (false, true) => -1,
            _ => *latest,
        };
    }
    let held = CASTS.map(|act| now.held(act));
    let cast = CASTS.map(|act| now.just(act));
    for (wait, held) in p.wait.iter_mut().zip(held) {
        *wait &= held;
    }
    if now.just(Act::Hide) {
        p.hud = !p.hud
    }
    if now.just(Act::Balance) && p.remote.is_none() {
        p.tell(&crate::rebalance::again(g));
    }
    // An animal has no use for them, and says nothing about it.
    let animal = state(g).controlled().beast.is_some();
    let wisp = state(g).controlled().wisp.is_some();
    if now.just(Act::Use) && !p.paused && g.playing && !animal && !wisp && bell_key(g) {
        p.pad.pick = Some(Choice::Bell);
        return;
    }
    let store = now.just(Act::Use) && !p.paused && chest_key(g);
    let keeper = (now.just(Act::Use) && !p.paused && !store)
        .then(|| shop_key(g))
        .flatten();
    let rival = (now.just(Act::Use) && !p.paused && !store && keeper.is_none())
        .then(|| stake_key(g))
        .flatten();
    if (now.just(Act::Trade) || store || keeper.is_some() || rival.is_some())
        && g.playing
        && !animal
        && !wisp
        && p.chat.typing.is_none()
        && g.server.snapshot().you() == g.server.snapshot().local
        && g.server.snapshot().own_health() > 0.
    {
        p.let_go(g);
        p.leave();
        p.screen = None;
        p.hud = true;
        if store {
            p.store = Some(default());
        } else if let Some(who) = keeper {
            p.shop = Some(crate::ui::shop::Window::new(g.server.snapshot(), who));
        } else if let Some(who) = rival {
            p.stake = Some(crate::ui::stake::Window::new(g.server.snapshot(), who));
        } else {
            p.trade = Some(default());
        }
        return;
    }
    for (screen, _, act, _) in SCREENS {
        if now.just(act) && !animal {
            p.toggle(screen);
            if screen == Screen::Help {
                p.tip = 0.;
            }
        }
    }
    let (talk, escape) = (now.just(Act::Talk), keys.just_pressed(KeyCode::Escape));
    if talk && !p.paused {
        if !animal && p.remote.is_none() {
            crate::chat::open(p);
        }
    } else if talk || escape {
        if p.paused {
            p.resume(g);
        } else if p.menu.take().is_some() || p.drag.take().is_some() {
        } else if p.screen.is_some() {
            p.leave();
            p.screen = None;
        } else {
            p.pause(g);
        }
    }
    // The part of the UI under the mouse takes it from the world.
    p.hover = over(p, g);
    let taken = p.hover.is_some();
    if hit[0] || hit[1] {
        match p.hover {
            Some(spot) => p.press(g, spot, hit[1], at),
            None => p.menu = None,
        }
    }
    p.haul(g, mouse.pressed(MouseButton::Left), at);
    let company = crate::company::Keys {
        ask: [now.just(Act::Invite), now.held(Act::Invite)],
        friend: now.just(Act::Friend),
    };
    if g.playing && !animal && !wisp {
        crate::company::keys(p, g, company, time.delta_secs());
    }
    let element = ELEMENTS.into_iter().position(|act| now.just(act));
    if let Some(n) = element.filter(|_| !animal && !wisp) {
        p.queue(n);
    }
    if now.just(Act::Clear) {
        p.clear();
    }
    if now.just(Act::Again) && p.remote.is_none() {
        crate::launcher::again(p);
        p.reset(g)
    }
    // They would take a character of a saved world away from its script.
    let free = p.world.is_none() && p.remote.is_none() && !animal && !wisp && state(g).you() == 0;
    if now.just(Act::Human) && free {
        p.human = (p.human + 1) % 6;
        g.server.choose_human(p.human)
    }
    if now.just(Act::Drill) && free && p.launcher.is_none() {
        g.server.cancel_drill();
        p.drill = (p.drill + 1) % DRILLS.len();
        p.drill_start = g.server.snapshot().tick;
    }
    let turn = now.axis(Act::TurnRight, Act::TurnLeft);
    g.frame.cam.yaw += turn as f32 * time.delta_secs() * 1.97;
    let wheel = scroll.delta.y.clamp(-1., 1.);
    if p.hover == Some(Spot::Map) {
        let step = if wheel == 0. { 0. } else { wheel.signum() };
        p.zoom = (p.zoom as f32 - step).clamp(0., REACH.len() as f32 - 1.) as usize;
    } else if p.hover.is_none() {
        g.frame.cam.zoom = (g.frame.cam.zoom * (wheel * 0.10).exp()).clamp(FARTHEST, 2.6);
    }
    if !g.playing {
        return;
    }
    if !now.held(Act::Lasso) {
        p.lasso = None;
    }
    if now.just(Act::Lasso) && !animal && !taken {
        p.lasso = pointed(&g.frame, g.cursor, state(g));
        p.walk.stop();
        if p.lasso.is_none() {
            p.tell("Point at a wild mount and hold the lasso key.");
        }
    } else if now.just(Act::Mount) && !animal {
        let s = state(g);
        let play = s.play.as_ref().unwrap();
        let id = s.you();
        p.walk.stop();
        p.menu = None;
        if s.controlled().saddle.is_some() {
            p.pad.pick = Some(Choice::Mount(MountOrder::Dismount));
        } else {
            let mut deeds = vec![];
            let mut add =
                |verb, what, order| deeds.push((verb, what, Plan::Do(vec![Choice::Mount(order)])));
            let chosen = pointed(&g.frame, g.cursor, s).filter(|&j| {
                play.owns_mount(id, j) && s.actors[j].at.distance(s.actors[id].at) <= mounts::REACH
            });
            if let Some(j) = chosen.or_else(|| play.closest_mount(&s.actors, id, mounts::REACH)) {
                let mount = play.fighters[j].mount.as_ref().unwrap();
                let kind = s.actors[j].kind.beast().unwrap();
                if s.actors[j].hp > 0. {
                    add(
                        "Ride",
                        format!("{}   level {}", kind.name(), mount.level()),
                        MountOrder::Ride(j),
                    );
                    add(
                        "Care",
                        format!("{:.0}/{:.0} health", s.actors[j].hp, play.most_health(j)),
                        MountOrder::Care(j),
                    );
                    add("Feed", "Wheat".into(), MountOrder::Feed(j));
                    for (slot, item) in mount.pack.iter().enumerate() {
                        add(
                            "Unload",
                            format!("{} x {}", item.count, item.info().name),
                            MountOrder::Unload(j, slot),
                        );
                    }
                } else {
                    add(
                        "Revive",
                        format!(
                            "Health potion   {} s",
                            (mounts::LAST - mount.fallen).div_ceil(60)
                        ),
                        MountOrder::Revive(j),
                    );
                }
            }
            add("Whistle", "within 60 m".into(), MountOrder::Whistle);
            p.menu = Some(Menu { at, deeds });
        }
    } else if now.just(Act::Possess) {
        let whom = (!taken && state(g).you() == state(g).local)
            .then(|| pointed(&g.frame, g.cursor, state(g)))
            .flatten();
        p.pad.pick = Some(Choice::Possess(whom));
    } else if now.just(Act::Wisp) {
        p.pad.pick = Some(Choice::Wisp { dark: p.dark_wisp });
    }
    if p.active.is_some_and(|(i, _)| !held[i]) {
        p.active = None;
    }
    if let Some(press) = &mut p.following {
        press.held &= held[press.input];
    }
    if animal {
        if let Some((act, _, down)) = &mut p.lead {
            *down &= now.held(*act);
        }
        let new = LEADS.into_iter().find(|(act, _)| now.just(*act));
        if let Some((act, button)) = new.filter(|_| !taken) {
            p.lead = Some((act, button, now.held(act)));
            p.walk.stop();
        }
    } else if !taken && !wisp {
        let gear = &state(g).controlled().gear;
        if let Some(i) = (0..3).find(|&i| cast[i] && !p.wait[i]) {
            let seq = p.remote.as_ref().map_or(0, |r| r.next_input());
            p.cast_press(i, held[i], gear, seq);
        }
        if now.just(Act::Own) {
            if let Some(slot) = p.queued {
                p.pad.own = Some(p.slots[slot]);
                p.stack_used = p.stack;
                p.clear();
                p.walk.stop();
            } else {
                p.tell(&p.unqueued());
            }
        }
        for (n, act) in RING_KEYS.into_iter().enumerate() {
            if !now.just(act) {
                continue;
            }
            if gear.blinks(n) || gear.webs(n) {
                p.pad.ring = Some(n);
                p.walk.stop();
            } else if let Some(item) = gear.worn[RINGS[n]] {
                let item = &ITEMS[usize::from(item)];
                if let Some(power) = item.ability() {
                    p.tell(power);
                } else {
                    p.tell(&format!("{} has no power yet", item.name));
                }
            } else {
                p.tell(&p.ringless(n));
            }
        }
    }
    let way = |n: usize| {
        let (more, less) = AXES[n];
        let both = now.held(more) && now.held(less);
        (if both {
            p.latest[n]
        } else {
            now.axis(more, less)
        }) as f32
    };
    p.pad.movement = Vec2::new(way(0), way(1));
    // Of these keys too the one pressed last counts.
    if now.just(Act::Cursor) && !taken && !p.paused {
        p.walk.press();
    }
    p.walks = now.held(Act::Cursor);
    if WALK.into_iter().any(|act| now.just(act)) {
        p.walk.end();
    }
    p.pad.sprint = now.held(Act::Sprint);
    if wisp {
        return;
    }
    p.pad.roll |= now.just(Act::Roll);
    p.pad.pickup |= now.just(Act::Use);
    p.pad.hold = now.held(Act::Use);
    p.pad.drop |= now.just(Act::Drop);
    p.pad.quaff |= now.just(Act::Drink);
    if now.just(Act::Use) {
        if works(g) {
            p.walk.stop();
        }
        if !animal {
            station_key(p, g);
        }
    }
    if now.just(Act::Use) || now.just(Act::Drop) {
        // The held action belonged to the old hands.
        p.active = None;
        p.active_since = 0;
        p.following = None;
    }
}
/// Whether the key for things does more here than to pick one up.
fn works(g: &Range) -> bool {
    let s = g.server.snapshot();
    let (me, play) = (&s.actors[s.you()], s.play.as_ref().unwrap());
    let f = &play.fighters[s.you()];
    let work = || {
        play.bench(me).is_some()
            || play.harvest(s.you(), &s.actors, None).is_some()
            || play.spot(s.you(), &s.actors).is_some()
    };
    f.ghost.is_some() || f.beast.is_some() || play.reachable(me.at, me.lift).is_none() && work()
}
/// Right and left, down and up.
const AXES: [(Act, Act); 2] = [(Act::Right, Act::Left), (Act::Down, Act::Up)];

#[cfg(test)]
mod tests {
    use super::*;
    use bellward_effects::sim::{
        Actor, BOOK, Balance, Fighter,
        Kind::*,
        Numbers,
        items::{self, PICKAXE},
        rules::START_RUNES,
    };
    use bevy::{ecs::system::RunSystemOnce, input::keyboard::Key};

    /// Rules are tested on numbers of their own, see `tests/fixed`.
    fn fixed() {
        let file = include_str!("../../tests/data/balance.txt");
        Numbers::from(Balance::read(file).unwrap()).play_by();
    }
    fn controls() -> App {
        fixed();
        let mut app = App::new();
        app.init_resource::<Game>()
            .insert_resource(Session {
                slots: DEFAULT,
                ..default()
            })
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<AccumulatedMouseScroll>()
            .init_resource::<Time>()
            .add_message::<KeyboardInput>()
            .add_systems(
                Startup,
                (start, |mut game: ResMut<Game>| {
                    game.0.server = Server::sandbox(35);
                })
                    .chain(),
            )
            .add_systems(
                Update,
                (
                    input,
                    |mut session: ResMut<Session>, mut game: ResMut<Game>| {
                        session.draw(&mut game.0, DT, 1.6)
                    },
                )
                    .chain(),
            );
        let mut window = Window {
            focused: true,
            ..default()
        };
        window.set_cursor_position(Some(Vec2::new(925., 360.)));
        app.world_mut().spawn(window);
        app
    }

    fn tick(app: &mut App, keys: &[KeyCode], buttons: &[MouseButton]) {
        let world = app.world_mut();
        let mut kb = world.resource_mut::<ButtonInput<KeyCode>>();
        kb.clear();
        let up: Vec<_> = kb.get_pressed().copied().collect();
        for key in up.into_iter().filter(|key| !keys.contains(key)) {
            kb.release(key)
        }
        for &key in keys {
            kb.press(key)
        }
        let mut mouse = world.resource_mut::<ButtonInput<MouseButton>>();
        mouse.clear();
        for b in [
            MouseButton::Left,
            MouseButton::Right,
            MouseButton::Middle,
            MouseButton::Back,
        ] {
            if buttons.contains(&b) {
                mouse.press(b)
            } else {
                mouse.release(b)
            }
        }
        app.update();
    }
    fn game(app: &App) -> &Range {
        &app.world().resource::<Game>().0
    }
    fn game_mut(app: &mut App) -> &mut Range {
        &mut app.world_mut().resource_mut::<Game>().into_inner().0
    }
    fn me(app: &App) -> &Fighter {
        &game(app).server.snapshot().play.as_ref().unwrap().fighters[0]
    }
    fn session_mut(app: &mut App) -> Mut<'_, Session> {
        app.world_mut().resource_mut::<Session>()
    }
    fn session(app: &App) -> &Session {
        app.world().resource::<Session>()
    }
    fn wear(app: &mut App, ids: &[&str]) {
        let g = &mut app.world_mut().resource_mut::<Game>().into_inner().0;
        // The UI reads what was drawn, and this changes the game between two frames.
        g.shown = None;
        for id in ids {
            g.server.equip(0, id);
        }
    }
    /// Playing, with these items worn and this many runes on the first key.
    fn ready(gear: &[&str], runes: usize) -> App {
        let mut app = controls();
        tick(&mut app, &[], &[]);
        wear(&mut app, gear);
        for _ in 0..runes {
            tick(&mut app, &[KeyCode::Digit1], &[]);
            tick(&mut app, &[], &[]);
        }
        app
    }
    #[track_caller]
    fn point_at(app: &mut App, spot: Spot) {
        let world = app.world_mut();
        let window = world.query::<&Window>().single(world).unwrap();
        let size = Page::size(window.width() / window.height());
        let game = &world.resource::<Game>().0;
        let all = layout::spots(&world.resource::<Session>().view(game, size));
        point(app, layout::find(&all, spot).middle() / size);
    }
    /// Put the cursor at a part of the window, 0 to 1.
    fn point(app: &mut App, part: Vec2) {
        let world = app.world_mut();
        let mut window = world.query::<&mut Window>().single_mut(world).unwrap();
        let at = part * window.size();
        window.set_cursor_position(Some(at));
    }
    /// Clear of every panel.
    const FIELD: Vec2 = Vec2::new(0.64, 0.4);
    fn casts(app: &App, spell: Spell) -> bool {
        let fx = &game(app).server.snapshot().effects;
        fx.iter().any(|e| {
            e.owner == 0
                && matches!(e.kind, Shot(s) | Ray(s) | Wave(s) | Ward(s) | Hit(s) if s == spell)
        })
    }
    #[test]
    fn queue_latches_one_cast_and_the_world_goes_on_without_focus() {
        use KeyCode::*;
        use MouseButton::*;
        let mut app = controls();
        tick(&mut app, &[], &[]);
        assert!(game(&app).playing);
        assert_eq!(game(&app).server.snapshot().tick, 1);
        tick(&mut app, &[Digit1], &[]);
        tick(&mut app, &[], &[Left, Right]);
        tick(&mut app, &[Digit3], &[Left, Right]);
        for _ in 0..8 {
            tick(&mut app, &[], &[Left, Right]);
        }
        let rays = &game(&app).server.snapshot().effects;
        assert!(
            rays.iter()
                .any(|e| matches!(e.kind, Ray(Beam)) && e.hand == 0)
        );
        assert!(!rays.iter().any(|e| matches!(e.kind, Ray(Ice))));
        tick(&mut app, &[], &[Right]);
        assert!(
            !game(&app)
                .server
                .snapshot()
                .effects
                .iter()
                .any(|e| matches!(e.kind, Ray(Beam)))
        );
        assert_eq!(app.world().resource::<Session>().queued, Some(2));
        tick(&mut app, &[], &[]);
        for _ in 0..8 {
            tick(&mut app, &[], &[Left]);
        }
        assert!(
            game(&app)
                .server
                .snapshot()
                .effects
                .iter()
                .any(|e| matches!(e.kind, Ray(Ice)))
        );
        let now = game(&app).server.snapshot().tick;
        let world = app.world_mut();
        world
            .query::<&mut Window>()
            .single_mut(world)
            .unwrap()
            .focused = false;
        let queued = session(&app).queued;
        let at = game(&app).server.snapshot().actors[0].at;
        for _ in 0..20 {
            tick(&mut app, &[KeyD, Digit1], &[Left]);
        }
        let ice = |app: &App| {
            let effects = &game(app).server.snapshot().effects;
            effects.iter().any(|e| matches!(e.kind, Ray(Ice)))
        };
        assert!(game(&app).playing && !session(&app).paused);
        assert_eq!(game(&app).server.snapshot().tick, now + 20);
        assert!(!ice(&app));
        assert_eq!(session(&app).queued, queued);
        assert!(game(&app).server.snapshot().actors[0].at.distance(at) < 0.1);
        // One late frame plays all the ticks it stands for.
        let world = app.world_mut();
        world.resource_scope(|world, mut game: Mut<Game>| {
            world.resource_mut::<Session>().draw(&mut game.0, 1.01, 1.6)
        });
        let late = game(&app).server.snapshot().tick - now - 20;
        assert!((60..=61).contains(&late), "{late}");
        tick(&mut app, &[], &[]);
        let world = app.world_mut();
        world
            .query::<&mut Window>()
            .single_mut(world)
            .unwrap()
            .focused = true;
        // The click that brings the window back casts nothing. The next one does.
        tick(&mut app, &[Digit3], &[Left]);
        assert_eq!(session(&app).queued, Some(2));
        for _ in 0..8 {
            tick(&mut app, &[], &[Left]);
        }
        assert!(!ice(&app));
        tick(&mut app, &[], &[]);
        for _ in 0..8 {
            tick(&mut app, &[], &[Left]);
        }
        assert!(ice(&app));
    }
    #[test]
    fn leaving_the_window_or_a_pause_interrupts_nobody_else() {
        for keys in [&[][..], &[KeyCode::Escape]] {
            let mut app = controls();
            app.world_mut().resource_mut::<Session>().drill = 1;
            for _ in 0..50 {
                tick(&mut app, &[], &[]);
            }
            let beam = |app: &App| {
                let play = game(app).server.snapshot().play.as_ref().unwrap();
                let gesture = play.fighters[1].gesture;
                gesture.action == Some(Action::Cast(Beam)) && gesture.release == 0
            };
            assert!(beam(&app));
            if keys.is_empty() {
                let world = app.world_mut();
                let mut window = world.query::<&mut Window>().single_mut(world).unwrap();
                window.focused = false;
            }
            tick(&mut app, keys, &[]);
            tick(&mut app, &[], &[]);
            assert!(beam(&app), "{keys:?}");
            assert_eq!(game(&app).playing, keys.is_empty());
        }
    }
    #[test]
    fn keyboard_controls_and_loadout() {
        use KeyCode::*;
        let mut app = ready(&["P08"], 0);
        tick(&mut app, &[KeyK, KeyJ], &[]);
        tick(&mut app, &[KeyD, ControlLeft], &[]);
        assert!(me(&app).roll > 0);
        for _ in 0..45 {
            tick(&mut app, &[], &[]);
        }
        tick(&mut app, &[KeyX], &[]);
        assert!(me(&app).blink_cd > 0);
        tick(&mut app, &[KeyR], &[]);
        tick(&mut app, &[Digit4], &[]);
        let p = session(&app);
        assert_eq!((p.human, p.drill), (1, 1));
        assert!(valid(&p.slots) && p.queued == Some(3));
        tick(&mut app, &[Backspace], &[]);
        assert!(session(&app).queued.is_none());
        for (key, screen) in [
            (KeyI, Screen::Pack),
            (Tab, Screen::Elements),
            (KeyH, Screen::Help),
        ] {
            tick(&mut app, &[key], &[]);
            assert_eq!(session(&app).screen, Some(screen));
            assert!(game(&app).playing);
        }
        tick(&mut app, &[], &[]);
        tick(&mut app, &[KeyH], &[]);
        assert_eq!(session(&app).screen, None);
        tick(&mut app, &[KeyI], &[]);
        tick(&mut app, &[Escape], &[]);
        assert!(game(&app).playing && session(&app).screen.is_none());
        for key in [Escape, Enter] {
            tick(&mut app, &[], &[]);
            tick(&mut app, &[Escape], &[]);
            assert!(!game(&app).playing && session(&app).paused);
            tick(&mut app, &[], &[]);
            tick(&mut app, &[key], &[]);
            assert!(game(&app).playing && !session(&app).paused);
        }
    }

    /// Press keys as a keyboard does, letters with their text.
    fn write(app: &mut App, keys: &[(KeyCode, Key)]) {
        for (code, key) in keys {
            let text = match key {
                Key::Character(c) => Some(c.clone()),
                Key::Space => Some(" ".into()),
                _ => None,
            };
            app.world_mut().write_message(KeyboardInput {
                key_code: *code,
                logical_key: key.clone(),
                state: bevy::input::ButtonState::Pressed,
                text,
                repeat: false,
                window: Entity::PLACEHOLDER,
            });
            tick(app, &[*code], &[]);
            tick(app, &[], &[]);
        }
    }
    fn letters(text: &str) -> Vec<(KeyCode, Key)> {
        use KeyCode::*;
        // Each of these keys does something in the game.
        let codes = [KeyW, KeyX, KeyF, KeyG, KeyQ, KeyI, KeyR, Digit2, KeyP];
        let key = |(i, c): (usize, char)| match c {
            ' ' => (Space, Key::Space),
            c => (codes[i % codes.len()], Key::Character(c.to_string().into())),
        };
        text.chars().enumerate().map(key).collect()
    }
    #[test]
    fn private_trade_panel_submits_once_without_talking_or_casting() {
        use KeyCode::*;
        let mut app = ready(&[], 0);
        tick(&mut app, &[KeyT], &[]);
        assert!(session(&app).trade.is_some());
        write(&mut app, &letters("invite 2"));
        write(&mut app, &[(Enter, Key::Enter)]);
        let deal = me(&app).trade.deal.as_ref().unwrap();
        assert_eq!(deal.who, 2);
        assert_eq!(
            deal.life,
            game(&app).server.snapshot().play.as_ref().unwrap().fighters[2].life
        );
        let revision = me(&app).trade.revision;
        for _ in 0..4 {
            tick(&mut app, &[Enter], &[]);
        }
        assert_eq!(me(&app).trade.revision, revision);
        assert!(session(&app).pad.trade.is_none());
        assert!(session(&app).bots.spoken.is_empty());
        assert!(session(&app).chat.typing.is_none());
        assert!(session(&app).queued.is_none());
        write(&mut app, &letters("cancel"));
        write(&mut app, &[(Enter, Key::Enter), (Escape, Key::Escape)]);
        assert!(me(&app).trade.deal.is_none());
        assert!(session(&app).trade.is_none() && game(&app).playing);
    }
    #[test]
    fn the_key_for_things_opens_a_chest_and_a_click_stores() {
        use KeyCode::*;
        let mut app = ready(&[], 0);
        game_mut(&mut app).server = Server::village();
        tick(&mut app, &[], &[]);
        tick(&mut app, &[KeyF], &[]);
        assert!(session(&app).store.is_none());
        let (actors, _) = game_mut(&mut app).server.stage();
        actors[0].at = trade::CHESTS[0] + Vec2::Y * 1.6;
        for _ in 0..3 {
            tick(&mut app, &[], &[]);
        }
        tick(&mut app, &[KeyF], &[]);
        assert!(session(&app).store.is_some());
        let coins = items::Thing {
            count: 8,
            ..items::Thing::new(items::index("Z49").unwrap())
        };
        let (_, play) = game_mut(&mut app).server.stage();
        play.fighters[0].gear.pack = vec![coins.clone()];
        let click = |app: &mut App, cell, button| {
            let size = Page::size(1.6);
            point(app, crate::ui::chest::cell(size, cell).middle() / size);
            for _ in 0..3 {
                tick(app, &[], &[]);
            }
            tick(app, &[], &[button]);
            for _ in 0..4 {
                tick(app, &[], &[]);
            }
        };
        use crate::ui::chest::Cell;
        click(&mut app, Cell::Pack(0), MouseButton::Left);
        assert!(me(&app).gear.pack.is_empty());
        assert_eq!(me(&app).trade.chest, vec![coins]);
        click(&mut app, Cell::Chest(0), MouseButton::Right);
        assert_eq!(me(&app).gear.pack[0].count, 1);
        assert_eq!(me(&app).trade.chest[0].count, 7);
        assert!(me(&app).gesture.action.is_none());
        tick(&mut app, &[KeyF], &[]);
        assert!(session(&app).store.is_none());
    }
    #[test]
    fn typing_moves_nobody_and_casts_nothing() {
        use KeyCode::*;
        let mut app = ready(&["P08", "A01"], 1);
        let before = (state(game(&app)).actors[0].at, me(&app).gear.clone());
        write(&mut app, &[(Enter, Key::Enter)]);
        assert!(session(&app).chat.typing.is_some() && game(&app).playing);
        let queued = session(&app).queued;
        // Held down, not only tapped.
        for _ in 0..30 {
            tick(&mut app, &[KeyD, ShiftLeft, Space, KeyF], &[]);
        }
        let long = "Is somebody there, or am I alone? 2 of us \u{e4}\u{4e2d}".to_string();
        write(&mut app, &letters(&long));
        write(
            &mut app,
            &[
                (KeyW, Key::Character("x".into())),
                (Backspace, Key::Backspace),
            ],
        );
        let text = |app: &App| session(app).chat.typing.clone().map(|t| t.text);
        let typed = "Is somebody there, or am I alone? 2 of us ";
        assert_eq!(text(&app).as_deref(), Some(typed));
        // Tab changes to whom, and opens nothing.
        write(&mut app, &[(Tab, Key::Tab)]);
        let p = session(&app);
        assert!(p.chat.party && p.screen.is_none() && p.queued == queued);
        let s = state(game(&app));
        assert!(
            s.actors[0].at.distance(before.0) < 0.01,
            "{}",
            s.actors[0].at
        );
        assert_eq!(me(&app).gear, before.1);
        assert!(me(&app).gesture.action.is_none() && me(&app).roll == 0);
        // Without a party the text is not lost.
        write(&mut app, &[(Enter, Key::Enter)]);
        assert_eq!(text(&app).as_deref(), Some(typed));
        write(&mut app, &[(Tab, Key::Tab), (Enter, Key::Enter)]);
        let p = session(&app);
        assert!(p.chat.typing.is_none() && game(&app).playing && !p.paused);
        assert_eq!(p.bots.spoken.len(), 1);
        assert_eq!(p.chat.heard[0].text, typed.trim());
        assert!(!p.chat.heard[0].party);
        // Escape throws it away and does not pause.
        write(&mut app, &[(Enter, Key::Enter)]);
        write(&mut app, &letters("no"));
        write(&mut app, &[(Escape, Key::Escape)]);
        assert!(text(&app).is_none() && game(&app).playing);
        assert_eq!(session(&app).bots.spoken.len(), 1);
        // Then the keys are those of the game again.
        for _ in 0..20 {
            tick(&mut app, &[KeyD], &[]);
        }
        assert!(state(game(&app)).actors[0].at.distance(before.0) > 0.3);
    }
    #[test]
    fn a_text_outlasts_the_loss_of_the_window() {
        let mut app = ready(&[], 0);
        write(&mut app, &[(KeyCode::Enter, Key::Enter)]);
        write(&mut app, &letters("half a"));
        for focused in [false, true] {
            let world = app.world_mut();
            let mut window = world.query::<&mut Window>().single_mut(world).unwrap();
            window.focused = focused;
            tick(&mut app, &[], &[]);
            assert!(!session(&app).paused, "the world goes on");
        }
        write(&mut app, &letters(" word"));
        let typing = session(&app).chat.typing.clone().unwrap();
        assert_eq!(typing.text, "half a word");
        assert!(session(&app).bots.spoken.is_empty());
        write(&mut app, &letters(&"x".repeat(250)));
        let typing = session(&app).chat.typing.clone().unwrap();
        assert_eq!(typing.text.len(), bellward_effects::bots::TEXT_MOST);
    }
    #[test]
    fn every_form_is_available_and_shift_changes_no_click() {
        use KeyCode::*;
        use MouseButton::*;
        assert!(!valid(&[1; 5]));
        assert!(!valid(&[0, 1, 2, 3, 7]));
        let all: Vec<Spell> = FORMS.into_iter().flatten().collect();
        assert_eq!(all.len(), 21);
        for spell in BOOK.into_iter().chain([Lance, Vortex]) {
            assert_eq!(all.iter().filter(|&&s| s == spell).count(), 1, "{spell:?}");
        }
        let none: &[&str] = &[];
        for (base, shift, button, expected, gear) in [
            (None, false, Left, Punch, none),
            (None, true, Left, Punch, none),
            (None, false, Left, Sword, &["A01", "B01"]),
            (None, true, Left, Sword, &["A01", "B01"]),
            (None, false, Right, Knife, &["A01", "B01"]),
            (None, false, Right, Block, &["A01", "H01"]),
            (None, true, Right, Block, &["A01", "H01"]),
            (None, true, Left, Axe, &["I01"]),
            (None, true, Right, Pick, &["I02"]),
            (None, false, Left, Bow, &["C01", "D01"]),
            (Some(Digit1), true, Right, Cast(Orb), none),
            (Some(Digit1), false, Right, Cast(Orb), &["C01", "D01"]),
            (Some(Digit2), true, Left, Cast(Fire), none),
        ] {
            let mut app = controls();
            tick(&mut app, &[], &[]);
            for id in gear {
                app.world_mut().resource_mut::<Game>().0.server.equip(0, id);
            }
            tick(&mut app, &[], &[]);
            if let Some(key) = base {
                tick(&mut app, &[key], &[]);
            }
            tick(&mut app, if shift { &[ShiftLeft] } else { &[] }, &[button]);
            tick(&mut app, &[], &[button]);
            let f = &game(&app).server.snapshot().play.as_ref().unwrap().fighters[0];
            assert_eq!(f.gesture.action, Some(expected));
            assert!(app.world().resource::<Session>().queued.is_none());
        }
    }

    #[test]
    fn each_base_casts_three_distinct_forms_through_native_inputs() {
        use KeyCode::*;
        use MouseButton::*;
        for (base, expected) in [
            [Beam, Orb, Nova],
            [Fire, Spark, Inferno],
            [Chain, Burst, Strike],
            [Shield, Wall, Dome],
            [Link, Mend, Revive],
            [Push, Gust, Vortex],
            [Ice, Flash, Lance],
        ]
        .into_iter()
        .enumerate()
        {
            let slot = base % 5;
            let digit = [Digit1, Digit2, Digit3, Digit4, Digit5][slot];
            for (variant, spell) in expected.into_iter().enumerate() {
                let mut app = controls();
                let slots = std::array::from_fn(|i| (base + i + 7 - slot) % 7);
                assert!(valid(&slots));
                app.world_mut().resource_mut::<Session>().slots = slots;
                tick(&mut app, &[digit], &[]);
                let button = if variant == 1 { [Right] } else { [Left] };
                let (keys, buttons): (&[KeyCode], &[MouseButton]) = if variant == 2 {
                    (&[Space], &[])
                } else {
                    (&[], &button)
                };
                tick(&mut app, keys, buttons);
                assert!(app.world().resource::<Session>().queued.is_none());
                let mut appeared = false;
                for age in 1..=60 {
                    let s = game(&app).server.snapshot();
                    if age <= 10 {
                        assert_eq!(
                            s.play.as_ref().unwrap().fighters[0].gesture.action,
                            Some(Cast(spell))
                        );
                    }
                    appeared |= s.effects.iter().any(|e| match e.kind {
                        Shot(s) | Ray(s) | Wave(s) | Ward(s) | Hit(s) => s == spell && e.owner == 0,
                        _ => false,
                    });
                    if age < 10 {
                        tick(&mut app, keys, buttons);
                    } else {
                        tick(&mut app, &[], &[]);
                    }
                }
                assert!(appeared, "no effect from {} / {spell:?}", BASES[base]);
            }
        }
    }

    /// The training grounds with their costs, and a book with every page in hand.
    fn paying(slots: [usize; 5]) -> App {
        let mut app = controls();
        tick(&mut app, &[], &[]);
        app.world_mut().resource_mut::<Session>().slots = slots;
        let server = &mut app.world_mut().resource_mut::<Game>().0.server;
        *server = Server::grounds(35);
        let gear = &mut server.stage().1.fighters[0].gear;
        gear.equip(items::index("G02").unwrap());
        gear.book = items::PAGES.map(items::Page::new).to_vec();
        app
    }
    fn logged(app: &App, text: &str) -> bool {
        session(app).log.iter().any(|(line, _)| line == text)
    }
    #[test]
    fn the_breath_page_changes_fire_on_space_until_it_crumbles() {
        let mut app = paying(DEFAULT);
        let mut page = items::Page::new(items::BREATH_PAGE);
        page.uses = 1;
        let gear = &mut app
            .world_mut()
            .resource_mut::<Game>()
            .into_inner()
            .0
            .server
            .stage()
            .1
            .fighters[0]
            .gear;
        gear.book.push(page);
        assert_eq!(forms(1, gear), [Fire, Spark, Breath]);
        tick(&mut app, &[KeyCode::Digit2], &[]);
        let mut flames = 0;
        for _ in 0..50 {
            tick(&mut app, &[KeyCode::Space], &[]);
            if game(&app)
                .server
                .snapshot()
                .effects
                .iter()
                .any(|e| e.owner == 0 && e.kind == Ray(Breath))
            {
                flames += 1;
            }
        }
        assert!(flames > 10);
        assert_eq!(me(&app).gear.runes()[1], 99);
        assert_eq!(forms(1, &me(&app).gear), FORMS[1]);
        assert!(logged(&app, "Your Breath page crumbles"));
    }
    #[test]
    fn every_form_plays_at_every_level_through_the_keys_and_pays() {
        use MouseButton::*;
        for base in 0..BASES.len() {
            for (input, &spell) in FORMS[base].iter().enumerate() {
                for level in 1..=3 {
                    let mut app = paying(std::array::from_fn(|i| (base + i) % 7));
                    for _ in 0..level {
                        tick(&mut app, &[KeyCode::Digit1], &[]);
                        tick(&mut app, &[], &[]);
                    }
                    let mut most = 0;
                    for t in 0..170 {
                        let (keys, buttons): (&[KeyCode], &[MouseButton]) = match input {
                            _ if t >= 80 => (&[], &[]),
                            0 => (&[], &[Left]),
                            1 => (&[], &[Right]),
                            _ => (&[KeyCode::Space], &[]),
                        };
                        tick(&mut app, keys, buttons);
                        let fx = &game(&app).server.snapshot().effects;
                        let mine = fx.iter().filter(|e| {
                            e.owner == 0
                                && matches!(e.kind, Shot(s) | Ray(s) | Wave(s) | Ward(s) | Hit(s) if s == spell)
                        });
                        most = mine.map(|e| e.stack).fold(most, u8::max);
                    }
                    assert_eq!(most, level, "{spell:?}");
                    let spent = 100 - me(&app).gear.runes()[base];
                    let cost = game(&app).server.snapshot().balance().rune_cost(level);
                    assert!(
                        spent >= cost && spent % cost == 0,
                        "{spell:?} {level}: {spent}"
                    );
                    if let Some(page) = spell.page() {
                        let page = me(&app).gear.book.iter().find(|p| p.item == page);
                        let fresh = items::PAGES.map(|id| items::Page::new(id).uses);
                        assert!(fresh.iter().any(|n| Some(*n) > page.map(|p| p.uses)));
                    }
                    assert!(session(&app).log.is_empty(), "{:?}", session(&app).log);
                }
            }
        }
    }
    #[test]
    fn middle_mouse_casts_the_queued_element_on_oneself() {
        use KeyCode::*;
        use MouseButton::Middle;
        let mut app = paying([1, 4, 0, 5, 2]);
        tick(&mut app, &[], &[Middle]);
        assert!(logged(&app, "Queue an element first: 1 to 5"));
        let stage = |app: &mut App, hp| {
            let g = &mut app.world_mut().resource_mut::<Game>().0;
            g.server.stage().0[0].hp = hp;
        };
        stage(&mut app, 20.);
        for keys in [&[Digit2][..], &[], &[Digit2], &[]] {
            tick(&mut app, keys, &[]);
        }
        tick(&mut app, &[], &[Middle]);
        assert_eq!(game(&app).server.snapshot().actors[0].hp, 33.);
        assert_eq!(me(&app).gear.runes()[4], 97);
        assert!(session(&app).queued.is_none());
        for (key, line) in [
            (Digit3, "Arcane does nothing on yourself"),
            (Digit1, "You are dry and warm"),
        ] {
            for _ in 0..30 {
                tick(&mut app, &[], &[]);
            }
            tick(&mut app, &[key], &[]);
            tick(&mut app, &[], &[Middle]);
            assert!(logged(&app, line), "{line}");
        }
        assert_eq!(me(&app).gear.runes()[0], 100);
    }
    #[test]
    fn refusals_reach_the_log_and_pages_move_by_clicks() {
        use KeyCode::*;
        use MouseButton::*;
        let mut app = paying([1, 4, 0, 5, 2]);
        let set = |app: &mut App, f: fn(&mut Gear)| {
            let g = &mut app.world_mut().resource_mut::<Game>().0;
            f(&mut g.server.stage().1.fighters[0].gear);
        };
        set(&mut app, |g| g.pack[0].runes[1] = 0);
        tick(&mut app, &[Digit1], &[]);
        tick(&mut app, &[], &[Left]);
        assert!(logged(&app, "Not enough fire runes"));
        set(&mut app, |g| {
            g.pack[0].runes[1] = 50;
            g.book.remove(0);
        });
        tick(&mut app, &[Digit1], &[]);
        tick(&mut app, &[Space], &[]);
        assert!(logged(&app, "No Inferno page in the book you hold"));
        tick(&mut app, &[KeyI], &[]);
        point_at(&mut app, Spot::Leaf(Shelf::Held, 0));
        tick(&mut app, &[], &[Left]);
        tick(&mut app, &[], &[]);
        assert_eq!((me(&app).gear.book.len(), me(&app).gear.pack.len()), (4, 2));
        point_at(&mut app, Spot::Packed(1));
        tick(&mut app, &[], &[Left]);
        tick(&mut app, &[], &[]);
        assert_eq!((me(&app).gear.book.len(), me(&app).gear.pack.len()), (5, 1));
        // The bag opens over the pack.
        point_at(&mut app, Spot::Packed(0));
        tick(&mut app, &[], &[Left]);
        tick(&mut app, &[], &[]);
        point_at(&mut app, Spot::Rune(3));
        tick(&mut app, &[], &[Right]);
        tick(&mut app, &[], &[]);
        point_at(&mut app, Spot::Deed(0));
        tick(&mut app, &[], &[Left]);
        tick(&mut app, &[], &[]);
        assert_eq!(me(&app).gear.runes()[3], 75);
        // A full pack leaves the item on the ground.
        set(&mut app, |g| {
            while g.pack.len() < items::PACK_SLOTS {
                g.pack.push(items::Thing::new(items::index("U05").unwrap()));
            }
        });
        let gem = items::index("W01").unwrap();
        app.world_mut()
            .resource_mut::<Game>()
            .0
            .server
            .stand_on(gem);
        tick(&mut app, &[KeyF], &[]);
        assert!(logged(&app, "Your pack is full"));
    }

    fn gear(app: &mut App) -> &mut Gear {
        let g = &mut app.world_mut().resource_mut::<Game>().into_inner().0;
        g.shown = None;
        &mut g.server.stage().1.fighters[0].gear
    }
    fn thing(id: &str) -> items::Thing {
        items::Thing::new(items::index(id).unwrap())
    }
    #[track_caller]
    fn click(app: &mut App, spot: Spot, button: MouseButton) {
        point_at(app, spot);
        tick(app, &[], &[button]);
        tick(app, &[], &[]);
        tick(app, &[], &[]);
    }
    /// Press on a thing, move, and let go over a part of the UI or the open ground.
    #[track_caller]
    fn haul(app: &mut App, from: Spot, to: Option<Spot>) {
        let left = &[MouseButton::Left];
        point_at(app, from);
        tick(app, &[], left);
        match to {
            Some(to) => point_at(app, to),
            None => point(app, FIELD),
        }
        tick(app, &[], left);
        assert!(session(app).drag.unwrap().moved);
        for _ in 0..3 {
            tick(app, &[], &[]);
        }
        assert!(session(app).drag.is_none());
    }
    /// Choose a line of the right-click list by its verb.
    #[track_caller]
    fn choose(app: &mut App, spot: Spot, verb: &str) {
        click(app, spot, MouseButton::Right);
        let menu = session(app).menu.as_ref().unwrap();
        let i = menu.deeds.iter().position(|d| d.0 == verb).expect(verb);
        click(app, Spot::Deed(i), MouseButton::Left);
        assert!(session(app).menu.is_none());
    }
    fn lies(app: &App, id: &str) -> usize {
        let item = items::index(id).unwrap();
        let play = game(app).server.snapshot().play.as_ref().unwrap();
        let chunks = play.chunks().filter(|_| id == "U05").count();
        chunks + play.items.iter().filter(|l| l.item == item).count()
    }
    /// Paying, with the pack open and nothing loose around.
    fn packing(more: &[&str]) -> App {
        let mut app = paying([1, 4, 0, 5, 2]);
        let g = &mut app.world_mut().resource_mut::<Game>().into_inner().0;
        g.server.stage().1.items.clear();
        gear(&mut app).pack.extend(more.iter().map(|id| thing(id)));
        tick(&mut app, &[KeyCode::KeyI], &[]);
        tick(&mut app, &[], &[]);
        app
    }
    #[test]
    fn the_pack_wears_stows_uses_and_drops_by_click_list_and_drag() {
        use MouseButton::Left;
        let item = |id| items::index(id);
        let mut app = packing(&["K03", "A01", "U05", "T01"]);
        let main = |app: &App| me(app).gear.worn[MAIN];
        // Wear by click, list and drag. Stow the same three ways.
        click(&mut app, Spot::Packed(2), Left);
        assert_eq!(main(&app), item("A01"));
        for way in 0..3 {
            click(&mut app, Spot::Tab(Screen::Worn), Left);
            match way {
                0 => click(&mut app, Spot::Worn(MAIN), Left),
                1 => choose(&mut app, Spot::Worn(MAIN), "Pack"),
                _ => haul(&mut app, Spot::Worn(MAIN), Some(Spot::Tab(Screen::Pack))),
            }
            assert_eq!(main(&app), None, "{way}");
            if way < 2 {
                click(&mut app, Spot::Tab(Screen::Pack), Left);
            }
            assert_eq!(session(&app).screen, Some(Screen::Pack));
            let place = |app: &App| {
                let pack = &me(app).gear.pack;
                pack.iter().position(|t| Some(t.item) == item("A01"))
            };
            let place = Spot::Packed(place(&app).unwrap());
            match way {
                0 => choose(&mut app, place, "Wear"),
                _ => haul(&mut app, place, Some(Spot::Tab(Screen::Worn))),
            }
            assert_eq!(main(&app), item("A01"), "{way}");
            // Dragging over the tab opened it.
            if way > 0 {
                click(&mut app, Spot::Tab(Screen::Pack), Left);
            }
        }
        // Use: a click drinks one.
        let g = &mut app.world_mut().resource_mut::<Game>().into_inner().0;
        g.server.stage().0[0].hp = 30.;
        let pack = &me(&app).gear.pack;
        let at = pack.iter().position(|t| Some(t.item) == item("T01"));
        click(&mut app, Spot::Packed(at.unwrap()), Left);
        assert!(
            !me(&app)
                .gear
                .pack
                .iter()
                .any(|t| Some(t.item) == item("T01"))
        );
        assert!(logged(&app, &format!("Drank {}", thing("T01").info().name)));
        // Drop: from the list, and by letting go over the ground.
        let find = |app: &App, id| {
            let pack = &me(app).gear.pack;
            Spot::Packed(pack.iter().position(|t| Some(t.item) == item(id)).unwrap())
        };
        let stone = find(&app, "U05");
        choose(&mut app, stone, "Drop");
        assert_eq!(lies(&app, "U05"), 1);
        let armor = find(&app, "K03");
        haul(&mut app, armor, None);
        assert_eq!(lies(&app, "K03"), 1);
        click(&mut app, Spot::Tab(Screen::Worn), Left);
        haul(&mut app, Spot::Worn(MAIN), None);
        assert_eq!((main(&app), lies(&app, "A01")), (None, 1));
        assert_eq!(me(&app).gear.pack.len(), 1);
    }
    #[test]
    fn tools_move_between_pack_belt_and_hand_by_click_list_and_drag() {
        use MouseButton::Left;
        let item = |id| items::index(id);
        let mut app = packing(&["I02", "I07", "A01"]);
        let belt = |app: &App| me(app).gear.belt[PICKAXE];
        let hand = |app: &App| me(app).gear.worn[MAIN];
        let place = |app: &App, id| {
            let pack = &me(app).gear.pack;
            Spot::Packed(pack.iter().position(|t| Some(t.item) == item(id)).unwrap())
        };
        // A click hangs it. The one that was there takes its place in the pack.
        let from = place(&app, "I02");
        click(&mut app, from, Left);
        assert_eq!((belt(&app), hand(&app)), (item("I02"), None));
        let from = place(&app, "I07");
        click(&mut app, from, Left);
        assert_eq!(belt(&app), item("I07"));
        // The list puts it in the hand instead.
        let from = place(&app, "I02");
        choose(&mut app, from, "Hold");
        assert_eq!((belt(&app), hand(&app)), (item("I07"), item("I02")));
        for way in 0..3 {
            click(&mut app, Spot::Tab(Screen::Worn), Left);
            match way {
                0 => click(&mut app, Spot::Belt(PICKAXE), Left),
                1 => choose(&mut app, Spot::Belt(PICKAXE), "Pack"),
                _ => {
                    let to = Some(Spot::Tab(Screen::Pack));
                    haul(&mut app, Spot::Belt(PICKAXE), to);
                }
            }
            assert_eq!(belt(&app), None, "{way}");
            if way < 2 {
                click(&mut app, Spot::Tab(Screen::Pack), Left);
            }
            let from = place(&app, "I07");
            match way {
                0 => choose(&mut app, from, "Hang"),
                _ => haul(&mut app, from, Some(Spot::Tab(Screen::Worn))),
            }
            assert_eq!(belt(&app), item("I07"), "{way}");
            if way > 0 {
                click(&mut app, Spot::Tab(Screen::Pack), Left);
            }
        }
        // A sword has no place on the belt.
        let from = place(&app, "A01");
        haul(&mut app, from, Some(Spot::Tab(Screen::Worn)));
        assert_eq!(hand(&app), item("A01"));
        haul(&mut app, Spot::Belt(PICKAXE), None);
        assert_eq!((belt(&app), lies(&app, "I07")), (None, 1));
        place(&app, "I02");
    }
    #[test]
    fn pages_move_both_ways_between_pack_and_every_book() {
        use MouseButton::Left;
        let mut app = packing(&["G04", "X01"]);
        gear(&mut app).book.truncate(2);
        let held = |app: &App| me(app).gear.book.len();
        let travel = |app: &App| {
            let pack = &me(app).gear.pack;
            pack.iter()
                .find(|t| t.info().id == "G04")
                .unwrap()
                .pages
                .len()
        };
        let loose = |app: &App| {
            let pack = &me(app).gear.pack;
            pack.iter().filter(|t| t.info().kind == Kind::Page).count()
        };
        click(&mut app, Spot::Packed(1), Left);
        assert_eq!(session(&app).opened(&me(&app).gear), Some(1));
        let now = |app: &App| (loose(app), held(app), travel(app));
        assert_eq!(now(&app), (1, 2, 0));
        // Drag: pack to held, held to travel, travel to pack, pack to travel, travel to held.
        haul(&mut app, Spot::Packed(2), Some(Spot::Leaf(Shelf::Held, 4)));
        assert_eq!(now(&app), (0, 3, 0));
        let into = Spot::Leaf(Shelf::Packed(1), 9);
        haul(&mut app, Spot::Leaf(Shelf::Held, 0), Some(into));
        assert_eq!(now(&app), (0, 2, 1));
        let first = Spot::Leaf(Shelf::Packed(1), 0);
        haul(&mut app, first, Some(Spot::Panel));
        assert_eq!(now(&app), (1, 2, 0));
        haul(&mut app, Spot::Packed(2), Some(Spot::Packed(1)));
        assert_eq!(now(&app), (0, 2, 1));
        haul(&mut app, first, Some(Spot::Case(Case::Book(Shelf::Held))));
        assert_eq!(now(&app), (0, 3, 0));
        // Click and list.
        click(&mut app, Spot::Leaf(Shelf::Held, 0), Left);
        assert_eq!(now(&app), (1, 2, 0));
        choose(&mut app, Spot::Packed(2), "Put in");
        assert_eq!(now(&app), (0, 3, 0));
        choose(&mut app, Spot::Leaf(Shelf::Held, 0), "Take out");
        assert_eq!(now(&app), (1, 2, 0));
        // Out onto the ground, and closing.
        haul(&mut app, Spot::Leaf(Shelf::Held, 0), None);
        assert_eq!(now(&app), (1, 1, 0));
        let play = game(&app).server.snapshot().play.as_ref().unwrap();
        assert_eq!(play.items.len(), 1);
        click(&mut app, Spot::Shut, Left);
        assert_eq!(session(&app).opened(&me(&app).gear), None);
        assert!(session(&app).log.iter().all(|l| l.0.starts_with("Dropped")));
    }
    #[test]
    fn a_full_book_and_a_full_pack_refuse_and_lose_nothing() {
        use MouseButton::Left;
        let mut app = packing(&["X01", "G04"]);
        let before = me(&app).gear.clone();
        assert_eq!(before.book.len(), before.held_limit());
        click(&mut app, Spot::Packed(1), Left);
        // The held book is full, so the click finds the travel book.
        assert_eq!(me(&app).gear.pack.len(), 2);
        gear(&mut app).clone_from(&before);
        haul(&mut app, Spot::Packed(1), Some(Spot::Leaf(Shelf::Held, 0)));
        assert!(logged(&app, "No room in that book"));
        assert_eq!(me(&app).gear, before);
        // A full pack takes neither a page nor a worn item.
        let stones = items::PACK_SLOTS - before.pack.len();
        gear(&mut app)
            .pack
            .extend((0..stones).map(|_| thing("U05")));
        let before = me(&app).gear.clone();
        click(&mut app, Spot::Leaf(Shelf::Held, 0), Left);
        assert!(logged(&app, "Your pack is full"));
        assert_eq!(me(&app).gear, before);
        click(&mut app, Spot::Packed(2), Left);
        haul(
            &mut app,
            Spot::Leaf(Shelf::Held, 0),
            Some(Spot::Leaf(Shelf::Packed(2), 0)),
        );
        // From book to book needs no room in the pack.
        let now = &me(&app).gear;
        let (from, to) = (&now.book, &now.pack[2].pages);
        assert_eq!((from.len(), to.len()), (before.book.len() - 1, 1));
        assert_eq!((to[0], now.pack.len()), (before.book[0], items::PACK_SLOTS));
        // A full book still refuses.
        let page = before.book[0];
        gear(&mut app).pack[2].pages = vec![page; 24];
        let before = me(&app).gear.clone();
        haul(
            &mut app,
            Spot::Leaf(Shelf::Held, 0),
            Some(Spot::Leaf(Shelf::Packed(2), 0)),
        );
        assert!(logged(&app, "No room in that book"));
        assert_eq!(me(&app).gear, before);
        click(&mut app, Spot::Tab(Screen::Worn), Left);
        click(&mut app, Spot::Worn(OFF), Left);
        assert_eq!(me(&app).gear, before);
        assert_eq!(
            game(&app)
                .server
                .snapshot()
                .play
                .as_ref()
                .unwrap()
                .items
                .len(),
            0
        );
    }
    #[test]
    fn a_page_drops_from_any_book_while_the_pack_is_full() {
        let mut app = packing(&["G04"]);
        let page = |id, uses| items::Page {
            uses,
            ..items::Page::new(id)
        };
        for way in 0..4 {
            let g = gear(&mut app);
            g.book = vec![page("X01", 5), page("X02", 7)];
            g.pack[1].pages = vec![page("X04", 1), page("X05", 2)];
            while g.pack.len() < items::PACK_SLOTS {
                g.pack.push(thing("U05"));
            }
            let mut left = g.clone();
            game_mut(&mut app).server.stage().1.items.clear();
            tick(&mut app, &[], &[]);
            // The open book on the panel is the travel book.
            if session(&app).open.is_none() {
                click(&mut app, Spot::Packed(1), MouseButton::Left);
            }
            let (from, gone) = if way % 2 == 0 {
                (Spot::Leaf(Shelf::Held, 1), left.book.remove(1))
            } else {
                (
                    Spot::Leaf(Shelf::Packed(1), 0),
                    left.pack[1].pages.remove(0),
                )
            };
            if way < 2 {
                haul(&mut app, from, None);
            } else {
                choose(&mut app, from, "Drop");
            }
            assert_eq!(me(&app).gear, left, "{way}");
            let play = game(&app).server.snapshot().play.as_ref().unwrap();
            let lies: Vec<_> = play.items.iter().map(|l| (l.item, l.uses)).collect();
            assert_eq!(lies, [(gone.item, gone.uses)], "{way}");
        }
    }
    #[test]
    fn an_empty_bar_asks_for_shift_until_it_is_released() {
        use KeyCode::*;
        let mut app = ready(&[], 0);
        let word = |app: &App| {
            let word = crate::ui::hud::strain_word(me(app), &session(app).keys);
            word.trim_end().to_string()
        };
        game_mut(&mut app).server.stage().1.fighters[0].stamina = 2.;
        for _ in 0..20 {
            tick(&mut app, &[KeyA, ShiftLeft], &[]);
        }
        assert_eq!((me(&app).stamina, &*word(&app)), (0., "Release Shift"));
        for _ in 0..180 {
            tick(&mut app, &[KeyA, ShiftLeft], &[]);
            assert_eq!(word(&app), "Release Shift");
        }
        assert!(me(&app).stamina > 25. && !me(&app).tired);
        tick(&mut app, &[KeyA], &[]);
        assert_eq!(word(&app), "");
        // Let go while still winded, the bar says only that.
        game_mut(&mut app).server.stage().1.fighters[0].stamina = 1.;
        for _ in 0..20 {
            tick(&mut app, &[KeyA, ShiftLeft], &[]);
        }
        tick(&mut app, &[KeyA], &[]);
        assert_eq!(word(&app), "Winded");
    }
    #[test]
    fn part_of_a_rune_stack_is_dropped_from_the_bag() {
        let mut app = packing(&[]);
        click(&mut app, Spot::Packed(0), MouseButton::Left);
        choose(&mut app, Spot::Rune(4), "Drop 25");
        assert_eq!(me(&app).gear.runes()[4], 75);
        haul(&mut app, Spot::Rune(4), None);
        assert_eq!(me(&app).gear.runes()[4], 50);
        gear(&mut app).pack[0].runes[4] = 20;
        choose(&mut app, Spot::Rune(4), "Drop all");
        assert_eq!(me(&app).gear.runes()[4], 0);
        // Nothing left to pick up with the mouse.
        click(&mut app, Spot::Rune(4), MouseButton::Right);
        assert!(session(&app).menu.is_none());
        let play = game(&app).server.snapshot().play.as_ref().unwrap();
        let life = items::index(RUNES[4]).unwrap();
        let lie = play.items.iter().filter(|l| l.item == life);
        assert_eq!(lie.map(|l| l.count).sum::<u16>(), 70);
    }
    #[test]
    fn every_refusal_is_shown_once_while_the_key_stays_down() {
        use KeyCode::*;
        use MouseButton::*;
        type Setup = fn(&mut App);
        let fighter = |app: &mut App, f: fn(&mut Fighter)| {
            let g = &mut app.world_mut().resource_mut::<Game>().into_inner().0;
            f(&mut g.server.stage().1.fighters[0]);
        };
        let none: Setup = |_| {};
        let cases: [(&[KeyCode], &[KeyCode], &[MouseButton], Setup, Refusal); 9] = [
            (
                &[Digit1],
                &[],
                &[Left],
                |a| gear(a).pack[0].runes[1] = 0,
                Refusal::Runes(1),
            ),
            (
                &[Digit1],
                &[Space],
                &[],
                |a| gear(a).book.clear(),
                Refusal::Page(Inferno),
            ),
            (&[], &[], &[Right], |a| wear(a, &["H01"]), Refusal::Guard),
            (&[], &[KeyD, ControlLeft], &[], none, Refusal::Tired),
            (
                &[],
                &[KeyF],
                &[],
                |a| {
                    let log = thing("U06");
                    gear(a).pack.resize(items::PACK_SLOTS, log);
                    let g = &mut a.world_mut().resource_mut::<Game>().into_inner().0;
                    g.server.stand_on(items::index("W01").unwrap());
                },
                Refusal::PackFull,
            ),
            (&[Digit3], &[], &[Middle], none, Refusal::SelfCast(0)),
            (&[Digit2], &[], &[Middle], none, Refusal::Needless(4)),
            (&[Digit1], &[], &[Middle], none, Refusal::Needless(1)),
            (&[], &[], &[], none, Refusal::BookFull),
        ];
        for (queue, keys, buttons, setup, why) in cases {
            let mut app = paying([1, 4, 0, 5, 2]);
            setup(&mut app);
            match why {
                Refusal::Guard => fighter(&mut app, |f| (f.stamina, f.broken) = (0., true)),
                Refusal::Tired => fighter(&mut app, |f| f.stamina = 5.),
                Refusal::BookFull => {
                    gear(&mut app).pack.push(thing("X01"));
                    tick(&mut app, &[KeyI], &[]);
                    click(&mut app, Spot::Packed(1), Left);
                }
                _ => {}
            }
            tick(&mut app, queue, &[]);
            for _ in 0..25 {
                tick(&mut app, keys, buttons);
            }
            let text = reason(why);
            let shown = session(&app).log.iter().filter(|l| l.0 == text).count();
            assert_eq!(shown, 1, "{text}: {:?}", session(&app).log);
        }
    }
    #[test]
    fn two_blink_rings_count_down_on_their_own() {
        use KeyCode::*;
        let mut app = paying([1, 4, 0, 5, 2]);
        let blink = items::index(BLINK_RING);
        for slot in RINGS {
            gear(&mut app).worn[slot] = blink;
        }
        let left = |app: &App| [0, 1].map(|n| me(app).ring_cooldown(n).unwrap().0);
        tick(&mut app, &[KeyX], &[]);
        assert_eq!(left(&app), [BLINK_TICKS, 0]);
        for _ in 0..120 {
            tick(&mut app, &[], &[]);
        }
        assert_eq!(left(&app), [BLINK_TICKS - 120, 0]);
        tick(&mut app, &[KeyC], &[]);
        assert_eq!(left(&app), [BLINK_TICKS - 121, BLINK_TICKS]);
    }
    #[test]
    fn a_missing_page_is_marked_only_after_space() {
        use KeyCode::*;
        let mut app = paying([1, 4, 0, 5, 2]);
        gear(&mut app).book.clear();
        for keys in [&[Digit1][..], &[], &[Digit1], &[]] {
            tick(&mut app, keys, &[]);
        }
        assert!(session(&app).denied.is_none());
        tick(&mut app, &[Space], &[]);
        tick(&mut app, &[], &[]);
        assert!(session(&app).denied.is_some_and(|d| (d.0, d.1) == (0, 2)));
        app.world_mut().resource_mut::<Session>().age(1.);
        assert!(session(&app).denied.is_none());
        // Nova needs none.
        tick(&mut app, &[Digit3], &[]);
        tick(&mut app, &[Space], &[]);
        tick(&mut app, &[], &[]);
        assert!(session(&app).denied.is_none());
    }
    #[test]
    fn ring_seconds_count_down_on_the_slot() {
        let mut app = paying([1, 4, 0, 5, 2]);
        wear(&mut app, &["P08"]);
        let slot = (0..2).find(|&n| me(&app).gear.blinks(n)).unwrap();
        let left = |app: &App| me(app).ring_cooldown(slot).unwrap().0.div_ceil(60);
        assert_eq!(left(&app), 0);
        let key = [KeyCode::KeyX, KeyCode::KeyC][slot];
        tick(&mut app, &[key], &[]);
        let full = left(&app);
        assert_eq!(full, 5);
        for second in 1..=full {
            for _ in 0..60 {
                tick(&mut app, &[], &[]);
            }
            assert_eq!(left(&app), full - second);
        }
    }
    #[test]
    fn counts_follow_casting_and_a_page_wears_until_it_crumbles() {
        use KeyCode::*;
        let mut app = paying([1, 4, 0, 5, 2]);
        gear(&mut app).book = vec![items::Page {
            uses: 2,
            ..items::Page::new("X01")
        }];
        let shown = |app: &App| {
            let gear = &me(app).gear;
            (gear.runes()[1], gear.page_for(Inferno).map(|p| p.uses))
        };
        for (level, expected) in [(1, (99, Some(1))), (3, (92, None))] {
            for _ in 0..level {
                tick(&mut app, &[Digit1], &[]);
                tick(&mut app, &[], &[]);
            }
            tick(&mut app, &[Space], &[]);
            for _ in 0..120 {
                tick(&mut app, &[], &[]);
            }
            assert_eq!(shown(&app), expected);
        }
        let line = format!("Your {} crumbles", thing("X01").info().name);
        assert!(logged(&app, &line));
    }
    #[test]
    fn using_the_panels_never_casts_or_strikes() {
        use MouseButton::*;
        let mut app = packing(&["G04", "X01", "K03"]);
        gear(&mut app).book.truncate(2);
        tick(&mut app, &[KeyCode::Digit1], &[]);
        click(&mut app, Spot::Packed(1), Left);
        let still = |app: &App| {
            assert_eq!(session(app).queued, Some(0));
            assert!(me(app).gesture.action.is_none());
            assert_eq!(me(app).gear.runes()[1], 100);
        };
        let spots = [
            Spot::Case(Case::Book(Shelf::Held)),
            Spot::Case(Case::Book(Shelf::Packed(1))),
            Spot::Leaf(Shelf::Packed(1), 20),
            Spot::Leaf(Shelf::Held, 5),
            Spot::Panel,
            Spot::Console,
        ];
        for spot in spots {
            for button in [Left, Right, Middle] {
                click(&mut app, spot, button);
                still(&app);
            }
        }
        // Letting go over the world, or coming back, is no click either.
        haul(&mut app, Spot::Packed(3), None);
        still(&app);
        haul(&mut app, Spot::Packed(2), Some(Spot::Element(2)));
        still(&app);
        // Escape puts a dragged thing back.
        point_at(&mut app, Spot::Packed(2));
        tick(&mut app, &[], &[Left]);
        point(&mut app, FIELD);
        tick(&mut app, &[], &[Left]);
        tick(&mut app, &[KeyCode::Escape], &[Left]);
        for _ in 0..3 {
            tick(&mut app, &[], &[Left]);
        }
        tick(&mut app, &[], &[]);
        still(&app);
        assert!(session(&app).drag.is_none() && game(&app).playing);
        assert_eq!(me(&app).gear.pack.len(), 3);
    }

    #[test]
    fn runes_stack_to_three_replace_and_are_spent_by_a_cast() {
        use KeyCode::*;
        use MouseButton::Left;
        let mut app = controls();
        tick(&mut app, &[], &[]);
        let queue = |app: &App| {
            let p = app.world().resource::<Session>();
            (p.queued, p.stack)
        };
        for (key, expected) in [
            (Digit1, (Some(0), 1)),
            (Digit1, (Some(0), 2)),
            (Digit1, (Some(0), 3)),
            (Digit1, (Some(0), 3)),
            (Digit3, (Some(2), 1)),
            (Digit1, (Some(0), 1)),
            (Digit1, (Some(0), 2)),
            (Backspace, (None, 1)),
            (Digit1, (Some(0), 1)),
            (Digit1, (Some(0), 2)),
            (Digit1, (Some(0), 3)),
        ] {
            tick(&mut app, &[key], &[]);
            assert_eq!(queue(&app), expected);
            tick(&mut app, &[], &[]);
        }
        tick(&mut app, &[], &[Left]);
        assert_eq!(queue(&app), (None, 1));
        for _ in 0..12 {
            tick(&mut app, &[], &[Left]);
        }
        let beam = |app: &App| {
            let fx = &game(app).server.snapshot().effects;
            fx.iter().find(|v| v.kind == Ray(Beam)).map(|v| v.stack)
        };
        assert_eq!(beam(&app), Some(3));
        // The next cast needs its own runes.
        tick(&mut app, &[Digit1], &[Left]);
        assert_eq!(beam(&app), Some(3));
        for _ in 0..50 {
            tick(&mut app, &[], &[]);
        }
        for _ in 0..12 {
            tick(&mut app, &[], &[Left]);
        }
        assert_eq!(beam(&app), Some(1));
    }
    #[test]
    fn take_drop_and_reset_through_the_keyboard() {
        use KeyCode::*;
        let mut app = controls();
        tick(&mut app, &[], &[]);
        let start = items::layout();
        let near = |app: &App| {
            let s = game(app).server.snapshot();
            let play = s.play.as_ref().unwrap();
            bellward_effects::sim::play::nearest(&play.items, s.actors[0].at, s.actors[0].lift)
                .map(|i| play.items[i].item)
        };
        let worn = |app: &App| {
            let s = game(app).server.snapshot();
            s.play.as_ref().unwrap().fighters[0].gear.clone()
        };
        // A tool would go to the belt, so it is a sword.
        let sword = items::index("A01").unwrap();
        app.world_mut()
            .resource_mut::<Game>()
            .0
            .server
            .stand_on(sword);
        let item = near(&app).unwrap();
        tick(&mut app, &[KeyF], &[]);
        assert!(worn(&app).worn.contains(&Some(item)));
        tick(&mut app, &[], &[]);
        tick(&mut app, &[KeyG], &[]);
        assert_eq!(worn(&app), Gear::default());
        tick(&mut app, &[], &[]);
        tick(&mut app, &[KeyF], &[]);
        tick(&mut app, &[KeyR], &[]);
        let kit = worn(&app);
        assert!(kit.worn.iter().all(Option::is_none) && kit.runes() == [START_RUNES; 7]);
        let s = game(&app).server.snapshot();
        assert_eq!(s.play.as_ref().unwrap().items, start);
        assert_eq!(s.actors[0].at, Vec2::ZERO);
    }

    #[test]
    fn a_second_button_during_a_remote_roll_survives_a_late_picture() {
        use KeyCode::*;
        use MouseButton::*;
        use bellward_effects::{
            link::sheet::{Folder, Ground, Sheet},
            net::{Host, Remote},
        };
        use std::{
            fs,
            process::Command,
            thread,
            time::{Duration, Instant},
        };
        if std::env::var_os("BELL_ROLL_TEST").is_none() {
            let dir = folder("roll");
            let test = std::thread::current();
            let result = Command::new(std::env::current_exe().unwrap())
                .args(["--exact", test.name().unwrap(), "--nocapture"])
                .env("XDG_DATA_HOME", &dir)
                .env("BELL_ROLL_TEST", "1")
                .status()
                .unwrap();
            fs::remove_dir_all(dir).unwrap();
            assert!(result.success());
            return;
        }
        let mut app = ready(&[], 0);
        let tokens = bellward_gate::Tokens::default();
        let key = tokens.make("Ash").unwrap();
        let mut sheet = Sheet::new("Ash", 0, vec![]);
        sheet.window = true;
        sheet.token = tokens.rows().pop();
        let files = Folder::open("brook", "test", true).unwrap();
        files.save_ground(&Ground::default()).unwrap();
        files.save(&sheet).unwrap();
        drop(files);
        let (mut world, mut server) = World::open_to("brook", "test", 0, false, Some(1)).unwrap();
        let mut host = Host::listen(&world, "127.0.0.1:0".parse().unwrap()).unwrap();
        let (addr, cert) = (host.address(), fs::read(&host.certificate).unwrap());
        let join = thread::spawn(move || {
            let mut display = Server::new(0);
            let remote = Remote::connect(addr, &cert, key, &mut display, &mut default()).unwrap();
            (display, remote)
        });
        let mut step = |server: &mut Server| {
            let pads = host.before(&mut world, server);
            server.play_step(pads);
            world.after(server);
            host.after(&world, server);
            thread::park_timeout(Duration::from_millis(3));
        };
        let end = Instant::now() + Duration::from_secs(20);
        while !join.is_finished() {
            assert!(Instant::now() < end);
            step(&mut server);
        }
        let (display, remote) = join.join().unwrap();
        game_mut(&mut app).server = display;
        game_mut(&mut app).shown = None;
        session_mut(&mut app).remote = Some(remote);
        server.endless(0, true);
        point(&mut app, FIELD);
        tick(&mut app, &[Digit1], &[]);
        for _ in 0..12 {
            tick(&mut app, &[], &[Left]);
            step(&mut server);
        }
        assert_eq!(session(&app).active, Some((0, Cast(Beam))));
        // No picture can acknowledge Ctrl before the second button arrives.
        tick(&mut app, &[ControlLeft], &[Left]);
        tick(&mut app, &[Digit1], &[Left]);
        tick(&mut app, &[], &[Left, Right]);
        assert!(session(&app).following.is_some());
        let (mut rolled, mut orb) = (false, false);
        for _ in 0..70 {
            step(&mut server);
            let f = server.snapshot().controlled();
            rolled |= f.roll > 0;
            orb |= rolled && f.roll == 0 && f.gesture.action == Some(Cast(Orb));
            tick(&mut app, &[], &[Left, Right]);
        }
        assert!(rolled && orb);
        assert_eq!(session(&app).active, Some((1, Cast(Orb))));
        drop(app);
        drop(host);
        world.try_close(&server).unwrap();
    }

    #[test]
    fn spatial_actions_cancel_held_inferno_until_a_new_press() {
        use KeyCode::*;
        for key in [KeyX, ControlLeft] {
            let mut app = ready(&["P08"], 0);
            tick(&mut app, &[Digit2], &[]);
            for _ in 0..11 {
                tick(&mut app, &[Space], &[]);
            }
            assert!(game(&app).server.snapshot().actors[0].charge > 0.);
            tick(&mut app, &[Space, key], &[]);
            assert!(app.world().resource::<Session>().active.is_none());
            for _ in 0..32 {
                tick(&mut app, &[Space], &[]);
                assert_eq!(game(&app).server.snapshot().actors[0].charge, 0.);
            }
            tick(&mut app, &[Digit2], &[]);
            assert!(
                !game(&app)
                    .server
                    .snapshot()
                    .effects
                    .iter()
                    .any(|v| matches!(v.kind, Shot(Inferno) | Hit(Inferno)))
            );
            tick(&mut app, &[Space], &[]);
            assert!(game(&app).server.snapshot().actors[0].charge > 0.);
        }
    }

    #[test]
    fn tapped_strike_targets_the_same_visible_guard_as_a_hold() {
        use KeyCode::*;
        let strike = |held: bool| {
            let mut app = controls();
            let mut session = app.world_mut().resource_mut::<Session>();
            session.slots[0] = 2;
            session.drill = 4;
            tick(&mut app, &[Digit1], &[]);
            let g = game(&app);
            let s = g.server.snapshot();
            let shield = s.effects.iter().find(|v| v.kind == Ward(Shield)).unwrap();
            let at = shield.a + shield.b * 0.71;
            let surface = Vec4::new(at.x, shield.roof(at).unwrap(), at.y, 1.);
            let row = |i: usize| Vec4::from_array(g.frame.uniforms[i]).dot(surface);
            let uv = Vec2::new(row(0), -row(1));
            let projected = g.frame.cam.strike_aim(uv, s);
            assert!(shield.roof(projected).is_some());
            assert!(shield.roof(g.frame.cam.mouse(uv, 0.)).is_none());
            let world = app.world_mut();
            let mut window = world.query::<&mut Window>().single_mut(world).unwrap();
            let cursor = (uv + Vec2::ONE) * 0.5 * window.size();
            window.set_cursor_position(Some(cursor));
            tick(&mut app, &[Space], &[]);
            let struck = |app: &App| {
                let s = game(app).server.snapshot();
                s.effects.iter().find(|e| e.kind == Hit(Strike)).copied()
            };
            // The hit comes after its warning, which marks the same place.
            let mut warned = 0;
            let mut hit = struck(&app);
            while hit.is_none() && warned < 60 {
                let s = game(&app).server.snapshot();
                let hand = s.play.as_ref().unwrap().fighters[0].gesture;
                let (mark, _, _) = hand.warns().unwrap();
                assert!(mark.distance(projected) < 0.001);
                warned += 1;
                tick(&mut app, if held { &[Space] } else { &[] }, &[]);
                hit = struck(&app);
            }
            let hit = hit.unwrap();
            assert!(warned > 3);
            assert!(hit.height > 0. && hit.a.distance(projected) < 0.001);
            hit.a
        };
        assert_eq!(strike(false), strike(true));
    }

    /// Holding Space must equal a server that is told to hold the third form.
    #[test]
    fn space_holds_the_third_form_of_every_element_like_a_direct_command() {
        use KeyCode::*;
        for base in 0..BASES.len() {
            for power in [1, 3] {
                let spell = FORMS[base][2];
                let mut app = controls();
                let others = (0..BASES.len()).filter(|b| *b != base);
                let slots: Vec<_> = [base].into_iter().chain(others.take(4)).collect();
                app.world_mut().resource_mut::<Session>().slots = slots.try_into().unwrap();
                tick(&mut app, &[], &[]);
                let mut twin = Server::sandbox(35);
                twin.choose_human(0);
                let step = |app: &mut App, twin: &mut Server, keys: &[KeyCode], held: bool| {
                    let g = game(app);
                    let at = g.server.snapshot().actors[0].at;
                    let pad = Pad {
                        aim: g.frame.cam.mouse(g.cursor, 1.),
                        ground: g.frame.cam.mouse(g.cursor, 0.),
                        action: held.then_some(Cast(spell)),
                        power,
                        ..default()
                    };
                    let rival = Pad {
                        aim: at,
                        ground: at,
                        ..default()
                    };
                    tick(app, keys, &[]);
                    twin.play_step([pad, rival]);
                };
                // The first tick already ran one step.
                twin.play_step([Pad::default(); 2]);
                for _ in 0..power {
                    step(&mut app, &mut twin, &[Digit1], false);
                    step(&mut app, &mut twin, &[], false);
                }
                assert_eq!(session(&app).stack, power);
                let mut most = 0.;
                let mut seen = false;
                for age in 0..110 {
                    let held = age < 60;
                    let keys: &[KeyCode] = if held { &[Space] } else { &[] };
                    step(&mut app, &mut twin, keys, held);
                    let (a, b) = (game(&app).server.snapshot(), twin.snapshot());
                    let kinds = |s: &bellward_effects::sim::Snapshot| -> Vec<_> {
                        let own = s.effects.iter().filter(|e| e.owner == 0);
                        own.map(|e| format!("{:?} {}", e.kind, e.stack)).collect()
                    };
                    assert_eq!(kinds(a), kinds(b), "{spell:?} x{power} at {age}");
                    for (x, y) in a.actors.iter().zip(&b.actors) {
                        assert!((x.hp - y.hp).abs() < 0.01, "{spell:?} x{power} at {age}");
                    }
                    assert_eq!(a.actors[0].charge, b.actors[0].charge);
                    most = a.actors[0].charge.max(most);
                    seen |= a.effects.iter().any(|e| {
                        e.owner == 0
                            && e.stack == power
                            && matches!(e.kind, Shot(s) | Ray(s) | Wave(s) | Ward(s) | Hit(s) if s == spell)
                    });
                }
                assert!(seen, "no {spell:?} with {power} runes");
                assert_eq!(most > 0.99, spell == Inferno);
                assert_eq!((session(&app).queued, session(&app).stack), (None, 1));
            }
        }
    }

    #[test]
    fn space_without_an_element_does_nothing() {
        let mut app = ready(&["A03", "H01", "P08"], 0);
        for _ in 0..30 {
            tick(&mut app, &[KeyCode::Space], &[]);
            assert!(me(&app).gesture.action.is_none() && session(&app).active.is_none());
            assert_eq!((me(&app).blink_cd, me(&app).roll), (0, 0));
        }
        assert!(
            game(&app)
                .server
                .snapshot()
                .effects
                .iter()
                .all(|e| e.owner != 0)
        );
        // Queueing while it is still down does not cast either.
        tick(&mut app, &[KeyCode::Space, KeyCode::Digit1], &[]);
        assert!(session(&app).active.is_none());
    }

    #[test]
    fn shift_sprints_and_alt_does_nothing() {
        use KeyCode::*;
        let walk = |keys: &[KeyCode]| {
            let mut app = ready(&["P08"], 0);
            for _ in 0..40 {
                tick(&mut app, keys, &[]);
                assert!(me(&app).gesture.action.is_none());
                assert_eq!((me(&app).blink_cd, me(&app).roll), (0, 0));
            }
            assert!(session(&app).log.is_empty());
            game(&app).server.snapshot().actors[0].at.length()
        };
        let plain = walk(&[KeyA]);
        for shift in [ShiftLeft, ShiftRight] {
            assert!(walk(&[KeyA, shift]) > plain * 1.2);
            assert!(walk(&[shift]) < 0.01);
        }
        for alt in [AltLeft, AltRight] {
            assert_eq!(walk(&[KeyA, alt]), plain);
        }
    }

    #[test]
    fn everything_works_while_shift_is_held() {
        use KeyCode::*;
        use MouseButton::*;
        for shift in [ShiftLeft, ShiftRight] {
            for (i, spell) in [Beam, Orb, Nova].into_iter().enumerate() {
                let mut app = ready(&[], 0);
                tick(&mut app, &[shift, KeyA], &[]);
                tick(&mut app, &[shift, KeyA, Digit1], &[]);
                assert_eq!(session(&app).queued, Some(0));
                match i {
                    0 => tick(&mut app, &[shift, KeyA], &[Left]),
                    1 => tick(&mut app, &[shift, KeyA], &[Right]),
                    _ => tick(&mut app, &[shift, KeyA, Space], &[]),
                }
                assert_eq!(me(&app).gesture.action, Some(Cast(spell)));
            }
            for (button, action) in [(Left, Sword), (Right, Block)] {
                let mut app = ready(&["A03", "H01"], 0);
                tick(&mut app, &[shift, KeyA], &[]);
                tick(&mut app, &[shift, KeyA], &[button]);
                assert_eq!(me(&app).gesture.action, Some(action));
            }
            for (key, gear) in [(KeyX, &["P08"][..]), (KeyC, &["P01", "P08"])] {
                let mut app = ready(gear, 0);
                tick(&mut app, &[shift, KeyA], &[]);
                tick(&mut app, &[shift, KeyA, key], &[]);
                assert_eq!(me(&app).blink_cd, BLINK_TICKS);
            }
            for ctrl in [ControlLeft, ControlRight] {
                let mut app = ready(&[], 0);
                tick(&mut app, &[shift, KeyA], &[]);
                tick(&mut app, &[shift, KeyA, ctrl], &[]);
                assert!(me(&app).roll > 0);
            }
            let mut app = ready(&["A03"], 0);
            tick(&mut app, &[shift, KeyR], &[]);
            tick(&mut app, &[shift, KeyI], &[]);
            assert_eq!(session(&app).screen, Some(Screen::Pack));
        }
    }

    #[test]
    fn ring_keys_use_only_their_own_slot() {
        use KeyCode::*;
        for (gear, x, c) in [
            (&[][..], false, false),
            (&["P08"], true, false),
            (&["P01"], false, false),
            (&["P01", "P08"], false, true),
            (&["P08", "P01"], true, false),
        ] {
            for (key, blinks) in [(KeyX, x), (KeyC, c)] {
                let mut app = ready(gear, 0);
                let at = game(&app).server.snapshot().actors[0].at;
                tick(&mut app, &[key], &[]);
                let now = game(&app).server.snapshot().actors[0].at;
                assert_eq!(me(&app).blink_cd > 0, blinks, "{gear:?} {key:?}");
                assert_eq!(now.distance(at) > 0.5, blinks, "{gear:?} {key:?}");
                assert_eq!(session(&app).log.is_empty(), blinks);
            }
        }
    }

    #[test]
    fn rings_are_taken_replaced_and_dropped_by_key_and_mouse() {
        use KeyCode::*;
        let mut app = ready(&[], 0);
        let id = |id| items::index(id).unwrap();
        for (ring, worn) in [
            ("P08", ["P08", ""]),
            ("P01", ["P08", "P01"]),
            ("P05", ["P05", "P01"]),
        ] {
            let at = id(ring);
            app.world_mut().resource_mut::<Game>().0.server.stand_on(at);
            tick(&mut app, &[KeyF], &[]);
            tick(&mut app, &[], &[]);
            let now = RINGS.map(|s| me(&app).gear.worn[s]);
            assert_eq!(now, worn.map(items::index));
        }
        for (n, left) in [(0, ["", "P01"]), (1, ["", ""])] {
            app.world_mut().resource_mut::<Session>().screen = Some(Screen::Worn);
            point_at(&mut app, Spot::Worn(RINGS[n]));
            tick(&mut app, &[], &[MouseButton::Right]);
            tick(&mut app, &[], &[]);
            point_at(&mut app, Spot::Deed(0));
            tick(&mut app, &[], &[MouseButton::Left]);
            let now = RINGS.map(|s| me(&app).gear.worn[s]);
            assert_eq!(now, left.map(items::index));
            tick(&mut app, &[], &[]);
        }
    }

    #[test]
    fn the_open_panel_leaves_moving_and_casting_alone() {
        use KeyCode::*;
        use MouseButton::*;
        for key in [KeyI, Tab, KeyH] {
            let mut app = ready(&["P08"], 0);
            point(&mut app, FIELD);
            tick(&mut app, &[key], &[]);
            for _ in 0..30 {
                tick(&mut app, &[KeyA], &[]);
            }
            assert!(game(&app).server.snapshot().actors[0].at.length() > 0.5);
            tick(&mut app, &[Digit1], &[]);
            for _ in 0..12 {
                tick(&mut app, &[], &[Left]);
            }
            assert!(casts(&app, Beam));
            for _ in 0..50 {
                tick(&mut app, &[], &[]);
            }
            tick(&mut app, &[KeyX], &[]);
            assert_eq!(me(&app).blink_cd, BLINK_TICKS);
            assert!(session(&app).screen.is_some());

            // Opening and closing it does not touch a held charge.
            let mut app = ready(&[], 0);
            point(&mut app, FIELD);
            tick(&mut app, &[Digit2], &[]);
            for _ in 0..20 {
                tick(&mut app, &[Space], &[]);
            }
            let mut charge = game(&app).server.snapshot().actors[0].charge;
            for keys in [[Space, key], [Space, Space], [Space, key]] {
                tick(&mut app, &keys, &[]);
                let now = game(&app).server.snapshot().actors[0].charge;
                assert!(now > 0. && now >= charge);
                charge = now;
            }
            assert!(session(&app).screen.is_none());
        }
    }

    #[test]
    fn the_mouse_over_the_ui_never_casts() {
        use KeyCode::*;
        use MouseButton::*;
        for spot in [
            Spot::Console,
            Spot::Health,
            Spot::Element(0),
            Spot::Map,
            Spot::North,
            Spot::ZoomIn,
            Spot::Panel,
            Spot::Packed(0),
            Spot::Tab(Screen::Pack),
            Spot::Tip,
        ] {
            for (keys, buttons) in [
                (&[][..], &[Left][..]),
                (&[], &[Right]),
                (&[Space], &[]),
                (&[KeyX], &[]),
            ] {
                let mut app = ready(&["A03", "H01", "P08", "R01"], 1);
                tick(&mut app, &[KeyI], &[]);
                point_at(&mut app, spot);
                tick(&mut app, &[], &[]);
                assert!(session(&app).hover.is_some(), "{spot:?}");
                let quiet = |app: &App| {
                    assert!(session(app).active.is_none(), "{spot:?}");
                    assert!(me(app).gesture.action.is_none(), "{spot:?}");
                    assert_eq!(me(app).blink_cd, 0, "{spot:?}");
                };
                for _ in 0..5 {
                    tick(&mut app, keys, buttons);
                    quiet(&app);
                }
                // Still down on the way out: it takes a new press.
                point(&mut app, FIELD);
                for _ in 0..5 {
                    tick(&mut app, keys, buttons);
                    quiet(&app);
                }
                assert_eq!(session(&app).queued, Some(0));
            }
        }
    }

    #[test]
    fn a_held_cast_ends_when_let_go_over_the_panel() {
        use KeyCode::*;
        use MouseButton::*;
        let mut app = ready(&[], 1);
        tick(&mut app, &[KeyI], &[]);
        for _ in 0..12 {
            tick(&mut app, &[], &[Left]);
        }
        point_at(&mut app, Spot::Panel);
        for _ in 0..12 {
            tick(&mut app, &[], &[Left]);
            assert!(session(&app).active.is_some() && casts(&app, Beam));
        }
        for _ in 0..30 {
            tick(&mut app, &[], &[]);
            assert!(session(&app).active.is_none());
        }
        assert!(!casts(&app, Beam) && me(&app).gesture.action.is_none());

        // A charge let go there still fires.
        point(&mut app, FIELD);
        tick(&mut app, &[Digit2], &[]);
        for _ in 0..20 {
            tick(&mut app, &[Space], &[]);
        }
        point_at(&mut app, Spot::Panel);
        tick(&mut app, &[Space], &[]);
        assert!(game(&app).server.snapshot().actors[0].charge > 0.);
        let mut fired = false;
        for _ in 0..10 {
            tick(&mut app, &[], &[]);
            fired |= casts(&app, Inferno);
        }
        assert!(fired && session(&app).active.is_none());
        assert_eq!(game(&app).server.snapshot().actors[0].charge, 0.);
    }

    #[test]
    fn the_mouse_uses_the_panel_the_list_and_the_map() {
        use KeyCode::*;
        use MouseButton::*;
        let mut app = ready(&["A03", "T02", "T02", "T02", "R01"], 0);
        tick(&mut app, &[KeyI], &[]);
        let click = |app: &mut App, spot, button| {
            point_at(app, spot);
            tick(app, &[], &[button]);
            tick(app, &[], &[]);
        };
        let count = |app: &App, id| me(app).gear.count(items::index(id).unwrap());
        let slot = |app: &App, id| {
            let item = items::index(id).unwrap();
            let pack = &me(app).gear.pack;
            Spot::Packed(pack.iter().position(|t| t.item == item).unwrap())
        };
        let spot = slot(&app, "T02");
        click(&mut app, spot, Left);
        assert_eq!(count(&app, "T02"), 2);
        assert!(me(&app).haste > 0);
        for (deed, left) in [(0, 1), (1, 0)] {
            let spot = slot(&app, "T02");
            click(&mut app, spot, Right);
            assert_eq!(count(&app, "T02"), left + 1);
            click(&mut app, Spot::Deed(deed), Left);
            assert_eq!(count(&app, "T02"), left);
            assert!(session(&app).menu.is_none());
        }
        let spot = slot(&app, "R01");
        click(&mut app, spot, Right);
        // A click beside the list only closes it.
        point(&mut app, FIELD);
        tick(&mut app, &[], &[Left]);
        assert!(session(&app).menu.is_none() && me(&app).gesture.action.is_none());
        tick(&mut app, &[], &[]);
        assert_eq!(count(&app, "R01"), 1);
        // Nothing happens to items while the game is paused. Escape closes the pack first.
        for key in [Escape, Escape, KeyI] {
            tick(&mut app, &[key], &[]);
            tick(&mut app, &[], &[]);
        }
        assert!(!game(&app).playing);
        let spot = slot(&app, "R01");
        click(&mut app, spot, Right);
        click(&mut app, Spot::Deed(0), Left);
        tick(&mut app, &[Enter], &[]);
        tick(&mut app, &[], &[]);
        assert_eq!(count(&app, "R01"), 1);

        click(&mut app, Spot::Tab(Screen::Worn), Left);
        click(&mut app, Spot::Worn(items::MAIN), Right);
        assert!(me(&app).gear.worn[items::MAIN].is_some());
        click(&mut app, Spot::Deed(0), Left);
        assert!(me(&app).gear.worn[items::MAIN].is_none());

        click(&mut app, Spot::Tab(Screen::Elements), Left);
        for (spot, slots) in [
            (Spot::Key(1), DEFAULT),
            (Spot::Base(3), [0, 3, 6, 4, 5]),
            (Spot::Base(0), [3, 0, 6, 4, 5]),
            (Spot::Defaults, DEFAULT),
        ] {
            click(&mut app, spot, Left);
            assert_eq!(session(&app).slots, slots);
        }
        click(&mut app, Spot::Tab(Screen::Elements), Left);
        assert!(session(&app).screen.is_none());

        let last = REACH.len() - 1;
        for (spot, zoom) in [(Spot::ZoomOut, last), (Spot::ZoomIn, 0)] {
            for _ in 0..REACH.len() + 1 {
                click(&mut app, spot, Left);
            }
            assert_eq!(session(&app).zoom, zoom);
        }
        click(&mut app, Spot::Tip, Left);
        assert_eq!(session(&app).tip, 0.);
        assert!(game(&app).playing);
    }

    #[test]
    fn of_two_opposite_keys_the_last_one_counts() {
        let mut app = controls();
        app.update();
        let mut way = |key, down| {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.clear();
            if down {
                keys.press(key)
            } else {
                keys.release(key)
            }
            app.update();
            app.world().resource::<Session>().pad.movement.x
        };
        assert_eq!(way(KeyCode::KeyD, true), 1.);
        assert_eq!(way(KeyCode::KeyA, true), -1.);
        assert_eq!(way(KeyCode::KeyA, false), 1.);
        assert_eq!(way(KeyCode::KeyD, false), 0.);
    }

    #[test]
    fn a_click_on_the_n_or_in_the_help_tab_turns_the_map() {
        use KeyCode::*;
        use MouseButton::*;
        let mut app = ready(&[], 2);
        let click = |app: &mut App, spot| {
            point_at(app, spot);
            tick(app, &[], &[Left]);
            tick(app, &[], &[]);
        };
        app.world_mut().resource_mut::<Session>().turning = false;
        app.world_mut().resource_mut::<Game>().0.frame.cam.yaw = 2.;
        // The N moves away when the map turns, and the next click finds it there.
        for turning in [true, false, true] {
            click(&mut app, Spot::North);
            assert_eq!(session(&app).turning, turning);
        }
        tick(&mut app, &[KeyH], &[]);
        for turning in [false, false, true, true] {
            click(&mut app, Spot::Bearing(turning));
            assert_eq!(session(&app).turning, turning);
        }
        // Changing the map keeps the queue.
        let p = session(&app);
        assert_eq!((p.queued, p.stack), (Some(0), 2));
        assert!(me(&app).gesture.action.is_none());
    }

    #[test]
    fn p_and_b_make_party_and_friends_of_whoever_is_under_the_mouse() {
        use KeyCode::*;
        use bellward_effects::bots::Bond;
        let mut app = controls();
        tick(&mut app, &[], &[]);
        tick(&mut app, &[], &[]);
        let press = |app: &mut App, key| {
            tick(app, &[key], &[]);
            tick(app, &[], &[]);
        };
        let onto = |app: &mut App| {
            let (g, size) = (game(app), Vec2::splat(1.));
            let at = g.server.snapshot().actors[1].at;
            let at = crate::ui::page::project(&g.frame.uniforms, size, Vec3::new(at.x, 0.9, at.y));
            point(app, at);
        };
        let circles = |app: &App| crate::company::circles(session(app), game(app));
        let says = |text: &str| text.replace("NAME", HUMANS[1]);
        // Over nobody they do nothing.
        point(&mut app, FIELD);
        press(&mut app, KeyB);
        press(&mut app, KeyP);
        assert!(session(&app).log.is_empty() && circles(&app).is_empty());
        onto(&mut app);
        press(&mut app, KeyB);
        assert!(logged(&app, &says("NAME is your friend now")));
        assert_eq!(circles(&app), [(1, false)]);
        press(&mut app, KeyB);
        assert!(logged(&app, &says("NAME is no longer your friend")));
        assert!(circles(&app).is_empty());
        press(&mut app, KeyP);
        assert!(logged(&app, &says("You invite NAME into your party")));
        // Without an answer there is no party.
        assert!(circles(&app).is_empty());
        press(&mut app, KeyP);
        assert!(logged(&app, &says("You have already invited NAME")));
        {
            let world = app.world_mut();
            let state = world.resource::<Game>().0.server.snapshot().clone();
            let mut p = world.resource_mut::<Session>();
            p.bots.bond(&state, 1, Bond::Invite("#0".into())).unwrap();
        }
        press(&mut app, KeyP);
        assert!(logged(&app, &says("You are in a party with NAME")));
        assert_eq!(circles(&app), [(1, true)]);
        // Held over nobody for a second it leaves, and not before.
        let hold = |app: &mut App, ticks: usize| {
            for _ in 0..ticks {
                let mut time = app.world_mut().resource_mut::<Time>();
                time.advance_by(std::time::Duration::from_secs_f32(DT));
                tick(app, &[KeyP], &[]);
            }
        };
        hold(&mut app, 70);
        assert_eq!(circles(&app), [(1, true)], "over somebody");
        tick(&mut app, &[], &[]);
        point(&mut app, FIELD);
        hold(&mut app, 50);
        assert_eq!(circles(&app), [(1, true)]);
        tick(&mut app, &[], &[]);
        hold(&mut app, 65);
        assert!(circles(&app).is_empty() && logged(&app, "You left the party"));
    }

    /// In the River road, before the first station of a kind.
    fn crafter(station: bellward_effects::sim::Station) -> App {
        let mut app = ready(&[], 0);
        let bench = BENCHES.iter().find(|b| b.station == station).unwrap();
        let g = game_mut(&mut app);
        g.server = Server::world();
        g.server.endless(0, false);
        let (actors, _) = g.server.stage();
        let (at, middle) = (bench.stands[0], Vec2::new(bench.work.x, bench.work.z));
        (actors[0].at, actors[0].lift) = (at, bench.at.y);
        actors[0].dir = (middle - at).normalize();
        tick(&mut app, &[], &[]);
        app
    }
    #[test]
    fn food_from_held_f_to_the_stove_and_a_click_in_the_pack() {
        use KeyCode::*;
        use bellward_effects::sim::Station;
        let mut app = crafter(Station::Stove);
        let live = Balance::read(include_str!("../../assets/balance.txt")).unwrap();
        game_mut(&mut app).server.rebalance(live.into());
        let bench = BENCHES
            .iter()
            .find(|b| b.station == Station::Stove)
            .unwrap();
        gear(&mut app).equip(items::index("I31").unwrap());
        let n = game(&app).server.snapshot().balance();
        game_mut(&mut app).server.stage().1.fighters[0]
            .skills
            .set(Skill::Cooking, n.levels.start(50));
        stand(&mut app, [-3.11, 38.89, 0.]);
        tick(&mut app, &[KeyF], &[]);
        let s = game(&app).server.snapshot();
        assert!(
            me(&app).gathering.is_some(),
            "at {:?}, rod {}, events {:?}, harvest {:?}",
            s.actors[0].at,
            me(&app).rod(),
            me(&app).events,
            s.play.as_ref().unwrap().harvest(0, &s.actors, None)
        );
        for _ in 0..185 {
            tick(&mut app, &[KeyF], &[]);
        }
        assert_eq!(
            me(&app).gear.count(items::index("T18").unwrap()),
            1,
            "{:?} {:?}",
            me(&app).gathering,
            me(&app).events
        );
        let at = bench.stands[0];
        stand(&mut app, [at.x, at.y, bench.at.y]);
        tick(&mut app, &[KeyF], &[]);
        let dish = items::index("T35").unwrap();
        assert_eq!(session(&app).counter.item, Some(dish));
        click(&mut app, Spot::Make, MouseButton::Left);
        wait(&mut app, 250);
        assert_eq!(me(&app).gear.count(dish), 1);
        let i = me(&app)
            .gear
            .pack
            .iter()
            .position(|t| t.item == dish)
            .unwrap();
        click(&mut app, Spot::Packed(i), MouseButton::Left);
        assert_eq!(me(&app).meal.peak, 12);
        assert!(logged(&app, "Ate Fried perch. Healing halved"));
    }
    #[test]
    fn f_opens_a_station_and_the_button_makes_what_is_picked() {
        use KeyCode::*;
        let mut app = crafter(bellward_effects::sim::Station::Furnace);
        for id in ["Log", "Iron ore", "Iron ore", "Iron ore"] {
            let item = items::named(id).unwrap();
            gear(&mut app).stow(items::Thing::new(item)).unwrap();
        }
        let n = game(&app).server.snapshot().balance();
        let skills = &mut game_mut(&mut app).server.stage().1.fighters[0].skills;
        skills.set(Skill::Smithing, n.levels.start(30));
        tick(&mut app, &[KeyF], &[]);
        assert!(session(&app).bench.is_some());
        assert_eq!(session(&app).screen, Some(Screen::Pack));
        // The best that can be made is picked, and one of it.
        let iron = items::named("Iron bar").unwrap();
        assert_eq!(session(&app).counter.item, Some(iron));
        click(&mut app, Spot::Many(1), MouseButton::Left);
        click(&mut app, Spot::Make, MouseButton::Left);
        let making = |app: &App| me(app).making.as_ref().map(|m| m.count);
        assert_eq!(making(&app), Some(3), "as many as there is ore for");
        for _ in 0..60 * 12 {
            tick(&mut app, &[], &[]);
        }
        assert_eq!(me(&app).gear.count(iron), 3);
        assert_eq!(making(&app), None);
        assert!(logged(&app, "Iron bar made"));
        click(&mut app, Spot::Make, MouseButton::Left);
        assert!(logged(&app, "Needs 1 Iron ore"));
        tick(&mut app, &[Escape], &[]);
        assert_eq!((session(&app).bench, session(&app).screen), (None, None));
    }
    #[test]
    fn closing_the_panel_or_walking_off_stops_the_work() {
        use KeyCode::*;
        let mut app = crafter(bellward_effects::sim::Station::Anvil);
        for id in ["I16", "V06", "V06"] {
            let item = items::index(id).unwrap();
            gear(&mut app).pick_up(items::Thing::new(item)).unwrap();
        }
        let begin = |app: &mut App| {
            tick(app, &[KeyF], &[]);
            tick(app, &[], &[]);
            click(app, Spot::Make, MouseButton::Left);
            assert!(me(app).making.is_some());
        };
        for stop in [KeyF, Escape, KeyI] {
            begin(&mut app);
            tick(&mut app, &[stop], &[]);
            tick(&mut app, &[], &[]);
            assert!(me(&app).making.is_none() && session(&app).bench.is_none());
            session_mut(&mut app).screen = None;
            tick(&mut app, &[], &[]);
        }
        begin(&mut app);
        for _ in 0..90 {
            tick(&mut app, &[KeyD, KeyW], &[]);
        }
        assert!(me(&app).making.is_none());
        assert_eq!(session(&app).bench, None, "the panel closes behind them");
        let bronze = items::index("V06").unwrap();
        assert_eq!(me(&app).gear.count(bronze), 2, "nothing is lost");
    }

    /// An empty folder for one test.
    fn folder(name: &str) -> PathBuf {
        let own = std::env::temp_dir().join(format!("bellward-{name}-{}", std::process::id()));
        drop(std::fs::remove_dir_all(&own));
        std::fs::create_dir_all(&own).unwrap();
        own
    }
    #[test]
    fn the_settings_are_in_the_folder_of_the_user() {
        let path = |xdg: Option<&str>, home: Option<&str>| {
            settings_path(|name| match name {
                "XDG_CONFIG_HOME" => xdg.map(Into::into),
                "HOME" => home.map(Into::into),
                _ => None,
            })
        };
        let home = Some("/home/a");
        let own = PathBuf::from("/etc/a/bellward/settings.json");
        assert_eq!(path(Some("/etc/a"), home), Some(own));
        let usual = PathBuf::from("/home/a/.config/bellward/settings.json");
        // Without the variable, and with one that says nothing useful.
        for xdg in [None, Some(""), Some("here")] {
            assert_eq!(path(xdg, home), Some(usual.clone()));
        }
        assert_eq!(path(None, None), None);
    }
    #[test]
    fn the_old_file_is_read_once_and_stays() {
        let folder = folder("old");
        let old = folder.join("grounds-bases.json");
        for (i, (before, turning)) in [
            ("[3,1,6,4,5]", false),
            (
                r#"{"keys":[3,1,6,4,5],"map_turns":true,"roofs_off":true}"#,
                true,
            ),
        ]
        .into_iter()
        .enumerate()
        {
            std::fs::write(&old, before).unwrap();
            let new = folder.join(format!("{i}/bellward/settings.json"));
            let load = || {
                let mut p = Session::default();
                p.load_from(new.clone(), &old);
                p.settings()
            };
            let first = load();
            assert_eq!(
                (first.slots, first.keys.clone()),
                ([3, 1, 6, 4, 5], default())
            );
            assert_eq!((first.turning, first.roofless), (turning, turning));
            assert_eq!(std::fs::read_to_string(&old).unwrap(), before);
            // From now on only the new one counts.
            std::fs::write(&old, "[6,1,3,4,5]").unwrap();
            assert_eq!(load(), first);
        }
        // Without both files nothing is written until something changes.
        let new = folder.join("none/bellward/settings.json");
        let mut p = Session::default();
        p.load_from(new.clone(), &folder.join("none.json"));
        assert_eq!(p.settings(), Session::default().settings());
        assert!(!new.exists());
        p.save();
        assert!(new.exists());
        std::fs::remove_dir_all(folder).unwrap();
    }
    #[test]
    fn a_broken_part_of_the_settings_is_as_at_the_start() {
        let first = Session::default().settings();
        let whole = Settings {
            slots: [6, 5, 4, 3, 2],
            turning: true,
            roofless: true,
            dark_wisp: true,
            keys: {
                let mut keys = Table::default();
                keys.set(Act::Roll, 1, Press::Key(KeyCode::KeyL));
                keys
            },
        };
        assert_eq!(Settings::read(&whole.write()), whole);
        for empty in ["", " \n", "{}"] {
            assert_eq!(Settings::read(&parse(empty.as_bytes()).unwrap()), first);
        }
        let text = serde_json::to_string_pretty(&whole.write()).unwrap();
        for broken in ["7", "[3,1,6,4,5]", &text[..90]] {
            assert!(parse(broken.as_bytes()).is_err(), "{broken}");
        }
        let read = |part: &str, to: &str| {
            assert!(text.contains(part), "{text}");
            Settings::read(&parse(text.replace(part, to).as_bytes()).unwrap())
        };
        let slots = |slots| Settings {
            slots,
            ..whole.clone()
        };
        assert_eq!(read("\"Wind\"", "\"Water\""), slots(DEFAULT));
        assert_eq!(read("\"Wind\"", "\"Ice\""), slots(DEFAULT));
        assert_eq!(read("\"Wind\",", ""), slots(DEFAULT));
        let straight = Settings {
            turning: false,
            ..whole.clone()
        };
        assert_eq!(read("\"map_turns\": true", "\"map_turns\": 3"), straight);
        let plain = Settings {
            keys: default(),
            ..whole.clone()
        };
        for (part, to) in [("KeyL", "Hyper"), ("roll", "jump"), ("KeyL", "Escape")] {
            assert_eq!(read(part, to), plain);
        }
    }
    /// A game that has just read this file.
    fn loaded(file: &Path) -> Session {
        let mut p = Session::default();
        p.load_from(file.into(), Path::new("/none"));
        p
    }
    #[test]
    fn a_mistake_in_the_settings_file_loses_nothing() {
        let folder = folder("mistake");
        let file = folder.join("settings.json");
        let read = |name: &str| std::fs::read_to_string(folder.join(name)).ok();
        let told = |p: &Session, text: &str| p.log.iter().any(|(line, _)| line == text);
        let kept = "Your old settings are in settings.json.broken";
        // A comma is missing.
        let own = r#"{"map_turns": true "keys": {"roll": [null, "KeyL"]}}"#;
        std::fs::write(&file, own).unwrap();
        let mut p = loaded(&file);
        assert_eq!(p.settings(), Session::default().settings());
        let line = "Your settings file has a mistake: all is as at the start";
        assert!(told(&p, line) && !told(&p, kept));
        assert_eq!(read("settings.json").as_deref(), Some(own));
        // The first change writes a new file, and the old text is beside it.
        p.roofless = true;
        p.save();
        assert!(told(&p, kept));
        p.turning = true;
        p.save();
        assert_eq!(read("settings.json.broken").as_deref(), Some(own));
        assert_eq!(loaded(&file).settings(), p.settings());
        // Mended while the game runs, it gets only what has changed there.
        std::fs::write(&file, own).unwrap();
        let mut p = loaded(&file);
        std::fs::write(&file, own.replace("true", "true,")).unwrap();
        p.roofless = true;
        p.save();
        let now = loaded(&file).settings();
        assert!(now.turning && now.roofless && !told(&p, kept));
        assert_eq!(now.keys.of(Act::Roll)[1], Some(Press::Key(KeyCode::KeyL)));
        // There is nothing to keep of an empty one.
        std::fs::remove_file(folder.join("settings.json.broken")).unwrap();
        std::fs::write(&file, "\n").unwrap();
        let mut p = loaded(&file);
        p.roofless = true;
        p.save();
        assert!(p.log.is_empty() && read("settings.json.broken").is_none());
        assert_eq!(loaded(&file).settings(), p.settings());
        std::fs::remove_dir_all(folder).unwrap();
    }
    #[test]
    fn a_save_changes_only_what_this_game_has_changed() {
        let folder = folder("shared");
        let file = folder.join("settings.json");
        let own = r#"{"fog": 3, "roofs_off": true,
            "keys": {"fly": ["KeyU"], "roll": [null, "KeyL"]}}"#;
        std::fs::write(&file, own).unwrap();
        // Two games at the same time.
        let [mut one, mut two] = [loaded(&file), loaded(&file)];
        one.keys.set(Act::Drink, 0, Press::Key(KeyCode::KeyK));
        one.save();
        two.turning = true;
        two.save();
        let now = loaded(&file).settings();
        assert_eq!(now.keys, one.keys);
        assert!(now.turning && now.roofless);
        // What only another version knows stays, also when all keys are as at the start again.
        one.keys = default();
        one.save();
        let all = parse(&std::fs::read(&file).unwrap()).unwrap();
        let rest = serde_json::json!({ "fly": ["KeyU"] });
        assert_eq!((&all["fog"], &all["keys"]), (&3.into(), &rest));
        assert_eq!(loaded(&file).settings().keys, Table::default());
        // A key that stands there twice is put right.
        let key = Press::Key(KeyCode::KeyG);
        std::fs::write(&file, r#"{"keys": {"drink": ["KeyG", "KeyG"]}}"#).unwrap();
        let mut one = loaded(&file);
        one.keys.set(Act::Roll, 0, key);
        one.save();
        assert_eq!(loaded(&file).keys, one.keys);
        // Somebody takes all keys out by hand. Only the next change comes into the file.
        std::fs::write(&file, "{}").unwrap();
        one.keys.set(Act::Drink, 0, Press::Key(KeyCode::KeyL));
        one.save();
        let mut hope = Table::default();
        hope.set(Act::Drink, 0, Press::Key(KeyCode::KeyL));
        assert_eq!(loaded(&file).keys, hope);
        std::fs::remove_dir_all(folder).unwrap();
    }
    #[test]
    fn a_crash_leaves_a_whole_file_and_a_link_stays_a_link() {
        let folder = folder("link");
        let (own, link) = (folder.join("own.json"), folder.join("link/settings.json"));
        replace(&own, b"first").unwrap();
        std::fs::create_dir_all(folder.join("link")).unwrap();
        std::os::unix::fs::symlink(&own, &link).unwrap();
        replace(&link, b"second").unwrap();
        assert!(link.is_symlink());
        assert_eq!(std::fs::read(&own).unwrap(), b"second");
        // The new text is written beside the file and takes its place when it is whole.
        let part = own.with_extension(format!("{}.part", std::process::id()));
        assert!(!part.exists());
        std::fs::create_dir(&part).unwrap();
        assert!(replace(&own, b"third").is_err());
        assert_eq!(std::fs::read(&own).unwrap(), b"second");
        std::fs::remove_dir_all(folder).unwrap();
    }

    /// With the tab Keys open, and a file for the settings.
    fn keyed(name: &str) -> (App, PathBuf) {
        let mut app = ready(&["A03", "T02", "T02"], 0);
        let file = folder(name).join("bellward/settings.json");
        let mut p = session_mut(&mut app);
        p.file = Some((file.clone(), p.settings()));
        p.screen = Some(Screen::Keys);
        (app, file)
    }
    fn cell(app: &App, act: Act, place: usize) -> Option<Press> {
        session(app).keys.of(act)[place]
    }
    #[test]
    fn a_cell_waits_for_the_next_key_or_button() {
        use KeyCode::*;
        use MouseButton::*;
        let (mut app, file) = keyed("cell");
        let at = |app: &App| state(game(app)).actors[0].at;
        // On the way when the wait begins: the character stands, whatever is down.
        for _ in 0..10 {
            tick(&mut app, &[KeyD], &[]);
        }
        point_at(&mut app, Spot::Cell(Act::Roll, 1));
        tick(&mut app, &[KeyD], &[Left]);
        assert_eq!(session(&app).asks, Some((Act::Roll, 1)));
        assert_eq!(
            session(&app).keys,
            Table::default(),
            "the click itself is no answer"
        );
        for _ in 0..20 {
            tick(&mut app, &[KeyD], &[]);
        }
        let stood = at(&app);
        for _ in 0..20 {
            tick(&mut app, &[KeyD], &[]);
        }
        assert_eq!(at(&app), stood);
        // Escape ends the wait and nothing else.
        tick(&mut app, &[Escape], &[]);
        assert_eq!(session(&app).asks, None);
        assert_eq!(session(&app).screen, Some(Screen::Keys));
        assert!(!session(&app).paused && session(&app).keys == Table::default());
        tick(&mut app, &[], &[]);
        assert!(!file.exists(), "nothing has changed");

        // The key that answers does only that. It also does its old act no more.
        let runs = me(&app).gear.count(items::index("T02").unwrap());
        for (key, buttons, new) in [
            (&[KeyQ][..], &[][..], Press::Key(KeyQ)),
            (&[], &[Middle], Press::Mouse(Middle)),
            (&[], &[Right], Press::Mouse(Right)),
            (&[], &[Left], Press::Mouse(Left)),
            (&[Digit7], &[], Press::Key(Digit7)),
        ] {
            click(&mut app, Spot::Cell(Act::Roll, 1), Left);
            assert_eq!(session(&app).asks, Some((Act::Roll, 1)));
            point(&mut app, FIELD);
            for _ in 0..5 {
                tick(&mut app, key, buttons);
            }
            assert_eq!(
                (session(&app).asks, cell(&app, Act::Roll, 1)),
                (None, Some(new))
            );
            assert!(me(&app).roll == 0 && me(&app).gesture.action.is_none());
            tick(&mut app, &[], &[]);
            // Each change is in the file at once.
            assert_eq!(loaded(&file).settings(), session(&app).settings());
        }
        assert_eq!(me(&app).gear.count(items::index("T02").unwrap()), runs);
        for _ in 0..40 {
            tick(&mut app, &[], &[]);
        }
        tick(&mut app, &[Digit7], &[]);
        assert!(me(&app).roll > 0);
        std::fs::remove_dir_all(file.parent().unwrap().parent().unwrap()).unwrap();
    }
    #[test]
    fn keys_trade_places_are_emptied_and_come_back() {
        use KeyCode::*;
        use MouseButton::*;
        let (mut app, file) = keyed("trade");
        let load = || loaded(&file).keys;
        // Drink has the key. It gets the old one of this cell.
        click(&mut app, Spot::Cell(Act::Cursor, 0), Left);
        tick(&mut app, &[KeyQ], &[]);
        tick(&mut app, &[], &[]);
        let key = |k| Some(Press::Key(k));
        assert_eq!(cell(&app, Act::Cursor, 0), key(KeyQ));
        assert_eq!(cell(&app, Act::Drink, 0), key(KeyV));
        assert_eq!(load(), session(&app).keys);
        let bottles = |app: &App| me(app).gear.count(items::index("T02").unwrap());
        let had = bottles(&app);
        tick(&mut app, &[KeyQ], &[]);
        tick(&mut app, &[], &[]);
        assert_eq!(bottles(&app), had);
        tick(&mut app, &[KeyV], &[]);
        tick(&mut app, &[], &[]);
        assert_eq!(bottles(&app), had - 1);
        // A right click empties the cell, and the key does nothing any more.
        click(&mut app, Spot::Cell(Act::Drink, 0), Right);
        assert_eq!(
            (cell(&app, Act::Drink, 0), session(&app).asks),
            (None, None)
        );
        assert_eq!(load(), session(&app).keys);
        for _ in 0..300 {
            tick(&mut app, &[], &[]);
        }
        tick(&mut app, &[KeyV], &[]);
        tick(&mut app, &[], &[]);
        assert_eq!(bottles(&app), had - 1);
        // The button brings all of them back, and leaves the elements alone.
        session_mut(&mut app).slots = [3, 1, 6, 4, 5];
        click(&mut app, Spot::Defaults, Left);
        assert_eq!(session(&app).keys, Table::default());
        assert_eq!(session(&app).slots, [3, 1, 6, 4, 5]);
        assert_eq!(load(), Table::default());
        std::fs::remove_dir_all(file.parent().unwrap().parent().unwrap()).unwrap();
    }
    #[test]
    fn a_line_of_talk_outlasts_its_key_and_gives_way_to_a_cell() {
        let (mut app, file) = keyed("talk");
        let back = MouseButton::Back;
        (session_mut(&mut app).keys).set(Act::Talk, 1, Press::Mouse(back));
        let text = |app: &App| session(app).chat.typing.clone().map(|t| t.text);
        tick(&mut app, &[], &[back]);
        tick(&mut app, &[], &[]);
        write(&mut app, &letters("half a"));
        tick(&mut app, &[], &[back]);
        tick(&mut app, &[], &[]);
        assert_eq!(text(&app).as_deref(), Some("half a"));
        // The next key is for the cell alone.
        click(&mut app, Spot::Cell(Act::Roll, 1), MouseButton::Left);
        assert_eq!(
            (text(&app), session(&app).asks),
            (None, Some((Act::Roll, 1)))
        );
        write(&mut app, &[(KeyCode::KeyL, Key::Character("l".into()))]);
        assert_eq!(cell(&app, Act::Roll, 1), Some(Press::Key(KeyCode::KeyL)));
        assert_eq!(text(&app), None);
        std::fs::remove_dir_all(file.parent().unwrap().parent().unwrap()).unwrap();
    }
    #[test]
    fn the_real_buttons_work_on_the_interface_whatever_they_mean() {
        use KeyCode::*;
        use MouseButton::*;
        let (mut app, file) = keyed("buttons");
        let mut keys = Table::default();
        keys.set(Act::Drink, 0, Press::Mouse(Left));
        keys.set(Act::Drop, 0, Press::Mouse(Right));
        keys.set(Act::First, 0, Press::Key(KeyL));
        session_mut(&mut app).keys = keys;
        let bottles = |app: &App| me(app).gear.count(items::index("T02").unwrap());
        let had = bottles(&app);
        // The left button picks a tab and drinks nothing there. The new key casts nothing there.
        click(&mut app, Spot::Tab(Screen::Pack), Left);
        assert_eq!(session(&app).screen, Some(Screen::Pack));
        for _ in 0..5 {
            tick(&mut app, &[KeyL], &[]);
        }
        assert!(me(&app).gesture.action.is_none());
        let staff = me(&app).gear.worn[items::MAIN];
        click(&mut app, Spot::Packed(0), Right);
        assert!(session(&app).menu.is_some());
        assert_eq!(me(&app).gear.worn[items::MAIN], staff);
        // A click beside the list closes it, and that is all it does.
        point(&mut app, FIELD);
        tick(&mut app, &[], &[Left]);
        tick(&mut app, &[], &[]);
        assert!(session(&app).menu.is_none() && bottles(&app) == had);
        // In the world they mean what the table says.
        tick(&mut app, &[], &[Left]);
        tick(&mut app, &[], &[]);
        assert_eq!(bottles(&app), had - 1);
        assert!(me(&app).gesture.action.is_none());
        for _ in 0..3 {
            tick(&mut app, &[KeyL], &[]);
        }
        assert!(session(&app).active.is_some());
        std::fs::remove_dir_all(file.parent().unwrap().parent().unwrap()).unwrap();
    }
    #[test]
    fn second_meanings_follow_their_key_and_the_log_names_it() {
        use KeyCode::*;
        let mut app = ready(&[], 0);
        let mut keys = Table::default();
        keys.set(Act::Sprint, 0, Press::Key(KeyL));
        keys.set(Act::Ring, 0, Press::Key(KeyM));
        keys.set(Act::One, 0, Press::Key(Digit9));
        keys.empty(Act::Ring2, 0);
        session_mut(&mut app).keys = keys;
        // A tap on it dashes, as with Shift.
        for _ in 0..3 {
            tick(&mut app, &[KeyD, KeyL], &[]);
        }
        tick(&mut app, &[KeyD], &[]);
        tick(&mut app, &[KeyD], &[]);
        assert!(me(&app).dash > 0);
        for _ in 0..30 {
            tick(&mut app, &[], &[]);
        }
        tick(&mut app, &[KeyM], &[]);
        assert!(logged(&app, "No ring in slot M"));
        tick(&mut app, &[Space], &[]);
        assert!(logged(&app, "Queue an element first: 9 2 3 4 5"));
        tick(&mut app, &[Digit1], &[]);
        assert_eq!(session(&app).queued, None);
        tick(&mut app, &[Digit9], &[]);
        assert_eq!(session(&app).queued, Some(0));
        assert_eq!(session(&app).ringless(1), "No ring there");
    }

    /// Places in the River road: x, z and the height of the ground.
    type Place = [f32; 3];
    const ROAD: Place = [37.4, -5.6, 0.];
    const GRASS: Place = [33., -9., 0.];
    /// On top of a cliff to which nothing leads up, and in front of it.
    const CLIFF: Place = [-82., -29.5, 8.];
    const FOOT: Place = [-84., -24.5, 0.];
    const V: &[KeyCode] = &[KeyCode::KeyV];
    fn flat([x, z, _]: Place) -> Vec2 {
        Vec2::new(x, z)
    }
    /// The player, or their ghost.
    fn who(app: &App) -> &Actor {
        state(game(app)).self_of(0)
    }
    fn pace(app: &App) -> f32 {
        who(app).locomotion.length()
    }
    /// Metres from the player to a place.
    fn off(app: &App, to: Place) -> f32 {
        who(app).at.distance(flat(to))
    }
    /// In the real world, with the map for the way finder.
    fn stroller(at: Place) -> App {
        let mut app = ready(&[], 0);
        let g = game_mut(&mut app);
        g.server = Server::world();
        g.server.endless(0, true);
        app.world_mut()
            .resource_scope(|world, mut p: Mut<Session>| {
                p.walk.wait(world.resource::<Game>().0.server.snapshot());
            });
        stand(&mut app, at);
        app
    }
    /// Puts the player somewhere, with the camera on them.
    fn stand(app: &mut App, at: Place) {
        let g = game_mut(app);
        let actors = g.server.stage().0;
        (actors[0].at, actors[0].lift) = (flat(at), at[2]);
        (actors[0].locomotion, actors[0].velocity) = default();
        // From farther away more is in the window.
        (g.frame.cam.lift, g.frame.cam.zoom) = (at[2], 0.6);
        wait(app, 3);
    }
    #[track_caller]
    fn aim(app: &mut App, to: Place) {
        let at = seen_at(game(app), flat(to), to[2]);
        assert!(at.abs().max_element() < 1., "{at} is not in the window");
        point(app, (at + Vec2::ONE) * 0.5);
    }
    #[track_caller]
    fn tap(app: &mut App, to: Place) {
        aim(app, to);
        tick(app, V, &[]);
        assert!(session(app).hover.is_none(), "under a panel");
        tick(app, &[], &[]);
    }
    /// Keeps the key down, with the cursor on a place.
    #[track_caller]
    fn hold(app: &mut App, to: Place, ticks: u32) {
        for _ in 0..ticks {
            aim(app, to);
            tick(app, V, &[]);
        }
    }
    fn goal(app: &App) -> Option<(Vec2, f32)> {
        session(app).walk.goal()
    }
    /// Until the walk is over.
    #[track_caller]
    fn stroll(app: &mut App) -> u32 {
        let mut ticks = 0;
        while goal(app).is_some() {
            tick(app, &[], &[]);
            ticks += 1;
            assert!(ticks < 900, "still at {}", who(app).at);
        }
        assert_eq!(session(app).walk.sign(), None);
        ticks
    }
    fn wait(app: &mut App, ticks: u32) {
        for _ in 0..ticks {
            tick(app, &[], &[]);
        }
    }

    #[test]
    fn possess_key_takes_the_camera_pack_and_controls_to_the_other_body() {
        use KeyCode::*;
        let mut app = ready(&[], 1);
        let (actors, play) = game_mut(&mut app).server.stage();
        assert!(play.mark(0, true));
        play.fighters[1].name = "Ash".into();
        let (home, other) = (actors[0].at, actors[1].at);
        wait(&mut app, 2);
        aim(&mut app, [other.x, other.y, 0.9]);
        tick(&mut app, &[KeyO], &[]);
        assert_eq!(me(&app).trance, Some(1), "{:?}", session(&app).log);
        assert_eq!(session(&app).queued, None);
        assert!(logged(&app, "You lead Ash now"));
        assert_eq!(state(game(&app)).controlled().ridden, Some(0));
        assert_eq!(
            state(game(&app))
                .controlled()
                .gear
                .count(items::index("S90").unwrap()),
            0
        );
        for _ in 0..18 {
            tick(&mut app, &[KeyD], &[]);
        }
        let g = game(&app);
        let s = state(g);
        assert!(s.actors[1].at.distance(other) > 0.5);
        assert!(s.actors[0].at.distance(home) < 0.01);
        assert!(g.frame.cam.center.distance(s.actors[1].at) < 0.15);
        tick(&mut app, &[KeyO], &[]);
        assert_eq!(state(game(&app)).you(), 0);
        assert!(logged(&app, "You are back in your own body"));
        assert!(game(&app).frame.cam.center.distance(home) < 0.01);
    }

    #[test]
    fn possess_key_and_mouse_use_the_wolfs_own_moves() {
        let mut app = ready(&[], 0);
        let server = &mut game_mut(&mut app).server;
        assert!(server.stage().1.mark(0, true));
        server.loose(Beast::Wolf, &[1]);
        let wolf = server.snapshot().actors[1];
        aim(&mut app, [wolf.at.x, wolf.at.y, wolf.lift + 0.45]);
        tick(&mut app, &[KeyCode::KeyO], &[]);
        assert_eq!(me(&app).trance, Some(1), "{:?}", session(&app).log);
        let bite = |app: &App| {
            let f = game(app).server.snapshot().controlled();
            f.beast.as_deref().unwrap().current().map(|m| m.name)
        };
        assert_eq!(bite(&app), None);
        point(&mut app, FIELD);
        tick(&mut app, &[], &[MouseButton::Left]);
        assert_eq!(bite(&app), Some("bite"));
        tick(&mut app, &[KeyCode::KeyO], &[MouseButton::Left]);
        assert_eq!(me(&app).trance, None);
        tick(&mut app, &[], &[MouseButton::Left]);
        assert!(me(&app).gesture.action.is_none());
    }
    #[test]
    fn wisp_menu_keeps_both_relics_and_the_key_brings_the_body_back() {
        use KeyCode::*;
        let mut app = ready(&[], 0);
        let (actors, play) = game_mut(&mut app).server.stage();
        assert!(play.mark(0, true));
        actors[0].hp = 67.;
        let spot = |id| {
            Spot::Packed(
                play.fighters[0]
                    .gear
                    .pack
                    .iter()
                    .position(|t| t.info().id == id)
                    .unwrap(),
            )
        };
        let (tablet, lantern) = (spot("S90"), spot("S91"));
        wait(&mut app, 2);
        tick(&mut app, &[KeyI], &[]);
        wait(&mut app, 1);
        click(&mut app, tablet, MouseButton::Right);
        assert!(logged(&app, "Point at a character and press O"));
        assert!(session(&app).menu.is_none());
        click(&mut app, lantern, MouseButton::Right);
        assert_eq!(verbs(&app), ["Fly", "Hide"]);
        click(&mut app, Spot::Deed(1), MouseButton::Left);
        assert!(session(&app).dark_wisp);
        click(&mut app, lantern, MouseButton::Left);
        assert!(me(&app).wisp.is_some_and(|w| w.dark));
        assert_eq!(state(game(&app)).own_health(), 67.);
        assert!(session(&app).screen.is_none());
        point(&mut app, FIELD);
        for _ in 0..24 {
            tick(&mut app, &[KeyD, Digit1], &[MouseButton::Left]);
        }
        assert!(who(&app).at.length() > 5.);
        assert!(me(&app).gesture.action.is_none());
        assert_eq!(session(&app).queued, None);
        tick(&mut app, &[KeyU], &[]);
        assert!(me(&app).wisp.is_none());
        assert_eq!(who(&app).hp, 67.);
        assert!(
            items::RELICS
                .into_iter()
                .all(|id| me(&app).gear.count(items::index(id).unwrap()) == 1)
        );
    }

    /// On the road in the real world, with this tablet in the pack and the pack open.
    fn traveller(id: &str) -> (App, Spot) {
        let mut app = stroller(ROAD);
        let pack = &mut gear(&mut app).pack;
        pack.push(thing(id));
        let tablet = Spot::Packed(pack.len() - 1);
        tick(&mut app, &[KeyCode::KeyI], &[]);
        tick(&mut app, &[], &[]);
        (app, tablet)
    }
    fn verbs(app: &App) -> Vec<&'static str> {
        let menu = session(app).menu.as_ref().unwrap();
        menu.deeds.iter().map(|d| d.0).collect()
    }
    #[test]
    fn mount_keys_throw_hold_ride_and_dismount() {
        let mut app = ready(&["I32"], 0);
        let g = game_mut(&mut app);
        g.server.loose(Beast::Donkey, &[1]);
        let (a, _) = g.server.stage();
        let at = a[0].at + Vec2::X * 1.8;
        a[1].at = at;
        g.shown = None;
        aim(&mut app, [at.x, at.y, 0.]);
        for _ in 0..30 {
            tick(&mut app, &[KeyCode::KeyN], &[]);
        }
        assert!(
            me(&app)
                .rope
                .is_some_and(|r| r.target == 1 && r.age >= mounts::THROW),
            "{:?}",
            me(&app).mount_note
        );
        tick(&mut app, &[], &[]);
        assert!(me(&app).rope.is_none());
        let g = game_mut(&mut app);
        let (a, p) = g.server.stage();
        a[1].at = a[0].at + Vec2::X * 1.6;
        p.fighters[1].mount = Some(Box::default());
        p.fighters[1].mount.as_mut().unwrap().owner = p.fighters[0].name.clone();
        g.shown = None;
        tick(&mut app, &[KeyCode::KeyM], &[]);
        assert_eq!(verbs(&app), ["Ride", "Care", "Feed", "Whistle"]);
        click(&mut app, Spot::Deed(0), MouseButton::Left);
        assert_eq!(me(&app).saddle, Some(1), "{:?}", me(&app).mount_note);
        tick(&mut app, &[KeyCode::KeyM], &[]);
        assert_eq!(me(&app).saddle, None);
    }
    /// Until the cast is over.
    #[track_caller]
    fn travel(app: &mut App) -> u32 {
        let mut ticks = 0;
        while me(app).travel.is_some() {
            tick(app, &[], &[]);
            ticks += 1;
            assert!(ticks < 400);
        }
        ticks
    }
    #[test]
    fn a_tablet_takes_you_to_a_circle_that_you_know() {
        let (mut app, tablet) = traveller("S01");
        let castle = CIRCLES[0].at;
        // A plain click opens the list too. Whoever is in no party reads nothing about one.
        click(&mut app, tablet, MouseButton::Left);
        let all = verbs(&app);
        assert!(
            all.contains(&"Teleport") && !all.contains(&"Take"),
            "{all:?}"
        );
        let first = all.iter().position(|v| *v == "Teleport").unwrap();
        click(&mut app, Spot::Deed(first), MouseButton::Left);
        assert!(logged(&app, "You have never stood in the Castle circle"));
        assert!(me(&app).travel.is_none());
        stand(&mut app, [castle.x, castle.y, 0.]);
        assert!(logged(&app, "You know the Castle circle now"));
        // In the middle of a walk, at both paces.
        let whole = state(game(&app)).balance().teleport.cast;
        for (keys, least) in [(&[][..], 3.5), (&[KeyCode::ShiftLeft], 6.)] {
            stand(&mut app, ROAD);
            session_mut(&mut app).log.clear();
            tap(&mut app, GRASS);
            for _ in 0..20 {
                tick(&mut app, keys, &[]);
            }
            point_at(&mut app, tablet);
            tick(&mut app, keys, &[MouseButton::Right]);
            tick(&mut app, keys, &[]);
            point_at(&mut app, Spot::Deed(first));
            assert!(goal(&app).is_some() && pace(&app) > least, "{}", pace(&app));
            tick(&mut app, keys, &[MouseButton::Left]);
            tick(&mut app, keys, &[]);
            assert!(goal(&app).is_none() && me(&app).travel.is_some());
            let ticks = travel(&mut app);
            assert!(
                logged(&app, "You stand in the Castle circle"),
                "{:?}",
                session(&app).log
            );
            assert!(ticks + 5 > whole && ticks <= whole, "{ticks}");
            assert!(who(&app).at.distance(castle) < teleport::INSIDE);
        }
        // A step breaks it.
        stand(&mut app, ROAD);
        choose(&mut app, tablet, "Teleport");
        wait(&mut app, 60);
        assert!(me(&app).travel.is_some());
        tick(&mut app, &[KeyCode::KeyW], &[]);
        assert!(me(&app).travel.is_none() && logged(&app, "Your teleport broke: you moved"));
    }
    #[test]
    fn a_party_travels_with_one_tablet() {
        let (mut app, tablet) = traveller("S01");
        let castle = CIRCLES[0].at;
        // The two of them on the road, and a friend who has a tablet too.
        let gather = |app: &mut App| {
            stand(app, ROAD);
            let (actors, play) = game_mut(app).server.stage();
            (actors[1].at, actors[1].lift) = (flat(ROAD) - Vec2::X * 1.5, 0.);
            for f in &mut play.fighters[..2] {
                (f.party, f.circles) = (1, 1);
            }
            play.fighters[1].name = "Ash".into();
            play.fighters[1].gear.pack = vec![thing("S01")];
            // The window shows it from the next tick on.
            tick(app, &[], &[]);
        };
        let there = |app: &App| {
            let actors = &state(game(app)).actors;
            (actors[..2].iter()).all(|a| a.at.distance(castle) < teleport::INSIDE)
        };
        gather(&mut app);
        choose(&mut app, tablet, "Take");
        assert!(me(&app).travel.as_ref().unwrap().party);
        travel(&mut app);
        assert!(there(&app));

        // The friend takes the player along, who holds a spell. That ends, also with the button down.
        gather(&mut app);
        let pick = Choice::Travel {
            tablet: items::index("S01").unwrap(),
            party: true,
        };
        let friend = Pad {
            pick: Some(pick),
            ..default()
        };
        game_mut(&mut app)
            .server
            .play_step([Pad::default(), friend]);
        point(&mut app, FIELD);
        tick(&mut app, &[KeyCode::Digit1], &[]);
        let mut held = 0;
        while !there(&app) {
            tick(&mut app, &[], &[MouseButton::Left]);
            held += u32::from(session(&app).active.is_some());
            assert!(held < 400);
        }
        assert!(held > 100, "{held}");
        for _ in 0..30 {
            assert!(session(&app).active.is_none());
            tick(&mut app, &[], &[MouseButton::Left]);
        }
        let line = "Ash took you along to the Castle circle";
        assert!(logged(&app, line), "{:?}", session(&app).log);

        // On a walk after a tap, which leads nowhere from there.
        gather(&mut app);
        game_mut(&mut app)
            .server
            .play_step([Pad::default(), friend]);
        let whole = state(game(&app)).balance().teleport.cast;
        wait(&mut app, whole - 30);
        tap(&mut app, GRASS);
        let mut walks = 0;
        while !there(&app) {
            assert!(goal(&app).is_some());
            tick(&mut app, &[], &[]);
            walks += 1;
            assert!(walks < 60);
        }
        assert!(walks > 10 && goal(&app).is_none(), "{walks}");
        wait(&mut app, 60);
        assert!(there(&app) && pace(&app) == 0.);
    }
    #[test]
    fn a_panel_that_closes_breaks_no_teleport() {
        use KeyCode::*;
        let mut app = crafter(bellward_effects::sim::Station::Anvil);
        let (_, play) = game_mut(&mut app).server.stage();
        play.fighters[0].circles = 1;
        game_mut(&mut app).server.endless(0, true);
        let pack = &mut gear(&mut app).pack;
        pack.push(thing("S01"));
        let tablet = Spot::Packed(pack.len() - 1);
        for close in [KeyF, Escape, KeyI] {
            tick(&mut app, &[KeyF], &[]);
            tick(&mut app, &[], &[]);
            assert!(session(&app).bench.is_some());
            choose(&mut app, tablet, "Teleport");
            wait(&mut app, 5);
            assert!(me(&app).travel.is_some());
            tick(&mut app, &[close], &[]);
            wait(&mut app, 5);
            assert!(session(&app).bench.is_none());
            assert!(me(&app).travel.is_some(), "{close:?}");
            let (_, play) = game_mut(&mut app).server.stage();
            play.fighters[0].travel = None;
            session_mut(&mut app).screen = None;
            wait(&mut app, 5);
        }
    }
    #[test]
    fn a_tap_walks_to_the_cursor_and_a_held_key_follows_it() {
        let mut app = stroller(ROAD);
        let ahead = (flat(GRASS) - flat(ROAD)).normalize();
        // Also with the other key, and with the longest press that is a tap.
        for (keys, buttons, down) in [(V, &[][..], 1), (&[], &[MouseButton::Back], 15)] {
            stand(&mut app, ROAD);
            aim(&mut app, GRASS);
            tick(&mut app, keys, buttons);
            let way = who(&app).locomotion;
            assert!(way.length() > 0. && way.dot(ahead) > 0.99 * way.length());
            for _ in 1..down {
                tick(&mut app, keys, buttons);
            }
            assert_eq!(goal(&app), None, "one cannot know yet that it is a tap");
            tick(&mut app, &[], &[]);
            assert!(goal(&app).unwrap().0.distance(flat(GRASS)) < 0.05);
            assert!(stroll(&mut app) < 100);
            assert!(off(&app, GRASS) < 0.16, "{}", off(&app, GRASS));
            wait(&mut app, 30);
            assert!(off(&app, GRASS) < 0.16 && pace(&app) == 0.);
        }
        // Held longer, it goes where the cursor is now, and stands as soon as one lets go.
        stand(&mut app, ROAD);
        for to in [GRASS, [40., -7., 0.]] {
            hold(&mut app, to, 130);
            assert!(off(&app, to) < 0.5 && goal(&app).is_none());
        }
        hold(&mut app, GRASS, 20);
        assert!(pace(&app) > 4.);
        wait(&mut app, 10);
        assert!(pace(&app) == 0. && off(&app, GRASS) > 2.);
    }
    #[test]
    fn a_walk_waits_for_its_way_and_leads_upstairs() {
        let mut app = stroller(ROAD);
        // Through the door of the inn, up the stairs, and across the floor there.
        for to in [[26., -15., 0.1], [25.3, -18.2, 2.8], [28., -17.5, 3.1]] {
            wait(&mut app, 60);
            let from = who(&app).at;
            tap(&mut app, to);
            // It stands until the way is there, and does not run into the wall.
            let mut ticks = 2;
            while who(&app).at == from {
                tick(&mut app, &[], &[]);
                ticks += 1;
                assert!(ticks <= 15);
            }
            let (at, height) = goal(&app).unwrap();
            assert!(at.distance(flat(to)) < 0.1 && (height - to[2]).abs() < 0.1);
            stroll(&mut app);
            assert!(off(&app, to) < 0.2, "{to:?} {}", who(&app).at);
            assert!((who(&app).lift - to[2]).abs() < 0.2);
        }
    }
    #[test]
    fn the_goal_is_the_ground_that_one_sees() {
        let mut app = stroller(ROAD);
        // A bridge and a dock.
        for (from, to) in [
            ([31., 40.5, 0.], [31.5, 50.2, 1.28]),
            ([93.5, 88.5, 0.], [98., 91.2, 0.44]),
        ] {
            stand(&mut app, from);
            tap(&mut app, to);
            let (at, height) = goal(&app).unwrap();
            assert!(at.distance(flat(to)) < 0.1 && (height - to[2]).abs() < 0.1);
            stroll(&mut app);
            assert!(off(&app, to) < 0.2, "{to:?} {}", who(&app).at);
            assert!((who(&app).lift - to[2]).abs() < 0.2);
        }
        // Beside a tree, a rock, somebody, a wall, one that runs along the line of sight, a table
        // and the ground under a counter. Each has its own reach.
        for (from, to, reach) in [
            ([35., 1., 0.], [33.24, 8.18, 1.], 0.34),
            ([20., 8., 0.], [15.09, 10.84, 0.6], 0.91),
            (ROAD, [41.2, -9.4, 1.], 0.38),
            ([30., -5., 0.], [24.5, -10.9, 1.2], 0.),
            ([86.71, 99.33, 0.1], [83.17, 103.95, 0.18], 0.),
            ([26., -15., 0.1], [28.75, -13.25, 0.92], 0.),
            ([40.08, -9.73, 0.], [49.2, -2.02, 0.05], 0.),
        ] {
            stand(&mut app, from);
            tap(&mut app, to);
            stroll(&mut app);
            let far = off(&app, to);
            assert!(far < 1.65 + reach, "{to:?} {far} {}", who(&app).at);
        }
        // Nobody gets into this corner under the roof, so one goes up to the house.
        let corner = [50.92, -19.28, 0.1];
        stand(&mut app, [42.98, -13.22, 0.]);
        tap(&mut app, corner);
        stroll(&mut app);
        assert!(off(&app, corner) < 4., "{}", who(&app).at);
        // From the top of a table one steps down.
        stand(&mut app, [24.6, -12., 0.92]);
        assert!(who(&app).lift > 0.9);
        tap(&mut app, [27., -13., 0.1]);
        stroll(&mut app);
        assert!(off(&app, [27., -13., 0.1]) < 0.2 && who(&app).lift < 0.2);
    }
    #[test]
    fn with_the_key_held_one_takes_no_long_way_round() {
        let mut app = stroller([27., -13., 0.1]);
        // The door is near. There one stands still close to the cursor.
        let out = [25.5, -9.5, 0.];
        hold(&mut app, out, 120);
        let at = who(&app).at;
        for _ in 0..60 {
            hold(&mut app, out, 1);
            assert!(who(&app).at == at && pace(&app) == 0.);
        }
        assert!(off(&app, out) < 0.4, "{at}");
        // To the place behind this wall the way is long, so one slides along the wall.
        let from = [23., -12., 0.1];
        stand(&mut app, from);
        hold(&mut app, [20., -14.5, 0.], 120);
        assert!(
            off(&app, from) > 2. && who(&app).lift > 0.09,
            "{}",
            who(&app).at
        );
        // A tap takes any way.
        wait(&mut app, 1);
        tap(&mut app, [20., -14.5, 0.]);
        stroll(&mut app);
        assert!(off(&app, [20., -14.5, 0.]) < 0.2 && who(&app).lift < 0.09);
        // With the cursor on a wall one stands beside it.
        stand(&mut app, [31.5, -9.5, 0.]);
        hold(&mut app, [27.5, -13., 0.1], 120);
        let at = who(&app).at;
        hold(&mut app, [27.5, -13., 0.1], 30);
        assert!(who(&app).at == at && pace(&app) == 0.);
    }
    #[test]
    fn a_tapped_walk_ends_when_one_does_something_else() {
        use KeyCode::*;
        let mut app = stroller(ROAD);
        wear(&mut app, &["A01", "P08"]);
        let ahead = (flat(GRASS) - flat(ROAD)).normalize();
        let set_out = |app: &mut App| {
            stand(app, ROAD);
            wait(app, 90);
            tap(app, GRASS);
            wait(app, 5);
            assert!(goal(app).is_some() && pace(app) > 2.);
        };
        set_out(&mut app);
        for _ in 0..15 {
            tick(&mut app, &[KeyD], &[]);
            assert_eq!(goal(&app), None);
        }
        assert!(who(&app).locomotion.x > 4.);
        // The roll still goes where the walk went.
        set_out(&mut app);
        let from = who(&app).at;
        tick(&mut app, &[ControlLeft], &[]);
        assert!(me(&app).roll > 0 && goal(&app).is_none());
        wait(&mut app, 10);
        let went = who(&app).at - from;
        assert!(went.dot(ahead) > 0.95 * went.length() && went.length() > 0.5);
        // To choose an element is no cast yet.
        set_out(&mut app);
        tick(&mut app, &[Digit1], &[]);
        assert!(goal(&app).is_some());
        tick(&mut app, &[Space], &[]);
        assert!(me(&app).gesture.action.is_some() && goal(&app).is_none());
        set_out(&mut app);
        tick(&mut app, &[], &[MouseButton::Left]);
        assert!(me(&app).gesture.action.is_some() && goal(&app).is_none());
        // On oneself too.
        set_out(&mut app);
        tick(&mut app, &[Digit2], &[]);
        assert!(goal(&app).is_some());
        tick(&mut app, &[], &[MouseButton::Middle]);
        assert!(session(&app).queued.is_none() && goal(&app).is_none());
        set_out(&mut app);
        tick(&mut app, &[KeyX], &[]);
        assert!(me(&app).blink_cd > 0 && goal(&app).is_none());
        // Knocked over, and dead.
        for deed in [
            |s: &mut Server| s.shove(0, bevy::math::Vec3::new(2., 2., 0.)),
            |s: &mut Server| s.stage().0[0].hp = 0.,
        ] {
            set_out(&mut app);
            deed(&mut game_mut(&mut app).server);
            wait(&mut app, 2);
            assert_eq!(goal(&app), None);
            game_mut(&mut app).server.stage().0[0].hp = 100.;
            wait(&mut app, 240);
        }
        set_out(&mut app);
        let focus = |app: &mut App, focused| {
            let world = app.world_mut();
            let mut window = world.query::<&mut Window>().single_mut(world).unwrap();
            window.focused = focused;
            tick(app, &[], &[]);
        };
        focus(&mut app, false);
        assert_eq!(goal(&app), None);
        focus(&mut app, true);
        wait(&mut app, 5);
        assert!(goal(&app).is_none() && pace(&app) == 0.);
        // Work at a bench.
        stand(&mut app, [59.98, 9.2, 0.]);
        tap(&mut app, [57., 7., 0.]);
        assert!(goal(&app).is_some());
        tick(&mut app, &[KeyF], &[]);
        assert!(goal(&app).is_none() && session(&app).screen.is_some());
        // The moves of a mob.
        let mut app = stroller(ROAD);
        session_mut(&mut app).animal = Some(Beast::Wolf);
        game_mut(&mut app).server.become_beast(Beast::Wolf);
        stand(&mut app, ROAD);
        tap(&mut app, GRASS);
        wait(&mut app, 30);
        assert!(goal(&app).is_some() && pace(&app) > 1.);
        tick(&mut app, &[], &[MouseButton::Left]);
        assert!(me(&app).beast.as_ref().unwrap().current().is_some());
        assert_eq!(goal(&app), None);
    }
    #[test]
    fn a_tapped_walk_goes_on_while_one_does_other_things() {
        use KeyCode::*;
        let mut app = stroller([46., -7., 0.]);
        wear(&mut app, &["A01", "T02"]);
        game_mut(&mut app).server.endless(0, false);
        let to = [33., -7., 0.];
        tap(&mut app, to);
        let also = |app: &mut App, keys: &[KeyCode], ticks: u32| {
            for _ in 0..ticks {
                tick(app, keys, &[]);
            }
            assert!(goal(app).is_some() && pace(app) > 3., "{keys:?}");
            let now = pace(app);
            wait(app, 1);
            now
        };
        assert!(also(&mut app, &[ShiftLeft], 25) > 6.);
        wait(&mut app, 12);
        // A tap on it is a dash in the direction of the walk.
        also(&mut app, &[ShiftLeft], 1);
        assert!(me(&app).dash > 0);
        wait(&mut app, 30);
        for open in [true, false] {
            also(&mut app, &[KeyI], 1);
            assert_eq!(session(&app).screen.is_some(), open);
        }
        let bottles = |app: &App| me(app).gear.count(items::index("T02").unwrap());
        let had = bottles(&app);
        also(&mut app, &[KeyQ], 1);
        assert_eq!(bottles(&app), had - 1);
        let armed = |app: &App| me(app).gear.worn.contains(&items::index("A01"));
        for (key, holds) in [(KeyG, false), (KeyF, true)] {
            also(&mut app, &[key], 1);
            assert_eq!(armed(&app), holds);
        }
        // The letters mean nothing else now.
        write(
            &mut app,
            &[(Enter, Key::Enter), (KeyW, Key::Character("w".into()))],
        );
        assert!(session(&app).chat.typing.is_some() && goal(&app).is_some());
        stroll(&mut app);
        assert!(off(&app, to) < 0.2, "{}", who(&app).at);
    }
    #[test]
    fn with_the_key_held_one_rolls_and_casts_on_the_way() {
        use KeyCode::*;
        let mut app = stroller([46., -7., 0.]);
        let to = [33., -7., 0.];
        let follows = |app: &App| who(app).locomotion.x < -4.;
        hold(&mut app, to, 30);
        assert!(follows(&app));
        tick(&mut app, &[KeyV, ControlLeft], &[]);
        assert!(me(&app).roll > 0);
        hold(&mut app, to, 60);
        assert!(me(&app).roll == 0 && follows(&app));
        tick(&mut app, &[KeyV, Digit1], &[]);
        tick(&mut app, &[KeyV, Space], &[]);
        assert!(me(&app).gesture.action.is_some());
        hold(&mut app, to, 30);
        assert!(follows(&app));
        // A direction key ends it, also when it is up again.
        tick(&mut app, &[KeyV, KeyS], &[]);
        for _ in 0..20 {
            tick(&mut app, &[KeyV, KeyS], &[]);
        }
        assert!(who(&app).locomotion.y > 4.);
        hold(&mut app, to, 15);
        assert_eq!(pace(&app), 0.);
    }
    #[test]
    fn a_place_without_a_way_gets_a_red_sign_and_nothing_else() {
        let mut app = stroller(FOOT);
        tap(&mut app, CLIFF);
        let (at, height, _) = session(&app).walk.sign().unwrap();
        assert!(at.distance(flat(CLIFF)) < 0.1 && height == 8.);
        for _ in 0..45 {
            assert!(goal(&app).is_none() && off(&app, FOOT) < 0.01);
            tick(&mut app, &[], &[]);
        }
        assert_eq!(session(&app).walk.sign(), None);
        // A walk from before goes on, and does not even stop.
        let to = [-88., -23.5, 0.];
        tap(&mut app, to);
        wait(&mut app, 10);
        let (before, brisk) = (goal(&app), pace(&app));
        aim(&mut app, CLIFF);
        for _ in 0..8 {
            tick(&mut app, V, &[]);
            assert_eq!(pace(&app), brisk);
        }
        tick(&mut app, &[], &[]);
        assert!(goal(&app) == before && pace(&app) == brisk);
        assert!(session(&app).walk.sign().is_some());
        while goal(&app).is_some() {
            tick(&mut app, &[], &[]);
        }
        assert!(off(&app, to) < 0.2, "{}", who(&app).at);
    }
    #[test]
    fn swimmers_ghosts_and_animals_walk_to_the_cursor_too() {
        // From the bank into the river, and out of it on the other side.
        let mut app = stroller([7., -5., 0.]);
        for to in [[1., -5., 0.], [-5.5, -5., 0.]] {
            tap(&mut app, to);
            stroll(&mut app);
            assert!(off(&app, to) < 0.2);
        }
        // The ghost of a body that can still be woken stays near it.
        stand(&mut app, ROAD);
        let (actors, play) = game_mut(&mut app).server.stage();
        (actors[0].hp, play.fighters[0].led) = (0., true);
        wait(&mut app, 3);
        assert!(me(&app).ghost.as_ref().unwrap().bound);
        tap(&mut app, GRASS);
        stroll(&mut app);
        let body = state(game(&app)).actors[0].at;
        assert!((2.8..3.01).contains(&who(&app).at.distance(body)));
        // A free one goes through the walls of the inn.
        for _ in 0..125 {
            tick(&mut app, &[KeyCode::KeyF], &[]);
        }
        assert!(!me(&app).ghost.as_ref().unwrap().bound);
        wait(&mut app, 60);
        let from = who(&app).at;
        let to = [26., -15., 0.1];
        tap(&mut app, to);
        let mut beside = 0f32;
        while goal(&app).is_some() {
            tick(&mut app, &[], &[]);
            let way = (flat(to) - from).normalize();
            beside = beside.max((who(&app).at - from).perp_dot(way).abs());
        }
        assert!(off(&app, to) < 0.2 && beside < 0.1);
        // The stag goes round by its own rules.
        let mut app = stroller(ROAD);
        game_mut(&mut app).server.become_beast(Beast::Stag);
        session_mut(&mut app).animal = Some(Beast::Stag);
        stand(&mut app, ROAD);
        for to in [GRASS, [45., -8., 0.]] {
            tap(&mut app, to);
            stroll(&mut app);
            assert!(off(&app, to) < 0.4);
        }
        // First it has to turn round.
        hold(&mut app, GRASS, 60);
        assert!(pace(&app) > 3.);
        hold(&mut app, GRASS, 200);
        assert!(off(&app, GRASS) < 0.6 && pace(&app) == 0.);
    }
    #[test]
    fn a_mob_has_its_moves_on_the_keys_of_the_player() {
        use MouseButton as Mouse;
        let mut app = ready(&[], 0);
        session_mut(&mut app).animal = Some(Beast::Dragon);
        app.world_mut()
            .resource_scope(|world, mut p: Mut<Session>| {
                p.reset(&mut world.resource_mut::<Game>().0)
            });
        game_mut(&mut app).server.endless(0, true);
        let now = |app: &App| {
            let mob = me(app).beast.as_ref().unwrap();
            mob.current().map(|m| m.name)
        };
        fn rest(app: &mut App) {
            while me(app).beast.as_ref().unwrap().act.is_some() {
                wait(app, 1);
            }
            wait(app, 30);
        }
        point(&mut app, Vec2::new(0.7, 0.4));
        let taps: [(&[KeyCode], &[Mouse], &str); 5] = [
            (&[], &[Mouse::Left], "bite"),
            (&[], &[Mouse::Right], "breath"),
            (&[KeyCode::Digit1], &[], "sweep"),
            (&[KeyCode::Digit2], &[], "gust"),
            (&[KeyCode::Space], &[], "take off"),
        ];
        for (keys, buttons, name) in taps {
            tick(&mut app, keys, buttons);
            assert_eq!(now(&app), Some(name));
            // It ends by itself, also what goes on while the key is down.
            rest(&mut app);
        }
        // From the air it comes down on whoever is there.
        tick(&mut app, &[KeyCode::Digit3], &[]);
        wait(&mut app, 60);
        assert_eq!(now(&app), Some("dive"));
        rest(&mut app);
        wait(&mut app, 400);
        // Held, the breath goes on for longer than its clip.
        for _ in 0..300 {
            tick(&mut app, &[], &[Mouse::Right]);
        }
        assert_eq!(now(&app), Some("breath"));
        // Another key counts from the moment it is new, and a click on the interface does not.
        rest(&mut app);
        let map = Vec2::new(0.95, 0.12);
        point(&mut app, map);
        tick(&mut app, &[], &[Mouse::Left]);
        assert!(session(&app).hover.is_some() && now(&app).is_none());
    }
    #[test]
    fn without_a_map_one_walks_straight() {
        let mut app = stroller(ROAD);
        session_mut(&mut app).walk = default();
        tap(&mut app, GRASS);
        assert!(pace(&app) > 0.);
        // The map is made meanwhile, and nobody waits for it.
        app.world_mut().run_system_once(find_ways).unwrap();
        stroll(&mut app);
        assert!(off(&app, GRASS) < 0.16);
        // On the small field there is none at all.
        let mut app = ready(&[], 0);
        tap(&mut app, [4., 3., 0.]);
        assert!(pace(&app) > 0.);
        stroll(&mut app);
        assert!(off(&app, [4., 3., 0.]) < 0.16);
    }
}
