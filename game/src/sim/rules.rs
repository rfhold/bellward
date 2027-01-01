//! What casting and moving cost, and what stops them. The numbers stand in the balance.
//!
//! Everything an interface shows about the rules, all public and read only:
//! - `Gear::runes`, `Gear::pack` (at most `PACK_SLOTS`), `Gear::book` and `Gear::held_limit`,
//!   `Page::uses`, `Thing::pages` of a packed book, `Thing::runes` of a bag
//! - `Gear::page_for`: the page a spell would use next
//! - `Fighter::stamina` (0 to `Balance::stamina`), `Fighter::winded`, `Fighter::broken`, `Fighter::stagger`
//! - `Fighter::ring_cooldown`: ticks left and ticks in full, by ring slot
//! - `Fighter::progress`: the cast in progress from 0 to 1
//! - `Fighter::sustains`: the spell that is held on after its first burst
//! - `Fighter::can_cast`: Ok, or the `Refusal` that says why not
//! - `Fighter::events`: what happened in the last tick, for the log
//! - `teleport` lists what there is about the circles
use super::{
    balance::Mishap,
    items::{self, ALL_PAGES, Gear, RUNES},
    play::{Action, Hand},
    *,
};
use crate::sim::items::ItemIndex;

/// A quick tap of a Push has this share of its force and reach.
pub const PUSH_TAP: f32 = 0.4;
/// A held area spell sends a weaker wave this often.
pub const ECHO_TICKS: u32 = 60;
/// Strength and size of such a wave against the first burst.
pub const ECHO_MIGHT: f32 = 1. / 3.;
pub const ECHO_SIZE: f32 = 0.7;
/// A shield released within this time counts as tapped and lasts its full time.
pub const TAP_TICKS: u32 = 15;
/// Seconds a shield or a whirl takes to end after it was held.
pub const FADE: f32 = 0.33;
/// Seconds the chill of a Lance lasts, by level.
pub const LANCE_CHILL: [f32; 3] = [4., 5., 6.];
/// Pace of someone who gathers or holds a spell.
pub const HOLD_PACE: f32 = 0.6;

pub const STAGGER_TICKS: u32 = 36;
/// Pace while staggering.
pub const STAGGER_PACE: f32 = 0.25;
/// Shortest time from one roll to the next.
pub const ROLL_GAP: u32 = 42;
pub const BLINK_TICKS: u32 = 300;

/// Middle mouse: ticks nothing can wet the caster, by level.
pub const SELF_DRY: [u32; 3] = [60, 180, 420];
pub const SELF_REST: u32 = 24;

/// Why something did not happen. Nothing was spent.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Refusal {
    Rod,
    Full,
    /// Too few runes of this element, in the order of `items::RUNES`.
    Runes(usize),
    /// No page for this spell in the held book.
    Page(Spell),
    /// The guard is broken until some stamina is back.
    Guard,
    /// Not enough stamina for a roll or dash.
    Tired,
    PackFull,
    BookFull,
    /// Nobody lets go of this thing.
    Clings(ItemIndex),
    /// This element does nothing when cast on yourself.
    SelfCast(usize),
    /// Casting this on yourself would change nothing now.
    Needless(usize),
    /// Neither the hand nor the belt has the tool for this.
    Tool(Sort),
    /// The skill is too low for this.
    Level(Sort),
    /// At a station.
    Lacks(Lack),
    /// A mob cannot take off, climb or dive where it is.
    Nowhere(super::beasts::Place),
    /// To this circle, by place in `teleport::CIRCLES`.
    Teleport(usize, teleport::Why),
    /// Leading another body.
    Possess(possess::Why),
    /// Flying about as a light.
    Wisp(possess::Why),
    /// A pupil has had its share of what grows on the island.
    Share,
    /// Ringing the bell of the island.
    Bell(super::bell::Why),
}
/// Circles go by their place in `teleport::CIRCLES`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Event {
    Refused(Refusal),
    /// It stands in this circle for the first time and knows it from now on.
    NewCircle(usize),
    /// Its teleport to this circle ended before its time.
    TeleportBroke(usize, teleport::Why),
    /// It stands in this circle now. `by`: who took it along, if it did not cast this itself.
    Teleported {
        to: usize,
        by: Option<usize>,
    },
    /// It leads this body from now on, by number.
    Possessed(usize),
    /// It is back in its own body.
    Woke(possess::End),
    /// It did one of the things that pupils on the island in the sky have to do.
    Lesson(super::bell::Step),
    /// It rang the bell and got so many soul runes.
    Rang {
        souls: u16,
    },
    /// Its duel in the Oath Ring.
    Duel(super::duel::Turn),
    /// A held spell ended because the runes of this element ran out.
    RanOut(usize),
    /// A page was used up.
    Crumbled(ItemIndex),
    GuardBroke,
    /// A cast got fewer runes than wished: the skill, and the level that allows them.
    Fewer(Skill, u8),
    /// A new level.
    Level(Skill, u8),
    /// What work brought: an item, how many of it, and the experience. A piece of a rock can be
    /// without anything.
    Found {
        item: Option<ItemIndex>,
        count: u8,
        skill: Skill,
        gain: u16,
    },
    /// A piece came off a station. `lies`: the pack had no room, so it is on the ground.
    Made {
        item: ItemIndex,
        count: u16,
        skill: Skill,
        gain: u16,
        lies: bool,
    },
    /// The making of `item` went wrong and took one of `lost`.
    Lost {
        item: ItemIndex,
        lost: ItemIndex,
        how: Mishap,
    },
}
/// Something a raised shield stopped.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Blow {
    pub owner: usize,
    pub born: u32,
    pub damage: f32,
    /// Where it landed. Drawing only.
    pub at: Vec2,
    pub height: f32,
}

impl Spell {
    /// In the order of `items::RUNES`.
    pub fn element(self) -> usize {
        match self {
            Beam | Orb | Nova => 0,
            Fire | Breath | Spark | Inferno => 1,
            Chain | Burst | Strike => 2,
            Shield | Wall | Dome => 3,
            Link | Mend | Revive => 4,
            Push | Gust | Vortex => 5,
            Ice | Flash | Lance => 6,
        }
    }
    pub const BY_PAGE: [Self; ALL_PAGES.len()] =
        [Inferno, Strike, Dome, Revive, Vortex, Lance, Breath];
    /// Catalog index of the page it needs.
    pub fn page(self) -> Option<ItemIndex> {
        let i = Self::BY_PAGE.iter().position(|s| *s == self)?;
        items::index(ALL_PAGES[i])
    }
    pub fn stream(self) -> bool {
        matches!(self, Beam | Fire | Breath | Chain | Link | Ice)
    }
    pub fn area(self) -> bool {
        matches!(self, Nova | Burst | Flash | Mend | Gust | Vortex | Revive)
    }
    pub fn shield(self) -> bool {
        matches!(self, Shield | Wall | Dome)
    }
    /// Held on after its first moment, for upkeep.
    pub fn lasting(self) -> bool {
        self.area() || self.shield()
    }
}
fn by_level<T: Copy>(table: [T; 3], level: u8) -> T {
    table[usize::from(level.clamp(1, MAX_STACK)) - 1]
}
pub(crate) fn lance_chill(level: u8) -> f32 {
    by_level(LANCE_CHILL, level)
}

impl Gear {
    /// Whether runes and pages allow this cast.
    pub fn affords(&self, spell: Spell, level: u8, n: &Balance) -> Result<(), Refusal> {
        if spell.page().is_some_and(|p| self.page(p).is_none()) {
            return Err(Refusal::Page(spell));
        }
        let e = spell.element();
        if self.runes()[e] < n.rune_cost(level) {
            return Err(Refusal::Runes(e));
        }
        Ok(())
    }
    /// The page this spell would use next.
    pub fn page_for(&self, spell: Spell) -> Option<items::Page> {
        self.page(spell.page()?).map(|i| self.book[i])
    }
    /// Spend runes and a page use. Returns the page if it crumbled.
    pub(crate) fn pay(
        &mut self,
        spell: Spell,
        level: u8,
        n: &Balance,
    ) -> Result<Option<ItemIndex>, Refusal> {
        self.affords(spell, level, n)?;
        self.spend_runes(spell.element(), n.rune_cost(level));
        let Some(at) = spell.page().and_then(|p| self.page(p)) else {
            return Ok(None);
        };
        self.book[at].uses -= 1;
        Ok((self.book[at].uses == 0).then(|| self.book.remove(at).item))
    }
    /// Pay for a cast unless it is free, and tell when a page crumbled.
    pub(crate) fn settle(
        &mut self,
        spell: Spell,
        level: u8,
        free: bool,
        n: &Balance,
        events: &mut Vec<Event>,
    ) -> Result<(), Refusal> {
        if !free && let Some(page) = self.pay(spell, level, n)? {
            events.push(Event::Crumbled(page));
        }
        Ok(())
    }
}

impl Fighter {
    /// Share of its stamina that a sprint, a roll or a dash takes now.
    pub fn effort(&self, n: &Balance) -> f32 {
        if self.endurance > 0 {
            n.potions.effort
        } else {
            1.
        }
    }
    /// Whether there is enough stamina for this.
    pub(crate) fn able(&self, cost: f32, n: &Balance) -> bool {
        self.stamina >= cost * self.effort(n)
    }
    /// Spend stamina on a roll or a dash if there is enough.
    pub fn exert(&mut self, cost: f32, n: &Balance) -> bool {
        if !self.able(cost, n) {
            return false;
        }
        self.stamina -= cost * self.effort(n);
        self.winded = n.stamina.wait;
        true
    }
    /// One tick of sprinting. It ends at zero and starts again after a rest.
    pub(crate) fn run(&mut self, n: &Balance) -> bool {
        if self.tired {
            return false;
        }
        self.stamina = (self.stamina - n.stamina.sprint * self.effort(n) * DT).max(0.);
        self.winded = n.stamina.wait;
        self.tired = self.stamina == 0.;
        !self.tired
    }
    /// Stamina lost by stopping a hit. True if the guard breaks.
    pub(crate) fn strain(&mut self, damage: f32, n: &Balance) -> bool {
        if damage <= 0. || self.broken {
            return false;
        }
        self.stamina = (self.stamina - damage).max(0.);
        self.winded = n.stamina.wait;
        if self.stamina > 0. {
            return false;
        }
        self.broken = true;
        self.stagger = STAGGER_TICKS;
        self.events.push(Event::GuardBroke);
        self.cancel();
        true
    }
    pub(crate) fn breathe(&mut self, n: &Balance) {
        self.stagger = self.stagger.saturating_sub(1);
        self.toll = self.toll.saturating_sub(1);
        self.self_cd = self.self_cd.saturating_sub(1);
        self.winded = (self.winded - DT).max(0.);
        if self.winded == 0. {
            let rate = if self.haste > 0 { 2. } else { 1. };
            self.stamina = (self.stamina + n.stamina.back * rate * DT).min(self.stamina_limit(n));
        }
        if self.stamina >= n.stamina.again {
            self.broken = false;
            self.tired = false;
        }
    }
    /// Refuse a held wish once. It counts again after it was let go.
    pub(crate) fn refuse(&mut self, action: Option<Action>, why: Refusal) {
        self.denied = action;
        self.events.push(Event::Refused(why));
    }
    /// Ticks until the ring in this ring slot works again, and the full time. None without a power.
    pub fn ring_cooldown(&self, slot: usize) -> Option<(u32, u32)> {
        (self.gear.blinks(slot) || self.gear.webs(slot))
            .then(|| (self.gear.rests[slot], BLINK_TICKS))
    }
    /// Whether this form can be cast at this level now, and why not.
    pub fn can_cast(&self, spell: Spell, level: u8, n: &Balance) -> Result<(), Refusal> {
        if spell == Shield && self.broken {
            return Err(Refusal::Guard);
        }
        if self.endless {
            return Ok(());
        }
        self.gear.affords(spell, level, n)
    }
    /// How far a cast, a gathering wind, a charge or a drawn bow is, 0 to 1.
    pub fn progress(&self) -> Option<f32> {
        let h = self.gesture;
        if h.release > 0 {
            return None;
        }
        let part = |age: u32, full: u32| Some((age as f32 / full as f32).min(1.));
        match h.action? {
            Action::Bow => Some(self.draw),
            Action::Cast(Inferno | Push) => part(h.age, h.full.max(1)),
            Action::Cast(Orb | Spark | Lance | Gust | Strike) => {
                (h.age < h.due).then(|| h.age as f32 / h.due as f32)
            }
            _ => None,
        }
    }
    /// The area spell or shield that is being held on.
    pub fn sustains(&self) -> Option<Spell> {
        match self.gesture {
            Hand {
                action: Some(Action::Cast(s)),
                release: 0,
                age,
                due,
                ..
            } if s.lasting() && age >= due => Some(s),
            _ => None,
        }
    }
    /// Gathering or holding: slower on foot.
    pub(crate) fn laden(&self) -> bool {
        self.sustains().is_some_and(|s| s != Shield)
            || self.gesture.release == 0
                && matches!(self.gesture.action, Some(Action::Cast(Push | Gust)))
    }
    /// Cast an element on yourself.
    pub(crate) fn self_cast(
        &mut self,
        p: &mut Actor,
        element: usize,
        level: u8,
        tick: u32,
        n: &Balance,
    ) -> Result<(), Refusal> {
        const FIRE: usize = 1;
        const LIFE: usize = 4;
        const WIND: usize = 5;
        let cold = p.chill > 0. || self.frozen > 0.;
        let useful = match element {
            FIRE => self.wet > 0. || cold,
            WIND => self.wet > 0. && self.frozen == 0.,
            LIFE => {
                (p.hp < self.most_health(n)
                    || self.unicorn() && self.ails.has(super::ails::Ail::Poison))
                    && self.frozen == 0.
            }
            _ => return Err(Refusal::SelfCast(element)),
        };
        if !useful {
            return Err(Refusal::Needless(element));
        }
        if !self.endless && !self.gear.spend_runes(element, n.rune_cost(level)) {
            return Err(Refusal::Runes(element));
        }
        if element == LIFE {
            let mut healing = n.own_healing(level);
            if self.unicorn() {
                self.ails.end(super::ails::Ail::Poison);
                healing *= super::rare::LIFE;
            }
            p.hp = (p.hp + healing * self.healing()).min(self.most_health(n));
            p.heal_glow(level, tick);
            p.heal_soft = true;
        } else {
            self.wet = 0.;
            self.dry = by_level(SELF_DRY, level);
        }
        if element == FIRE {
            p.chill = 0.;
            self.frozen = 0.;
        }
        self.self_cd = SELF_REST;
        Ok(())
    }
}

/// The bag a game begins with.
pub(super) fn rune_bag() -> items::Thing {
    let mut bag = items::Thing::new(items::index(items::RUNE_BAG).unwrap());
    bag.runes = [START_RUNES; RUNES.len()];
    bag
}
impl Server {
    /// Never run out of runes or pages.
    pub fn endless(&mut self, id: usize, on: bool) {
        self.state.play.as_mut().unwrap().fighters[id].endless = on;
    }
    /// The training grounds: the first character has a bag with this many runes of each element.
    pub fn grounds(seed: u32) -> Self {
        let mut server = Self::sandbox(seed);
        let play = server.state.play.as_mut().unwrap();
        let f = &mut play.fighters[0];
        f.endless = false;
        f.led = true;
        f.gear.pack.push(rune_bag());
        server
    }
    /// Settle what shields and held area spells stopped or took in this tick.
    pub(super) fn settle_blows(&mut self, before: &[(Vec2, f32)]) {
        let s = &mut self.state;
        let play = s.play.as_mut().unwrap();
        let n = play.balance.clone();
        for v in &mut s.effects {
            let Some((owner, born)) = v.struck.filter(|_| !v.counted) else {
                continue;
            };
            let spell = match v.kind {
                Ray(s) | Tail(s) => s,
                Hit(Strike) => Strike,
                _ => continue,
            };
            // Only the first segment of a returned beam meets the guard.
            v.counted = true;
            let power = play.power(v, spell);
            play.blows.push(Blow {
                owner,
                born,
                damage: power.blow * v.share * power.might * power.sting,
                at: if matches!(v.kind, Ray(_) | Tail(_)) {
                    v.b
                } else {
                    v.a
                },
                height: if v.height > 0. { v.height } else { 1.29 },
            });
        }
        let blows = std::mem::take(&mut play.blows);
        let mut tolled = vec![];
        for (id, f) in play.fighters.iter_mut().enumerate() {
            let Some(spell) = f.sustains() else { continue };
            let p = &s.actors[id];
            let hit = if spell.shield() {
                let ward = s
                    .effects
                    .iter()
                    .find(|w| w.owner == id && w.kind == Ward(spell));
                let Some(ward) = ward else { continue };
                let mine = blows
                    .iter()
                    .filter(|b| b.owner == id && b.born == ward.born);
                let (hits, damage) = mine.fold((0, 0.), |(n, sum), b| (n + 1, sum + b.damage));
                f.learn(Skill::Devotion, damage, &n);
                if spell == Shield && f.strain(damage, &n) {
                    play.cues
                        .push(Cue::new(CueKind::Break, id, p.at, p.at + p.dir));
                    continue;
                }
                hits > 0
            } else {
                f.hurt || p.hp < before[id].1
            };
            if hit && f.toll == 0 {
                tolled.push(id);
            }
            if hit && f.toll == 0 && !f.endless {
                f.toll = n.holding.toll;
                let e = spell.element();
                if !f.gear.spend_runes(e, 1) {
                    f.events.push(Event::RanOut(e));
                    f.denied = f.gesture.action;
                    f.cancel();
                }
            }
        }
        s.remember(&blows, &tolled);
    }
}
/// Runes of each element in the bag at the start.
pub const START_RUNES: u16 = 100;
