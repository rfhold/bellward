//! Mobs. Each is an actor with a fighter like everybody, moved by a pad that its brain fills, or a
//! player. How the kinds move and what they can do stands in the table below, their numbers of the
//! fight in `assets/balance.txt`. The skeleton, the clips, the size and the weight come from the
//! model.
//!
//! Another animal with four legs or two wings needs its file in `assets/animals`, a block in the
//! table, rows in `assets/balance.txt` and a line in `assets/world.txt`.
mod drive;
mod glb;
mod ground;
mod herds;
mod mind;
mod model;
mod moves;
mod pose;
mod rig;
pub(crate) use drive::drive;
pub use glb::{Glb, Json};
pub use herds::{HERDS, Herd, MOST_LIVING};
#[cfg(feature = "minds")]
pub(crate) use herds::{lose, lost};
pub(crate) use herds::{settle, think_all};
pub use model::{Build, Clip, MOST_JOINTS, Model};
pub(crate) use model::{Limb, middle};
pub use moves::{Blow, Button, Move, Way, What};
pub use pose::{Animal, Doing};
pub(crate) use rig::rigged;

use super::play::Natural::*;
use moves::{LEAP, head};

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
    /// All that it can do.
    pub moves: &'static [Move],
}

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
