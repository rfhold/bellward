use crate::{
    game::Site,
    valley::{Dice, Valley},
};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Family {
    Goblin,
    Zombie,
    Skeleton,
    Demon,
    Dragon,
    Vampire,
    Ghost,
    Troll,
    Serpent,
    Spider,
    Scorpion,
    Wyvern,
}
use Family::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Strike {
    Slash,
    Smash,
    Arrow,
    Rush,
    Web,
    Venom,
    Burn,
    Frost,
    Drain,
    Hex,
    Thorns,
    Sting,
    Quake,
    Pounce,
}
impl Strike {
    pub fn windup(self) -> f32 {
        match self {
            Self::Slash => 0.56,
            Self::Drain => 0.67,
            Self::Smash => 1.48,
            Self::Burn | Self::Frost => 1.55,
            Self::Rush | Self::Sting => 1.03,
            Self::Quake => 1.6,
            Self::Pounce => 0.85,
            _ => 0.94,
        }
    }
    pub fn reach(self) -> f32 {
        match self {
            Self::Slash | Self::Drain => 2.15,
            Self::Smash => 3.9,
            Self::Sting => 4.1,
            Self::Rush => 8.,
            Self::Quake => 10.,
            Self::Pounce => 8.5,
            Self::Burn | Self::Frost => 11.,
            _ => 12.,
        }
    }
    pub fn radius(self) -> f32 {
        match self {
            Self::Slash | Self::Drain => 1.35,
            Self::Smash => 3.15,
            Self::Rush => 1.15,
            Self::Arrow | Self::Thorns => 0.55,
            Self::Sting => 1.8,
            Self::Pounce => 2.45,
            Self::Quake => 4.6,
            Self::Burn | Self::Frost => 2.65,
            _ => 2.2,
        }
    }
}
impl Family {
    pub const ALL: [Self; 12] = [
        Goblin, Zombie, Skeleton, Demon, Dragon, Vampire, Ghost, Troll, Serpent, Spider, Scorpion,
        Wyvern,
    ];
    pub fn model(self, alt: bool) -> &'static str {
        [
            ["goblin", "sapper"],
            ["zombie", "plague"],
            ["skeleton", "pikeman"],
            ["demon", "cinder"],
            ["dragon", "frost"],
            ["vampire", "countess"],
            ["ghost", "thief"],
            ["troll", "stoneback"],
            ["serpent", "adder"],
            ["spider", "brood"],
            ["scorpion", "sandstalker"],
            ["wyvern", "barbtail"],
        ][self as usize][alt as usize]
    }
    pub fn name(self, alt: bool) -> &'static str {
        [
            ["Goblin", "Gate sapper"],
            ["Zombie", "Plague bearer"],
            ["Bone archer", "Pikeman"],
            ["Horned demon", "Cinder fiend"],
            ["Fire dragon", "Frost elder"],
            ["Vampire", "Blood countess"],
            ["Ghost", "Bell thief"],
            ["Troll", "Stoneback"],
            ["Serpent", "Spitting adder"],
            ["Spider", "Brood mother"],
            ["Scorpion", "Sandstalker"],
            ["Wyvern", "Barbtail"],
        ][self as usize][alt as usize]
    }
    fn stats(self) -> (f32, f32, f32) {
        // Health, speed, damage.
        match self {
            Goblin => (42., 4.4, 10.),
            Zombie => (76., 2.85, 14.),
            Skeleton => (47., 3.55, 12.),
            Demon => (133., 3.76, 20.),
            Dragon => (330., 3.5, 30.),
            Vampire => (98., 4.8, 16.),
            Ghost => (64., 4.6, 13.),
            Troll => (185., 2.8, 30.),
            Serpent => (65., 4.5, 14.),
            Spider => (46., 4.3, 10.),
            Scorpion => (92., 3.7, 17.),
            Wyvern => (142., 5.05, 20.),
        }
    }
    pub fn radius(self) -> f32 {
        match self {
            Troll | Wyvern => 0.88,
            Dragon => 1.25,
            Demon | Scorpion => 0.7,
            _ => 0.46,
        }
    }
    pub fn flies(self) -> bool {
        matches!(self, Dragon | Wyvern | Ghost)
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Arrival {
    pub at: f32,
    pub road: usize,
    pub family: Family,
    pub alt: bool,
    pub boss: bool,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Windup {
    pub strike: Strike,
    pub target: Vec2,
    pub left: f32,
    pub site: Option<Site>,
}

#[derive(Serialize, Deserialize)]
pub struct Enemy {
    pub id: u32,
    pub impulse: Vec2,
    #[serde(skip)]
    pub knockback: Vec2,
    pub throw: f32,
    pub road: usize,
    pub family: Family,
    pub alt: bool,
    pub boss: bool,
    pub p: Vec2,
    pub face: Vec2,
    pub hp: f32,
    pub max_hp: f32,
    pub speed: f32,
    pub damage: f32,
    pub stride: f32,
    pub moving: bool,
    pub windup: Option<Windup>,
    pub cooldown: f32,
    pub stun: f32,
    pub slow: f32,
    pub root: f32,
    pub flash: f32,
    pub swing: f32,
    pub hits: u32,
    pub stuck: f32,
    pub climb: f32,
    pub leap: f32,
    pub jump_from: Vec2,
    #[serde(skip)]
    pub path: Vec<Vec2>,
    #[serde(skip)]
    pub path_epoch: u32,
    #[serde(skip)]
    pub raid: Option<usize>,
    #[serde(skip)]
    pub plundered: bool,
}
impl Enemy {
    pub const REACTION: f32 = 0.19;
    pub const THROW_TIME: f32 = 0.23;

    pub fn lift(&self) -> f32 {
        let t = self.throw / Self::THROW_TIME;
        t * (1. - t) * if self.boss { 0.54 } else { 1.52 }
    }

    pub fn reaction_delay(&self) -> f32 {
        (self.flash - Self::REACTION).max(0.)
    }

    pub fn recoil(&self) -> f32 {
        let t = (Self::REACTION - self.flash) / Self::REACTION;
        (t * 6.).clamp(0., 1.) * (1. - t * t).max(0.)
    }

    pub fn spawn(id: u32, valley: &Valley, wave: u32, a: Arrival) -> Self {
        let (hp, speed, damage) = a.family.stats();
        let hp = hp
            * if a.alt { 1.28 } else { 1. }
            * if a.boss { 2.2 } else { 1. }
            * (1. + (wave - 1) as f32 * 0.047);
        let p = valley.breaches[a.road];
        Self {
            id,
            impulse: Vec2::ZERO,
            knockback: Vec2::ZERO,
            throw: 0.,
            road: a.road,
            family: a.family,
            alt: a.alt,
            boss: a.boss,
            p,
            face: -p.normalize_or_zero(),
            hp,
            max_hp: hp,
            speed: speed * (1.17 + (wave - 1).min(24) as f32 * 0.012),
            damage: damage * (1. + (wave - 1) as f32 * 0.028) * if a.boss { 1.32 } else { 1. },
            stride: 0.,
            moving: false,
            windup: None,
            cooldown: 0.4,
            stun: 0.,
            slow: 0.,
            root: 0.,
            flash: 0.,
            swing: 0.,
            hits: 0,
            stuck: 0.,
            climb: 0.,
            leap: 0.,
            jump_from: p,
            path: Vec::new(),
            path_epoch: 0,
            raid: None,
            plundered: false,
        }
    }
    pub fn name(&self) -> &'static str {
        if self.boss {
            match self.family {
                Troll => "The Drowned Reeve",
                Dragon if self.alt => "Veyra, the Last Frost",
                Dragon => "Orren, the Ash King",
                Vampire => "Lady of Thorns",
                _ => "Warden of the Hollow",
            }
        } else {
            self.family.name(self.alt)
        }
    }
    pub fn scale(&self) -> f32 {
        if self.boss {
            1.34
        } else if self.alt {
            1.13
        } else {
            1.
        }
    }
    pub fn radius(&self) -> f32 {
        self.family.radius() * self.scale()
    }
    pub fn rush_reach(&self) -> f32 {
        self.radius() + 0.94
    }
    pub fn attack(&self) -> Strike {
        use Strike::*;
        match (self.family, self.alt) {
            (Troll, _) if (self.boss || self.alt) && self.hits.is_multiple_of(3) => Quake,
            (Goblin, true) | (Troll, _) => Smash,
            (Skeleton, false) => Arrow,
            (Skeleton, true) => Sting,
            (Demon, true) | (Dragon, false) => Burn,
            (Dragon, true) => Frost,
            (Vampire, true) if self.hits.is_multiple_of(3) => Rush,
            (Vampire, _) => Drain,
            (Ghost, true) => Hex,
            (Serpent, true) | (Zombie, true) => Venom,
            (Spider, _) if self.hits.is_multiple_of(2) => Web,
            (Spider, _) => Pounce,
            (Scorpion, false) => Sting,
            (Wyvern, true) => Thorns,
            (Serpent | Demon | Scorpion | Wyvern, _) => Rush,
            _ => Slash,
        }
    }
    pub fn interrupt(&mut self, time: f32) {
        if self.boss && self.windup.is_some() && time < 1. {
            return;
        }
        self.windup = None;
        self.stun = self.stun.max(if self.boss { time * 0.5 } else { time });
    }
}

pub fn wave_name(wave: u32) -> &'static str {
    match wave {
        1 => "The mill road",
        2 => "A spark in the ford",
        3 => "Silk and shadow",
        4 => "Two bells",
        5 => "The drowned reeve",
        6 => "Sands of the pass",
        7 => "The unquiet dead",
        8 => "Ash on the wind",
        9 => "The long dark",
        10 => "The last light",
        _ => "The endless watch",
    }
}

pub fn muster(seed: u64, wave: u32) -> Vec<Arrival> {
    let mut rng = Dice(seed ^ (wave as u64).wrapping_mul(0x91901));
    let mut roster = Vec::new();
    let mut send = |road, at, family, alt, boss| {
        roster.push(Arrival {
            road,
            at,
            family,
            alt,
            boss,
        })
    };
    let mut group = |road, at: f32, spacing, foes: &[(Family, bool)]| {
        for (i, &(family, alt)) in foes.iter().enumerate() {
            send(road, at + i as f32 * spacing, family, alt, false);
        }
    };
    match wave {
        1 => group(0, 0., 1.35, &[(Goblin, false); 7]),
        2 => group(
            1,
            0.,
            1.15,
            &[
                (Zombie, false),
                (Zombie, false),
                (Skeleton, false),
                (Zombie, false),
                (Skeleton, false),
                (Zombie, false),
            ],
        ),
        3 => group(
            2,
            0.,
            1.3,
            &[
                (Spider, false),
                (Spider, false),
                (Goblin, false),
                (Spider, true),
                (Goblin, false),
                (Serpent, false),
                (Spider, false),
                (Spider, false),
            ],
        ),
        4 => {
            group(
                2,
                0.,
                1.8,
                &[
                    (Goblin, false),
                    (Goblin, true),
                    (Goblin, false),
                    (Goblin, false),
                    (Goblin, true),
                ],
            );
            group(
                3,
                5.,
                1.6,
                &[(Troll, false), (Skeleton, true), (Goblin, false)],
            );
        }
        5 => {
            group(
                1,
                0.,
                1.8,
                &[
                    (Serpent, true),
                    (Zombie, false),
                    (Zombie, true),
                    (Skeleton, false),
                    (Zombie, false),
                    (Serpent, false),
                ],
            );
            send(1, 2., Troll, false, true);
        }
        _ => {
            let first = rng.pick(4);
            let second = (first + 1 + rng.pick(3)) % 4;
            let third = (0..4).find(|&r| r != first && r != second).unwrap();
            let families = match wave {
                6 => [Scorpion, Serpent, Goblin, Spider, Scorpion, Troll],
                7 => [Vampire, Ghost, Zombie, Skeleton, Ghost, Serpent],
                8 => [Demon, Wyvern, Goblin, Skeleton, Demon, Spider],
                9 => [Vampire, Wyvern, Zombie, Ghost, Scorpion, Troll],
                10 => [Demon, Ghost, Serpent, Skeleton, Goblin, Wyvern],
                _ => std::array::from_fn(|_| Family::ALL[rng.pick(Family::ALL.len())]),
            };
            let count = (wave + 4).min(38);
            for i in 0..count {
                let road = if wave >= 12 && i % 5 == 4 {
                    third
                } else if i % 3 == 1 {
                    second
                } else {
                    first
                };
                let family = if i < 6 {
                    families[i as usize]
                } else {
                    families[rng.pick(6)]
                };
                send(road, i as f32 * 1.28, family, rng.pick(4) == 0, false);
            }
            if wave.is_multiple_of(5) {
                let family = if wave.is_multiple_of(10) {
                    Dragon
                } else {
                    Vampire
                };
                send(first, 4., family, wave > 10, true);
            }
        }
    }
    for a in &mut roster {
        a.at *= 0.77;
    }
    roster.sort_by(|a, b| a.at.total_cmp(&b.at));
    roster
}
