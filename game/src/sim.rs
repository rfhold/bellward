//! In-process authority. Inputs and snapshots are independent of rendering and frame rate.
use Spell::*;
use glam::{Vec2, vec2};
use serde::{Deserialize, Serialize};
pub mod ails;
pub mod arrow;
pub mod balance;
pub mod beasts;
pub mod bell;
mod blend;
pub mod craft;
mod crowd;
pub mod doll;
pub mod duel;
mod flame;
pub mod flow;
pub(crate) mod foe;
pub mod foot;
pub mod ghost;
pub mod isle;
pub mod items;
pub mod land;
mod lull;
pub(crate) mod memory;
mod motion;
pub mod mounts;
mod near;
mod visible;
pub use visible::VISIBLE;
mod necklace;
pub mod possess;
mod rare;
#[cfg(feature = "minds")]
pub(crate) mod replay;
mod reputation;
#[cfg(feature = "minds")]
pub(crate) use rare::Powers;
pub mod wisp;
pub(crate) use motion::{DASH_TICKS, ROLL_TICKS, cadence};
pub mod food;
pub mod play;
pub mod rules;
pub mod skills;
pub mod solid;
pub mod spots;
pub mod stakes;
pub mod start;
pub mod stations;
pub(crate) mod stay;
pub mod teleport;
pub(crate) mod trace;
pub mod trade;
pub mod webs;
pub mod work;
pub use arrow::{Arrow, Rest};
pub use balance::{Balance, Mishap, Numbers, Recipe};
pub use beasts::{Beast, Button};
pub use craft::{Lack, MESS, Make, Making, Mess};
pub use crowd::{BODIES, GOBLIN, HUMANS, Part};
pub(crate) use flame::Parcel;
pub(crate) use flow::{End, Flow, Frost, Grain};
pub use ghost::{Ghost, Grave};
pub use items::{Gear, Item, Loose};
pub(crate) use lull::{Lull, Stage};
pub use near::Ground;
use near::{Met, Wards};
pub(crate) use near::{Near, Places};
pub use play::{
    Action, Cue, CueKind, Deed, Fighter, Hand, Natural, Notice, Pad, Play, Tether, Touch,
};
pub use rules::{Event, Refusal};
pub use skills::{Skill, Skills};
pub(crate) use solid::level;
pub use solid::{Solid, WORLD};
pub use spots::{Plant, Sort, Spot};
pub use stations::{BENCHES, Bench, Station};
pub use wisp::Wisp;
pub use work::Toil;
pub const DT: f32 = 1. / 60.;
pub const DURATION: u32 = 210;
/// Metres before a wall where a shot bursts, and how high above the floor spells meet walls.
const BEFORE_WALL: f32 = 0.08;
pub(crate) const WALL_CONTACT: f32 = 1.12;
pub(crate) const BEAM_WINDUP: u32 = 18;
pub(crate) const BEAM_COOLING: f32 = 2.;
pub const NOVA_TRAVEL: f32 = 0.26;
pub const NOVA_RADIUS: f32 = 4.25;
pub const BURST_RADIUS: f32 = 4.1;
pub const STRIKE_RADIUS: f32 = 1.53;
const BURST_TICKS: u32 = 5;
pub(crate) const REVIVE_TICKS: u32 = 47;
pub const GUARD_ANGLE: f32 = 1.04;
pub const GUARD_REACH: f32 = 1.18;
pub const GUARD_HEIGHT: f32 = 2.16;
pub const GUARD_BASE: f32 = 1.45;
pub(crate) const WARD_FLOOR: f32 = 0.033;
pub const DOME_HEIGHT: f32 = 1.045;
pub(crate) fn nova_radius(age: f32) -> f32 {
    NOVA_RADIUS * (1. - (1. - age / NOVA_TRAVEL).max(0.).powi(2))
}
pub const ORB_INTERVAL: u32 = 27;
pub(crate) const BEAM_REACH: f32 = 12.;

const BEAM_TRAVEL: f32 = 7.;
/// Where a Strike falls: at most 10 m off, short of the first wall, and the ground there.
pub(crate) fn strike_place(solid: Option<&solid::Solid>, p: &Actor, aim: Vec2) -> (Vec2, f32) {
    let mut way = (aim - p.at).clamp_length_max(10.);
    let far = way.length();
    if far > 0.
        && let Some(w) = solid
        && let Some((t, _)) = w.reach(p.at, way / far, far, p.lift)
    {
        way *= (t - 0.35).max(0.) / far;
    }
    let at = p.at + way;
    (at, crate::terrain::TERRAIN.follow(p.at, p.lift, at))
}
pub(crate) fn beam_distance(ticks: u32) -> f32 {
    let remaining = (1. - ticks as f32 / BEAM_TRAVEL).max(0.);
    BEAM_REACH * (1. - remaining * remaining)
}

fn reflected_distance(ticks: u32, spent: f32) -> f32 {
    // Preserve six units of reflection even for shields near maximum reach.
    let reach = BEAM_REACH * 0.5;
    if spent <= reach {
        return (beam_distance(ticks) - spent).clamp(0., reach);
    }
    let arrival = 1. - (1. - spent / BEAM_REACH).max(0.).sqrt();
    let remaining =
        (1. - (ticks as f32 / BEAM_TRAVEL - arrival) * std::f32::consts::SQRT_2).clamp(0., 1.);
    reach * (1. - remaining * remaining)
}

// Integrate the launch impulse until the bolt settles to cruising speed.
const LAUNCH: f32 = 55.;
const DRAG: f32 = 120.;
const SURGE: f32 = 0.15;
const CRUISE: f32 = LAUNCH - DRAG * SURGE;

fn orb_distance(time: f32) -> f32 {
    let t = time.min(SURGE);
    t * (LAUNCH - 0.5 * DRAG * t) + (time - t) * CRUISE
}

pub(crate) fn orb_time(distance: f32) -> f32 {
    let limit = orb_distance(SURGE);
    if distance > limit {
        SURGE + (distance - limit) / CRUISE
    } else {
        2. * distance / (LAUNCH + (LAUNCH * LAUNCH - 2. * DRAG * distance).sqrt())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[repr(u8)]
pub enum Spell {
    Beam,
    Orb,
    Nova,
    Fire,
    #[serde(rename = "bolt")]
    Spark,
    Inferno,
    Strike,
    Burst,
    Chain,
    #[serde(rename = "guard")]
    Shield,
    Wall,
    Dome,
    Mend,
    #[serde(rename = "heal")]
    Link,
    Revive,
    Push,
    Gust,
    Ice,
    #[serde(rename = "frost")]
    Flash,
    Lance,
    Vortex,
    Breath,
}
// The staged range retains its original scene and spell indices.
pub const BOOK: [Spell; 19] = [
    Beam, Orb, Nova, Fire, Spark, Inferno, Strike, Burst, Chain, Shield, Wall, Dome, Mend, Link,
    Revive, Push, Gust, Ice, Flash,
];
pub const HERO: [u32; 39] = [
    55, 17, 21, 61, 23, 80, 20, 20, 55, 34, 52, 57, 50, 43, 69, 32, 34, 40, 38, 57, 49, 47, 76, 31,
    90, 47, 49, 40, 47, 49, 41, 47, 40, 40, 55, 55, 55, 88, 88,
];
pub const LIVE: usize = HERO.len();

fn ward_duel(scene: usize) -> Option<(Spell, Spell)> {
    Some(match scene {
        25 => (Nova, Shield),
        26 => (Beam, Wall),
        27 => (Orb, Wall),
        28 => (Nova, Wall),
        29 => (Beam, Dome),
        30 => (Orb, Dome),
        31 => (Nova, Dome),
        _ => return None,
    })
}
impl Spell {
    pub fn held(self) -> bool {
        matches!(self, Beam | Orb | Fire | Breath | Chain | Shield)
    }
    pub fn radial(self) -> bool {
        matches!(self, Nova | Burst | Mend | Revive | Gust | Flash | Dome)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Body {
    Person,
    Beast(Beast),
    Rock,
    Post,
    /// Somebody whose body lies in a grave. Nothing touches it.
    Gone,
}
impl Body {
    /// Part of the land.
    pub fn rooted(self) -> bool {
        matches!(self, Self::Rock | Self::Post)
    }
    /// Somebody or some animal: it can be hurt, healed and thrown over.
    pub fn living(self) -> bool {
        matches!(self, Self::Person | Self::Beast(_))
    }
    pub fn beast(self) -> Option<Beast> {
        match self {
            Self::Beast(kind) => Some(kind),
            _ => None,
        }
    }
    pub fn radius(self) -> f32 {
        match self {
            Self::Rock => 0.91,
            Self::Post => 0.34,
            Self::Person | Self::Gone => 0.38,
            Self::Beast(b) => b.model().radius,
        }
    }
    /// The place on the middle line of a body there that lies closest. People and trees are round.
    pub(crate) fn closest(self, at: Vec2, dir: Vec2, from: Vec2) -> Vec2 {
        let Self::Beast(b) = self else {
            return at;
        };
        let [back, front] = b.model().reach;
        at + dir * (from - at).dot(dir).clamp(back, front)
    }
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Actor {
    pub at: Vec2,
    /// Height of the feet, or of the water that someone swims in.
    pub lift: f32,
    /// Speed of a fall, 0 with something under the feet.
    pub(crate) fall: f32,
    pub dir: Vec2,
    pub kind: Body,
    pub hp: f32,
    /// A raise later in this tick cannot undo a death in the wasteland.
    #[serde(skip)]
    pub(crate) deaths: u16,
    pub down: f32,
    pub pose: f32,
    pub stride: f32,
    pub speed: f32,
    pub locomotion: Vec2,
    pub charge: f32,
    pub casting: Spell,
    pub shock: f32,
    pub flinch: f32,
    pub chill: f32,
    /// Rune power of the lance whose ice still holds the legs, 1 to 3. 0 once `chill` is gone.
    /// Drawing only.
    pub grip: u8,
    /// Tick the lance ice took hold. Another lance before it melts keeps this value.
    pub grip_start: u32,
    pub heat: f32,
    /// Rune power of the fire that last lit this body, 1 to 3. 0 once `heat` is gone. Drawing only.
    pub heat_power: u8,
    pub heal: f32,
    /// Rune power of the latest heal, 1 to 3. 0 once the glow in `heal` has faded.
    pub heal_power: u8,
    /// Tick the current glow began. Healing again before it fades keeps this value.
    pub heal_start: u32,
    /// The latest heal came from Mend or Revive. Drawing only.
    pub heal_soft: bool,
    pub velocity: Vec2,
}
impl Actor {
    pub(crate) fn hurt(&mut self, damage: f32) {
        let was = self.hp;
        self.hp = (was - damage).max(0.);
        if self.kind == Body::Person && was > 0. && self.hp == 0. {
            self.deaths = self.deaths.saturating_add(1);
        }
    }
    pub(crate) fn new(at: Vec2, dir: Vec2, kind: Body) -> Self {
        Self {
            at,
            lift: 0.,
            fall: 0.,
            dir,
            kind,
            hp: 100.,
            deaths: 0,
            down: 0.,
            pose: 0.,
            stride: 0.,
            speed: 0.,
            locomotion: Vec2::ZERO,
            charge: 0.,
            casting: Beam,
            shock: 0.,
            flinch: 0.,
            chill: 0.,
            grip: 0,
            grip_start: 0,
            heat: 0.,
            heat_power: 0,
            heal: 0.,
            heal_power: 0,
            heal_start: 0,
            heal_soft: false,
            velocity: Vec2::ZERO,
        }
    }
    /// Start or refresh the healing glow. Drawing only; health changes separately.
    fn heal_glow(&mut self, power: u8, tick: u32) {
        if self.heal <= 0. {
            self.heal_start = tick;
        }
        self.heal = 0.6;
        self.heal_power = power.clamp(1, MAX_STACK);
    }
    pub fn radius(self) -> f32 {
        self.kind.radius()
    }
    pub(crate) fn closest(&self, from: Vec2) -> Vec2 {
        self.kind.closest(self.at, self.dir, from)
    }
    /// Metres from there to the body as spells count them: to the middle of a person, and into a
    /// mob no deeper than that.
    pub(crate) fn gap(&self, from: Vec2) -> f32 {
        let deep = (self.kind.beast()).map_or(0., |b| (b.model().radius - BODY).max(0.));
        (self.closest(from).distance(from) - deep).max(0.)
    }
    /// Height of the middle of a body that stands.
    pub(crate) fn waist(&self) -> f32 {
        match self.kind {
            Body::Beast(b) => b.model().shoulder * 0.76,
            _ => 0.95,
        }
    }
    /// A fallen body with its hips below this height lies.
    pub(crate) fn low(&self) -> f32 {
        match self.kind {
            Body::Beast(_) => self.waist() * 0.44,
            _ => 0.42,
        }
    }
    pub fn hand(self) -> Vec2 {
        self.at + self.dir * 0.85
    }
    /// Depth of the water it stands or swims in.
    pub fn depth(self) -> f32 {
        land::depth_at(self.at, self.lift)
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Command {
    pub spell: Spell,
    pub aim: Vec2,
    pub movement: Vec2,
    pub pressed: bool,
    pub sprint: bool,
}
impl Command {
    pub fn idle(spell: Spell, aim: Vec2) -> Self {
        Self {
            spell,
            aim,
            movement: Vec2::ZERO,
            pressed: false,
            sprint: false,
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Kind {
    Ray(Spell),
    /// Thrown matter that has left the hand and still flies.
    Tail(Spell),
    BeamTail,
    Hit(Spell),
    Shot(Spell),
    OrbLaunch,
    OrbWard,
    Wave(Spell),
    Ward(Spell),
    WardFade,
    Clash(Spell),
    Steam,
    Flare,
    Ricochet,
    Arc,
}
use Kind::*;
/// Rune power by stack: real hit size, and knockback. The balance has damage and healing.
pub const SIZE: [f32; 3] = [1., 1.35, 1.7];
pub const FORCE: [f32; 3] = [1., 1.25, 1.5];
pub const MAX_STACK: u8 = 3;
/// Half the width of a character, the reference for how far a wider ray reaches.
const BODY: f32 = 0.38;

fn rank(table: [f32; 3], stack: u8) -> f32 {
    table[usize::from(stack.clamp(1, MAX_STACK)) - 1]
}
pub fn size(stack: u8) -> f32 {
    rank(SIZE, stack)
}
/// Extra reach that widens the hit corridor of a ray or shot by the size factor.
pub(crate) fn girth(stack: u8, padding: f32) -> f32 {
    (BODY + padding) * (size(stack) - 1.)
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Effect {
    /// Rune power, 1 to 3. `power` below only marks weak or blocked contacts.
    pub stack: u8,
    pub hand: usize,
    pub kind: Kind,
    pub owner: usize,
    pub a: Vec2,
    pub b: Vec2,
    pub age: f32,
    pub life: f32,
    pub power: f32,
    pub charge: f32,
    pub direct: Option<usize>,
    /// Under which the server knows whom it already met, 0 before the first.
    #[serde(skip)]
    mark: u32,
    #[serde(skip)]
    range: f32,
    /// Of the contact, above `lift`.
    pub height: f32,
    /// Height of the floor that the spell was cast on.
    pub lift: f32,
    pub(crate) beam_ticks: u32,
    pub(crate) contact_ticks: u32,
    pub(crate) hop: usize,
    pub(crate) flight: f32,
    pub(crate) source: usize,
    pub(crate) original_end: Vec2,
    pub(crate) quenched: bool,
    pub(crate) ward_normal: Option<Vec2>,
    pub(crate) born: u32,
    pub(crate) struck: Option<(usize, u32)>,
    /// The shield has paid for this contact.
    pub(crate) counted: bool,
    /// 0 at full strength, 1 for the weaker part of a held area spell.
    pub(crate) wane: f32,
    /// Share of the push of a gathered wind.
    pub(crate) thrust: f32,
    /// Its caster held it past a tap.
    pub(crate) held: bool,
    /// Direction at the end of a bent stream. Zero for straight ones.
    pub(crate) way: Vec2,
    /// A random place on a stream, for embers.
    pub(crate) shed: Vec2,
    /// Share of the full damage. Loose plasma arrives thinner.
    share: f32,
}
impl Effect {
    fn new(kind: Kind, owner: usize, a: Vec2, b: Vec2, life: f32) -> Self {
        Self {
            stack: 1,
            hand: 1,
            kind,
            owner,
            a,
            b,
            age: 0.,
            life,
            power: 1.,
            charge: 0.,
            direct: None,
            mark: 0,
            range: f32::INFINITY,
            height: 0.,
            lift: 0.,
            beam_ticks: 0,
            contact_ticks: 0,
            hop: 0,
            flight: 0.,
            source: owner,
            original_end: b,
            quenched: false,
            ward_normal: None,
            born: 0,
            struck: None,
            counted: false,
            wane: 0.,
            thrust: 1.,
            held: false,
            way: Vec2::ZERO,
            shed: a.midpoint(b),
            share: 1.,
        }
    }
    /// Puts it on a floor.
    fn on(mut self, lift: f32) -> Self {
        self.lift = lift;
        self
    }
    fn stacked(mut self, stack: u8) -> Self {
        self.stack = stack.clamp(1, MAX_STACK);
        self
    }
    pub fn might(self, n: &Balance) -> f32 {
        n.strength(self.stack) * (1. - self.wane * (1. - rules::ECHO_MIGHT))
    }
    /// `might` against trees and rocks.
    pub(crate) fn wear(self, n: &Balance) -> f32 {
        self.might(n) * n.wearing(self.stack) / n.strength(self.stack)
    }
    pub fn size(self) -> f32 {
        size(self.stack) * (1. - self.wane * (1. - rules::ECHO_SIZE))
    }
    pub(crate) fn force(self) -> f32 {
        rank(FORCE, self.stack) * self.thrust * (1. - self.wane * (1. - rules::ECHO_MIGHT))
    }
    /// Direction in which it meets what it hits.
    pub(crate) fn heading(self) -> Vec2 {
        self.way.normalize_or((self.b - self.a).normalize_or_zero())
    }
    pub fn progress(self) -> f32 {
        (self.age / self.life).clamp(0., 1.)
    }
    pub(crate) fn circulation(self, at: Vec2) -> Vec2 {
        let delta = at - self.a;
        let r = self.radius();
        let dist = delta.length();
        if dist >= r {
            return Vec2::ZERO;
        }
        let fade = ((self.life - self.age) / 0.33).clamp(0., 1.);
        // The eye wanders slightly, so a cast centered on a stationary character catches them too.
        let eye = Vec2::from_angle(self.age * 5.4).rotate(self.b) * (0.32 * (1. - dist).max(0.));
        let radial = (delta - eye) / dist.max(0.42);
        (radial.perp() * 0.75 - radial * 0.64) * (1. - (dist / r).powi(3)) * fade
    }
    /// Hold a wall, dome or whirl for as long as its caster does.
    /// `by` is what the caster sustains and for how many ticks.
    fn sustain(&mut self, by: Option<(Spell, u32)>, spell: Spell) {
        let end = self.life - rules::FADE;
        if let Some((_, ticks)) = by.filter(|b| b.0 == spell) {
            self.held |= ticks > rules::TAP_TICKS;
            self.age = self.age.min(end - DT);
            if spell == Vortex && self.age > 0.5 * end {
                self.wane = (self.wane + 2. * DT).min(1.);
            }
        } else if self.held {
            self.age = self.age.max(end);
            self.held = false;
        }
    }
    fn advance_front(&mut self) {
        if matches!(self.kind, Ray(Ice | Push | Link)) {
            self.flight = if self.age == 0. {
                0.
            } else {
                self.a.distance(self.b)
            };
            self.quenched = false;
            let distance = (self.age + DT)
                * if matches!(self.kind, Ray(Link)) {
                    25.
                } else {
                    29.
                };
            self.b = self.a + (self.original_end - self.a).clamp_length_max(distance);
            if self.a.distance(self.original_end) <= distance {
                self.b = self.original_end
            }
        }
    }
    pub fn arrived(self) -> bool {
        self.b == self.original_end
    }
    fn stop_at(&mut self, at: Vec2, height: f32) {
        self.b = at;
        self.quenched = true;
        self.direct = None;
        self.struck = None;
        self.ward_normal = None;
        self.height = height;
        self.contact_ticks = 0;
        self.power = 0.8;
    }
    pub fn radius(self) -> f32 {
        self.size() * self.base_radius()
    }
    fn base_radius(self) -> f32 {
        match self.kind {
            Hit(Inferno) => 1.46 + self.charge * 1.42,
            Hit(Spark) => 1.35,
            Hit(Orb) => 1.08,
            Hit(Strike) => STRIKE_RADIUS,
            Ward(Dome) => 2.55,
            Ward(Wall) => 2.85,
            Ward(_) | WardFade => GUARD_REACH,
            Wave(Burst) => {
                BURST_RADIUS * (1. - (1. - self.age / (BURST_TICKS as f32 * DT)).max(0.).powi(2))
            }
            Wave(Nova) => nova_radius(self.age),
            Wave(Vortex) => 2.5 * (1. - (1. - self.age / 0.24).max(0.).powi(2)),
            Wave(s) => {
                let (r, t) = match s {
                    Mend | Revive => (4.1, 0.67),
                    _ => (4.25, 0.78),
                };
                r * (1. - (1. - self.age / t).max(0.).powi(2))
            }
            _ => 0.,
        }
    }
    pub fn roof(self, at: Vec2) -> Option<f32> {
        let delta = at - self.a;
        let (radius, height, exponent) = match self.kind {
            Ward(Dome) => (self.radius(), self.radius() * DOME_HEIGHT, 0.405),
            Ward(Shield) if delta.length() < 0.00001 || self.faces(delta) => {
                (GUARD_BASE * self.size(), GUARD_HEIGHT * self.size(), 0.5)
            }
            _ => return None,
        };
        let h = 1. - delta.length_squared() / (radius * radius);
        (h >= -0.00001).then(|| WARD_FLOOR + height * h.max(0.).powf(exponent))
    }
    fn faces(self, dir: Vec2) -> bool {
        dir.dot(self.b) >= GUARD_ANGLE.cos() * dir.length()
    }
}
#[derive(Clone, Debug)]
pub struct Snapshot {
    /// The window's own body. Its number stays the same while leading somebody else.
    pub local: usize,
    pub play: Option<Play>,
    pub tick: u32,
    /// How far a picture between two ticks lies before `tick`, 0 to 1.
    pub lag: f32,
    pub(crate) beam_study: bool,
    pub(crate) arcane_study: bool,
    pub actors: Vec<Actor>,
    pub effects: Vec<Effect>,
    pub(crate) beam_history: Vec<(u32, Effect)>,
    pub(crate) stream_history: Vec<Effect>,
    pub(crate) discharges: Vec<Discharge>,
    pub(crate) fire_history: Vec<Parcel>,
    pub(crate) grains: Vec<Grain>,
    pub(crate) flows: Vec<Flow>,
    pub(crate) frost: Vec<Frost>,
    /// Spells being gathered or held on, and what is left of them. Only for drawing.
    pub(crate) lulls: Vec<Lull>,
    pub(crate) cover: Vec<NovaCut>,
    pub reaction: &'static str,
}

// Render history is separate from live hit tests. Each hop can disconnect independently.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(crate) struct Discharge {
    pub ray: Effect,
    pub start: u32,
    pub last: u32,
    pub duration: u32,
}

impl Snapshot {
    pub(crate) fn land(&self) -> Option<&land::Land> {
        self.play.as_ref().map(|p| &p.land)
    }
    /// What the skill of a caster makes of a spell.
    fn gain(&self, caster: usize, spell: Spell) -> f32 {
        self.play.as_ref().map_or(1., |p| p.gain(caster, spell))
    }
    /// The numbers that are played by here.
    pub fn balance(&self) -> Numbers {
        let own = self.play.as_ref().map(|p| p.balance.clone());
        own.unwrap_or_default()
    }
    /// The walls of the world. The small field for rule tests has none.
    pub fn solid(&self) -> Option<&'static Solid> {
        self.land()?.solid
    }
    /// Where a spell from this floor meets a wall within `len`, and the way out of the wall.
    fn wall(&self, from: Vec2, dir: Vec2, len: f32, lift: f32) -> Option<(f32, Vec2)> {
        self.solid()?.reach(from, dir, len, lift)
    }
    fn record_lightning(&mut self) {
        self.discharges.retain(|d| {
            self.tick - d.last <= 6
                && self
                    .effects
                    .iter()
                    .any(|ray| matches!(ray.kind, Ray(Chain)) && ray.owner == d.ray.owner)
        });
        for &ray in self.effects.iter().filter(|v| matches!(v.kind, Ray(Chain))) {
            if let Some(d) = self.discharges.iter_mut().rev().find(|d| {
                d.last + 1 == self.tick
                    && d.ray.owner == ray.owner
                    && d.ray.hop == ray.hop
                    && d.ray.hand == ray.hand
            }) && self.tick - d.start < d.duration
                && ray.struck == d.ray.struck
                && ray.power == d.ray.power
                && ray.a.distance_squared(d.ray.a) < 0.085_f32.powi(2)
                && ray.b.distance_squared(d.ray.b) < 0.39_f32.powi(2)
            {
                d.last = self.tick;
                continue;
            }
            let key = self.tick.wrapping_mul(747796405) ^ (ray.hop as u32).wrapping_mul(2891336453);
            self.discharges.push(Discharge {
                ray,
                start: self.tick,
                last: self.tick,
                duration: 3 + (key >> 30),
            });
        }
    }
}

// Keep the sector that intercepted the front even after a held shield turns away.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(crate) struct NovaCut {
    pub wave: Effect,
    pub ward: Effect,
    pub near: f32,
    pub far: f32,
}
impl NovaCut {
    pub fn matches(self, wave: Effect) -> bool {
        self.wave.born == wave.born && self.wave.owner == wave.owner
    }
    pub fn distance(&self, dir: Vec2) -> Option<f32> {
        let (t, _) = ward_hit(self.wave.a, dir, self.wave.lift, self.ward)?;
        (t >= self.near && t <= self.far).then_some(t)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
enum Contact {
    Actor(usize),
    Ward(usize, Spell),
    Wall,
}

#[derive(Clone, Copy, Default)]
struct Trigger {
    active: Option<Spell>,
    ticks: u32,
    cooldown: u32,
    next_orb: u32,
    flame_lock: Option<usize>,
    // Direct and reflected segments can change targets independently.
    contacts: [Option<(Contact, u32)>; 2],
}
pub struct Server {
    paths: mounts::Paths,
    controllers: beasts::boss::Controllers,
    state: Snapshot,
    physics: Option<Box<doll::Physics>>,
    met: Met,
    /// One for each character that acts. Grows with the pads.
    triggers: Vec<Trigger>,
    scene: usize,
    last_reaction: u32,
    /// Flight time of beam plasma in ticks.
    plasma: f32,
}

fn ray_disk(a: Vec2, d: Vec2, c: Vec2, r: f32) -> Option<f32> {
    let v = c - a;
    let h = r * r - v.perp_dot(d).powi(2);
    if h < 0. {
        return None;
    }
    let x = v.dot(d);
    (x + h.sqrt() > 0.).then(|| (x - h.sqrt()).max(0.))
}
/// Where a line from `a`, on a floor at `lift`, meets a ward.
pub(crate) fn ward_hit(a: Vec2, d: Vec2, lift: f32, w: Effect) -> Option<(f32, Vec2)> {
    let ground = &crate::terrain::TERRAIN;
    if !level(ground.over(a, lift), ground.over(w.a, w.lift)) {
        return None;
    }
    if matches!(w.kind, Ward(Dome | Shield)) {
        if a.distance(w.a) < w.radius() {
            return None;
        }
        let t = ray_disk(a, d, w.a, w.radius())?;
        let normal = (a + d * t - w.a).normalize_or_zero();
        return (matches!(w.kind, Ward(Dome)) || w.faces(normal)).then_some((t, normal));
    }
    let dot = d.dot(w.b);
    if dot.abs() < 0.001 {
        return None;
    }
    let t = (w.a - a).dot(w.b) / dot;
    let side = (a + d * t - w.a).dot(w.b.perp());
    (t >= 0. && side.abs() < w.radius()).then_some((t, w.b))
}
fn crossing(a: Vec2, b: Vec2, c: Vec2, d: Vec2) -> Option<Vec2> {
    let v = b - a;
    let u = d - c;
    let det = v.perp_dot(u);
    if det.abs() < 0.001 {
        let axis = v.normalize_or_zero();
        if (c - a).perp_dot(axis).abs() > 0.6 {
            return None;
        }
        let x = (c - a).dot(axis);
        let y = (d - a).dot(axis);
        let l = x.min(y).max(0.);
        let r = x.max(y).min(v.length());
        return (l <= r).then_some(a + axis * (l + r) * 0.5);
    }
    let t = (c - a).perp_dot(u) / det;
    let s = (c - a).perp_dot(v) / det;
    ((0.0..=1.).contains(&s) && (0.0..=1.).contains(&t)).then_some(a + v * t)
}

// Opposed jets share one stable point even though their fronts travel at different speeds.
fn meeting(a: Vec2, b: Vec2, c: Vec2, d: Vec2, width: f32) -> Option<Vec2> {
    let u = (b - a).try_normalize()?;
    let v = (d - c).try_normalize()?;
    let facing = u.dot(v);
    if facing > 0.95 {
        return None;
    }
    if facing < -0.98 {
        let mid = a.lerp(c, 0.5);
        let s = (mid - a).dot(u);
        let t = (mid - c).dot(v);
        let left = a + u * s;
        let right = c + v * t;
        if left.distance(right) <= width {
            if s <= 0. || t <= 0. {
                return None;
            }
            let low = (1. - c.distance(d) / (2. * t)).max(0.);
            let high = (a.distance(b) / (2. * s)).min(1.);
            if low > high {
                return None;
            }
            let fraction = 0.5_f32.clamp(low, high);
            let left = a + u * (2. * s * fraction);
            let right = c + v * (2. * t * (1. - fraction));
            return (left.distance(right) <= width).then(|| left.lerp(right, 0.5));
        }
    }
    if u.perp_dot(v).abs() < 0.001 {
        return None;
    }
    crossing(a, b, c, d)
}
impl Server {
    pub fn new(scene: usize) -> Self {
        let mut people = Vec::new();
        let left = vec2(-3.75, 1.85);
        let right = -left;
        let mut add =
            |p: Vec2, k: Body| people.push(Actor::new(p, (left - p).normalize_or_zero(), k));
        match scene {
            2 => add(Vec2::ZERO, Body::Person),
            16 | 18 => {
                add(Vec2::ZERO, Body::Person);
                add(vec2(2.31, -1.28), Body::Person);
                add(vec2(-1.78, 1.18), Body::Person);
                add(vec2(-1.23, -2.48), Body::Person);
            }
            11 | 12 | 14 => {
                add(Vec2::ZERO, Body::Person);
                add(
                    vec2(if scene == 11 { 0.88 } else { 2.35 }, -1.),
                    Body::Person,
                );
                if scene != 11 {
                    add(vec2(-2.35, -0.8), Body::Person)
                }
            }
            7 => {
                add(Vec2::ZERO, Body::Person);
                for at in [
                    vec2(-2.83, 1.),
                    vec2(0.53, -3.12),
                    vec2(3.27, 0.85),
                    vec2(0.27, 4.8),
                ] {
                    add(at, Body::Person);
                }
            }
            8 | 22 => {
                add(vec2(-4.1, 1.5), Body::Person);
                add(vec2(-1.69, 0.48), Body::Person);
                add(
                    vec2(if scene == 22 { 2.93 } else { 0.95 }, -1.25),
                    Body::Person,
                );
                add(vec2(3.85, 1.03), Body::Person);
            }
            6 => add(vec2(-3.15, 2.02), Body::Person),
            15 | 17 => {
                add(left, Body::Person);
                add(vec2(2.07, -0.98), Body::Person);
            }
            32 | 33 => {
                add(vec2(-3.5, 1.7), Body::Person);
                add(vec2(1.85, 0.34), Body::Person);
                if scene == 32 {
                    add(vec2(2.74, 1.21), Body::Person);
                }
            }
            10 => add(vec2(-2.7, 2.65), Body::Person),
            9 | 19 | 23 | 24 => {
                let duel = scene == 19 || scene == 23;
                add(vec2(-3.2, if duel { -2.04 } else { 0.45 }), Body::Person);
                add(vec2(3.35, if duel { 0.1 } else { -2.15 }), Body::Person);
                if scene == 9 {
                    add(vec2(3.15, 2.5), Body::Rock)
                }
                if duel {
                    add(vec2(-2.79, 2.08), Body::Rock)
                }
            }
            20 | 21 => {
                add(vec2(-3.6, 1.4), Body::Person);
                add(vec2(3.6, 1.4), Body::Person);
            }
            34..=36 => {
                add(vec2(-3.68, 1.3), Body::Person);
                add(vec2(3.15, -1.1), Body::Person);
            }
            25..=31 => {
                let (spell, ward) = ward_duel(scene).unwrap();
                let dir = vec2(0.84, -0.543).normalize();
                if spell == Nova {
                    let origin = -dir * 1.32;
                    add(origin, Body::Person);
                    add(origin + dir * 3.85, Body::Person);
                    add(origin + dir.perp() * 2.62, Body::Person);
                } else {
                    add(-dir * 3.95, Body::Person);
                    add(dir * 3.67, Body::Person);
                    if ward == Dome {
                        add(dir * 3.24 + dir.perp() * 1.29, Body::Person);
                    }
                }
            }
            37 | 38 => {
                add(vec2(-3.85, 1.15), Body::Person);
                add(vec2(3.25, -1.35), Body::Person);
                add(vec2(1.38, -2.42), Body::Person);
            }
            LIVE => {
                add(vec2(-3., 0.8), Body::Person);
                add(vec2(3., -0.8), Body::Person);
                add(vec2(-0.25, -1.95), Body::Person);
                add(vec2(0.5, 2.45), Body::Person);
                add(vec2(4.6, 2.5), Body::Rock);
                add(vec2(-6.06, -1.91), Body::Person);
            }
            _ => {
                add(left, Body::Person);
                add(
                    right,
                    if scene == 13 {
                        Body::Person
                    } else {
                        Body::Rock
                    },
                );
            }
        }
        people[0].dir = if matches!(scene, 0 | 1) {
            (right - left).normalize()
        } else {
            Vec2::X
        };
        if scene == 11 {
            people[0].at.x = -0.54
        }
        if matches!(scene, LIVE | 12..=14) {
            for (i, p) in people.iter_mut().enumerate().skip(1) {
                if scene == 14 || scene == LIVE && i == 3 {
                    p.hp = 0.;
                    p.down = 1.
                } else if scene != LIVE || i == 2 {
                    p.hp = 42.
                }
            }
        }
        let mut effects = Vec::new();
        if scene == LIVE {
            let owner = people.len() - 1;
            effects.push(Effect::new(
                Ward(Dome),
                owner,
                people[owner].at,
                Vec2::Y,
                f32::MAX,
            ));
        }
        Self {
            scene,
            state: Snapshot {
                local: 0,
                play: None,
                tick: 0,
                lag: 0.,
                beam_study: scene == 0,
                arcane_study: true,
                actors: people,
                effects,
                beam_history: vec![],
                stream_history: vec![],
                discharges: vec![],
                fire_history: vec![],
                grains: vec![],
                flows: vec![],
                frost: vec![],
                lulls: vec![],
                cover: vec![],
                reaction: "",
            },
            triggers: vec![Trigger::default(); 2],
            physics: None,
            met: Met::default(),
            last_reaction: 0,
            paths: Default::default(),
            controllers: Default::default(),
            plasma: flow::PLASMA_FLIGHT,
        }
    }
    pub fn snapshot(&self) -> &Snapshot {
        &self.state
    }
    pub(crate) fn cancel_charge(&mut self, id: usize) {
        if self.triggers[id].active == Some(Inferno) {
            self.state.actors[id].charge = 0.;
            self.triggers[id].active = None;
        }
    }
    pub fn demo_step(&mut self) {
        let t = self.state.tick;
        let a = &self.state.actors;
        let mut aim = a.get(1).map_or(vec2(3., -1.3), |p| p.at);
        let mut spell = BOOK[self.scene.min(18)];
        let mut other = None;
        let mut start = 10;
        match self.scene {
            0 => start = BEAM_WINDUP,
            3 if (68..115).contains(&t) => {
                let d = aim - a[0].at;
                let turn = ((t - 68) as f32 * std::f32::consts::PI / 47.).sin();
                aim = a[0].at + Vec2::from_angle(turn * turn * 0.69).rotate(d);
            }
            34..=36 => {
                spell = Fire;
                start = 21;
                let toward = (a[0].at - a[1].at).normalize();
                let span = [0.84, 2.33, 1.83][self.scene - 34];
                aim += toward.perp() * span * ((t as f32 - 51.) * 0.078).sin();
                other = Some(Command {
                    pressed: (3..146).contains(&t),
                    ..Command::idle(
                        [Shield, Wall, Dome][self.scene - 34],
                        a[1].at + toward * 1.9,
                    )
                });
            }
            6 => {
                aim = vec2(1.12, 0.63);
                start = 18;
            }
            7 => {
                let turn = (t.saturating_sub(20) as f32 / 11.).min(1.);
                aim = Vec2::from_angle(std::f32::consts::FRAC_PI_2 - turn * 1.87);
                start = 14;
            }
            8 if (68..117).contains(&t) => {
                let sweep = ((t - 68) as f32 * std::f32::consts::TAU / 49.).sin();
                aim = a[0].at + Vec2::from_angle(-0.4 + sweep * 0.89) * 7.;
            }
            32 | 33 => {
                start = 38;
                spell = Strike;
                aim = a[1].at;
                if self.scene == 32 {
                    aim += match t {
                        0..=82 => vec2(-1.1, 0.68),
                        83..=127 => vec2(1.78, 0.41),
                        _ => Vec2::ZERO,
                    };
                }
                other = Some(Command {
                    pressed: (5..175).contains(&t),
                    ..Command::idle(if self.scene == 32 { Dome } else { Shield }, a[0].at)
                });
            }
            9 | 19 | 23 | 24 => {
                spell = match self.scene {
                    19 => Beam,
                    23 => Orb,
                    24 => Dome,
                    _ => Shield,
                };
                let mut enemy = Beam;
                let mut goal = a[0].at;
                if self.scene == 9 {
                    aim = a[0].at + Vec2::X * 4.;
                    goal = a[0].at + Vec2::X * GUARD_REACH;
                } else if self.scene == 24 {
                    enemy = Inferno
                } else {
                    enemy = Shield;
                    let sweep = if spell == Beam {
                        ((t as f32 - 56.) * 0.066).sin() * 0.12
                    } else {
                        0.
                    };
                    aim = a[1].at - Vec2::X * GUARD_REACH + Vec2::Y * sweep;
                    goal = a[1].at - Vec2::X;
                    start = 20
                }
                other = Some(Command {
                    spell: enemy,
                    sprint: false,
                    aim: goal,
                    movement: Vec2::ZERO,
                    pressed: match self.scene {
                        9 => (56..104).contains(&t),
                        24 => (20..71).contains(&t),
                        _ => (8..139).contains(&t),
                    },
                });
            }
            10 => aim = vec2(0.15, -1.18),
            12 => aim = vec2(0., -2.),
            2 | 14 | 16 | 18 => aim = Vec2::Y,
            20 | 21 => {
                aim = vec2(0., -0.7);
                spell = Fire;
                other = Some(Command {
                    spell: if self.scene == 20 { Ice } else { Push },
                    sprint: false,
                    aim,
                    movement: Vec2::ZERO,
                    pressed: (17..100).contains(&t),
                });
            }
            22 => spell = if t < 35 { Ice } else { Chain },
            37 | 38 => {
                spell = Inferno;
                aim = vec2(3.25, -1.35);
                let run = self.scene == 38 && (48..79).contains(&t);
                other = Some(Command {
                    movement: if run { Vec2::Y } else { Vec2::ZERO },
                    sprint: run,
                    ..Command::idle(Beam, a[0].at)
                });
            }
            25..=31 => {
                let (attack, ward) = ward_duel(self.scene).unwrap();
                spell = attack;
                start = 36;
                let toward = (a[0].at - a[1].at).normalize();
                let offset = if spell == Nova { 1.55 } else { 2.84 };
                let sweep = match attack {
                    Beam => ((t as f32 - 48.) * 0.077).sin() * 1.95,
                    Orb => [0., 1.84, -1.55, 0.72]
                        [(t.saturating_sub(start) / ORB_INTERVAL).min(3) as usize],
                    _ => 0.,
                };
                aim = a[1].at + toward.perp() * sweep;
                other = Some(Command {
                    spell: ward,
                    sprint: false,
                    aim: a[1].at + toward * offset,
                    movement: Vec2::ZERO,
                    pressed: (7..141).contains(&t),
                });
            }
            _ => {}
        }
        let full = self.state.balance().holding.inferno;
        self.step(
            Command {
                spell,
                aim,
                sprint: false,
                movement: Vec2::ZERO,
                pressed: if matches!(self.scene, 5 | 37 | 38) {
                    (start..start + full).contains(&t)
                } else if self.scene == 32 {
                    matches!(t, 38 | 83 | 128)
                } else {
                    (start..132).contains(&t)
                },
            },
            other,
        );
        if matches!(spell, Orb | Spark | Fire | Inferno) && self.state.tick <= start {
            let reach = self.state.tick.saturating_sub(start - 8) as f32 / 8.;
            self.state.actors[0].pose = reach * reach * (3. - 2. * reach);
            self.state.actors[0].casting = spell;
        }
    }
    fn tell(&mut self, s: &'static str) {
        self.state.reaction = s;
        self.last_reaction = self.state.tick;
    }
    pub fn step(&mut self, input: Command, other: Option<Command>) {
        let orders = vec![input, other.unwrap_or(Command::idle(Beam, Vec2::ZERO))];
        self.tick_range(orders, other.is_some(), None)
    }
    fn tick_range(&mut self, mut orders: Vec<Command>, steered: bool, pads: Option<&[Pad]>) {
        self.state.tick += 1;
        if self.state.tick - self.last_reaction > 68 {
            self.state.reaction = ""
        }
        let state = &mut self.state;
        for (cmd, p) in orders.iter_mut().zip(&state.actors) {
            if cmd.spell == Shield && cmd.pressed {
                // Knockback breaks the stance; normal movement resumes on release.
                cmd.pressed = p.hp > 0. && p.velocity.length() < 0.05;
                if cmd.pressed {
                    cmd.movement = Vec2::ZERO;
                }
            }
        }
        // Retain the last third of a second for world-space embers when the aim moves.
        state
            .beam_history
            .retain(|(tick, _)| state.tick - tick <= 20);
        state.beam_history.extend(
            state
                .effects
                .iter()
                .filter(|ray| matches!(ray.kind, Ray(Beam) | Tail(Beam)))
                .map(|ray| (state.tick - 1, *ray)),
        );
        if pads.is_some() {
            state.stream_history.retain(|v| state.tick - v.born <= 20);
            state.stream_history.extend(
                state
                    .effects
                    .iter()
                    .copied()
                    .filter(|v| matches!(v.kind, Ray(Ice | Link) | Tail(Ice))),
            );
        }
        let sustained: Vec<_> = state.play.as_ref().map_or(vec![], |play| {
            let fighters = play.fighters.iter().zip(pads.into_iter().flatten());
            fighters
                .map(|(f, pad)| {
                    f.sustains()
                        .filter(|s| pad.action == Some(Action::Cast(*s)))
                        .map(|s| (s, f.gesture.age - f.gesture.due))
                })
                .collect()
        });
        state.effects.retain_mut(|v| {
            if let Ward(s @ (Wall | Dome)) | Wave(s @ Vortex) = v.kind {
                v.sustain(sustained.get(v.owner).copied().flatten(), s);
            }
            if matches!(v.kind, Ward(Shield)) {
                let held = pads.as_ref().map_or_else(
                    || {
                        orders
                            .get(v.owner)
                            .is_some_and(|cmd| cmd.pressed && cmd.spell == Shield)
                    },
                    |pads| {
                        pads.get(v.owner)
                            .is_some_and(|pad| pad.action == Some(Action::Cast(Shield)))
                    },
                );
                if held && state.actors[v.owner].hp > 0. {
                    return true;
                }
                v.kind = WardFade;
                v.age = 0.;
                v.life = 0.29;
            }
            // Rebuilt every tick.
            if pads.is_some() && matches!(v.kind, Ray(Beam | Ice | Link) | Tail(_)) {
                return false;
            }
            if matches!(v.kind, Ray(Beam)) {
                // A reflected ray belongs to the defender but follows the original trigger.
                let cmd = orders[v.source];
                if !cmd.pressed || cmd.spell != Beam || state.actors[v.source].hp <= 0. {
                    v.kind = BeamTail;
                    v.life = 0.68 / BEAM_COOLING;
                }
            }
            v.age += DT;
            v.advance_front();
            v.age < v.life
        });
        motion::integrate(&mut state.actors, &orders, state.play.as_mut());
        let full = state.balance().holding.inferno;
        for p in &mut state.actors {
            p.pose = (p.pose - DT * 1.85).max(0.);
            for f in [
                &mut p.shock,
                &mut p.flinch,
                &mut p.chill,
                &mut p.heat,
                &mut p.heal,
            ] {
                *f = (*f - DT).max(0.);
            }
            if p.heal == 0. {
                p.heal_power = 0;
            }
            if p.chill == 0. {
                p.grip = 0;
            }
            if p.heat == 0. {
                p.heat_power = 0;
            }
            p.down = (p.down + if p.hp <= 0. { DT * 3. } else { -DT * 1.65 }).clamp(0., 1.);
        }
        let mut casts = Vec::new();
        for (i, cmd) in orders.into_iter().enumerate().take(if pads.is_some() {
            0
        } else {
            state.actors.len()
        }) {
            let tr = &mut self.triggers[i];
            tr.flame_lock = if cmd.pressed && matches!(cmd.spell, Fire | Breath | Spark) {
                flame::capture(
                    state,
                    i,
                    cmd,
                    if tr.active == Some(cmd.spell) && matches!(cmd.spell, Fire | Breath) {
                        tr.flame_lock
                    } else {
                        None
                    },
                )
            } else {
                None
            };
            let aim = tr.flame_lock.map_or(cmd.aim, |j| state.actors[j].at);
            let p = &mut state.actors[i];
            let holding_guard = cmd.pressed && cmd.spell == Shield && tr.active == Some(Shield);
            if !holding_guard && (i == 0 || steered) {
                p.dir = (aim - p.at).normalize_or(p.dir.normalize_or(Vec2::X))
            }
            let extending = state.effects.iter().any(|v| {
                v.owner == i
                    && match v.kind {
                        Shot(s @ (Spark | Inferno)) => s == p.casting,
                        Ray(Link | Push | Ice) | Wave(Mend) | Ward(Wall) => true,
                        _ => false,
                    }
                    && v.age < 1.
                    && v.progress() < 0.9
            });
            if extending && p.hp > 0. {
                p.pose = 1.
            }
            tr.cooldown = tr.cooldown.saturating_sub(1);
            let charge = std::mem::take(&mut p.charge);
            if cmd.spell == Inferno && p.hp > 0. && p.kind == Body::Person {
                if cmd.pressed && tr.cooldown == 0 {
                    if tr.active != Some(Inferno) {
                        tr.ticks = 0;
                    }
                    tr.active = Some(Inferno);
                    tr.ticks = (tr.ticks + 1).min(full);
                    p.charge = tr.ticks as f32 / full as f32;
                    p.pose = p.pose.max((tr.ticks as f32 / 8.).min(1.));
                    p.casting = Inferno;
                } else {
                    if charge > 0. && tr.active == Some(Inferno) {
                        p.pose = 1.;
                        casts.push((i, cmd, charge));
                        tr.cooldown = 15;
                    }
                    tr.active = None;
                }
                continue;
            }
            if !cmd.pressed || p.hp <= 0. || p.kind != Body::Person {
                tr.active = None;
                continue;
            }
            if tr.active != Some(cmd.spell) {
                tr.active = Some(cmd.spell);
                tr.ticks = 0;
                tr.contacts = [None; 2];
            }
            let fire = if cmd.spell == Orb {
                p.pose = 1.;
                if state.tick >= tr.next_orb {
                    tr.next_orb = state.tick + ORB_INTERVAL;
                    true
                } else {
                    false
                }
            } else {
                cmd.spell.held() || tr.ticks == 0
            };
            tr.ticks += 1;
            if holding_guard {
                p.pose = 1.;
                continue;
            }
            if fire && (cmd.spell.held() || tr.cooldown == 0) {
                p.pose = 1.;
                p.casting = cmd.spell;
                if !cmd.spell.held() {
                    tr.cooldown = 12
                }
                casts.push((i, cmd, 0.));
            }
        }
        casts.sort_by_key(|(_, c, _)| match c.spell {
            Shield | Wall | Dome => 0,
            _ => 1,
        });
        for (i, c, charge) in casts {
            self.cast(i, c, charge, 1, 1)
        }
        if let Some(pads) = pads {
            self.actions(pads);
        }
        self.intercept_fronts();
        if pads.is_some() {
            self.advance_flows();
        }
        self.advance_fire();
        self.advance_shots();
        self.intercept_novas();
        self.resolve();
        self.state.record_lightning();
    }
    fn cast(&mut self, i: usize, c: Command, charge: f32, hand: usize, stack: u8) {
        self.cast_part(i, c, charge, hand, stack, 0.);
    }
    /// Where something begins that would leave the body at `to`, which lies `d` of it: on this side
    /// of a wall, and of a ward of somebody else if those count.
    fn outlet(&self, id: usize, to: Vec2, d: Vec2, wards: bool) -> Vec2 {
        let p = &self.state.actors[id];
        let mut a = to;
        let foreign = |w: &&Effect| wards && matches!(w.kind, Ward(_)) && w.owner != id;
        for &ward in self.state.effects.iter().filter(foreign) {
            if let Some((distance, _)) = ward_hit(p.at, d, p.lift, ward)
                && distance < a.distance(p.at)
            {
                a = p.at + d * (distance - 0.015).max(0.);
            }
        }
        if let Some(solid) = self.state.land().and_then(|l| l.solid) {
            let (way, len) = ((a - p.at).normalize_or(d), a.distance(p.at));
            if let Some((t, _)) = solid.reach(p.at, way, len, p.lift) {
                a = p.at + way * (t - 0.03).max(0.);
            }
        }
        a
    }
    /// `wane` is 1 for the weaker waves of a held area spell.
    fn cast_part(&mut self, i: usize, c: Command, charge: f32, hand: usize, stack: u8, wane: f32) {
        let p = self.state.actors[i];
        let d = p.dir;
        let s = c.spell;
        let playing = self.state.play.is_some();
        let palm = if playing {
            let arm = if s.braced() {
                0.
            } else if hand == 0 {
                -0.145
            } else {
                0.145
            };
            p.at + d * 0.68 + d.perp() * arm
        } else {
            p.hand()
        };
        let a = self.outlet(i, palm, d, !s.radial());
        let solid = self.state.land().and_then(|l| l.solid);
        // How far along the aim there is no wall.
        let open = |len: f32| match solid.and_then(|w| w.reach(p.at, d, len, p.lift)) {
            Some((t, _)) => (t - 0.35).max(0.),
            None => len,
        };
        let n = self.state.balance();
        let fx = &mut self.state.effects;
        match s {
            Fire | Breath => {
                let mut parcel = Parcel::launch(i, a, d, self.state.tick);
                parcel.ray.kind = Ray(s);
                parcel.ray.hand = hand;
                parcel.ray.stack = stack;
                parcel.ray.lift = p.lift;
                self.state.fire_history.push(parcel);
            }
            Shield | Dome | Wall => {
                let at = match s {
                    Dome | Shield => p.at,
                    _ => p.at + d * open(c.aim.distance(p.at).clamp(1.4, 6.)),
                };
                fx.retain(|v| {
                    v.owner != i
                        || !(matches!(v.kind,Ward(k) if k==s)
                            || s == Shield && matches!(v.kind, WardFade))
                });
                let life = if s == Shield {
                    f32::MAX
                } else {
                    n.holding.ward * n.strength(stack)
                };
                let mut ward = Effect::new(Ward(s), i, at, d, life)
                    .stacked(stack)
                    .on(p.lift);
                ward.born = self.state.tick;
                fx.push(ward);
            }
            Orb | Spark | Inferno | Lance => {
                if s == Orb {
                    let launch = Effect::new(OrbLaunch, i, a, d, 0.21).stacked(stack);
                    fx.push(launch.on(p.lift));
                }
                let mut shot = Effect::new(Shot(s), i, a, d, 1.75)
                    .stacked(stack)
                    .on(p.lift);
                shot.hand = hand;
                shot.charge = charge;
                shot.born = self.state.tick;
                if s == Inferno {
                    shot.range = ((c.aim - a).dot(d)).clamp(0.65, 12.);
                    self.state.actors[i].velocity -= d * (0.76 + 2.45 * charge);
                } else if s == Lance {
                    shot.range = 12.;
                }
                fx.push(shot);
            }
            Vortex => {
                let mut reach = open(p.at.distance(c.aim).min(8.));
                for &w in fx.iter() {
                    if matches!(w.kind, Ward(_))
                        && w.owner != i
                        && let Some((dist, _)) = ward_hit(p.at, d, p.lift, w)
                    {
                        reach = reach.min((dist - 0.05).max(0.));
                    }
                }
                fx.retain(|v| v.owner != i || v.kind != Wave(Vortex));
                let mut vortex =
                    Effect::new(Wave(Vortex), i, p.at + d * reach, d, 1.6).stacked(stack);
                vortex.lift = crate::terrain::TERRAIN.follow(p.at, p.lift, vortex.a);
                vortex.born = self.state.tick;
                fx.push(vortex);
            }
            Nova | Burst | Flash | Gust | Mend | Revive => {
                let mut wave = Effect::new(
                    Wave(s),
                    i,
                    p.at,
                    d,
                    if matches!(s, Nova | Burst) {
                        0.78
                    } else {
                        1.62
                    },
                );
                wave.stack = stack;
                wave.lift = p.lift;
                wave.wane = wane;
                wave.born = self.state.tick;
                fx.push(wave);
            }
            Strike => {
                let hand = self.state.play.as_ref().and_then(|p| p.fighters.get(i));
                let (at, lift) = hand
                    .and_then(|f| f.gesture.mark)
                    .unwrap_or_else(|| strike_place(solid, &p, c.aim));
                let mut bolt = Effect::new(Hit(s), i, at, d, 2.25).stacked(stack).on(lift);
                let actors = &self.state.actors;
                let land = self.state.play.as_ref().map(|p| &p.land);
                let near = land::around(land, actors.len(), at, at, size(stack));
                bolt.direct = near.into_iter().find(|&j| {
                    let q = &actors[j];
                    q.hp > 0.
                        && q.at.distance(at) <= q.radius() * size(stack)
                        && solid::reaches(solid, at, lift, q.at, q.lift)
                });
                bolt.born = self.state.tick;
                for &w in fx.iter().filter(|w| level(w.lift, p.lift)) {
                    if let Some(h) = w.roof(at)
                        && h > bolt.height
                    {
                        bolt.struck = Some((w.owner, w.born));
                        bolt.height = h;
                    }
                }
                fx.push(bolt);
            }
            Beam | Ice if playing => self.throw(i, s, hand, stack, a),
            _ => {
                let previous = std::mem::take(&mut self.triggers[i].contacts);
                let mut start = a;
                let mut dir = d;
                let mut skip = i;
                let mut stack = stack;
                let mut seen = vec![i];
                let tether = self
                    .state
                    .play
                    .as_ref()
                    .and_then(|play| play.fighters.get(i)?.tether);
                let thrust = if playing && s == Push {
                    rules::PUSH_TAP + (1. - rules::PUSH_TAP) * charge
                } else {
                    1.
                };
                let mut len = match s {
                    Push => 8.85 * thrust,
                    Ice => 8.85,
                    Beam => beam_distance(self.triggers[i].ticks),
                    _ => 12.,
                };
                for hop in 0..4 {
                    let lift = crate::terrain::TERRAIN.follow(p.at, p.lift, start);
                    let mut target = None;
                    let mut ward = None;
                    let wide = girth(stack, 0.6) + 1.;
                    let count = self.state.actors.len();
                    let land = self.state.play.as_ref().map(|p| &p.land);
                    for j in land::around(land, count, start, start + dir * len, wide) {
                        let q = &self.state.actors[j];
                        let body = self
                            .state
                            .play
                            .as_ref()
                            .and_then(|play| play.fighters.get(j));
                        if j == skip
                            || q.hp <= 0.
                            || !solid::even(solid, q.at, q.lift, start, lift)
                            || playing && s == Push && q.kind.living()
                            || s == Chain && seen.contains(&j)
                            || s == Beam && body.is_some_and(Fighter::evading)
                            || s == Link && q.kind.living() && tether.is_some_and(|t| t.target != j)
                        {
                            continue;
                        }
                        let pad = match s {
                            Link if playing => 0.035,
                            Ice if playing => 0.095,
                            Push if playing => 0.,
                            Chain | Link => 0.52,
                            Ice | Push => 0.34,
                            _ => 0.,
                        };
                        if let Some(t) = land::wide_ray(
                            land,
                            j,
                            q,
                            start,
                            dir,
                            q.radius() + pad,
                            girth(stack, pad),
                            0.,
                        ) && t < len
                        {
                            len = t;
                            target = Some(j);
                        }
                    }
                    for w in fx.iter().filter(|w| {
                        !matches!(s, Ice | Push | Link)
                            && matches!(w.kind, Ward(_))
                            && w.owner != skip
                    }) {
                        if let Some((t, n)) = ward_hit(start, dir, lift, *w)
                            && t < len
                        {
                            len = t;
                            ward = Some((*w, n));
                            target = None;
                        }
                    }
                    let mut walled = false;
                    if let Some(w) = solid
                        && let Some((t, _)) = w.reach(start, dir, len, lift)
                    {
                        (len, walled) = (t, true);
                        (target, ward) = (None, None);
                    }
                    let mut b = start + dir * len;
                    if let Some(j) = target {
                        let q = self.state.actors[j];
                        if s == Link
                            && tether.is_none()
                            && q.kind.living()
                            && let Some(play) = &mut self.state.play
                        {
                            play.fighters[i].tether = Some(Tether { target: j, lost: 0 });
                        }
                        if !(playing && matches!(s, Ice | Link | Beam | Push))
                            && (q.kind != Body::Rock || s == Ice)
                        {
                            b = q.at
                        }
                    }
                    let mut ray = Effect::new(
                        Ray(s),
                        if hop > 0 && s == Beam { skip } else { i },
                        start,
                        b,
                        match s {
                            Ice | Push => 0.98,
                            Link => 1.32,
                            _ => DT,
                        },
                    );
                    ray.stack = stack;
                    ray.thrust = thrust;
                    ray.lift = lift;
                    if walled {
                        ray.height = WALL_CONTACT;
                    } else if target.is_none() && ward.is_none() {
                        ray.power = 0.8
                    }
                    ray.ward_normal = ward.map(|(_, n)| n);
                    ray.hand = hand;
                    ray.direct = target;
                    if let (Some(play), Some(j)) = (&self.state.play, target) {
                        if self.state.actors[j].kind == Body::Rock {
                            ray.height = land::ROCK_CONTACT;
                        } else if let Some(f) = play.fighters.get(j)
                            && matches!(s, Beam | Ice | Link)
                        {
                            let q = &self.state.actors[j];
                            let chest = f.joints(q, self.state.tick)[2].y + q.lift
                                - crate::terrain::TERRAIN.follow(start, lift, q.at);
                            ray.height = (chest + if s == Ice { -0.12 } else { 0.09 }).max(0.12);
                        }
                    }
                    ray.born = self.state.tick;
                    ray.struck = ward.map(|(w, _)| (w.owner, w.born));
                    if s == Chain {
                        ray.contact_ticks = self.triggers[i].ticks;
                        ray.hop = hop;
                    }
                    if s == Beam {
                        ray.source = i;
                        ray.beam_ticks = self.triggers[i].ticks;
                        let contact = target.map(Contact::Actor).or(match ward {
                            Some((
                                Effect {
                                    kind: Ward(spell),
                                    owner,
                                    ..
                                },
                                _,
                            )) => Some(Contact::Ward(owner, spell)),
                            _ => walled.then_some(Contact::Wall),
                        });
                        if let Some(contact) = contact {
                            let segment = usize::from(hop != 0);
                            ray.contact_ticks = match previous[segment] {
                                Some((last, ticks)) if last == contact => ticks + 1,
                                _ => 1,
                            };
                            self.triggers[i].contacts[segment] = Some((contact, ray.contact_ticks));
                        }
                    }
                    if playing && matches!(s, Ice | Link) {
                        ray.age = (self.triggers[i].ticks.saturating_sub(1) as f32 * DT).min(0.58);
                        ray.life = ray.age + 0.4;
                        ray.advance_front();
                        ray.flight = 0.;
                    } else {
                        ray.advance_front();
                    }
                    fx.push(ray);
                    if let Some((w, n)) = ward
                        && s == Beam
                        && matches!(w.kind, Ward(Shield))
                        && hop == 0
                    {
                        dir = dir.reflect(n);
                        start = b;
                        skip = w.owner;
                        // A stronger guard returns the beam with its own power.
                        stack = stack.max(w.stack);
                        len = reflected_distance(ray.beam_ticks, len);
                        if len < 0.001 {
                            break;
                        }
                        continue;
                    }
                    if let Some(j) = target
                        && s == Chain
                    {
                        seen.push(j);
                        let max = if self.state.actors[j].chill > 0. {
                            6.5
                        } else {
                            4.6
                        } * size(stack);
                        let actors = &self.state.actors;
                        let land = self.state.play.as_ref().map(|p| &p.land);
                        let near = land::around(land, count, b, b, max).into_iter();
                        if let Some((_, next)) = near
                            .map(|k| (k, &actors[k]))
                            .filter(|(k, v)| {
                                !seen.contains(k)
                                    && v.hp > 0.
                                    && v.at.distance(b) < max
                                    && solid::reaches(solid, b, p.lift, v.at, v.lift)
                            })
                            .min_by(|(_, a), (_, c)| {
                                a.at.distance_squared(b)
                                    .total_cmp(&c.at.distance_squared(b))
                            })
                        {
                            start = b;
                            dir = (next.at - b).normalize_or_zero();
                            skip = j;
                            len = max;
                            continue;
                        }
                    }
                    break;
                }
            }
        }
    }
    fn intercept_fronts(&mut self) {
        // A moving front meets the ward that exists on its arrival tick.
        let fx = &mut self.state.effects;
        let wards = Wards::of(fx);
        if wards.is_empty() {
            return;
        }
        for i in 0..fx.len() {
            let v = fx[i];
            if !matches!(v.kind, Ray(Ice | Push | Link)) || v.struck.is_some() {
                continue;
            }
            let axis = v.b - v.a;
            let dir = axis.normalize_or_zero();
            if axis.length() <= v.flight {
                continue;
            }
            let hit = (wards.along(v.a, v.b, 0.))
                .filter(|w| w.owner != v.owner)
                .filter_map(|w| {
                    ward_hit(v.a, dir, v.lift, *w).map(|(d, n)| (d, n, w.owner, w.born))
                })
                .filter(|(d, ..)| *d >= v.flight && *d <= axis.length())
                .min_by(|a, b| a.0.total_cmp(&b.0));
            if let Some((d, n, owner, born)) = hit {
                let ray = &mut fx[i];
                ray.b = v.a + dir * d;
                ray.original_end = ray.b;
                ray.struck = Some((owner, born));
                ray.ward_normal = Some(n);
                ray.direct = None;
                ray.height = 0.;
            }
        }
    }
    fn advance_shots(&mut self) {
        let mut shots = vec![];
        self.state.effects.retain(|v| {
            if matches!(v.kind, Shot(_)) {
                shots.push(*v);
                false
            } else {
                true
            }
        });
        let mut blows = vec![];
        let n = self.state.balance();
        let wards = Wards::of(&self.state.effects);
        for mut v in shots {
            let Shot(s) = v.kind else { continue };
            let power = self.state.power(&v, s, &n);
            let mut step = match s {
                Orb => orb_distance(orb_time(v.flight) + DT) - v.flight,
                Spark => (20. + 6. * (-v.age * 9.).exp()) * DT,
                Lance => 24. * DT,
                _ => (11. + 5. * v.charge + 3. * (-v.age * 8.).exp()) * DT,
            }
            .min(v.range - v.flight);
            if matches!(s, Spark | Inferno) {
                let air = self.state.airflow(v.a);
                if air.length_squared() > 0.01 {
                    v.b = (v.b + air * DT * (3.2 - 1.6 * v.charge)).normalize_or(v.b);
                }
            }
            let mut hit_actor = None;
            let mut blocked = None;
            let mut reflect = None;
            let padding = match s {
                Inferno => 0.16 + 0.23 * v.charge,
                Lance => 0.055,
                _ => 0.1,
            };
            let extra = girth(v.stack, padding);
            // Strong shots grow on the way out, so nothing beside the caster sets them off.
            let extra = extra.min(v.flight);
            let land = self.state.play.as_ref().map(|p| &p.land);
            let count = self.state.actors.len();
            let wide = extra + padding + 1.;
            for j in land::around(land, count, v.a, v.a + v.b * step, wide) {
                let p = &self.state.actors[j];
                if j != v.owner
                    && p.hp > 0.
                    && solid::even(land.and_then(|l| l.solid), p.at, p.lift, v.a, v.lift)
                    && !(matches!(s, Orb | Spark | Lance) && self.state.evading(j))
                    && let Some(t) =
                        land::wide_ray(land, j, p, v.a, v.b, p.radius() + padding, extra, v.flight)
                    && t <= step
                {
                    step = t;
                    hit_actor = Some((j, *p));
                }
            }
            for w in wards.along(v.a, v.a + v.b * step, 0.) {
                if w.owner != v.owner
                    && let Some((t, n)) = ward_hit(v.a, v.b, v.lift, *w)
                    && t <= step
                {
                    step = t;
                    blocked = Some((n, w.owner, w.born));
                    reflect = matches!(w.kind, Ward(Shield)).then_some((n, w.owner, w.stack));
                }
            }
            // It bursts a little before a wall, so that the burst is on this side of it.
            let wall = self.state.wall(v.a, v.b, step + BEFORE_WALL, v.lift);
            if let Some((t, _)) = wall {
                step = (t - BEFORE_WALL).max(0.);
                (hit_actor, blocked, reflect) = (None, None, None);
            }
            let from = v.a;
            v.a += v.b * step;
            v.lift = crate::terrain::TERRAIN.follow(from, v.lift, v.a);
            v.flight += step;
            if let Some((face, j, born)) = blocked {
                blows.push(rules::Blow {
                    owner: j,
                    born,
                    damage: power.whole(),
                    at: v.a,
                    height: if s == Lance { 1.12 } else { 1.29 },
                });
                let mut contact = if s == Orb {
                    Effect::new(OrbWard, j, v.a, v.b, 0.35)
                } else {
                    Effect::new(Ricochet, j, v.a, face, 0.35)
                };
                contact.stack = v.stack;
                contact.lift = v.lift;
                contact.struck = Some((j, born));
                contact.ward_normal = Some(face);
                contact.flight = v.flight;
                self.state.effects.push(contact);
            }
            if let Some((n, j, stack)) = reflect {
                if let Some((_, owner, born)) = blocked
                    && matches!(s, Spark | Inferno)
                {
                    let mut splash = Effect::new(Hit(s), v.owner, v.a, v.b, 0.32);
                    splash.ward_normal = Some(n);
                    splash.struck = Some((owner, born));
                    splash.stack = v.stack;
                    splash.lift = v.lift;
                    splash.power = 0.;
                    splash.charge = v.charge;
                    self.state.effects.push(splash);
                }
                v.b = v.b.reflect(n);
                v.owner = j;
                v.stack = v.stack.max(stack);
                v.age = 0.;
                if s == Inferno {
                    v.range = 12.;
                }
                v.flight = 0.;
                v.life = 1.75;
                self.state.effects.push(v);
            } else if hit_actor.is_some()
                || blocked.is_some()
                || wall.is_some()
                || v.flight >= v.range - 0.0001
            {
                if step == 0.
                    && blocked.is_none()
                    && let Some((j, rock)) = hit_actor.filter(|(_, p)| p.kind == Body::Rock)
                {
                    if land.is_some() {
                        // A close cast can start inside the remaining stone. Trace back to its face.
                        let from = v.a - 3. * v.b;
                        if let Some(t) =
                            land::ray_actor(land, j, &rock, from, v.b, rock.radius() + padding)
                        {
                            v.a = from + t * v.b;
                        }
                    } else if s == Orb {
                        v.a = rock.at
                            + (v.a - rock.at).normalize_or(-v.b) * (rock.radius() + padding);
                    }
                }
                let mut burst = Effect::new(
                    Hit(s),
                    v.owner,
                    v.a,
                    v.b,
                    match s {
                        Inferno => 0.83,
                        Orb => 0.72,
                        _ => 0.48,
                    },
                );
                if blocked.is_some() {
                    burst.power = 0.;
                } else {
                    burst.direct = hit_actor.map(|(id, _)| id);
                    if land.is_some() && hit_actor.is_some_and(|(_, p)| p.kind == Body::Rock) {
                        burst.height = land::ROCK_CONTACT;
                    }
                }
                burst.stack = v.stack;
                burst.lift = v.lift;
                burst.charge = v.charge;
                burst.hand = v.hand;
                burst.born = if s == Lance { v.born } else { self.state.tick };
                burst.flight = v.flight;
                burst.struck = blocked.map(|(_, j, born)| (j, born));
                burst.ward_normal = blocked.map(|(n, _, _)| if n.dot(v.b) > 0. { -n } else { n });
                self.state.effects.push(burst);
            } else {
                self.state.effects.push(v)
            }
        }
        if let Some(play) = &mut self.state.play {
            play.blows.extend(blows);
        }
    }
    fn intercept_novas(&mut self) {
        let state = &mut self.state;
        state.cover.retain(|cut| state.tick - cut.wave.born < 47);
        let wards = Wards::of(&state.effects);
        if wards.is_empty() {
            return;
        }
        for &wave in &state.effects {
            if !matches!(wave.kind, Wave(Nova)) || wave.age >= NOVA_TRAVEL + DT {
                continue;
            }
            let near =
                nova_radius(state.tick.saturating_sub(wave.born + 1) as f32 * DT) * wave.size();
            let far = (nova_radius((state.tick - wave.born) as f32 * DT) * wave.size())
                .max(wave.radius());
            for &ward in wards.along(wave.a, wave.a, far) {
                let Ward(kind) = ward.kind else { continue };
                if ward.owner == wave.owner
                    || !level(
                        crate::terrain::TERRAIN.over(ward.a, ward.lift),
                        crate::terrain::TERRAIN.over(wave.a, wave.lift),
                    )
                {
                    continue;
                }
                let delta = wave.a - ward.a;
                let (closest, farthest) = if matches!(kind, Dome | Shield) {
                    let len = delta.length();
                    if len < ward.radius() {
                        continue;
                    }
                    let horizon = (ward.radius() / len).acos();
                    let angle = if kind == Shield {
                        ward.b.angle_to(delta).abs()
                    } else {
                        0.
                    };
                    let extent = if kind == Shield {
                        GUARD_ANGLE
                    } else {
                        std::f32::consts::PI
                    };
                    if angle > extent + horizon {
                        continue;
                    }
                    let distance = |a: f32| {
                        (len * len + ward.radius().powi(2) - 2. * len * ward.radius() * a.cos())
                            .max(0.)
                            .sqrt()
                    };
                    // Only the near side of a dome can intercept an incoming ray.
                    (
                        distance((angle - extent).max(0.)),
                        distance((angle + extent).min(horizon)),
                    )
                } else {
                    let side = ward.b.perp();
                    let lateral = delta.dot(side);
                    let near_edge = side * lateral.clamp(-ward.radius(), ward.radius());
                    let far_edge = -side * lateral.signum() * ward.radius();
                    ((delta - near_edge).length(), (delta - far_edge).length())
                };
                if closest < 0. || closest > far || near > farthest {
                    continue;
                }
                if let Some(cut) = state.cover.iter_mut().find(|c| {
                    c.matches(wave)
                        && c.ward.born == ward.born
                        && c.ward.owner == ward.owner
                        && c.ward.a == ward.a
                        && c.ward.b == ward.b
                        && (c.far - near).abs() < 0.00001
                }) {
                    cut.far = far;
                } else {
                    let new = |c: &NovaCut| {
                        c.matches(wave) && c.ward.born == ward.born && c.ward.owner == ward.owner
                    };
                    if let Some(play) = state.play.as_mut().filter(|_| !state.cover.iter().any(new))
                    {
                        let power = play.power(&wave, Nova);
                        play.blows.push(rules::Blow {
                            owner: ward.owner,
                            born: ward.born,
                            damage: power.whole(),
                            at: ward.a + (wave.a - ward.a).clamp_length_max(ward.radius()),
                            height: 0.6,
                        });
                    }
                    state.cover.push(NovaCut {
                        wave,
                        ward,
                        near,
                        far,
                    });
                }
            }
        }
    }
    fn resolve(&mut self) {
        let mut result = "";
        let mut extra = vec![];
        let solid = self.state.solid();
        let n = self.state.balance();
        self.met.tidy(&self.state.effects);
        let wards = Wards::of(&self.state.effects);
        // Who burns whom with a flame of its own.
        let flames = (self.state.effects.iter())
            .filter(|w| matches!(w.kind, Ray(Fire | Breath) | Tail(Fire | Breath)))
            .filter_map(|w| Some((w.owner, w.direct?)));
        let mut burning: Vec<_> = flames.collect();
        burning.sort_unstable();
        for idx in 0..self.state.effects.len() {
            let v = self.state.effects[idx];
            let (spell, r, pos) = match v.kind {
                Clash(Link) => {
                    result = "Life cancels arcane";
                    continue;
                }
                Clash(_) => {
                    result = "Beams collide";
                    continue;
                }
                Steam => {
                    result = "Steam • fire meets ice";
                    continue;
                }
                Flare => {
                    result = "Wind feeds the flame";
                    continue;
                }
                Ricochet | OrbWard => {
                    result = "Ward contact";
                    continue;
                }
                Ray(Beam) | Tail(Beam) if v.power < 1. => continue,
                Ray(Fire | Breath) | Tail(Fire | Breath) if v.contact_ticks == 0 => continue,
                Ray(Push) if self.state.play.is_some() => {
                    let distance = v.a.distance(v.b);
                    if distance <= v.flight {
                        continue;
                    }
                    (Push, distance, v.a)
                }
                Ray(s) | Tail(s) if v.arrived() && !v.quenched => {
                    if let Some(normal) = v.ward_normal {
                        extra.push(
                            Effect::new(Ricochet, v.owner, v.b, normal, DT)
                                .on(crate::terrain::TERRAIN.follow(v.a, v.lift, v.b)),
                        );
                        result = "Ward contact";
                        continue;
                    }
                    (
                        s,
                        match s {
                            Breath => 1.8,
                            Fire | Ice => 1.2,
                            _ => 0.5,
                        } * v.size(),
                        v.b,
                    )
                }
                Wave(Nova) if v.age >= NOVA_TRAVEL + DT => continue,
                Wave(Burst) if self.state.tick - v.born != BURST_TICKS => continue,
                Wave(Revive)
                    if self.state.play.is_some()
                        && v.wane == 0.
                        && self.state.tick - v.born != REVIVE_TICKS =>
                {
                    continue;
                }
                Wave(s) => (s, v.radius(), v.a),
                Hit(Strike) if v.struck.is_some() => {
                    if v.age == 0. {
                        result = "Strike grounded";
                    }
                    continue;
                }
                Hit(s) if v.age == 0. && v.power > 0. => (s, v.radius(), v.a),
                _ => continue,
            };
            let unicorn = matches!(spell, Mend | Link | Revive)
                && self
                    .state
                    .play
                    .as_ref()
                    .and_then(|p| p.fighters.get(v.owner))
                    .is_some_and(Fighter::unicorn);
            let gain = self.state.gain(v.owner, spell) * if unicorn { rare::LIFE } else { 1. };
            let power = self.state.power(&v, spell, &n);
            let land = self.state.play.as_ref().map(|p| &p.land);
            let count = self.state.actors.len();
            let end = if spell == Push { v.b } else { pos };
            let lift = crate::terrain::TERRAIN.follow(v.a, v.lift, pos);
            let wide = if spell == Push { 3. * v.size() } else { r } + 2.;
            for j in land::around(land, count, pos, end, wide) {
                let p = &mut self.state.actors[j];
                if p.kind == Body::Gone {
                    continue;
                }
                if p.hp <= 0.
                    && spell != Revive
                    && !(matches!(spell, Push | Gust | Vortex | Inferno | Spark | Nova)
                        && p.kind.living()
                        && self.state.play.is_some())
                {
                    continue;
                }
                if matches!(spell, Beam | Orb | Spark | Lance | Strike)
                    && self
                        .state
                        .play
                        .as_ref()
                        .and_then(|play| play.fighters.get(j))
                        .is_some_and(Fighter::evading)
                {
                    continue;
                }
                if j == v.owner && !matches!(spell, Mend | Revive) {
                    continue;
                }
                let dist = p.at.distance(pos);
                let gap = p.gap(pos);
                let aimed = self.state.play.is_some()
                    && matches!(
                        v.kind,
                        Ray(Link | Ice | Beam) | Tail(Ice | Beam) | Hit(Lance)
                    );
                if self.state.play.is_some() && spell == Push {
                    let dir = (v.b - v.a).normalize_or_zero();
                    // Of a long body the place that is closest to the way of the push.
                    let beside = v.a + dir * (p.at - v.a).dot(dir);
                    let delta = p.closest(beside) - v.a;
                    let along = delta.dot(dir);
                    if !p.kind.living()
                        || along <= 0.
                        || along < v.flight - p.radius()
                        || along > r
                        || dir.perp_dot(delta).abs() > {
                            // Like a ray, extra width opens up with distance.
                            let base = p.radius() + 0.17 + 0.061 * along;
                            base + (base * (v.size() - 1.)).min(along)
                        }
                    {
                        continue;
                    }
                } else if spell == Gust
                    && let Some(play) = &self.state.play
                {
                    let Some(fighter) = play.fighters.get(j) else {
                        continue;
                    };
                    let previous = fighter.previous_at.distance(pos) - p.radius();
                    if !land::crossed(v, previous, dist - p.radius()) {
                        continue;
                    }
                } else if aimed && v.direct != Some(j)
                    || !aimed && gap > r + if p.kind == Body::Rock { 0.65 } else { 0. }
                {
                    continue;
                }
                if v.direct != Some(j) && !solid::reaches(solid, pos, lift, p.at, p.lift) {
                    continue;
                }
                // The splash of one flame adds nothing to a body another flame already burns.
                if matches!(spell, Fire | Breath)
                    && v.direct != Some(j)
                    && burning.binary_search(&(v.owner, j)).is_ok()
                {
                    continue;
                }
                if matches!(
                    spell,
                    Strike
                        | Burst
                        | Fire
                        | Breath
                        | Spark
                        | Inferno
                        | Orb
                        | Push
                        | Gust
                        | Vortex
                        | Ice
                        | Lance
                        | Flash
                        | Link
                        | Mend
                        | Revive
                ) && let Some(w) = wards.along(pos, p.at, 2.).find(|w| match w.kind {
                    Ward(Shield) if spell == Strike => w.owner == j,
                    Ward(Dome) if spell == Strike => {
                        p.at.distance(w.a) <= w.radius()
                            && solid::even(solid, p.at, p.lift, w.a, w.lift)
                    }
                    Ward(_)
                        if (spell != Strike || matches!(w.kind, Ward(Wall)))
                            && dist > 0.0001
                            && w.owner != v.owner =>
                    {
                        ward_hit(pos, (p.at - pos).normalize_or_zero(), lift, **w)
                            .is_some_and(|(t, _)| t <= dist)
                    }
                    _ => false,
                }) {
                    // A burst has no contact of its own, so its shield is told here.
                    if w.owner == j
                        && matches!(spell, Burst | Gust)
                        && let Some(play) = &mut self.state.play
                    {
                        play.blows.push(rules::Blow {
                            owner: j,
                            born: w.born,
                            damage: power.whole(),
                            at: w.a + (pos - w.a).clamp_length_max(w.radius()),
                            height: 0.9,
                        });
                    }
                    continue;
                }
                if spell == Nova
                    && self.state.cover.iter().any(|cut| {
                        cut.matches(v)
                            && cut
                                .distance((p.at - pos).normalize_or_zero())
                                .is_some_and(|t| t <= dist)
                    })
                {
                    result = "Nova blocked";
                    continue;
                }
                if p.kind.living() {
                    let heals = matches!(spell, Mend | Revive | Link);
                    if (self.state.play.as_ref()).is_some_and(|play| play.parted(v.owner, j, heals))
                    {
                        continue;
                    }
                    let most = self.state.play.as_ref().map_or(100., |p| p.most_health(j));
                    // The numbers are for a person. An animal rises with the same share of its health.
                    let healing = self
                        .state
                        .play
                        .as_ref()
                        .and_then(|p| p.fighters.get(j))
                        .map_or(1., Fighter::healing);
                    let whole = p.kind.beast().map_or(1., |_| most * 0.01) * healing;
                    let play = self.state.play.as_ref();
                    let give = play.map_or(1., |play| play.gives(j, p.kind));
                    if unicorn && let Some(play) = &mut self.state.play {
                        play.fighters[j].ails.end(ails::Ail::Poison);
                    }
                    match spell {
                        Revive if self.state.play.is_some() && v.wane == 0. => {
                            if p.hp <= 0. {
                                result = "Revived";
                                p.hp = (n.healing.risen * whole * v.might(&n) * gain).min(most);
                                p.heal_glow(v.stack, self.state.tick);
                                p.heal_soft = true;
                                p.heat = 0.;
                                p.chill = 0.;
                                if let Some(play) = self.state.play.as_mut() {
                                    play.trace.health(
                                        j,
                                        0.,
                                        p.hp,
                                        v.owner,
                                        trace::Via::Magic(Revive),
                                    );
                                    play.touches.push(Touch {
                                        id: j,
                                        by: v.owner,
                                        with: Action::Cast(Revive),
                                        amount: -p.hp,
                                    });
                                    play.cues.push(
                                        Cue::new(CueKind::Rise(v.stack), j, p.at, p.at).on(p.lift),
                                    );
                                }
                            }
                            continue;
                        }
                        Mend | Revive | Link => {
                            if p.hp <= 0. {
                                if spell != Revive || v.age < 0.78 || v.wane > 0. {
                                    continue;
                                }
                                result = "Revived";
                                p.hp = (n.healing.risen * whole * v.might(&n) * gain).min(most);
                                if let Some(play) = &mut self.state.play {
                                    play.trace.health(
                                        j,
                                        0.,
                                        p.hp,
                                        v.owner,
                                        trace::Via::Magic(Revive),
                                    );
                                }
                            }
                            p.heal_glow(v.stack, self.state.tick);
                            p.heal_soft = spell != Link;
                            let part = if spell == Revive && v.wane > 0. {
                                n.healing.held_revive / n.healing.heal
                            } else {
                                1.
                            };
                            let old = p.hp;
                            p.hp = (p.hp
                                + DT * n.healing.heal * v.might(&n) * part * gain * healing)
                                .min(most);
                            if p.hp > old
                                && let Some(play) = &mut self.state.play
                            {
                                play.trace
                                    .health(j, old, p.hp, v.owner, trace::Via::Magic(spell));
                                play.touches.push(Touch {
                                    id: j,
                                    by: v.owner,
                                    with: Action::Cast(spell),
                                    amount: old - p.hp,
                                });
                            }
                            p.heat = 0.;
                            p.chill = 0.;
                            continue;
                        }
                        Vortex => {
                            let wind = v.circulation(p.at) * v.force();
                            if let Some(play) = self.state.play.as_mut() {
                                let f = &mut play.fighters[j];
                                if f.doll.is_some() {
                                    f.impulse += crate::draw::pos(wind * (75. * 15. * DT), 0.);
                                } else {
                                    p.velocity += wind * (18. * DT * give);
                                }
                            }
                        }
                        Push | Gust | Nova => {
                            if !self.met.first(&mut self.state.effects[idx].mark, j) {
                                continue;
                            }
                            let impulse = if spell == Push {
                                (v.b - v.a).normalize_or_zero()
                            } else {
                                (p.at - v.a).normalize_or_zero()
                            } * match spell {
                                Push => 14.,
                                Gust => 12.,
                                _ => 10.,
                            } * v.force()
                                * give;
                            p.velocity = (p.velocity + impulse).clamp_length_max(16.);
                            p.flinch = 0.15;
                            result = "Knockback";
                        }
                        _ => {}
                    }
                    let direct = v.direct == Some(j);
                    let falloff = if direct {
                        1.
                    } else {
                        0.7 * (1. - (gap / r.max(0.001)).powi(2)).max(0.)
                    };
                    let damage = match spell {
                        Beam => power.blow * v.share,
                        Fire | Breath => power.blow * v.power * falloff,
                        Orb | Inferno | Spark | Strike => power.blow * falloff,
                        _ => power.blow,
                    } * power.might
                        * power.sting;
                    if damage > 0. && matches!(spell, Spark | Inferno | Orb | Strike) {
                        let push = match spell {
                            Inferno => 3. + 6. * v.charge,
                            Spark => 2.7,
                            Strike => 1.4,
                            _ => 0.9,
                        } * v.force();
                        let direction = if direct && spell != Strike {
                            v.b
                        } else {
                            (p.at - pos).normalize_or_zero()
                        };
                        p.velocity += direction * (push * falloff * give);
                        p.flinch = 0.15;
                        if direct || result != "Direct hit" {
                            result = if direct {
                                "Direct hit"
                            } else {
                                "Splash damage"
                            };
                        }
                    }
                    let mut damage = damage;
                    if let Some(play) = self.state.play.as_mut() {
                        if matches!(spell, Fire | Breath | Spark | Inferno) {
                            damage *= play.fighters[j].fire_share();
                        }
                        if damage > 0. && play.fighters[j].guards(p, v.a) {
                            let shield = play.fighters[j].gear.item(items::OFF);
                            let stop =
                                (n.weapons.shield * shield.map_or(1., |i| i.quality(&n))).min(1.);
                            play.parry(j, p, damage * stop, v.owner);
                            damage *= 1. - stop;
                        }
                        damage *=
                            play.suffered(j) * play.fighters.get(j).map_or(1., |f| f.stone_skin());
                        damage = play.hostile(v.owner, j, p.hp, damage);
                        play.fighters[j].hurt |= damage > 0.;
                        if damage > 0. {
                            play.on_hit(v.owner, damage.min(p.hp));
                            play.memory.sources.push((j, v.a));
                            play.trace.health(
                                j,
                                p.hp,
                                (p.hp - damage).max(0.),
                                v.owner,
                                trace::Via::Magic(spell),
                            );
                            play.touches.push(Touch {
                                id: j,
                                by: v.owner,
                                with: Action::Cast(spell),
                                amount: damage.min(p.hp),
                            });
                        }
                        play.contact(j, p, spell, v, damage, power.might * power.sting);
                    }
                    if j == 0 && self.state.play.is_none() {
                        p.hp = (p.hp - damage).max(1.);
                    } else {
                        p.hurt(damage);
                    }
                }
                match spell {
                    Chain | Burst | Strike => {
                        if p.shock <= 0. {
                            p.flinch = 0.15;
                        }
                        p.shock = if spell == Chain { 0.09 } else { 0.38 };
                        if spell == Burst {
                            let mut hit =
                                Effect::new(Hit(Burst), v.owner, p.at, v.a, 0.34).stacked(v.stack);
                            hit.born = v.born;
                            extra.push(hit.on(p.lift));
                        }
                        if p.chill > 0. {
                            extra.push(Effect::new(Arc, j, p.at, v.b, DT).on(p.lift));
                            result = "Conductive frost";
                        }
                    }
                    Fire | Breath | Spark | Inferno if p.chill > 0. => {
                        p.chill = 0.;
                        extra.push(Effect::new(Steam, j, p.at, v.b, 0.65).on(p.lift));
                        result = "Thaw";
                    }
                    Fire | Breath | Spark | Inferno => {
                        p.heat = 0.7;
                        p.heat_power = v.stack;
                    }
                    Ice | Flash | Lance => {
                        if !self.met.first(&mut self.state.effects[idx].mark, j) {
                            continue;
                        }
                        if spell == Lance || spell == Flash && !p.kind.living() {
                            if p.chill == 0. || p.grip == 0 {
                                p.grip_start = self.state.tick;
                            }
                            p.grip = v.stack;
                        }
                        p.chill = if spell == Lance {
                            rules::lance_chill(v.stack)
                        } else {
                            1.8 * v.might(&n)
                        };
                        p.heat = 0.;
                    }
                    _ => {}
                }
            }
        }
        self.state.effects.extend(extra);
        if !result.is_empty() {
            self.tell(result)
        }
    }
}

#[test]
fn revive_reaches_its_boundary_but_no_farther() {
    let mut server = Server::sandbox(35);
    server.cast(0, Command::idle(Revive, Vec2::X), 0., 0, 1);
    for _ in 1..REVIVE_TICKS {
        server.play_step([Pad::default(); 2]);
    }
    for (j, x) in [(1, 4.1), (2, -4.11)] {
        server.state.actors[j].at = Vec2::X * x;
        server.state.actors[j].hp = 0.;
    }
    server.play_step([Pad::default(); 2]);
    assert_eq!(server.state.actors[1].hp, 50.);
    assert_eq!(server.state.actors[2].hp, 0.);
}
