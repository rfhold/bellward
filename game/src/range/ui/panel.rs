//! The docked side panel with its tabs, the right-click list and tooltips.
use super::{
    atlas::Icon,
    facts,
    hud::{Key, corner, number, rune_key},
    layout::*,
    page::*,
    skills, station,
};
use crate::{
    grounds::{BASES, Session, forms, label},
    keys::{ACTS, Act, CASTS, ELEMENTS, LEADS, Table, WALK},
};
use bellward_effects::sim::items::ItemIndex;
use bellward_effects::{
    Range,
    sim::{
        Action::Cast,
        Gear, Numbers,
        beasts::Clip,
        items::{self, BELT, ITEMS, Kind, MAIN, OFF, RINGS, RUNES, Shelf, Thing},
        play::Find,
        stakes::Stakes,
    },
};
use bevy::math::Vec2;
use std::cmp::Ordering;

pub fn paint(o: &mut Page, p: &Session, g: &Range, all: &[(Spot, Rect)]) {
    let s = super::state(g);
    let gear = &s.controlled().gear;
    let stakes = || s.play.as_ref().unwrap().stakes(s.you(), &s.actors[s.you()]);
    let size = Vec2::new(o.w, o.h);
    if let Some(screen) = p.screen {
        let b = panel(size, screen);
        // These two have the most text.
        if matches!(screen, Screen::Keys | Screen::Help) {
            o.sheet(b)
        } else {
            o.panel(b)
        }
        let name = SCREENS.into_iter().find(|s| s.0 == screen).unwrap().1;
        o.title(b, name);
        match screen {
            Screen::Pack => {
                pack(o, p, gear, b, &stakes());
                books(o, p, g, all);
                station::paint(o, p, g, all);
            }
            Screen::Worn => worn(o, p, gear, b, all, &stakes()),
            Screen::Skills => {
                skills::paint(o, p, g, b);
                skills::teams(o, p, g);
            }
            Screen::Elements => elements(o, p, g, all),
            Screen::Keys => acts(o, p, b, all),
            Screen::Help => help(o, p, b, gear),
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
        match to {
            Screen::Skills => skills::bars(o, r.middle(), a),
            Screen::Keys => caps(o, r.middle(), a),
            _ => o.icon(Icon::named(icon), r.middle(), 20., a),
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
pub(super) fn thing(o: &mut Page, r: Rect, t: &Thing, a: f32) {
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
fn pack(o: &mut Page, p: &Session, gear: &Gear, b: Rect, stakes: &Stakes) {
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
        if stakes.pack[i] {
            o.edge(r, 3., 2., BAD, 1.);
        }
    }
}
/// The held book, and the book or bag that is open.
fn books(o: &mut Page, p: &Session, g: &Range, all: &[(Spot, Rect)]) {
    let gear = &super::state(g).controlled().gear;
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
    let f = super::state(g).controlled();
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

fn worn(o: &mut Page, p: &Session, gear: &Gear, b: Rect, all: &[(Spot, Rect)], stakes: &Stakes) {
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
            let key = p.keys.short(facts::RING_KEYS[n]).unwrap_or_default();
            corner(o, r, Vec2::new(4., 13.), &key, MUTED);
        }
        if stakes.worn[slot] {
            o.edge(r, 3., 2., BAD, 1.);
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
        if stakes.belt[i] {
            o.edge(r, 3., 2., BAD, 1.);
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
/// The same beside keys with long names.
const CLOSE: [f32; 5] = [30., 77., 119., 162., 205.];
fn columns(keys: &Table) -> [f32; 5] {
    let long = |name: String| Page::width(&name, SMALL) > 18.;
    if (ELEMENTS.into_iter()).any(|act| keys.short(act).is_some_and(long)) {
        CLOSE
    } else {
        COLUMN
    }
}
fn inputs(o: &mut Page, keys: &Table, x: f32, y: f32) {
    let all = columns(keys);
    for (act, at) in CASTS.into_iter().zip(&all[2..]) {
        let name = keys.short(act).unwrap_or_default();
        let t = Page::fit(&name, all[3] - all[2] - 3.);
        o.text(x + at, y, &name, t, MUTED);
    }
}
/// What each input casts with one element, on a line around `y`.
fn spells(
    o: &mut Page,
    keys: &Table,
    x: f32,
    y: f32,
    base: usize,
    key: Option<usize>,
    gear: &Gear,
) {
    let all = columns(keys);
    o.sharp(Icon::rune(base), Vec2::new(x + 15., y), 20., 1.25);
    let tone = if key.is_some() { CREAM } else { MUTED };
    o.text(x + all[0], y + 4.5, BASES[base], SMALL, tone);
    if let Some(name) = key.and_then(|key| keys.short(ELEMENTS[key])) {
        let t = Page::fit(&name, all[2] - all[1] - 2.);
        o.text(x + all[1], y + 4.5, &name, t, MUTED);
    }
    for (spell, at) in forms(base, gear).into_iter().zip(&all[2..]) {
        o.text(x + at, y + 4.5, label(Cast(spell)), SMALL, tone);
    }
}

fn elements(o: &mut Page, p: &Session, g: &Range, all: &[(Spot, Rect)]) {
    let f = super::state(g).controlled();
    for (i, &base) in p.slots.iter().enumerate() {
        let r = find(all, Spot::Key(i));
        let key = Key {
            base,
            name: p.keys.short(ELEMENTS[i]).unwrap_or_default(),
            count: (!f.endless).then(|| f.gear.runes()[base]),
            over: p.hover == Some(Spot::Key(i)),
            chosen: p.slot == i,
            blocked: false,
        };
        rune_key(o, r, key);
    }
    let first = find(all, Spot::Base(0));
    inputs(o, &p.keys, first.x, first.y - 4.);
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
        spells(o, &p.keys, r.x, r.y + r.h * 0.5, base, key, &f.gear);
    }
    defaults(o, p, all);
}
fn defaults(o: &mut Page, p: &Session, all: &[(Spot, Rect)]) {
    let r = find(all, Spot::Defaults);
    let over = p.hover == Some(Spot::Defaults);
    let tone = if over { CREAM } else { MUTED };
    o.right(r.x + r.w - 7., r.y + 15.5, "Defaults", SMALL, tone);
}

/// The sign of the tab Keys: four of them.
fn caps(o: &mut Page, at: Vec2, a: f32) {
    for (x, y) in [(0., -1.), (-1., 0.), (0., 0.), (1., 0.)] {
        let r = Rect::new(at.x + x * 6.5 - 2.75, at.y + y * 6.5 + 0.5, 5.5, 5.5);
        o.fill(r, 0., BRASS, a);
    }
}
/// What the tab Keys says at its end, and while a cell waits.
const CLICK: [&str; 2] = ["Click a key to change it.", "Right click: no key."];
const PRESS: [&str; 2] = ["Press a key or a mouse button.", "Esc keeps the old one."];
/// Every act with its two keys.
fn acts(o: &mut Page, p: &Session, b: Rect, all: &[(Spot, Rect)]) {
    let (heads, lines) = binds(b);
    for (name, at) in heads {
        o.text(at.x, at.y, name, TINY, MUTED);
    }
    for (act, line) in lines {
        let y = line.y + 14.;
        o.text(line.x, y, ACTS[act as usize].name, SMALL, CREAM);
        for (place, key) in p.keys.of(act).into_iter().enumerate() {
            let spot = Spot::Cell(act, place);
            let r = find(all, spot);
            o.cell(r, p.hover == Some(spot));
            let x = r.middle().x;
            match key {
                _ if p.asks == Some((act, place)) => {
                    o.chosen(r);
                    o.mid(x, y, "Press", SMALL, BRASS);
                }
                Some(key) => match key.arrow() {
                    Some(way) => o.triangle(r.middle(), way, Vec2::new(9., 10.), CREAM),
                    None => o.mid(x, y, &key.short(), SMALL, CREAM),
                },
                None => {}
            }
        }
    }
    let (lines, tone) = match p.asks {
        Some(_) => (PRESS, CREAM),
        None => (CLICK, MUTED),
    };
    for (i, line) in lines.into_iter().enumerate() {
        let y = b.y + b.h - 24. + 15.5 * i as f32;
        o.text(b.x + BINDS, y, line, SMALL, tone);
    }
    defaults(o, p, all);
}

/// What a line of the Help tab names: the keys of some acts, a short press, or what is fixed.
enum By {
    Of(&'static [Act]),
    Tap(Act),
    Fixed(&'static str),
}
use By::{Fixed, Of, Tap};
const HELP: [&[(By, &str)]; 4] = [
    &[
        (Of(&WALK), "Walk"),
        (Of(&[Act::Cursor]), "Walk to the cursor"),
        (Fixed(""), "Hold: follow it"),
        (Of(&[Act::Sprint]), "Hold to sprint"),
        (Tap(Act::Sprint), "Dash a short way"),
        (Of(&[Act::Roll]), "Roll"),
        (Of(&[Act::TurnLeft, Act::TurnRight]), "Turn the view"),
        (Fixed("Wheel"), "Zoom view or map"),
    ],
    &[
        (Of(&ELEMENTS), "Queue up to 3 runes"),
        (Of(&[Act::First]), "Spell 1 or main hand"),
        (Of(&[Act::Second]), "Spell 2 or off hand"),
        (Of(&[Act::Third]), "Spell 3. Most"),
        (Fixed(""), "need a page"),
        (Of(&[Act::Own]), "Cast on yourself"),
        (Of(&[Act::Clear]), "Clear the queue"),
        (Of(&[Act::Ring, Act::Ring2]), "Use a ring"),
    ],
    &[
        (Of(&[Act::Use]), "Take, use a station"),
        (Fixed("Hold"), "Work, fish or rise"),
        (Of(&[Act::Lasso, Act::Mount]), "Lasso, mount"),
        (Of(&[Act::Drop]), "Drop held item"),
        (Of(&[Act::Drink]), "Drink a potion"),
        (Of(&[Act::Pack]), "Pack, book, runes"),
        (Of(&[Act::Elements]), "Elements"),
        (Of(&[Act::Invite]), "Invite. Hold: leave"),
        (Of(&[Act::Friend]), "Friend, or not"),
        (Of(&[Act::Trade]), "Trade, chest"),
        (Of(&[Act::Talk]), "Talk. Tab: to whom"),
    ],
    &[
        (Of(&[Act::Human]), "Change human"),
        (Of(&[Act::Drill]), "Change the drill"),
        (Of(&[Act::Again]), "Start again"),
        (Of(&[Act::Hide]), "Hide the display"),
        (Of(&[Act::Balance]), "Read balance.txt"),
        (Fixed("Esc"), "Close or pause"),
    ],
];
/// Width of the column for keys on the Help tab.
const KEYS: f32 = 69.;
impl By {
    fn name(&self, keys: &Table) -> String {
        let names = match self {
            Fixed(name) => return name.to_string(),
            Of([act]) => [keys.name(*act), keys.short(*act)],
            Of(acts) => [keys.several(acts), None],
            Tap(act) => [keys.name(*act), keys.short(*act)].map(|n| Some(format!("Tap {}", n?))),
        };
        if names[0].is_none() {
            return "No key".into();
        }
        let fits = |name: &String| Page::width(name, TINY) <= KEYS;
        (names.into_iter().flatten().find(fits)).unwrap_or("See Keys".into())
    }
}
fn help(o: &mut Page, p: &Session, b: Rect, gear: &Gear) {
    let change = "The tab Keys changes them";
    o.right(b.x + b.w - 7., b.y + 15.5, change, SMALL, MUTED);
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
            for (by, what) in *rows {
                let key = by.name(&p.keys);
                o.text(x, y, &key, Page::fit(&key, KEYS), CREAM);
                o.text(x + 71., y, what, SMALL, MUTED);
                y += 17.;
            }
            y += 6.;
        }
        end = end.max(y);
    }
    let y = end - 10.;
    o.rule(b.x + 1., y, b.w - 2.);
    inputs(o, &p.keys, b.x, y + 17.);
    for (key, &base) in p.slots.iter().enumerate() {
        let y = y + 30. + key as f32 * 19.;
        spells(o, &p.keys, b.x, y, base, Some(key), gear);
    }
    // Beside the spells, in what is left of the width.
    let ring = "Read a ring in your pack to see its power. Some work as you move or strike.";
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
    /// The key of an act, if it has one.
    fn by(self, keys: &Table, act: Act) -> Self {
        match keys.name(act) {
            Some(key) => self.act(format!("Key: {key}")),
            None => self,
        }
    }
    /// What the key of an act does here, if it has one.
    fn does(self, keys: &Table, act: Act, what: &str) -> Self {
        match keys.name(act) {
            Some(key) => self.act(format!("{key}: {what}")),
            None => self,
        }
    }
}
pub(super) fn item_note(gear: &Gear, index: ItemIndex) -> Note {
    Note::new(ITEMS[usize::from(index)].name).say(facts::about(gear, index))
}
/// What is inside a book or a bag, and how worn a page is.
pub(super) fn contents(mut note: Note, thing: &Thing) -> Note {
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
fn uses(item: ItemIndex, left: u8) -> String {
    let fresh = items::fresh_uses(item);
    format!("{left} of {fresh} uses left")
}
fn slot_note(p: &Session, gear: &Gear, slot: usize) -> Note {
    match gear.worn[slot] {
        Some(item) => item_note(gear, item),
        None => Note::new(facts::slot_name(&p.keys, slot)).say("Empty"),
    }
}
fn describe(p: &Session, g: &Range, spot: Spot) -> Option<Note> {
    let s = super::state(g);
    let play = s.play.as_ref().unwrap();
    let f = &play.fighters[s.you()];
    let gear = &f.gear;
    let spells = |base: usize| {
        let forms = forms(base, gear).into_iter().zip(CASTS);
        forms.fold(Note::new(BASES[base]), |n, (spell, act)| {
            let spell = label(Cast(spell));
            n.say(match p.keys.name(act) {
                Some(key) => format!("{key}: {spell}"),
                None => spell.into(),
            })
        })
    };
    Some(match spot {
        Spot::Tab(to) => {
            let (_, name, act, _) = SCREENS.into_iter().find(|s| s.0 == to).unwrap();
            Note::new(name).by(&p.keys, act)
        }
        Spot::Worn(slot) => {
            let mut note = slot_note(p, gear, slot);
            if gear.worn[slot].is_some() {
                note = note
                    .act("Click: put in the pack")
                    .say("Right click or drag for more");
            }
            // The item underfoot, if it would go in this slot.
            if let Some(Find::Item(i)) =
                play.reachable(s.actors[s.you()].at, s.actors[s.you()].lift)
            {
                let item = play.items[i].item;
                let mut after = gear.clone();
                after.equip(item);
                if after.worn[slot] == Some(item) && gear.worn[slot] != Some(item) {
                    let name = ITEMS[usize::from(item)].name;
                    note.lines.push((format!("On the ground: {name}"), CREAM));
                    if let Some((order, text)) = facts::change(gear, item, &p.keys).effect {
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
            if thing.info().kind == Kind::Relic {
                let note = note.say("Bound to you");
                return Some(if thing.info().id == items::LANTERN {
                    note.does(&p.keys, Act::Wisp, "fly or land")
                        .say("Right click to change who sees the light")
                } else if thing.info().id == items::ISLAND {
                    note.act("Click: teleport to the island")
                } else if thing.info().id == items::SEAL {
                    note
                } else {
                    note.does(&p.keys, Act::Possess, "lead a character or return")
                        .say("Point at a character first")
                });
            }
            let click = match thing.info().kind {
                _ if bellward_effects::sim::food::edible(item) => "Click: eat",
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
            let note = Note::new(BASES[p.slots[i]]);
            match p.keys.name(ELEMENTS[i]) {
                Some(key) => note.act(format!("Pick an element for key {key}")),
                None => note.act("Pick an element for this place"),
            }
        }
        Spot::Base(base) => {
            let note = Note::new(BASES[base]);
            match p.slots.iter().position(|&b| b == base) {
                Some(key) if key == p.slot => note,
                Some(_) => note.act("Click to trade places"),
                None => match p.keys.name(ELEMENTS[p.slot]) {
                    Some(key) => note.act(format!("Click to put on key {key}")),
                    None => note.act("Click to put on the chosen place"),
                },
            }
        }
        Spot::Chip(i) => Note::new(facts::chips(s, f).get(i)?.0.1),
        Spot::Health => {
            let n = s.balance();
            let stamina = format!("Stamina {:.0} of {:.0}", f.stamina.floor(), n.stamina.all);
            let hp = s.own_health().ceil();
            let most = f.most_health(&n).floor();
            let note = Note::new(format!("Health {hp:.0} of {most:.0}"));
            if let Some(b) = &f.beast {
                let mut note = note.does(&p.keys, Act::Sprint, "run");
                for (act, button) in LEADS {
                    let all = b.kind.row().moves.iter().filter(|m| m.button == button);
                    let names: Vec<_> = all.map(|m| m.name).collect();
                    if !names.is_empty() {
                        note = note.does(&p.keys, act, &names.join(", "));
                    }
                }
                if b.model().has(Clip::Eating) {
                    note = note.does(&p.keys, Act::Use, "eat");
                }
                return Some(note.does(&p.keys, Act::Cursor, "go to the cursor"));
            }
            let roll = n.stamina.roll * f.effort(&n);
            note.say(stamina)
                .does(&p.keys, Act::Roll, &format!("roll, costs {roll}"))
                .does(&p.keys, Act::Sprint, "sprint, or tap to dash")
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
        Spot::Cell(act, place) => {
            let [title, more] = ACTS[act as usize].about;
            let mut note = Note::new(title);
            if !more.is_empty() {
                note = note.say(more);
            }
            if p.asks == Some((act, place)) {
                return Some(note.act("Press a key or a mouse button"));
            }
            let note = note.act("Click, then press a key");
            match p.keys.of(act)[place] {
                Some(key) => note.say(format!("Right click: without {}", key.name())),
                None => note,
            }
        }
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
            let last = forms(base, gear)[2];
            if let Some(item) = last.page().filter(|_| !f.endless) {
                note = match gear.page_for(last) {
                    Some(page) => note.say(format!("Page: {}", uses(item, page.uses))),
                    None => {
                        let why = format!("{} needs its page", label(Cast(last)));
                        note.lines.push((why, BAD));
                        note
                    }
                };
            }
            if let Some(key) = p.keys.name(ELEMENTS[i]) {
                note = note.act(format!("Key {key}: queue, again for up to level 3"));
            }
            if let Some(why) = facts::no_cast(s, f) {
                note.lines.push((why.into(), BAD));
            }
            note
        }
        Spot::Ring(n) => slot_note(p, gear, RINGS[n]).by(&p.keys, facts::RING_KEYS[n]),
        Spot::Potion => match facts::potion(s, f) {
            Some(item) => {
                let mut note = item_note(gear, item);
                for id in items::POTIONS {
                    let item = items::index(id).unwrap();
                    let name = ITEMS[usize::from(item)].name;
                    note = note.say(format!("{name}: {}", gear.count(item)));
                }
                note.by(&p.keys, Act::Drink)
            }
            None => Note::new("Potions").say("None in the pack"),
        },
        Spot::Ammo => slot_note(p, gear, items::AMMO),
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
    use crate::keys::Press;
    use bevy::prelude::{KeyCode::*, MouseButton};
    let mut long = Table::default();
    let keys = [
        PrintScreen,
        ScrollLock,
        NumpadEnter,
        PageDown,
        Backspace,
        ControlRight,
    ];
    for (act, key) in WALK.into_iter().chain([Act::Sprint, Act::Use]).zip(keys) {
        long.empty(act, 1);
        long.set(act, 0, Press::Key(key));
    }
    long.set(Act::Roll, 0, Press::Mouse(MouseButton::Forward));
    for (i, act) in ELEMENTS.into_iter().enumerate() {
        long.set(act, 0, Press::Mouse(MouseButton::Other(10 + i as u16)));
    }
    for (i, group) in HELP.into_iter().enumerate() {
        for (by, what) in group {
            for keys in [&Table::default(), &long] {
                let key = by.name(keys);
                assert!(Page::width(&key, Page::fit(&key, KEYS)) <= KEYS, "{key}");
            }
            // The panel ends beside the second column.
            let room = if i < 2 { 134. } else { 121. };
            assert!(Page::width(what, SMALL) <= room, "{what}");
        }
    }
    // The spells below them end above the tabs.
    for column in HELP.chunks(2) {
        let height = panel(Vec2::new(1280., 720.), Screen::Help).h - 2. * ROW;
        let rows = column.iter().map(|group| group.len()).sum::<usize>();
        assert!(rows as f32 * 17. + 162. <= height);
    }
    assert_eq!(Of(&WALK).name(&long), "See Keys");
    for line in CLICK.into_iter().chain(PRESS) {
        assert!(Page::width(line, SMALL) <= 196., "{line}");
    }
}
/// What the whole screen says, without the spaces.
#[cfg(test)]
fn said(p: &Session, g: &Range) -> String {
    let mut o = Page::sized(1232., 770.);
    let all = spots(&p.view(g, Vec2::new(o.w, o.h)));
    super::hud::paint(&mut o, p, g, &super::Motion::default());
    paint(&mut o, p, g, &all);
    note(&mut o, p, g, &all);
    o.letters()
}
#[test]
fn every_text_names_the_key_that_is_set() {
    use crate::keys::Press;
    use bevy::prelude::KeyCode::*;
    let mut g = Range::default();
    let mut p = Session::default();
    p.reset(&mut g);
    let item = g.server.snapshot().play.as_ref().unwrap().items[0].item;
    let name = ITEMS[usize::from(item)].name.replace(' ', "");
    g.server.stand_on(0);
    p.draw(&mut g, 1. / 60., 1.6);
    let mut new = Table::default();
    for (act, key) in [
        (Act::Use, KeyL),
        (Act::Cursor, KeyU),
        (Act::Pack, KeyO),
        (Act::Sprint, KeyM),
        (Act::One, Digit9),
        (Act::Ring, KeyN),
        (Act::Drink, Digit0),
    ] {
        new.empty(act, 1);
        new.set(act, 0, Press::Key(key));
    }
    let mut none = Table::default();
    for row in &ACTS {
        none.empty(row.act, 0);
        none.empty(row.act, 1);
    }
    // What is open and under the cursor, and what it says with the old, the new and without a key.
    let all: [(Option<Screen>, Option<Spot>, [&str; 3]); 12] = [
        (
            None,
            None,
            [&format!("F{name}"), &format!("L{name}"), &name],
        ),
        (None, None, ["VTothecursor", "UTothecursor", ""]),
        (None, None, ["ShiftSprintordash", "MSprintordash", ""]),
        (None, None, ["1to5Element", "92345Element", ""]),
        (
            Some(Screen::Help),
            None,
            ["FTake,use", "LTake,use", "NokeyTake,use"],
        ),
        (
            Some(Screen::Help),
            None,
            ["TapShiftDash", "TapMDash", "NokeyDash"],
        ),
        (
            Some(Screen::Help),
            None,
            ["XCUsearing", "NCUsearing", "NokeyUsearing"],
        ),
        (
            Some(Screen::Keys),
            None,
            ["TothecursorV", "TothecursorU", "TothecursorSprint,dash"],
        ),
        (
            None,
            Some(Spot::Tab(Screen::Pack)),
            ["PackKey:I", "PackKey:O", "Pack"],
        ),
        (None, Some(Spot::Health), ["Shift:sprint", "M:sprint", ""]),
        (
            None,
            Some(Spot::Ring(0)),
            ["RingXEmptyKey:X", "RingNEmptyKey:N", "FirstringEmpty"],
        ),
        (
            None,
            Some(Spot::Element(0)),
            ["Key1:queue", "Key9:queue", ""],
        ),
    ];
    for (screen, hover, texts) in all {
        (p.screen, p.hover) = (screen, hover);
        for (i, keys) in [&Table::default(), &new, &none].into_iter().enumerate() {
            p.keys = keys.clone();
            let said = said(&p, &g);
            assert!(said.contains(texts[i]), "{} in {said}", texts[i]);
            for (k, other) in texts.into_iter().enumerate() {
                let part = texts[i].contains(other);
                assert!(k == i || part || !said.contains(other), "{other} in {said}");
            }
        }
    }
}
#[test]
fn the_pack_never_holds_equipment() {
    use bellward_effects::sim::items::Slot;
    for (i, item) in ITEMS.iter().enumerate() {
        let mut gear = Gear::default();
        gear.equip(i as ItemIndex);
        assert_eq!(gear.pack.is_empty(), item.slot != Slot::Pack, "{}", item.id);
    }
}
