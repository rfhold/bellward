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
    /// Bars with panes of glass between them.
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
    /// Paint on its doors and window shutters. Without it doors are bare and there are no shutters.
    pub paint: Option<u32>,
    /// A stone moulding along the top of each storey.
    pub cornice: bool,
    /// Other stone for its corners and moulding.
    pub dress: Option<u32>,
    /// Chimneys of houses with these walls.
    pub flue: Flue,
}
/// Kinds of chimneys over a roof.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Flue {
    /// The part inside a house.
    Inner,
    /// Piled stones with a slab on top.
    Field,
    /// Stones with a heavy crown and two pots.
    Pots,
    Brick,
    /// Slim and round, of clay.
    Plain,
    /// Wide, with a hood of iron.
    Forge,
    /// Three flues on one foot.
    Noble,
}
impl Flue {
    pub fn named(name: &str) -> Option<Self> {
        Some(match name {
            "field" => Flue::Field,
            "pots" => Flue::Pots,
            "brick" => Flue::Brick,
            "plain" => Flue::Plain,
            "forge" => Flue::Forge,
            "noble" => Flue::Noble,
            _ => return None,
        })
    }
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
        paint: None,
        cornice: false,
        dress: None,
        flue: match family {
            Loose => Flue::Plain,
            _ => Flue::Field,
        },
    }
}
use Family::*;
pub static MATERIALS: [Material; 17] = [
    Material {
        flue: Flue::Noble,
        ..material(
            ("pale", Hard, 95),
            (0xb7ae9a, 0.03, 0.5),
            Lay::Blocks(1.1, 1.9, 0.006),
            "slate",
        )
    },
    Material {
        flue: Flue::Noble,
        ..material(
            ("dress", Hard, 90),
            (0x94938f, 0.035, 0.5),
            Lay::Blocks(0.8, 0.8, 0.),
            "slate",
        )
    },
    material(
        ("rough", Hard, 80),
        (0x626267, 0.08, 0.5),
        Lay::Blocks(1.35, 2.3, 0.016),
        "slate",
    ),
    Material {
        paint: Some(TEAL),
        ..material(
            ("field", Hard, 70),
            (0x7a766b, 0.05, 0.5),
            Lay::Blocks(1.0, 1.9, 0.035),
            "shake",
        )
    },
    Material {
        flue: Flue::Brick,
        ..material(
            ("brick", Hard, 60),
            (0x8a5544, 0.10, 0.46),
            Lay::Bricks(2, 0.5, 0.5),
            "slate",
        )
    },
    material(
        ("hewn", Framed, 50),
        (0x85664c, 0.10, 0.36),
        Lay::Beams(2.5, 4.),
        "shake",
    ),
    material(
        ("upright", Framed, 45),
        (0x745341, 0.12, 0.42),
        Lay::Uprights,
        "board",
    ),
    material(
        ("round", Framed, 40),
        (0x5e4336, 0.10, 0.50),
        Lay::Rounds,
        "board",
    ),
    Material {
        paint: Some(TEAL),
        flue: Flue::Brick,
        ..material(
            ("frame", Framed, 55),
            (0x5a4032, 0.05, 0.38),
            Lay::Panels(0xb7a68a),
            "shake",
        )
    },
    material(
        ("weathered", Framed, 48),
        (0x6e6b64, 0.11, 0.34),
        Lay::Boards(2, 1.6, 3.4),
        "shake",
    ),
    material(
        ("glass", Framed, 35),
        (0x4a4038, 0.03, 0.2),
        Lay::Panes,
        "copper",
    ),
    Material {
        paint: Some(TEAL),
        ..material(
            ("lime", Loose, 15),
            (0xa59d8f, 0.02, 0.46),
            Lay::Mass { lifts: false },
            "shake",
        )
    },
    material(
        ("earth", Loose, 20),
        (0x967450, 0.035, 0.5),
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
    // Dark and noble: large smooth blocks under a steep roof.
    Material {
        cornice: true,
        dress: Some(0x8b8880),
        flue: Flue::Noble,
        ..material(
            ("basalt", Hard, 92),
            (0x3f3f4b, 0.05, 0.5),
            Lay::Blocks(1.3, 2.1, 0.006),
            "raven",
        )
    },
    // Warm grey stone of a strong wall, with pale stones at its corners.
    Material {
        dress: Some(0xab9d82),
        flue: Flue::Noble,
        ..material(
            ("ward", Hard, 82),
            (0x7b7368, 0.07, 0.5),
            Lay::Blocks(1.2, 2.1, 0.014),
            "slate",
        )
    },
    // Pale warm stone with a moulding round each storey.
    Material {
        cornice: true,
        dress: Some(0xcbbd9e),
        flue: Flue::Noble,
        ..material(
            ("keep", Hard, 96),
            (0xaf9f83, 0.045, 0.5),
            Lay::Blocks(1.1, 1.9, 0.006),
            "spire",
        )
    },
];

/// The outline of one part of a roof, so that coverings differ in shape and not in color alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cut {
    /// Curved from side to side, with a thick round end.
    Tile,
    /// Narrow and long, with square ends that do not line up, and grain.
    Split,
    /// All of one size and in bond, with small cut corners.
    Slab,
    /// Ends in a point, with a crease down its middle.
    Point,
    /// Small and domed, and ends in a curve.
    Scale,
    /// Metal with standing seams.
    Sheet,
    /// Boards from eave to ridge, with a batten over each joint.
    Plank,
    /// One thick coat.
    Straw,
}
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
    /// How roughly its parts are cut and laid, from 0 for sheets to 1 for split wood.
    pub hand: f32,
    pub cut: Cut,
    /// Color of ridge and hip caps, as a share of the slope's. Well off 1, so they read in grey.
    pub cap: f32,
    /// No ridge stands higher than this above its wall.
    pub high: f32,
}
pub static COVERS: [Cover; 10] = [
    Cover {
        name: "shake",
        color: 0x816d5a,
        tone: 0.075,
        row: 0.95,
        width: (0.26, 0.56),
        thick: 0.12,
        slope: 0.74,
        hand: 1.0,
        cut: Cut::Split,
        cap: 0.6,
        high: 4.6,
    },
    Cover {
        name: "slate",
        color: 0x5a6270,
        tone: 0.045,
        row: 0.66,
        width: (0.62, 0.62),
        thick: 0.085,
        slope: 0.8,
        hand: 0.25,
        cut: Cut::Slab,
        cap: 1.22,
        high: 4.6,
    },
    Cover {
        name: "straw",
        color: 0xa37a45,
        tone: 0.03,
        row: 1.25,
        width: (1.4, 2.6),
        thick: 0.46,
        slope: 0.92,
        hand: 0.6,
        cut: Cut::Straw,
        cap: 1.08,
        high: 4.6,
    },
    Cover {
        name: "board",
        color: 0x73594a,
        tone: 0.06,
        row: 0.0,
        width: (0.42, 0.66),
        thick: 0.09,
        slope: 0.62,
        hand: 0.7,
        cut: Cut::Plank,
        cap: 0.66,
        high: 4.6,
    },
    Cover {
        name: "copper",
        color: 0x5a7d74,
        tone: 0.03,
        row: 1.7,
        width: (0.95, 0.95),
        thick: 0.06,
        slope: 0.8,
        hand: 0.1,
        cut: Cut::Sheet,
        cap: 1.22,
        high: 4.6,
    },
    Cover {
        name: "violet",
        color: 0x59506d,
        tone: 0.05,
        row: 0.70,
        width: (0.66, 0.66),
        thick: 0.13,
        slope: 0.95,
        hand: 0.3,
        cut: Cut::Point,
        cap: 1.18,
        high: 4.6,
    },
    // Old split wood with moss on it.
    Cover {
        name: "moss",
        color: 0x5e6650,
        tone: 0.07,
        row: 0.95,
        width: (0.3, 0.66),
        thick: 0.13,
        slope: 0.74,
        hand: 1.0,
        cut: Cut::Split,
        cap: 0.66,
        high: 4.6,
    },
    // Small curved tiles of red clay, shaped by hand.
    Cover {
        name: "russet",
        color: 0x7a4637,
        tone: 0.035,
        row: 0.72,
        width: (0.50, 0.58),
        thick: 0.11,
        slope: 0.74,
        hand: 1.0,
        cut: Cut::Tile,
        cap: 1.1,
        high: 4.6,
    },
    // Small dark scales for the steep roofs of the rich.
    Cover {
        name: "raven",
        color: 0x4c516a,
        tone: 0.05,
        row: 0.66,
        width: (0.62, 0.62),
        thick: 0.08,
        slope: 1.4,
        hand: 0.2,
        cut: Cut::Scale,
        cap: 0.7,
        high: 6.2,
    },
    // Slates on a pointed tower.
    Cover {
        name: "spire",
        color: 0x55647c,
        tone: 0.045,
        row: 0.66,
        width: (0.62, 0.62),
        thick: 0.08,
        slope: 2.3,
        hand: 0.2,
        cut: Cut::Slab,
        cap: 1.22,
        high: 9.,
    },
];
/// What a place has done to a whole building. Every part can wear every one of them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Wear {
    #[default]
    Kept,
    Mossy,
    Snowy,
    Sandy,
    /// Black from fire, no lights, holes in the roof.
    Burnt,
    /// Left alone for long: moss, no lights, holes in the roof.
    Ruined,
}
impl Wear {
    pub fn named(name: &str) -> Option<Self> {
        Some(match name {
            "mossy" => Wear::Mossy,
            "snowy" => Wear::Snowy,
            "sandy" => Wear::Sandy,
            "burnt" => Wear::Burnt,
            "ruined" => Wear::Ruined,
            _ => return None,
        })
    }
    /// Nobody lives there.
    pub fn is_empty(self) -> bool {
        matches!(self, Wear::Burnt | Wear::Ruined)
    }
}
/// Floors, stairs and decks: name, color, tone, and part length (zero for one bed of earth).
pub static FLOORS: [(&str, u32, f32, (f32, f32)); 9] = [
    ("plank", 0x6d5645, 0.08, (2.5, 4.)),
    ("flag", 0x868583, 0.05, (1., 1.)),
    ("cobble", 0x70706f, 0.08, (0.8, 1.3)),
    ("dirt", 0x7d6653, 0.02, (0., 0.)),
    // Whatever the ground is like there: a yard may run on under a roof.
    ("bare", 0, 0., (0., 0.)),
    // Short boards across, along z, held by ropes.
    ("slats", 0x6d5645, 0.12, (0.3, 2.)),
    // Large worn slabs for a place where many meet. Flights of it join side by side into one.
    ("slab", 0xa8957a, 0.045, (1.3, 1.95)),
    // Warm waxed boards. Flights of it are closed and have handrails.
    ("oak", 0x8c623c, 0.07, (2.5, 4.)),
    // The inside of solid walls: nobody sees it.
    ("fill", 0x524d48, 0., (0., 0.)),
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
/// Lime between bricks.
pub const MORTAR: u32 = 0xa39480;
/// Old clay between round logs, only a little paler than they are.
pub const CLAY: u32 = 0x6e5a49;
pub const STONE: u32 = 0x70706f;
/// Old paint on doors and shutters.
pub const TEAL: u32 = 0x3c615f;
/// Edge boards of roofs, paler than any roof and any timber wall.
pub const EDGE: u32 = 0x9a7650;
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
