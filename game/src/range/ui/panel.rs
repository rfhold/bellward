//! The docked side panel with its tabs, the right-click list and tooltips.
use super::{
    atlas::Icon,
    facts,
    hud::{Key, number, rune_key},
    layout::*,
    page::*,
    skills, station,
};
use crate::grounds::{BASES, CAST_INPUTS, FORMS, Session, label};
use bellward_effects::{
    Range,
    sim::{
        Action::Cast,
        Gear, Numbers,
        items::{self, BELT, ITEMS, Kind, MAIN, OFF, RINGS, RUNES, Shelf, Thing},
        play::Find,
    },
};
use bevy::math::Vec2;
use std::cmp::Ordering;

pub fn paint(o: &mut Page, p: &Session, g: &Range, all: &[(Spot, Rect)]) {
    let gear = &super::state(g).play.as_ref().unwrap().fighters[0].gear;
    let size = Vec2::new(o.w, o.h);
    if let Some(screen) = p.screen {
        let b = panel(size, screen);
        // Help has the most text.
        if screen == Screen::Help {
            o.sheet(b)
        } else {
            o.panel(b)
        }
        let name = SCREENS.into_iter().find(|s| s.0 == screen).unwrap().1;
        o.title(b, name);
        match screen {
            Screen::Pack => {
                pack(o, p, gear, b);
                books(o, p, g, all);
                station::paint(o, p, g, all);
            }
            Screen::Worn => worn(o, p, gear, b, all),
            Screen::Skills => {
                skills::paint(o, p, g, b);
                skills::teams(o, p, g);
            }
            Screen::Elements => elements(o, p, g, all),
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
        let a = if on || over { 1. } else { 0.6 };
        if to == Screen::Skills {
            skills::bars(o, r.middle(), a);
        } else {
            o.icon(Icon::named(icon), r.middle(), 20., a);
        }
    }
    if let Some(list) = &p.menu {
        o.sheet(menu(size, list));
        for i in 0..list.deeds.len() {
            let r = find(all, Spot::Deed(i));
            let over = p.hover == Some(Spot::Deed(i));
            if over {
                o.fill(r, 0., LIFT, 1.);
            }
            let (verb, what, _) = &list.deeds[i];
            let x = o.text(r.x + 6., r.y + 15., verb, SMALL, CREAM);
            o.text(x + 4., r.y + 15., what, SMALL, MUTED);
        }
    }
}

/// The picture of a thing, with its stack, uses or pages in the corner.
fn thing(o: &mut Page, r: Rect, t: &Thing, a: f32) {
    let icon = match t.info().kind {
        Kind::Page => Icon::page(t.item, t.uses),
        _ => Icon::item(t.item),
    };
    o.icon(icon, r.middle(), 32., a);
    let n = match t.info().kind {
        Kind::Page => t.uses.into(),
        Kind::Book => t.pages.len() as u16,
        _ if t.count > 1 => t.count,
        _ => 0,
    };
    if n > 0 {
        number(o, r, n);
    }
}
/// What is being dragged looks lifted.
fn lifted(p: &Session, spot: Spot) -> f32 {
    if p.drag.as_ref().is_some_and(|d| d.moved && d.from == spot) {
        0.3
    } else {
        1.
    }
}
fn pack(o: &mut Page, p: &Session, gear: &Gear, b: Rect) {
    let used = format!("{} of {PACK_PLACES}", gear.pack.len());
    o.right(b.x + b.w - 7., b.y + 15.5, &used, SMALL, MUTED);
    let open = p.opened(gear);
    for i in 0..PACK_PLACES {
        let r = place(b, i);
        let held = gear.pack.get(i);
        o.cell(r, held.is_some() && p.hover == Some(Spot::Packed(i)));
        if let Some(t) = held {
            thing(o, r, t, lifted(p, Spot::Packed(i)));
        }
        if open == Some(i) {
            o.chosen(r);
        }
    }
}
/// The held book, and the book or bag that is open.
fn books(o: &mut Page, p: &Session, g: &Range, all: &[(Spot, Rect)]) {
    let gear = &super::state(g).play.as_ref().unwrap().fighters[0].gear;
    for (case, b) in cases(&p.view(g, Vec2::new(o.w, o.h))) {
        if case == Case::Station {
            continue;
        }
        o.panel(b);
        let mut end = b.x + b.w - 7.;
        if case != Case::Book(Shelf::Held) {
            let r = find(all, Spot::Shut);
            let tone = if p.hover == Some(Spot::Shut) {
                CREAM
            } else {
                MUTED
            };
            let q = r.middle();
            for side in [Vec2::ONE, Vec2::new(1., -1.)] {
                o.line(q - side * 3.5, q + side * 3.5, 1.4, tone);
            }
            end = r.x - 3.;
        }
        let Case::Book(shelf) = case else {
            o.title(b, "Rune bag");
            let stacks = gear.runes().into_iter().filter(|&n| n > 0).count();
            o.right(
                end,
                b.y + 15.5,
                &format!("{stacks} {}", if stacks == 1 { "stack" } else { "stacks" }),
                SMALL,
                MUTED,
            );
            for (i, &e) in BAG_ORDER.iter().enumerate() {
                let r = rune(b, i);
                let n = gear.runes()[e];
                o.cell(r, p.hover == Some(Spot::Rune(e)));
                let light = if n > 0 { 1.25 } else { 0.45 };
                let first = o.dots.len();
                o.sharp(Icon::rune(e), r.middle(), 34., light);
                o.fade(first, lifted(p, Spot::Rune(e)));
                number(o, r, n);
                o.mid(r.middle().x, r.y + r.h + 12., BASES[e], TINY, MUTED);
            }
            continue;
        };
        let (item, pages, limit) = match shelf {
            Shelf::Held => (gear.worn[OFF].unwrap(), &gear.book, gear.held_limit()),
            Shelf::Packed(i) => {
                let t = &gear.pack[i];
                (t.item, &t.pages, items::book_limit(t.item))
            }
        };
        o.title(b, ITEMS[usize::from(item)].name);
        let count = format!("{} of {limit} pages", pages.len());
        o.right(end, b.y + 15.5, &count, SMALL, MUTED);
        for i in 0..limit {
            let spot = Spot::Leaf(shelf, i);
            let r = find(all, spot);
            let page = pages.get(i);
            let aimed = p.hover == Some(spot);
            o.cell(r, aimed && (page.is_some() || p.drag.is_some()));
            if let Some(page) = page {
                let a = lifted(p, spot);
                o.icon(Icon::page(page.item, page.uses), r.middle(), 33., a);
                number(o, r, page.uses.into());
            }
        }
        if shelf != Shelf::Held {
            let storage = ITEMS[usize::from(item)].slot == items::Slot::Pack;
            let line = if storage {
                "Storage only. Cannot be held to cast."
            } else {
                "In the pack. Hold it to cast from it."
            };
            o.text(b.x + 7., b.y + b.h - 7., line, SMALL, MUTED);
        }
    }
}
/// The thing under the mouse while it is dragged, and what letting go does.
pub fn dragged(o: &mut Page, p: &Session, g: &Range) {
    if p.pointer {
        let at = (g.cursor + Vec2::ONE) * 0.5 * Vec2::new(o.w, o.h);
        let dir = Vec2::new(-0.5, -0.86);
        o.triangle(at - dir * 5., dir, Vec2::new(12., 18.), INK);
        o.triangle(at - dir * 5., dir, Vec2::new(8., 13.), CREAM);
    }
    let Some(d) = p.drag.as_ref().filter(|d| d.moved) else {
        return;
    };
    let f = &super::state(g).play.as_ref().unwrap().fighters[0];
    let at = (g.cursor + Vec2::ONE) * 0.5 * Vec2::new(o.w, o.h);
    let icon = match (d.from, Session::held_by(&f.gear, d.from)) {
        (_, Some((item, uses))) if uses > 0 => Icon::page(item, uses),
        _ => Icon::item(d.item),
    };
    o.icon(icon, at, 34., 0.95);
    if let Some((verb, _)) = p.landing(&f.gear, d.from, p.hover) {
        let w = Page::width(verb, SMALL) + 12.;
        let x = (at.x - w * 0.5).clamp(0., o.w - w);
        let b = Rect::new(x, (at.y - 38.).max(0.), w, 19.);
        o.panel(b);
        o.mid(b.middle().x, b.y + 14., verb, SMALL, CREAM);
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
    let y = b.y + BELT_ROW;
    o.rule(b.x + 1., y, b.w - 2.);
    o.text(b.x + 7., y + 16.5, "Tool belt", SMALL, CREAM);
    let hung = gear.belt.iter().flatten().count();
    let hung = format!("{hung} of {}", BELT.len());
    o.right(b.x + b.w - 7., y + 16.5, &hung, SMALL, MUTED);
    for (i, tool) in gear.belt.iter().enumerate() {
        let r = find(all, Spot::Belt(i));
        o.cell(r, p.hover == Some(Spot::Belt(i)));
        match tool {
            Some(item) => o.icon(Icon::item(*item), r.middle(), 32., lifted(p, Spot::Belt(i))),
            None => o.shade(Icon::tool(i), r.middle(), 27., GHOST, 1.),
        }
    }
    o.rule(b.x + 1., y + 64., b.w - 2.);
    let stops = gear.protection(&Numbers::default()) * 100.;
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
        let y = b.y + BELT_ROW + 80. + i as f32 * 17.;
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
    o.sharp(Icon::rune(base), Vec2::new(x + 15., y), 20., 1.25);
    let tone = if key.is_some() { CREAM } else { MUTED };
    o.text(x + COLUMN[0], y + 4.5, BASES[base], SMALL, tone);
    if let Some(key) = key {
        o.text(x + COLUMN[1], y + 4.5, &(key + 1).to_string(), SMALL, MUTED);
    }
    for (spell, at) in FORMS[base].into_iter().zip(&COLUMN[2..]) {
        o.text(x + at, y + 4.5, label(Cast(spell)), SMALL, tone);
    }
}

fn elements(o: &mut Page, p: &Session, g: &Range, all: &[(Spot, Rect)]) {
    let f = &super::state(g).play.as_ref().unwrap().fighters[0];
    for (i, &base) in p.slots.iter().enumerate() {
        let r = find(all, Spot::Key(i));
        let key = Key {
            base,
            name: i + 1,
            count: (!f.endless).then(|| f.gear.runes()[base]),
            over: p.hover == Some(Spot::Key(i)),
            chosen: p.slot == i,
            blocked: false,
        };
        rune_key(o, r, key);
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
        ("Tap Shift", "Dash a short way"),
        ("Ctrl", "Roll"),
        ("Z  E", "Turn the view"),
        ("Wheel", "Zoom view or map"),
    ],
    &[
        ("1 to 5", "Queue up to 3 runes"),
        ("Left", "Spell 1 or main hand"),
        ("Right", "Spell 2 or off hand"),
        ("Space", "Spell 3. Most"),
        ("", "need a page"),
        ("Middle", "Cast on yourself"),
        ("Backspace", "Clear the queue"),
    ],
    &[
        ("X  C", "Use a ring"),
        ("F", "Take, open a station"),
        ("", "Hold: gather, or"),
        ("", "as a ghost, rise"),
        ("G", "Drop held item"),
        ("Q", "Drink a potion"),
        ("I", "Pack, book, runes"),
        ("Tab", "Elements"),
        ("P", "Invite. Hold: leave"),
        ("B", "Friend, or not"),
        ("Enter", "Talk. Tab: to whom"),
    ],
    &[
        ("K", "Change human"),
        ("J", "Change the drill"),
        ("R", "Start again"),
        ("F1", "Hide the display"),
        ("F5", "Read balance.txt"),
        ("Esc", "Close or pause"),
    ],
];
fn help(o: &mut Page, p: &Session, b: Rect) {
    let mut choice = |r: Rect, name: &str, on: bool, spot: Spot| {
        let over = p.hover == Some(spot);
        if on || over {
            o.fill(r, 0., if over { LIFT } else { CELL_TONE }, 1.);
        }
        if on {
            o.fill(Rect { w: 2., ..r }, 0., BRASS, 1.);
        }
        let tone = if on || over { CREAM } else { MUTED };
        o.text(r.x + 8., r.y + 14.5, name, SMALL, tone);
    };
    for (turning, name) in [(false, "North up"), (true, "Turn with camera")] {
        let on = p.turning == turning;
        choice(bearing(b, turning), name, on, Spot::Bearing(turning));
    }
    for (off, name) in [(false, "Off when they hide you"), (true, "Always off")] {
        choice(roofs(b, off), name, p.roofless == off, Spot::Roofs(off));
    }
    for (row, name) in ["Minimap", "Roofs"].iter().enumerate() {
        let y = b.y + TITLE + ROW * row as f32;
        o.text(b.x + 7., y + 15.5, name, SMALL, CREAM);
        o.rule(b.x + 1., y + ROW - 1., b.w - 2.);
    }
    let mut end = 0f32;
    for (column, groups) in HELP.chunks(2).enumerate() {
        let x = b.x + 7. + column as f32 * 208.;
        let mut y = b.y + TITLE + 2. * ROW + 16.;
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
    let ring = "Only the Amethyst signet has a power so far. It blinks, and lies beside the start.";
    for (n, line) in Page::lines(122., ring, SMALL).iter().enumerate() {
        o.text(b.x + 281., y + 17. + 16. * n as f32, line, SMALL, MUTED);
    }
}

/// What a tooltip says.
#[derive(Default)]
pub(super) struct Note {
    pub title: String,
    pub lines: Vec<(String, u32)>,
    order: Option<Ordering>,
}
impl Note {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            ..Self::default()
        }
    }
    pub fn say(mut self, line: impl Into<String>) -> Self {
        self.lines.push((line.into(), MUTED));
        self
    }
    pub fn act(mut self, line: impl Into<String>) -> Self {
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
        note = note.say(uses(thing.item, thing.uses));
    }
    if thing.info().kind == Kind::Bag {
        for e in BAG_ORDER {
            note = note.say(format!("{}: {}", BASES[e], thing.runes[e]));
        }
    }
    for page in &thing.pages {
        let name = ITEMS[usize::from(page.item)].name;
        note = note.say(format!("{name}: {} left", page.uses));
    }
    note
}
/// What the three levels of a spell cost, in runes.
fn costs(last: &str) -> String {
    let n = Numbers::default();
    let [one, two, three] = [1, 2, 3].map(|power| n.rune_cost(power));
    format!("{one}, {two}{last}{three}")
}
fn uses(item: u8, left: u8) -> String {
    let fresh = items::fresh_uses(item);
    format!("{left} of {fresh} uses left")
}
fn slot_note(gear: &Gear, slot: usize) -> Note {
    match gear.worn[slot] {
        Some(item) => item_note(gear, item),
        None => Note::new(facts::SLOTS[slot]).say("Empty"),
    }
}
fn describe(p: &Session, g: &Range, spot: Spot) -> Option<Note> {
    let s = super::state(g);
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
                note = note
                    .act("Click: put in the pack")
                    .say("Right click or drag for more");
            }
            // The item underfoot, if it would go in this slot.
            if let Some(Find::Item(i)) = play.reachable(s.actors[0].at, s.actors[0].lift) {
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
        Spot::Belt(i) => match gear.belt[i] {
            Some(item) => item_note(gear, item)
                .act("Click: put in the pack")
                .say("Right click or drag for more"),
            None => {
                let (name, kind) = BELT[i];
                let name = format!("{}{}", name[..1].to_uppercase(), &name[1..]);
                Note::new(name)
                    .say("None on the belt")
                    .say(facts::job(kind))
            }
        },
        Spot::Skill(skill) => skills::note(f, skill, &s.balance()),
        Spot::Packed(i) => {
            let thing = gear.pack.get(i)?;
            let item = thing.item;
            let note = contents(item_note(gear, item), thing);
            let click = match thing.info().kind {
                Kind::Potion => "Click: drink",
                Kind::Page => "Click: put in a book",
                Kind::Book | Kind::Bag if p.opened(gear) == Some(i) => "Click: close",
                Kind::Book | Kind::Bag => "Click: open",
                _ if items::belt_place(item).is_some() => "Click: hang on the belt",
                _ if thing.info().slot != items::Slot::Pack => "Click: wear",
                _ => "Click for actions",
            };
            note.act(click).say("Right click or drag for more")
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
            let n = s.balance();
            let stamina = format!("Stamina {:.0} of {:.0}", f.stamina.floor(), n.stamina.all);
            let hp = s.actors[0].hp.max(0.).ceil();
            let most = f.most_health(&n).floor();
            let note = Note::new(format!("Health {hp:.0} of {most:.0}"));
            if let Some(b) = &f.beast {
                let note = note.act("Shift: run").act("F: eat");
                let moves = b.kind.row().moves.iter();
                return Some(moves.fold(note, |note, m| {
                    note.act(format!("{}: {}", m.button.label(), m.name))
                }));
            }
            note.say(stamina)
                .act(format!(
                    "Ctrl: roll, costs {}",
                    n.stamina.roll * f.effort(&n)
                ))
                .act("Shift: sprint, or tap to dash")
        }
        Spot::Rune(e) => Note::new(ITEMS[usize::from(items::index(RUNES[e])?)].name)
            .say(format!("You have {}", gear.runes()[e]))
            .say(format!("Levels cost {}", costs(" and ")))
            .act("Click for actions"),
        Spot::Leaf(shelf, i) => {
            let page = match shelf {
                Shelf::Held => gear.book.get(i),
                Shelf::Packed(b) => gear.pack.get(b)?.pages.get(i),
            }?;
            item_note(gear, page.item)
                .say(uses(page.item, page.uses))
                .act("Click: take it out")
                .say("Right click or drag for more")
        }
        Spot::Shut => Note::new("Close"),
        Spot::Piece(i) => {
            let n = s.balance();
            let item = station::piece(p, &n, i)?;
            let r = n.recipe(item)?;
            let from: Vec<_> = (r.needs.iter())
                .map(
                    |&(item, count)| match (count, ITEMS[usize::from(item)].name) {
                        (1, name) => name.into(),
                        (many, name) => format!("{many} {name}"),
                    },
                )
                .collect();
            let note = item_note(gear, item).say(format!("From {}", from.join(", ")));
            if f.level(r.skill, &n) < r.level {
                note.act(format!("Needs {} {}", r.skill.name(), r.level))
            } else {
                note
            }
        }
        Spot::Element(i) => {
            let base = p.slots[i];
            let mut note = spells(base);
            if !f.endless {
                let (have, costs) = (gear.runes()[base], costs(", "));
                note = note.say(format!("{have} runes. Levels cost {costs}"));
            }
            if let Some(item) = FORMS[base][2].page().filter(|_| !f.endless) {
                note = match gear.page_for(FORMS[base][2]) {
                    Some(page) => note.say(format!("Page: {}", uses(item, page.uses))),
                    None => {
                        let why = format!("{} needs its page", label(Cast(FORMS[base][2])));
                        note.lines.push((why, BAD));
                        note
                    }
                };
            }
            note = note.act(format!("Key {}: queue, again for up to level 3", i + 1));
            if let Some(why) = facts::no_cast(s, f) {
                note.lines.push((why.into(), BAD));
            }
            note
        }
        Spot::Ring(n) => slot_note(gear, RINGS[n]).act(format!("Key: {}", facts::RING_KEYS[n])),
        Spot::Potion => match facts::potion(s, f) {
            Some(item) => {
                let mut note = item_note(gear, item);
                for id in items::POTIONS {
                    let item = items::index(id).unwrap();
                    let name = ITEMS[usize::from(item)].name;
                    note = note.say(format!("{name}: {}", gear.count(item)));
                }
                note.act("Key: Q")
            }
            None => Note::new("Potions").say("None in the pack"),
        },
        Spot::Ammo => slot_note(gear, items::AMMO),
        Spot::North if p.turning => {
            Note::new("The map turns with the camera").act("Click: north up")
        }
        Spot::North => Note::new("North stays up").act("Click: turn with the camera"),
        Spot::ZoomIn => Note::new("Closer"),
        Spot::ZoomOut => Note::new("Wider"),
        _ => return None,
    })
}
/// The tooltip of whatever the mouse is on.
pub fn note(o: &mut Page, p: &Session, g: &Range, all: &[(Spot, Rect)]) {
    let Some(spot) = p.hover.filter(|_| p.menu.is_none() && p.drag.is_none()) else {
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
        Spot::North => (map(size).0.x - MAP - RIM - w - 4., r.y),
        Spot::Tab(_) if p.screen.is_none() => (o.w - w, r.y - h - 3.),
        _ if r.x > c.x + c.w => {
            let b = p.screen.map_or(strip(size), |s| panel(size, s));
            let x = b.x - w - 3.;
            // Stay off the bar.
            let low = if x < c.x + c.w { c.y - h - 3. } else { r.y };
            (x, r.y.min(low))
        }
        Spot::Chip(_) => (r.x, r.y - h - 4.),
        _ => (r.x, c.y - h - 3.),
    };
    let b = Rect::new(x.clamp(0., o.w - w), y.clamp(0., o.h - h), w, h);
    o.sheet(b);
    o.text(b.x + 9., b.y + 17., &note.title, SMALL, CREAM);
    if let Some(order) = note.order {
        o.verdict(Vec2::new(b.x + w - 14., b.y + 13.), order);
    }
    for (n, (line, tone)) in lines.iter().enumerate() {
        o.text(b.x + 9., b.y + 34. + 15.5 * n as f32, line, SMALL, *tone);
    }
}

#[test]
fn help_lines_fit_their_columns() {
    for (key, what) in HELP.into_iter().flatten() {
        assert!(Page::width(key, SMALL) <= 69., "{key}");
        assert!(Page::width(what, SMALL) <= 134., "{what}");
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
