//! Fights to choose from: who fights whom, and where. The start screen shows the `rows` of a
//! `Setup`, changes them with `choose`, and `stage` puts everybody in their places.
use super::{
    Bots, Temper,
    arena::{self, Entrant},
    sight::{Eyes, room},
};
use crate::{
    link::places,
    sim::{
        Actor, Beast, Fighter, HUMANS, Numbers, Part, Play, Server,
        beasts::{self, Haunt, Herd},
        duel, foot, rules, solid, stay,
    },
};
use glam::{Vec2, vec2};
use serde_json::{Value, json};
use std::{f32::consts::TAU, sync::LazyLock};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Solo,
    Teams,
    All,
    Mobs,
    Bosses,
}
impl Kind {
    pub const ALL: [Self; 5] = [Self::Solo, Self::Teams, Self::All, Self::Mobs, Self::Bosses];
    pub fn name(self) -> &'static str {
        ["Solo", "Teams", "Free for all", "Mobs", "Bosses"][self as usize]
    }
    pub fn about(self) -> &'static str {
        [
            "You alone against one to three, or free practice without an enemy.",
            "Your side against another, up to six on each.",
            "Three to eight, and everybody fights everybody.",
            "Creatures where they live or in the arena, alone or with companions.",
            "The four great ones. They are meant for a whole party.",
        ][self as usize]
    }
}

/// What somebody carries and can do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Spells,
    Sword,
    Healer,
    Guard,
    /// Only for the player: no brain shoots with a bow.
    Bow,
}
impl Role {
    const BOTS: [Self; 4] = [Self::Spells, Self::Sword, Self::Healer, Self::Guard];
    const PLAYER: [Self; 4] = [Self::Spells, Self::Sword, Self::Healer, Self::Bow];
    const fn name(self) -> &'static str {
        ["Spells", "Sword", "Healer", "Guard", "Bow"][self as usize]
    }
    fn brain(self) -> &'static str {
        ["fighter", "swordsman", "healer", "guard", "fighter"][self as usize]
    }
}

struct Foe {
    name: &'static str,
    /// How the line at the start calls them, for one and for more.
    called: [&'static str; 2],
    pack: &'static [(Beast, usize)],
    /// How many one can ask for. A mixed group comes as it is.
    counts: &'static [usize],
    usual: usize,
    home: &'static str,
}
const fn foe(
    name: &'static str,
    called: [&'static str; 2],
    pack: &'static [(Beast, usize)],
    counts: &'static [usize],
    usual: usize,
    home: &'static str,
) -> Foe {
    Foe {
        name,
        called,
        pack,
        counts,
        usual,
        home,
    }
}
#[rustfmt::skip]
const MOBS: [Foe; 20] = [
    foe("Goblins", ["a goblin", "goblins"], &[(Beast::Goblin, 1)], &[1, 2, 3, 5, 8], 3, "Hills"),
    foe("Wolves", ["a wolf", "wolves"], &[(Beast::Wolf, 1)], &[1, 2, 3, 4, 6], 2, "Tundra"),
    foe("Bears", ["a bear", "bears"], &[(Beast::Bear, 1)], &[1, 2, 3], 1, "Hills"),
    foe("Ogres", ["an ogre", "ogres"], &[(Beast::Ogre, 1)], &[1, 2, 3], 1, "Hills"),
    foe("Spiders", ["a spider", "spiders"], &[(Beast::Spider, 1)], &[1, 2, 4, 6], 2, "Swamp"),
    foe("Crocodiles", ["a crocodile", "crocodiles"], &[(Beast::Crocodile, 1)], &[1, 2, 3], 1, "Swamp"),
    foe("Scorpions", ["a scorpion", "scorpions"], &[(Beast::Scorpion, 1)], &[1, 2, 3, 4], 2, "Desert"),
    foe("Skeletons", ["a skeleton", "skeletons"], &[(Beast::Skeleton, 1)], &[1, 2, 4, 6], 2, "Graveyard"),
    foe("Zombies", ["a zombie", "zombies"], &[(Beast::Zombie, 1)], &[1, 2, 4, 6, 8], 4, "Graveyard"),
    foe("Ghosts", ["a ghost", "ghosts"], &[(Beast::Ghost, 1)], &[1, 2, 3], 1, "Graveyard"),
    foe("Vampires", ["a vampire", "vampires"], &[(Beast::Vampire, 1)], &[1, 2, 3], 1, "Haunted wood"),
    foe("Werewolves", ["a werewolf", "werewolves"], &[(Beast::Werewolf, 1)], &[1, 2, 3], 1, "Haunted wood"),
    foe("Imps", ["an imp", "imps"], &[(Beast::Imp, 1)], &[1, 2, 3, 4], 2, "Waste"),
    foe("Unicorns", ["a unicorn", "unicorns"], &[(Beast::Unicorn, 1)], &[1, 2], 1, "Meadows"),
    foe("Crabs", ["a crab", "crabs"], &[(Beast::Crab, 1)], &[1, 3, 5], 3, "Shore"),
    foe("Bulls", ["a bull", "bulls"], &[(Beast::Bull, 1)], &[1, 2], 1, "Pasture"),
    foe("Goblin band", ["a goblin band", ""], &[(Beast::Goblin, 4), (Beast::Ogre, 1)], &[], 1, "Hills"),
    foe("Undead", ["the undead", ""], &[(Beast::Zombie, 2), (Beast::Skeleton, 2), (Beast::Ghost, 1)], &[], 1, "Graveyard"),
    foe("Night pack", ["a night pack", ""], &[(Beast::Werewolf, 2), (Beast::Vampire, 1)], &[], 1, "Haunted wood"),
    foe("Wild beasts", ["wild beasts", ""], &[(Beast::Wolf, 2), (Beast::Bear, 1)], &[], 1, "Tundra"),
];
#[rustfmt::skip]
const BOSSES: [Foe; 4] = [
    foe("Troll", ["the troll", ""], &[(Beast::Troll, 1)], &[], 1, "His cave"),
    foe("Dracula", ["Dracula", ""], &[(Beast::Dracula, 1)], &[], 1, "His mansion"),
    foe("Spider queen", ["the spider queen", ""], &[(Beast::SpiderQueen, 1)], &[], 1, "Her lair"),
    foe("Dragon", ["the dragon", ""], &[(Beast::Dragon, 1)], &[], 1, "His pit"),
];
/// The parties of the README without the seat of the player.
const PARTIES: [&[Role]; 4] = {
    use Role::*;
    [
        &[Sword, Spells, Healer],
        &[Spells, Spells, Healer, Healer],
        &[Sword, Spells, Healer, Healer],
        &[Sword, Spells, Spells, Healer, Healer],
    ]
};

/// Where people fight each other: what the screen calls it, and the name in `places`.
const PLACES: [(&str, &str); 5] = [
    ("Village square", "the village square"),
    ("Castle yard", "the castle yard"),
    ("Toll Fort", "the Toll Fort"),
    ("Cave", ""),
    (RING, "the Oath Ring"),
];
const RING: &str = "Oath Ring";
const FIELD: &str = "Training field";

pub const LEVELS: [u8; 4] = [1, 15, 30, 45];
const TEMPERS: [(&str, Temper); 3] = [
    (
        "Easy",
        Temper {
            reaction: 0.45,
            error: 0.14,
            turn: 5.,
            think: 0.25,
        },
    ),
    (
        "Even",
        Temper {
            reaction: 0.2,
            error: 0.05,
            turn: 9.,
            think: 0.1,
        },
    ),
    (
        "Hard",
        Temper {
            reaction: 0.1,
            error: 0.02,
            turn: 12.,
            think: 0.1,
        },
    ),
];
/// Of each element.
const PLENTY: u16 = 1000;
const TEAM: usize = 6;
const NAMES: [&str; 11] = [
    "Ash", "Wren", "Rowan", "Sedge", "Bram", "Linn", "Moss", "Tarn", "Fern", "Hale", "Birk",
];

/// What a row of the screen asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    Foe,
    Count,
    Mine,
    Theirs,
    MyRoles,
    TheirRoles,
    Place,
    Gear,
    Level,
    Temper,
    Runes,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub ask: Ask,
    pub label: &'static str,
    pub cells: Vec<String>,
    /// `None` in a row of seats, where each cell turns to the next role.
    pub chosen: Option<usize>,
}

/// One fight as somebody chose it. Every number is a place in the lists above.
#[derive(Clone, Debug, PartialEq)]
pub struct Setup {
    pub kind: Kind,
    foe: usize,
    count: usize,
    mine: Vec<Role>,
    theirs: Vec<Role>,
    place: usize,
    gear: Role,
    level: usize,
    temper: usize,
    plenty: bool,
}
impl Setup {
    /// What the kind begins with.
    pub fn usual(kind: Kind) -> Self {
        use Role::*;
        let mut all = Self {
            kind,
            foe: 0,
            count: 1,
            mine: vec![],
            theirs: vec![],
            place: 0,
            gear: Spells,
            level: 1,
            temper: 1,
            plenty: false,
        };
        match kind {
            Kind::Solo => all.theirs = vec![Spells],
            Kind::Teams => {
                (all.mine, all.theirs) = (vec![Sword, Healer], vec![Spells, Sword, Healer])
            }
            Kind::All => all.theirs = vec![Spells, Sword, Spells],
            Kind::Mobs => all.meet(0),
            Kind::Bosses => {
                (all.level, all.plenty) = (3, true);
                all.meet(0);
            }
        }
        if matches!(kind, Kind::Solo | Kind::Teams | Kind::All) {
            all.place = PLACES.len() - 1;
        }
        all
    }
    fn foes(&self) -> &'static [Foe] {
        match self.kind {
            Kind::Mobs => &MOBS,
            Kind::Bosses => &BOSSES,
            _ => &[],
        }
    }
    fn foe(&self) -> Option<&'static Foe> {
        self.foes().get(self.foe)
    }
    /// Another creature, in its usual number, and the usual party against a great one.
    fn meet(&mut self, foe: usize) {
        self.foe = foe;
        self.count = self.foes()[foe].usual;
        if self.kind == Kind::Bosses {
            self.mine = PARTIES[foe].to_vec();
        }
    }
    /// The grounds on offer. The first is where a creature lives, the second the arena.
    fn grounds(&self) -> Vec<&'static str> {
        match self.foe() {
            None => PLACES.iter().map(|p| p.0).collect(),
            Some(foe) => vec![foe.home, if open(foe) { FIELD } else { RING }],
        }
    }
    pub fn rows(&self) -> Vec<Row> {
        let row = |ask, label, cells: Vec<String>, chosen| Row {
            ask,
            label,
            cells,
            chosen: Some(chosen),
        };
        let seats = |ask, label, roles: &[Role]| Row {
            ask,
            label,
            cells: roles.iter().map(|r| r.name().into()).collect(),
            chosen: None,
        };
        let words = |all: &[&str]| all.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let numbers =
            |from: usize, to: usize| (from..=to).map(|n| n.to_string()).collect::<Vec<_>>();
        let (mine, theirs) = (self.mine.len(), self.theirs.len());
        let mut all = vec![];
        match self.kind {
            Kind::Solo => {
                let cells = words(&["Practice", "1", "2", "3"]);
                all.push(row(Ask::Theirs, "Against", cells, theirs));
            }
            Kind::Teams => {
                all.push(row(Ask::Mine, "Your side", numbers(1, TEAM), mine));
                all.push(row(Ask::Theirs, "Other side", numbers(1, TEAM), theirs - 1));
            }
            Kind::All => all.push(row(Ask::Theirs, "People", numbers(3, 8), theirs - 2)),
            Kind::Mobs | Kind::Bosses => {
                let names = self.foes().iter().map(|f| f.name.into()).collect();
                all.push(row(Ask::Foe, "Against", names, self.foe));
                let counts = self.foe().map_or(&[][..], |f| f.counts);
                if let Some(chosen) = counts.iter().position(|n| *n == self.count) {
                    let cells = counts.iter().map(|n| n.to_string()).collect();
                    all.push(row(Ask::Count, "How many", cells, chosen));
                }
                let cells = words(&["Alone", "1", "2", "3", "4", "5"]);
                all.push(row(Ask::Mine, "Companions", cells, mine));
            }
        }
        if mine > 0 {
            all.push(seats(Ask::MyRoles, "With you", &self.mine));
        }
        if theirs > 0 {
            all.push(seats(Ask::TheirRoles, "Against you", &self.theirs));
        }
        let gear = Role::PLAYER.map(Role::name);
        let worn = Role::PLAYER.iter().position(|r| *r == self.gear);
        let levels = LEVELS.iter().map(|n| n.to_string()).collect();
        all.push(row(Ask::Place, "Place", words(&self.grounds()), self.place));
        all.push(row(Ask::Gear, "Your gear", words(&gear), worn.unwrap_or(0)));
        all.push(row(Ask::Level, "Level", levels, self.level));
        if mine + theirs > 0 {
            let names = TEMPERS.map(|t| t.0);
            all.push(row(Ask::Temper, "Bots", words(&names), self.temper));
        }
        let plenty = usize::from(self.plenty);
        all.push(row(
            Ask::Runes,
            "Runes",
            words(&["Usual", "Plenty"]),
            plenty,
        ));
        all
    }
    /// Take a cell of a row. A seat turns to its next role. A cell that is not there changes nothing.
    pub fn choose(&mut self, ask: Ask, cell: usize) {
        let rows = self.rows();
        if !(rows.iter()).any(|r| r.ask == ask && cell < r.cells.len()) {
            return;
        }
        let next = |role: &mut Role| {
            let at = Role::BOTS.iter().position(|r| r == role).unwrap_or(0);
            *role = Role::BOTS[(at + 1) % Role::BOTS.len()];
        };
        match ask {
            Ask::Foe => self.meet(cell),
            Ask::Count => self.count = MOBS[self.foe].counts[cell],
            Ask::Mine => fill(&mut self.mine, cell),
            Ask::Theirs => {
                let least = [0, 1, 2, 0, 0][self.kind as usize];
                fill(&mut self.theirs, cell + least);
            }
            Ask::MyRoles => next(&mut self.mine[cell]),
            Ask::TheirRoles => next(&mut self.theirs[cell]),
            Ask::Place => self.place = cell,
            Ask::Gear => self.gear = Role::PLAYER[cell],
            Ask::Level => self.level = cell,
            Ask::Temper => self.temper = cell,
            Ask::Runes => self.plenty = cell == 1,
        }
    }
    /// Who fights whom, for the line at the start.
    pub fn title(&self) -> String {
        let you = match self.mine.len() {
            0 => "You".into(),
            1 => "You and a companion".into(),
            n => format!("You and {n} companions"),
        };
        let people = |n: usize| match n {
            1 => "one".into(),
            n => format!("{n} people"),
        };
        match (self.kind, self.foe()) {
            (Kind::Solo, _) if self.theirs.is_empty() => "Free practice".into(),
            (Kind::Teams, _) => format!("{} against {}", self.mine.len() + 1, self.theirs.len()),
            (Kind::All, _) => format!("{} people, each for themselves", self.theirs.len() + 1),
            (_, Some(f)) if self.count > 1 => {
                format!("{you} against {} {}", self.count, f.called[1])
            }
            (_, Some(f)) => format!("{you} against {}", f.called[0]),
            _ => format!("{you} against {}", people(self.theirs.len())),
        }
    }
    pub fn place(&self) -> &'static str {
        self.grounds()[self.place]
    }
    /// Nobody to beat.
    pub fn practice(&self) -> bool {
        self.foe().is_none() && self.theirs.is_empty()
    }

    /// What is missing, unknown or wrong stays as at the start.
    pub fn read(kind: Kind, all: &Value) -> Self {
        let mut out = Self::usual(kind);
        let named = |key: &str, names: &[&str]| {
            let name = all[key].as_str()?;
            names.iter().position(|n| *n == name)
        };
        let foes: Vec<_> = out.foes().iter().map(|f| f.name).collect();
        if let Some(foe) = named("against", &foes) {
            out.meet(foe);
        }
        let count = all["count"].as_u64().map(|n| n as usize);
        let counts = out.foe().map_or(&[][..], |f| f.counts);
        if let Some(count) = count.filter(|n| counts.contains(n)) {
            out.count = count;
        }
        let roles = |key: &str, least: usize, most: usize| {
            let all = all[key].as_array()?.iter();
            let role = |v: &Value| {
                let name = v.as_str()?;
                Role::BOTS.into_iter().find(|r| r.name() == name)
            };
            let all = all.map(role).collect::<Option<Vec<_>>>()?;
            (least..=most).contains(&all.len()).then_some(all)
        };
        let (mine, theirs) = match kind {
            Kind::Solo => ([0, 0], [0, 3]),
            Kind::Teams => ([0, TEAM - 1], [1, TEAM]),
            Kind::All => ([0, 0], [2, 7]),
            Kind::Mobs | Kind::Bosses => ([0, TEAM - 1], [0, 0]),
        };
        if let Some(all) = roles("with", mine[0], mine[1]) {
            out.mine = all;
        }
        if let Some(all) = roles("people", theirs[0], theirs[1]) {
            out.theirs = all;
        }
        if let Some(place) = named("place", &out.grounds()) {
            out.place = place;
        }
        if let Some(gear) = named("gear", &Role::PLAYER.map(Role::name)) {
            out.gear = Role::PLAYER[gear];
        }
        let level = all["level"].as_u64();
        if let Some(level) = LEVELS.iter().position(|l| level == Some(u64::from(*l))) {
            out.level = level;
        }
        if let Some(temper) = named("bots", &TEMPERS.map(|t| t.0)) {
            out.temper = temper;
        }
        out.plenty = all["plenty"].as_bool().unwrap_or(out.plenty);
        out
    }
    pub fn write(&self) -> Value {
        let roles = |all: &[Role]| all.iter().map(|r| r.name()).collect::<Vec<_>>();
        json!({
            "against": self.foe().map(|f| f.name),
            "count": self.count,
            "with": roles(&self.mine),
            "people": roles(&self.theirs),
            "place": self.place(),
            "gear": self.gear.name(),
            "level": LEVELS[self.level],
            "bots": TEMPERS[self.temper].0,
            "plenty": self.plenty,
        })
    }

    /// Everybody in the order of their numbers: the player, the companions, the others.
    fn entrants(&self, player: bool) -> Vec<Entrant> {
        let level = LEVELS[self.level];
        let mut names = NAMES.iter();
        let mut person = |role: Role, side: u8| {
            let mut e = Entrant::named(&format!("{}@{level}", role.brain()), side).unwrap();
            e.name = names.next().copied().unwrap_or("Somebody").into();
            e.temper = TEMPERS[self.temper].1;
            if self.plenty {
                e.runes = PLENTY;
            }
            e
        };
        let mut all = vec![person(self.gear, 1)];
        all.extend(self.mine.iter().map(|r| person(*r, 1)));
        let alone = self.kind == Kind::All;
        let others = self.theirs.iter().enumerate();
        all.extend(others.map(|(i, r)| person(*r, if alone { i as u8 + 2 } else { 2 })));
        for &(kind, n) in self.foe().map_or(&[][..], |f| f.pack) {
            let one = || Entrant::named(kind.name(), 2).unwrap();
            all.extend((0..n * self.count).map(|_| one()));
        }
        let me = &mut all[0];
        me.name = "You".into();
        if self.gear == Role::Bow {
            let n = Numbers::default();
            let tier = n.metals.iter().rposition(|m| m.level <= level);
            let tier = tier.unwrap_or(0).min(4);
            me.kit = vec![
                ["C01", "C01", "C02", "C02", "C03"][tier],
                ["D01", "D02", "D03", "D04", "D05"][tier],
                "J07",
                "K07",
                "L07",
                "M01",
            ];
        }
        if player {
            me.brain = None;
            me.runes = me.runes.max(rules::START_RUNES);
        }
        all
    }
}
fn fill(roles: &mut Vec<Role>, n: usize) {
    // Every third one heals, as in the usual teams.
    const NEXT: [Role; 3] = [Role::Spells, Role::Sword, Role::Healer];
    while roles.len() < n {
        roles.push(NEXT[roles.len() % 3]);
    }
    roles.truncate(n);
}
/// Whether the ring has no room for it: those that need water, and the dragon.
fn open(foe: &Foe) -> bool {
    let wide = |kind: Beast| kind.haunt() == Haunt::Bank || kind.model().radius > 1.2;
    foe.pack.iter().any(|(kind, _)| wide(*kind))
}

/// A fight that has begun.
pub struct Fight {
    pub server: Server,
    pub bots: Bots,
    /// The side of each one, in the order of their numbers. The player is the first.
    pub sides: Vec<u8>,
}
/// Everybody in their places. Without a `player` a bot has the first seat.
pub fn stage(setup: &Setup, seed: u32, player: bool) -> Fight {
    let entrants = setup.entrants(player);
    let sides: Vec<_> = entrants.iter().map(|e| e.side).collect();
    let (mut server, bots) = match setup.site() {
        Site::Field => arena::stage(seed, entrants),
        site => world(setup, &site, seed, entrants),
    };
    let play = server.field().1;
    if matches!(setup.site(), Site::Field) {
        // The items that lie there on show would be in the way.
        play.items = Default::default();
    }
    play.open_ring = true;
    play.balance = play.balance.once();
    Fight {
        server,
        bots,
        sides,
    }
}

enum Site {
    /// The small field of the trials.
    Field,
    /// Open ground round this place.
    Around(Vec2, f32),
    Herd(&'static Herd),
    /// The one that the world has, where it has it.
    Lair(Box<(Actor, Fighter)>),
}
fn herd(kind: Beast, below: bool) -> Option<&'static Herd> {
    let mut all = beasts::HERDS.iter();
    all.find(|h| h.kind == kind && (h.lift < 0.) == below)
}
impl Setup {
    fn site(&self) -> Site {
        let ring = Site::Around(duel::MIDDLE, 0.);
        let Some(foe) = self.foe() else {
            return match PLACES[self.place] {
                (RING, _) => ring,
                (_, "") => {
                    // The wide cave beneath the volcano, far from the way up.
                    let mut all = beasts::HERDS.iter().filter(|h| h.lift < 0.);
                    let h = all.find(|h| h.radius > 9.5).expect("a wide cave");
                    Site::Around(h.at, h.lift)
                }
                (_, name) => {
                    let at = places::find(name).expect("a known place").at;
                    // The name of the yard lies on its well, and the open ground is north of it.
                    let north = if name == "the castle yard" { 9. } else { 0. };
                    Site::Around(at - vec2(0., north), 0.)
                }
            };
        };
        let kind = foe.pack[0].0;
        match (self.place, self.kind) {
            (1, _) if open(foe) => Site::Field,
            (1, _) => ring,
            (_, Kind::Bosses) => {
                let all = beasts::settle();
                let boss = (all.into_iter()).find(|(a, _)| a.kind.beast() == Some(kind));
                Site::Lair(Box::new(boss.expect("a boss at home")))
            }
            _ => Site::Herd(herd(kind, false).or(herd(kind, true)).expect("a herd")),
        }
    }
}

/// The world without anybody, to look for free places.
static EMPTY: LazyLock<Server> = LazyLock::new(|| {
    foot::prepare();
    Server::populate(vec![])
});
#[derive(Clone, Copy, Debug)]
struct Seat {
    at: Vec2,
    lift: f32,
    dir: Vec2,
}
/// Metres between two of a side, from rank to rank, and how far a seat may be from its plan.
const BESIDE: f32 = 1.8;
const SHIFT: f32 = 3.5;
/// Metres from the middle to each side, and from a creature to the people.
const HALF: f32 = 5.;
const AWAY: f32 = 8.5;
const CLOSE: f32 = 4.5;
/// Middles that are tried: the place itself, and four rings of six round it.
const OFFS: usize = 25;

/// How much stands in the way round a middle, in metres of detour that it is worth.
fn clutter(middle: Vec2, lift: f32) -> f32 {
    let s = EMPTY.snapshot();
    let play: &Play = s.play.as_ref().unwrap();
    let eyes = Eyes::new(true, middle, lift);
    let solid = Some(&*crate::sim::WORLD);
    let rings = [(2.5, 8), (5., 12), (7.5, 16)];
    let all = rings.iter().flat_map(|&(far, n)| {
        (0..n).map(move |i| middle + Vec2::from_angle(i as f32 * TAU / n as f32) * far)
    });
    let shut = all.filter(|p| {
        let y = crate::sim::WORLD.stand(*p, lift);
        !stay::clear_at(*p, y, &play.land, &s.actors)
            || !eyes.uncovered(*p, y)
            || !solid::reaches(solid, middle, lift, *p, y)
    });
    shut.count() as f32 * 0.5
}
fn clear_line(a: Vec2, b: Vec2, lift: f32) -> bool {
    let land = &*crate::sim::WORLD;
    solid::reaches(Some(land), a, land.stand(a, lift), b, land.stand(b, lift))
}
/// Whether a house stands between somebody and the camera, which looks from the south.
fn behind_a_house(at: Vec2, lift: f32) -> bool {
    lift >= 0.
        && [1.5, 3., 5., 7.]
            .iter()
            .any(|d| room(at + vec2(0., *d), 0.).is_some())
}

/// The places of a side: three in front, the others behind them.
fn rank(i: usize, beside: f32) -> Vec2 {
    let across = [0., 1., -1.][i % 3];
    vec2(-((i / 3) as f32) * beside, across * beside)
}
/// The nearest good place to this one where nobody of `taken` stands.
fn seat(
    want: Vec2,
    lift: f32,
    girth: f32,
    taken: &[(Seat, f32)],
    on: Option<&Herd>,
) -> Option<(Vec2, f32)> {
    let s = EMPTY.snapshot();
    let play: &Play = s.play.as_ref().unwrap();
    let free = |p: Vec2, y: f32| {
        let apart = |(t, r): &(Seat, f32)| t.at.distance(p) >= (girth + r + 0.35).max(1.1);
        taken.iter().all(apart) && stay::clear_at(p, y, &play.land, &s.actors)
    };
    let Some(herd) = on else {
        return foot::close(want, lift, SHIFT, free);
    };
    let near = herd.spots.iter().copied().map(|p| (p, p.distance(want)));
    let free = |p: Vec2| free(p, crate::sim::WORLD.stand(p, lift));
    let near = near.filter(|(p, far)| *far < 2. * SHIFT && free(*p));
    let (p, _) = near.min_by(|a, b| a.1.total_cmp(&b.1))?;
    Some((p, crate::sim::WORLD.stand(p, lift)))
}
/// Places for all, and how good they are: the less the better.
/// `tight` draws the sides together, for a small place.
fn seats(
    entrants: &[Entrant],
    site: &Site,
    (middle, lift): (Vec2, f32),
    turn: f32,
    tight: f32,
) -> Option<(Vec<Seat>, f32)> {
    let way = Vec2::from_angle(turn);
    let mut sides: Vec<u8> = entrants.iter().map(|e| e.side).collect();
    sides.dedup();
    let size = |e: &Entrant| e.mob.map_or(0.4, |kind| kind.model().radius);
    let broad = entrants.iter().map(size).fold(0.4, f32::max);
    let mut taken: Vec<(Seat, f32)> = vec![];
    let mut cost = 0.;
    for (i, e) in entrants.iter().enumerate() {
        let side = sides.iter().position(|s| *s == e.side).unwrap();
        let place = entrants[..i].iter().filter(|o| o.side == e.side).count();
        let mob = e.mob.is_some();
        // Where it stands, and the way it looks.
        let (from, dir) = if sides.len() > 2 {
            let round = way.rotate(Vec2::from_angle(TAU * side as f32 / sides.len() as f32));
            let half = TAU / sides.len() as f32 / 2.;
            (
                middle - round * (HALF / half.sin()).min(AWAY) * tight,
                round,
            )
        } else {
            let near = match (site, mob) {
                (Site::Herd(_) | Site::Lair(_), true) => 0.,
                // They come out of the sand only for somebody close.
                (Site::Herd(h), false) if h.kind == Beast::Scorpion => -CLOSE - broad,
                (Site::Herd(_) | Site::Lair(_), false) => -AWAY - broad,
                _ if side == 0 => -HALF * tight - broad / 2.,
                _ => HALF * tight + broad / 2.,
            };
            (middle + way * near, if side == 0 { way } else { -way })
        };
        let beside = if mob {
            BESIDE.max(2. * broad + 0.5)
        } else {
            BESIDE
        };
        let want = from + dir.rotate(rank(place, beside));
        let (at, lift) = match site {
            Site::Lair(boss) if mob => (boss.0.at, boss.0.lift),
            Site::Herd(h) if mob => seat(want, lift, size(e), &taken, Some(*h))?,
            _ => seat(want, lift, size(e), &taken, None)?,
        };
        cost += at.distance(want);
        if behind_a_house(at, lift) {
            cost += 6.;
        }
        if matches!(site, Site::Around(..)) && !clear_line(middle, at, lift) {
            cost += 6.;
        }
        taken.push((Seat { at, lift, dir }, size(e)));
    }
    // The player sees the first of every other side, and nobody stands under a roof.
    let solid = Some(&*crate::sim::WORLD);
    let me = taken[0].0;
    let eyes = Eyes::new(true, me.at, me.lift);
    for side in &sides[1..] {
        let first = entrants.iter().position(|e| e.side == *side).unwrap();
        let other = taken[first].0;
        let clear = solid::reaches(solid, me.at, me.lift, other.at, other.lift);
        // In a circle the far ones may stand outside the usual picture, which begins wider there.
        let seen = match sides.len() {
            0..3 => eyes.see(other.at, other.lift),
            _ => eyes.uncovered(other.at, other.lift),
        };
        if !clear || !seen {
            cost += 100.;
        }
    }
    // Up and to the right the view is free.
    cost -= way.dot(vec2(0.6, -0.8)) * 2.;
    Some((taken.into_iter().map(|t| t.0).collect(), cost))
}
fn world(setup: &Setup, site: &Site, seed: u32, mut entrants: Vec<Entrant>) -> (Server, Bots) {
    let (middle, lift) = match site {
        Site::Around(at, lift) => (*at, *lift),
        Site::Herd(h) => (h.at, h.lift),
        Site::Lair(boss) => (boss.0.at, boss.0.lift),
        Site::Field => unreachable!("the field has places of its own"),
    };
    // If there is no room in the middle, then a little way off.
    let off = (0..OFFS).map(|i| match i {
        0 => Vec2::ZERO,
        i => Vec2::from_angle(i as f32 * TAU / 6.) * 3.5 * i.div_ceil(6) as f32,
    });
    let fixed = matches!(site, Site::Lair(_));
    let open = matches!(site, Site::Around(..));
    let middles: Vec<_> = (off.take(if fixed { 1 } else { OFFS }))
        // It stays the same place: no wall comes between.
        .filter(|off| *off == Vec2::ZERO || clear_line(middle, middle + *off, lift))
        .map(|off| {
            let shut = if open {
                clutter(middle + off, lift)
            } else {
                0.
            };
            (middle + off, shut + off.length() * 0.5)
        })
        .collect();
    let best = |tight: f32| {
        let all = (middles.iter()).flat_map(|m| (0..16).map(move |k| (*m, k as f32 * TAU / 16.)));
        all.filter_map(|((middle, shut), turn)| {
            let (seats, cost) = seats(&entrants, site, (middle, lift), turn, tight)?;
            Some((seats, cost + shut + (1. - tight) * 10.))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
    };
    // Most places have room for all at the usual distance.
    let mut found = best(1.);
    if open && found.as_ref().is_none_or(|f| f.1 > 8.) {
        let all = [found, best(0.8), best(0.65)].into_iter().flatten();
        found = all.min_by(|a, b| a.1.total_cmp(&b.1));
    }
    let (seats, _) =
        found.unwrap_or_else(|| panic!("no room for {} at {}", setup.title(), setup.place()));
    let parts: Vec<_> = (entrants.iter().zip(&seats).enumerate())
        .map(|(i, (e, seat))| Part {
            name: e.name.clone(),
            at: seat.at,
            dir: seat.dir,
            human: i % HUMANS,
            kit: e.kit.clone(),
            runes: e.runes,
            skills: e.skills,
        })
        .collect();
    let s = Server::crowd(seed, &parts);
    let s = s.snapshot();
    let fighters = s.play.as_ref().unwrap().fighters.iter().cloned();
    let mut people: Vec<_> = s.actors.iter().copied().zip(fighters).collect();
    for (((a, f), seat), e) in people.iter_mut().zip(&seats).zip(&mut entrants) {
        (a.lift, f.depth) = (seat.lift, 0.);
        if let (Site::Lair(boss), Some(_)) = (site, e.mob) {
            (*a, *f) = (**boss).clone();
            // It has its mind and its home already.
            e.mob = None;
        }
    }
    let mut server = Server::populate(people);
    let bots = arena::enlist(&mut server, seed, entrants);
    (server, bots)
}

#[cfg(test)]
mod tests;
