//! What casting and moving cost, and what stops them.
//!
//! Everything an interface shows about the rules, all public and read only:
//! - `Gear::runes`, `Gear::pack` (at most `PACK_SLOTS`), `Gear::book` and `Gear::held_limit`,
//!   `Page::uses`, `Thing::pages` of a packed book, `Thing::runes` of a bag
//! - `Gear::page_for`: the page a spell would use next
//! - `Fighter::stamina` (0 to `STAMINA`), `Fighter::winded`, `Fighter::broken`, `Fighter::stagger`
//! - `Fighter::ring_cooldown`: ticks left and ticks in full, by ring slot
//! - `Fighter::progress`: the cast in progress from 0 to 1
//! - `Fighter::sustains`: the spell that is held on after its first burst
//! - `Fighter::can_cast`: Ok, or the `Refusal` that says why not
//! - `Fighter::events`: what happened in the last tick, for the log
use super::{
    items::{self, Gear, PAGES, RUNES},
    play::{Action, Hand},
    *,
};

/// Runes of its element that each level of a spell costs.
pub const RUNE_COST: [u16; 3] = [1, 3, 7];
/// A stream pays again after this many ticks.
pub const STREAM_TICKS: u32 = 60;
/// A held area spell or shield pays again after this many ticks.
pub const UPKEEP_TICKS: u32 = 120;
/// A hit on what is held costs one rune, at most once in this many ticks.
pub const TOLL_TICKS: u32 = 15;
/// Ticks from the start of an Orb, Bolt or Lance to the shot, by level.
pub const CAST_TICKS: [u32; 3] = [18, 42, 72];
/// Pause between such shots while held.
pub const CAST_REST: u32 = 9;
/// Push gathers for up to this long. A quick tap has `PUSH_TAP` of its force and reach.
pub const PUSH_TICKS: u32 = 54;
pub const PUSH_TAP: f32 = 0.4;
/// Gust gathers for this long before it bursts.
pub const GUST_TICKS: u32 = 36;
/// A held area spell sends a weaker wave this often.
pub const ECHO_TICKS: u32 = 60;
/// Strength and size of such a wave against the first burst.
pub const ECHO_MIGHT: f32 = 1. / 3.;
pub const ECHO_SIZE: f32 = 0.7;
/// Healing of a held Revive against a held Mend.
pub const REVIVE_ECHO: f32 = 0.5;
/// A shield released within this time counts as tapped and lasts its full time.
pub const TAP_TICKS: u32 = 15;
/// Seconds a shield or a whirl takes to end after it was held.
pub const FADE: f32 = 0.33;
/// Seconds the chill of a Lance lasts, by level.
pub const LANCE_CHILL: [f32; 3] = [4., 5., 6.];
/// Pace of someone who gathers or holds a spell.
pub const HOLD_PACE: f32 = 0.6;

pub const STAMINA: f32 = 100.;
pub const ROLL_COST: f32 = 30.;
pub const DASH_COST: f32 = 15.;
/// Per second.
pub const SPRINT_COST: f32 = 12.;
pub const STAMINA_RETURN: f32 = 22.;
/// Seconds without use until stamina returns.
pub const WIND_DELAY: f32 = 0.7;
/// Stamina a broken guard or an ended sprint needs before it works again.
pub const SECOND_WIND: f32 = 25.;
pub const STAGGER_TICKS: u32 = 36;
/// Pace while staggering.
pub const STAGGER_PACE: f32 = 0.25;
/// Shortest time from one roll to the next.
pub const ROLL_GAP: u32 = 42;
pub const BLINK_TICKS: u32 = 300;

/// Middle mouse: healing, and ticks nothing can wet the caster, by level.
pub const SELF_HEAL: [f32; 3] = [8., 13., 20.];
pub const SELF_DRY: [u32; 3] = [60, 180, 420];
pub const SELF_REST: u32 = 24;

/// Why something did not happen. Nothing was spent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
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
    /// This element does nothing when cast on yourself.
    SelfCast(usize),
    /// Casting this on yourself would change nothing now.
    Needless(usize),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Refused(Refusal),
    /// A held spell ended because the runes of this element ran out.
    RanOut(usize),
    /// A page was used up.
    Crumbled(u8),
    GuardBroke,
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
            Fire | Spark | Inferno => 1,
            Chain | Burst | Strike => 2,
            Shield | Wall | Dome => 3,
            Link | Mend | Revive => 4,
            Push | Gust | Vortex => 5,
            Ice | Flash | Lance => 6,
        }
    }
    /// Catalog index of the page it needs.
    pub fn page(self) -> Option<u8> {
        let i = [Inferno, Strike, Dome, Revive, Vortex, Lance]
            .iter()
            .position(|s| *s == self)?;
        items::index(PAGES[i].0)
    }
    pub fn stream(self) -> bool {
        matches!(self, Beam | Fire | Chain | Link | Ice)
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
    /// Damage of one hit on a body, or of one tick of a stream, at level 1.
    pub(crate) fn blow(self, charge: f32) -> f32 {
        match self {
            Beam => 22. * DT,
            Fire => 16. * DT,
            Chain => 12. * DT,
            Orb => 9.,
            Inferno => 18. + 38. * charge,
            Spark => 17.,
            Lance => 16.,
            Strike => 35.,
            Nova => 25.,
            Burst => 22.,
            _ => 0.,
        }
    }
}
pub fn rune_cost(level: u8) -> u16 {
    RUNE_COST[usize::from(level.clamp(1, MAX_STACK)) - 1]
}
fn by_level<T: Copy>(table: [T; 3], level: u8) -> T {
    table[usize::from(level.clamp(1, MAX_STACK)) - 1]
}
/// Ticks from the start of a cast to its effect.
pub fn cast_ticks(spell: Spell, level: u8) -> u32 {
    match spell {
        Orb | Spark | Lance => by_level(CAST_TICKS, level),
        Gust => GUST_TICKS,
        _ => Action::Cast(spell).delay(),
    }
}
pub(crate) fn lance_chill(level: u8) -> f32 {
    by_level(LANCE_CHILL, level)
}

impl Gear {
    /// Whether runes and pages allow this cast.
    pub fn affords(&self, spell: Spell, level: u8) -> Result<(), Refusal> {
        if spell.page().is_some_and(|p| self.page(p).is_none()) {
            return Err(Refusal::Page(spell));
        }
        let e = spell.element();
        if self.runes()[e] < rune_cost(level) {
            return Err(Refusal::Runes(e));
        }
        Ok(())
    }
    /// The page this spell would use next.
    pub fn page_for(&self, spell: Spell) -> Option<items::Page> {
        self.page(spell.page()?).map(|i| self.book[i])
    }
    /// Spend runes and a page use. Returns the page if it crumbled.
    pub(crate) fn pay(&mut self, spell: Spell, level: u8) -> Result<Option<u8>, Refusal> {
        self.affords(spell, level)?;
        self.spend_runes(spell.element(), rune_cost(level));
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
        events: &mut Vec<Event>,
    ) -> Result<(), Refusal> {
        if !free && let Some(page) = self.pay(spell, level)? {
            events.push(Event::Crumbled(page));
        }
        Ok(())
    }
}

impl Fighter {
    /// Spend stamina if there is enough.
    pub fn exert(&mut self, cost: f32) -> bool {
        if self.stamina < cost {
            return false;
        }
        self.stamina -= cost;
        self.winded = WIND_DELAY;
        true
    }
    /// One tick of sprinting. It ends at zero and starts again after a rest.
    pub(crate) fn run(&mut self) -> bool {
        if self.tired {
            return false;
        }
        self.stamina = (self.stamina - SPRINT_COST * DT).max(0.);
        self.winded = WIND_DELAY;
        self.tired = self.stamina == 0.;
        !self.tired
    }
    /// Stamina lost by stopping a hit. True if the guard breaks.
    pub(crate) fn strain(&mut self, damage: f32) -> bool {
        if damage <= 0. || self.broken {
            return false;
        }
        self.stamina = (self.stamina - damage).max(0.);
        self.winded = WIND_DELAY;
        if self.stamina > 0. {
            return false;
        }
        self.broken = true;
        self.stagger = STAGGER_TICKS;
        self.events.push(Event::GuardBroke);
        self.cancel();
        true
    }
    pub(crate) fn breathe(&mut self) {
        self.stagger = self.stagger.saturating_sub(1);
        self.toll = self.toll.saturating_sub(1);
        self.self_cd = self.self_cd.saturating_sub(1);
        self.winded = (self.winded - DT).max(0.);
        if self.winded == 0. {
            let rate = if self.haste > 0 { 2. } else { 1. };
            self.stamina = (self.stamina + STAMINA_RETURN * rate * DT).min(STAMINA);
        }
        if self.stamina >= SECOND_WIND {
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
        self.gear
            .blinks(slot)
            .then(|| (self.gear.rests[slot], BLINK_TICKS))
    }
    /// Whether this form can be cast at this level now, and why not.
    pub fn can_cast(&self, spell: Spell, level: u8) -> Result<(), Refusal> {
        if spell == Shield && self.broken {
            return Err(Refusal::Guard);
        }
        if self.endless {
            return Ok(());
        }
        self.gear.affords(spell, level)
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
            Action::Cast(Inferno) => part(h.age, CHARGE_TICKS),
            Action::Cast(Push) => part(h.age, PUSH_TICKS),
            Action::Cast(s @ (Orb | Spark | Lance | Gust)) => {
                let full = cast_ticks(s, h.power);
                (h.age < full).then(|| h.age as f32 / full as f32)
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
    ) -> Result<(), Refusal> {
        const FIRE: usize = 1;
        const LIFE: usize = 4;
        const WIND: usize = 5;
        let cold = p.chill > 0. || self.frozen > 0.;
        let useful = match element {
            FIRE => self.wet > 0. || cold,
            WIND => self.wet > 0. && self.frozen == 0.,
            LIFE => p.hp < 100. && self.frozen == 0.,
            _ => return Err(Refusal::SelfCast(element)),
        };
        if !useful {
            return Err(Refusal::Needless(element));
        }
        if !self.endless && !self.gear.spend_runes(element, rune_cost(level)) {
            return Err(Refusal::Runes(element));
        }
        if element == LIFE {
            p.hp = (p.hp + by_level(SELF_HEAL, level)).min(p.kind.health());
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
        let f = &mut server.state.play.as_mut().unwrap().fighters[0];
        f.endless = false;
        f.led = true;
        f.gear.pack.push(rune_bag());
        server
    }
    /// Settle what shields and held area spells stopped or took in this tick.
    pub(super) fn settle_blows(&mut self, before: &[(Vec2, f32)]) {
        let s = &mut self.state;
        let play = s.play.as_mut().unwrap();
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
            play.blows.push(Blow {
                owner,
                born,
                damage: spell.blow(0.) * v.share * v.might(),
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
                let (n, damage) = mine.fold((0, 0.), |(n, sum), b| (n + 1, sum + b.damage));
                if spell == Shield && f.strain(damage) {
                    play.cues
                        .push(Cue::new(CueKind::Break, id, p.at, p.at + p.dir));
                    continue;
                }
                n > 0
            } else {
                f.hurt || p.hp < before[id].1
            };
            if hit && f.toll == 0 {
                tolled.push(id);
            }
            if hit && f.toll == 0 && !f.endless {
                f.toll = TOLL_TICKS;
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
