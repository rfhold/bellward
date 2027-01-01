//! Mobs. Each is an actor with a fighter like everybody, moved by a pad that its brain fills, or a
//! player. How the kinds move and what they can do stands in the table below, their numbers of the
//! fight in `assets/balance.txt`. The skeleton, the clips, the size and the weight come from the
//! model.
//!
//! Another one with a build that is in `model::Build` needs its file in `assets/animals`, a block in
//! the table, rows in `assets/balance.txt` and a line in `assets/world.txt`.
pub(crate) mod boss;
pub use boss::Boss;
mod drive;
mod duel;
mod fight;
mod glb;
mod ground;
mod habits;
mod herds;
mod hooves;
mod mind;
mod model;
mod moves;
mod pose;
mod returning;
mod rig;
mod standin;
mod upright;
mod wings;
pub(crate) use drive::{drive, wield};
pub use glb::{Glb, Json};
pub use ground::Haunt;
pub(crate) use ground::{back_down, glide};
pub use herds::{HERDS, Herd};
#[cfg(feature = "minds")]
pub(crate) use herds::{carried, lose, lost};
pub(crate) use herds::{settle, think_all};
pub use hooves::Hoof;
pub use model::{BAT, BAT_FILE, Build, Clip, MOST_JOINTS, Model};
pub(crate) use model::{Limb, middle};
pub(crate) use moves::yields;
pub use moves::{Blow, Button, Cry, Move, Shout, Way, What};
pub(crate) use pose::Bones;
pub(crate) use pose::yaw;
pub use pose::{Animal, Doing, Place};
pub use returning::Coming;
pub(crate) use rig::rigged;
#[cfg(feature = "minds")]
pub(crate) use upright::SPEED as MISSILE;
pub use upright::{Missile, Upright};
pub use wings::Wing;

use super::play::Action;
use super::{Spell, play::Natural::*};
use moves::{BLOW, LEAP, blow, head, snap};

/// What makes one kind move and act unlike another. Health, damage, drops and the time until another
/// one comes are in `assets/balance.txt`.
#[derive(Clone, Copy, Debug)]
pub struct Row {
    pub name: &'static str,
    /// Metres a second at ease, on the trot and at a run.
    pub paces: [f32; 3],
    /// The same for one that nobody leads, if it is another.
    pub wild: Option<[f32; 3]>,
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
    /// What it does about others, and the ground on which it goes of its own will.
    pub temper: Temper,
    pub haunt: Haunt,
    /// All that it can do.
    pub moves: &'static [Move],
}
#[derive(Clone, Copy, Debug)]
pub enum Temper {
    /// Runs from whoever comes close, see `Row::shy`.
    Shy,
    /// Goes on with what it does, and strikes back.
    Calm,
    /// Flies from people, and takes what they leave lying.
    Thief,
    /// Goes for whoever comes near.
    Fierce(Fierce),
}
#[derive(Clone, Copy, Debug)]
pub struct Fierce {
    /// Metres at which it goes for somebody quiet. Whoever runs is noticed from `Row::hearing`.
    pub near: f32,
    /// Metres from home at which it lets them go.
    pub far: f32,
    /// How many of a pack go in at once, and metres from the foe at which the others wait.
    pub turns: usize,
    pub ring: f32,
    /// Seconds from one attack to the next.
    pub pause: [f32; 2],
    /// Goes back to the ring after each attack.
    pub darts: bool,
    /// Share of its quiet moments in which it walks to another place.
    pub roams: f32,
    /// Moves that it does not show before it has lost a third of its health, and two thirds.
    pub later: [&'static [&'static str]; 2],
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
    wild: None,
    turn: 4.,
    sight: 16.,
    hearing: 10.,
    shy: 0.,
    defends: [1., 1.],
    leaps: 0.,
    flies: None,
    swims: [0.; 2],
    temper: Temper::Shy,
    haunt: Haunt::Meadow,
    moves: &[],
    gathers: 0.,
};
/// For blows that go all round.
const ROUND: f32 = -1.1;

macro_rules! animal_file {
    ("spiderqueen") => {
        include_bytes!("../../assets/animals/spider-queen.glb")
    };
    ($file:literal) => {
        include_bytes!(concat!("../../assets/animals/", $file, ".glb"))
    };
}
macro_rules! kinds {
    ($($kind:ident $file:tt { $($row:tt)* })*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
        pub enum Beast {
            $($kind),*
        }
        impl Beast {
            pub const ALL: &[Beast] = &[$(Beast::$kind),*];
        }
        const ROWS: &[Row] = &[$(Row { name: $file, $($row)* }),*];
        const FILES: &[&[u8]] = &[
            $(animal_file!($file)),*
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
        temper: Temper::Calm,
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
        temper: Temper::Fierce(Fierce {
            near: 13.,
            far: 40.,
            turns: 2,
            ring: 5.5,
            pause: [0.4, 1.3],
            darts: true,
            roams: 0.35,
            later: [&[], &[]],
        }),
        haunt: Haunt::Prowl,
        moves: &[
            snap(Bite, 1.4, 0.5),
            blow(Button::Right, "pounce", Clip::Pounce, Blow {
                reach: 0.4,
                push: 5.5,
                far: 6.5,
                ..BLOW
            }),
            blow(Button::One, "grab", Clip::Lunge, Blow {
                reach: 0.35,
                cos: 0.8,
                push: 0.3,
                step: 0.5,
                grips: true,
                ..BLOW
            }),
            Move::new(Button::One, "tear", Clip::Roll, What::Roll),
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
        temper: Temper::Thief,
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
        temper: Temper::Fierce(Fierce {
            near: 10.,
            far: 26.,
            turns: 1,
            ring: 5.,
            pause: [0.4, 1.2],
            darts: true,
            roams: 0.15,
            later: [&[], &[]],
        }),
        haunt: Haunt::Prowl,
        moves: &[
            snap(Bite, 1., 0.7),
            Move::new(Button::Right, "web", Clip::Web, What::Web),
            blow(Button::One, "leap", Clip::Pounce, Blow {
                reach: 0.4,
                push: 2.5,
                far: 5.,
                ..BLOW
            }),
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
        temper: Temper::Fierce(Fierce {
            near: 5.,
            far: 14.,
            turns: 1,
            ring: 3.,
            pause: [0.5, 1.2],
            darts: false,
            roams: 0.08,
            later: [&[], &[]],
        }),
        haunt: Haunt::Bank,
        moves: &[
            blow(Button::Left, "bite", Clip::Striking, Blow {
                reach: 0.35,
                push: 0.5,
                step: 0.5,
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
            blow(Button::Two, "surge", Clip::Pounce, Blow { reach: 0.4, push: 3., far: 11., step: 0.9, grips: true, ..BLOW }),
        ],
        ..PLAIN
    }
    Skeleton "skeleton" {
        paces: [1.1, 2.6, 6.2],
        turn: 7.,
        sight: 18.,
        hearing: 10.,
        gathers: 1.8,
        temper: Temper::Fierce(Fierce {
            near: 9.,
            far: 24.,
            turns: 2,
            ring: 3.5,
            pause: [0.3, 1.1],
            darts: false,
            roams: 0.1,
            later: [&[], &[]],
        }),
        haunt: Haunt::Prowl,
        moves: &[
            blow(Button::Left, "sword", Clip::Striking, Blow {
                with: Stab,
                reach: 0.35,
                cos: 0.35,
                push: 2.5,
                step: 0.5,
                ..BLOW
            })
            .needs(Action::Sword),
            blow(Button::One, "overhead blow", Clip::Stomp, Blow {
                with: Stab,
                reach: 0.35,
                cos: 0.75,
                push: 4.,
                step: 2.3,
                ..BLOW
            })
            .needs(Action::Sword),
            blow(Button::Two, "shield bash", Clip::Dash, Blow {
                with: Butt,
                reach: 0.15,
                cos: 0.6,
                push: 6.5,
                step: 0.3,
                ..BLOW
            })
            .needs(Action::Block),
            Move::new(Button::Right, "bow", Clip::Throw, What::Upright(Upright::Arrow))
                .needs(Action::Bow),
            Move::new(Button::Space, "block", Clip::Guard, What::Wing(Wing::Guard))
                .needs(Action::Block),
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
        temper: Temper::Fierce(Fierce {
            near: 24.,
            far: 60.,
            turns: 1,
            ring: 8.,
            pause: [0.8, 1.8],
            darts: false,
            roams: 0.1,
            later: [&["sweep", "gust"], &["take off", "land", "dive"]],
        }),
        haunt: Haunt::Prowl,
        moves: &[
            blow(Button::Left, "bite", Clip::Striking, Blow { with: Bite, reach: 0.7, push: 7., step: 1.8, ..BLOW }),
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
    Camel "camel" {
        paces: [1.72, 3.1, 6.5],
        turn: 3.6,
        temper: Temper::Calm,
        moves: &[
            blow(Button::Left, "kick", Clip::Kick, Blow {
                with: Kick,
                way: Way::Rear,
                reach: 0.4,
                push: 7.,
                ..BLOW
            }),
            Move::new(Button::Right, "spit", Clip::Spit, What::Spit),
        ],
        ..PLAIN
    }
    Scorpion "scorpion" {
        paces: [1.18, 2., 3.65],
        turn: 5.5,
        sight: 12.,
        hearing: 8.,
        temper: Temper::Fierce(Fierce {
            near: 5.,
            far: 18.,
            turns: 1,
            ring: 3.,
            pause: [0.25, 0.7],
            darts: false,
            roams: 0.,
            later: [&[], &[]],
        }),
        moves: &[
            blow(Button::Left, "pincers", Clip::Striking, Blow {
                with: Pincers,
                push: 0.,
                step: 0.4,
                grips: true,
                ..BLOW
            }),
            blow(Button::Right, "sting", Clip::Sting, Blow {
                with: Sting,
                step: 0.45,
                ..BLOW
            }),
            Move::new(Button::Space, "dig", Clip::Dig, What::Go(Place::Sand)),
            Move::new(Button::Space, "emerge", Clip::Emerge, What::Go(Place::Ground))
                .when(Place::Sand),
            blow(Button::One, "sand run", Clip::Dash, Blow { with: Pincers, reach: 0.4, push: 0., far: 14., step: 0.5, grips: true, ..BLOW }),
        ],
        ..PLAIN
    }
    Horse "horse" {
        paces: [1.6, 3.8, 10.],
        shy: 6.,
        moves: &[
            blow(Button::Left, "kick", Clip::Kick, Blow {
                with: Kick, way: Way::Rear, reach: 0.4, push: 7.5, ..BLOW
            }),
            blow(Button::Right, "rear", Clip::Rear, Blow {
                with: Kick, reach: 0.55, push: 5., ..BLOW
            }),
            Move::new(Button::Space, "burst", Clip::Running, What::Hoof(Hoof::Burst)),
        ],
        ..PLAIN
    }
    Ibex "ibex" {
        paces: [1., 2.5, 5.8],
        shy: 6.,
        moves: &[
            head("butt", Butt, 0.55, 6.),
            Move::new(Button::Space, "leap", Clip::Bound, What::Hoof(Hoof::Climb)),
        ],
        ..PLAIN
    }
    Cow "cow" {
        paces: [1., 2., 3.5],
        temper: Temper::Calm,
        moves: &[head("butt", Butt, 0.4, 3.6)],
        ..PLAIN
    }
    Bull "bull" {
        paces: [1., 2.4, 4.5],
        wild: Some([1., 2.6, 5.]),
        temper: Temper::Calm,
        moves: &[
            head("butt", Butt, 0.5, 6.),
            Move::new(Button::Right, "charge", Clip::ChargeStart, What::Hoof(Hoof::Charge)),
            blow(Button::Space, "stomp", Clip::Stomp, Blow {
                with: Slam, way: Way::Round, reach: 2.6, cos: ROUND, push: 5., sweep: true, ..BLOW
            }),
        ],
        ..PLAIN
    }
    Goat "goat" {
        paces: [0.78, 1.8, 4.],
        temper: Temper::Calm,
        moves: &[
            head("butt", Butt, 0.4, 3.),
            Move::new(Button::Space, "hop", Clip::Hop, What::Hoof(Hoof::Climb)),
        ],
        ..PLAIN
    }
    Unicorn "unicorn" {
        paces: [1.55, 3.6, 9.3],
        temper: Temper::Fierce(Fierce {
            near: 9., far: 32., turns: 1, ring: 7.5, pause: [0.5, 1.],
            darts: true, roams: 0.1, later: [&[], &[]],
        }),
        moves: &[
            head("ram", Butt, 0.45, 7.),
            Move::new(Button::Right, "flash", Clip::Flash, What::Hoof(Hoof::Flash)),
            Move::new(Button::Space, "heal", Clip::Heal, What::Hoof(Hoof::Heal)),
            blow(Button::One, "kick", Clip::Kick, Blow {
                with: Kick, way: Way::Rear, reach: 0.55, push: 10., ..BLOW
            }),
            blow(Button::Two, "lance", Clip::Dash, Blow {
                with: Butt, reach: 0.45, push: 8., far: 14., step: 0.5, ..BLOW
            }),
        ],
        ..PLAIN
    }
    Pigeon "pigeon" {
        paces: [0.34, 0.48, 0.85],
        shy: 4.,
        turn: 10.,
        defends: [0.; 2],
        flies: Some(Flight { height: 6., pace: 12., climb: 4., turn: 3. }),
        moves: &[
            Move::new(Button::Space, "take off", Clip::TakeOff, What::Go(Place::Air)),
            Move::new(Button::Space, "land", Clip::Landing, What::Go(Place::Ground))
                .when(Place::Air),
        ],
        ..PLAIN
    }
    Parrot "parrot" {
        paces: [0.22, 0.32, 0.65],
        shy: 4.,
        turn: 10.,
        defends: [0.; 2],
        flies: Some(Flight { height: 6., pace: 9., climb: 3.6, turn: 3. }),
        moves: &[
            Move::new(Button::Right, "repeat", Clip::Talk, What::Wing(Wing::Repeat)),
            Move::new(Button::Space, "take off", Clip::TakeOff, What::Go(Place::Air)),
            Move::new(Button::Space, "land", Clip::Landing, What::Go(Place::Ground))
                .when(Place::Air),
        ],
        ..PLAIN
    }
    Owl "owl" {
        paces: [0.28, 0.4, 1.],
        shy: 5.,
        turn: 9.,
        defends: [1., 1.],
        flies: Some(Flight { height: 6., pace: 7., climb: 3.6, turn: 2.8 }),
        moves: &[
            blow(Button::Left, "silent dive", Clip::Dive, Blow {
                with: Talons,
                far: 4.,
                push: 0.7,
                ..BLOW
            }).when(Place::Air),
            Move::new(Button::Space, "take off", Clip::TakeOff, What::Go(Place::Air)),
            Move::new(Button::Space, "land", Clip::Landing, What::Go(Place::Ground))
                .when(Place::Air),
        ],
        ..PLAIN
    }
    Bear "bear" {
        paces: [1., 2.4, 5.],
        hearing: 5.,
        temper: Temper::Fierce(Fierce {
            near: 4.,
            far: 19.,
            turns: 1,
            ring: 3.,
            pause: [0.2, 0.55],
            darts: false,
            roams: 0.35,
            later: [&[], &[]],
        }),
        moves: &[
            blow(Button::Left, "swipe", Clip::Striking, Blow {
                with: Paw,
                cos: 0.25,
                step: 0.6,
                push: 5.,
                ..BLOW
            }),
            blow(Button::Right, "bite", Clip::Bite, Blow { step: 0.75, ..BLOW }),
            Move::new(Button::Space, "roar", Clip::Roar, What::Wing(Wing::Roar)),
            // Narrow, for it bites and must touch: 23 degrees to each side.
            blow(Button::One, "charge", Clip::Dash, Blow { with: Butt, reach: 0.06, cos: 0.92, push: 8., far: 10., step: 0.6, ..BLOW }),
        ],
        ..PLAIN
    }
    Crab "crab" {
        paces: [0.64, 0.95, 2.],
        wild: Some([0.64, 1.6, 5.]),
        turn: 8.,
        temper: Temper::Calm,
        moves: &[
            head("pinch", Pincers, 0.4, 0.3),
            Move::new(Button::Right, "guard", Clip::Guard, What::Wing(Wing::Guard)),
            Move::new(Button::Space, "side step", Clip::Dash, What::Wing(Wing::Step)),
            blow(Button::One, "snap rush", Clip::Pounce, Blow {
                with: Pincers, reach: 0.4, push: 0.5, far: 7.5, step: 0.4, ..BLOW
            }),
        ],
        ..PLAIN
    }
    Goblin "goblin" {
        paces: [0.85, 1.25, 2.9],
        wild: Some([0.85, 1.9, 4.4]),
        turn: 7.,
        temper: Temper::Fierce(Fierce {
            near: 7.,
            far: 24.,
            turns: 1,
            ring: 5.,
            pause: [0.4, 1.1],
            darts: true,
            roams: 0.25,
            later: [&[], &[]],
        }),
        moves: &[
            head("stab", Stab, 0.4, 1.),
            Move::new(Button::Right, "throw knife", Clip::Throw, What::Upright(Upright::Knife)),
            Move::new(Button::Space, "grab", Clip::Grab, What::Take),
            blow(Button::One, "leaping stab", Clip::Pounce, Blow { with: Stab, reach: 0.4, push: 2., far: 3.5, ..BLOW }),
            Move::new(Button::Two, "hop back", Clip::Hop, What::Hop(2.2)),
        ],
        ..PLAIN
    }
    Ogre "ogre" {
        paces: [0.88, 1.5, 2.9], turn: 3.,
        temper: upright::hunter(16., 32., false), haunt: Haunt::Prowl,
        moves: &[
            head("club", Club, 0.55, 7.),
            Move::new(Button::Right, "throw boulder", Clip::Boulder, What::Upright(Upright::Boulder)),
            blow(Button::Space, "ground slam", Clip::Slam, Blow { with: Slam, way: Way::Round, reach: 3.8, cos: ROUND, push: 8., sweep: true, ..BLOW }),
            blow(Button::One, "shoulder rush", Clip::Dash, Blow { with: Butt, reach: 0.8, cos: 0.2, push: 9., far: 8., step: 0.6, ..BLOW }),
        ],
        ..PLAIN
    }
    Zombie "zombie" {
        paces: [0.85, 1.1, 1.95], turn: 3., gathers: 1.8,
        temper: upright::hunter(16., 28., false), haunt: Haunt::Prowl,
        moves: &[
            head("claw", Claw, 0.45, 1.),
            blow(Button::Right, "grab", Clip::Grab, Blow { with: Grab, reach: 0.45, push: 0., ..BLOW }),
            blow(Button::One, "fall at the legs", Clip::Lunge, Blow { with: Grab, reach: 0.4, push: 0., far: 2.4, ..BLOW }),
            blow(Button::Two, "burrow", Clip::Dash, Blow { with: Grab, reach: 0.5, cos: 0.2, push: 0., far: 12., step: 0.5, ..BLOW }),
        ],
        ..PLAIN
    }
    Ghost "ghost" {
        paces: [1.1, 1.6, 3.6], wild: Some([1.1, 1.8, 4.6]),
        temper: upright::alone(8., 26.), haunt: Haunt::Prowl,
        moves: &[
            head("cold touch", ColdTouch, 0.45, 0.),
            Move::new(Button::Right, "wail", Clip::Wail, What::Upright(Upright::Wail)),
            Move::new(Button::Space, "pass", Clip::Pass, What::Upright(Upright::Pass)),
            blow(Button::One, "haunt", Clip::Dash, Blow { with: ColdTouch, reach: 0.45, push: 0., step: 2.4, ..BLOW }),
        ],
        ..PLAIN
    }
    Vampire "vampire" {
        paces: [1.2, 1.8, 3.9], wild: Some([1.2, 1.8, 4.9]), turn: 6.,
        temper: upright::duellist(14., 36.), haunt: Haunt::Prowl,
        flies: Some(Flight { height: 4., pace: 6., climb: 4., turn: 4. }),
        moves: &[
            head("claw", Claw, 0.5, 1.5),
            blow(Button::Right, "drink", Clip::Drink, Blow { with: Drink, reach: 0.65, push: 0., ..BLOW }),
            Move::new(Button::Space, "mist", Clip::Mist, What::Upright(Upright::Mist)),
            Move::new(Button::One, "bat", Clip::ToBat, What::Go(Place::Air)),
            Move::new(Button::One, "land", Clip::Landing, What::Go(Place::Ground)).when(Place::Air),
            blow(Button::Two, "swoop", Clip::Dash, Blow { with: Claw, reach: 0.5, push: 1.5, far: 14., step: 0.5, ..BLOW }),
        ],
        ..PLAIN
    }
    Werewolf "werewolf" {
        paces: [1.3, 1.9, 8.15], turn: 6.,
        temper: upright::pack(9., 38.), haunt: Haunt::Prowl,
        moves: &[
            blow(Button::Left, "claws", Clip::Striking, Blow { with: Claw, reach: 0.5, push: 0.4, step: 0.5, ..BLOW }),
            blow(Button::Right, "leap", Clip::Pounce, Blow { with: Claw, reach: 0.45, push: 4., far: 6., ..BLOW }),
            Move::new(Button::Space, "howl", Clip::Howl, What::Cry(Cry::Call, 45.)),
            Move::new(Button::One, "change", Clip::Change, What::Upright(Upright::Change)),
        ],
        ..PLAIN
    }
    Imp "imp" {
        paces: [1.08, 1.5, 3.8], turn: 8.,
        temper: upright::hunter(12., 24., true), haunt: Haunt::Prowl,
        moves: &[
            Move::new(Button::Left, "fire dart", Clip::Striking, What::Upright(Upright::Dart)),
            blow(Button::Right, "burst", Clip::Burst, Blow { with: FireBurst, way: Way::Round, reach: 3., cos: ROUND, push: 3., sweep: true, ..BLOW }),
            Move::new(Button::Space, "blink", Clip::Blink, What::Upright(Upright::Blink)),
        ],
        ..PLAIN
    }
    SpiderQueen "spiderqueen" {
        paces: [2.59, 3.8, 7.1],
        turn: 2.6,
        temper: boss::temper(&["climb", "drop", "poison spray"], &["eggs", "call the brood"]),
        haunt: Haunt::Prowl,
        moves: &[
            blow(Button::Left, "leg stab", Clip::Striking, Blow { with: Sting, reach: 0.65, push: 4., step: 1.8, ..BLOW }),
            boss::skill(Button::Right, "field of webs", Clip::Web, Boss::Field),
            Move::new(Button::Space, "climb", Clip::Climb, What::Go(Place::Thread)),
            blow(Button::Space, "drop", Clip::Drop, Blow {
                with: Slam, way: Way::Round, reach: 2.6, cos: ROUND, push: 8., far: 6., ..BLOW
            }).when(Place::Thread),
            boss::skill(Button::One, "poison spray", Clip::Spray, Boss::Spray),
            boss::skill(Button::Two, "eggs", Clip::Lay, Boss::Eggs),
            boss::skill(Button::Three, "call the brood", Clip::Call, Boss::Brood),
        ],
        ..PLAIN
    }
    Dracula "dracula" {
        paces: [1.1, 1.6, 3.2],
        wild: Some([1.2, 2.6, 6.]),
        temper: boss::temper(&["bats", "mist"], &["call the dead", "gaze"]),
        haunt: Haunt::Prowl,
        moves: &[
            blow(Button::Left, "claw", Clip::Striking, Blow { with: Sting, reach: 0.65, push: 2., step: 3.2, ..BLOW }),
            boss::skill(Button::Right, "drink", Clip::Drink, Boss::Drink),
            boss::skill(Button::Space, "bats", Clip::Bats, Boss::Bats),
            boss::skill(Button::One, "mist", Clip::Mist, Boss::Mist),
            boss::skill(Button::Two, "call the dead", Clip::CallDead, Boss::Dead),
            boss::skill(Button::Three, "gaze", Clip::Gaze, Boss::Gaze),
            // Left again, right after a claw.
            blow(Button::Left, "second claw", Clip::Claw, Blow { with: Sting, reach: 0.65, push: 2., step: 2.4, ..BLOW }),
        ],
        ..PLAIN
    }
    Troll "troll" {
        paces: [1.1, 1.6, 3.1],
        wild: Some([1.2, 2.3, 5.2]),
        turn: 1.3,
        temper: boss::temper(&["ground slam", "roar"], &["charge", "stone skin"]),
        haunt: Haunt::Prowl,
        moves: &[
            blow(Button::Left, "club", Clip::Striking, Blow { with: Slam, reach: 0.7, push: 9., step: 1.4, ..BLOW }),
            boss::skill(Button::Right, "throw ice", Clip::ThrowIce, Boss::Ice),
            boss::skill(Button::Space, "ground slam", Clip::Slam, Boss::Slam),
            boss::skill(Button::One, "roar", Clip::Roar, Boss::Roar),
            boss::skill(Button::Two, "charge", Clip::ChargeStart, Boss::Charge),
            boss::skill(Button::Three, "stone skin", Clip::StoneSkin, Boss::Stone),
            // Left at somebody behind him.
            blow(Button::Left, "backhand", Clip::Backhand, Blow {
                with: Slam, reach: 0.7, cos: 0.2, push: 8., ..BLOW
            }),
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
    pub(crate) fn fierce(self) -> Option<&'static Fierce> {
        match &self.row().temper {
            Temper::Fierce(how) => Some(how),
            _ => None,
        }
    }
    /// One that is there for a whole party, with rules of its own.
    pub(crate) fn strong(self) -> bool {
        self.fierce().is_some_and(|how| !how.later[0].is_empty())
    }
    /// The ground on which it lives.
    pub fn haunt(self) -> Haunt {
        self.row().haunt
    }
    pub fn named(name: &str) -> Option<Self> {
        let mut all = Self::ALL.iter().copied();
        all.find(|b| b.name() == name)
    }
    pub fn model(self) -> &'static Model {
        &model::MODELS[self as usize]
    }
    /// The file its model comes from, for the mesh.
    // Otherwise the program holds the models once for each place that asks.
    #[inline(never)]
    pub fn file(self) -> &'static [u8] {
        FILES[self as usize]
    }
}

#[cfg(test)]
mod tests;
