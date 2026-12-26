//! What the UI says about items. Every number comes from the simulation.
use super::page::{BAD, GOOD, MUTED};
use bellward_effects::sim::{Action, Fighter, Numbers, Snapshot, arrow, items::*};
use std::cmp::Ordering;

/// Seconds a line stays in the log.
pub const LOG_TIME: f32 = 6.;

pub const SLOTS: [&str; 12] = [
    "Main hand",
    "Off hand",
    "Arrows",
    "Head",
    "Chest",
    "Legs",
    "Feet",
    "Hands",
    "Cape",
    "Ring X",
    "Necklace",
    "Ring C",
];
pub const RING_KEYS: [&str; 2] = ["X", "C"];

/// What is happening to the player: glyph, words, and seconds left if it ends.
pub fn chips(s: &Snapshot, f: &Fighter) -> Vec<((&'static str, &'static str), Option<u32>)> {
    let mut all = vec![];
    if s.actors[0].hp <= 0. {
        return vec![(("fallen", "Fallen"), None)];
    }
    if f.frozen > 0. {
        all.push((("frost", "Frozen"), None));
    } else if f.doll.is_some() {
        all.push((("push", "Knocked down"), None));
    }
    if f.stagger > 0 {
        all.push((("push", "Staggered: your guard broke"), None));
    }
    if s.actors[0].heat > 0. {
        all.push((("burn", "Burning"), None));
    }
    if f.depth > 1.04 {
        all.push((("wet", "Swimming: your hands are busy"), None));
    } else if f.wet > 0. {
        all.push((("wet", "Wet"), None));
    }
    if f.haste > 0 {
        let quick = "Quick: stamina returns twice as fast";
        all.push((("boots", quick), Some(f.haste.div_ceil(60))));
    }
    all
}
/// Why no spell can start now.
pub fn no_cast(s: &Snapshot, f: &Fighter) -> Option<&'static str> {
    if f.ghost.is_some() {
        Some("Not as a ghost")
    } else if s.actors[0].hp <= 0. {
        Some("You fell")
    } else if f.frozen > 0. {
        Some("Not while frozen")
    } else if f.doll.is_some() {
        Some("Not while knocked down")
    } else if f.stagger > 0 {
        Some("Not while you stagger")
    } else {
        None
    }
}
/// The potion Q would drink, or the one it would offer at full health.
pub fn potion(s: &Snapshot, f: &Fighter) -> Option<u8> {
    let any = || (f.gear.pack.iter().map(|t| t.item)).find(|&i| is_potion(i));
    f.next_potion(s.actors[0].hp, &s.balance()).or_else(any)
}
pub fn is_potion(item: u8) -> bool {
    ITEMS[usize::from(item)].kind == Kind::Potion
}

/// Lowest and highest damage of one hit with an item.
fn damage_of(item: &Item, ammo: Option<&Item>) -> Option<[f32; 2]> {
    let n = Numbers::default();
    let action = match item.kind {
        Kind::Sword => Action::Sword,
        Kind::Knife => Action::Knife,
        Kind::Axe => Action::Axe,
        Kind::Pick => Action::Pick,
        Kind::Staff => Action::Staff,
        Kind::Wand => Action::Wand,
        Kind::Bow => return Some(arrow::damage(item.tier, ammo.map_or(1, |a| a.tier), &n)),
        _ => return None,
    };
    Some([n.strike(action)? * n.tier_damage(item.tier); 2])
}
fn range([low, high]: [f32; 2]) -> String {
    if low == high {
        format!("{high:.0}")
    } else {
        format!("{low:.0} to {high:.0}")
    }
}
/// Damage of a hand as it is now, or what it does instead.
pub fn hand(gear: &Gear, hand: usize) -> String {
    match gear.action(hand) {
        None if gear.worn[AMMO].is_none() => "Needs arrows".into(),
        None => "Holds the bow".into(),
        Some(Action::Bow) if gear.worn[AMMO].is_none() => "Needs arrows".into(),
        Some(Action::Block) => "Blocks".into(),
        Some(action) => {
            let item = gear.item(hand).and_then(|i| damage_of(i, gear.item(AMMO)));
            let bare = || [Numbers::default().strike(action).unwrap_or(0.); 2];
            format!("{} damage", range(item.unwrap_or_else(bare)))
        }
    }
}
/// What a tool of the belt is for.
pub fn job(kind: Kind) -> &'static str {
    match kind {
        Kind::Axe => "Fells trees.",
        Kind::Pick => "Breaks rocks.",
        Kind::Sickle => "Cuts hemp, reeds, flax, leaves and moss.",
        Kind::Hammer => "Shapes metal at an anvil.",
        Kind::Knife => "Carves bows and arrows at a workbench.",
        Kind::Needle => "Sews cloth and leather at a workbench.",
        Kind::Chisel => "Cuts gems at a workbench and runes at a rune table.",
        _ => "",
    }
}
/// One or two plain sentences on what an item does now.
pub fn about(gear: &Gear, index: u8) -> String {
    let n = Numbers::default();
    let item = &ITEMS[usize::from(index)];
    if let Some(d) = damage_of(item, gear.item(AMMO)) {
        let what = match item.kind {
            Kind::Bow => "Hold to draw, release to shoot.",
            _ => job(item.kind),
        };
        return format!("{} damage. {what}", range(d));
    }
    if let Some(stops) = armor(item) {
        return format!("Stops {stops:.1}% of weapon damage.");
    }
    if let Some(use_of) = purpose(item.id) {
        return use_of.into();
    }
    match item.kind {
        kind if belt_place(index).is_some() => job(kind).into(),
        Kind::Shield => "Hold to stop weapons and arrows from the front and halve spells.".into(),
        Kind::Arrow => {
            let more = (n.tier_damage(item.tier) - 1.) * 50.;
            if more > 0. {
                format!("Arrows for a bow. {more:.0}% more damage than bronze.")
            } else {
                "Arrows for a bow.".into()
            }
        }
        Kind::Ring if item.id == BLINK_RING => "Blink toward the cursor.".into(),
        Kind::Ring => "This ring has no power yet.".into(),
        Kind::Potion if item.id == "T01" => format!("Restores {} health.", n.potions.health),
        Kind::Potion => format!(
            "Fills your stamina, which returns twice as fast for {} s.",
            n.potions.haste / 60
        ),
        Kind::Book if item.slot == Slot::Pack => {
            format!("Stores {} pages. It cannot be held.", book_limit(index))
        }
        Kind::Book => format!(
            "Holds {} pages. Page spells need it in your hand.",
            book_limit(index)
        ),
        Kind::Bag => "Keeps all your runes in one place.".into(),
        Kind::Rune => {
            let [one, two, three] = [1, 2, 3].map(|power| n.rune_cost(power));
            format!("Spells of its element cost {one}, {two} or {three}.")
        }
        Kind::Page => {
            let spell = item.name.trim_end_matches(" page");
            format!("Lets you cast {spell} from the book in your hand.")
        }
        Kind::Necklace if item.id == THREEFOLD => threefold(n.threefold),
        Kind::Cape | Kind::Necklace => "Worn for looks. It has no effect yet.".into(),
        _ => "It has no use yet.".into(),
    }
}
fn threefold(times: f32) -> String {
    if times == 3. {
        "Triples the damage you do.".into()
    } else {
        format!("Your damage counts {times} times.")
    }
}
/// What a raw thing is made into.
fn purpose(id: &str) -> Option<&'static str> {
    Some(match id {
        "Y01" => "Smelted with tin ore into bronze bars.",
        "Y02" => "Smelted with copper ore into bronze bars.",
        "Y03" => "Smelted into iron bars, or with coal into steel bars.",
        "Y04" => "Smelted into silver bars.",
        "Y05" => "Smelted into gold bars.",
        "Y06" => "Smelted with coal into mithril bars.",
        "Y07" => "Smelted into platinum bars.",
        "Y08" => "Smelted with coal into adamant bars.",
        "Y09" => "Smelted with ore into steel, mithril and adamant bars.",
        "Y10" => "Cut into an amethyst.",
        "Y11" => "Cut into a sapphire.",
        "Y12" => "Cut into an emerald.",
        "Y13" => "Cut into a ruby.",
        "Y14" => "Cut into a diamond.",
        "Y15" => "Set into a jade staff.",
        "Z01" => "Carved into ancient bows and jade staffs.",
        "Z02" => "Twisted into hemp rope.",
        "Z03" => "Woven into reed capes.",
        "Z04" => "Made into leaf capes, leaf necklaces and herbals.",
        "Z05" => "Brewed into health potions.",
        "Z06" => "Woven into linen.",
        "Z07" => "Brewed into stamina potions.",
        "Z08" => "Lines moss gloves and moss boots.",
        "Z09" => "Dyes hats and capes.",
        "Z10" => "Set into pearl staffs and pearl rings.",
        "Z11" => "Made into stag leather or parchment.",
        "Z12" => "Carved into ivory wands and bone bows.",
        "Z13" => "Lines boots and capes.",
        "Z14" => "Made into arrows with logs and arrowheads.",
        "Z15" => "Made into bronze arrows with logs and feathers.",
        "Z16" => "Made into iron arrows with logs and feathers.",
        "Z17" => "Made into steel arrows with logs and feathers.",
        "Z18" => "Made into mithril arrows with logs and feathers.",
        "Z19" => "Made into adamant arrows with logs and feathers.",
        "Z20" => "Sewn into clothes, hats and capes.",
        "Z21" => "Made into books and spell pages.",
        _ => return None,
    })
}
/// Percent of weapon damage a piece of armor stops.
fn armor(item: &Item) -> Option<f32> {
    let slot = match item.slot {
        Slot::Head => 0,
        Slot::Chest => 1,
        Slot::Legs => 2,
        Slot::Feet => 3,
        Slot::Hands => 4,
        _ => return None,
    };
    Some(Numbers::default().armor[slot] * f32::from(item.tier))
}

/// What taking an item would do.
pub struct Change {
    pub place: String,
    pub effect: Option<(Ordering, String)>,
}
pub fn change(gear: &Gear, index: u8) -> Change {
    let item = &ITEMS[usize::from(index)];
    if belt_place(index).is_some_and(|place| gear.belt[place].is_none()) {
        return Change {
            place: "Goes on your belt".into(),
            effect: None,
        };
    }
    let mut after = gear.clone();
    let old: Vec<_> = after
        .equip(index)
        .into_iter()
        .map(|i| &ITEMS[usize::from(i)])
        .collect();
    let slot = (0..after.worn.len())
        .find(|&s| after.worn[s] == Some(index) && gear.worn[s] != after.worn[s]);
    let names: Vec<_> = old.iter().map(|i| i.name).collect();
    let book = gear
        .item(OFF)
        .filter(|_| after.book.len() > gear.book.len());
    let place = match (slot, item.slot) {
        (_, Slot::Pack) if book.is_some() => format!("Goes in the {}", book.unwrap().name),
        (_, Slot::Pack) => match gear.count(index) {
            0 => "Goes in the pack".into(),
            n => format!("You have {n}"),
        },
        (Some(s), Slot::Ring) => {
            let key = if s == RING { "X" } else { "C" };
            if names.is_empty() {
                format!("Goes on ring slot {key}")
            } else {
                format!("Slot {key}: replaces {}", names[0])
            }
        }
        _ if !names.is_empty() => format!("Replaces {}", names.join(" and ")),
        (_, Slot::Both) => "Needs both hands".into(),
        (Some(s), _) => format!("{} slot is empty", SLOTS[s]),
        _ => String::new(),
    };
    let ammo = gear.item(AMMO);
    let effect = if let Some(new) = damage_of(item, ammo) {
        let best = |i: &&Item| damage_of(i, ammo).map(|d| d[1]);
        let was = old.iter().filter_map(best).max_by(f32::total_cmp);
        was.map(|was| compare("Damage", was, new[1], ""))
    } else if armor(item).is_some() {
        let n = Numbers::default();
        let stops = [gear, &after].map(|g| g.protection(&n) * 100.);
        Some(compare("Armor", stops[0], stops[1], "%"))
    } else if item.slot == Slot::Ammo && !old.is_empty() {
        let order = item.tier.cmp(&old[0].tier);
        Some((order, "Arrow damage".into()))
    } else {
        None
    };
    Change { place, effect }
}
/// A share of damage as text. An empty sum is -0.0, which must not show its sign.
pub fn percent(v: f32) -> String {
    format!("{:.1}%", if v.abs() < 0.05 { 0. } else { v })
}
fn compare(what: &str, was: f32, new: f32, unit: &str) -> (Ordering, String) {
    let show = |v: f32| match unit {
        "%" => percent(v),
        _ => format!("{v:.0}{unit}"),
    };
    let order = if (new - was).abs() < 0.05 {
        Ordering::Equal
    } else {
        new.total_cmp(&was)
    };
    (order, format!("{what} {} to {}", show(was), show(new)))
}
pub fn tone(order: Ordering) -> u32 {
    match order {
        Ordering::Greater => GOOD,
        Ordering::Less => BAD,
        Ordering::Equal => MUTED,
    }
}
pub fn verdict(order: Ordering) -> &'static str {
    match order {
        Ordering::Greater => "Better",
        Ordering::Less => "Worse",
        Ordering::Equal => "Same",
    }
}

#[test]
fn armor_never_shows_a_negative_zero() {
    let bare = Gear::default();
    assert_eq!(percent(bare.protection(&Numbers::default()) * 100.), "0.0%");
    assert_eq!(percent(-0.04), "0.0%");
    let (_, text) = change(&bare, index("J01").unwrap()).effect.unwrap();
    assert!(text.starts_with("Armor 0.0% to "), "{text}");
}
#[test]
fn pickups_are_compared_with_what_they_replace() {
    use Ordering::*;
    let index = |id| index(id).unwrap();
    let mut g = Gear::default();
    assert_eq!(change(&g, index("P08")).place, "Goes on ring slot X");
    for id in ["A03", "H01", "K03", "P01", "D02"] {
        g.equip(index(id));
    }
    for (id, place, order) in [
        ("A05", "Replaces Steel side sword", Some(Greater)),
        ("A01", "Replaces Steel side sword", Some(Less)),
        (
            "E01",
            "Replaces Steel side sword and Oak buckler",
            Some(Less),
        ),
        ("K01", "Replaces Steel cuirass", Some(Less)),
        ("J01", "Head slot is empty", Some(Greater)),
        ("P08", "Goes on ring slot C", None),
        ("D02", "Replaces Iron arrow", Some(Equal)),
        ("H05", "Replaces Oak buckler", None),
        ("T01", "Goes in the pack", None),
    ] {
        let c = change(&g, index(id));
        assert_eq!(
            (c.place.as_str(), c.effect.map(|e| e.0)),
            (place, order),
            "{id}"
        );
    }
    // A page goes in the held book while it has room.
    assert_eq!(change(&g, index("X01")).place, "Goes in the pack");
    g.equip(index("G01"));
    for _ in 0..4 {
        assert_eq!(change(&g, index("X01")).place, "Goes in the Quill book");
        g.equip(index("X01"));
    }
    assert_eq!(change(&g, index("X01")).place, "Goes in the pack");
    g.equip(index("P02"));
    assert_eq!(
        change(&g, index("P08")).place,
        "Slot X: replaces Sun signet"
    );
}
