//! The docked side panel with its tabs, the right-click list and tooltips.
use super::{atlas::Icon, facts, hud::number, layout::*, page::*};
use crate::grounds::{BASES, CAST_INPUTS, FORMS, Session, label};
use bellward_effects::{
    Range,
    sim::{
        Action::Cast,
        Gear,
        items::{self, ITEMS, MAIN, OFF, RINGS, RUNES, Thing},
        play::Find,
        rules::rune_cost,
    },
};
use bevy::math::Vec2;
use std::cmp::Ordering;

pub fn paint(o: &mut Page, p: &Session, g: &Range, all: &[(Spot, Rect)]) {
    let gear = &g.server.snapshot().play.as_ref().unwrap().fighters[0].gear;
    let size = Vec2::new(o.w, o.h);
    if let Some(screen) = p.screen {
        let b = panel(size, screen, gear.held_limit());
        o.panel(b);
        let name = SCREENS.into_iter().find(|s| s.0 == screen).unwrap().1;
        o.title(b, name);
        match screen {
            Screen::Pack => pack(o, p, gear, b),
            Screen::Worn => worn(o, p, gear, b, all),
            Screen::Elements => elements(o, p, all),
            Screen::Help => help(o, p, b),
        }
    }
    o.panel(strip(size));
    for (to, _, _, icon) in SCREENS {
        let r = find(all, Spot::Tab(to));
        let on = p.screen == Some(to);
        let over = p.hover == Some(Spot::Tab(to));
        if on {
            o.fill(Rect::new(r.x + 1., r.y, r.w - 2., 2.), 0., BRASS, 1.);
        }
        let icon = match to {
            Screen::Worn => Icon::item(items::index("K03").unwrap()),
            _ => Icon::glyph(icon),
        };
        o.icon(icon, r.middle(), 20., if on || over { 1. } else { 0.6 });
    }
    if let Some(list) = &p.menu {
        o.panel(menu(size, list));
        for i in 0..list.deeds.len() {
            let r = find(all, Spot::Deed(i));
            let over = p.hover == Some(Spot::Deed(i));
            if over {
                o.fill(r, 0., LIFT, 1.);
            }
            let (word, _) = list.deeds[i];
            let x = o.text(r.x + 6., r.y + 15., word, SMALL, CREAM);
            let name = ITEMS[usize::from(list.item)].name;
            o.text(x + 4., r.y + 15., name, SMALL, MUTED);
        }
    }
}

fn pack(o: &mut Page, p: &Session, gear: &Gear, b: Rect) {
    let used = format!("{} of {PACK_PLACES}", gear.pack.len());
    o.right(b.x + b.w - 7., b.y + 15.5, &used, SMALL, MUTED);
    for i in 0..PACK_PLACES {
        let r = place(b, i);
        let held = gear.pack.get(i);
        o.cell(r, held.is_some() && p.hover == Some(Spot::Packed(i)));
        if let Some(t) = held {
            o.icon(Icon::item(t.item), r.middle(), 32., 1.);
            let n = match t.info().kind {
                items::Kind::Page => t.uses.into(),
                items::Kind::Book => t.pages.len() as u16,
                _ if t.count > 1 => t.count,
                _ => 0,
            };
            if n > 0 {
                number(o, r, n);
            }
        }
    }
    for (e, n) in gear.runes().into_iter().enumerate() {
        let r = rune(b, e);
        o.cell(r, p.hover == Some(Spot::Rune(e)));
        let icon = Icon::item(items::index(RUNES[e]).unwrap());
        o.icon(icon, r.middle(), 28., if n > 0 { 1. } else { 0.35 });
        number(o, r, n);
    }
    for i in 0..gear.held_limit() {
        let r = leaf(b, i);
        o.cell(r, i < gear.book.len() && p.hover == Some(Spot::Leaf(i)));
        if let Some(page) = gear.book.get(i) {
            o.icon(Icon::item(page.item), r.middle(), 30., 1.);
            number(o, r, page.uses.into());
        }
    }
}

fn worn(o: &mut Page, p: &Session, gear: &Gear, b: Rect, all: &[(Spot, Rect)]) {
    for slot in WORN {
        let r = find(all, Spot::Worn(slot));
        o.cell(r, p.hover == Some(Spot::Worn(slot)));
        if let Some(item) = gear.worn[slot] {
            // A two-handed item is one item: the off hand shows it dimmed.
            let twin = slot == OFF && gear.two_handed();
            let a = if twin { 0.35 } else { 1. };
            o.icon(Icon::item(item), r.middle(), 37., a);
        } else {
            o.shade(Icon::empty(slot), r.middle(), 29., GHOST, 1.);
        }
        if let Some(n) = RINGS.iter().position(|&s| s == slot) {
            o.rim_text(r.x + 4., r.y + 13., facts::RING_KEYS[n], SMALL, MUTED);
        }
    }
    let stops = gear.protection() * 100.;
    for (i, (name, value)) in [
        ("Main hand", facts::hand(gear, MAIN)),
        ("Off hand", facts::hand(gear, OFF)),
        (
            "Armor",
            format!("stops {} of weapon damage", facts::percent(stops)),
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let y = b.y + 128. + i as f32 * 17.;
        o.text(b.x + 7., y, name, SMALL, MUTED);
        o.right(b.x + b.w - 7., y, &value, SMALL, CREAM);
    }
}

/// Left ends of the element's name, its key, and its three spells.
const COLUMN: [f32; 5] = [30., 82., 102., 157., 211.];
fn inputs(o: &mut Page, x: f32, y: f32) {
    for (name, at) in CAST_INPUTS.into_iter().zip(&COLUMN[2..]) {
        o.text(x + at, y, name, SMALL, MUTED);
    }
}
/// What each input casts with one element, on a line around `y`.
fn spells(o: &mut Page, x: f32, y: f32, base: usize, key: Option<usize>) {
    o.icon(Icon::element(base), Vec2::new(x + 15., y), 18., 1.);
    let tone = if key.is_some() { CREAM } else { MUTED };
    o.text(x + COLUMN[0], y + 4.5, BASES[base], SMALL, tone);
    if let Some(key) = key {
        o.text(x + COLUMN[1], y + 4.5, &(key + 1).to_string(), SMALL, MUTED);
    }
    for (spell, at) in FORMS[base].into_iter().zip(&COLUMN[2..]) {
        o.text(x + at, y + 4.5, label(Cast(spell)), SMALL, tone);
    }
}

fn elements(o: &mut Page, p: &Session, all: &[(Spot, Rect)]) {
    for (i, &base) in p.slots.iter().enumerate() {
        let r = find(all, Spot::Key(i));
        o.slot(r, Some(Icon::element(base)), p.hover == Some(Spot::Key(i)));
        if p.slot == i {
            o.chosen(r);
        }
        o.rim_text(r.x + 4., r.y + 13., &(i + 1).to_string(), SMALL, CREAM);
    }
    let first = find(all, Spot::Base(0));
    inputs(o, first.x, first.y - 4.);
    for base in 0..BASES.len() {
        let r = find(all, Spot::Base(base));
        let key = p.slots.iter().position(|&b| b == base);
        if p.hover == Some(Spot::Base(base)) {
            o.fill(r, 0., LIFT, 1.);
        } else if key == Some(p.slot) {
            o.fill(r, 0., CELL_TONE, 1.);
        }
        if key == Some(p.slot) {
            o.fill(Rect { w: 2., ..r }, 0., BRASS, 1.);
        }
        spells(o, r.x, r.y + r.h * 0.5, base, key);
    }
    let r = find(all, Spot::Defaults);
    let over = p.hover == Some(Spot::Defaults);
    let tone = if over { CREAM } else { MUTED };
    o.right(r.x + r.w - 7., r.y + 15.5, "Defaults", SMALL, tone);
}

const HELP: [&[(&str, &str)]; 4] = [
    &[
        ("W A S D", "Walk"),
        ("Shift", "Hold to sprint"),
        ("Ctrl", "Roll"),
        ("Z  E", "Turn the view"),
        ("Wheel", "Zoom view or map"),
    ],
    &[
        ("1 to 5", "Queue up to 3 runes"),
        ("Left", "Spell 1 or main hand"),
        ("Right", "Spell 2 or off hand"),
        ("Space", "Spell 3"),
        ("Middle", "Cast on yourself"),
        ("Backspace", "Clear the queue"),
    ],
    &[
        ("X  C", "Use a ring"),
        ("F", "Take"),
        ("G", "Drop held item"),
        ("Q", "Drink a potion"),
        ("I", "Pack"),
        ("Tab", "Elements"),
    ],
    &[
        ("K", "Change character"),
        ("J", "Change the drill"),
        ("R", "Start again"),
        ("N", "New layout"),
        ("F1", "Hide the display"),
        ("Esc", "Close or pause"),
    ],
];
fn help(o: &mut Page, p: &Session, b: Rect) {
    let mut end = 0f32;
    for (column, groups) in HELP.chunks(2).enumerate() {
        let x = b.x + 7. + column as f32 * 208.;
        let mut y = b.y + TITLE + 16.;
        for rows in groups {
            for (key, what) in *rows {
                o.text(x, y, key, SMALL, CREAM);
                o.text(x + 71., y, what, SMALL, MUTED);
                y += 17.;
            }
            y += 6.;
        }
        end = end.max(y);
    }
    let y = end - 10.;
    o.rule(b.x + 1., y, b.w - 2.);
    inputs(o, b.x, y + 17.);
    for (key, &base) in p.slots.iter().enumerate() {
        spells(o, b.x, y + 30. + key as f32 * 19., base, Some(key));
    }
    // Beside the spells, in what is left of the width.
    let ring =
        "Only the Amethyst signet has a power so far. It blinks, and lies just south of the start.";
    for (n, line) in Page::lines(122., ring, SMALL).iter().enumerate() {
        o.text(b.x + 281., y + 17. + 16. * n as f32, line, SMALL, MUTED);
    }
}

/// What a tooltip says.
#[derive(Default)]
struct Note {
    title: String,
    lines: Vec<(String, u32)>,
    order: Option<Ordering>,
}
impl Note {
    fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            ..Self::default()
        }
    }
    fn say(mut self, line: impl Into<String>) -> Self {
        self.lines.push((line.into(), MUTED));
        self
    }
    fn act(mut self, line: impl Into<String>) -> Self {
        self.lines.push((line.into(), CREAM));
        self
    }
}
fn item_note(gear: &Gear, index: u8) -> Note {
    Note::new(ITEMS[usize::from(index)].name).say(facts::about(gear, index))
}
/// What is inside a book or a bag, and how worn a page is.
fn contents(mut note: Note, thing: &Thing) -> Note {
    if thing.uses > 0 {
        note = note.say(format!("{} uses left", thing.uses));
    }
    for page in &thing.pages {
        let name = ITEMS[usize::from(page.item)].name;
        note = note.say(format!("{name}: {} uses", page.uses));
    }
    note
}
fn slot_note(gear: &Gear, slot: usize) -> Note {
    match gear.worn[slot] {
        Some(item) => item_note(gear, item),
        None => Note::new(facts::SLOTS[slot]).say("Empty"),
    }
}
fn describe(p: &Session, g: &Range, spot: Spot) -> Option<Note> {
    let s = g.server.snapshot();
    let play = s.play.as_ref().unwrap();
    let f = &play.fighters[0];
    let gear = &f.gear;
    let spells = |base: usize| {
        let forms = FORMS[base].into_iter().zip(CAST_INPUTS);
        forms.fold(Note::new(BASES[base]), |n, (spell, key)| {
            n.say(format!("{key}: {}", label(Cast(spell))))
        })
    };
    Some(match spot {
        Spot::Tab(to) => {
            let (_, name, key, _) = SCREENS.into_iter().find(|s| s.0 == to).unwrap();
            let note = Note::new(name);
            if key.is_empty() {
                note
            } else {
                note.act(format!("Key: {key}"))
            }
        }
        Spot::Worn(slot) => {
            let mut note = slot_note(gear, slot);
            if gear.worn[slot].is_some() {
                note = note.act("Click for actions");
            }
            // The item underfoot, if it would go in this slot.
            if let Some(Find::Item(i)) = play.within_reach(s.actors[0].at) {
                let item = play.items[i].item;
                let mut after = gear.clone();
                after.equip(item);
                if after.worn[slot] == Some(item) && gear.worn[slot] != Some(item) {
                    let name = ITEMS[usize::from(item)].name;
                    note.lines.push((format!("On the ground: {name}"), CREAM));
                    if let Some((order, text)) = facts::change(gear, item).effect {
                        let line = format!("{}: {text}", facts::verdict(order));
                        note.lines.push((line, facts::tone(order)));
                        note.order = Some(order);
                    }
                }
            }
            note
        }
        Spot::Packed(i) => {
            let thing = gear.pack.get(i)?;
            let item = thing.item;
            let note = contents(item_note(gear, item), thing);
            if facts::is_potion(item) {
                note.act("Click to drink")
            } else {
                note.act("Click for actions")
            }
        }
        Spot::Key(i) => {
            Note::new(BASES[p.slots[i]]).act(format!("Pick an element for key {}", i + 1))
        }
        Spot::Base(base) => {
            let note = Note::new(BASES[base]);
            match p.slots.iter().position(|&b| b == base) {
                Some(key) if key == p.slot => note,
                Some(_) => note.act("Click to trade places"),
                None => note.act(format!("Click to put on key {}", p.slot + 1)),
            }
        }
        Spot::Chip(i) => Note::new(facts::chips(s, f).get(i)?.0.1),
        Spot::Health => {
            let stamina = format!("Stamina {:.0} of 100", f.stamina.floor());
            let hp = s.actors[0].hp.max(0.).ceil();
            Note::new(format!("Health {hp:.0} of 100"))
                .say(stamina)
                .act("Ctrl: roll, costs 30")
        }
        Spot::Rune(e) => Note::new(ITEMS[usize::from(items::index(RUNES[e])?)].name)
            .say(format!("You have {}", gear.runes()[e]))
            .act("Right click: drop 25"),
        Spot::Leaf(i) => {
            let page = gear.book.get(i)?;
            item_note(gear, page.item)
                .say(format!("{} uses left", page.uses))
                .act("Click to take it out")
        }
        Spot::Element(i) => {
            let left = gear.runes()[p.slots[i]];
            let costs = [1, 2, 3].map(|n| rune_cost(n).to_string()).join(", ");
            spells(p.slots[i])
                .say(format!("{left} runes. Levels cost {costs}"))
                .act(format!("Key {}: queue, again for up to 3 runes", i + 1))
        }
        Spot::Ring(n) => slot_note(gear, RINGS[n]).act(format!("Key: {}", facts::RING_KEYS[n])),
        Spot::Potion => match facts::potion(s, f) {
            Some(item) => {
                let mut note = item_note(gear, item);
                for id in ["T01", "T02"] {
                    let item = items::index(id).unwrap();
                    let name = ITEMS[usize::from(item)].name;
                    note = note.say(format!("{name}: {}", gear.count(item)));
                }
                note.act("Key: Q")
            }
            None => Note::new("Potions").say("None in the pack"),
        },
        Spot::Ammo => slot_note(gear, items::AMMO),
        Spot::ZoomIn => Note::new("Closer"),
        Spot::ZoomOut => Note::new("Wider"),
        _ => return None,
    })
}
fn leaves(g: &Range) -> usize {
    let play = g.server.snapshot().play.as_ref().unwrap();
    play.fighters[0].gear.held_limit()
}
/// The tooltip of whatever the mouse is on.
pub fn note(o: &mut Page, p: &Session, g: &Range, all: &[(Spot, Rect)]) {
    let Some(spot) = p.hover.filter(|_| p.menu.is_none()) else {
        return;
    };
    let Some(note) = describe(p, g, spot) else {
        return;
    };
    let mark = if note.order.is_some() { 16. } else { 0. };
    let lines: Vec<_> = (note.lines.iter())
        .flat_map(|(text, tone)| {
            let split = Page::lines(230., text, SMALL);
            split.into_iter().map(|line| (line, *tone))
        })
        .collect();
    let widest = lines.iter().map(|(l, _)| Page::width(l, SMALL));
    let w = widest.fold(Page::width(&note.title, SMALL) + mark, f32::max) + 18.;
    let h = 24. + 15.5 * lines.len() as f32 + if lines.is_empty() { 0. } else { 3. };
    let r = find(all, spot);
    let size = Vec2::new(o.w, o.h);
    let c = console(size);
    let (x, y) = match spot {
        Spot::ZoomIn | Spot::ZoomOut => (r.x - w - 4., r.y),
        Spot::Tab(_) if p.screen.is_none() => (o.w - w, r.y - h - 3.),
        _ if r.x > c.x + c.w => {
            let b = p.screen.map_or(strip(size), |s| panel(size, s, leaves(g)));
            let x = b.x - w - 3.;
            // Stay off the bar.
            let low = if x < c.x + c.w { c.y - h - 3. } else { r.y };
            (x, r.y.min(low))
        }
        Spot::Chip(_) => (r.x, r.y - h - 4.),
        _ => (r.x, c.y - h - 3.),
    };
    let b = Rect::new(x.clamp(0., o.w - w), y.clamp(0., o.h - h), w, h);
    o.panel(b);
    o.text(b.x + 9., b.y + 17., &note.title, SMALL, CREAM);
    if let Some(order) = note.order {
        o.verdict(Vec2::new(b.x + w - 14., b.y + 13.), order);
    }
    for (n, (line, tone)) in lines.iter().enumerate() {
        o.text(b.x + 9., b.y + 34. + 15.5 * n as f32, line, SMALL, *tone);
    }
}

#[test]
fn the_pack_never_holds_equipment() {
    use bellward_effects::sim::items::Slot;
    for (i, item) in ITEMS.iter().enumerate() {
        let mut gear = Gear::default();
        gear.equip(i as u8);
        assert_eq!(gear.pack.is_empty(), item.slot != Slot::Pack, "{}", item.id);
    }
}
