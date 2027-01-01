//! Three looks for each of the mobs that people meet in packs. Only for the eye: all of a kind
//! strike, stand and fall alike.
use super::{BOWMAN, Look, SWORDSMAN, look};
use crate::{dress::GHOST, sim::Beast};
use glam::{Vec3, vec3};
use std::{collections::BTreeMap, sync::LazyLock};

/// So many looks has each of these kinds. The first is the one of the file.
const KIN: u8 = 3;

struct Kin {
    /// Against the body that fights.
    size: f32,
    /// Parts that it has lost.
    lacks: &'static [&'static str],
    /// Parts, how gray they get and how bright each color stays.
    tints: &'static [(&'static [&'static str], f32, Vec3)],
}
const PLAIN: Kin = Kin {
    size: 1.,
    lacks: &[],
    tints: &[],
};
const COAT: &[&str] = &[
    "Body", "Cape", "Ruff", "Hackles", "Head", "Cheeks", "Jaw", "Ears", "Tail", "Legs", "Paws",
];
const BONES: &[&str] = &[
    "Ribs", "Collars", "Blades", "Spine", "Thorns", "Pelvis", "Skull", "Teeth", "Jaw", "Arms",
    "Fists", "Fingers", "Thumbs", "Legs", "Feet", "Toes",
];
const HIDE: &[&str] = &[
    "Trunk", "Neck", "Face", "Nose", "Jaw", "Ears", "Arms", "Fists", "Fingers", "Thumbs", "Legs",
    "Feet", "Toes",
];
const MANE: &[&str] = &["Pelt", "Fur", "Locks", "Hair"];

const SKIN: &[&str] = &[
    "Neck", "Blades", "Face", "Nose", "Jaw", "Ears", "Brows", "Arms", "Fists", "Fingers", "Thumbs",
    "Legs", "Feet", "Toes",
];
const SCARF: &[&str] = &["Scarf"];
const SHELL: &[&str] = &[
    "Body",
    "Head",
    "Abdomen",
    "Bands",
    "Locks",
    "Palps",
    "Femora",
    "Femora hair",
    "Tibiae",
    "Tibiae hair",
    "Feet",
];
const FUR: &[&str] = &[
    "Body", "Crest", "Tufts", "Cheeks", "Brows", "Ears", "Tail", "Legs", "Paws",
];
const DEAD: &[&str] = &[
    "Ribs", "Neck", "Face", "Nose", "Jaw", "Ears", "Arms", "Hands", "Fingers", "Thumbs", "Legs",
    "Feet", "Toes",
];
const LINEN: &[&str] = &[
    "Shirt",
    "Tail of the shirt",
    "Shroud",
    "Sleeves",
    "Trousers",
    "Windings",
];
const MUZZLE: &[&str] = &["Head", "Jaw"];
const GRAVE_CLOTH: &[&str] = &[
    "Body",
    "Skirt",
    "Tatters",
    "Tatters between",
    "Tatters aside",
    "Shroud",
    "Mantle",
    "Ends",
    "Sleeves",
    "Cuffs",
    "Sleeve rags",
];
const PALLOR: &[&str] = &["Face", "Jaw", "Neck", "Arms", "Hands", "Fingers", "Thumbs"];
const TRESSES: &[&str] = &["Hair", "Locks", "Locks between", "Side locks", "Strands"];
const VELVET: &[&str] = &[
    "Coat",
    "Edges",
    "Skirts of the coat",
    "Sleeves",
    "Cuffs",
    "Breeches",
    "Cloak",
    "Collar",
];
const PELT: &[&str] = &[
    "Body", "Neck", "Mane", "Ridge", "Ridge2", "Tufts", "Ribs", "Ribs2", "Backbone", "Head",
    "Cheeks", "Jaw", "Ears", "Arms", "Legs", "Paws", "Tail",
];
const RAGS: &[&str] = &["Trousers", "Trouser legs", "Sleeve"];
/// The coat of hoofed animals. The patches of a cow stay as they are.
const HAIR: &[&str] = &[
    "Body", "Muscles", "Head", "Jaw", "Ears", "Legs", "Wool", "Ruff", "Poll",
];
const CREST: &[&str] = &["Mane", "Forelock", "Tail", "Locks", "Beard"];

const WOOL: &[&str] = &["Body", "Fleece", "Tail"];
const FEATHERS: &[&str] = &[
    "Body", "Hackle", "Wings", "Wings2", "Quills", "Quills2", "Quills3", "Plumes", "Tail", "Tail2",
    "Tail3", "Head",
];
const PLUMAGE: &[&str] = &["Body", "Head", "Wings", "Wings2", "Legs"];
const PLATES: &[&str] = &[
    "Shell", "Teeth", "Arms", "Claws", "Fingers", "Femora", "Femora 2", "Shanks", "Shanks 2",
];

/// A gray one that is large, and a dark one that is lean.
const WOLVES: [Kin; 3] = [
    PLAIN,
    Kin {
        size: 1.07,
        lacks: &[],
        tints: &[(COAT, 0.72, vec3(1.2, 1.12, 1.))],
    },
    Kin {
        size: 0.94,
        lacks: &[],
        tints: &[(COAT, 0.35, vec3(0.5, 0.47, 0.5))],
    },
];
/// One bleached and bareheaded, and one that has lain in wet earth and lost its cape.
const SWORDSMEN: [Kin; 3] = [
    PLAIN,
    Kin {
        size: 1.05,
        lacks: &["Helmet", "Crest", "Cape"],
        tints: &[(BONES, 0.35, vec3(1.28, 1.24, 1.1))],
    },
    Kin {
        size: 0.95,
        lacks: &["Crest", "Pauldron", "Tabard"],
        tints: &[(BONES, 0.1, vec3(0.62, 0.68, 0.6))],
    },
];
const BOWMEN: [Kin; 3] = [
    PLAIN,
    Kin {
        size: 1.04,
        lacks: &["Hood", "Pauldron"],
        tints: &[(BONES, 0.35, vec3(1.28, 1.24, 1.1))],
    },
    Kin {
        size: 0.95,
        lacks: &["Cape", "Breastplate"],
        tints: &[(BONES, 0.1, vec3(0.62, 0.68, 0.6))],
    },
];
/// A gray one from the rocks, and a ruddy young one without a trophy.
const OGRES: [Kin; 3] = [
    PLAIN,
    Kin {
        size: 1.06,
        lacks: &["Knot"],
        tints: &[
            (HIDE, 0.68, vec3(1.02, 0.96, 0.8)),
            (MANE, 0.6, vec3(1.9, 1.75, 1.5)),
        ],
    },
    Kin {
        size: 0.93,
        lacks: &["Skull", "Horns"],
        tints: &[
            (HIDE, 0., vec3(1.02, 0.8, 0.78)),
            (MANE, 0., vec3(1.9, 1.15, 0.75)),
        ],
    },
];

/// An ashen one that has lost its bristles and thrown its small knives, and a dark lean one
/// without armor.
const GOBLINS: [Kin; 3] = [
    PLAIN,
    Kin {
        size: 1.07,
        lacks: &["Hair", "Pouch", "Knives"],
        tints: &[
            (SKIN, 0.45, vec3(1.15, 1.08, 1.02)),
            (SCARF, 0.3, vec3(1.15, 1.2, 0.9)),
        ],
    },
    Kin {
        size: 0.92,
        lacks: &["Plate", "Pelt", "Scraps"],
        tints: &[
            (SKIN, 0.2, vec3(0.94, 0.84, 0.76)),
            (SCARF, 0.3, vec3(0.8, 0.7, 0.7)),
        ],
    },
];
/// A gray one that is large, and a dark one that is lean.
const SPIDERS: [Kin; 3] = [
    PLAIN,
    Kin {
        size: 1.07,
        lacks: &[],
        tints: &[(SHELL, 0.6, vec3(1.42, 1.2, 0.78))],
    },
    Kin {
        size: 0.93,
        lacks: &[],
        tints: &[(SHELL, 0.4, vec3(0.52, 0.42, 0.4))],
    },
];
/// A silver one that is old and large, and a black one.
const BEARS: [Kin; 3] = [
    PLAIN,
    Kin {
        size: 1.05,
        lacks: &[],
        tints: &[
            (FUR, 0.55, vec3(1.7, 1.48, 1.05)),
            (MUZZLE, 0.5, vec3(1.5, 1.32, 1.)),
        ],
    },
    Kin {
        size: 0.94,
        lacks: &[],
        tints: &[
            (FUR, 0.4, vec3(0.52, 0.46, 0.46)),
            (MUZZLE, 0.3, vec3(0.68, 0.62, 0.58)),
        ],
    },
];

/// One in earthy linen with hardly any hair left, and one whom the marsh kept, green and dark.
const GHOSTS: [Kin; 3] = [
    PLAIN,
    Kin {
        size: 1.06,
        lacks: &["Locks", "Locks between", "Side locks"],
        tints: &[
            (GRAVE_CLOTH, 0.4, vec3(1.02, 0.86, 0.68)),
            (PALLOR, 0.4, vec3(1.1, 1.02, 0.9)),
        ],
    },
    Kin {
        size: 0.94,
        lacks: &["Mantle", "Ends"],
        tints: &[
            (GRAVE_CLOTH, 0.2, vec3(0.5, 0.7, 0.62)),
            (PALLOR, 0.2, vec3(0.82, 1., 0.9)),
            (TRESSES, 0.2, vec3(0.6, 0.62, 0.5)),
        ],
    },
];
/// A white-haired one in rusty brown, and a dark-haired one in moldy green without a neckcloth.
const VAMPIRES: [Kin; 3] = [
    PLAIN,
    Kin {
        size: 1.04,
        lacks: &[],
        tints: &[
            (VELVET, 0.2, vec3(1.7, 1.25, 0.86)),
            (TRESSES, 0.5, vec3(2.2, 2.2, 2.1)),
        ],
    },
    Kin {
        size: 0.96,
        lacks: &["Fall", "Strands"],
        tints: &[
            (VELVET, 0.3, vec3(0.92, 1.25, 0.98)),
            (TRESSES, 0.2, vec3(0.32, 0.3, 0.3)),
        ],
    },
];
/// A gray one that is old and large, and a ruddy lean one with less left of its clothes.
const WEREWOLVES: [Kin; 3] = [
    PLAIN,
    Kin {
        size: 1.05,
        lacks: &["Sleeve"],
        tints: &[
            (PELT, 0.7, vec3(2.2, 2.15, 2.05)),
            (RAGS, 0.4, vec3(0.6, 0.62, 0.7)),
        ],
    },
    Kin {
        size: 0.95,
        lacks: &["Trouser legs"],
        tints: &[
            (PELT, 0., vec3(1.5, 0.98, 0.72)),
            (RAGS, 0.2, vec3(0.7, 0.8, 0.66)),
        ],
    },
];

/// A black one, and a yellow dun with a dark mane. None is pale: that is the unicorn.
/// Whoever carries a rider keeps its size, or the rider would float.
const HORSES: [Kin; 3] = [
    PLAIN,
    Kin {
        size: 1.,
        lacks: &[],
        tints: &[
            (HAIR, 0.45, vec3(0.36, 0.38, 0.44)),
            (CREST, 0.5, vec3(0.6, 0.62, 0.7)),
        ],
    },
    Kin {
        size: 1.,
        lacks: &[],
        tints: &[(HAIR, 0., vec3(1.8, 3., 2.8))],
    },
];
/// A dark brown one, and a light gray one.
const DONKEYS: [Kin; 3] = [
    PLAIN,
    Kin {
        size: 1.,
        lacks: &[],
        tints: &[(HAIR, 0., vec3(0.5, 0.4, 0.34))],
    },
    Kin {
        size: 1.,
        lacks: &[],
        tints: &[(HAIR, 0.6, vec3(2.1, 2.05, 1.95))],
    },
];
/// A dark brown one, and a red one. A pale one would be lost on sand.
const CAMELS: [Kin; 3] = [
    PLAIN,
    Kin {
        size: 1.,
        lacks: &[],
        tints: &[
            (HAIR, 0.05, vec3(0.42, 0.36, 0.34)),
            (CREST, 0., vec3(0.6, 0.55, 0.52)),
        ],
    },
    Kin {
        size: 1.,
        lacks: &[],
        tints: &[
            (HAIR, 0., vec3(0.85, 0.6, 0.46)),
            (CREST, 0., vec3(0.9, 0.68, 0.55)),
        ],
    },
];
/// A gray one, and a dark one.
const IBEXES: [Kin; 3] = [
    PLAIN,
    Kin {
        size: 1.,
        lacks: &[],
        tints: &[(HAIR, 0.6, vec3(1.4, 1.34, 1.24))],
    },
    Kin {
        size: 1.,
        lacks: &["Beard"],
        tints: &[(HAIR, 0.1, vec3(0.52, 0.42, 0.36))],
    },
];
/// A black one, and a yellow one.
const COWS: [Kin; 3] = [
    PLAIN,
    Kin {
        size: 1.04,
        lacks: &[],
        tints: &[(HAIR, 0.7, vec3(0.5, 0.48, 0.5))],
    },
    Kin {
        size: 0.96,
        lacks: &[],
        tints: &[(HAIR, 0.1, vec3(2.0, 2.5, 2.1))],
    },
];
/// A gray old one, and a red one whose antlers have no tines yet.
const STAGS: [Kin; 3] = [
    PLAIN,
    Kin {
        size: 1.04,
        lacks: &[],
        tints: &[
            (HAIR, 0.55, vec3(0.95, 0.92, 0.88)),
            (CREST, 0.4, vec3(0.9, 0.88, 0.86)),
        ],
    },
    Kin {
        size: 0.92,
        lacks: &["Tines"],
        tints: &[
            (HAIR, 0.0, vec3(1.35, 1.2, 1.05)),
            (CREST, 0.0, vec3(1.5, 1.3, 1.1)),
        ],
    },
];
/// A gray one, and the black one of the flock.
const SHEEP: [Kin; 3] = [
    PLAIN,
    Kin {
        size: 1.05,
        lacks: &[],
        tints: &[(WOOL, 0.7, vec3(0.62, 0.6, 0.6))],
    },
    Kin {
        size: 0.93,
        lacks: &["Horns"],
        tints: &[(WOOL, 0.4, vec3(0.17, 0.14, 0.13))],
    },
];
/// A dark one, and a sandy one.
const GOATS: [Kin; 3] = [
    PLAIN,
    Kin {
        size: 1.05,
        lacks: &[],
        tints: &[
            (HAIR, 0.3, vec3(0.42, 0.38, 0.36)),
            (CREST, 0.3, vec3(0.5, 0.46, 0.44)),
        ],
    },
    Kin {
        size: 0.94,
        lacks: &[],
        tints: &[
            (HAIR, 0.1, vec3(1.7, 1.35, 1.)),
            (CREST, 0.0, vec3(1.2, 1.05, 0.85)),
        ],
    },
];
/// A white one, and a black one. The comb stays red.
const CHICKENS: [Kin; 3] = [
    PLAIN,
    Kin {
        size: 1.04,
        lacks: &[],
        tints: &[(FEATHERS, 0.85, vec3(3.2, 3.1, 2.8))],
    },
    Kin {
        size: 0.96,
        lacks: &[],
        tints: &[(FEATHERS, 0.7, vec3(0.32, 0.33, 0.38))],
    },
];
/// A light one, and a brown one.
const PIGEONS: [Kin; 3] = [
    PLAIN,
    Kin {
        size: 1.03,
        lacks: &[],
        tints: &[(FEATHERS, 0.6, vec3(2.4, 2.3, 2.2))],
    },
    Kin {
        size: 0.97,
        lacks: &[],
        tints: &[(FEATHERS, 0.5, vec3(1.5, 1., 0.72))],
    },
];
/// A green one, and a yellow one.
const PARROTS: [Kin; 3] = [
    PLAIN,
    Kin {
        size: 1.04,
        lacks: &[],
        tints: &[(PLUMAGE, 0.0, vec3(0.32, 3.6, 1.1))],
    },
    Kin {
        size: 0.96,
        lacks: &[],
        tints: &[(PLUMAGE, 0.0, vec3(1.7, 5., 0.7))],
    },
];
/// A wine red one with a warm shell, and a pale one from the sand.
const CRABS: [Kin; 3] = [
    PLAIN,
    Kin {
        size: 1.05,
        lacks: &[],
        tints: &[(PLATES, 0., vec3(0.78, 0.33, 0.5))],
    },
    Kin {
        size: 0.95,
        lacks: &[],
        tints: &[(PLATES, 0.25, vec3(1.45, 1.35, 1.2))],
    },
];

/// Which look this body has. Everybody sees the same.
pub(super) fn of(i: usize) -> u8 {
    ((i & !GHOST) % usize::from(KIN)) as u8
}
fn all(kind: Beast, bow: bool) -> Option<&'static [Kin; 3]> {
    Some(match kind {
        Beast::Wolf => &WOLVES,
        Beast::Skeleton if bow => &BOWMEN,
        Beast::Skeleton => &SWORDSMEN,
        Beast::Ogre => &OGRES,
        Beast::Goblin => &GOBLINS,
        Beast::Spider => &SPIDERS,
        Beast::Bear => &BEARS,
        Beast::Zombie => &ZOMBIES,
        Beast::Ghost => &GHOSTS,
        Beast::Vampire => &VAMPIRES,
        Beast::Werewolf => &WEREWOLVES,
        Beast::Horse => &HORSES,
        Beast::Donkey => &DONKEYS,
        Beast::Camel => &CAMELS,
        Beast::Ibex => &IBEXES,
        Beast::Cow => &COWS,
        Beast::Stag => &STAGS,
        Beast::Sheep => &SHEEP,
        Beast::Goat => &GOATS,
        Beast::Chicken => &CHICKENS,
        Beast::Pigeon => &PIGEONS,
        Beast::Parrot => &PARROTS,
        Beast::Crab => &CRABS,
        _ => return None,
    })
}
/// A farmer in his shroud, a soldier in what is left of his mail, and a drowned one.
const ZOMBIES: [Kin; 3] = [
    PLAIN,
    Kin {
        size: 1.08,
        lacks: &["Weed", "Shroud", "Rope end"],
        tints: &[
            (DEAD, 0.3, vec3(1.04, 0.98, 0.9)),
            (LINEN, 0.2, vec3(0.62, 0.42, 0.38)),
        ],
    },
    Kin {
        size: 0.93,
        lacks: &["Mail", "Plate", "Helm"],
        tints: &[
            (DEAD, 0.1, vec3(0.56, 0.76, 0.74)),
            (LINEN, 0.3, vec3(0.32, 0.44, 0.46)),
        ],
    },
];
pub(super) fn size(kind: Beast, which: u8) -> f32 {
    all(kind, false).map_or(1., |k| k[usize::from(which)].size)
}
impl Beast {
    /// All looks besides the first of each kind, with a bow or without. A goblin with a `bow`
    /// has thrown its knife.
    pub fn kin() -> impl Iterator<Item = ((Self, bool, u8), &'static Look)> {
        LOOKS.iter().map(|(k, l)| (*k, l))
    }
}
pub(super) fn other(kind: Beast, bow: bool, which: u8) -> Option<&'static Look> {
    LOOKS.get(&(kind, bow, which))
}
static LOOKS: LazyLock<BTreeMap<(Beast, bool, u8), Look>> = LazyLock::new(|| {
    let kinds = [
        (Beast::Wolf, false),
        (Beast::Skeleton, false),
        (Beast::Skeleton, true),
        (Beast::Ogre, false),
        (Beast::Goblin, false),
        (Beast::Goblin, true),
        (Beast::Spider, false),
        (Beast::Bear, false),
        (Beast::Zombie, false),
        (Beast::Ghost, false),
        (Beast::Vampire, false),
        (Beast::Werewolf, false),
        (Beast::Horse, false),
        (Beast::Donkey, false),
        (Beast::Camel, false),
        (Beast::Ibex, false),
        (Beast::Cow, false),
        (Beast::Stag, false),
        (Beast::Sheep, false),
        (Beast::Goat, false),
        (Beast::Chicken, false),
        (Beast::Pigeon, false),
        (Beast::Parrot, false),
        (Beast::Crab, false),
    ];
    let each = kinds
        .into_iter()
        .flat_map(|(kind, bow)| (1..KIN).map(move |n| (kind, bow, n)));
    each.map(|(kind, bow, n)| {
        let kin = &all(kind, bow).unwrap()[usize::from(n)];
        let held: &[&str] = match kind {
            Beast::Skeleton if bow => &SWORDSMAN,
            Beast::Skeleton => &BOWMAN,
            Beast::Goblin if bow => &["Knife"],
            _ => &[],
        };
        let keep = |part: &str| !held.contains(&part) && !kin.lacks.contains(&part);
        let tint = |part: &str, c: [f32; 3]| {
            let Some((_, gray, by)) = kin.tints.iter().find(|t| t.0.contains(&part)) else {
                return c;
            };
            let c = Vec3::from(c);
            let light = c.dot(vec3(0.2126, 0.7152, 0.0722));
            (c.lerp(Vec3::splat(light), *gray) * *by)
                .min(Vec3::splat(0.8))
                .to_array()
        };
        ((kind, bow, n), look(kind.file(), kind.model(), keep, tint))
    })
    .collect()
});
