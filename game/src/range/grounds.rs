use super::*;
use crate::ui::{
    LOG_TIME, Lie, REACH, RING_KEYS, demo,
    layout::{self, Case, Menu, Plan, Screen, Spot, View},
    page::Page,
    state,
    station::{self, Counter},
};
use bellward_effects::sim::{
    Action,
    Action::*,
    BENCHES, Beast, DT, Deed, Event, Gear, MAX_STACK, Make,
    Natural::*,
    Numbers, Pad, Refusal, Server, Skill, Snapshot, Spell,
    Spell::*,
    beasts::Place,
    items::{
        self, BLINK_RING, ITEMS, Kind, MAIN, OFF, Pick as Choice, RINGS, RUNE_PILE, RUNES, Shelf,
        Slot, book_limit, element,
    },
    rules::BLINK_TICKS,
};
use bellward_effects::{
    bots::{Bots, bonds},
    link::{World, race::Standing},
};
use bevy::input::keyboard::KeyboardInput;

pub const HUMANS: [&str; 6] = [
    "Reed Cutter",
    "Potter",
    "Drover",
    "Ferryman",
    "Ratcatcher",
    "Hearth Tender",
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
        },
        Cast(spell) => match spell {
            Beam => "Beam",
            Orb => "Orb",
            Nova => "Nova",
            Fire => "Fire",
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
pub const CAST_INPUTS: [&str; 3] = ["Left", "Right", "Space"];
pub const FORMS: [[Spell; 3]; BASES.len()] = [
    [Beam, Orb, Nova],
    [Fire, Spark, Inferno],
    [Chain, Burst, Strike],
    [Shield, Wall, Dome],
    [Link, Mend, Revive],
    [Push, Gust, Vortex],
    [Ice, Flash, Lance],
];
const DEFAULT: [usize; 5] = [0, 1, 6, 4, 5];
/// Seconds the line of keys stays after the start.
const TIP: f32 = 30.;
/// The element keys and the map setting. Older files hold only the keys.
const PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/target/grounds-bases.json");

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
        Refusal::Lacks(why) => {
            let text = why.words(&Numbers::default());
            text[..1].to_uppercase() + &text[1..]
        }
        Refusal::Nowhere(to) => match to {
            Place::Ground => "There is no place to land here",
            Place::Air => "You can only take off under the open sky",
            Place::Thread => "There is nothing here to climb",
            Place::Under => "The water is not deep enough to dive",
        }
        .into(),
        Refusal::Teleport(to, why) => {
            let text = why.words(to);
            text[..1].to_uppercase() + &text[1..]
        }
    }
}
/// What the log says about a piece of work.
fn found(item: Option<u8>, count: u8, skill: Skill, gain: u16) -> String {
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

/// The element keys, whether the map turns with the camera, and whether roofs are always off.
fn read(data: &[u8]) -> ([usize; 5], bool, bool) {
    let all: serde_json::Value = serde_json::from_slice(data).unwrap_or_default();
    let keys = all.get("keys").unwrap_or(&all).clone();
    let keys = serde_json::from_value(keys).ok().filter(valid);
    let on = |name| all.get(name).and_then(|v| v.as_bool()).unwrap_or(false);
    (keys.unwrap_or(DEFAULT), on("map_turns"), on("roofs_off"))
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
    pub item: u8,
    start: Vec2,
    pub moved: bool,
}
/// Page units the mouse moves before a press becomes a drag.
const DRAG_START: f32 = 5.;
/// Seconds "No page" stays red after a refusal.
const DENIED: f32 = 0.9;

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
    /// The open tab of the side panel.
    pub screen: Option<Screen>,
    /// The part of the UI under the mouse. It takes the mouse from the world.
    pub hover: Option<Spot>,
    /// The right-click list.
    pub menu: Option<Menu>,
    /// The open book or bag: its place in the pack and its item.
    pub open: Option<(usize, u8)>,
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
    /// Shows the test world for timing on the map.
    pub large: bool,
    pub paused: bool,
    /// The window has lost the keyboard. The world goes on, and the player stands still.
    away: bool,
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
    /// What the player types and hears.
    pub chat: crate::chat::Chat,
    /// Of a capture scene, which has no saved world.
    pub race: Option<Standing>,
    /// Seconds that P has been held over nobody.
    pub leaving: Option<f32>,
}
impl Default for Session {
    fn default() -> Self {
        let (slots, turning, roofless) = read(&std::fs::read(PATH).unwrap_or_default());
        Self {
            slots,
            queued: None,
            stack: 1,
            power: 1,
            stack_used: 1,
            active: None,
            screen: None,
            hover: None,
            menu: None,
            open: None,
            bench: None,
            counter: default(),
            pointer: false,
            drag: None,
            denied: None,
            slot: 0,
            zoom: 1,
            turning,
            roofless,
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
            wait: [false; 3],
            noted: None,
            drill_start: 0,
            sides: None,
            animal: None,
            bots: default(),
            world: None,
            chat: default(),
            race: None,
            leaving: None,
        }
    }
}
pub fn start(mut game: ResMut<Game>, mut play: ResMut<Session>, capture: Option<Res<Capture>>) {
    let g = &mut game.0;
    g.scene = LIVE;
    play.reset(g);
    g.frame.cam.update(LIVE, g.server.snapshot());
    g.frame.cam.zoom = 1.;
    // Captures step the world themselves.
    g.playing = capture.is_none();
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
        if self.world.is_none() {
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
        self.active = None;
        self.queued = None;
        self.stack = 1;
        self.power = 1;
        self.drill_start = 0;
        self.menu = None;
        self.open = None;
        self.bench = None;
        self.drag = None;
        self.denied = None;
        self.noted = None;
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
        self.large = false;
        self.paused = false;
        self.log.clear();
        self.chat = default();
        self.tip = 0.;
        self.slots = DEFAULT;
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
            Some(slot) => Some(Cast(FORMS[self.slots[slot]][input])),
            None if input < 2 => gear.action(input),
            None => None,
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
        let f = &g.server.snapshot().play.as_ref().unwrap().fighters[0];
        for &event in &f.events {
            if let Event::Refused(Refusal::Page(spell)) = event {
                let slot = self.slots.iter().position(|&b| FORMS[b][2] == spell);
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
                Event::NewCircle(_) | Event::TeleportBroke(..) | Event::Teleported { .. } => {
                    continue;
                }
            };
            self.tell(&text);
        }
        let last = self.noted;
        self.noted = f.notice.map(|n| n.age);
        let Some(n) = f.notice.filter(|n| last.is_none_or(|age| n.age <= age)) else {
            return;
        };
        let name = ITEMS[usize::from(n.item)].name;
        let ring = (0..2).find(|&i| f.gear.worn[RINGS[i]] == Some(n.item));
        let text = match (n.deed, ring) {
            (Deed::Took, Some(i)) if f.gear.blinks(i) => {
                format!("Took {name}. {} blinks", RING_KEYS[i])
            }
            (Deed::Took, Some(i)) => format!("Took {name}, ring slot {}", RING_KEYS[i]),
            (Deed::Took, None) => format!("Took {name}"),
            (Deed::Dropped, _) => format!("Dropped {name}"),
            (Deed::Drank, _) => format!("Drank {name}"),
        };
        self.tell(&text);
    }
    /// What the UI shows now, for its layout.
    pub fn view(&self, g: &Range, size: Vec2) -> View<'_> {
        let s = state(g);
        let f = &s.play.as_ref().unwrap().fighters[0];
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
            tip: self.tip > 0. && f.beast.is_none(),
            north: Lie::new(self.turning, &g.frame.cam).north(),
            animal: f.beast.is_some(),
            teams: self.standing().map_or(0, |r| r.teams.len()),
        }
    }
    /// How the race stands, if there is one.
    pub fn standing(&self) -> Option<&Standing> {
        (self.world.as_ref()).map_or(self.race.as_ref(), World::standing)
    }
    /// Let go of everything. Inputs still down must be released before they act.
    fn let_go(&mut self, g: &mut Range) {
        self.pad = default();
        self.tap = None;
        self.active = None;
        self.wait = [true; 3];
        self.menu = None;
        self.drag = None;
        self.hover = None;
        g.server.cancel_hand(0);
    }
    fn pause(&mut self, g: &mut Range) {
        self.let_go(g);
        g.playing = false;
        self.elapsed = 0.;
        self.paused = true;
    }
    fn resume(&mut self, g: &mut Range) {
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
        let p = &g.server.snapshot().actors[0];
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
    fn record(&self) -> Vec<u8> {
        let all = serde_json::json!({ "keys": self.slots, "map_turns": self.turning, "roofs_off": self.roofless });
        serde_json::to_vec(&all).unwrap()
    }
    fn save(&self) {
        if !cfg!(test)
            && let Err(e) = std::fs::write(PATH, self.record())
        {
            warn!("Settings save failed: {e}")
        }
    }
    /// Place of the open book or bag. Things before it may have come and gone.
    pub fn opened(&self, gear: &Gear) -> Option<usize> {
        let (place, item) = self.open?;
        (0..gear.pack.len())
            .filter(|&i| gear.pack[i].item == item)
            .min_by_key(|i| i.abs_diff(place))
    }
    /// Item and page uses of what lies at a part of the panel.
    pub fn held_by(gear: &Gear, spot: Spot) -> Option<(u8, u8)> {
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
                    Kind::Potion => Plan::Do(vec![Choice::Drink(thing.item)]),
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
        let gear = &state(g).play.as_ref().unwrap().fighters[0].gear;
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
                if info.kind == Kind::Potion {
                    add("Drink", name(), one(Choice::Drink(item)));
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
        let gear = &state(g).play.as_ref().unwrap().fighters[0].gear;
        let steps = match plan {
            Plan::Do(steps) => steps,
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
            && state(g).actors[0].hp >= state(g).play.as_ref().unwrap().most_health(0)
        {
            self.tell("Your health is already full");
        }
        self.pad.pick = Some(first);
    }
    /// The step for this tick. A capture script asks for it itself.
    pub fn step(&mut self) -> Option<Choice> {
        self.pad.pick.take()
    }
    /// A press of the mouse on the UI. Things on the panel wait for the release.
    pub fn press(&mut self, g: &Range, spot: Spot, right: bool, at: Vec2) {
        let gear = &state(g).play.as_ref().unwrap().fighters[0].gear;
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
        let gear = &state(g).play.as_ref().unwrap().fighters[0].gear;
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
            _ if right => {}
            Spot::Shut => self.open = None,
            Spot::Tab(to) => self.toggle(to),
            Spot::Key(i) => self.slot = i,
            Spot::Base(base) => self.assign(base),
            Spot::Defaults => {
                self.slots = DEFAULT;
                self.clear();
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
        pad.action = self
            .tap
            .take()
            .or_else(|| self.active.map(|(_, action)| action));
        let cam = &g.frame.cam;
        pad.power = if pad.own.is_some() {
            self.stack_used
        } else {
            self.power
        };
        // The cursor points at things on the storey of the player.
        let lift = g.server.snapshot().self_of(0).lift;
        pad.aim = cam.mouse(g.cursor, lift + 1.);
        let gesture = g.server.snapshot().play.as_ref().unwrap().fighters[0].gesture;
        let strike = pad.action == Some(Cast(Strike))
            || gesture.action == Some(Cast(Strike)) && gesture.release == 0;
        pad.ground = if strike && pad.ring.is_none() {
            cam.strike_aim(g.cursor, g.server.snapshot())
        } else {
            cam.mouse(g.cursor, lift)
        };
        pad.movement = cam.walk(pad.movement);
        let mut pads = if let Some(world) = &mut self.world {
            world.before(&g.server)
        } else if self.bots.is_empty() {
            vec![pad, self.rival(g)]
        } else {
            self.bots.pads(g.server.snapshot())
        };
        pads[0] = pad;
        // The practice attack takes the place of the first bot.
        if self.drill > 0 {
            pads[1] = self.rival(g);
        }
        self.before = Some(g.server.snapshot().clone());
        g.server.play_step(pads);
        if let Some(world) = &mut self.world {
            world.after(&mut g.server);
            let notices = std::mem::take(&mut world.notices);
            notices.iter().for_each(|n| self.tell(n));
        }
        let state = g.server.snapshot();
        let fighter = &state.play.as_ref().unwrap().fighters[0];
        // An action held before a roll or dash ends with it. One pressed during it goes on after.
        if fighter.roll == 1
            || fighter.dash == 1
            || fighter.blink_cd == BLINK_TICKS
            || fighter.stagger > 0
            || fighter.doll.is_some()
            || fighter.frozen > 0.
            || state.actors[0].hp <= 0.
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
        self.chat.listen(bots, s.tick, |i| bonds::name(s, i));
        g.frame.cam.update(LIVE, g.server.snapshot());
    }
    pub fn draw(&mut self, g: &mut Range, dt: f32, aspect: f32) {
        g.frame.cam.ratio = aspect.clamp(0.4, 3.5);
        g.frame.cam.update(LIVE, g.server.snapshot());
        if g.playing {
            // A window that nobody sees may get only one frame a second.
            self.elapsed += dt.min(if self.away { 2.5 } else { 0.13 });
            while self.elapsed >= DT {
                self.draw_inputs(g);
                self.elapsed -= DT;
            }
        } else if let Some(world) = &mut self.world {
            world.listen(&g.server);
        }
        let new = g.server.snapshot();
        let old = self.before.as_ref();
        g.shown = old.and_then(|old| new.since(old, self.elapsed / DT));
        let shown = g.shown.as_ref().unwrap_or(new);
        g.frame.cam.follow(shown);
        g.frame.cam.update(LIVE, shown);
        g.frame.lamplit = true;
        g.frame.company = crate::company::circles(self, g);
        let new = g.server.snapshot();
        g.frame.paint(g.shown.as_ref().unwrap_or(new));
    }
    /// Inputs held down, for tests.
    #[cfg(test)]
    pub fn hold(&mut self, pad: Pad) {
        self.pad = pad;
        self.active = pad.action.map(|action| (0, action));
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
            || crate::bouts::scene(self, g, name, t)
            || crate::worlds::scene(self, g, name, t)
            || crate::deaths::scene(self, g, name, t)
            || crate::company::scene(self, g, name, t)
            || crate::chat::scene(self, g, name, t)
            || crate::gather::scene(self, g, name, t)
            || crate::crafts::scene(self, g, name, t)
            || crate::beasts::scene(self, g, name, t)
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
                let to = p.aim - g.server.snapshot().actors[0].at;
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
                    g.server.snapshot().actors[0].at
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
        return p.leave();
    }
    let s = g.server.snapshot();
    let (me, play) = (&s.actors[0], s.play.as_ref().unwrap());
    if me.hp > 0.
        && play.reachable(me.at, me.lift).is_none()
        && let Some(bench) = play.bench(me)
    {
        p.visit(g, bench);
    }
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
    use KeyCode::*;
    let g = &mut game.0;
    let p = &mut *session;
    // While somebody types, the game sees no key at all.
    let none = ButtonInput::default();
    let typing = window.focused && crate::chat::keys(p, g, typed.read(), &keys);
    let keys = if typing { &none } else { &*keys };
    let pressed = |key| keys.just_pressed(key);
    let axis = |a, b| i32::from(keys.pressed(a)) - i32::from(keys.pressed(b));
    // Of two opposite keys the one pressed last counts, so a quick change never stands still.
    for (n, (a, b)) in [(KeyD, KeyA), (KeyS, KeyW)].into_iter().enumerate() {
        p.latest[n] = match (keys.just_pressed(a), keys.just_pressed(b)) {
            (true, false) => 1,
            (false, true) => -1,
            _ => p.latest[n],
        };
    }
    let buttons = [MouseButton::Left, MouseButton::Right];
    // Left, Right and Space, in the order of `CAST_INPUTS`.
    let held = [
        mouse.pressed(buttons[0]),
        mouse.pressed(buttons[1]),
        keys.pressed(Space),
    ];
    let hit = [
        mouse.just_pressed(buttons[0]),
        mouse.just_pressed(buttons[1]),
        pressed(Space),
    ];
    for (wait, held) in p.wait.iter_mut().zip(held) {
        *wait &= held;
    }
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
    let hit = hit.map(|hit| hit && !p.away);
    p.away = false;
    if let Some(xy) = window.cursor_position() {
        g.cursor = xy / window.size().max(Vec2::ONE) * 2. - Vec2::ONE;
    }
    if pressed(F1) {
        p.hud = !p.hud
    }
    if pressed(F5) {
        p.tell(&crate::rebalance::again(g));
    }
    // An animal has no use for them, and says nothing about it.
    let animal = p.animal.is_some();
    for (screen, key) in [
        (Screen::Pack, KeyI),
        (Screen::Elements, Tab),
        (Screen::Help, KeyH),
    ] {
        if pressed(key) && !animal {
            p.toggle(screen);
            if screen == Screen::Help {
                p.tip = 0.;
            }
        }
    }
    if pressed(Enter) && !p.paused {
        if !animal {
            crate::chat::open(p);
        }
    } else if pressed(Enter) || pressed(Escape) {
        if p.paused {
            p.resume(g);
        } else if pressed(Escape) && (p.menu.take().is_some() || p.drag.take().is_some()) {
        } else if pressed(Escape) && p.screen.is_some() {
            p.leave();
            p.screen = None;
        } else {
            p.pause(g);
        }
    }
    let size = Page::size(window.width() / window.height().max(1.));
    let at = (g.cursor + Vec2::ONE) * 0.5 * size;
    p.hover = if p.hud {
        layout::hit(&p.view(g, size), at)
    } else {
        None
    };
    // A press on the UI, or one that closes the list, never reaches the world.
    let mut taken = p.hover.is_some();
    if hit[0] || hit[1] {
        if let Some(spot) = p.hover {
            p.press(g, spot, hit[1], at);
        } else {
            taken |= p.menu.take().is_some();
        }
    }
    p.haul(g, held[0], at);
    let company = crate::company::Keys {
        ask: [pressed(KeyP), keys.pressed(KeyP)],
        friend: pressed(KeyB),
    };
    if g.playing && !animal {
        crate::company::keys(p, g, company, time.delta_secs());
    }
    let num = [Digit1, Digit2, Digit3, Digit4, Digit5]
        .into_iter()
        .position(pressed);
    if let Some(n) = num.filter(|_| !animal) {
        p.queue(n);
    }
    if pressed(Backspace) {
        p.clear();
    }
    if pressed(KeyR) {
        p.reset(g)
    }
    // They would take a character of a saved world away from its script.
    let free = p.world.is_none() && !animal;
    if pressed(KeyK) && free {
        p.human = (p.human + 1) % 6;
        g.server.choose_human(p.human)
    }
    if pressed(KeyJ) && free {
        g.server.cancel_drill();
        p.drill = (p.drill + 1) % DRILLS.len();
        p.drill_start = g.server.snapshot().tick;
    }
    let turn = (axis(KeyE, KeyZ) + axis(ArrowRight, ArrowLeft)).clamp(-1, 1);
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
    if p.active.is_some_and(|(i, _)| !held[i]) {
        p.active = None;
    }
    if animal && !taken {
        // It strikes with its head, whatever the action is called.
        if hit[0] && !p.wait[0] {
            p.tap = Some(Natural(Butt));
        }
    } else if !taken {
        let gear = &state(g).play.as_ref().unwrap().fighters[0].gear;
        if p.active.is_none()
            && let Some(i) = (0..3).find(|&i| hit[i] && !p.wait[i])
        {
            if let Some(action) = p.binding(i, gear) {
                p.power = if p.queued.is_some() { p.stack } else { 1 };
                p.pad.off = p.queued.is_none() && i == 1;
                p.clear();
                p.tap = Some(action);
                p.active = held[i].then_some((i, action));
            } else if i == 2 {
                p.tell("Queue an element first: 1 to 5");
            }
        }
        if mouse.just_pressed(MouseButton::Middle) {
            if let Some(slot) = p.queued {
                p.pad.own = Some(p.slots[slot]);
                p.stack_used = p.stack;
                p.clear();
            } else {
                p.tell("Queue an element first: 1 to 5");
            }
        }
        for (n, key) in [KeyX, KeyC].into_iter().enumerate() {
            if !pressed(key) {
                continue;
            }
            if gear.blinks(n) {
                p.pad.ring = Some(n);
            } else if let Some(item) = gear.worn[RINGS[n]] {
                let name = ITEMS[usize::from(item)].name;
                p.tell(&format!("{name} has no power yet"));
            } else {
                p.tell(&format!("No ring in slot {}", RING_KEYS[n]));
            }
        }
    }
    let way = |n: usize, a, b| {
        let both = keys.pressed(a) && keys.pressed(b);
        (if both { p.latest[n] } else { axis(a, b) }) as f32
    };
    p.pad.movement = Vec2::new(way(0, KeyD, KeyA), way(1, KeyS, KeyW));
    p.pad.sprint = keys.pressed(ShiftLeft) || keys.pressed(ShiftRight);
    p.pad.roll |= pressed(ControlLeft) || pressed(ControlRight);
    p.pad.pickup |= pressed(KeyF);
    p.pad.hold = keys.pressed(KeyF);
    p.pad.drop |= pressed(KeyG);
    p.pad.quaff |= pressed(KeyQ);
    if pressed(KeyF) && !animal {
        station_key(p, g);
    }
    if pressed(KeyF) || pressed(KeyG) {
        // The held action belonged to the old hands.
        p.active = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bellward_effects::sim::{
        BOOK, Balance, Fighter,
        Kind::*,
        Numbers,
        items::{self, PICKAXE},
        rules::START_RUNES,
    };
    use bevy::input::keyboard::Key;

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
        for b in [MouseButton::Left, MouseButton::Right, MouseButton::Middle] {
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
        let word = |app: &App| crate::ui::hud::strain_word(me(app)).trim_end();
        game_mut(&mut app).server.stage().1.fighters[0].stamina = 2.;
        for _ in 0..20 {
            tick(&mut app, &[KeyA, ShiftLeft], &[]);
        }
        assert_eq!((me(&app).stamina, word(&app)), (0., "Release Shift"));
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
            for _ in 0..3 {
                tick(&mut app, if held { &[Space] } else { &[] }, &[]);
            }
            let hit = game(&app)
                .server
                .snapshot()
                .effects
                .iter()
                .find(|e| e.kind == Hit(Strike))
                .unwrap();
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
    #[test]
    fn settings_are_saved_and_old_files_still_load() {
        for (turning, roofless) in [(false, true), (true, false)] {
            let p = Session {
                slots: [6, 5, 4, 3, 2],
                turning,
                roofless,
                ..default()
            };
            assert_eq!(read(&p.record()), ([6, 5, 4, 3, 2], turning, roofless));
        }
        assert_eq!(read(b"[3,1,6,4,5]"), ([3, 1, 6, 4, 5], false, false));
        for broken in [&b""[..], b"[1,1,1,1,1]", b"{}", b"7", b"[0,1"] {
            assert_eq!(read(broken), (DEFAULT, false, false));
        }
        let keys_broken = br#"{"keys":[9,0,1,2,3],"map_turns":true}"#;
        assert_eq!(read(keys_broken), (DEFAULT, true, false));
    }
}
