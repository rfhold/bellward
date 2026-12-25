//! The table of building materials. A new material is one row here: walls, corners, gables, sills and
//! joins with every other material follow from its family, rank and lay.

/// Joins depend on the family alone, never on a pair of materials.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Family {
    /// Stone and brick. Corners interlock and a ledge marks a change upward.
    Hard,
    /// Timber. Corners get a post and it stands on a sill beam.
    Framed,
    /// Earth and mud. It fills up to whatever it meets.
    Loose,
}
/// How a wall is laid. All of them share half-metre courses, so any two can interlock.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Lay {
    /// Shortest and longest block, and how uneven its corners are.
    Blocks(f32, f32, f32),
    /// Rows in a course, then shortest and longest brick.
    Bricks(u8, f32, f32),
    /// Squared timbers, shortest and longest.
    Beams(f32, f32),
    /// Whole round logs that cross at the corners.
    Rounds,
    /// Logs side by side.
    Uprights,
    /// One mass. With lifts, each course shows as a layer.
    Mass { lifts: bool },
    /// Sawn boards, rows in a course, then shortest and longest board.
    Boards(u8, f32, f32),
    /// Posts and rails with plaster of this color between them.
    Panels(u32),
    /// Bars with glass between them, so one sees through.
    Panes,
}
#[derive(Debug)]
pub struct Material {
    pub name: &'static str,
    pub family: Family,
    /// The higher rank owns a corner. Hard is above framed, framed is above loose.
    pub rank: u8,
    pub color: u32,
    /// How much single parts differ in tone.
    pub tone: f32,
    pub thick: f32,
    pub lay: Lay,
    /// Roof when the plan names none.
    pub cover: &'static str,
    /// Bricks that show where the coat has come off.
    pub patch: Option<u32>,
}
const fn material(
    (name, family, rank): (&'static str, Family, u8),
    (color, tone, thick): (u32, f32, f32),
    lay: Lay,
    cover: &'static str,
) -> Material {
    Material {
        name,
        family,
        rank,
        color,
        tone,
        thick,
        lay,
        cover,
        patch: None,
    }
}
use Family::*;
pub static MATERIALS: [Material; 14] = [
    material(
        ("pale", Hard, 95),
        (0xaeaca4, 0.03, 0.5),
        Lay::Blocks(0.8, 1.2, 0.006),
        "slate",
    ),
    material(
        ("dress", Hard, 90),
        (0x868583, 0.035, 0.5),
        Lay::Blocks(1., 1., 0.),
        "slate",
    ),
    material(
        ("rough", Hard, 80),
        (0x757574, 0.07, 0.5),
        Lay::Blocks(0.7, 1.1, 0.012),
        "slate",
    ),
    material(
        ("field", Hard, 70),
        (0x70706f, 0.10, 0.5),
        Lay::Blocks(0.6, 1.0, 0.035),
        "shake",
    ),
    material(
        ("brick", Hard, 60),
        (0x7d5346, 0.09, 0.46),
        Lay::Bricks(2, 0.5, 0.5),
        "slate",
    ),
    material(
        ("hewn", Framed, 50),
        (0x7a5a44, 0.10, 0.36),
        Lay::Beams(2.5, 4.),
        "shake",
    ),
    material(
        ("upright", Framed, 45),
        (0x7a5a44, 0.09, 0.42),
        Lay::Uprights,
        "board",
    ),
    material(
        ("round", Framed, 40),
        (0x6b4a3a, 0.09, 0.50),
        Lay::Rounds,
        "board",
    ),
    material(
        ("frame", Framed, 55),
        (0x5f4636, 0.06, 0.38),
        Lay::Panels(0xa3917a),
        "shake",
    ),
    material(
        ("weathered", Framed, 48),
        (0x777d7e, 0.09, 0.34),
        Lay::Boards(2, 1.6, 3.4),
        "shake",
    ),
    material(
        ("glass", Framed, 35),
        (0x4a4038, 0.03, 0.2),
        Lay::Panes,
        "copper",
    ),
    material(
        ("lime", Loose, 15),
        (0xa59d8f, 0.02, 0.46),
        Lay::Mass { lifts: false },
        "shake",
    ),
    material(
        ("earth", Loose, 20),
        (0x7d6653, 0.05, 0.5),
        Lay::Mass { lifts: true },
        "straw",
    ),
    Material {
        patch: Some(0x7a5d48),
        ..material(
            ("mud", Loose, 10),
            (0x9a8268, 0.02, 0.44),
            Lay::Mass { lifts: false },
            "straw",
        )
    },
];

/// A roof covering.
#[derive(Debug)]
pub struct Cover {
    pub name: &'static str,
    pub color: u32,
    pub tone: f32,
    /// Length of a row up the slope. Zero runs from eave to ridge.
    pub row: f32,
    pub width: (f32, f32),
    pub thick: f32,
    /// Rise for each metre inward.
    pub slope: f32,
}
pub static COVERS: [Cover; 7] = [
    Cover {
        name: "shake",
        color: 0x6b5648,
        tone: 0.10,
        row: 0.8,
        width: (0.6, 1.0),
        thick: 0.10,
        slope: 0.74,
    },
    Cover {
        name: "slate",
        color: 0x565c67,
        tone: 0.06,
        row: 0.8,
        width: (0.9, 1.0),
        thick: 0.10,
        slope: 0.80,
    },
    Cover {
        name: "straw",
        color: 0x94805c,
        tone: 0.05,
        row: 1.25,
        width: (1.4, 2.6),
        thick: 0.30,
        slope: 0.92,
    },
    Cover {
        name: "board",
        color: 0x6f5542,
        tone: 0.10,
        row: 0.,
        width: (0.5, 0.6),
        thick: 0.10,
        slope: 0.62,
    },
    Cover {
        name: "copper",
        color: 0x5a7d74,
        tone: 0.05,
        row: 1.2,
        width: (0.8, 0.9),
        thick: 0.06,
        slope: 0.80,
    },
    Cover {
        name: "violet",
        color: 0x5b5174,
        tone: 0.07,
        row: 0.8,
        width: (0.8, 1.0),
        thick: 0.10,
        slope: 0.95,
    },
    // Old boards with moss on them.
    Cover {
        name: "moss",
        color: 0x5e6650,
        tone: 0.12,
        row: 1.1,
        width: (0.5, 0.8),
        thick: 0.10,
        slope: 0.74,
    },
];
/// Floors, stairs and decks: name, color, tone, and part length (zero for one bed of earth).
pub static FLOORS: [(&str, u32, f32, (f32, f32)); 6] = [
    ("plank", 0x6d5645, 0.08, (2.5, 4.)),
    ("flag", 0x868583, 0.05, (1., 1.)),
    ("cobble", 0x70706f, 0.08, (0.8, 1.3)),
    ("dirt", 0x7d6653, 0.02, (0., 0.)),
    // Whatever the ground is like there: a yard may run on under a roof.
    ("bare", 0, 0., (0., 0.)),
    // Short boards across, along z, held by ropes.
    ("slats", 0x6d5645, 0.12, (0.3, 2.)),
];
/// Boards on ropes have rope for rails.
pub fn is_roped(floor: u8) -> bool {
    FLOORS[usize::from(floor)].0 == "slats"
}
pub fn is_laid(floor: u8) -> bool {
    FLOORS[usize::from(floor)].0 != "bare"
}
pub const WOOD: u32 = 0x7a5a44;
pub const DARK: u32 = 0x57402f;
pub const PALE: u32 = 0xa88863;
pub const PLANK: u32 = 0x6d5645;
pub const BARK: u32 = 0x6b4a3a;
pub const STONE: u32 = 0x70706f;
/// Dressed stone round doors and windows.
pub const TRIM: u32 = 0x85837f;
pub const IRON: u32 = 0x3a3c42;
pub const FIRE: u32 = 0xffb14a;

fn place<T>(all: &[T], name: &str, of: impl Fn(&T) -> &str) -> Option<u8> {
    all.iter().position(|m| of(m) == name).map(|i| i as u8)
}
/// Closes gables that have no wall below them.
pub const PLAIN: &str = "hewn";
pub fn wall(name: &str) -> Option<u8> {
    place(&MATERIALS, name, |m| m.name)
}
pub fn cover(name: &str) -> Option<u8> {
    place(&COVERS, name, |m| m.name)
}
pub fn floor(name: &str) -> Option<u8> {
    place(&FLOORS, name, |m| m.0)
}
