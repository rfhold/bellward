use super::*;
use crate::ui::{
    LOG_TIME, REACH, RING_KEYS, demo, is_potion,
    layout::{self, Menu, Screen, Spot, View},
    page::Page,
};
use bellward_effects::sim::{
    Action,
    Action::*,
    DT, Deed, Event, Gear, MAX_STACK, Pad, Refusal, Server, Snapshot, Spell,
    Spell::*,
    items::{BLINK_RING, ITEMS, Kind, MAIN, OFF, Pick as Choice, RINGS, Shelf, Slot, book_limit},
    rules::BLINK_TICKS,
};

pub const KEEPERS: [&str; 6] = [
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
const PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/target/grounds-bases.json");

/// What the log says when something is refused.
pub fn reason(why: Refusal) -> String {
    match why {
        Refusal::Runes(e) => format!("Not enough {} runes", BASES[e].to_lowercase()),
        Refusal::Page(s) => format!("No {} page in your book", label(Cast(s))),
        Refusal::Guard => "Your guard is broken. Catch your breath".into(),
        Refusal::Tired => "Too tired to roll".into(),
        Refusal::PackFull => "Your pack is full".into(),
        Refusal::BookFull => "No room in that book".into(),
        Refusal::SelfCast(e) => format!("{} does nothing on yourself", BASES[e]),
        Refusal::Needless(4) => "Your health is already full".into(),
        Refusal::Needless(_) => "You are dry and warm".into(),
    }
}

fn valid(slots: &[usize; 5]) -> bool {
    slots
        .iter()
        .enumerate()
        .all(|(i, b)| *b < BASES.len() && !slots[..i].contains(b))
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
    /// The element key being changed on the elements tab.
    pub slot: usize,
    /// Zoom step of the map.
    pub zoom: usize,
    pub paused: bool,
    /// What happened, with the age of each line in seconds.
    pub log: Vec<(String, f32)>,
    /// Seconds left for the line of keys at the top.
    pub tip: f32,
    pub keeper: usize,
    pub drill: usize,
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
}
impl Default for Session {
    fn default() -> Self {
        let slots = std::fs::read(PATH)
            .ok()
            .and_then(|v| serde_json::from_slice(&v).ok())
            .filter(valid)
            .unwrap_or(DEFAULT);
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
            slot: 0,
            zoom: 1,
            paused: false,
            log: vec![],
            tip: TIP,
            keeper: 0,
            drill: 0,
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
        play.keeper = parts
            .next()
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(0)
            .min(5);
        g.server.choose_keeper(play.keeper);
        play.tip = 0.;
        g.playing = false;
        for tick in 0..ticks {
            play.study(g, spell, tick);
        }
    }
}
impl Session {
    pub fn reset(&mut self, g: &mut Range) {
        g.server = Server::grounds(self.seed);
        g.server.choose_keeper(self.keeper);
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
        self.noted = None;
    }
    pub fn overlay(&mut self, overlay: Overlay) {
        self.hud = overlay != Overlay::Clean;
        self.damage_only = overlay == Overlay::Hits;
        self.screen = None;
        self.hover = None;
        self.menu = None;
        self.zoom = 1;
        self.paused = false;
        self.log.clear();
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
    }
    /// Write what the simulation says about items into the log.
    pub fn listen(&mut self, g: &Range) {
        let f = &g.server.snapshot().play.as_ref().unwrap().fighters[0];
        for &event in &f.events {
            let text = match event {
                Event::Refused(why) => reason(why),
                Event::RanOut(e) => format!("You ran out of {} runes", BASES[e].to_lowercase()),
                Event::Crumbled(page) => {
                    format!("Your {} crumbles", ITEMS[usize::from(page)].name)
                }
                Event::GuardBroke => "Your guard breaks".into(),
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
        let s = g.server.snapshot();
        let f = &s.play.as_ref().unwrap().fighters[0];
        View {
            size,
            screen: self.screen,
            pack: f.gear.pack.len(),
            leaves: f.gear.held_limit(),
            chips: crate::ui::chips(s, f).len(),
            menu: self.menu.as_ref(),
            tip: self.tip > 0.,
        }
    }
    /// Let go of everything. Inputs still down must be released before they act.
    fn pause(&mut self, g: &mut Range) {
        self.pad = default();
        self.tap = None;
        self.active = None;
        self.wait = [true; 3];
        self.menu = None;
        g.server.cancel_hand(0);
        g.server.cancel_hands();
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
        self.screen = (self.screen != Some(screen)).then_some(screen);
        self.hud = true;
    }
    /// Put an element on the chosen key. One that has a key trades places.
    fn assign(&mut self, base: usize) {
        let old = self.slots[self.slot];
        if let Some(other) = self.slots.iter().position(|&b| b == base) {
            self.slots[other] = old;
        }
        self.slots[self.slot] = base;
        self.save();
    }
    fn save(&mut self) {
        self.clear();
        if !cfg!(test)
            && let Err(e) = std::fs::write(PATH, serde_json::to_vec(&self.slots).unwrap())
        {
            warn!("Loadout save failed: {e}")
        }
    }
    /// The actions of an item in the pack or on the body.
    pub fn list(&mut self, g: &Range, spot: Spot, at: Vec2) {
        let gear = &g.server.snapshot().play.as_ref().unwrap().fighters[0].gear;
        self.menu = match spot {
            Spot::Packed(i) => gear.pack.get(i).map(|thing| {
                let item = thing.item;
                let info = thing.info();
                let mut deeds = vec![];
                if is_potion(item) {
                    deeds.push(("Drink", Choice::Drink(item)));
                }
                if info.slot != Slot::Pack {
                    deeds.push(("Wear", Choice::Wear(i)));
                }
                if info.kind == Kind::Page {
                    let books = (0..gear.pack.len())
                        .filter(|&b| gear.pack[b].pages.len() < book_limit(gear.pack[b].item));
                    let held = (gear.held_limit() > 0).then_some(Shelf::Held);
                    if let Some(into) = held.or(books.map(Shelf::Packed).next()) {
                        deeds.push(("Bind", Choice::Shelve { place: i, into }));
                    }
                }
                if !thing.pages.is_empty() {
                    let from = Shelf::Packed(i);
                    deeds.push(("Take a page from", Choice::Unshelve { from, page: 0 }));
                }
                deeds.push(("Drop", Choice::DropPack(i)));
                if thing.count > 1 {
                    deeds.push(("Drop all", Choice::DropStack(i)));
                }
                Menu { at, item, deeds }
            }),
            Spot::Worn(slot) => {
                // A two-handed item is dropped from the main hand.
                let slot = if slot == OFF && gear.two_handed() {
                    MAIN
                } else {
                    slot
                };
                gear.worn[slot].map(|item| Menu {
                    at,
                    item,
                    deeds: vec![
                        ("Pack", Choice::Stow(slot)),
                        ("Drop", Choice::DropWorn(slot)),
                    ],
                })
            }
            _ => None,
        };
    }
    fn act(&mut self, g: &Range, choice: Choice) {
        if self.paused {
            return;
        }
        if let Choice::Drink(item) = choice
            && ITEMS[usize::from(item)].id == "T01"
            && g.server.snapshot().actors[0].hp >= 100.
        {
            self.tell("Your health is already full");
        }
        self.pad.pick = Some(choice);
    }
    fn click(&mut self, g: &Range, spot: Spot, right: bool, at: Vec2) {
        if let Some(menu) = self.menu.take() {
            match spot {
                Spot::Deed(i) => return self.act(g, menu.deeds[i].1),
                Spot::Menu => {
                    self.menu = Some(menu);
                    return;
                }
                _ => {}
            }
        }
        let gear = &g.server.snapshot().play.as_ref().unwrap().fighters[0].gear;
        match spot {
            Spot::Packed(i) if !right && gear.pack.get(i).is_some_and(|t| is_potion(t.item)) => {
                self.act(g, Choice::Drink(gear.pack[i].item));
            }
            Spot::Leaf(page) if page < gear.book.len() => {
                let from = Shelf::Held;
                self.act(g, Choice::Unshelve { from, page });
            }
            Spot::Rune(e) if right => self.act(g, Choice::DropRunes(e)),
            Spot::Packed(_) | Spot::Worn(_) => self.list(g, spot, at),
            _ if right => {}
            Spot::Tab(to) => self.toggle(to),
            Spot::Key(i) => self.slot = i,
            Spot::Base(base) => self.assign(base),
            Spot::Defaults => {
                self.slots = DEFAULT;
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
        pad.aim = cam.mouse(g.cursor, 1.);
        let gesture = g.server.snapshot().play.as_ref().unwrap().fighters[0].gesture;
        let strike = pad.action == Some(Cast(Strike))
            || gesture.action == Some(Cast(Strike)) && gesture.release == 0;
        pad.ground = if strike && pad.ring.is_none() {
            cam.strike_aim(g.cursor, g.server.snapshot())
        } else {
            cam.mouse(g.cursor, 0.)
        };
        pad.movement = cam.walk(pad.movement);
        let other = self.rival(g);
        self.before = Some(g.server.snapshot().clone());
        g.server.play_step([pad, other]);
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
        self.listen(g);
        g.frame.cam.update(LIVE, g.server.snapshot());
    }
    pub fn draw(&mut self, g: &mut Range, dt: f32, aspect: f32) {
        g.frame.cam.ratio = aspect.clamp(0.4, 3.5);
        g.frame.cam.update(LIVE, g.server.snapshot());
        if g.playing {
            self.elapsed += dt.min(0.13);
            while self.elapsed >= DT {
                self.draw_inputs(g);
                self.elapsed -= DT;
            }
        }
        let new = g.server.snapshot();
        let old = self.before.as_ref();
        g.shown = old.and_then(|old| new.since(old, self.elapsed / DT));
        if let Some(shown) = &g.shown {
            g.frame.cam.update(LIVE, shown);
        }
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
        // `by/5/2/line/K03` moves a line-up of Keepers to that spot.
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
        // `near-` steps up close to the wounded Keeper.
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
            // Step in next to the first Keeper, then act.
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
            // Hold on a Keeper who runs, then let go and pick another.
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

pub fn input(
    mut game: ResMut<Game>,
    mut session: ResMut<Session>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    scroll: Res<AccumulatedMouseScroll>,
    time: Res<Time>,
    window: Single<&Window>,
) {
    use KeyCode::*;
    let g = &mut game.0;
    let p = &mut *session;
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
        if g.playing {
            p.pause(g);
        }
        return;
    }
    if let Some(xy) = window.cursor_position() {
        g.cursor = xy / window.size().max(Vec2::ONE) * 2. - Vec2::ONE;
    }
    if pressed(F1) {
        p.hud = !p.hud
    }
    for (screen, key) in [
        (Screen::Pack, KeyI),
        (Screen::Elements, Tab),
        (Screen::Help, KeyH),
    ] {
        if pressed(key) {
            p.toggle(screen);
            if screen == Screen::Help {
                p.tip = 0.;
            }
        }
    }
    if pressed(Enter) || pressed(Escape) {
        if p.paused {
            p.resume(g);
        } else if pressed(Escape) && p.menu.take().is_some() {
        } else if pressed(Escape) && p.screen.is_some() {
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
            p.click(g, spot, hit[1], at);
        } else {
            taken |= p.menu.take().is_some();
        }
    }
    let num = [Digit1, Digit2, Digit3, Digit4, Digit5]
        .into_iter()
        .position(pressed);
    if let Some(n) = num {
        p.queue(n);
    }
    if pressed(Backspace) {
        p.clear();
    }
    if pressed(KeyR) || pressed(KeyN) {
        if pressed(KeyN) {
            p.seed = p.seed.wrapping_add(1)
        }
        p.reset(g)
    }
    if pressed(KeyK) {
        p.keeper = (p.keeper + 1) % 6;
        g.server.choose_keeper(p.keeper)
    }
    if pressed(KeyJ) {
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
        g.frame.cam.zoom = (g.frame.cam.zoom + wheel * 0.10).clamp(0.79, 2.6);
    }
    if !g.playing {
        return;
    }
    if p.active.is_some_and(|(i, _)| !held[i]) {
        p.active = None;
    }
    if !taken {
        let gear = &g.server.snapshot().play.as_ref().unwrap().fighters[0].gear;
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
    p.pad.drop |= pressed(KeyG);
    p.pad.quaff |= pressed(KeyQ);
    if pressed(KeyF) || pressed(KeyG) {
        // The held action belonged to the old hands.
        p.active = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bellward_effects::sim::{
        BOOK, Fighter,
        Kind::*,
        items,
        rules::{START_RUNES, rune_cost},
    };

    fn controls() -> App {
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
    fn me(app: &App) -> &Fighter {
        &game(app).server.snapshot().play.as_ref().unwrap().fighters[0]
    }
    fn session(app: &App) -> &Session {
        app.world().resource::<Session>()
    }
    fn wear(app: &mut App, ids: &[&str]) {
        for id in ids {
            app.world_mut().resource_mut::<Game>().0.server.equip(0, id);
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
    fn queue_latches_one_cast_and_focus_loss_cancels() {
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
        tick(&mut app, &[], &[Left]);
        assert!(!game(&app).playing);
        assert_eq!(game(&app).server.snapshot().tick, now);
        let world = app.world_mut();
        world
            .query::<&mut Window>()
            .single_mut(world)
            .unwrap()
            .focused = true;
        tick(&mut app, &[Enter], &[Left]);
        for _ in 0..8 {
            tick(&mut app, &[], &[Left]);
        }
        assert!(
            !game(&app)
                .server
                .snapshot()
                .effects
                .iter()
                .any(|e| matches!(e.kind, Ray(Ice)))
        );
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
        assert_eq!(session(&app).seed, 35);
        tick(&mut app, &[KeyN], &[]);
        tick(&mut app, &[Digit4], &[]);
        let p = session(&app);
        assert_eq!((p.keeper, p.drill, p.seed), (1, 1, 36));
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
            tick(&mut app, &[key], &[]);
            assert!(!game(&app).playing && session(&app).paused);
            tick(&mut app, &[], &[]);
            tick(&mut app, &[key], &[]);
            assert!(game(&app).playing && !session(&app).paused);
        }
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
        gear.book = items::PAGES.map(|(id, _)| items::Page::new(id)).to_vec();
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
                    let cost = rune_cost(level);
                    assert!(
                        spent >= cost && spent % cost == 0,
                        "{spell:?} {level}: {spent}"
                    );
                    if let Some(page) = spell.page() {
                        let page = me(&app).gear.book.iter().find(|p| p.item == page);
                        let fresh = items::PAGES
                            .iter()
                            .find(|p| Some(p.1) > page.map(|p| p.uses));
                        assert!(fresh.is_some());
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
        assert_eq!(game(&app).server.snapshot().actors[0].hp, 60.);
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
        assert!(logged(&app, "No Inferno page in your book"));
        tick(&mut app, &[KeyI], &[]);
        point_at(&mut app, Spot::Leaf(0));
        tick(&mut app, &[], &[Left]);
        tick(&mut app, &[], &[]);
        assert_eq!((me(&app).gear.book.len(), me(&app).gear.pack.len()), (4, 2));
        point_at(&mut app, Spot::Packed(1));
        tick(&mut app, &[], &[Left]);
        tick(&mut app, &[], &[]);
        point_at(&mut app, Spot::Deed(0));
        tick(&mut app, &[], &[Left]);
        tick(&mut app, &[], &[]);
        assert_eq!((me(&app).gear.book.len(), me(&app).gear.pack.len()), (5, 1));
        point_at(&mut app, Spot::Rune(3));
        tick(&mut app, &[], &[Right]);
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
            bellward_effects::sim::play::nearest(&play.items, s.actors[0].at)
                .map(|i| play.items[i].item)
        };
        let worn = |app: &App| {
            let s = game(app).server.snapshot();
            s.play.as_ref().unwrap().fighters[0].gear.clone()
        };
        for _ in 0..120 {
            // The blink ring comes first. G only drops what the main hand holds.
            if near(&app).is_some_and(|i| {
                use items::Slot::*;
                matches!(ITEMS[usize::from(i)].slot, Main | Either | Both)
            }) {
                break;
            }
            tick(&mut app, &[KeyS], &[]);
        }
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
                twin.choose_keeper(0);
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
            assert_eq!(session(&app).seed, 35);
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
        // Nothing happens to items while the game is paused.
        tick(&mut app, &[Enter], &[]);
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
}
