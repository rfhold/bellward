//! Item catalog, equipment and the loose items on the ground.
//! Models are matched by catalog index only; nothing here loads a mesh.
use super::{Actor, Body, land::depth, play::Action};
use glam::{Vec2, vec2};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    Main,
    Off,
    /// Main hand if it is free, otherwise the off hand.
    Either,
    /// Fills the main and off hand.
    Both,
    Ammo,
    Head,
    Chest,
    Legs,
    Feet,
    Hands,
    Cape,
    Ring,
    Necklace,
    /// Counted in the pack, never worn.
    Pack,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Sword,
    Knife,
    Bow,
    Arrow,
    Staff,
    Wand,
    Book,
    Shield,
    Axe,
    Pick,
    Helm,
    Cuirass,
    Greaves,
    Boots,
    Gloves,
    Cape,
    Ring,
    Necklace,
    Rune,
    Tablet,
    Potion,
    Material,
    Bar,
    Gem,
}

#[derive(Clone, Copy, Debug)]
pub struct Item {
    pub id: &'static str,
    pub name: &'static str,
    pub slot: Slot,
    pub kind: Kind,
    /// 1 bronze or plain, 2 iron, 3 steel, 4 mithril, 5 adamant.
    pub tier: u8,
}
const fn item(id: &'static str, name: &'static str, slot: Slot, kind: Kind, tier: u8) -> Item {
    Item {
        id,
        name,
        slot,
        kind,
        tier,
    }
}

/// Sorted by ID. A catalog index is stable for as long as the ID set is.
pub const ITEMS: [Item; 114] = [
    item("A01", "Bronze short sword", Slot::Main, Kind::Sword, 1),
    item("A02", "Iron sword", Slot::Main, Kind::Sword, 2),
    item("A03", "Steel side sword", Slot::Main, Kind::Sword, 3),
    item("A04", "Mithril scimitar", Slot::Main, Kind::Sword, 4),
    item("A05", "Adamant estoc", Slot::Main, Kind::Sword, 5),
    item("B01", "Bronze knife", Slot::Either, Kind::Knife, 1),
    item("B02", "Iron knife", Slot::Either, Kind::Knife, 2),
    item("B03", "Steel knife", Slot::Either, Kind::Knife, 3),
    item("B04", "Mithril knife", Slot::Either, Kind::Knife, 4),
    item("B05", "Adamant knife", Slot::Either, Kind::Knife, 5),
    item("C01", "Yew bow", Slot::Both, Kind::Bow, 1),
    item("C02", "Bone bow", Slot::Both, Kind::Bow, 3),
    item("C03", "Ancient bow", Slot::Both, Kind::Bow, 5),
    item("D01", "Bronze arrow", Slot::Ammo, Kind::Arrow, 1),
    item("D02", "Iron arrow", Slot::Ammo, Kind::Arrow, 2),
    item("D03", "Steel arrow", Slot::Ammo, Kind::Arrow, 3),
    item("D04", "Mithril arrow", Slot::Ammo, Kind::Arrow, 4),
    item("D05", "Adamant arrow", Slot::Ammo, Kind::Arrow, 5),
    item("E01", "Knotwood staff", Slot::Both, Kind::Staff, 1),
    item("E02", "Pearl staff", Slot::Both, Kind::Staff, 2),
    item("E03", "Sun staff", Slot::Both, Kind::Staff, 3),
    item("E04", "Jade staff", Slot::Both, Kind::Staff, 4),
    item("F01", "Rowan wand", Slot::Main, Kind::Wand, 1),
    item("F02", "Ivory wand", Slot::Main, Kind::Wand, 2),
    item("F03", "Amethyst wand", Slot::Main, Kind::Wand, 3),
    item("G01", "Quill book", Slot::Off, Kind::Book, 1),
    item("G02", "Herbal", Slot::Off, Kind::Book, 1),
    item("G03", "Clasped book", Slot::Off, Kind::Book, 1),
    item("H01", "Oak buckler", Slot::Off, Kind::Shield, 1),
    item("H02", "Ironbound shield", Slot::Off, Kind::Shield, 2),
    item("H03", "Steel shield", Slot::Off, Kind::Shield, 3),
    item("H04", "Mithril shield", Slot::Off, Kind::Shield, 4),
    item("H05", "Adamant shield", Slot::Off, Kind::Shield, 5),
    item("I01", "Wood axe", Slot::Both, Kind::Axe, 1),
    item("I02", "Pickaxe", Slot::Both, Kind::Pick, 1),
    item("J01", "Bronze kettle helm", Slot::Head, Kind::Helm, 1),
    item("J02", "Iron barred helm", Slot::Head, Kind::Helm, 2),
    item("J03", "Steel helm", Slot::Head, Kind::Helm, 3),
    item("J04", "Mithril helm", Slot::Head, Kind::Helm, 4),
    item("J05", "Adamant helm", Slot::Head, Kind::Helm, 5),
    item("J06", "Wizard hat", Slot::Head, Kind::Helm, 1),
    item("J07", "Leather coif", Slot::Head, Kind::Helm, 1),
    item("K01", "Bronze cuirass", Slot::Chest, Kind::Cuirass, 1),
    item("K02", "Iron cuirass", Slot::Chest, Kind::Cuirass, 2),
    item("K03", "Steel cuirass", Slot::Chest, Kind::Cuirass, 3),
    item("K04", "Mithril cuirass", Slot::Chest, Kind::Cuirass, 4),
    item("K05", "Adamant cuirass", Slot::Chest, Kind::Cuirass, 5),
    item("K06", "Linen wrap", Slot::Chest, Kind::Cuirass, 1),
    item("K07", "Leather jerkin", Slot::Chest, Kind::Cuirass, 1),
    item("L01", "Bronze greaves", Slot::Legs, Kind::Greaves, 1),
    item("L02", "Iron greaves", Slot::Legs, Kind::Greaves, 2),
    item("L03", "Steel greaves", Slot::Legs, Kind::Greaves, 3),
    item("L04", "Mithril greaves", Slot::Legs, Kind::Greaves, 4),
    item("L05", "Adamant greaves", Slot::Legs, Kind::Greaves, 5),
    item("L06", "Linen trousers", Slot::Legs, Kind::Greaves, 1),
    item("L07", "Leather trousers", Slot::Legs, Kind::Greaves, 1),
    item("M01", "Trail boots", Slot::Feet, Kind::Boots, 1),
    item("M02", "Riding boots", Slot::Feet, Kind::Boots, 1),
    item("M03", "Fleece boots", Slot::Feet, Kind::Boots, 1),
    item("M04", "Steel boots", Slot::Feet, Kind::Boots, 3),
    item("M05", "Moss boots", Slot::Feet, Kind::Boots, 1),
    item("N01", "Leather gloves", Slot::Hands, Kind::Gloves, 1),
    item("N02", "Iron gloves", Slot::Hands, Kind::Gloves, 2),
    item("N03", "Moss gloves", Slot::Hands, Kind::Gloves, 1),
    item("O01", "Reed cape", Slot::Cape, Kind::Cape, 1),
    item("O02", "Leaf cape", Slot::Cape, Kind::Cape, 1),
    item("O03", "Plum cape", Slot::Cape, Kind::Cape, 1),
    item("O04", "Lined cape", Slot::Cape, Kind::Cape, 1),
    item("P01", "Sun signet", Slot::Ring, Kind::Ring, 1),
    item("P02", "Iron band", Slot::Ring, Kind::Ring, 2),
    item("P03", "Leaf band", Slot::Ring, Kind::Ring, 1),
    item("P04", "Braided ring", Slot::Ring, Kind::Ring, 1),
    item("P05", "Crown ring", Slot::Ring, Kind::Ring, 1),
    item("P06", "Pearl ring", Slot::Ring, Kind::Ring, 1),
    item("P07", "Folded ring", Slot::Ring, Kind::Ring, 1),
    item("P08", "Amethyst signet", Slot::Ring, Kind::Ring, 1),
    item("Q01", "Twin seeds", Slot::Necklace, Kind::Necklace, 1),
    item("Q02", "Three leaves", Slot::Necklace, Kind::Necklace, 1),
    item("Q03", "Twin bells", Slot::Necklace, Kind::Necklace, 1),
    item("Q04", "Single leaf", Slot::Necklace, Kind::Necklace, 1),
    item("Q05", "Golden seed", Slot::Necklace, Kind::Necklace, 1),
    item("Q06", "Moon pendant", Slot::Necklace, Kind::Necklace, 1),
    item("Q07", "Sapphire drop", Slot::Necklace, Kind::Necklace, 1),
    item("R01", "Arcane rune", Slot::Pack, Kind::Rune, 1),
    item("R02", "Fire rune", Slot::Pack, Kind::Rune, 1),
    item("R03", "Ice rune", Slot::Pack, Kind::Rune, 1),
    item("R04", "Life rune", Slot::Pack, Kind::Rune, 1),
    item("R05", "Wind rune", Slot::Pack, Kind::Rune, 1),
    item("S01", "Gate teleport tablet", Slot::Pack, Kind::Tablet, 1),
    item("S02", "Bridge teleport tablet", Slot::Pack, Kind::Tablet, 1),
    item("S03", "Tower teleport tablet", Slot::Pack, Kind::Tablet, 1),
    item("S04", "Peaks teleport tablet", Slot::Pack, Kind::Tablet, 1),
    item("S05", "Shrine teleport tablet", Slot::Pack, Kind::Tablet, 1),
    item("T01", "Health potion", Slot::Pack, Kind::Potion, 1),
    item("T02", "Stamina potion", Slot::Pack, Kind::Potion, 1),
    item("U01", "Hemp rope", Slot::Pack, Kind::Material, 1),
    item("U02", "Hide rope", Slot::Pack, Kind::Material, 1),
    item("U03", "Dragonhide", Slot::Pack, Kind::Material, 1),
    item("U04", "Stag leather", Slot::Pack, Kind::Material, 1),
    item("U05", "Log", Slot::Pack, Kind::Material, 1),
    item("U06", "Stone", Slot::Pack, Kind::Material, 1),
    item("V01", "Gold bar", Slot::Pack, Kind::Bar, 1),
    item("V02", "Silver bar", Slot::Pack, Kind::Bar, 1),
    item("V03", "Platinum bar", Slot::Pack, Kind::Bar, 1),
    item("V04", "Iron bar", Slot::Pack, Kind::Bar, 2),
    item("V05", "Mithril bar", Slot::Pack, Kind::Bar, 4),
    item("V06", "Bronze bar", Slot::Pack, Kind::Bar, 1),
    item("V07", "Steel bar", Slot::Pack, Kind::Bar, 3),
    item("V08", "Adamant bar", Slot::Pack, Kind::Bar, 5),
    item("W01", "Ruby", Slot::Pack, Kind::Gem, 1),
    item("W02", "Diamond", Slot::Pack, Kind::Gem, 1),
    item("W03", "Sapphire", Slot::Pack, Kind::Gem, 1),
    item("W04", "Emerald", Slot::Pack, Kind::Gem, 1),
    item("W05", "Amethyst", Slot::Pack, Kind::Gem, 1),
];

/// Catalog index of an item ID.
pub fn index(id: &str) -> Option<u8> {
    ITEMS
        .binary_search_by(|item| item.id.cmp(id))
        .ok()
        .map(|i| i as u8)
}

/// Weapon damage by tier. Tier 1 is the original damage.
pub const TIER_DAMAGE: [f32; 5] = [1., 1.15, 1.3, 1.45, 1.6];
/// Percent of a weapon hit stopped per tier: head, chest, legs, feet, hands.
pub const ARMOR: [f32; 5] = [1.2, 2.4, 1.8, 0.6, 0.6];

pub fn tier_damage(tier: u8) -> f32 {
    TIER_DAMAGE[usize::from(tier.clamp(1, 5)) - 1]
}

/// Order of `Gear::worn`.
pub const MAIN: usize = 0;
pub const OFF: usize = 1;
pub const AMMO: usize = 2;
pub const HEAD: usize = 3;
pub const CHEST: usize = 4;
pub const LEGS: usize = 5;
pub const FEET: usize = 6;
pub const HANDS: usize = 7;
pub const CAPE: usize = 8;
pub const RING: usize = 9;
pub const NECKLACE: usize = 10;
/// Appended so that the older slots keep their places.
pub const RING2: usize = 11;
/// The two ring slots, in the order of their keys.
pub const RINGS: [usize; 2] = [RING, RING2];
/// The ring that lets its wearer blink.
pub const BLINK_RING: &str = "P08";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Gear {
    /// Catalog index per worn slot. A two-handed item appears in both hands.
    pub worn: [Option<u8>; 12],
    /// Catalog index and count.
    pub pack: Vec<(u8, u16)>,
}
impl Gear {
    pub fn item(&self, slot: usize) -> Option<&'static Item> {
        self.worn[slot].map(|i| &ITEMS[usize::from(i)])
    }
    pub fn holds(&self, slot: usize, kind: Kind) -> bool {
        self.item(slot).is_some_and(|item| item.kind == kind)
    }
    pub fn two_handed(&self) -> bool {
        self.item(MAIN).is_some_and(|item| item.slot == Slot::Both)
    }
    /// What a mouse button does with no element queued: 0 main hand, 1 off hand.
    pub fn action(&self, hand: usize) -> Option<Action> {
        if hand == OFF && self.holds(MAIN, Kind::Bow) {
            return None;
        }
        Some(match self.item(hand).map(|item| item.kind) {
            Some(Kind::Sword) => Action::Sword,
            Some(Kind::Knife) => Action::Knife,
            Some(Kind::Axe) => Action::Axe,
            Some(Kind::Pick) => Action::Pick,
            Some(Kind::Staff) => Action::Staff,
            Some(Kind::Wand) => Action::Wand,
            Some(Kind::Bow) => Action::Bow,
            Some(Kind::Shield) => Action::Block,
            _ => Action::Punch,
        })
    }
    /// The hand that performs an action, preferring the requested one.
    pub(crate) fn hand_for(&self, action: Action, off: bool) -> Option<usize> {
        if action == Action::Bow && self.worn[AMMO].is_none() {
            return None;
        }
        let order = if off { [OFF, MAIN] } else { [MAIN, OFF] };
        let hand = order
            .into_iter()
            .find(|&hand| self.action(hand) == Some(action))?;
        Some(if self.two_handed() { MAIN } else { hand })
    }
    /// Whether the ring in this ring slot, 0 or 1, lets its wearer blink.
    pub fn blinks(&self, ring: usize) -> bool {
        RINGS
            .get(ring)
            .and_then(|&slot| self.item(slot))
            .is_some_and(|item| item.id == BLINK_RING)
    }
    /// Fraction of a weapon hit that armor stops, at most a third.
    pub fn protection(&self) -> f32 {
        (HEAD..=HANDS)
            .filter_map(|slot| Some(ARMOR[slot - HEAD] * f32::from(self.item(slot)?.tier)))
            .sum::<f32>()
            * 0.01
    }
    pub fn count(&self, item: u8) -> u16 {
        self.pack
            .iter()
            .find(|(i, _)| *i == item)
            .map_or(0, |(_, n)| *n)
    }
    pub(crate) fn spend(&mut self, item: u8) -> bool {
        let Some(at) = self.pack.iter().position(|(i, _)| *i == item) else {
            return false;
        };
        self.pack[at].1 -= 1;
        if self.pack[at].1 == 0 {
            self.pack.remove(at);
        }
        true
    }
    fn lift(&mut self, slot: usize) -> Option<u8> {
        if slot <= OFF && self.two_handed() {
            self.worn[OFF] = None;
            return self.worn[MAIN].take();
        }
        self.worn[slot].take()
    }
    /// Put an item on or in the pack. Returns whatever it displaced.
    pub fn equip(&mut self, index: u8) -> Vec<u8> {
        let slot = match ITEMS[usize::from(index)].slot {
            Slot::Pack => {
                match self.pack.iter_mut().find(|(i, _)| *i == index) {
                    Some((_, n)) => *n = n.saturating_add(1),
                    None => self.pack.push((index, 1)),
                }
                return vec![];
            }
            Slot::Both => {
                let old = [MAIN, OFF].into_iter().filter_map(|s| self.lift(s));
                let old = old.collect();
                self.worn[MAIN] = Some(index);
                self.worn[OFF] = Some(index);
                return old;
            }
            Slot::Either if self.worn[MAIN].is_none() || self.two_handed() => MAIN,
            Slot::Either | Slot::Off => OFF,
            Slot::Main => MAIN,
            Slot::Ammo => AMMO,
            Slot::Head => HEAD,
            Slot::Chest => CHEST,
            Slot::Legs => LEGS,
            Slot::Feet => FEET,
            Slot::Hands => HANDS,
            Slot::Cape => CAPE,
            Slot::Ring if self.worn[RING].is_some() && self.worn[RING2].is_none() => RING2,
            Slot::Ring => RING,
            Slot::Necklace => NECKLACE,
        };
        let old = self.lift(slot);
        self.worn[slot] = Some(index);
        old.into_iter().collect()
    }
    /// Let go of one chosen item, worn or packed.
    pub(crate) fn drop_pick(&mut self, pick: Pick) -> Option<u8> {
        match pick {
            Pick::DropWorn(slot) if slot < self.worn.len() => self.lift(slot),
            Pick::DropPack(item) => self.spend(item).then_some(item),
            _ => None,
        }
    }
    /// Let go of the main hand item, or the off hand item if the main hand is empty.
    pub fn drop_held(&mut self) -> Option<u8> {
        self.lift(MAIN).or_else(|| self.lift(OFF))
    }
}

/// One item chosen in the pack screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pick {
    /// Drop from a `Gear::worn` slot.
    DropWorn(usize),
    /// Drop one of a counted catalog item.
    DropPack(u8),
    /// Drink one of a counted catalog item.
    Drink(u8),
}

/// A loose item lying on the ground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Loose {
    pub item: u8,
    pub at: Vec2,
}
pub const PICKUP_REACH: f32 = 1.25;
pub const ITEM_GAP: f32 = 0.6;

/// First ID letter, first position and spacing of each group.
const ROWS: [(&str, Vec2, f32); 23] = [
    ("A", vec2(-6.3, 2.85), 0.7),
    ("B", vec2(-2.7, 3.05), 0.62),
    ("F", vec2(0.6, 3.05), 0.65),
    ("G", vec2(3.75, 3.2), 0.65),
    ("I", vec2(5.9, 3.05), 0.85),
    ("E", vec2(-6.3, 4.42), 0.7),
    ("C", vec2(-3.3, 4.4), 0.8),
    ("D", vec2(-0.8, 4.4), 0.62),
    ("H", vec2(2.7, 4.4), 0.8),
    ("J", vec2(-6.3, 5.92), 0.65),
    ("K", vec2(-1.4, 5.75), 0.8),
    ("M", vec2(4.3, 5.75), 0.65),
    ("L", vec2(-6.3, 6.97), 0.75),
    ("O", vec2(-0.8, 6.97), 1.),
    ("N", vec2(3.2, 6.97), 0.65),
    ("T", vec2(5.5, 6.97), 0.65),
    ("P", vec2(-6.3, 7.95), 0.62),
    ("Q", vec2(-1., 7.95), 0.62),
    ("R", vec2(3.7, 7.95), 0.62),
    ("S", vec2(-6.3, 8.7), 0.62),
    ("U", vec2(-2.8, 8.7), 0.75),
    ("V", vec2(1.9, 8.7), 0.62),
    ("W", vec2(-6.3, 9.4), 0.62),
];

/// Where the blink ring lies: by itself, a few steps from the start.
pub(crate) const BLINK_RING_AT: Vec2 = vec2(0.9, 1.7);

/// Every item once, grouped by kind south of the start.
pub fn layout() -> Vec<Loose> {
    let mut all: Vec<_> = ROWS
        .into_iter()
        .flat_map(|(letter, start, gap)| {
            (0..ITEMS.len())
                .filter(move |&i| ITEMS[i].id.starts_with(letter))
                .enumerate()
                .map(move |(n, i)| Loose {
                    item: i as u8,
                    at: start + Vec2::X * (gap * n as f32),
                })
        })
        .collect();
    all.sort_by_key(|l| l.item);
    all[usize::from(index(BLINK_RING).unwrap())].at = BLINK_RING_AT;
    all
}

pub(crate) fn clear(at: Vec2, actors: &[Actor]) -> bool {
    at.abs().max_element() < 20.
        && depth(at) == 0.
        && !actors
            .iter()
            .any(|a| a.kind != Body::Person && a.at.distance(at) < a.radius() + 0.3)
}

/// The closest free spot to `at`, so dropped items never pile up.
pub(crate) fn settle(items: &mut Vec<Loose>, item: u8, at: Vec2, actors: &[Actor]) {
    let spot = (0..400)
        .map(|i| at + Vec2::from_angle(i as f32 * 2.4) * (0.17 * (i as f32).sqrt()))
        .find(|&p| clear(p, actors) && items.iter().all(|l| l.at.distance(p) >= ITEM_GAP))
        .unwrap_or(at);
    items.push(Loose { item, at: spot });
}

/// Starting equipment of the five other Keepers.
pub(super) const OUTFITS: [&[&str]; 5] = [
    &["A01", "B01", "J03", "K03", "L03", "M04", "N02", "O03"],
    &["E02", "J06", "K06", "L06", "M03", "O01", "P06", "Q06"],
    &["C01", "D02", "J07", "K07", "L07", "M01", "N01", "O02"],
    &["A04", "H04", "J04", "K04", "L04", "M02", "N03", "Q07"],
    &["I01", "J01", "K01", "L01", "M05", "O04", "P01", "Q03"],
];

#[cfg(test)]
mod tests {
    use super::*;

    fn gear(ids: &[&str]) -> Gear {
        let mut g = Gear::default();
        for id in ids {
            g.equip(index(id).unwrap());
        }
        g
    }
    fn hands(g: &Gear) -> [Option<&str>; 2] {
        [MAIN, OFF].map(|s| g.item(s).map(|i| i.id))
    }

    #[test]
    fn catalog_is_sorted_and_the_layout_places_each_item_once() {
        assert!(ITEMS.windows(2).all(|w| w[0].id < w[1].id));
        let all = layout();
        assert_eq!(all.len(), ITEMS.len());
        for (i, a) in all.iter().enumerate() {
            assert_eq!(usize::from(a.item), i);
            for b in &all[..i] {
                assert!(a.at.distance(b.at) >= ITEM_GAP, "{a:?} {b:?}");
            }
        }
    }
    #[test]
    fn knives_fill_main_then_off_and_two_handed_items_clear_both() {
        let mut g = gear(&["B01"]);
        assert_eq!(hands(&g), [Some("B01"), None]);
        assert_eq!(g.equip(index("B02").unwrap()), [0u8; 0]);
        assert_eq!(hands(&g), [Some("B01"), Some("B02")]);
        assert_eq!(g.equip(index("B03").unwrap()), [index("B02").unwrap()]);
        let old = g.equip(index("C01").unwrap());
        assert_eq!(old, ["B01", "B03"].map(|id| index(id).unwrap()));
        assert_eq!(hands(&g), [Some("C01"); 2]);
        // A shield displaces the whole bow, and so does a knife.
        let mut h = g.clone();
        assert_eq!(h.equip(index("H01").unwrap()), [index("C01").unwrap()]);
        assert_eq!(hands(&h), [None, Some("H01")]);
        g.equip(index("B01").unwrap());
        assert_eq!(hands(&g), [Some("B01"), None]);
        let mut g = gear(&["E01"]);
        assert_eq!(g.drop_held(), index("E01"));
        assert_eq!(hands(&g), [None, None]);
    }
    #[test]
    fn rings_fill_both_slots_then_replace_the_first() {
        let id = |id: &str| index(id).unwrap();
        let rings = |g: &Gear| RINGS.map(|s| g.item(s).map(|i| i.id));
        let mut g = gear(&["P01"]);
        assert_eq!(rings(&g), [Some("P01"), None]);
        assert_eq!(g.equip(id("P08")), [0u8; 0]);
        assert_eq!(rings(&g), [Some("P01"), Some("P08")]);
        assert_eq!(
            [g.blinks(0), g.blinks(1), g.blinks(2)],
            [false, true, false]
        );
        assert_eq!(g.equip(id("P02")), [id("P01")]);
        assert_eq!(rings(&g), [Some("P02"), Some("P08")]);
        assert_eq!(g.drop_pick(Pick::DropWorn(RING)), Some(id("P02")));
        assert_eq!(rings(&g), [None, Some("P08")]);
        g.equip(id("P03"));
        assert_eq!(rings(&g), [Some("P03"), Some("P08")]);
        assert_eq!(g.drop_pick(Pick::DropWorn(RING2)), Some(id("P08")));
        assert_eq!(rings(&g), [Some("P03"), None]);
        assert!(!g.blinks(0) && !g.blinks(1));
        // The other rings do nothing yet.
        for ring in ["P01", "P02", "P03", "P04", "P05", "P06", "P07"] {
            assert!(!gear(&[ring]).blinks(0));
        }
    }
    #[test]
    fn the_blink_ring_lies_alone_near_the_start() {
        let all = layout();
        let at = all[usize::from(index(BLINK_RING).unwrap())].at;
        assert!(at.length() > PICKUP_REACH && at.length() < 2.5);
        assert!(
            all.iter()
                .all(|l| l.at == at || l.at.distance(at) > PICKUP_REACH)
        );
    }
    #[test]
    fn packs_count_and_armor_stays_modest() {
        let mut g = gear(&["T01", "T01", "R01"]);
        assert_eq!(g.count(index("T01").unwrap()), 2);
        assert!(g.worn.iter().all(Option::is_none));
        assert!(g.spend(index("R01").unwrap()) && !g.spend(index("R01").unwrap()));
        let bronze = gear(&["J01", "K01", "L01"]).protection();
        let full = gear(&["J05", "K05", "L05", "M04", "N02"]).protection();
        assert!(bronze > 0. && bronze < full && full < 0.34);
    }
}
