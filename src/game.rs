use crate::{gear::*, siege::*, valley::*};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

mod aerial;
mod battle;
mod company;
mod damage;
mod destruction;
mod enemies;
mod flight;
mod ground;
mod techniques;
pub use company::*;
pub use damage::*;
pub use enemies::roof;
#[cfg(test)]
mod tests;

pub const MAX_GATE: f32 = 275.;
pub const CONDUCT: f32 = 8.;
pub const VAULT_TIME: f32 = 0.48;
pub const JUMP_RECOVERY: f32 = 0.14;
pub const FIRE_COOLDOWN: f32 = 0.88;
pub const FIRE_COST: f32 = 16.;
pub const BEAM_COST: f32 = 3.;
pub const SWING_TIME: f32 = 0.32;
pub const VOICES: [(&str, &str, f32); 3] = [
    (
        "voice1",
        "Stone remembers every hand that built it.\nI remember how they died.",
        5.75,
    ),
    (
        "voice2",
        "Your bell grows quiet.\nYour walls grow thin.",
        4.5,
    ),
    ("voice3", "The last light fades.\nOpen the gate.", 4.35),
];

#[derive(Default, Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Control {
    pub movement: Vec2,
    pub aim: Vec2,
    pub attack: bool,
    pub attack_pressed: bool,
    pub guard: bool,
    pub sprint: bool,
    pub dodge: bool,
    pub vault: bool,
    pub fireball: bool,
    pub beam: bool,
    pub power: bool,
    pub assist: bool,
    pub hasten: bool,
    pub spells: [bool; 5],
    pub sustain: [bool; 5],
    pub use_item: [bool; 5],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Phase {
    Prepare,
    Omen,
    Siege,
    Restore,
    Fallen,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Interaction {
    Shop,
    Bell,
    Chest(usize),
    Pot(usize),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Assistance {
    Revive(KeeperId),
    Repair(Site),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Zone {
    Fire,
    Shock,
    Silk,
    Poison,
    Ice,
    Silence,
    Rune,
    Shelter,
    Pitch,
}
#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Field {
    pub p: Vec2,
    pub radius: f32,
    pub zone: Zone,
    pub left: f32,
    pub delay: f32,
    tick: f32,
    owner: KeeperId,
    quick: bool,
}
impl Field {
    pub fn owner(&self) -> KeeperId {
        self.owner
    }
    pub fn hostile_to(&self, player: KeeperId) -> bool {
        match self.zone {
            Zone::Pitch | Zone::Rune => self.owner != player,
            Zone::Shelter => false,
            _ => true,
        }
    }
    pub fn contains(&self, v: &Valley, p: Vec2) -> bool {
        p.distance_squared(self.p) < self.radius.powi(2)
            && match self.zone {
                Zone::Shock => v.water(p),
                Zone::Fire => !v.water(p),
                _ => true,
            }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tint {
    Gold,
    Flame,
    Blood,
    Frost,
    Magic,
    Toxic,
    Life,
    White,
    Dark,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Stroke {
    Slash,
    Backhand,
    Slam,
    Cleave,
    Whirl,
    Bash,
    Lunge,
    Shoot,
}
impl Stroke {
    // Resolve the hit and both guards on input. Time the visible reaction to the blade.
    pub fn contact(self) -> f32 {
        match self {
            Self::Slam => 0.1,
            Self::Cleave | Self::Whirl => 0.083,
            Self::Lunge | Self::Shoot => 0.,
            _ => 0.066,
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub enum Effect {
    Burst,
    Contact(Stroke),
    Ring,
    Smoke,
    Arc,
    Sweep,
    Dash,
    Pulse,
    Break,
    Heal,
    Damage(u32),
    Parry,
    Chain,
    Shatter,
    Nova,
    Blink,
    FlameJet,
    Splinters,
    Revive,
    Mason,
    Gore,
    Breath(u32),
    Launch,
    Skid,
    Crater,
    Explosion,
    Splash,
    Timber,
    Fracture,
    Cut(Stroke),
    Spray,
}
#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Fx {
    pub p: Vec2,
    pub end: Vec2,
    pub height: f32,
    pub radius: f32,
    pub tint: Tint,
    pub effect: Effect,
    pub age: f32,
    pub life: f32,
}
impl Fx {
    pub fn new(effect: Effect, p: Vec2, tint: Tint, radius: f32, life: f32) -> Self {
        Self {
            effect,
            p,
            end: p,
            height: 0.,
            radius,
            tint,
            life,
            age: 0.,
        }
    }
    pub fn to(mut self, end: Vec2) -> Self {
        self.end = end;
        self
    }
    pub fn raised(mut self, height: f32) -> Self {
        self.height = height;
        self
    }
    pub fn after(mut self, delay: f32) -> Self {
        self.age = -delay;
        self
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Shot {
    Enemy(Strike, f32, Option<Site>),
    Oil,
    Storm,
    Glass(f32),
    Pitch(u8),
    Arrow(f32, bool),
    Bolt(Item, f32),
    Echo(f32),
    Bomb(f32),
    Fireball(f32),
}
#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Missile {
    pub from: Vec2,
    pub target: Vec2,
    pub t: f32,
    pub duration: f32,
    pub shot: Shot,
    pub y0: f32,
    pub y1: f32,
    pub rise: f32,
    pub stop: f32,
    rune: Option<Item>,
    pub owner: KeeperId,
}
impl Missile {
    pub fn p(self) -> Vec2 {
        self.from.lerp(self.target, self.t)
    }
    pub fn at(self, t: f32) -> Vec3 {
        ground(
            self.from.lerp(self.target, t),
            self.y0.lerp(self.y1, t) + 4. * self.rise * t * (1. - t),
        )
    }
    pub fn landing(self) -> Vec3 {
        self.at(self.stop)
    }
    pub fn lob(self) -> bool {
        !matches!(
            self.shot,
            Shot::Arrow(..)
                | Shot::Bolt(..)
                | Shot::Fireball(_)
                | Shot::Enemy(Strike::Arrow | Strike::Thorns, ..)
                | Shot::Echo(_)
        )
    }
}

#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Tether {
    pub owner: KeeperId,
    pub enemy: Option<u32>,
    pub tip: Vec3,
    pub age: f32,
    distance: f32,
}

#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Shaft {
    pub tip: Vec3,
    pub axis: Vec3,
    pub age: f32,
    pub hostile: bool,
}

#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Fallen {
    pub id: u32,
    pub family: Family,
    pub alt: bool,
    pub p: Vec2,
    pub face: Vec2,
    pub scale: f32,
    pub height: f32,
    pub impulse: Vec2,
    pub age: f32,
}

#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Drop {
    pub id: u32,
    pub p: Vec2,
    pub gold: u32,
    pub salvage: u32,
    pub item: Option<Item>,
    pub age: f32,
}

#[derive(Serialize, Deserialize)]
pub struct Hero {
    pub p: Vec2,
    pub face: Vec2,
    pub walk: Vec2,
    pub velocity: Vec2,
    pub brake: f32,
    pub brake_dir: Vec2,
    pub hp: f32,
    pub mana: f32,
    pub stamina: f32,
    pub stride: f32,
    pub swing: f32,
    pub stroke: Stroke,
    pub casting: f32,
    pub guard: bool,
    pub perfect: f32,
    pub parry_cd: f32,
    pub riposte: f32,
    pub weapon_cd: f32,
    pub spells: [f32; 12],
    pub belt: [f32; 5],
    pub charge: f32,
    pub charge_end: Vec2,
    pub vault: f32,
    pub vault_cd: f32,
    pub second_jump: bool,
    pub diving: bool,
    #[serde(skip)]
    attack_at_takeoff: bool,
    pub touchdown: f32,
    pub slam: f32,
    pub arc_base: f32,
    pub fire_cd: f32,
    pub beam: f32,
    pub beam_end: Vec3,
    #[serde(skip)]
    beam_anchored: bool,
    pub beam_cd: f32,
    pub beam_heat: f32,
    pub landing: Vec2,
    pub brace: f32,
    pub taunt: f32,
    pub helping: Option<Site>,
    pub work: f32,
    pub revive: f32,
    pub reviving: Option<KeeperId>,
    pub down: bool,
    pub dash: f32,
    pub dash_cd: f32,
    pub dash_dir: Vec2,
    pub hurt: f32,
    hp_before_contact: Option<f32>,
    pub invulnerable: f32,
    pub silenced: bool,
    pub slowed: bool,
    pub combo: u32,
    pub combo_left: f32,
    foot: f32,
}
impl Hero {
    pub fn visible_hp(&self) -> f32 {
        self.hp_before_contact.unwrap_or(self.hp)
    }

    pub fn recoil(&self) -> f32 {
        if self.hp_before_contact.is_some() {
            0.
        } else {
            self.hurt
        }
    }

    pub fn collapsed(&self) -> bool {
        self.down && self.hp_before_contact.is_none()
    }

    pub fn new(kit: &Kit) -> Self {
        Self {
            p: START,
            face: Vec2::Y,
            walk: Vec2::ZERO,
            velocity: Vec2::ZERO,
            brake: 0.,
            brake_dir: Vec2::ZERO,
            hp: kit.max_hp(),
            mana: kit.max_mana(),
            stamina: 100.,
            stride: 0.,
            swing: 0.,
            stroke: Stroke::Slash,
            casting: 0.,
            guard: false,
            perfect: 0.,
            parry_cd: 0.,
            riposte: 0.,
            weapon_cd: 0.,
            spells: [0.; 12],
            belt: [0.; 5],
            charge: 0.,
            charge_end: START,
            vault: 0.,
            vault_cd: 0.,
            second_jump: false,
            diving: false,
            attack_at_takeoff: false,
            touchdown: 0.,
            slam: 0.,
            arc_base: 0.,
            fire_cd: 0.,
            beam: 0.,
            beam_end: Vec3::ZERO,
            beam_anchored: false,
            beam_cd: 0.,
            beam_heat: 0.,
            landing: START,
            brace: 0.,
            taunt: 0.,
            helping: None,
            work: 0.,
            revive: 0.,
            reviving: None,
            down: false,
            dash: 0.,
            dash_cd: 0.,
            dash_dir: Vec2::ZERO,
            hurt: 0.,
            hp_before_contact: None,
            invulnerable: 0.,
            silenced: false,
            slowed: false,
            combo: 0,
            combo_left: 0.,
            foot: 0.,
        }
    }
}

#[derive(Resource, Serialize, Deserialize)]
pub struct Game {
    #[serde(skip)]
    pub valley: Valley,
    pub kit: Kit,
    pub hero: Hero,
    pub partners: Vec<Partner>,
    pub player: KeeperId,
    pub fort: Fort,
    pub gate: f32,
    pub phase: Phase,
    pub hastening: bool,
    pub time: f32,
    pub elapsed: f32,
    pub wave: u32,
    pub cleared: u32,
    pub roster: Vec<Arrival>,
    pub incoming: usize,
    pub lanes: Vec<usize>,
    #[serde(skip)]
    pub routes: [Vec<Vec2>; 4],
    pub enemies: Vec<Enemy>,
    pub fallen: Vec<Fallen>,
    #[serde(skip)]
    blows: Vec<destruction::Blow>,
    pub missiles: Vec<Missile>,
    pub tethers: Vec<Tether>,
    pub shafts: Vec<Shaft>,
    pub loot: Vec<Drop>,
    pub fields: Vec<Field>,
    pub fx: Vec<Fx>,
    #[serde(skip)]
    pub sounds: Vec<(&'static str, f32)>,
    #[serde(skip)]
    pub remote_sounds: [Vec<(&'static str, f32)>; MAX_PLAYERS - 1],
    pub notice: String,
    pub notice_left: f32,
    pub kills: u32,
    pub gate_flash: f32,
    pub last_raider: String,
    pub shake: f32,
    pub rewind: f32,
    #[serde(skip)]
    dice: Dice,
    id: u32,
    grove_tick: f32,
}

pub fn decrease(t: &mut f32, dt: f32) {
    *t = (*t - dt).max(0.);
}

// Keep delayed reactions on the same tick even when their timers differ by a rounding error.
fn advance_age(age: &mut f32, dt: f32) {
    *age += dt;
    if (-f32::EPSILON..0.).contains(age) {
        *age = 0.;
    }
}

impl Game {
    pub fn new(seed: u64, calling: Calling, patron: Patron) -> Self {
        let valley = Valley::new(seed);
        let routes = std::array::from_fn(|i| valley.approach(i));
        let fort = Fort::new(&valley);
        let kit = Kit::new(calling, patron);
        let hero = Hero::new(&kit);
        let mut game = Self {
            valley,
            kit,
            hero,
            partners: vec![],
            player: 0,
            fort,
            gate: MAX_GATE,
            phase: Phase::Prepare,
            hastening: false,
            time: 0.,
            elapsed: 0.,
            wave: 1,
            cleared: 0,
            roster: vec![],
            incoming: 0,
            enemies: vec![],
            fallen: vec![],
            blows: vec![],
            lanes: vec![],
            routes,
            missiles: vec![],
            tethers: vec![],
            shafts: vec![],
            loot: vec![],
            fields: vec![],
            fx: vec![],
            sounds: vec![],
            remote_sounds: default(),
            notice: String::new(),
            notice_left: 0.,
            kills: 0,
            gate_flash: 0.,
            last_raider: String::new(),
            shake: 0.,
            rewind: 0.,
            dice: Dice(seed ^ 0x36fa),
            id: 0,
            grove_tick: 0.,
        };
        game.next_wave();
        game
    }
    fn next_wave(&mut self) {
        self.roster = muster(self.valley.seed, self.wave);
        let base = self.roster.len();
        for i in 0..self.partners.len() {
            let extras: Vec<_> = self.roster[..base]
                .iter()
                .copied()
                .filter(|a| !a.boss)
                .step_by(2)
                .take(base.div_ceil(2) / (i + 1))
                .map(|mut a| {
                    a.at += 0.51 * (i + 1) as f32;
                    a
                })
                .collect();
            self.roster.extend(extras);
        }
        self.roster.sort_by(|a, b| a.at.total_cmp(&b.at));
        self.incoming = 0;
        self.lanes.clear();
        for a in &self.roster {
            if !self.lanes.contains(&a.road) {
                self.lanes.push(a.road);
            }
        }
    }
    pub fn id(&mut self) -> u32 {
        self.id += 1;
        self.id
    }
    pub fn say(&mut self, text: impl Into<String>) {
        self.notice = text.into();
        self.notice_left = 2.35;
    }
    pub fn sound(&mut self, name: &'static str) {
        self.sounds.push((name, 1.));
        for id in 1..=self.partners.len() {
            self.sound_for(id, name, 1.);
        }
    }
    fn sound_for(&mut self, id: KeeperId, name: &'static str, volume: f32) {
        let cues = if id == 0 {
            &mut self.sounds
        } else {
            &mut self.remote_sounds[id - 1]
        };
        if id == 0 || cues.len() < 64 {
            cues.push((name, volume));
        }
    }
    pub fn nearby(&mut self, p: Vec2, name: &'static str) {
        for id in 0..=self.partners.len() {
            let vol = (1. - self.keeper(id).unwrap().p.distance(p) / 27.).clamp(0., 1.);
            if vol > 0.05 {
                self.sound_for(id, name, vol);
            }
        }
    }
    pub fn voice(&self) -> (&'static str, &'static str, f32) {
        VOICES[(self.wave as usize - 1) % 3]
    }
    pub fn on_road(&self, lane: usize) -> usize {
        self.roster[self.incoming..]
            .iter()
            .filter(|a| a.road == lane)
            .count()
            + self.enemies.iter().filter(|e| e.road == lane).count()
    }
    pub fn phase(&mut self, phase: Phase) {
        self.phase = phase;
        self.elapsed = 0.;
    }
    pub fn quiet_approach(&self) -> bool {
        let safe = |h: &Hero| {
            h.hp > 0.
                && h.hurt == 0.
                && h.dash == 0.
                && h.vault == 0.
                && h.beam == 0.
                && h.velocity.length_squared() < 0.01
                && h.charge == 0.
                && self.enemies.iter().all(|e| e.p.distance(h.p) > 23.)
                && self
                    .fields
                    .iter()
                    .all(|f| f.p.distance(h.p) > f.radius + 1.)
        };
        self.phase == Phase::Siege
            && !self.enemies.is_empty()
            && safe(&self.hero)
            && self.partners.iter().all(|a| safe(&a.hero))
            && self.missiles.is_empty()
            && self
                .enemies
                .iter()
                .all(|e| e.p.distance(wall(e.road)) > 23. && e.windup.is_none())
    }
    pub fn ring(&mut self) {
        if self.phase != Phase::Prepare {
            return;
        }
        self.phase(Phase::Omen);
        self.notice_left = 0.;
        self.sound("bell");
        self.sound(self.voice().0);
        self.fx
            .push(Fx::new(Effect::Ring, self.hero.p, Tint::Gold, 14., 1.3));
    }
    pub fn recall(&mut self) {
        if self.hero.hp <= 0. {
            return;
        }
        if self.phase != Phase::Prepare {
            self.say("Recall is safe between waves");
            return;
        }
        self.hero.p = Self::spawn_point(self.player);
        self.hero.stop_motion();
        self.hero.charge = 0.;
        self.hero.dash = 0.;
        self.rewind = 0.55;
        self.fx
            .push(Fx::new(Effect::Pulse, START, Tint::Frost, 4., 0.7));
        self.sound("rune");
    }
    pub fn assistance(&self) -> Option<Assistance> {
        if self.hero.hp <= 0. || self.hero.vault > 0. {
            return None;
        }
        if let Some(id) = self.revive_target() {
            return Some(Assistance::Revive(id));
        }
        self.repair_site().map(Assistance::Repair)
    }
    pub fn closest(&self) -> Option<Interaction> {
        if self.hero.hp <= 0. || self.hero.vault > 0. || self.can_revive() {
            return None;
        }
        let p = self.hero.p;
        let mut options = Vec::new();
        if self.phase == Phase::Prepare {
            if p.distance(SHOP) <= 3.75 {
                options.push((p.distance(SHOP) - 0.8, Interaction::Shop));
            }
            for &b in &self.valley.bells {
                if p.distance(b) <= 3.25 {
                    options.push((p.distance(b), Interaction::Bell));
                }
            }
        }
        for (i, c) in self.valley.chests.iter().enumerate() {
            if c.full && p.distance(c.p) <= 2.65 {
                options.push((p.distance(c.p), Interaction::Chest(i)));
            }
        }
        for (i, pot) in self.valley.pots.iter().enumerate() {
            if pot.full && p.distance(pot.p) <= 1.95 {
                options.push((p.distance(pot.p) + 1., Interaction::Pot(i)));
            }
        }
        options
            .into_iter()
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|x| x.1)
    }
    pub fn interact(&mut self, action: Interaction) {
        match action {
            Interaction::Bell => self.ring(),
            Interaction::Shop => (),
            Interaction::Pot(i) => self.smash_pot(i),
            Interaction::Chest(i) => {
                let c = &mut self.valley.chests[i];
                if !c.full {
                    return;
                }
                c.full = false;
                let p = c.p;
                let mut rng = Dice(c.roll);
                let gold = 9 + rng.pick(11) as u32;
                let item = if i != 0 && rng.pick(4) == 0 {
                    Item::GEAR[rng.pick(Item::GEAR.len())]
                } else {
                    Item::SUPPLIES[rng.pick(Item::SUPPLIES.len())]
                };
                let salvage = 1 + rng.pick(3) as u32;
                self.collect(Drop {
                    p,
                    gold,
                    item: Some(item),
                    salvage,
                    age: 0.,
                    id: 0,
                });
                self.sound("chest");
                self.fx
                    .push(Fx::new(Effect::Burst, p, Tint::Gold, 2.3, 0.75));
            }
        }
    }
    fn smash_pot(&mut self, i: usize) {
        let pot = &mut self.valley.pots[i];
        if !pot.full {
            return;
        }
        pot.full = false;
        let mut dice = Dice(pot.roll);
        let p = pot.p;
        let id = self.id();
        self.loot.push(Drop {
            p,
            id,
            age: 0.,
            gold: 1 + dice.pick(5) as u32,
            salvage: 0,
            item: (dice.pick(4) == 0).then(|| Item::SUPPLIES[dice.pick(Item::SUPPLIES.len())]),
        });
        self.fx
            .push(Fx::new(Effect::Break, p, Tint::Flame, 1., 0.55));
        self.nearby(p, "pot");
    }
    fn collect(&mut self, drop: Drop) {
        self.show_drop(drop);
        self.other(|g| g.show_drop(drop));
        self.store(drop);
        self.sound("coin");
    }
    fn show_drop(&mut self, drop: Drop) {
        if let Some(item) = drop.item {
            let repeated = self.kit.owns(item);
            let parts = drop.salvage + repeated as u32;
            let extra = if parts > 0 {
                format!("   ·   +{parts} salvage")
            } else {
                String::new()
            };
            let name = if repeated {
                "Spare gear scrapped"
            } else {
                item.name()
            };
            self.say(format!("{}   ·   +{} gold{}", name, drop.gold, extra));
        }
        self.fx.push(Fx::new(
            Effect::Damage(drop.gold),
            self.hero.p + Vec2::X * 0.6,
            Tint::Gold,
            1.,
            0.78,
        ));
    }
    fn store(&mut self, drop: Drop) {
        let award = |kit: &mut Kit| {
            kit.gold += drop.gold;
            kit.salvage += drop.salvage;
            if let Some(item) = drop.item {
                kit.grant(item);
            }
        };
        award(&mut self.kit);
        for other in &mut self.partners {
            award(&mut other.kit);
        }
    }
    fn harvest(&mut self, dt: f32) {
        for i in (0..self.loot.len()).rev() {
            let l = &mut self.loot[i];
            advance_age(&mut l.age, dt);
            let mut d = self.hero.p - l.p;
            let mut alive = self.hero.hp > 0.;
            for a in &self.partners {
                if a.hero.hp > 0. && (!alive || a.hero.p.distance(l.p) < d.length()) {
                    d = a.hero.p - l.p;
                    alive = true;
                }
            }
            if l.age >= 0.25 && d.length() < 3.5 {
                l.p += d.normalize_or_zero() * dt * 10.;
                if d.length() < 0.62 {
                    let drop = self.loot.swap_remove(i);
                    self.collect(drop);
                }
            }
        }
    }
    fn recover(&mut self) {
        if self.hero.hp <= 0. {
            self.raise();
        }
        self.hero.invulnerable = 3.;
        self.hero.hp = (self.hero.hp + 40.).min(self.kit.max_hp());
        self.hero.mana = self.kit.max_mana();
        self.hero.spells = [0.; 12];
        self.hero.fire_cd = 0.;
        self.hero.beam_cd = 0.;
        self.hero.belt = [0.; 5];
        if self.kit.ranks.iter().any(|&r| r < 3) {
            self.kit.points =
                (self.kit.points + 1).min(self.kit.ranks.iter().map(|r| 3 - *r as u32).sum());
        }
        if self.kit.rank(Skill::Alchemy) == 3 {
            self.kit.grant(Item::Oil);
        }
    }
    fn restore(&mut self) {
        self.phase(Phase::Restore);
        self.sound("restore");
        self.cleared = self.wave;
        self.missiles.clear();
        self.tethers.clear();
        self.fields.retain(|f| f.zone == Zone::Fire);
        self.recover();
        self.other(Self::recover);
        self.fort.smashed.fill(false);
        for chest in &mut self.valley.chests {
            if !chest.full {
                chest.full = true;
                chest.roll = self.dice.next();
            }
        }
        let tally = |k: &Kit| (k.gold, k.pieces.len(), k.salvage);
        let before = tally(&self.kit);
        let partners: Vec<_> = self
            .partners
            .iter()
            .map(|a| (a.id, tally(&a.kit)))
            .collect();
        while let Some(drop) = self.loot.pop() {
            self.store(drop);
        }
        let reward = 12 + self.wave.min(24);
        self.kit.gold += reward;
        for a in &mut self.partners {
            a.kit.gold += reward;
        }
        self.show_rewards(before);
        for (id, earned) in partners {
            self.as_keeper(id, |g| g.show_rewards(earned));
        }
        self.fx
            .push(Fx::new(Effect::Ring, GATE, Tint::Gold, 42., 2.5));
    }
    fn show_rewards(&mut self, (before, gear, salvage): (u32, usize, u32)) {
        let mut summary = format!("+{} gold", self.kit.gold - before);
        if self.kit.salvage > salvage {
            summary.push_str(&format!("   ·   +{} salvage", self.kit.salvage - salvage));
        }
        let found = &self.kit.pieces[gear..];
        if let Some(first) = found
            .iter()
            .find(|p| Item::SPECIALS.contains(&p.item))
            .or_else(|| found.first())
        {
            summary.push_str(&format!("   ·   {}", first.item.name()));
            if found.len() > 1 {
                summary.push_str(&format!(" and {} more", found.len() - 1));
            }
            summary.push_str("   ·   Tab");
        }
        self.say(summary);
        self.fx
            .push(Fx::new(Effect::Pulse, self.hero.p, Tint::Frost, 26., 1.95));
    }
    #[cfg(test)]
    fn advance_frame(&mut self, dt: f32, mut input: Control, hasten: bool) -> bool {
        input.hasten = hasten;
        self.advance_pair(dt, input, default());
        self.hastening
    }
    #[cfg(test)]
    fn step(&mut self, dt: f32, input: Control) {
        let mut controls = [Control::default(); MAX_PLAYERS];
        controls[self.player] = input;
        self.tick(dt, &controls);
    }
    pub fn effects(&self) -> impl DoubleEndedIterator<Item = &Fx> {
        self.fx.iter().filter(|f| f.age >= 0.)
    }
    fn tick(&mut self, dt: f32, controls: &[Control; MAX_PLAYERS]) {
        if self.phase == Phase::Fallen {
            return;
        }
        self.time += dt;
        self.elapsed += dt;
        self.fort.age(dt);
        for a in &mut self.partners {
            decrease(&mut a.notice_left, dt);
            decrease(&mut a.rewind, dt);
        }
        for t in [
            &mut self.notice_left,
            &mut self.gate_flash,
            &mut self.shake,
            &mut self.rewind,
        ] {
            decrease(t, dt);
        }
        for i in 0..self.fallen.len() {
            let body = &mut self.fallen[i];
            let waiting = body.age < 0.;
            advance_age(&mut body.age, dt);
            if waiting && body.age >= 0. {
                let p = body.p;
                self.nearby(p, "kill");
            }
        }
        self.fallen.retain(|body| body.age < 7.);
        for e in &mut self.enemies {
            decrease(&mut e.flash, dt);
        }
        let mut contact = None;
        self.fx.retain_mut(|f| {
            let waiting = f.age < 0.;
            advance_age(&mut f.age, dt);
            if let Effect::Contact(stroke) = f.effect
                && waiting
                && f.age >= 0.
            {
                contact = Some((f.p, stroke));
            }
            f.age < f.life
        });
        if let Some((p, stroke)) = contact {
            self.nearby(p, "split");
            let kick = if stroke == Stroke::Slam { 0.116 } else { 0.054 };
            self.shake = self.shake.max(kick);
        }
        self.resolve_blows(dt);
        if self.phase == Phase::Omen && self.elapsed > self.voice().2 {
            self.phase(Phase::Siege);
            self.sound("shatter");
            self.shake = 0.28;
            for &i in &self.lanes {
                self.fx.push(Fx::new(
                    Effect::Break,
                    self.valley.breaches[i],
                    Tint::Frost,
                    13.,
                    1.6,
                ));
            }
        }
        if self.phase == Phase::Restore && self.elapsed >= 1.95 {
            self.wave += 1;
            self.phase(Phase::Prepare);
            self.next_wave();
        }
        if self.phase == Phase::Siege {
            while self.incoming < self.roster.len() && self.elapsed >= self.roster[self.incoming].at
            {
                let a = self.roster[self.incoming];
                let enemy = Enemy::spawn(self.id(), &self.valley, self.wave, a);
                if enemy.boss {
                    self.say(format!("{} approaches", enemy.name()));
                    self.sound("roar");
                }
                self.enemies.push(enemy);
                self.incoming += 1;
            }
        }
        self.environment(dt);
        // Resolve guards and dodges before any keeper can strike.
        let mut can_act = [false; MAX_PLAYERS];
        for (id, allowed) in can_act.iter_mut().enumerate().take(self.partners.len() + 1) {
            self.as_keeper(id, |g| *allowed = g.move_keeper(dt, controls[id]));
        }
        for (id, allowed) in can_act.into_iter().enumerate() {
            if allowed {
                self.as_keeper(id, |g| g.actions(dt, controls[id]));
            }
        }
        self.projectiles(dt);
        self.invaders(dt);
        self.harvest(dt);
        self.reap();
        self.check_down();
        self.other(Self::check_down);
        if self.everyone_down() || self.gate <= 0. {
            self.phase(Phase::Fallen);
            self.sound("defeat");
        } else if self.phase == Phase::Siege
            && self.incoming == self.roster.len()
            && self.enemies.is_empty()
            && self.blows.is_empty()
            && self.fallen.iter().all(|body| body.age >= 0.)
        {
            self.restore();
        }
        // Expire old particles before another dense volley fills the next LAN frame.
        if self.fx.len() > 768 {
            self.fx.drain(..self.fx.len() - 768);
        }
    }
    fn reap(&mut self) {
        for i in (0..self.enemies.len()).rev() {
            if self.enemies[i].hp > 0. {
                continue;
            }
            let e = self.enemies.swap_remove(i);
            let delay = e.reaction_delay();
            let height = e.elevation(&self.valley);
            if self.fallen.len() == 24 {
                self.fallen.remove(0);
            }
            self.fallen.push(Fallen {
                id: e.id,
                family: e.family,
                alt: e.alt,
                p: e.p,
                face: e.face,
                scale: e.scale(),
                height,
                impulse: e.impulse,
                age: -delay,
            });
            self.kills += 1;
            if delay == 0. {
                self.nearby(e.p, "kill");
            }
            self.fx.push(
                Fx::new(
                    Effect::Gore,
                    e.p,
                    match e.family {
                        Family::Ghost => Tint::Magic,
                        Family::Skeleton => Tint::White,
                        Family::Spider | Family::Scorpion => Tint::Toxic,
                        _ => Tint::Blood,
                    },
                    1.45 + e.radius(),
                    14.,
                )
                .to(e.p + e.impulse.normalize_or(-e.face))
                .raised(height)
                .after(delay),
            );
            self.fx.push(
                Fx::new(
                    Effect::Break,
                    e.p,
                    if e.family.flies() {
                        Tint::Magic
                    } else {
                        Tint::Dark
                    },
                    e.radius() + 0.8,
                    0.6,
                )
                .after(delay),
            );
            let item = if e.boss {
                Some(Item::SPECIALS[self.dice.pick(4)])
            } else if self.dice.pick(10) == 0 {
                Some(Item::GEAR[self.dice.pick(Item::GEAR.len())])
            } else if self.dice.pick(6) == 0 {
                Some(Item::SUPPLIES[self.dice.pick(Item::SUPPLIES.len())])
            } else {
                None
            };
            let id = self.id();
            self.loot.push(Drop {
                id,
                p: e.p,
                gold: if e.boss {
                    28
                } else {
                    2 + self.dice.pick(5) as u32
                },
                salvage: if e.boss { 5 } else { 1 },
                item,
                age: -delay,
            });
            if self.kit.patron == Patron::Ferry {
                self.hero.mana = (self.hero.mana + 7.).min(self.kit.max_mana());
            }
            for a in &mut self.partners {
                if a.kit.patron == Patron::Ferry {
                    a.hero.mana = (a.hero.mana + 7.).min(a.kit.max_mana());
                }
            }
            if e.alt {
                match e.family {
                    Family::Zombie => self.field(Zone::Poison, e.p, 2.65, 4.2),
                    Family::Spider => {
                        for j in 0..2 {
                            let p = self.valley.advance(e.p, Vec2::X * (j as f32 * 1.8 - 0.9));
                            let id = self.id();
                            let mut child = Enemy::spawn(
                                id,
                                &self.valley,
                                self.wave,
                                Arrival {
                                    family: Family::Spider,
                                    road: e.road,
                                    boss: false,
                                    alt: false,
                                    at: 0.,
                                },
                            );
                            child.p = p;
                            child.hp = 18.;
                            child.max_hp = child.hp;
                            child.stun = 0.7;
                            self.enemies.push(child);
                        }
                    }
                    _ => (),
                }
            }
        }
    }
}
