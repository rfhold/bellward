//! What the UI says about items. Every number comes from the simulation.
use super::page::{BAD, GOOD, MUTED};
use crate::keys::{Act, Table};
use bellward_effects::sim::items::ItemIndex;
use bellward_effects::sim::{
    Action, Balance, Fighter, Numbers, Recipe, Snapshot, arrow,
    items::*,
    teleport::{self, CIRCLES, Why},
};
use std::cmp::Ordering;

/// Seconds a line stays in the log.
pub const LOG_TIME: f32 = 6.;

const SLOTS: [&str; 12] = [
    "Main hand",
    "Off hand",
    "Arrows",
    "Head",
    "Chest",
    "Legs",
    "Feet",
    "Hands",
    "Cape",
    "First ring",
    "Necklace",
    "Second ring",
];
/// What uses the two rings.
pub const RING_KEYS: [Act; 2] = [Act::Ring, Act::Ring2];
/// The name of a worn slot. That of a ring goes by its key.
pub fn slot_name(keys: &Table, slot: usize) -> String {
    let ring = RINGS.iter().position(|&ring| ring == slot);
    let key = ring.and_then(|n| keys.name(RING_KEYS[n]));
    key.map_or(SLOTS[slot].into(), |key| format!("Ring {key}"))
}

/// What is happening to the player: glyph, words, and seconds left. Those with seconds come last.
pub fn chips(s: &Snapshot, f: &Fighter) -> Vec<((&'static str, &'static str), Option<u32>)> {
    let mut all = vec![];
    if f.wisp.is_some() {
        return all;
    }
    if s.actors[s.you()].hp <= 0. {
        return vec![(("fallen", "Fallen"), None)];
    }
    if f.frozen > 0. {
        all.push((("frost", "Frozen"), None));
    } else if f.doll.is_some() {
        all.push((("push", "Knocked down"), None));
    }
    if f.ails.has(bellward_effects::sim::ails::Ail::Falter) {
        all.push((("push", "Faltering"), None));
    } else if f.stagger > 0 {
        all.push((("push", "Staggered: your guard broke"), None));
    }
    if s.actors[s.you()].heat > 0. {
        all.push((("burn", "Burning"), None));
    }
    if f.depth > 1.04 {
        all.push((("wet", "Swimming: your hands are busy"), None));
    } else if f.wet > 0. {
        all.push((("wet", "Wet"), None));
    }
    if let Some(b) = f.ails.get(bellward_effects::sim::ails::Ail::Poison) {
        all.push((
            ("T04", "Poisoned: drink an Antidote"),
            Some(b.left.div_ceil(60)),
        ));
    }
    if f.meal.left > 0 {
        all.push((
            ("T30", "Fortified: healing is halved"),
            Some(f.meal.left.div_ceil(60)),
        ));
    }
    if f.haste > 0 {
        let quick = "Quick: stamina returns twice as fast";
        all.push((("boots", quick), Some(f.haste.div_ceil(60))));
    }
    if f.endurance > 0 {
        let steady = "Enduring: sprint, rolls and dashes take less stamina";
        all.push((("stride", steady), Some(f.endurance.div_ceil(60))));
    }
    all
}
/// Why no spell can start now.
pub fn no_cast(s: &Snapshot, f: &Fighter) -> Option<&'static str> {
    if f.wisp.is_some() {
        Some("Not as a wisp")
    } else if f.saddle.is_some() {
        Some("Dismount first")
    } else if f.ghost.is_some() {
        Some("Not as a ghost")
    } else if s.actors[s.you()].hp <= 0. {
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
pub fn potion(s: &Snapshot, f: &Fighter) -> Option<ItemIndex> {
    let any = || (f.gear.pack.iter().map(|t| t.item)).find(|&i| is_potion(i));
    f.next_potion(s.actors[s.you()].hp, &s.balance())
        .or_else(any)
}
pub fn is_potion(item: ItemIndex) -> bool {
    ITEMS[usize::from(item)].kind == Kind::Potion
}

/// Lowest and highest damage of one hit with an item.
fn damage_of(item: &Item, ammo: Option<&Item>) -> Option<[f32; 2]> {
    let n = Numbers::default();
    let action = match item.kind {
        Kind::Sword => Action::Sword,
        Kind::Knife => Action::Knife,
        Kind::Axe | Kind::Maul => Action::Axe,
        Kind::Pick => Action::Pick,
        Kind::Staff => Action::Staff,
        Kind::Wand => Action::Wand,
        Kind::Bow => {
            return Some(
                arrow::damage(item.tier, ammo.map_or(1, |a| a.tier), &n)
                    .map(|d| d * item.quality(&n)),
            );
        }
        _ => return None,
    };
    Some([n.strike(action)? * item.weapon_factor(&n); 2])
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
        Kind::Sickle => "Cuts stems, leaves, wheat, moss and lichen.",
        Kind::Hammer => "Shapes metal at an anvil.",
        Kind::Knife => "Carves bows and arrows at a workbench.",
        Kind::Needle => "Sews cloth and leather at a workbench.",
        Kind::Chisel => "Cuts gems at a workbench and runes at a rune table.",
        _ => "",
    }
}
/// One or two plain sentences on what an item does now.
pub fn about(gear: &Gear, index: ItemIndex) -> String {
    let n = Numbers::default();
    let item = &ITEMS[usize::from(index)];
    if let Some(health) = n.meals.get(&index) {
        return format!(
            "+{health} health and maximum. Fades over 4 min. Half healing. Only a stronger meal counts."
        );
    }
    if bellward_effects::sim::food::raw(index) {
        return format!(
            "Raw: costs 4 health. {}",
            purpose(&n, index).unwrap_or_default()
        );
    }
    if item.id == "T46" {
        return "Too burnt to eat.".into();
    }
    if item.id == "I31" {
        return "Equip and hold Use by ripples to fish.".into();
    }
    if let Some(power) = item.ability() {
        let stats = if let Some(d) = damage_of(item, gear.item(AMMO)) {
            format!("{} damage. ", range(d))
        } else if let Some(stops) = armor(item) {
            format!("Stops {stops:.1}% of weapon damage. ")
        } else if item.kind == Kind::Shield {
            format!(
                "Blocks weapons and {:.0}% of spell damage. ",
                (n.weapons.shield * item.quality(&n)).min(1.) * 100.
            )
        } else if item.kind == Kind::Book {
            format!("Room for {} pages. ", book_limit(index))
        } else {
            String::new()
        };
        return format!("{stats}{power}");
    }
    if item.id == BREATH_PAGE {
        return "A page for the Dragon book.".into();
    }
    if item.id == "I32" {
        return "Aim at a wild mount within 9 m. Hold Lasso until it settles.".into();
    }
    if item.id == "I33" {
        return "Choose Whistle from Mount to call your mounts within 60 m.".into();
    }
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
    if item.id == ISLAND {
        return format!(
            "Takes you back to the island in the sky, you alone. Stand still for {} s. It costs no \
             runes and stays yours until you ring the bell there. In the wasteland it stays dark.",
            n.teleport.island / 60
        );
    }
    if let Some(to) = teleport::of(index) {
        let costs = Why::Runes(n.teleport.alone).words(to);
        let (there, party) = (CIRCLES[to].name, n.teleport.party);
        return format!(
            "Takes you to the {there} circle once you have stood in it. \
             It {costs}, {} of each with mounts, or {party} of each with your party.",
            n.teleport.mounts
        );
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
        Kind::Potion if item.id == "T04" => "Stops poison at once.".into(),
        Kind::Potion if item.id == "T03" => format!(
            "Sprint, rolls and dashes take {:.0}% less stamina for {} s.",
            100. - n.potions.effort * 100.,
            n.potions.endurance / 60
        ),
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
        Kind::Relic if item.id == POSSESSION => {
            "Lead any creature with your own keys and all of its moves, while your body stands \
             in a trance."
                .into()
        }
        Kind::Relic if item.id == SEAL => {
            "Whoever keeps the watch never loses its good name.".into()
        }
        Kind::Relic => "Fly about as a small light, through walls and over the sea.".into(),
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
        _ => purpose(&n, index).unwrap_or("Nobody knows what to make of it yet.".into()),
    }
}
fn threefold(times: f32) -> String {
    if times == 3. {
        "Triples the damage you do.".into()
    } else {
        format!("Your damage counts {times} times.")
    }
}
/// What is made from a thing, from the recipes.
fn purpose(n: &Balance, index: ItemIndex) -> Option<String> {
    let needs = |r: &&Recipe| r.needs.iter().any(|(item, _)| *item == index);
    let mut all: Vec<_> = n.recipes.iter().filter(needs).collect();
    all.sort_by_key(|r| r.level);
    let names: Vec<_> = (all.iter())
        .map(|r| ITEMS[usize::from(r.item)].name)
        .collect();
    let text = match names[..] {
        [] => return None,
        [one] => one.into(),
        [a, b] => format!("{a} and {b}"),
        [a, b, c] => format!("{a}, {b} and {c}"),
        [a, b, ..] => format!("{a}, {b} and {} other things", names.len() - 2),
    };
    let fuel = ITEMS[usize::from(index)].name == "Log";
    let fuel = if fuel { "Heats a furnace. " } else { "" };
    Some(format!("{fuel}Needed for {text}."))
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
    Some(item.protection(&Numbers::default(), slot + HEAD))
}

/// What taking an item would do.
pub struct Change {
    pub place: String,
    pub effect: Option<(Ordering, String)>,
}
pub fn change(gear: &Gear, index: ItemIndex, keys: &Table) -> Change {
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
        (None, Slot::Ammo) => "More of these go in the pack".into(),
        (Some(s), Slot::Ring) => {
            let ring = usize::from(s != RING);
            match (names.first(), keys.name(RING_KEYS[ring])) {
                (None, _) => format!("Goes on {}", keys.ring_slot(ring)),
                (Some(old), Some(key)) => format!("Slot {key}: replaces {old}"),
                (Some(old), None) => format!("Replaces {old}"),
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
    let (_, text) = change(&bare, index("J01").unwrap(), &Table::default())
        .effect
        .unwrap();
    assert!(text.starts_with("Armor 0.0% to "), "{text}");
}
#[test]
fn pickups_are_compared_with_what_they_replace() {
    use Ordering::*;
    let index = |id| index(id).unwrap();
    let mut g = Gear::default();
    assert_eq!(
        change(&g, index("P08"), &Table::default()).place,
        "Goes on ring slot X"
    );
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
        ("D02", "More of these go in the pack", None),
        ("D03", "Replaces Iron arrow", Some(Greater)),
        ("H05", "Replaces Oak buckler", None),
        ("T01", "Goes in the pack", None),
    ] {
        let c = change(&g, index(id), &Table::default());
        assert_eq!(
            (c.place.as_str(), c.effect.map(|e| e.0)),
            (place, order),
            "{id}"
        );
    }
    // A page goes in the held book while it has room.
    assert_eq!(
        change(&g, index("X01"), &Table::default()).place,
        "Goes in the pack"
    );
    g.equip(index("G01"));
    for _ in 0..4 {
        assert_eq!(
            change(&g, index("X01"), &Table::default()).place,
            "Goes in the Quill book"
        );
        g.equip(index("X01"));
    }
    assert_eq!(
        change(&g, index("X01"), &Table::default()).place,
        "Goes in the pack"
    );
    g.equip(index("P02"));
    assert_eq!(
        change(&g, index("P08"), &Table::default()).place,
        "Slot X: replaces Sun signet"
    );
}
