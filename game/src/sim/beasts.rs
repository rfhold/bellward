//! Animals. Each is an actor with a fighter like everybody, moved by a pad that its brain fills,
//! or a player. What tells the kinds apart stands in the one table below. The skeleton, the clips,
//! the size and the weight come from the model.
//!
//! Another animal with four legs or two wings needs its file in `assets/animals`, a block in the
//! table and a line in `assets/world.txt`.
mod drive;
mod glb;
mod ground;
mod herds;
mod mind;
mod model;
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
pub use pose::{Animal, Doing};
pub(crate) use rig::rigged;

/// A blow with the head: health it takes, metres it reaches past the own body, and its push.
#[derive(Clone, Copy, Debug)]
pub struct Blow {
    pub damage: f32,
    pub reach: f32,
    pub push: f32,
}
/// What a dead animal leaves: an item, how many of it, and in which share of all cases.
#[derive(Clone, Copy, Debug)]
pub struct Yield {
    pub item: &'static str,
    pub count: u16,
    pub share: f32,
}
/// All that makes one kind different from another.
#[derive(Clone, Copy, Debug)]
pub struct Row {
    pub name: &'static str,
    pub health: f32,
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
    pub blow: Blow,
    pub drops: &'static [Yield],
    /// Minutes until another one comes.
    pub minutes: f32,
    /// Share of its frights that begin with a leap.
    pub leaps: f32,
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
const fn gives(item: &'static str, count: u16, share: f32) -> Yield {
    Yield { item, count, share }
}
kinds! {
    Stag "stag" {
        health: 40.,
        paces: [1.35, 3.9, 8.2],
        turn: 4.2,
        sight: 20.,
        hearing: 13.,
        shy: 7.5,
        defends: [0.35, 1.],
        leaps: 0.3,
        blow: Blow { damage: 14., reach: 1.5, push: 5.2 },
        drops: &[gives("Z11", 2, 1.), gives("Z12", 1, 0.5)],
        minutes: 8.,
    }
    Sheep "sheep" {
        health: 25.,
        paces: [0.85, 2.6, 6.3],
        turn: 4.6,
        sight: 13.,
        hearing: 9.,
        shy: 2.6,
        defends: [0.06, 0.3],
        leaps: 0.2,
        blow: Blow { damage: 6., reach: 0.7, push: 3.4 },
        drops: &[gives("Z13", 2, 1.)],
        minutes: 8.,
    }
    Chicken "chicken" {
        health: 8.,
        paces: [0.42, 1.5, 3.1],
        turn: 13.,
        sight: 8.,
        hearing: 6.,
        shy: 1.5,
        defends: [0., 0.],
        leaps: 1.,
        blow: Blow { damage: 1., reach: 0.3, push: 0.2 },
        drops: &[gives("Z14", 5, 1.)],
        minutes: 4.,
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
