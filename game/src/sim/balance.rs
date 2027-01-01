//! Every number that can be balanced, read from `assets/balance.txt` into tables.
//!
//! The rules take it from the server that runs them (`Play::balance`), so that a test or a
//! practice fight can run on numbers of its own. `Numbers::default` is what the game plays by.
use super::{
    Beast, DT,
    Spell::{self, *},
    ails::Ail,
    items::{self, BELT, ITEMS},
    play::Action,
    skills::Skill,
    spots::Sort,
    stations::Station,
};
use crate::sim::items::ItemIndex;
use std::{
    collections::BTreeMap,
    ops::Deref,
    sync::{Arc, LazyLock, RwLock},
};

/// The balance that somebody plays by. Copies share one table.
#[derive(Clone)]
pub struct Numbers(Arc<Balance>);
impl Deref for Numbers {
    type Target = Balance;
    fn deref(&self) -> &Balance {
        &self.0
    }
}
impl std::fmt::Debug for Numbers {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Numbers")
    }
}
impl From<Balance> for Numbers {
    fn from(b: Balance) -> Self {
        Self(Arc::new(b))
    }
}
impl Default for Numbers {
    fn default() -> Self {
        GAME.read().unwrap().clone()
    }
}
impl Numbers {
    /// The same, but whatever dies stays dead.
    #[cfg(feature = "minds")]
    pub(crate) fn once(&self) -> Self {
        let mut all = (*self.0).clone();
        all.animals.iter_mut().for_each(|a| a.back = 1_000_000);
        all.into()
    }
    /// From now on new servers and fresh pages go by these.
    pub fn play_by(&self) {
        *GAME.write().unwrap() = self.clone();
    }
}
/// Unit tests of the rules have a file of their own, so that a new balance breaks none of them.
const FILE: &str = if cfg!(test) {
    include_str!("../../tests/data/balance.txt")
} else {
    include_str!("../../assets/balance.txt")
};
static GAME: LazyLock<RwLock<Numbers>> = LazyLock::new(|| {
    let b = Balance::read(FILE).unwrap_or_else(|e| panic!("assets/balance.txt is wrong:\n{e}"));
    RwLock::new(b.into())
});

#[derive(Clone, Debug)]
pub struct Balance {
    pub levels: Levels,
    pub failing: Failing,
    /// Pieces that one log heats.
    pub fuel: u16,
    pub fighting: Fighting,
    /// Experience for a point of damage or health.
    pub lessons: Lessons,
    pub casting: Casting,
    pub holding: Holding,
    pub stamina: Stamina,
    pub spells: Spells,
    pub healing: Healing,
    pub weapons: Weapons,
    /// Damage of a weapon by its tier.
    pub tiers: [f32; 5],
    /// Percent of a weapon hit stopped per tier: head, chest, legs, feet, hands.
    pub armor: [f32; 5],
    pub wear: Wear,
    pub potions: Potions,
    /// Casts of a fresh page, in the order of `items::ALL_PAGES`.
    pub pages: [u8; items::ALL_PAGES.len()],
    /// Multiplier over the crafted piece of the same tier.
    pub rare: f32,
    /// How many times the damage of whoever wears the Threefold pendant.
    pub threefold: f32,
    pub teleport: Teleport,
    pub metals: [Metal; 5],
    works: [Work; Sort::ALL.len()],
    animals: [Animal; Beast::ALL.len()],
    pub trades: Vec<Trade>,
    pub recipes: Vec<Recipe>,
    pub meals: BTreeMap<ItemIndex, u8>,
    pub harvest: BTreeMap<ItemIndex, f32>,
    /// What lies about in the world.
    pub goods: Vec<Good>,
}
#[derive(Clone, Debug)]
pub struct Levels {
    pub top: u8,
    /// Experience at which each level begins, from level 1.
    starts: Vec<f64>,
    /// Experience for a second of work at level 1, and how much more each level pays.
    pay: f64,
    richer: f64,
}
/// What it takes to travel with a tablet. See `sim::teleport`.
#[derive(Clone, Copy, Debug)]
pub struct Teleport {
    /// Ticks from the cast to the travel.
    pub cast: u32,
    /// The same for a pupil who goes back to the island in the sky.
    pub island: u32,
    /// Runes of each of the two elements, for the caster alone and with the party.
    pub alone: u16,
    pub mounts: u16,
    pub party: u16,
    /// Metres round the caster from which the party comes along.
    pub reach: f32,
}
impl Teleport {
    /// Runes of each of the two elements.
    pub fn runes(&self, party: bool) -> u16 {
        if party { self.party } else { self.alone }
    }
}
/// Percent at the level that a thing needs, and how much less for each level above it.
#[derive(Clone, Copy, Debug)]
pub struct Failing {
    pub at_need: f32,
    pub less: f32,
}
#[derive(Clone, Copy, Debug)]
pub struct Fighting {
    /// Level for one, two and three runes in a cast.
    pub runes: [u8; 3],
    /// Percent at the top level.
    pub damage: f32,
    pub health: f32,
    pub defense: f32,
}
#[derive(Clone, Copy, Debug)]
pub struct Lessons {
    pub strength: f32,
    pub archery: f32,
    pub arcana: f32,
    pub devotion: f32,
    pub defense: f32,
    /// Share of all the others.
    pub health: f32,
}
/// By runes in the cast.
#[derive(Clone, Copy, Debug)]
pub struct Casting {
    pub runes: [u16; 3],
    /// Ticks until an Orb, a Bolt or a Lance flies.
    pub shot: [u32; 3],
    pub strength: [f32; 3],
    pub wear: [f32; 3],
    pub own: [f32; 3],
}
/// In ticks.
#[derive(Clone, Copy, Debug)]
pub struct Holding {
    pub rest: u32,
    /// From the start of a Strike until the hands are free again.
    pub strike: u32,
    /// From the press of a Strike, which fixes its place, until it hits.
    pub warning: u32,
    pub push: u32,
    pub gust: u32,
    pub inferno: u32,
    pub stream: u32,
    pub upkeep: u32,
    pub toll: u32,
    /// In seconds.
    pub ward: f32,
}
#[derive(Clone, Copy, Debug)]
pub struct Stamina {
    pub all: f32,
    pub roll: f32,
    pub dash: f32,
    /// In a second.
    pub sprint: f32,
    pub back: f32,
    /// Seconds without use until it comes back.
    pub wait: f32,
    /// A broken guard or an ended sprint needs this much first.
    pub again: f32,
}
#[derive(Clone, Copy, Debug)]
pub struct Spells {
    beam: f32,
    fire: f32,
    breath: f32,
    chain: f32,
    orb: f32,
    spark: f32,
    lance: f32,
    strike: f32,
    nova: f32,
    burst: f32,
    inferno: [f32; 2],
}
#[derive(Clone, Copy, Debug)]
pub struct Healing {
    /// In a second.
    pub heal: f32,
    pub held_revive: f32,
    pub risen: f32,
    /// After rising at the own grave.
    pub grave: f32,
    /// What lightning through water takes.
    pub water: f32,
}
#[derive(Clone, Copy, Debug)]
pub struct Weapons {
    sword: f32,
    knife: f32,
    staff: f32,
    wand: f32,
    fist: f32,
    tool: f32,
    /// Hardly drawn and fully drawn.
    pub bow: [f32; 2],
    /// Share of a spell that a raised shield stops.
    pub shield: f32,
}
/// Of the 100 health of trees and boulders, wood first.
#[derive(Clone, Copy, Debug)]
pub struct Wear {
    /// In a tick.
    pub beam: [f32; 2],
    pub orb: [f32; 2],
    pub nova: [f32; 2],
    /// Seconds a tree stands once it burns fully.
    pub burning: f32,
    /// Logs of a tree that no axe felled.
    pub logs: usize,
}
#[derive(Clone, Copy, Debug)]
pub struct Potions {
    pub health: f32,
    /// Ticks of doubled stamina.
    pub haste: u32,
    /// Ticks of an Endurance potion.
    pub endurance: u32,
    /// Share of its stamina that a sprint, a roll and a dash take meanwhile.
    pub effort: f32,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Metal {
    pub level: u8,
    /// Of its tools, 1 for bronze.
    pub speed: f32,
}
/// What working a kind of spot takes and gives.
#[derive(Clone, Debug)]
pub struct Work {
    pub skill: Skill,
    pub level: u8,
    /// Place on the belt. `None` for bare hands.
    pub tool: Option<usize>,
    /// For all of it with bronze.
    pub seconds: f32,
    /// Seconds until it is back.
    pub back: u32,
    pub pieces: usize,
    pub yields: Yield,
}
#[derive(Clone, Debug)]
pub enum Yield {
    /// All pieces are this.
    Sure(ItemIndex),
    /// Luck decides for each piece.
    Luck {
        miss: Option<ItemIndex>,
        finds: Vec<Find>,
    },
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Find {
    pub item: ItemIndex,
    /// Mining level from which it can be found.
    pub level: u8,
    /// Percent for a piece at that level, and at the top level.
    pub low: f32,
    pub high: f32,
}
#[derive(Clone, Debug)]
pub struct Animal {
    pub health: f32,
    /// Seconds until another comes.
    pub back: u32,
    /// For each move in the table of its kind.
    pub moves: Vec<Might>,
    pub drops: Vec<Remains>,
}
/// What a move does and costs.
#[derive(Clone, Copy, Debug)]
pub struct Might {
    pub damage: f32,
    pub stamina: f32,
    /// Ticks until it can be done again.
    pub rest: u32,
    /// What whoever it hits suffers from: for how many ticks, and how much health that takes in a
    /// second.
    pub leaves: Option<(Ail, u32, f32)>,
}
/// What a dead animal leaves.
#[derive(Clone, Debug)]
pub struct Remains {
    pub item: ItemIndex,
    pub pieces: u16,
    pub percent: f32,
}
/// One skill at one station.
#[derive(Clone, Debug)]
pub struct Trade {
    pub station: Station,
    pub skill: Skill,
    pub tool: Option<usize>,
    /// For each piece of the main material.
    pub seconds: f32,
}
#[derive(Clone, Debug)]
pub struct Recipe {
    pub skill: Skill,
    pub station: Station,
    pub level: u8,
    pub item: ItemIndex,
    pub count: u16,
    /// The main material first.
    pub needs: Vec<(ItemIndex, u16)>,
    /// What goes wrong, and the materials of which one is lost.
    pub risk: Option<(Mishap, Vec<ItemIndex>)>,
    line: usize,
}
/// Something that lies about in the world, and comes back after it was taken.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Good {
    pub item: ItemIndex,
    /// Pieces in one pile if it stacks, or else so many places.
    pub count: u16,
    pub minutes: f32,
}
/// Places for one thing that does not stack.
const PLACES: u16 = 20;
/// What can happen to something fragile or liquid.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Mishap {
    Spills,
    BoilsOver,
    Shatters,
    Snaps,
    Burns,
}
impl Mishap {
    pub const ALL: [Mishap; 5] = [
        Mishap::Spills,
        Mishap::BoilsOver,
        Mishap::Shatters,
        Mishap::Snaps,
        Mishap::Burns,
    ];
    /// As in the file.
    pub fn name(self) -> &'static str {
        match self {
            Mishap::Spills => "spills",
            Mishap::BoilsOver => "boils over",
            Mishap::Shatters => "shatters",
            Mishap::Snaps => "snaps",
            Mishap::Burns => "burns",
        }
    }
}

impl Balance {
    /// All that is wrong is named, one line each.
    pub fn read(text: &str) -> Result<Self, String> {
        let mut r = Reader::new(text);
        let out = r.balance();
        r.check_names();
        if r.wrong.is_empty() {
            let mut out = out.ok_or("cannot read the balance")?;
            out.check(&mut r);
            if r.wrong.is_empty() {
                out.recipes.sort_by_key(|x| (x.skill as usize, x.level));
                return Ok(out);
            }
        }
        r.wrong.sort_by_key(|(line, _)| *line);
        r.wrong.dedup();
        let lines = r.wrong.iter().map(|(line, what)| match line {
            0 => what.clone(),
            n => format!("line {n}: {what}"),
        });
        Err(lines.collect::<Vec<_>>().join("\n"))
    }
    pub fn work(&self, sort: Sort) -> &Work {
        &self.works[sort as usize]
    }
    pub fn animal(&self, kind: Beast) -> &Animal {
        &self.animals[kind as usize]
    }
    pub fn tier_damage(&self, tier: u8) -> f32 {
        self.tiers[usize::from(tier.clamp(1, 5)) - 1]
    }
    /// How much faster the tools of a tier are than those of bronze.
    pub fn speed(&self, tier: u8) -> f32 {
        self.metals[usize::from(tier.clamp(1, 5)) - 1].speed
    }
    /// Damage of one hit on a body, or of one tick of a stream, with one rune.
    pub(crate) fn blow(&self, spell: Spell, charge: f32) -> f32 {
        let s = &self.spells;
        match spell {
            Beam => s.beam * super::DT,
            Fire => s.fire * super::DT,
            Breath => s.breath * super::DT,
            Chain => s.chain * super::DT,
            Orb => s.orb,
            Inferno => s.inferno[0] + (s.inferno[1] - s.inferno[0]) * charge,
            Spark => s.spark,
            Lance => s.lance,
            Strike => s.strike,
            Nova => s.nova,
            Burst => s.burst,
            _ => 0.,
        }
    }
    /// Damage of one melee hit at tier 1. Spells, bows and shields have none, and animals their own.
    pub fn strike(&self, action: Action) -> Option<f32> {
        let w = &self.weapons;
        Some(match action {
            Action::Sword => w.sword,
            Action::Knife => w.knife,
            Action::Staff => w.staff,
            Action::Wand => w.wand,
            Action::Punch => w.fist,
            Action::Axe | Action::Pick => w.tool,
            Action::Bow | Action::Block | Action::Natural(_) | Action::Cast(_) => return None,
        })
    }
    /// Ticks from the start of a cast to its effect.
    pub fn cast_ticks(&self, spell: Spell, power: u8) -> u32 {
        match spell {
            Orb | Spark | Lance => by_power(self.casting.shot, power),
            Gust => self.holding.gust,
            Strike => self.holding.warning,
            _ => Action::Cast(spell).delay(),
        }
    }
    pub fn rune_cost(&self, power: u8) -> u16 {
        by_power(self.casting.runes, power)
    }
    /// Damage, healing and time of a cast against one with a single rune.
    pub fn strength(&self, power: u8) -> f32 {
        by_power(self.casting.strength, power)
    }
    /// The same against trees and rocks.
    pub(crate) fn wearing(&self, power: u8) -> f32 {
        by_power(self.casting.wear, power)
    }
    /// What a cast on yourself heals.
    pub(crate) fn own_healing(&self, power: u8) -> f32 {
        by_power(self.casting.own, power)
    }
    /// The most runes in one cast that this level allows.
    pub fn most_runes(&self, level: u8) -> u8 {
        let all = self.fighting.runes;
        all.iter().filter(|need| level >= **need).count().max(1) as u8
    }
    /// How far a level is on the way to the top, 0 at level 1.
    fn share(&self, level: u8) -> f32 {
        f32::from(level.saturating_sub(1)) / f32::from(self.levels.top - 1)
    }
    /// What a level of a weapon or of a kind of spells makes of its damage.
    pub fn sharper(&self, level: u8) -> f32 {
        1. + self.fighting.damage * 0.01 * self.share(level)
    }
    /// What a level of Health makes of the 100 health of a body.
    pub fn health(&self, level: u8) -> f32 {
        100. * (1. + self.fighting.health * 0.01 * self.share(level))
    }
    /// The part of all damage that a level of Defense leaves.
    pub fn suffered(&self, level: u8) -> f32 {
        1. - self.fighting.defense * 0.01 * self.share(level)
    }
    /// Casts of a fresh page. 0 for anything else.
    pub(crate) fn page_uses(&self, id: &str) -> u8 {
        let page = items::ALL_PAGES.iter().position(|p| *p == id);
        page.map_or(0, |i| self.pages[i])
    }
}
fn by_power<T: Copy>(table: [T; 3], power: u8) -> T {
    table[usize::from(power.clamp(1, super::MAX_STACK)) - 1]
}
impl Levels {
    pub fn of(&self, experience: f64) -> u8 {
        // Worlds keep a thousandth of a point, which must not cost a level.
        let has = experience + 0.001;
        self.starts.partition_point(|s| *s <= has).max(1) as u8
    }
    /// Experience at which a level begins.
    pub fn start(&self, level: u8) -> f64 {
        self.starts[usize::from(level.clamp(1, self.top)) - 1]
    }
    /// The way from this level to the next, 0 to 1. Full at the top.
    pub fn share(&self, experience: f64) -> f32 {
        let level = self.of(experience);
        if level >= self.top {
            return 1.;
        }
        let (from, to) = (self.start(level), self.start(level + 1));
        ((experience - from) / (to - from)).max(0.) as f32
    }
    /// Experience for a second of work at something of this level.
    pub fn worth(&self, level: u8) -> f64 {
        self.pay * self.richer.powi(i32::from(level) - 1)
    }
}
impl Work {
    /// What luck can put in a piece of it.
    pub fn finds(&self) -> &[Find] {
        match &self.yields {
            Yield::Luck { finds, .. } => finds,
            Yield::Sure(_) => &[],
        }
    }
    /// What is in a piece when luck finds nothing.
    pub fn miss(&self) -> Option<ItemIndex> {
        match self.yields {
            Yield::Luck { miss, .. } => miss,
            Yield::Sure(_) => None,
        }
    }
    /// Of 100, what one stroke of a bronze tool takes. Three and a half seconds are six strokes.
    pub fn stroke(&self) -> f32 {
        100. * super::play::CHOP_PERIOD as f32 / 60. / self.seconds
    }
    /// What an item from this spot pays, or a piece without a find.
    pub fn lesson(&self, levels: &Levels, find: Option<ItemIndex>) -> f64 {
        let level = match &self.yields {
            Yield::Luck { finds, .. } => finds
                .iter()
                .find(|f| Some(f.item) == find)
                .map_or(self.level, |f| f.level),
            Yield::Sure(_) => self.level,
        };
        levels.worth(level) * f64::from(self.seconds) / self.pieces as f64
    }
    /// What one piece holds, for a roll from 0 to 1.
    pub(crate) fn find(&self, level: u8, top: u8, roll: f32) -> Option<ItemIndex> {
        let Yield::Luck { miss, finds } = &self.yields else {
            return None;
        };
        let mut left = roll * 100.;
        for f in finds {
            let chance = f.chance(level, top);
            if left < chance {
                return Some(f.item);
            }
            left -= chance;
        }
        *miss
    }
}
impl Find {
    /// In percent, for a piece at a Mining level.
    pub fn chance(&self, level: u8, top: u8) -> f32 {
        if level < self.level {
            return 0.;
        }
        let way = f32::from(level - self.level) / f32::from((top - self.level).max(1));
        self.low + (self.high - self.low) * way
    }
}

/// A row with the number of its line.
type Row<'a> = (usize, Vec<&'a str>);
struct Reader<'a> {
    sections: BTreeMap<&'a str, Vec<Row<'a>>>,
    /// Sections and names that somebody asked for.
    known: Vec<&'a str>,
    used: Vec<usize>,
    top: u8,
    metals: Vec<(&'a str, Metal)>,
    /// Line, or 0, and what is wrong there.
    wrong: Vec<(usize, String)>,
}
impl<'a> Reader<'a> {
    fn new(text: &'a str) -> Self {
        let mut out = Self {
            sections: BTreeMap::new(),
            known: vec![],
            used: vec![],
            top: u8::MAX,
            metals: vec![],
            wrong: vec![],
        };
        let mut part = None;
        for (i, raw) in text.lines().enumerate() {
            let line = i + 1;
            let row = raw.split('#').next().unwrap_or_default().trim();
            if row.is_empty() {
                continue;
            }
            if let Some(name) = row.strip_prefix('[').and_then(|r| r.strip_suffix(']')) {
                if out.sections.contains_key(name) {
                    out.say(line, format!("[{name}] is there twice"));
                }
                out.sections.entry(name).or_default();
                part = Some(name);
                continue;
            }
            let cells = row.split('|').map(str::trim).collect();
            match part {
                Some(name) => out.sections.get_mut(name).unwrap().push((line, cells)),
                None => out.say(line, "a row before the first [section]"),
            }
        }
        out
    }
    fn say(&mut self, line: usize, what: impl Into<String>) {
        self.wrong.push((line, what.into()));
    }
    /// Where a name stands, 0 if nowhere.
    fn line(&self, section: &str, name: &str) -> usize {
        let mut rows = self.sections.get(section).into_iter().flatten();
        rows.find(|r| r.1[0] == name).map_or(0, |r| r.0)
    }
    fn number(&mut self, line: usize, text: &str) -> Option<f32> {
        let n = text.parse().ok().filter(|n: &f32| n.is_finite());
        if n.is_none() {
            self.say(line, format!("\"{text}\" should be a number"));
        }
        n
    }
    fn at_least(&mut self, line: usize, text: &str, least: f32) -> Option<f32> {
        let n = self.number(line, text)?;
        if n < least {
            self.say(line, format!("{text} is too little, {least} is the least"));
            return None;
        }
        Some(n)
    }
    /// More than nothing, for whatever divides or lasts.
    fn some(&mut self, line: usize, text: &str) -> Option<f32> {
        let n = self.number(line, text)?;
        if n <= 0. {
            self.say(
                line,
                format!("{text} is too little, it has to be more than 0"),
            );
            return None;
        }
        Some(n)
    }
    fn whole(&mut self, line: usize, text: &str, least: u16) -> Option<u16> {
        let n = self.number(line, text)?;
        if n.fract() != 0. || n < f32::from(least) || n > 60000. {
            self.say(
                line,
                format!("\"{text}\" should be a whole number from {least} on"),
            );
            return None;
        }
        Some(n as u16)
    }
    /// A number, or a metal with levels on top: `Iron`, `Mithril+4`.
    fn level(&mut self, line: usize, text: &str) -> Option<u8> {
        let level = if text.starts_with(|c: char| c.is_ascii_uppercase()) {
            let (metal, more) = text.split_once('+').unwrap_or((text, "0"));
            let Some(m) = self.metals.iter().find(|m| m.0 == metal) else {
                self.say(line, format!("no metal {metal}"));
                return None;
            };
            let base = u16::from(m.1.level);
            base + self.whole(line, more, 0)?
        } else {
            self.whole(line, text, 1)?
        };
        if level > u16::from(self.top) {
            let top = self.top;
            self.say(line, format!("level {level} is needed, the top is {top}"));
            return None;
        }
        Some(level as u8)
    }
    fn item(&mut self, line: usize, name: &str) -> Option<ItemIndex> {
        let item = items::named(name);
        if item.is_none() {
            self.say(line, format!("the game has no item \"{name}\""));
        }
        item
    }
    /// `Log`, or `15 Bronze arrowheads`.
    fn amount(&mut self, line: usize, text: &str) -> Option<(ItemIndex, u16)> {
        let (count, name) = match text.split_once(' ') {
            Some((n, name)) if n.starts_with(|c: char| c.is_ascii_digit()) => {
                (self.whole(line, n, 1)?, name.trim())
            }
            _ => (1, text),
        };
        Some((self.item(line, name)?, count))
    }
    fn skill(&mut self, line: usize, name: &str) -> Option<Skill> {
        let skill = Skill::named(name);
        if skill.is_none() {
            self.say(line, format!("no skill {name}"));
        }
        skill
    }
    fn tool(&mut self, line: usize, name: &str) -> Option<Option<usize>> {
        if name == "-" {
            return Some(None);
        }
        let tool = BELT.iter().position(|b| b.0 == name);
        if tool.is_none() {
            self.say(line, format!("no tool {name}, - is for bare hands"));
        }
        tool.map(Some)
    }
    /// All rows of a section that have enough columns.
    fn rows(&mut self, section: &'static str, columns: usize) -> Vec<Row<'a>> {
        self.known.push(section);
        let Some(rows) = self.sections.get(section).cloned() else {
            self.say(0, format!("[{section}] is missing"));
            return vec![];
        };
        self.wide_enough(rows, columns)
    }
    fn wide_enough(&mut self, mut rows: Vec<Row<'a>>, columns: usize) -> Vec<Row<'a>> {
        rows.retain(|(line, cells)| {
            self.used.push(*line);
            let n = cells.len();
            if n < columns {
                self.say(*line, format!("{n} columns, {columns} needed"));
            }
            n >= columns
        });
        rows
    }
    /// The numbers behind a name.
    fn named<const N: usize>(
        &mut self,
        section: &'static str,
        name: &str,
        mut read: impl FnMut(&mut Self, usize, &str) -> Option<f32>,
    ) -> Option<[f32; N]> {
        self.known.push(section);
        let rows = self.sections.get(section);
        let mut found = rows.into_iter().flatten().filter(|r| r.1[0] == name);
        let row = found.next().cloned();
        let twice = found.next().map(|r| r.0);
        let Some((line, cells)) = row else {
            self.say(0, format!("[{section}] has no \"{name}\""));
            return None;
        };
        self.used.push(line);
        if let Some(line) = twice {
            self.used.push(line);
            self.say(line, format!("\"{name}\" is there twice"));
        }
        if cells.len() < N + 1 {
            self.say(line, format!("{} columns, {} needed", cells.len(), N + 1));
            return None;
        }
        let mut out = [0.; N];
        for (n, text) in out.iter_mut().zip(&cells[1..]) {
            *n = read(self, line, text)?;
        }
        Some(out)
    }
    /// One number that may be 0.
    fn one(&mut self, section: &'static str, name: &str) -> Option<f32> {
        let read = |r: &mut Self, line, text: &str| r.at_least(line, text, 0.);
        self.named::<1>(section, name, read).map(|n| n[0])
    }
    /// One number that must not be 0.
    fn full(&mut self, section: &'static str, name: &str) -> Option<f32> {
        self.named::<1>(section, name, Self::some).map(|n| n[0])
    }
    fn percent(&mut self, section: &'static str, name: &str, most: f32) -> Option<f32> {
        let read = |r: &mut Self, line, text: &str| {
            let n = r.at_least(line, text, 0.)?;
            if n > most {
                r.say(line, format!("{text} is too much, {most} is the most"));
            }
            Some(n)
        };
        self.named::<1>(section, name, read).map(|n| n[0])
    }
    /// Seconds, as ticks.
    fn ticks(&mut self, section: &'static str, name: &str) -> Option<u32> {
        self.full(section, name).map(ticks)
    }

    fn balance(&mut self) -> Option<Balance> {
        // Every part is read before the first missing one ends it, so that all is named.
        let levels = self.levels();
        let metals = self.metals();
        let failing = self.one("failing", "percent at the level a thing needs");
        let less = self.one("failing", "percent less for each level above it");
        let fuel = self.fuel();
        let fighting = self.fighting();
        let lessons = self.lessons();
        let casting = self.casting();
        let holding = self.holding();
        let stamina = self.stamina();
        let spells = self.spells();
        let healing = self.healing();
        let weapons = self.weapons();
        let tiers = self.named("tiers", "damage", Self::some);
        let armor = ["head", "chest", "legs", "feet", "hands"];
        let armor = armor.map(|piece| self.percent("armor", piece, 18.));
        let wear = self.wear();
        let health = self.full("potions", "health of a Health potion");
        let haste = self.ticks("potions", "seconds of a Stamina potion");
        let endurance = self.ticks("potions", "seconds of an Endurance potion");
        let effort = "percent a sprint or roll takes meanwhile";
        let effort = self.percent("potions", effort, 100.);
        let pages = self.pages();
        let rare = self.percent("weapons", "rare equipment bonus", 100.);
        let threefold = ITEMS[usize::from(items::index(items::THREEFOLD).unwrap())].name;
        let threefold = self.full("necklaces", threefold);
        let teleport = self.teleport();
        let works = self.works();
        let animals = self.animals();
        let trades = self.trades();
        let mut recipes = self.anvil();
        recipes.extend(self.recipes());
        let goods = self.goods();
        let mut meals = BTreeMap::new();
        let mut harvest = BTreeMap::new();
        // Older balances, including the small combat fixture, predate food and rods.
        if recipes
            .iter()
            .any(|r| r.skill == Skill::Cooking || ITEMS[usize::from(r.item)].id == "I31")
            || self.sections.contains_key("meals")
            || self.sections.contains_key("harvest")
        {
            for (line, c) in self.rows("meals", 2) {
                let Some(item) = self.item(line, c[0]) else {
                    continue;
                };
                let Some(hp) = self.whole(line, c[1], 10) else {
                    continue;
                };
                if !super::food::dish(item) || hp > 50 || meals.insert(item, hp as u8).is_some() {
                    self.say(line, "expected a distinct dish with 10 to 50 health");
                }
            }
            for (line, c) in self.rows("harvest", 3) {
                let Some(item) = self.item(line, c[1]) else {
                    continue;
                };
                let Some(seconds) = self.some(line, c[2]) else {
                    continue;
                };
                if super::food::source(item) != Some(c[0])
                    || !(0.5..=60.).contains(&seconds)
                    || harvest.insert(item, seconds).is_some()
                {
                    self.say(line, "invalid harvest source, time or duplicate");
                }
            }
            if harvest.len() != 8 {
                self.say(0, "[harvest] needs seven fish and milk");
            }
            if meals.len() != 16 {
                self.say(0, "[meals] needs all 16 dishes");
            }
        }
        Some(Balance {
            levels: levels?,
            failing: Failing {
                at_need: failing?,
                less: less?,
            },
            fuel: fuel?,
            fighting: fighting?,
            lessons: lessons?,
            casting: casting?,
            holding: holding?,
            stamina: stamina?,
            spells: spells?,
            healing: healing?,
            weapons: weapons?,
            tiers: tiers?,
            armor: all(armor)?,
            wear: wear?,
            potions: Potions {
                health: health?,
                haste: haste?,
                endurance: endurance?,
                effort: effort? / 100.,
            },
            pages: pages?,
            rare: 1. + rare? * 0.01,
            threefold: threefold?,
            teleport: teleport?,
            metals: metals?,
            works: works?,
            animals: animals?,
            trades,
            recipes,
            meals,
            harvest,
            goods,
        })
    }
    fn levels(&mut self) -> Option<Levels> {
        let s = "levels";
        let top = self.full(s, "top level");
        let first = self.full(s, "seconds of work from level 1 to 2");
        let growth = self.full(s, "each level needs this much more experience");
        let richer = self.full(s, "things pay this much more for each level");
        let pay = self.full(s, "experience for a second of work at level 1");
        let top = top?;
        if top.fract() != 0. || !(2. ..=200.).contains(&top) {
            let what = format!("the top level is {top}, it has to lie from 2 to 200");
            self.say(self.line(s, "top level"), what);
            return None;
        }
        self.top = top as u8;
        let [first, growth, richer, pay] = [first?, growth?, richer?, pay?].map(exact);
        let mut starts = vec![0.];
        for level in 1..i32::from(self.top) {
            let last = *starts.last().unwrap();
            starts.push(last + first * pay * growth.powi(level - 1));
        }
        Some(Levels {
            top: self.top,
            starts,
            pay,
            richer,
        })
    }
    fn metals(&mut self) -> Option<[Metal; 5]> {
        for (line, c) in self.rows("metals", 3) {
            let (level, speed) = (self.whole(line, c[1], 1), self.some(line, c[2]));
            if let (Some(level), Some(speed)) = (level, speed) {
                if level > u16::from(self.top) {
                    let top = self.top;
                    let what = format!("{} needs level {level}, the top is {top}", c[0]);
                    self.say(line, what);
                }
                let level = level.min(u16::from(self.top)) as u8;
                self.metals.push((c[0], Metal { level, speed }));
            }
        }
        let all: Vec<_> = self.metals.iter().map(|m| m.1).collect();
        let five = <[Metal; 5]>::try_from(all).ok();
        if five.is_none() {
            let n = self.metals.len();
            self.say(0, format!("[metals] has {n} metals, the game has 5"));
        }
        five
    }
    fn fighting(&mut self) -> Option<Fighting> {
        let level = |r: &mut Self, line, text: &str| r.level(line, text).map(f32::from);
        let s = "fighting";
        let two = self.named::<1>(s, "level for two runes", level);
        let three = self.named::<1>(s, "level for three runes", level);
        let damage = self.one(s, "percent more damage at the top level");
        let health = self.one(s, "percent more health at the top level");
        let defense = self.percent(s, "percent less suffered at the top level", 90.);
        Some(Fighting {
            runes: [1, two?[0] as u8, three?[0] as u8],
            damage: damage?,
            health: health?,
            defense: defense?,
        })
    }
    fn lessons(&mut self) -> Option<Lessons> {
        let names = [
            "Strength", "Archery", "Arcana", "Devotion", "Defense", "Health",
        ];
        let all = all(names.map(|name| self.one("lessons", name)))?;
        let [strength, archery, arcana, devotion, defense, health] = all;
        Some(Lessons {
            strength,
            archery,
            arcana,
            devotion,
            defense,
            health: health * 0.01,
        })
    }
    fn casting(&mut self) -> Option<Casting> {
        let s = "casting";
        let whole = |r: &mut Self, line, text: &str| r.whole(line, text, 0).map(f32::from);
        let runes = self.named::<3>(s, "runes", whole);
        let shot = self.named(s, "seconds until Orb, Bolt or Lance flies", Self::some);
        let strength = self.named(s, "strength", Self::some);
        let wear = self.named(s, "strength against trees and rocks", Self::some);
        let own = self.named(s, "health when cast on yourself", Self::some);
        Some(Casting {
            runes: runes?.map(|n| n as u16),
            shot: shot?.map(ticks),
            strength: strength?,
            wear: wear?,
            own: own?,
        })
    }
    fn teleport(&mut self) -> Option<Teleport> {
        let s = "teleport";
        let cast = self.ticks(s, "seconds of the cast");
        // Older files have no such line.
        let has_island = self.line(s, "seconds of the cast to the island") != 0;
        let island = if has_island {
            self.ticks(s, "seconds of the cast to the island")
        } else {
            Some(30 * 60)
        };
        let has_mounts = self.line(s, "runes of each kind with mounts") != 0;
        let mut runes = |name| {
            let least = |r: &mut Self, line, text: &str| r.whole(line, text, 1).map(f32::from);
            self.named::<1>(s, name, least).map(|n| n[0] as u16)
        };
        let alone = runes("runes of each kind alone");
        let mounts = if has_mounts {
            runes("runes of each kind with mounts")
        } else {
            Some(3)
        };
        let party = runes("runes of each kind with the party");
        let reach = self.full(s, "metres round the caster for the party");
        Some(Teleport {
            cast: cast?,
            island: island?,
            alone: alone?,
            mounts: mounts?,
            party: party?,
            reach: reach?,
        })
    }
    fn holding(&mut self) -> Option<Holding> {
        let s = "holding";
        let rest = self.ticks(s, "seconds of rest between two shots");
        let strike = self.ticks(s, "seconds from a Strike to the next cast");
        let warning = self.ticks(s, "seconds a Strike warns before it hits");
        let push = self.ticks(s, "seconds until a Push is full");
        let gust = self.ticks(s, "seconds until a Gust bursts");
        let inferno = self.ticks(s, "seconds until an Inferno is full");
        let stream = self.ticks(s, "seconds until a stream pays again");
        let upkeep = self.ticks(s, "seconds until a held spell pays again");
        let toll = self.ticks(s, "seconds between two tolls of a hit");
        let ward = self.full(s, "seconds a tapped Wall or Dome stands");
        Some(Holding {
            rest: rest?,
            strike: strike?,
            warning: warning?,
            push: push?,
            gust: gust?,
            inferno: inferno?,
            stream: stream?,
            upkeep: upkeep?,
            toll: toll?,
            ward: ward?,
        })
    }
    fn stamina(&mut self) -> Option<Stamina> {
        let s = "stamina";
        let all = self.full(s, "all of it");
        let roll = self.one(s, "a roll");
        let dash = self.one(s, "a dash");
        let sprint = self.one(s, "a second of sprint");
        let back = self.full(s, "back in a second");
        let wait = self.one(s, "seconds until it comes back");
        let again = self.one(s, "needed again after it ran out");
        if let (Some(all), Some(again)) = (all, again)
            && again > all
        {
            let line = self.line(s, "needed again after it ran out");
            self.say(
                line,
                format!("{again} is needed again, but there is only {all}"),
            );
        }
        Some(Stamina {
            all: all?,
            roll: roll?,
            dash: dash?,
            sprint: sprint?,
            back: back?,
            wait: wait?,
            again: again?,
        })
    }
    fn spells(&mut self) -> Option<Spells> {
        let names = [
            "Beam", "Fire", "Breath", "Chain", "Orb", "Bolt", "Lance", "Strike", "Nova", "Burst",
        ];
        let single = names.map(|name| self.one("spells", name));
        let least = |r: &mut Self, line, text: &str| r.at_least(line, text, 0.);
        let inferno = self.named("spells", "Inferno", least);
        let [
            beam,
            fire,
            breath,
            chain,
            orb,
            spark,
            lance,
            strike,
            nova,
            burst,
        ] = all(single)?;
        Some(Spells {
            beam,
            fire,
            breath,
            chain,
            orb,
            spark,
            lance,
            strike,
            nova,
            burst,
            inferno: inferno?,
        })
    }
    fn healing(&mut self) -> Option<Healing> {
        let s = "healing";
        let heal = self.one(s, "Heal and Mend in a second");
        let held_revive = self.one(s, "held Revive in a second");
        let risen = self.full(s, "health after a Revive");
        let grave = self.full(s, "health after rising at a grave");
        let water = self.one(s, "lightning through water takes");
        Some(Healing {
            heal: heal?,
            held_revive: held_revive?,
            risen: risen?,
            grave: grave?,
            water: water?,
        })
    }
    fn weapons(&mut self) -> Option<Weapons> {
        let names = ["Sword", "Knife", "Staff", "Wand", "Fist", "Tool"];
        let single = names.map(|name| self.one("weapons", name));
        let least = |r: &mut Self, line, text: &str| r.at_least(line, text, 0.);
        let bow = self.named("weapons", "Bow", least);
        let shield = self.percent("armor", "raised shield against spells", 100.);
        let [sword, knife, staff, wand, fist, tool] = all(single)?;
        Some(Weapons {
            sword,
            knife,
            staff,
            wand,
            fist,
            tool,
            bow: bow?,
            shield: shield? * 0.01,
        })
    }
    fn wear(&mut self) -> Option<Wear> {
        let least = |r: &mut Self, line, text: &str| r.at_least(line, text, 0.);
        let [beam, orb, nova] =
            ["Beam", "Orb", "Nova"].map(|name| self.named::<2>("wear", name, least));
        let burning = self.full("burning", "seconds a burning tree stands");
        let logs = self.one("burning", "logs of a tree that no axe felled");
        Some(Wear {
            beam: beam?.map(|n| n / 60.),
            orb: orb?,
            nova: nova?,
            burning: burning?,
            logs: logs? as usize,
        })
    }
    fn pages(&mut self) -> Option<[u8; items::ALL_PAGES.len()]> {
        let uses = items::ALL_PAGES.map(|id| {
            let name = ITEMS[usize::from(items::index(id).unwrap())].name;
            let read = |r: &mut Self, line, text: &str| {
                let n = r.whole(line, text, 1)?;
                if n > 250 {
                    r.say(line, format!("{n} is too much, 250 is the most"));
                }
                Some(f32::from(n))
            };
            self.named::<1>("pages", name, read)
        });
        all(uses).map(|u| u.map(|n| n[0] as u8))
    }
    fn works(&mut self) -> Option<[Work; Sort::ALL.len()]> {
        let mut out: [Option<Work>; Sort::ALL.len()] = std::array::from_fn(|_| None);
        let mut lines = [0; Sort::ALL.len()];
        for (line, c) in self.rows("rocks", 6) {
            let Some(sort) = Sort::ALL.into_iter().find(|s| s.rock() && s.name() == c[0]) else {
                self.say(line, format!("the game has no rock {}", c[0]));
                continue;
            };
            let level = self.level(line, c[1]);
            let seconds = self.some(line, c[2]);
            let pieces = self.whole(line, c[3], 1);
            let back = self.some(line, c[4]);
            let miss = match c[5] {
                "-" => Some(None),
                name => self.item(line, name).map(Some),
            };
            if lines[sort as usize] > 0 {
                let what = format!("{} is already on line {}", c[0], lines[sort as usize]);
                self.say(line, what);
            }
            lines[sort as usize] = line;
            if let (Some(level), Some(seconds), Some(pieces), Some(back), Some(miss)) =
                (level, seconds, pieces, back, miss)
            {
                out[sort as usize] = Some(Work {
                    skill: Skill::Mining,
                    level,
                    tool: Some(items::PICKAXE),
                    seconds,
                    back: (back * 60.) as u32,
                    pieces: usize::from(pieces),
                    yields: Yield::Luck {
                        miss,
                        finds: vec![],
                    },
                });
            }
        }
        self.finds(&mut out);
        for (line, c) in self.rows("gather", 7) {
            let (Some(item), Some(skill)) = (self.item(line, c[0]), self.skill(line, c[1])) else {
                continue;
            };
            let id = ITEMS[usize::from(item)].id;
            let Some(sort) = Sort::ALL.into_iter().find(|s| s.gives() == Some(id)) else {
                self.say(line, format!("nothing in the world gives {}", c[0]));
                continue;
            };
            if lines[sort as usize] > 0 {
                let what = format!("{} is already on line {}", c[0], lines[sort as usize]);
                self.say(line, what);
            }
            lines[sort as usize] = line;
            let level = self.level(line, c[2]);
            let tool = self.tool(line, c[3]);
            let seconds = self.some(line, c[4]);
            let pieces = self.whole(line, c[5], 1);
            let back = self.some(line, c[6]);
            if let (Some(level), Some(tool), Some(seconds), Some(pieces), Some(back)) =
                (level, tool, seconds, pieces, back)
            {
                out[sort as usize] = Some(Work {
                    skill,
                    level,
                    tool,
                    seconds,
                    back: (back * 60.) as u32,
                    pieces: usize::from(pieces),
                    yields: Yield::Sure(item),
                });
            }
        }
        for sort in Sort::ALL.into_iter().filter(|s| lines[*s as usize] == 0) {
            let what = match sort.gives().and_then(items::index) {
                Some(item) => format!("[gather] has no \"{}\"", ITEMS[usize::from(item)].name),
                None => format!("[rocks] has no \"{}\"", sort.name()),
            };
            self.say(0, what);
        }
        all(out)
    }
    fn finds(&mut self, works: &mut [Option<Work>; Sort::ALL.len()]) {
        let mut ores = vec![];
        for (line, c) in self.rows("ores", 2) {
            let (item, level) = (self.item(line, c[0]), self.level(line, c[1]));
            if let (Some(item), Some(level)) = (item, level) {
                ores.push((item, level, line, false));
            }
        }
        for (line, c) in self.rows("finds", 4) {
            let Some(sort) = Sort::ALL.into_iter().find(|s| s.rock() && s.name() == c[0]) else {
                self.say(line, format!("{} is not in [rocks]", c[0]));
                continue;
            };
            let Some(item) = self.item(line, c[1]) else {
                continue;
            };
            let Some(ore) = ores.iter_mut().find(|o| o.0 == item) else {
                self.say(line, format!("{} is not in [ores]", c[1]));
                continue;
            };
            ore.3 = true;
            let level = ore.1;
            let (Some(low), Some(high)) = (self.number(line, c[2]), self.number(line, c[3])) else {
                continue;
            };
            if !(0. < low && low <= high && high <= 100.) {
                self.say(
                    line,
                    format!(
                        "{} in {} goes from {low} to {high} percent; it has to grow and stay \
                         between 0 and 100",
                        c[1], c[0]
                    ),
                );
            }
            let Some(work) = &mut works[sort as usize] else {
                continue;
            };
            let Yield::Luck { finds, .. } = &mut work.yields else {
                continue;
            };
            if finds.iter().any(|f| f.item == item) {
                self.say(line, format!("{} has {} twice", c[0], c[1]));
            }
            finds.push(Find {
                item,
                level,
                low,
                high,
            });
        }
        for (item, _, line, found) in ores {
            if !found {
                let name = ITEMS[usize::from(item)].name;
                self.say(line, format!("no rock holds {name}, see [finds]"));
            }
        }
    }
    fn animals(&mut self) -> Option<[Animal; Beast::ALL.len()]> {
        let named = |name: &str| {
            let mut all = Beast::ALL.iter().copied();
            all.find(|b| b.name().eq_ignore_ascii_case(name))
        };
        let mut out: [Option<Animal>; Beast::ALL.len()] = std::array::from_fn(|_| None);
        let mut lines = [0; Beast::ALL.len()];
        for (line, c) in self.rows("animals", 3) {
            let Some(kind) = named(c[0]) else {
                self.say(line, format!("the game has no animal {}", c[0]));
                continue;
            };
            if lines[kind as usize] > 0 {
                let what = format!("{} is already on line {}", c[0], lines[kind as usize]);
                self.say(line, what);
            }
            lines[kind as usize] = line;
            let health = self.some(line, c[1]);
            let back = self.some(line, c[2]);
            if let (Some(health), Some(back)) = (health, back) {
                out[kind as usize] = Some(Animal {
                    health,
                    back: (back * 60.) as u32,
                    moves: vec![],
                    drops: vec![],
                });
            }
        }
        let mut moves: Vec<Vec<Option<Might>>> = (Beast::ALL.iter())
            .map(|k| vec![None; k.row().moves.len()])
            .collect();
        for (line, c) in self.rows("moves", 5) {
            let Some(kind) = named(c[0]).filter(|k| lines[*k as usize] > 0) else {
                self.say(line, format!("{} is not in [animals]", c[0]));
                continue;
            };
            let Some(i) = kind.row().moves.iter().position(|m| m.name == c[1]) else {
                self.say(line, format!("a {} has no move {}", kind.name(), c[1]));
                continue;
            };
            let [damage, stamina, rest] = [2, 3, 4].map(|k| self.at_least(line, c[k], 0.));
            if let (Some(damage), Some(stamina), Some(rest)) = (damage, stamina, rest) {
                let might = Might {
                    damage,
                    stamina,
                    rest: (rest / DT).round() as u32,
                    leaves: None,
                };
                if moves[kind as usize][i].replace(might).is_some() {
                    self.say(line, format!("{} of a {} stands twice", c[1], kind.name()));
                }
            }
        }
        for (line, c) in self.rows("leaves", 5) {
            let kind = named(c[0]).filter(|k| lines[*k as usize] > 0);
            let place = kind.and_then(|k| {
                let i = k.row().moves.iter().position(|m| m.name == c[1])?;
                Some((k as usize, i))
            });
            if place.is_none() {
                self.say(line, format!("{} of {} is not in [moves]", c[1], c[0]));
            }
            let ail = Ail::ALL.into_iter().find(|a| a.name() == c[2]);
            if ail.is_none() {
                self.say(line, format!("nobody suffers from {}", c[2]));
            }
            let (seconds, takes) = (self.some(line, c[3]), self.at_least(line, c[4], 0.));
            if let (Some((k, i)), Some(ail), Some(seconds), Some(takes)) =
                (place, ail, seconds, takes)
                && let Some(might) = &mut moves[k][i]
            {
                might.leaves = Some((ail, (seconds / DT).round() as u32, takes));
            }
        }
        for (kind, mights) in Beast::ALL.iter().zip(moves) {
            for (m, might) in kind.row().moves.iter().zip(&mights) {
                if might.is_none() {
                    self.say(0, format!("[moves] has no {} of a {}", m.name, kind.name()));
                }
            }
            if let Some(animal) = &mut out[*kind as usize] {
                animal.moves = mights.into_iter().flatten().collect();
            }
        }
        for (line, c) in self.rows("drops", 4) {
            let kind = named(c[0]).filter(|k| lines[*k as usize] > 0);
            if kind.is_none() {
                self.say(line, format!("{} is not in [animals]", c[0]));
            }
            let item = self.item(line, c[1]);
            let pieces = self.whole(line, c[2], 1);
            let percent = self.at_least(line, c[3], 0.);
            if let (Some(kind), Some(item), Some(pieces), Some(percent)) =
                (kind, item, pieces, percent)
                && let Some(animal) = &mut out[kind as usize]
            {
                if percent > 100. {
                    self.say(line, "a drop cannot exceed 100 percent");
                }
                if animal.drops.iter().any(|d| d.item == item) {
                    self.say(line, format!("{} drops {} twice", c[0], c[1]));
                }
                let info = &ITEMS[usize::from(item)];
                if info.id == items::BREATH_PAGE || info.kind == items::Kind::Relic {
                    self.say(line, format!("{} cannot drop on its own", c[1]));
                }
                animal.drops.push(Remains {
                    item,
                    pieces,
                    percent,
                });
            }
        }
        for kind in Beast::ALL.iter().filter(|k| lines[**k as usize] == 0) {
            self.say(0, format!("[animals] has no {}", kind.name()));
        }
        all(out)
    }
    fn fuel(&mut self) -> Option<u16> {
        let (section, name) = ("fuel", "pieces that 1 Log heats");
        let pieces = self.full(section, name)?;
        if pieces.fract() != 0. || !(1. ..=1000.).contains(&pieces) {
            let what = format!("{pieces} pieces, it has to be a whole number from 1 to 1000");
            self.say(self.line(section, name), what);
            return None;
        }
        Some(pieces as u16)
    }
    fn station(&mut self, line: usize, name: &str) -> Option<Station> {
        let out = Station::named(name);
        if out.is_none() {
            self.say(line, format!("the game has no station {name}"));
        }
        out
    }
    fn trades(&mut self) -> Vec<Trade> {
        let mut out: Vec<Trade> = vec![];
        for (line, c) in self.rows("stations", 4) {
            let station = self.station(line, c[0]);
            let skill = self.skill(line, c[1]);
            let tool = self.tool(line, c[2]);
            let seconds = self.some(line, c[3]);
            if let (Some(station), Some(skill), Some(tool), Some(seconds)) =
                (station, skill, tool, seconds)
            {
                if out.iter().any(|t| (t.station, t.skill) == (station, skill)) {
                    self.say(line, format!("{} at {} stands twice", skill.name(), c[0]));
                }
                out.push(Trade {
                    station,
                    skill,
                    tool,
                    seconds,
                });
            }
        }
        out
    }
    fn goods(&mut self) -> Vec<Good> {
        let mut out: Vec<Good> = vec![];
        for (line, c) in self.rows("goods", 3) {
            let item = self.item(line, c[0]);
            let count = self.whole(line, c[1], 1);
            let minutes = self.some(line, c[2]);
            let (Some(item), Some(count), Some(minutes)) = (item, count, minutes) else {
                continue;
            };
            if count > PLACES && !ITEMS[usize::from(item)].kind.counted() {
                let what = format!("{count} {} are too many, {PLACES} is the most", c[0]);
                self.say(line, what);
            }
            if out.iter().any(|g| g.item == item) {
                self.say(line, format!("{} lies about twice", c[0]));
            }
            out.push(Good {
                item,
                count,
                minutes,
            });
        }
        out
    }
    /// A row for each kind of piece, which every metal can have.
    fn anvil(&mut self) -> Vec<Recipe> {
        let mut out = vec![];
        let metals = self.metals.clone();
        for (line, c) in self.rows("anvil", 6) {
            let more = self.whole(line, c[1], 0);
            let bars = self.whole(line, c[2], 1);
            let count = self.whole(line, c[4], 1);
            let also = match c[3] {
                "" => Some(None),
                text => self.amount(line, text).map(Some),
            };
            let (Some(more), Some(bars), Some(count), Some(also)) = (more, bars, count, also)
            else {
                continue;
            };
            let names: Vec<_> = c[5].split(',').map(str::trim).collect();
            let tools = c[0] == "Tools";
            if !tools && names.len() != metals.len() {
                self.say(line, format!("{} needs {} names", c[0], metals.len()));
                continue;
            }
            for (k, (metal, m)) in metals.iter().enumerate() {
                let own: Vec<String> = if tools {
                    names.iter().map(|tool| format!("{metal} {tool}")).collect()
                } else {
                    match names[k] {
                        "-" => vec![],
                        "*" => vec![format!("{metal} {}", c[0].to_lowercase())],
                        name => vec![name.into()],
                    }
                };
                let level = u16::from(m.level) + more;
                if level > u16::from(self.top) {
                    let top = self.top;
                    let what = format!("{metal} {} needs level {level}, the top is {top}", c[0]);
                    self.say(line, what);
                    continue;
                }
                for name in own {
                    let bar = self.item(line, &format!("{metal} bar"));
                    let (Some(item), Some(bar)) = (self.item(line, &name), bar) else {
                        continue;
                    };
                    out.push(Recipe {
                        skill: Skill::Smithing,
                        station: Station::Anvil,
                        level: level as u8,
                        item,
                        count,
                        needs: [(bar, bars)].into_iter().chain(also).collect(),
                        risk: None,
                        line,
                    });
                }
            }
        }
        out
    }
    fn recipes(&mut self) -> Vec<Recipe> {
        let mut out = vec![];
        let sections: Vec<_> = (self.sections.iter())
            .filter_map(|(name, rows)| {
                let (skill, at) = name.strip_prefix("make ")?.split_once(" at ")?;
                Some((*name, skill, at, rows.clone()))
            })
            .collect();
        for (name, skill, at, rows) in sections {
            self.known.push(name);
            let first = rows.first().map_or(0, |r| r.0);
            let skill = self.skill(first, skill);
            let station = self.station(first, at);
            for (line, c) in self.wide_enough(rows, 3) {
                let level = self.level(line, c[0]);
                let made = self.amount(line, c[1]);
                let needs: Vec<_> = (c[2].split(','))
                    .map(|text| self.amount(line, text.trim()))
                    .collect();
                let risk = match c.get(3).filter(|r| !r.is_empty()) {
                    None => None,
                    Some(text) => match text.split_once(": ") {
                        None => {
                            self.say(line, "write it as \"spills: Iron ore\"");
                            continue;
                        }
                        Some((word, lost)) => {
                            let lost = lost.split(" or ").map(|name| self.item(line, name));
                            let Some(lost) = lost.collect() else { continue };
                            let Some(mishap) = Mishap::ALL.into_iter().find(|m| m.name() == word)
                            else {
                                self.say(line, format!("nothing in the game {word}"));
                                continue;
                            };
                            Some((mishap, lost))
                        }
                    },
                };
                if let (Some(skill), Some(station), Some(level), Some((item, count)), Some(needs)) =
                    (skill, station, level, made, needs.into_iter().collect())
                {
                    out.push(Recipe {
                        skill,
                        station,
                        level,
                        item,
                        count,
                        needs,
                        risk,
                        line,
                    });
                }
            }
        }
        out
    }
    /// Sections and names that nothing in the game reads.
    fn check_names(&mut self) {
        let mut wrong = vec![];
        for (name, rows) in &self.sections {
            if !self.known.contains(name) {
                let line = rows.first().map_or(0, |r| r.0);
                wrong.push((line, format!("[{name}] is not a section the game knows")));
                continue;
            }
            let unread = rows.iter().filter(|r| !self.used.contains(&r.0));
            wrong.extend(unread.map(|r| {
                let what = format!("[{name}] has no use for \"{}\"", r.1[0]);
                (r.0, what)
            }));
        }
        self.wrong.extend(wrong);
    }
}
impl Balance {
    /// What only shows once everything is read.
    fn check(&self, r: &mut Reader) {
        let name = |item: ItemIndex| ITEMS[usize::from(item)].name;
        let top = self.levels.top;
        for sort in Sort::ALL.into_iter().filter(|s| s.rock()) {
            let work = self.work(sort);
            let Yield::Luck { finds, .. } = &work.yields else {
                continue;
            };
            let line = r.line("rocks", sort.name());
            if finds.is_empty() {
                r.say(line, format!("{} holds nothing, see [finds]", sort.name()));
            }
            let sum = |level| finds.iter().map(|f| f.chance(level, top)).sum::<f32>();
            if let Some(level) = (work.level..=top).find(|l| sum(*l) > 100.0001) {
                let what = format!(
                    "the ores of {} come to more than 100 percent from level {level}",
                    sort.name()
                );
                r.say(line, what);
            }
        }
        let gathered = |item: ItemIndex| {
            self.harvest.contains_key(&item)
                || self.works.iter().any(|w| match &w.yields {
                    Yield::Sure(i) => *i == item,
                    Yield::Luck { miss, finds } => {
                        *miss == Some(item) || finds.iter().any(|f| f.item == item)
                    }
                })
                || (self.animals.iter().flat_map(|a| &a.drops)).any(|d| d.item == item)
        };
        if !self.meals.is_empty() {
            if self.failing.at_need <= 0. {
                r.say(0, "a meal must be able to burn");
            }
            let cooks = |item| {
                self.recipe(item)
                    .filter(|r| r.skill == Skill::Cooking && r.count == 1)
            };
            for &item in self.meals.keys() {
                if !cooks(item).is_some_and(|x| {
                    x.station == Station::Stove && matches!(x.risk, Some((Mishap::Burns, _)))
                }) {
                    r.say(
                        r.line("meals", name(item)),
                        format!(
                            "{} needs a Cooking recipe at Stove that can burn",
                            name(item)
                        ),
                    );
                }
            }
            if !self
                .recipes
                .iter()
                .any(|x| self.meals.contains_key(&x.item) && x.level == 1)
            {
                r.say(0, "Cooking needs a dish at level 1");
            }
            if !cooks(items::index("Z39").unwrap()).is_some_and(|x| {
                x.station == Station::Millstones
                    && x.level == 1
                    && x.needs == [(items::index("Z38").unwrap(), 1)]
            }) {
                r.say(0, "Flour needs Wheat at the Millstones");
            }
            if !self.recipe(items::index("I31").unwrap()).is_some_and(|x| {
                x.station == Station::Workbench && x.level == 1 && x.skill == Skill::Fletching
            }) {
                r.say(0, "Fishing rod needs Fletching 1 at Workbench");
            }
        }
        for (i, x) in self.recipes.iter().enumerate() {
            if x.station == Station::LogFire
                || x.station == Station::Stove
                    && (!self.meals.contains_key(&x.item)
                        || x.needs.len() > 3
                        || x.needs.iter().any(|&(i, _)| Some(i) == items::index("U05")))
            {
                r.say(
                    x.line,
                    "cook a dish at Stove with up to three ingredients, without the log",
                );
            }
            if matches!(x.risk, Some((Mishap::Burns, _))) && !self.meals.contains_key(&x.item) {
                r.say(x.line, "only a meal burns");
            }
            if x.needs
                .iter()
                .enumerate()
                .any(|(j, (item, _))| x.needs[..j].iter().any(|(old, _)| old == item))
            {
                r.say(x.line, "duplicate ingredient");
            }
            let what = name(x.item);
            if let Some(y) = self.recipes[..i].iter().find(|y| y.item == x.item) {
                r.say(
                    x.line,
                    format!("{what} is made twice, also on line {}", y.line),
                );
            }
            if self.trade(x.station, x.skill).is_none() {
                let what = format!("no station {} for {}", x.station.name(), x.skill.name());
                r.say(x.line, what);
            }
            for (item, _) in &x.needs {
                if !gathered(*item) && !self.recipes.iter().any(|y| y.item == *item) {
                    r.say(x.line, format!("nothing gives {} for {what}", name(*item)));
                }
            }
            for item in x.risk.iter().flat_map(|r| &r.1) {
                if !x.needs.iter().any(|n| n.0 == *item) {
                    r.say(
                        x.line,
                        format!("{what} can lose {}, but is not made from it", name(*item)),
                    );
                }
            }
            if self.needs_itself(x) {
                r.say(x.line, format!("{what} is made from itself"));
            }
        }
    }
    /// How a thing is made. Every thing has one way at most.
    pub fn recipe(&self, item: ItemIndex) -> Option<&Recipe> {
        self.recipes.iter().find(|r| r.item == item)
    }
    pub fn trade(&self, station: Station, skill: Skill) -> Option<&Trade> {
        let mut all = self.trades.iter();
        all.find(|t| t.station == station && t.skill == skill)
    }
    /// How long one piece takes with a bronze tool or without any.
    pub fn seconds(&self, r: &Recipe) -> f32 {
        let each = self.trade(r.station, r.skill).map_or(1., |t| t.seconds);
        each * f32::from(r.needs[0].1)
    }
    /// Experience for one piece. A better tool makes it sooner, but not worth more.
    pub fn gain(&self, r: &Recipe) -> f64 {
        exact(self.seconds(r)) * self.levels.worth(r.level)
    }
    /// How likely it goes wrong, from 0 to 1. Nobody who plays is told.
    pub(super) fn risk(&self, r: &Recipe, level: u8) -> f32 {
        if r.risk.is_none() {
            return 0.;
        }
        let over = f32::from(level.saturating_sub(r.level));
        ((self.failing.at_need - self.failing.less * over) / 100.).clamp(0., 1.)
    }
    /// Whether it can go wrong at all for somebody of this level.
    pub fn can_fail(&self, r: &Recipe, level: u8) -> bool {
        self.risk(r, level) > 0.
    }
    fn needs_itself(&self, of: &Recipe) -> bool {
        let mut seen = vec![];
        let mut next: Vec<ItemIndex> = of.needs.iter().map(|n| n.0).collect();
        while let Some(item) = next.pop() {
            if item == of.item {
                return true;
            }
            if !seen.contains(&item) {
                seen.push(item);
                let from = self.recipes.iter().filter(|r| r.item == item);
                next.extend(from.flat_map(|r| r.needs.iter().map(|n| n.0)));
            }
        }
        false
    }
}
fn ticks(seconds: f32) -> u32 {
    ((seconds * 60.).round() as u32).max(1)
}
/// The number as it is written, not as its nearest `f32`.
fn exact(n: f32) -> f64 {
    n.to_string().parse().unwrap()
}
fn all<T, const N: usize>(parts: [Option<T>; N]) -> Option<[T; N]> {
    let parts: Option<Vec<T>> = parts.into_iter().collect();
    parts?.try_into().ok()
}
