//! Mobs. Each is an actor with a fighter like everybody, moved by a pad that its brain fills, or a
//! player. How the kinds move and what they can do stands in the table below, their numbers of the
//! fight in `assets/balance.txt`. The skeleton, the clips, the size and the weight come from the
//! model.
//!
//! Another one with a build that is in `model::Build` needs its file in `assets/animals`, a block in
//! the table, rows in `assets/balance.txt` and a line in `assets/world.txt`.
mod drive;
mod glb;
mod ground;
mod herds;
mod mind;
mod model;
mod moves;
mod pose;
mod rig;
pub(crate) use drive::{drive, wield};
pub use glb::{Glb, Json};
pub(crate) use ground::glide;
pub use herds::{HERDS, Herd, MOST_LIVING};
#[cfg(feature = "minds")]
pub(crate) use herds::{lose, lost};
pub(crate) use herds::{settle, think_all};
pub use model::{Build, Clip, MOST_JOINTS, Model};
pub(crate) use model::{Limb, middle};
pub(crate) use moves::yields;
pub use moves::{Blow, Button, Cry, Move, Shout, Way, What};
pub(crate) use pose::Bones;
pub use pose::{Animal, Doing, Place};
pub(crate) use rig::rigged;

use super::play::Action;
use super::{Spell, play::Natural::*};
use moves::{BLOW, LEAP, blow, head};

/// What makes one kind move and act unlike another. Health, damage, drops and the time until another
/// one comes are in `assets/balance.txt`.
#[derive(Clone, Copy, Debug)]
pub struct Row {
    pub name: &'static str,
    /// Metres a second at ease, on the trot and at a run.
    pub paces: [f32; 3],
    /// How fast it turns, in radians a second.
    pub turn: f32,
    /// Metres at which it sees somebody, and hears somebody who runs.
    pub sight: f32,
    pub hearing: f32,
    /// How close somebody who stands still may be before it runs.
    pub shy: f32,
    /// Share of the cases in which it strikes back: hurt from close by, and hurt without a way out.
    pub defends: [f32; 2],
    /// Share of its frights that begin with a leap.
    pub leaps: f32,
    /// Set for those that fly.
    pub flies: Option<Flight>,
    /// Metres a second in deep water, at ease and in haste, for those with a clip for it.
    pub swims: [f32; 2],
    /// Seconds after which dead bones stand again, once. 0 for whoever stays dead.
    pub gathers: f32,
    /// All that it can do.
    pub moves: &'static [Move],
}
#[derive(Clone, Copy, Debug)]
pub struct Flight {
    /// Metres over the ground. Over a house it is higher.
    pub height: f32,
    /// Metres a second ahead, and up or down.
    pub pace: f32,
    pub climb: f32,
    /// Radians a second.
    pub turn: f32,
}
/// A row names only what differs from this one.
const PLAIN: Row = Row {
    name: "",
    paces: [1., 2., 3.],
    turn: 4.,
    sight: 16.,
    hearing: 10.,
    shy: 0.,
    defends: [1., 1.],
    leaps: 0.,
    flies: None,
    swims: [0.; 2],
    moves: &[],
    gathers: 0.,
};
/// For blows that go all round.
const ROUND: f32 = -1.1;

macro_rules! kinds {
    ($($kind:ident $file:literal { $($row:tt)* })*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub enum Beast {
            $($kind),*
        }
        impl Beast {
            pub const ALL: &[Beast] = &[$(Beast::$kind),*];
        }
        const ROWS: &[Row] = &[$(Row { name: $file, $($row)* }),*];
        const FILES: &[&[u8]] = &[
            $(include_bytes!(concat!("../../assets/animals/", $file, ".glb"))),*
        ];
    };
}
kinds! {
    Stag "stag" {
        paces: [1.35, 3.9, 8.2],
        turn: 4.2,
        sight: 20.,
        hearing: 13.,
        shy: 7.5,
        defends: [0.35, 1.],
        leaps: 0.3,
        moves: &[head("butt", Butt, 1.5, 5.2), LEAP],
        ..PLAIN
    }
    Sheep "sheep" {
        paces: [0.85, 2.6, 6.3],
        turn: 4.6,
        sight: 13.,
        hearing: 9.,
        shy: 2.6,
        defends: [0.06, 0.3],
        leaps: 0.2,
        moves: &[head("butt", Butt, 0.7, 3.4), LEAP],
        ..PLAIN
    }
    Chicken "chicken" {
        paces: [0.42, 1.5, 3.1],
        turn: 13.,
        sight: 8.,
        hearing: 6.,
        shy: 1.5,
        defends: [0., 0.],
        leaps: 1.,
        moves: &[head("peck", Peck, 0.3, 0.2), LEAP],
        ..PLAIN
    }
    Donkey "donkey" {
        paces: [1.4, 3.1, 6.],
        turn: 3.6,
        shy: 1.2,
        moves: &[
            head("butt", Butt, 0.35, 3.6),
            blow(Button::Left, "kick", Clip::Kick, Blow {
                with: Kick,
                way: Way::Rear,
                reach: 0.4,
                push: 7.5,
                ..BLOW
            }),
            Move::new(Button::Right, "stand firm", Clip::Brace, What::Brace),
            Move::new(Button::Space, "bray", Clip::Bray, What::Cry(Cry::Fright, 14.)),
        ],
        ..PLAIN
    }
    Wolf "wolf" {
        paces: [1.6, 4.2, 9.],
        turn: 6.,
        sight: 26.,
        hearing: 18.,
        moves: &[
            head("bite", Bite, 0.35, 1.4),
            blow(Button::Right, "pounce", Clip::Pounce, Blow {
                reach: 0.4,
                push: 5.5,
                far: 5.,
                ..BLOW
            }),
            Move::new(Button::Space, "howl", Clip::Howl, What::Cry(Cry::Call, 60.)),
        ],
        ..PLAIN
    }
    Raven "raven" {
        paces: [0.4, 1., 1.9],
        turn: 9.,
        sight: 22.,
        hearing: 12.,
        shy: 5.,
        defends: [0., 0.2],
        flies: Some(Flight {
            height: 6.,
            pace: 9.,
            climb: 3.6,
            turn: 2.8,
        }),
        moves: &[
            head("peck", Peck, 0.25, 0.3),
            Move::new(Button::Right, "snatch", Clip::Snatch, What::Take),
            Move::new(Button::Space, "take off", Clip::TakeOff, What::Go(Place::Air)),
            Move::new(Button::Space, "land", Clip::Landing, What::Go(Place::Ground))
                .when(Place::Air),
        ],
        ..PLAIN
    }
    Spider "spider" {
        paces: [1.8, 3.6, 6.2],
        turn: 5.,
        sight: 15.,
        hearing: 14.,
        moves: &[
            head("bite", Bite, 0.35, 1.),
            Move::new(Button::Right, "web", Clip::Web, What::Web),
            Move::new(Button::Space, "climb", Clip::Climb, What::Go(Place::Thread)),
            blow(Button::Space, "drop", Clip::Drop, Blow {
                with: Slam,
                way: Way::Round,
                reach: 1.3,
                cos: ROUND,
                push: 4.5,
                sweep: true,
                far: 2.5,
                ..BLOW
            })
            .when(Place::Thread),
        ],
        ..PLAIN
    }
    Crocodile "crocodile" {
        paces: [0.9, 2.2, 4.3],
        turn: 2.6,
        sight: 12.,
        hearing: 9.,
        swims: [1.5, 4.6],
        moves: &[
            blow(Button::Left, "bite", Clip::Striking, Blow {
                reach: 0.35,
                push: 0.5,
                grips: true,
                ..BLOW
            }),
            Move::new(Button::Left, "roll", Clip::Roll, What::Roll),
            blow(Button::Right, "sweep", Clip::Sweep, Blow {
                with: Tail,
                way: Way::Rear,
                reach: 0.4,
                cos: -0.25,
                push: 8.,
                sweep: true,
                ..BLOW
            }),
            blow(Button::Space, "lunge", Clip::Lunge, Blow {
                reach: 0.4,
                push: 3.,
                far: 4.,
                grips: true,
                ..BLOW
            }),
            Move::new(Button::One, "dive", Clip::Dive, What::Go(Place::Under)),
        ],
        ..PLAIN
    }
    Skeleton "skeleton" {
        paces: [1.1, 2.4, 3.9],
        turn: 7.,
        sight: 18.,
        hearing: 10.,
        gathers: 3.,
        moves: &[
            Move::new(Button::Left, "sword", Clip::Striking, What::Arm(Action::Sword)),
            Move::new(Button::Left, "bow", Clip::Striking, What::Arm(Action::Bow)),
            Move::new(Button::Right, "block", Clip::Striking, What::Arm(Action::Block)),
        ],
        ..PLAIN
    }
    Dragon "dragon" {
        paces: [2.2, 4.6, 8.],
        turn: 1.7,
        sight: 34.,
        hearing: 30.,
        flies: Some(Flight {
            height: 6.,
            pace: 12.,
            climb: 3.5,
            turn: 1.2,
        }),
        moves: &[
            head("bite", Bite, 0.7, 7.),
            Move::new(Button::Right, "breath", Clip::Breath, What::Breath(Spell::Fire)),
            Move::new(Button::Space, "take off", Clip::TakeOff, What::Go(Place::Air)),
            blow(Button::Space, "land", Clip::Landing, Blow {
                with: Slam,
                way: Way::Round,
                reach: 4.5,
                cos: ROUND,
                push: 9.,
                sweep: true,
                ..BLOW
            })
            .when(Place::Air),
            blow(Button::One, "sweep", Clip::Sweep, Blow {
                with: Tail,
                way: Way::Rear,
                reach: 0.8,
                cos: -0.3,
                push: 11.,
                sweep: true,
                ..BLOW
            }),
            Move::new(Button::Two, "gust", Clip::Gust, What::Cast(Spell::Gust)),
            blow(Button::Three, "dive", Clip::Dive, Blow {
                with: Slam,
                way: Way::Round,
                reach: 4.5,
                cos: ROUND,
                push: 12.,
                sweep: true,
                far: 14.,
                ..BLOW
            })
            .when(Place::Air),
        ],
        ..PLAIN
    }
}
impl Beast {
    pub fn row(self) -> &'static Row {
        &ROWS[self as usize]
    }
    pub fn name(self) -> &'static str {
        self.row().name
    }
    pub fn named(name: &str) -> Option<Self> {
        let mut all = Self::ALL.iter().copied();
        all.find(|b| b.name() == name)
    }
    pub fn model(self) -> &'static Model {
        &model::MODELS[self as usize]
    }
    /// The file its model comes from, for the mesh.
    pub fn file(self) -> &'static [u8] {
        FILES[self as usize]
    }
}

#[cfg(test)]
mod tests;
