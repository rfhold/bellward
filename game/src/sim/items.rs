//! Item catalog, equipment and the loose items on the ground.
//! Models are matched by catalog index only; nothing here loads a mesh.
use super::{
    Actor, Balance, Numbers, foot,
    land::{Land, around, depth_at},
    level,
    play::Action,
    solid::reaches,
};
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
    Maul,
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
    /// Holds every kind of rune in one place of the pack.
    Bag,
    Page,
    Tablet,
    /// Nobody lets go of it. Two answer only to whoever has the mark of the world. The tablet of
    /// the island and the seal of the watch need no mark.
    Relic,
    Potion,
    Material,
    Bar,
    Gem,
    Sickle,
    Hammer,
    Needle,
    Chisel,
    Rod,
    Lasso,
    Whistle,
    /// What a boulder holds: metal ore, coal and uncut stones.
    Ore,
    /// Arrowheads and feathers, which go into arrows by the handful.
    Fletching,
    Coin,
    /// No spell takes it.
    Soul,
}
impl Kind {
    /// Held in one hand to work with. As a weapon it is no better than a fist.
    pub fn small_tool(self) -> bool {
        matches!(
            self,
            Self::Sickle
                | Self::Hammer
                | Self::Needle
                | Self::Chisel
                | Self::Rod
                | Self::Lasso
                | Self::Whistle
        )
    }
    /// Shares one place of the pack, however many there are.
    pub fn counted(self) -> bool {
        matches!(
            self,
            Self::Rune | Self::Potion | Self::Fletching | Self::Arrow | Self::Coin | Self::Soul
        )
    }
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

/// Position in `ITEMS` in this build. Saves use the text ID.
pub type ItemIndex = u16;
const _: () = assert!(ITEMS.len() <= ItemIndex::MAX as usize);

/// Sorted by ID. A catalog index is stable for as long as the ID set is.
pub const ITEMS: [Item; 297] = [
    item("A01", "Bronze short sword", Slot::Main, Kind::Sword, 1),
    item("A02", "Iron sword", Slot::Main, Kind::Sword, 2),
    item("A03", "Steel side sword", Slot::Main, Kind::Sword, 3),
    item("A04", "Mithril scimitar", Slot::Main, Kind::Sword, 4),
    item("A05", "Adamant estoc", Slot::Main, Kind::Sword, 5),
    item("A06", "Thirsting blade", Slot::Main, Kind::Sword, 5),
    item("A07", "Ogre's maul", Slot::Both, Kind::Maul, 5),
    item("A08", "Frost maul", Slot::Both, Kind::Maul, 5),
    item("B01", "Bronze knife", Slot::Either, Kind::Knife, 1),
    item("B02", "Iron knife", Slot::Either, Kind::Knife, 2),
    item("B03", "Steel knife", Slot::Either, Kind::Knife, 3),
    item("B04", "Mithril knife", Slot::Either, Kind::Knife, 4),
    item("B05", "Adamant knife", Slot::Either, Kind::Knife, 5),
    item("B06", "Packfang knife", Slot::Either, Kind::Knife, 5),
    item("B07", "Stinger dagger", Slot::Either, Kind::Knife, 5),
    item("C01", "Yew bow", Slot::Both, Kind::Bow, 1),
    item("C02", "Bone bow", Slot::Both, Kind::Bow, 3),
    item("C03", "Ancient bow", Slot::Both, Kind::Bow, 5),
    item("C04", "Marrow bow", Slot::Both, Kind::Bow, 5),
    item("D01", "Bronze arrow", Slot::Ammo, Kind::Arrow, 1),
    item("D02", "Iron arrow", Slot::Ammo, Kind::Arrow, 2),
    item("D03", "Steel arrow", Slot::Ammo, Kind::Arrow, 3),
    item("D04", "Mithril arrow", Slot::Ammo, Kind::Arrow, 4),
    item("D05", "Adamant arrow", Slot::Ammo, Kind::Arrow, 5),
    item("E01", "Knotwood staff", Slot::Both, Kind::Staff, 1),
    item("E02", "Pearl staff", Slot::Both, Kind::Staff, 2),
    item("E03", "Sun staff", Slot::Both, Kind::Staff, 3),
    item("E04", "Jade staff", Slot::Both, Kind::Staff, 4),
    item("E05", "Brood staff", Slot::Both, Kind::Staff, 4),
    item("F01", "Rowan wand", Slot::Main, Kind::Wand, 1),
    item("F02", "Ivory wand", Slot::Main, Kind::Wand, 2),
    item("F03", "Amethyst wand", Slot::Main, Kind::Wand, 3),
    item("F04", "Unicorn wand", Slot::Main, Kind::Wand, 3),
    item("G01", "Quill book", Slot::Off, Kind::Book, 1),
    item("G02", "Herbal", Slot::Off, Kind::Book, 1),
    item("G03", "Clasped book", Slot::Off, Kind::Book, 1),
    item("G04", "Travel book", Slot::Pack, Kind::Book, 1),
    item("G05", "Dragon book", Slot::Off, Kind::Book, 1),
    item("H01", "Oak buckler", Slot::Off, Kind::Shield, 1),
    item("H02", "Ironbound shield", Slot::Off, Kind::Shield, 2),
    item("H03", "Steel shield", Slot::Off, Kind::Shield, 3),
    item("H04", "Mithril shield", Slot::Off, Kind::Shield, 4),
    item("H05", "Adamant shield", Slot::Off, Kind::Shield, 5),
    item("H06", "Shell shield", Slot::Off, Kind::Shield, 5),
    item("I01", "Bronze axe", Slot::Both, Kind::Axe, 1),
    item("I02", "Bronze pickaxe", Slot::Both, Kind::Pick, 1),
    item("I03", "Iron axe", Slot::Both, Kind::Axe, 2),
    item("I04", "Steel axe", Slot::Both, Kind::Axe, 3),
    item("I05", "Mithril axe", Slot::Both, Kind::Axe, 4),
    item("I06", "Adamant axe", Slot::Both, Kind::Axe, 5),
    item("I07", "Iron pickaxe", Slot::Both, Kind::Pick, 2),
    item("I08", "Steel pickaxe", Slot::Both, Kind::Pick, 3),
    item("I09", "Mithril pickaxe", Slot::Both, Kind::Pick, 4),
    item("I10", "Adamant pickaxe", Slot::Both, Kind::Pick, 5),
    item("I11", "Bronze sickle", Slot::Main, Kind::Sickle, 1),
    item("I12", "Iron sickle", Slot::Main, Kind::Sickle, 2),
    item("I13", "Steel sickle", Slot::Main, Kind::Sickle, 3),
    item("I14", "Mithril sickle", Slot::Main, Kind::Sickle, 4),
    item("I15", "Adamant sickle", Slot::Main, Kind::Sickle, 5),
    item("I16", "Bronze hammer", Slot::Main, Kind::Hammer, 1),
    item("I17", "Iron hammer", Slot::Main, Kind::Hammer, 2),
    item("I18", "Steel hammer", Slot::Main, Kind::Hammer, 3),
    item("I19", "Mithril hammer", Slot::Main, Kind::Hammer, 4),
    item("I20", "Adamant hammer", Slot::Main, Kind::Hammer, 5),
    item("I21", "Bronze needle", Slot::Main, Kind::Needle, 1),
    item("I22", "Iron needle", Slot::Main, Kind::Needle, 2),
    item("I23", "Steel needle", Slot::Main, Kind::Needle, 3),
    item("I24", "Mithril needle", Slot::Main, Kind::Needle, 4),
    item("I25", "Adamant needle", Slot::Main, Kind::Needle, 5),
    item("I26", "Bronze chisel", Slot::Main, Kind::Chisel, 1),
    item("I27", "Iron chisel", Slot::Main, Kind::Chisel, 2),
    item("I28", "Steel chisel", Slot::Main, Kind::Chisel, 3),
    item("I29", "Mithril chisel", Slot::Main, Kind::Chisel, 4),
    item("I30", "Adamant chisel", Slot::Main, Kind::Chisel, 5),
    item("I31", "Fishing rod", Slot::Main, Kind::Rod, 1),
    item("I32", "Lasso", Slot::Main, Kind::Lasso, 1),
    item("I33", "Whistle", Slot::Main, Kind::Whistle, 1),
    item("J01", "Bronze kettle helm", Slot::Head, Kind::Helm, 1),
    item("J02", "Iron barred helm", Slot::Head, Kind::Helm, 2),
    item("J03", "Steel helm", Slot::Head, Kind::Helm, 3),
    item("J04", "Mithril helm", Slot::Head, Kind::Helm, 4),
    item("J05", "Adamant helm", Slot::Head, Kind::Helm, 5),
    item("J06", "Wizard hat", Slot::Head, Kind::Helm, 1),
    item("J07", "Leather coif", Slot::Head, Kind::Helm, 1),
    item("J08", "Owl-eye hood", Slot::Head, Kind::Helm, 5),
    item("J09", "Bull-horn helmet", Slot::Head, Kind::Helm, 5),
    item("K01", "Bronze cuirass", Slot::Chest, Kind::Cuirass, 1),
    item("K02", "Iron cuirass", Slot::Chest, Kind::Cuirass, 2),
    item("K03", "Steel cuirass", Slot::Chest, Kind::Cuirass, 3),
    item("K04", "Mithril cuirass", Slot::Chest, Kind::Cuirass, 4),
    item("K05", "Adamant cuirass", Slot::Chest, Kind::Cuirass, 5),
    item("K06", "Linen wrap", Slot::Chest, Kind::Cuirass, 1),
    item("K07", "Leather jerkin", Slot::Chest, Kind::Cuirass, 1),
    item("K08", "Croc-hide jerkin", Slot::Chest, Kind::Cuirass, 5),
    item("K09", "Dragonscale cuirass", Slot::Chest, Kind::Cuirass, 5),
    item("K10", "Silk robe", Slot::Chest, Kind::Cuirass, 5),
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
    item("M06", "Burglar's boots", Slot::Feet, Kind::Boots, 3),
    item("M07", "Ibex-horn boots", Slot::Feet, Kind::Boots, 3),
    item("N01", "Leather gloves", Slot::Hands, Kind::Gloves, 1),
    item("N02", "Iron gloves", Slot::Hands, Kind::Gloves, 2),
    item("N03", "Moss gloves", Slot::Hands, Kind::Gloves, 1),
    item("N04", "Gravedigger's gloves", Slot::Hands, Kind::Gloves, 2),
    item("O01", "Reed cape", Slot::Cape, Kind::Cape, 1),
    item("O02", "Leaf cape", Slot::Cape, Kind::Cape, 1),
    item("O03", "Plum cape", Slot::Cape, Kind::Cape, 1),
    item("O04", "Lined cape", Slot::Cape, Kind::Cape, 1),
    item("O05", "Bearskin cape", Slot::Cape, Kind::Cape, 1),
    item("O06", "Shroud cape", Slot::Cape, Kind::Cape, 1),
    item("O07", "Count's cape", Slot::Cape, Kind::Cape, 1),
    item("P01", "Sun signet", Slot::Ring, Kind::Ring, 1),
    item("P02", "Iron band", Slot::Ring, Kind::Ring, 2),
    item("P03", "Leaf band", Slot::Ring, Kind::Ring, 1),
    item("P04", "Braided ring", Slot::Ring, Kind::Ring, 1),
    item("P05", "Crown ring", Slot::Ring, Kind::Ring, 1),
    item("P06", "Pearl ring", Slot::Ring, Kind::Ring, 1),
    item("P07", "Folded ring", Slot::Ring, Kind::Ring, 1),
    item("P08", "Amethyst signet", Slot::Ring, Kind::Ring, 1),
    item("P09", "Widow's ring", Slot::Ring, Kind::Ring, 1),
    item("P10", "Moonclaw ring", Slot::Ring, Kind::Ring, 1),
    item("P11", "Cinder ring", Slot::Ring, Kind::Ring, 1),
    item("P12", "Blood signet", Slot::Ring, Kind::Ring, 1),
    item("Q01", "Twin seeds", Slot::Necklace, Kind::Necklace, 1),
    item("Q02", "Three leaves", Slot::Necklace, Kind::Necklace, 1),
    item("Q03", "Twin bells", Slot::Necklace, Kind::Necklace, 1),
    item("Q04", "Single leaf", Slot::Necklace, Kind::Necklace, 1),
    item("Q05", "Golden seed", Slot::Necklace, Kind::Necklace, 1),
    item("Q06", "Moon pendant", Slot::Necklace, Kind::Necklace, 1),
    item("Q07", "Sapphire drop", Slot::Necklace, Kind::Necklace, 1),
    item(
        "Q08",
        "Threefold pendant",
        Slot::Necklace,
        Kind::Necklace,
        1,
    ),
    item("Q09", "Magpie charm", Slot::Necklace, Kind::Necklace, 1),
    item(
        "Q10",
        "Troll heart necklace",
        Slot::Necklace,
        Kind::Necklace,
        1,
    ),
    item("R01", "Arcane rune", Slot::Pack, Kind::Rune, 1),
    item("R02", "Fire rune", Slot::Pack, Kind::Rune, 1),
    item("R03", "Ice rune", Slot::Pack, Kind::Rune, 1),
    item("R04", "Life rune", Slot::Pack, Kind::Rune, 1),
    item("R05", "Wind rune", Slot::Pack, Kind::Rune, 1),
    item("R06", "Storm rune", Slot::Pack, Kind::Rune, 1),
    item("R07", "Ward rune", Slot::Pack, Kind::Rune, 1),
    item("R08", "Rune bag", Slot::Pack, Kind::Bag, 1),
    item("S01", "Castle teleport tablet", Slot::Pack, Kind::Tablet, 1),
    item("S02", "Bridge teleport tablet", Slot::Pack, Kind::Tablet, 1),
    item(
        "S03",
        "Lighthouse teleport tablet",
        Slot::Pack,
        Kind::Tablet,
        1,
    ),
    item("S04", "Mine teleport tablet", Slot::Pack, Kind::Tablet, 1),
    item("S05", "Abbey teleport tablet", Slot::Pack, Kind::Tablet, 1),
    item(
        "S06",
        "Meadows teleport tablet",
        Slot::Pack,
        Kind::Tablet,
        1,
    ),
    item("S07", "Beach teleport tablet", Slot::Pack, Kind::Tablet, 1),
    item("S08", "Desert teleport tablet", Slot::Pack, Kind::Tablet, 1),
    item("S09", "Swamp teleport tablet", Slot::Pack, Kind::Tablet, 1),
    item("S10", "Tundra teleport tablet", Slot::Pack, Kind::Tablet, 1),
    item(
        "S11",
        "Forest edge teleport tablet",
        Slot::Pack,
        Kind::Tablet,
        1,
    ),
    item(ISLAND, "Island teleport tablet", Slot::Pack, Kind::Relic, 1),
    item(POSSESSION, "Possession tablet", Slot::Pack, Kind::Relic, 1),
    item(LANTERN, "Wisp lantern", Slot::Pack, Kind::Relic, 1),
    item("T01", "Health potion", Slot::Pack, Kind::Potion, 1),
    item("T02", "Stamina potion", Slot::Pack, Kind::Potion, 1),
    item("T03", "Endurance potion", Slot::Pack, Kind::Potion, 1),
    item("T04", "Antidote", Slot::Pack, Kind::Potion, 1),
    item("T10", "Tough meat", Slot::Pack, Kind::Material, 1),
    item("T11", "Venison", Slot::Pack, Kind::Material, 1),
    item("T12", "Beef", Slot::Pack, Kind::Material, 1),
    item("T13", "Goat meat", Slot::Pack, Kind::Material, 1),
    item("T14", "Bear meat", Slot::Pack, Kind::Material, 1),
    item("T15", "Crab meat", Slot::Pack, Kind::Material, 1),
    item("T16", "Crocodile meat", Slot::Pack, Kind::Material, 1),
    item("T17", "Dragon meat", Slot::Pack, Kind::Material, 1),
    item("T18", "Perch", Slot::Pack, Kind::Material, 1),
    item("T19", "Trout", Slot::Pack, Kind::Material, 1),
    item("T20", "Eel", Slot::Pack, Kind::Material, 1),
    item("T21", "Sea bass", Slot::Pack, Kind::Material, 1),
    item("T22", "Ice fish", Slot::Pack, Kind::Material, 1),
    item("T23", "Blind cave fish", Slot::Pack, Kind::Material, 1),
    item("T24", "Lava eel", Slot::Pack, Kind::Material, 1),
    item("T25", "Mussels", Slot::Pack, Kind::Material, 1),
    item("T30", "Skewer", Slot::Pack, Kind::Material, 1),
    item("T31", "Roast", Slot::Pack, Kind::Material, 1),
    item("T32", "Smoked venison", Slot::Pack, Kind::Material, 1),
    item("T33", "Bear stew", Slot::Pack, Kind::Material, 1),
    item("T34", "Crocodile steak", Slot::Pack, Kind::Material, 1),
    item("T35", "Fried perch", Slot::Pack, Kind::Material, 1),
    item("T36", "Smoked eel", Slot::Pack, Kind::Material, 1),
    item("T37", "Trout with herbs", Slot::Pack, Kind::Material, 1),
    item("T38", "Crab soup", Slot::Pack, Kind::Material, 1),
    item("T39", "Grilled lava eel", Slot::Pack, Kind::Material, 1),
    item("T40", "Bread", Slot::Pack, Kind::Material, 1),
    item("T41", "Honey cake", Slot::Pack, Kind::Material, 1),
    item("T42", "Meat pie", Slot::Pack, Kind::Material, 1),
    item("T43", "Milk soup", Slot::Pack, Kind::Material, 1),
    item("T44", "Herb broth", Slot::Pack, Kind::Material, 1),
    item("T45", "Hunter's stew", Slot::Pack, Kind::Material, 1),
    item("T46", "Burnt meal", Slot::Pack, Kind::Material, 1),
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
    item("X01", "Inferno page", Slot::Pack, Kind::Page, 1),
    item("X02", "Strike page", Slot::Pack, Kind::Page, 1),
    item("X03", "Dome page", Slot::Pack, Kind::Page, 1),
    item("X04", "Revive page", Slot::Pack, Kind::Page, 1),
    item("X05", "Vortex page", Slot::Pack, Kind::Page, 1),
    item("X06", "Lance page", Slot::Pack, Kind::Page, 1),
    item("X07", "Breath page", Slot::Pack, Kind::Page, 1),
    item("Y01", "Copper ore", Slot::Pack, Kind::Ore, 1),
    item("Y02", "Tin ore", Slot::Pack, Kind::Ore, 1),
    item("Y03", "Iron ore", Slot::Pack, Kind::Ore, 2),
    item("Y04", "Silver ore", Slot::Pack, Kind::Ore, 1),
    item("Y05", "Gold ore", Slot::Pack, Kind::Ore, 1),
    item("Y06", "Mithril ore", Slot::Pack, Kind::Ore, 4),
    item("Y07", "Platinum ore", Slot::Pack, Kind::Ore, 1),
    item("Y08", "Adamant ore", Slot::Pack, Kind::Ore, 5),
    item("Y09", "Coal", Slot::Pack, Kind::Ore, 1),
    item("Y10", "Rough amethyst", Slot::Pack, Kind::Ore, 1),
    item("Y11", "Rough sapphire", Slot::Pack, Kind::Ore, 1),
    item("Y12", "Rough emerald", Slot::Pack, Kind::Ore, 1),
    item("Y13", "Rough ruby", Slot::Pack, Kind::Ore, 1),
    item("Y14", "Rough diamond", Slot::Pack, Kind::Ore, 1),
    item("Y15", "Jade", Slot::Pack, Kind::Ore, 1),
    item("Y16", "Quartz", Slot::Pack, Kind::Material, 1),
    item("Y17", "Slate", Slot::Pack, Kind::Material, 1),
    item("Y18", "Sandstone", Slot::Pack, Kind::Material, 1),
    item("Z01", "Ancient log", Slot::Pack, Kind::Material, 1),
    item("Z02", "Hemp", Slot::Pack, Kind::Material, 1),
    item("Z03", "Reeds", Slot::Pack, Kind::Material, 1),
    item("Z04", "Leaves", Slot::Pack, Kind::Material, 1),
    item("Z05", "Heartleaf", Slot::Pack, Kind::Material, 1),
    item("Z06", "Flax", Slot::Pack, Kind::Material, 1),
    item("Z07", "Quickroot", Slot::Pack, Kind::Material, 1),
    item("Z08", "Moss", Slot::Pack, Kind::Material, 1),
    item("Z09", "Berries", Slot::Pack, Kind::Material, 1),
    item("Z10", "Pearl", Slot::Pack, Kind::Gem, 1),
    item("Z11", "Stag hide", Slot::Pack, Kind::Material, 1),
    item("Z12", "Antler", Slot::Pack, Kind::Material, 1),
    item("Z13", "Fleece", Slot::Pack, Kind::Material, 1),
    item("Z14", "Feather", Slot::Pack, Kind::Fletching, 1),
    item("Z15", "Bronze arrowheads", Slot::Pack, Kind::Fletching, 1),
    item("Z16", "Iron arrowheads", Slot::Pack, Kind::Fletching, 2),
    item("Z17", "Steel arrowheads", Slot::Pack, Kind::Fletching, 3),
    item("Z18", "Mithril arrowheads", Slot::Pack, Kind::Fletching, 4),
    item("Z19", "Adamant arrowheads", Slot::Pack, Kind::Fletching, 5),
    item("Z20", "Linen", Slot::Pack, Kind::Material, 1),
    item("Z21", "Parchment", Slot::Pack, Kind::Material, 1),
    item("Z22", "Hide", Slot::Pack, Kind::Material, 1),
    item("Z23", "Thick hide", Slot::Pack, Kind::Material, 1),
    item("Z24", "Pelt", Slot::Pack, Kind::Material, 1),
    item("Z25", "Horn", Slot::Pack, Kind::Material, 1),
    item("Z26", "Silver hair", Slot::Pack, Kind::Material, 1),
    item("Z27", "Black feather", Slot::Pack, Kind::Fletching, 1),
    item("Z28", "Silk", Slot::Pack, Kind::Material, 1),
    item("Z29", "Venom", Slot::Pack, Kind::Material, 1),
    item("Z30", "Shell plates", Slot::Pack, Kind::Material, 1),
    item("Z31", "Shell", Slot::Pack, Kind::Material, 1),
    item("Z32", "Bones", Slot::Pack, Kind::Material, 1),
    item("Z33", "Skull", Slot::Pack, Kind::Material, 1),
    item("Z34", "Pale cloth", Slot::Pack, Kind::Material, 1),
    item("Z35", "Blood vial", Slot::Pack, Kind::Material, 1),
    item("Z36", "Ice", Slot::Pack, Kind::Material, 1),
    item("Z37", "Boulder", Slot::Pack, Kind::Material, 1),
    item("Z38", "Wheat", Slot::Pack, Kind::Material, 1),
    item("Z39", "Flour", Slot::Pack, Kind::Material, 1),
    item("Z40", "Honey", Slot::Pack, Kind::Material, 1),
    item("Z41", "Milk", Slot::Pack, Kind::Material, 1),
    item("Z42", "Mushrooms", Slot::Pack, Kind::Material, 1),
    item("Z43", "Coconut", Slot::Pack, Kind::Material, 1),
    item("Z44", "Dates", Slot::Pack, Kind::Material, 1),
    item("Z45", "Cactus", Slot::Pack, Kind::Material, 1),
    item("Z46", "Swamp herbs", Slot::Pack, Kind::Material, 1),
    item("Z47", "Lichen", Slot::Pack, Kind::Material, 1),
    item("Z48", "Nightshade", Slot::Pack, Kind::Material, 1),
    item("Z49", "Old World Coin", Slot::Pack, Kind::Coin, 1),
    item("Z50", "Soul rune", Slot::Pack, Kind::Soul, 1),
    item(SEAL, "Watch seal", Slot::Pack, Kind::Relic, 1),
];

impl Item {
    /// The power shown in the pack for rare equipment.
    pub fn ability(&self) -> Option<&'static str> {
        Some(match self.id {
            "A06" => "Restores part of the damage you deal as health.",
            "A07" => "Slams the ground.",
            "A08" => "Freezes on the third hit.",
            "B06" => "Hits harder near your party.",
            "B07" => "Poisons on a hit.",
            "C04" => "Arrows pass through the first target.",
            "E05" => "Calls two spiderlings to fight for you.",
            "F04" => "Strengthens Life and clears poison.",
            "G05" => "Holds the Breath page. Its flames spread farther on impact.",
            "H06" => "Blocking reflects part of the hit.",
            "J08" => "Reveals hidden things nearby.",
            "J09" => "Ram while sprinting.",
            "K08" => "Swim as fast as you walk.",
            "K09" => "Halves fire damage.",
            "K10" => "Webs and poison have no effect.",
            "M06" => "Mobs take longer to notice you.",
            "M07" => "Climb rock ledges.",
            "N04" => "Rise once without help. Return from your grave to use it again.",
            "O05" => "Hits cannot push you.",
            "O06" => "Roll through bodies.",
            "O07" => "Fly as bats instead of rolling.",
            "P09" => "Cast a web that holds its target.",
            "P10" => "End a dash with a claw strike.",
            "P11" => "Leave fire behind when you dash.",
            "P12" => "Hits restore stamina.",
            "Q09" => "Marks loose items on the map.",
            "Q10" => "Restores health unless you are burning.",
            _ => return None,
        })
    }
    pub fn rare(&self) -> bool {
        self.ability().is_some() || self.id == BREATH_PAGE
    }
    pub fn quality(&self, n: &Balance) -> f32 {
        if self.rare() { n.rare } else { 1. }
    }
    pub fn weapon_factor(&self, n: &Balance) -> f32 {
        n.tier_damage(self.tier) * self.quality(n)
    }
    pub fn protection(&self, n: &Balance, slot: usize) -> f32 {
        n.armor[slot - HEAD] * f32::from(self.tier) * self.quality(n)
    }
}

/// Catalog index of an item ID.
pub fn index(id: &str) -> Option<ItemIndex> {
    ITEMS
        .binary_search_by(|item| item.id.cmp(id))
        .ok()
        .map(|i| i as ItemIndex)
}

/// Catalog index of an item by the name it shows.
pub fn named(name: &str) -> Option<ItemIndex> {
    let at = ITEMS.iter().position(|item| item.name == name);
    at.map(|i| i as ItemIndex)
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
/// It lies nowhere and nobody makes it: only `world give` hands it out.
pub const THREEFOLD: &str = "Q08";
/// Things for whoever has the mark of the world.
pub const POSSESSION: &str = "S90";
pub const LANTERN: &str = "S91";
/// It takes a pupil back to the island in the sky. See `sim::bell`.
pub const ISLAND: &str = "S12";
/// Every guard has it, and nobody else. Whoever carries it never loses reputation.
pub const SEAL: &str = "Z51";
/// What the mark of the world brings.
pub const RELICS: [&str; 2] = [POSSESSION, LANTERN];
/// Health, stamina, endurance and antidote.
pub const POTIONS: [&str; 4] = ["T01", "T02", "T03", "T04"];

/// Places in the pack.
pub const PACK_SLOTS: usize = 28;
/// Runes that lie in one pile, and that leave the bag at once.
pub const RUNE_PILE: u16 = 25;
/// Rune items in the order of the elements: Arcane, Fire, Storm, Ward, Life, Wind, Ice.
pub const RUNES: [&str; 7] = ["R01", "R02", "R06", "R07", "R04", "R05", "R03"];
pub const RUNE_BAG: &str = "R08";
pub const DRAGON_BOOK: &str = "G05";
pub const BREATH_PAGE: &str = "X07";
/// Ordinary pages, in spell order.
pub const PAGES: [&str; 6] = ["X01", "X02", "X03", "X04", "X05", "X06"];
/// All pages with a use count, including Breath.
pub const ALL_PAGES: [&str; 7] = ["X01", "X02", "X03", "X04", "X05", "X06", BREATH_PAGE];
/// Places of the tool belt, as the balance calls its tools.
pub const BELT: [(&str, Kind); 7] = [
    ("axe", Kind::Axe),
    ("pickaxe", Kind::Pick),
    ("sickle", Kind::Sickle),
    ("hammer", Kind::Hammer),
    ("knife", Kind::Knife),
    ("needle", Kind::Needle),
    ("chisel", Kind::Chisel),
];
pub const PICKAXE: usize = 1;
pub const HAMMER: usize = 3;
pub const KNIFE: usize = 4;
pub const NEEDLE: usize = 5;
/// So many of an item, in words for the screen.
pub fn several(item: ItemIndex, count: u16) -> String {
    let info = &ITEMS[usize::from(item)];
    let plural = matches!(info.kind, Kind::Arrow | Kind::Rune | Kind::Potion);
    match count {
        1 => info.name.into(),
        many if plural => format!("{many} {}s", info.name),
        many => format!("{many} {}", info.name),
    }
}
/// The place on the belt for an item.
pub fn belt_place(item: ItemIndex) -> Option<usize> {
    let kind = ITEMS[usize::from(item)].kind;
    BELT.iter().position(|b| b.1 == kind)
}
/// Pages a book has room for.
pub const BOOKS: [(&str, usize); 5] = [
    ("G01", 4),
    ("G02", 6),
    ("G03", 8),
    ("G04", 24),
    (DRAGON_BOOK, 9),
];

/// Element of a rune item, in the order of `RUNES`.
pub fn element(item: ItemIndex) -> Option<usize> {
    let id = ITEMS[usize::from(item)].id;
    RUNES.iter().position(|r| *r == id)
}
/// Pages an item has room for. 0 for anything but a book.
pub fn book_limit(item: ItemIndex) -> usize {
    let id = ITEMS[usize::from(item)].id;
    BOOKS.iter().find(|b| b.0 == id).map_or(0, |b| b.1)
}
/// Room for `page` in the book `id`. 0 if it is none, or not a page.
pub(crate) fn book_limit_of(page: ItemIndex, id: &str) -> usize {
    match ITEMS[usize::from(page)].kind {
        Kind::Page => index(id).map_or(0, book_limit),
        _ => 0,
    }
}
/// Casts of a fresh page. 0 for anything else.
pub fn fresh_uses(item: ItemIndex) -> u8 {
    let info = &ITEMS[usize::from(item)];
    if info.kind != Kind::Page {
        return 0;
    }
    Numbers::default().page_uses(info.id)
}

/// A spell page and the uses left on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Page {
    pub item: ItemIndex,
    pub uses: u8,
}
impl Page {
    pub fn new(id: &str) -> Self {
        let item = index(id).expect("unknown page");
        let uses = fresh_uses(item);
        Self { item, uses }
    }
}
/// One item or stack with all it contains. It takes one place in the pack.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Thing {
    pub item: ItemIndex,
    pub count: u16,
    /// Uses left of a page.
    pub uses: u8,
    /// Pages in a book.
    pub pages: Vec<Page>,
    /// Runes in a bag, by element.
    pub runes: [u16; 7],
    /// Ticks until the power of a ring works again.
    pub rest: u32,
}
impl Thing {
    pub fn new(item: ItemIndex) -> Self {
        Self {
            item,
            count: 1,
            uses: fresh_uses(item),
            ..Self::default()
        }
    }
    pub fn info(&self) -> &'static Item {
        &ITEMS[usize::from(self.item)]
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Gear {
    /// Catalog index per worn slot. A two-handed item appears in both hands.
    pub worn: [Option<ItemIndex>; 12],
    /// One entry per place, at most `PACK_SLOTS`.
    pub pack: Vec<Thing>,
    /// Pages of the book in the off hand.
    pub book: Vec<Page>,
    /// Ticks until each worn ring works again, by ring slot.
    pub rests: [u32; 2],
    /// Catalog index per place of the tool belt, in the order of `BELT`.
    pub belt: [Option<ItemIndex>; 7],
}
impl Gear {
    /// The tool at a place of the belt.
    pub fn tool(&self, place: usize) -> Option<&'static Item> {
        self.belt[place].map(|i| &ITEMS[usize::from(i)])
    }
    /// A tool on the belt, in a hand or in the pack.
    pub fn any_tool(&self) -> bool {
        let hands = [MAIN, OFF].into_iter().filter_map(|slot| self.worn[slot]);
        let mut all = hands.chain(self.pack.iter().map(|t| t.item));
        self.belt.iter().any(Option::is_some) || all.any(|i| belt_place(i).is_some())
    }
    /// Something from the ground: a tool goes to its empty place on the belt first.
    pub fn pick_up(&mut self, thing: Thing) -> Result<Vec<Thing>, Thing> {
        if let Some(place) = belt_place(thing.item)
            && self.belt[place].is_none()
        {
            self.belt[place] = Some(thing.item);
            return Ok(vec![]);
        }
        self.take(thing)
    }
    /// One tick of rest for every ring, worn or packed.
    pub(crate) fn rest(&mut self) {
        let packed = self.pack.iter_mut().map(|t| &mut t.rest);
        for rest in self.rests.iter_mut().chain(packed) {
            *rest = rest.saturating_sub(1);
        }
    }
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
            Some(Kind::Axe | Kind::Maul) => Action::Axe,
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
    /// Fraction of a weapon hit that armor stops.
    pub fn protection(&self, n: &Balance) -> f32 {
        (HEAD..=HANDS)
            .filter_map(|slot| Some(self.item(slot)?.protection(n, slot)))
            .sum::<f32>()
            * 0.01
    }
    /// How many of an item the pack holds. Runes in a bag count too.
    pub fn count(&self, item: ItemIndex) -> u16 {
        if let Some(e) = element(item) {
            return self.runes()[e];
        }
        self.pack
            .iter()
            .filter(|t| t.item == item)
            .fold(0, |n, t| n.saturating_add(t.count))
    }
    /// All carried runes by element, in the order of `RUNES`.
    pub fn runes(&self) -> [u16; 7] {
        let mut all = [0_u16; 7];
        for t in &self.pack {
            for (sum, n) in all.iter_mut().zip(t.runes) {
                *sum = sum.saturating_add(n);
            }
            if let Some(e) = element(t.item) {
                all[e] = all[e].saturating_add(t.count);
            }
        }
        all
    }
    /// Take runes out of the bags first, then from loose stacks. All or nothing.
    pub(crate) fn spend_runes(&mut self, element: usize, count: u16) -> bool {
        if self.runes()[element] < count {
            return false;
        }
        let mut left = count;
        for t in &mut self.pack {
            let n = t.runes[element].min(left);
            t.runes[element] -= n;
            left -= n;
        }
        let loose = index(RUNES[element]).unwrap();
        for t in self.pack.iter_mut().filter(|t| t.item == loose) {
            let n = t.count.min(left);
            t.count -= n;
            left -= n;
        }
        self.pack.retain(|t| t.count > 0);
        true
    }
    pub(crate) fn spend(&mut self, item: ItemIndex) -> bool {
        if let Some(e) = element(item) {
            return self.spend_runes(e, 1);
        }
        let Some(at) = self.pack.iter().position(|t| t.item == item) else {
            return false;
        };
        self.split(at, 1);
        true
    }
    /// Lift some of a stack out of its place.
    fn split(&mut self, place: usize, count: u16) -> Thing {
        if self.pack[place].count > count {
            self.pack[place].count -= count;
            return Thing {
                count,
                ..Thing::new(self.pack[place].item)
            };
        }
        self.pack.remove(place)
    }
    /// The most worn page of this kind in the held book.
    pub(crate) fn page(&self, item: ItemIndex) -> Option<usize> {
        let all = self.book.iter().enumerate().filter(|(_, p)| p.item == item);
        all.min_by_key(|(_, p)| p.uses).map(|(i, _)| i)
    }
    /// Pages the book in the off hand has room for. 0 without a book.
    pub fn held_limit(&self) -> usize {
        self.worn[OFF].map_or(0, book_limit)
    }
    fn shelf(&mut self, shelf: Shelf) -> Option<(&mut Vec<Page>, usize)> {
        match shelf {
            Shelf::Held => {
                let limit = self.held_limit();
                (limit > 0).then_some((&mut self.book, limit))
            }
            Shelf::Packed(i) => {
                let t = self.pack.get_mut(i)?;
                let limit = book_limit(t.item);
                (limit > 0).then_some((&mut t.pages, limit))
            }
        }
    }
    /// Put something in the pack. Returns it if there is no room.
    pub fn stow(&mut self, thing: Thing) -> Result<(), Thing> {
        let kind = thing.info().kind;
        let rune = element(thing.item);
        if let Some(e) = rune
            && let Some(bag) = self.pack.iter_mut().find(|t| t.info().kind == Kind::Bag)
        {
            bag.runes[e] = bag.runes[e].saturating_add(thing.count);
            return Ok(());
        }
        if kind.counted()
            && let Some(stack) = self.pack.iter_mut().find(|t| t.item == thing.item)
        {
            if kind == Kind::Coin && stack.count.checked_add(thing.count).is_none() {
                return Err(thing);
            }
            stack.count = stack.count.saturating_add(thing.count);
            return Ok(());
        }
        let page = Page {
            item: thing.item,
            uses: thing.uses,
        };
        if kind == Kind::Page && self.book.len() < self.held_limit() {
            self.book.push(page);
            return Ok(());
        }
        let mut thing = thing;
        if kind == Kind::Bag {
            // A bag gathers the loose runes, which may free the place it needs.
            for t in &self.pack {
                if let Some(e) = element(t.item) {
                    thing.runes[e] = thing.runes[e].saturating_add(t.count);
                }
            }
            let loose = |t: &Thing| element(t.item).is_some();
            if self.pack.len() < PACK_SLOTS || self.pack.iter().any(loose) {
                self.pack.retain(|t| !loose(t));
                self.pack.push(thing);
                return Ok(());
            }
            return Err(thing);
        }
        if self.pack.len() >= PACK_SLOTS {
            return Err(thing);
        }
        self.pack.push(thing);
        Ok(())
    }
    fn lift(&mut self, slot: usize) -> Option<Thing> {
        if slot <= OFF && self.two_handed() {
            self.worn[OFF] = None;
            return self.worn[MAIN].take().map(Thing::new);
        }
        let mut thing = Thing::new(self.worn[slot].take()?);
        if slot == OFF {
            thing.pages = std::mem::take(&mut self.book);
        }
        if let Some(ring) = RINGS.iter().position(|&r| r == slot) {
            thing.rest = std::mem::take(&mut self.rests[ring]);
        }
        Some(thing)
    }
    /// Put a fresh item on or in the pack. Returns whatever it displaced.
    pub fn equip(&mut self, index: ItemIndex) -> Vec<ItemIndex> {
        let old = self.take(Thing::new(index)).unwrap_or_default();
        old.into_iter().map(|t| t.item).collect()
    }
    /// Put something on or in the pack. Returns what it displaced, or itself if the pack is full.
    pub fn take(&mut self, thing: Thing) -> Result<Vec<Thing>, Thing> {
        let index = thing.item;
        let slot = match thing.info().slot {
            Slot::Pack => return self.stow(thing).map(|()| vec![]),
            // More of the arrows on the back go into the pack.
            Slot::Ammo if self.worn[AMMO] == Some(index) => {
                return self.stow(thing).map(|()| vec![]);
            }
            Slot::Both => {
                let old = [MAIN, OFF].into_iter().filter_map(|s| self.lift(s));
                let old = old.collect();
                self.worn[MAIN] = Some(index);
                self.worn[OFF] = Some(index);
                return Ok(old);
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
        if slot == OFF {
            self.book = thing.pages;
        }
        if let Some(ring) = RINGS.iter().position(|&r| r == slot) {
            self.rests[ring] = thing.rest;
        }
        let mut out: Vec<_> = old.into_iter().collect();
        if thing.count > 1 {
            // One of a stack is worn.
            let rest = Thing {
                count: thing.count - 1,
                ..Thing::new(index)
            };
            out.extend(self.stow(rest).err());
        }
        Ok(out)
    }
    /// The relic that this wish would let go of, which nobody can.
    pub fn clings(&self, pick: Pick) -> Option<ItemIndex> {
        let place = match pick {
            Pick::DropPack(place) | Pick::DropStack(place) | Pick::DropSome { place, .. } => place,
            _ => return None,
        };
        let thing = self.pack.get(place)?;
        (thing.info().kind == Kind::Relic).then_some(thing.item)
    }
    /// Let go of one chosen item, worn or packed.
    pub(crate) fn drop_pick(&mut self, pick: Pick) -> Option<Thing> {
        if self.clings(pick).is_some() {
            return None;
        }
        match pick {
            Pick::DropWorn(slot) if slot < self.worn.len() => self.lift(slot),
            Pick::DropPack(place) if place < self.pack.len() => Some(self.split(place, 1)),
            Pick::DropStack(place) if place < self.pack.len() => Some(self.pack.remove(place)),
            Pick::DropSome { place, count } if place < self.pack.len() && count > 0 => {
                Some(self.split(place, count))
            }
            Pick::DropBelt(tool) if tool < self.belt.len() => {
                self.belt[tool].take().map(Thing::new)
            }
            Pick::DropPage { from, page } => {
                let (pages, _) = self.shelf(from)?;
                let page = (page < pages.len()).then(|| pages.remove(page))?;
                Some(Thing {
                    uses: page.uses,
                    ..Thing::new(page.item)
                })
            }
            Pick::DropRunes(element) => self.drop_pick(Pick::DropSomeRunes {
                element,
                count: RUNE_PILE,
            }),
            Pick::DropSomeRunes { element: e, count } if e < RUNES.len() => {
                let count = self.runes()[e].min(count);
                (count > 0 && self.spend_runes(e, count)).then(|| Thing {
                    count,
                    ..Thing::new(index(RUNES[e]).unwrap())
                })
            }
            _ => None,
        }
    }
    /// Move something between body, pack and books. Returns what no longer has a place,
    /// or None if there is no room and nothing moved.
    pub(crate) fn arrange(&mut self, pick: Pick) -> Option<Vec<Thing>> {
        match pick {
            Pick::Stow(slot) if slot < self.worn.len() && self.worn[slot].is_some() => {
                if self.pack.len() >= PACK_SLOTS {
                    return None;
                }
                let thing = self.lift(slot).unwrap();
                self.stow(thing)
                    .err()
                    .map_or(Some(vec![]), |t| Some(vec![t]))
            }
            Pick::Wear(place)
                if self
                    .pack
                    .get(place)
                    .is_some_and(|t| t.info().slot != Slot::Pack) =>
            {
                let thing = self.pack.remove(place);
                let old = self.take(thing).unwrap_or_default();
                Some(old.into_iter().filter_map(|t| self.stow(t).err()).collect())
            }
            Pick::Hang(place) => {
                let Some(t) = self.pack.get(place) else {
                    return Some(vec![]);
                };
                let Some(on) = belt_place(t.item) else {
                    return Some(vec![]);
                };
                // The tool that hung there takes the place in the pack.
                let old = self.belt[on].replace(t.item);
                match old {
                    Some(old) => self.pack[place] = Thing::new(old),
                    None => drop(self.pack.remove(place)),
                }
                Some(vec![])
            }
            Pick::Unhang(tool) if tool < self.belt.len() && self.belt[tool].is_some() => {
                if self.pack.len() >= PACK_SLOTS {
                    return None;
                }
                let item = self.belt[tool].take()?;
                self.pack.push(Thing::new(item));
                Some(vec![])
            }
            Pick::Shelve { place, into } => {
                let t = self.pack.get(place)?;
                if t.info().kind != Kind::Page {
                    return Some(vec![]);
                }
                let page = Page {
                    item: t.item,
                    uses: t.uses,
                };
                let (pages, limit) = self.shelf(into)?;
                if pages.len() >= limit {
                    return None;
                }
                pages.push(page);
                self.pack.remove(place);
                Some(vec![])
            }
            Pick::Unshelve { from, page } => {
                let full = self.pack.len() >= PACK_SLOTS;
                let Some((pages, _)) = self.shelf(from) else {
                    return Some(vec![]);
                };
                if page >= pages.len() {
                    return Some(vec![]);
                }
                if full {
                    return None;
                }
                let page = pages.remove(page);
                // Straight into the pack: `stow` would put it back in the held book.
                self.pack.push(Thing {
                    uses: page.uses,
                    ..Thing::new(page.item)
                });
                Some(vec![])
            }
            Pick::Rebind { from, page, into } if from != into => {
                let (pages, limit) = self.shelf(into)?;
                let full = pages.len() >= limit;
                let Some((pages, _)) = self.shelf(from).filter(|(p, _)| page < p.len()) else {
                    return Some(vec![]);
                };
                if full {
                    return None;
                }
                let page = pages.remove(page);
                self.shelf(into)?.0.push(page);
                Some(vec![])
            }
            _ => Some(vec![]),
        }
    }
    /// How many of a kind there are on the body, in the pack and in the held book.
    pub fn owned(&self, item: ItemIndex) -> u16 {
        if let Some(e) = element(item) {
            return self.runes()[e];
        }
        let mut hands = self.worn;
        if self.two_handed() {
            hands[OFF] = None;
        }
        let single = (hands.iter().chain(&self.belt)).filter(|i| **i == Some(item));
        let pages = self.book.iter().filter(|p| p.item == item);
        (self.pack.iter().filter(|t| t.item == item))
            .fold((single.count() + pages.count()) as u16, |n, t| {
                n.saturating_add(t.count)
            })
    }
    /// The next step to let go of up to so many: from the pack first, what is worn last.
    pub fn letting_go(&self, item: ItemIndex, count: u16) -> Option<Pick> {
        if let Some(element) = element(item) {
            return (self.runes()[element] > 0).then_some(Pick::DropSomeRunes { element, count });
        }
        if ITEMS[usize::from(item)].kind == Kind::Relic {
            return None;
        }
        let is = |i: &Option<ItemIndex>| *i == Some(item);
        let packed = self.pack.iter().position(|t| t.item == item);
        (packed.map(|place| Pick::DropSome { place, count }))
            .or_else(|| {
                let page = self.book.iter().position(|p| p.item == item)?;
                let from = Shelf::Held;
                Some(Pick::DropPage { from, page })
            })
            .or_else(|| self.belt.iter().position(is).map(Pick::DropBelt))
            .or_else(|| self.worn.iter().position(is).map(Pick::DropWorn))
    }
    /// Let go of the main hand item, or the off hand item if the main hand is empty.
    pub fn drop_held(&mut self) -> Option<Thing> {
        self.lift(MAIN).or_else(|| self.lift(OFF))
    }
}

/// One item chosen in the pack screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Pick {
    /// Ring the bell of the island in the sky. See `sim::bell`.
    Bell,
    Mount(super::mounts::Order),
    Caravan(ItemIndex),
    /// Drop from a `Gear::worn` slot.
    DropWorn(usize),
    /// Drop one item from a place in the pack.
    DropPack(usize),
    /// Drop the whole stack from a place in the pack.
    DropStack(usize),
    /// Drop up to so many from a place in the pack, as one stack.
    DropSome {
        place: usize,
        count: u16,
    },
    /// Drop up to `RUNE_PILE` runes of one element, from bags or stacks.
    DropRunes(usize),
    /// Drop up to so many runes of one element, as one stack.
    DropSomeRunes {
        element: usize,
        count: u16,
    },
    /// Drop a page out of a book.
    DropPage {
        from: Shelf,
        page: usize,
    },
    /// Drink one of a counted catalog item.
    Drink(ItemIndex),
    /// Cast a teleport with this tablet, alone or with the party. See `sim::teleport`.
    Travel {
        tablet: ItemIndex,
        party: bool,
    },
    /// Lead this body with the Possession tablet, by number, or come back. See `sim::possess`.
    Possess(Option<usize>),
    /// Fly about as a light with the Wisp lantern, or come back. `dark`: others do not see it.
    Wisp {
        dark: bool,
    },
    /// Put a worn item in the pack.
    Stow(usize),
    /// Put on an item from a place in the pack.
    Wear(usize),
    /// Hang a tool from a place in the pack on the belt.
    Hang(usize),
    /// Put the tool at a place of the belt in the pack.
    Unhang(usize),
    /// Drop from a place of the belt.
    DropBelt(usize),
    /// Put the page at a place in the pack into a book.
    Shelve {
        place: usize,
        into: Shelf,
    },
    /// Take a page out of a book into the pack.
    Unshelve {
        from: Shelf,
        page: usize,
    },
    /// Move a page straight from one book to another.
    Rebind {
        from: Shelf,
        page: usize,
        into: Shelf,
    },
}
/// A book: the one in the off hand, or one at a place in the pack.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Shelf {
    Held,
    Packed(usize),
}

/// A loose item lying on the ground.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Loose {
    pub thing: Thing,
    pub at: Vec2,
    /// Height of the floor it lies on.
    pub lift: f32,
}
impl std::ops::Deref for Loose {
    type Target = Thing;
    fn deref(&self) -> &Thing {
        &self.thing
    }
}
pub const PICKUP_REACH: f32 = 1.25;
pub const ITEM_GAP: f32 = 0.6;

/// First ID, first position and spacing of each group. It ends where the ID of another begins.
const ROWS: [(&str, Vec2, f32); 49] = [
    ("A", vec2(-6.3, 2.85), 0.7),
    ("B", vec2(-2.7, 3.05), 0.62),
    ("F", vec2(0.6, 3.05), 0.65),
    ("G", vec2(3.05, 3.36), 0.65),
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
    ("S08", vec2(-6.92, 8.7), 0.62),
    ("U", vec2(-2.8, 8.7), 0.75),
    ("V", vec2(1.9, 8.7), 0.62),
    ("W", vec2(-6.3, 9.4), 0.62),
    ("X", vec2(-2.8, 9.4), 0.75),
    ("T25", vec2(-6.3, 10.05), 0.85),
    ("Z38", vec2(-5.45, 10.05), 0.83),
    ("S06", vec2(-1.24, 10.05), 0.62),
    ("S09", vec2(0., 10.05), 0.62),
    ("Z46", vec2(2.1, 10.05), 0.85),
    ("I03", vec2(-6.3, 10.7), 0.85),
    ("I11", vec2(0.6, 10.7), 0.65),
    ("I16", vec2(3.9, 10.7), 0.65),
    ("I21", vec2(-6.3, 11.6), 0.62),
    ("I26", vec2(-3., 11.6), 0.62),
    ("Z15", vec2(0.3, 11.6), 0.62),
    ("Z20", vec2(3.7, 11.6), 0.85),
    ("Z44", vec2(5.4, 11.6), 0.85),
    ("Y", vec2(-6.3, 12.4), 0.85),
    ("Z", vec2(-6.3, 13.4), 0.95),
    ("Z14", vec2(6.05, 13.4), 0.62),
    ("T10", vec2(-6.1, 14.05), 0.75),
    ("Y16", vec2(0., 14.05), 0.85),
    ("T04", vec2(3., 14.05), 0.75),
    ("I31", vec2(4., 14.05), 0.75),
    ("Z22", vec2(-6.1, 14.7), 0.8),
    ("T18", vec2(-6.1, 15.35), 0.7),
    ("Z42", vec2(0., 15.35), 0.8),
    ("T30", vec2(-6.1, 16.), 0.7),
];

/// South of this lie the better tools and all raw things.
pub(super) const LATER_ROWS: f32 = 10.;
/// The last row that reserves a view to the south. Further goods fit in that clearing.
pub(super) const LAST_CLEARING: f32 = 13.4;

/// Where the blink ring lies: by itself, a few steps from the start.
pub(crate) const BLINK_RING_AT: Vec2 = vec2(0.9, 1.7);

/// The filled Herbal lies by itself on the other side of the start.
const FIRST_BOOK: &str = "G02";
pub(crate) const FIRST_BOOK_AT: Vec2 = vec2(-0.9, 1.75);
const FIRST_PAGES: [&str; 4] = ["X01", "X02", "X04", "X06"];

/// An item as it lies in the world, runes in a pile.
pub(super) fn pile(id: &str, at: Vec2) -> Loose {
    let mut thing = Thing::new(index(id).unwrap());
    if ITEMS[usize::from(thing.item)].kind == Kind::Rune {
        thing.count = RUNE_PILE;
    }
    Loose {
        thing,
        at,
        lift: 0.,
    }
}
/// The belt that everybody starts with: one bronze tool of each kind.
pub fn first_belt() -> [Option<ItemIndex>; BELT.len()] {
    BELT.map(|(name, _)| named(&format!("Bronze {name}")))
}
/// The blink ring and the filled Herbal, a few steps from the start.
pub(super) fn first(start: Vec2) -> Vec<Loose> {
    let ring = pile(BLINK_RING, start + BLINK_RING_AT);
    let mut book = pile(FIRST_BOOK, start + FIRST_BOOK_AT);
    book.thing.pages = FIRST_PAGES.map(Page::new).to_vec();
    vec![ring, book]
}
/// Every ordinary item but the Threefold pendant and the relics once, grouped by kind south of the start.
/// For the field of the rule tests.
pub fn layout() -> super::Ground<Loose> {
    let first = first(Vec2::ZERO);
    let mut all: Vec<_> = (ITEMS.iter().enumerate())
        .map(|(n, item)| {
            let own = ROWS.iter().filter(|r| r.0 <= item.id).max_by_key(|r| r.0);
            let (id, start, gap) = *own.unwrap();
            let n = n - ITEMS.partition_point(|i| i.id < id);
            pile(item.id, start + Vec2::X * (gap * n as f32))
        })
        .filter(|l| l.info().id != THREEFOLD && l.info().kind != Kind::Relic && !l.info().rare())
        .filter(|l| first.iter().all(|f| f.item != l.item))
        .collect();
    all.extend(first);
    all.sort_by_key(|l| l.item);
    all.into()
}

pub(crate) fn clear(at: Vec2, lift: f32, land: &Land, actors: &[Actor]) -> bool {
    let inside = match land.solid {
        Some(solid) => (solid.stand(at, lift) - lift).abs() < 0.3 && solid.room(at, lift),
        None => at.abs().max_element() < 20.,
    };
    inside
        && depth_at(at, lift) == 0.
        && !around(Some(land), actors.len(), at, at, 1.4)
            .iter()
            .any(|&j| {
                let a = &actors[j];
                a.kind.rooted() && level(a.lift, lift) && a.at.distance(at) < a.radius() + 0.3
            })
}

/// The closest free spot to `at`, so dropped items never pile up.
/// It stays on its floor and on its side of a wall.
pub(crate) fn settle(
    items: &mut super::Ground<Loose>,
    thing: Thing,
    at: Vec2,
    lift: f32,
    land: &Land,
    actors: &[Actor],
) {
    let apart = |p: Vec2, l: &Loose| l.at.distance(p) >= ITEM_GAP || !level(l.lift, lift);
    let at = (0..400)
        .map(|i| at + Vec2::from_angle(i as f32 * 2.4) * (0.17 * (i as f32).sqrt()))
        .find(|&p| {
            items.nearby(p, ITEM_GAP).all(|(_, l)| apart(p, l))
                && clear(p, lift, land, actors)
                && reaches(land.solid, at, lift, p, lift)
                && land
                    .solid
                    .is_none_or(|w| foot::reached(p, foot::storey_at(p, w.stand(p, lift))))
        })
        .unwrap_or(at);
    let lift = land.solid.map_or(0., |solid| solid.stand(at, lift));
    items.push(Loose { thing, at, lift });
}

/// Starting equipment of the five other humans.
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
        let lies = |i: &Item| i.id != THREEFOLD && i.kind != Kind::Relic && !i.rare();
        let laid = (0u16..).zip(&ITEMS).filter(|(_, i)| lies(i));
        assert!(laid.map(|(n, _)| n).eq(all.iter().map(|l| l.item)));
        for (i, a) in all.iter().enumerate() {
            for b in &all[..i] {
                assert!(a.at.distance(b.at) >= ITEM_GAP, "{a:?} {b:?}");
            }
        }
    }
    #[test]
    fn every_rare_piece_can_be_worn_and_packed_again() {
        for i in ITEMS.iter().filter(|i| i.ability().is_some()) {
            let item = index(i.id).unwrap();
            let mut g = Gear::default();
            g.stow(Thing::new(item)).unwrap();
            g.arrange(Pick::Wear(0)).unwrap();
            let slot = g.worn.iter().position(|s| *s == Some(item)).unwrap();
            assert!(g.pack.is_empty());
            g.arrange(Pick::Stow(slot)).unwrap();
            assert_eq!(g.pack, [Thing::new(item)]);
            assert!(g.worn.iter().all(Option::is_none));
        }
    }

    #[test]
    fn mauls_replace_both_hands_and_leave_the_book_intact() {
        for id in ["A07", "A08"] {
            let mut g = gear(&["F04", DRAGON_BOOK, BREATH_PAGE]);
            let page = Page::new(BREATH_PAGE);
            assert_eq!(page.uses, 5);
            assert_eq!(g.held_limit(), 9);
            assert_eq!(g.book, [page]);
            let maul = index(id).unwrap();
            assert_eq!(belt_place(maul), None);
            let mut old = g.pick_up(Thing::new(maul)).unwrap();
            assert_eq!(hands(&g), [Some(id); 2]);
            assert_eq!(g.hand_for(Action::Axe, true), Some(MAIN));
            assert_eq!(g.action(MAIN), Some(Action::Axe));
            assert!(g.book.is_empty());
            assert_eq!(old.len(), 2);
            assert_eq!(old[0].info().id, "F04");
            assert_eq!(g.take(old.pop().unwrap()).unwrap(), [Thing::new(maul)]);
            assert_eq!(hands(&g), [None, Some(DRAGON_BOOK)]);
            assert_eq!(g.book, [page]);
        }
    }

    #[test]
    fn knives_fill_main_then_off_and_two_handed_items_clear_both() {
        let mut g = gear(&["B01"]);
        assert_eq!(hands(&g), [Some("B01"), None]);
        assert_eq!(g.equip(index("B02").unwrap()), [0u16; 0]);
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
        assert_eq!(g.drop_held().map(|t| t.item), index("E01"));
        assert_eq!(hands(&g), [None, None]);
    }
    #[test]
    fn rings_fill_both_slots_then_replace_the_first() {
        let id = |id: &str| index(id).unwrap();
        let rings = |g: &Gear| RINGS.map(|s| g.item(s).map(|i| i.id));
        let mut g = gear(&["P01"]);
        assert_eq!(rings(&g), [Some("P01"), None]);
        assert_eq!(g.equip(id("P08")), [0u16; 0]);
        assert_eq!(rings(&g), [Some("P01"), Some("P08")]);
        assert_eq!(
            [g.blinks(0), g.blinks(1), g.blinks(2)],
            [false, true, false]
        );
        assert_eq!(g.equip(id("P02")), [id("P01")]);
        assert_eq!(rings(&g), [Some("P02"), Some("P08")]);
        assert_eq!(g.drop_pick(Pick::DropWorn(RING)).unwrap().item, id("P02"));
        assert_eq!(rings(&g), [None, Some("P08")]);
        g.equip(id("P03"));
        assert_eq!(rings(&g), [Some("P03"), Some("P08")]);
        assert_eq!(g.drop_pick(Pick::DropWorn(RING2)).unwrap().item, id("P08"));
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
        let at = all.iter().find(|l| l.info().id == BLINK_RING).unwrap().at;
        assert!(at.length() > PICKUP_REACH && at.length() < 2.5);
        assert!(
            all.iter()
                .all(|l| l.at == at || l.at.distance(at) > PICKUP_REACH)
        );
    }
    /// Copied from the balance sheet of the skills. Recipes find things by these names.
    const NAMES: &str = "Bronze axe, Iron axe, Steel axe, Mithril axe, Adamant axe, \
        Bronze pickaxe, Iron pickaxe, Steel pickaxe, Mithril pickaxe, Adamant pickaxe, \
        Bronze sickle, Iron sickle, Steel sickle, Mithril sickle, Adamant sickle, \
        Bronze hammer, Iron hammer, Steel hammer, Mithril hammer, Adamant hammer, \
        Bronze needle, Iron needle, Steel needle, Mithril needle, Adamant needle, \
        Bronze chisel, Iron chisel, Steel chisel, Mithril chisel, Adamant chisel, \
        Fishing rod, Lasso, Whistle, \
        Copper ore, Tin ore, Iron ore, Silver ore, Gold ore, Mithril ore, Platinum ore, \
        Adamant ore, Coal, Rough amethyst, Rough sapphire, Rough emerald, Rough ruby, \
        Rough diamond, Jade, Quartz, Slate, Sandstone, Ancient log, Hemp, Reeds, Leaves, Heartleaf, Flax, Quickroot, \
        Moss, Berries, Pearl, Stag hide, Antler, Fleece, Feather, Bronze arrowheads, \
        Iron arrowheads, Steel arrowheads, Mithril arrowheads, Adamant arrowheads, Linen, \
        Parchment, Hide, Thick hide, Pelt, Horn, Silver hair, Black feather, Silk, Venom, \
        Shell plates, Shell, Bones, Skull, Pale cloth, Blood vial, Ice, Boulder, Wheat, \
        Flour, Honey, Milk, Mushrooms, Coconut, Dates, Cactus, Swamp herbs, Lichen, Nightshade, \
        Old World Coin, Soul rune";

    #[test]
    fn raw_things_and_tools_have_the_names_of_the_balance_sheet() {
        let new = |id: &str| ("I".."J").contains(&id) || id > "Y";
        // The seal of the guards is no thing of the balance sheet.
        let ours: Vec<_> = (ITEMS.iter().filter(|i| new(i.id) && i.id != SEAL))
            .map(|i| i.name)
            .collect();
        // The first iron tool comes after both bronze ones.
        let mut names: Vec<_> = NAMES.split(", ").collect();
        names[1..6].rotate_right(1);
        assert_eq!(ours, names);
        let mut all: Vec<_> = ITEMS.iter().map(|i| i.name).collect();
        all.sort();
        assert!(all.windows(2).all(|w| w[0] != w[1]));
    }
    #[test]
    fn old_world_coins_stack_and_drop_without_loss() {
        let mut g = Gear::default();
        let coin = index("Z49").unwrap();
        let pile = |count| Thing {
            count,
            ..Thing::new(coin)
        };
        assert!(g.pick_up(pile(2)).unwrap().is_empty());
        assert!(g.pick_up(pile(3)).unwrap().is_empty());
        assert_eq!(g.pack, [pile(5)]);
        assert_eq!(g.pick_up(pile(u16::MAX)), Err(pile(u16::MAX)));
        assert_eq!(g.drop_pick(Pick::DropPack(0)), Some(pile(1)));
        assert_eq!(g.drop_pick(Pick::DropStack(0)), Some(pile(4)));
        assert!(g.pack.is_empty());
    }
    #[test]
    fn arrowheads_and_feathers_pile_up_and_ore_does_not() {
        let mut g = Gear::default();
        let thing = |id: &str, count| Thing {
            count,
            ..Thing::new(index(id).unwrap())
        };
        for _ in 0..40 {
            g.stow(thing("Z14", 5)).unwrap();
            g.stow(thing("Z16", 15)).unwrap();
        }
        g.stow(thing("Z17", 15)).unwrap();
        assert_eq!(g.pack.len(), 3);
        assert_eq!(g.count(index("Z14").unwrap()), 200);
        assert_eq!(g.count(index("Z16").unwrap()), 600);
        assert_eq!(g.drop_pick(Pick::DropPack(1)).unwrap().count, 1);
        assert_eq!(g.drop_pick(Pick::DropStack(1)).unwrap().count, 599);
        for n in 3..=PACK_SLOTS {
            assert_eq!(g.pack.len(), n - 1);
            g.stow(thing("Y03", 1)).unwrap();
        }
        assert!(g.stow(thing("Z02", 1)).is_err());
        g.stow(thing("Z14", 1)).unwrap();
    }
    #[test]
    fn a_small_tool_leaves_the_off_hand_free_and_hits_like_a_fist() {
        for id in ["I11", "I20", "I23", "I30", "I31", "I32", "I33"] {
            let mut g = gear(&["B01", id]);
            assert_eq!(hands(&g), [Some(id), None], "{id}");
            assert_eq!(g.action(MAIN), Some(Action::Punch));
            g.equip(index("H01").unwrap());
            assert_eq!(hands(&g), [Some(id), Some("H01")]);
            assert_eq!(g.action(OFF), Some(Action::Block));
        }
    }
    #[test]
    fn packs_count_and_armor_stays_modest() {
        let mut g = gear(&["T01", "T01", "R01"]);
        assert_eq!(g.count(index("T01").unwrap()), 2);
        assert!(g.worn.iter().all(Option::is_none));
        assert!(g.spend(index("R01").unwrap()) && !g.spend(index("R01").unwrap()));
        let bronze = gear(&["J01", "K01", "L01"]).protection(&Numbers::default());
        let full = gear(&["J05", "K05", "L05", "M04", "N02"]).protection(&Numbers::default());
        assert!(bronze > 0. && bronze < full && full < 0.34);
    }
}
