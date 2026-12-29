//! Where every part of the UI is. Input and drawing share this.
use super::page::{Page, Rect, SMALL};
use crate::{
    grounds::BASES,
    keys::{self, ACTS, Act},
};
use bellward_effects::sim::{Skill, items::*};
use bevy::math::Vec2;

/// The tabs of the side panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Pack,
    Worn,
    Skills,
    Elements,
    Keys,
    Help,
}
/// Tab, name, the act that opens it, and picture. Skills and Keys draw their own.
pub const SCREENS: [(Screen, &str, Act, &str); 6] = [
    (Screen::Pack, "Pack", Act::Pack, "bag"),
    (Screen::Worn, "Worn", Act::Worn, "K03"),
    (Screen::Skills, "Skills", Act::Skills, ""),
    (Screen::Elements, "Elements", Act::Elements, "R01"),
    (Screen::Keys, "Keys", Act::Keys, ""),
    (Screen::Help, "Help", Act::Help, "help"),
];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spot {
    /// A line of the right-click list, and the list around it.
    Deed(usize),
    Menu,
    Tab(Screen),
    /// A `Gear::worn` slot.
    Worn(usize),
    /// A place on the tool belt.
    Belt(usize),
    Skill(Skill),
    /// The teams of the race, over the skills.
    Race,
    /// A place in `Gear::pack`.
    Packed(usize),
    /// Runes of one element.
    Rune(usize),
    /// A page place of a book.
    Leaf(Shelf, usize),
    /// The rest of a book or bag panel, and the button that closes it.
    Case(Case),
    Shut,
    /// A tab of a station, a thing one can make there, how many, and the button that begins.
    Sort(usize),
    Piece(usize),
    Many(usize),
    Make,
    /// One of the five element keys.
    Key(usize),
    /// One of the seven elements.
    Base(usize),
    /// On the tabs Elements and Keys.
    Defaults,
    /// One of the two places for a key of an act.
    Cell(Act, usize),
    Panel,
    /// A status effect over the bar.
    Chip(usize),
    /// Health with the roll line under it.
    Health,
    Element(usize),
    Ring(usize),
    Potion,
    Ammo,
    Console,
    /// The N on the map.
    North,
    /// Whether the map turns, on the Help tab.
    Bearing(bool),
    /// Whether roofs are always off, on the Help tab.
    Roofs(bool),
    ZoomIn,
    ZoomOut,
    Map,
    Tip,
    /// Under the lessons of First Bell.
    Skip,
}
/// A panel over the pack.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Case {
    Book(Shelf),
    Bag,
    Station,
}
/// How much there is on the panel of a station.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Board {
    pub tabs: usize,
    pub things: usize,
    pub needs: usize,
    /// The line on what can go wrong.
    pub risk: bool,
}
/// Heights on the panel of a station, from the top down.
pub struct Parts {
    pub tabs: f32,
    pub things: f32,
    pub needs: f32,
    pub risk: f32,
    pub tool: f32,
    pub buttons: f32,
    pub end: f32,
}
impl Parts {
    pub fn new(b: Rect, v: &Board) -> Self {
        let tabs = b.y + TITLE;
        let things = tabs + if v.tabs > 1 { 29. } else { 0. } + 3.;
        let (columns, pitch) = v.pitch();
        let needs = things + v.things.div_ceil(columns) as f32 * pitch + 3.;
        let risk = needs + (20. + 16.5 * v.needs as f32).max(68.);
        let tool = risk + if v.risk { 23. } else { 0. };
        Self {
            tabs,
            things,
            needs,
            risk,
            tool,
            buttons: tool + 22.,
            end: tool + 22. + 24. + 7.,
        }
    }
}
impl Board {
    /// Things in a row and the way from one to the next. Many of them are drawn smaller, so that
    /// the panel ends below the map.
    fn pitch(&self) -> (usize, f32) {
        if self.things > (4 - usize::from(self.risk)) * COLUMNS {
            (9, 28.8)
        } else {
            (COLUMNS, 37.)
        }
    }
    fn height(&self) -> f32 {
        Parts::new(Rect::new(0., 0., SIDE, 0.), self).end
    }
}
/// What a line of the list or a dragged thing does.
#[derive(Clone, Debug, PartialEq)]
pub enum Plan {
    /// One or two steps, one per tick.
    Do(Vec<Pick>),
    /// Open or close the book or bag at this place of the pack.
    Open(usize),
    WispLight,
}
/// The right-click list of one item.
#[derive(Clone, Debug)]
pub struct Menu {
    pub at: Vec2,
    /// What to do, with what, and how.
    pub deeds: Vec<(&'static str, String, Plan)>,
}
impl Menu {
    pub fn line(&self, i: usize) -> String {
        format!("{} {}", self.deeds[i].0, self.deeds[i].1)
    }
}
/// What decides which parts there are.
#[derive(Clone, Copy)]
pub struct View<'a> {
    pub size: Vec2,
    pub screen: Option<Screen>,
    /// Places used in the pack.
    pub pack: usize,
    /// Pages the held book has room for.
    pub leaves: usize,
    /// The open book or bag of the pack: its place, and its pages or 0 for a bag.
    pub open: Option<(usize, usize)>,
    /// The station whose panel is open. It takes the place of the books.
    pub bench: Option<Board>,
    /// Signs of what is happening to the player, and how many of them, the last ones, show seconds.
    pub chips: (usize, usize),
    pub menu: Option<&'a Menu>,
    pub tip: bool,
    /// The direction of north on the map.
    pub north: Vec2,
    /// The player is an animal, which has health and a map and nothing else.
    pub animal: bool,
    /// Teams in the race, if there is one.
    pub teams: usize,
    /// What the button under the lessons of First Bell says, if it is there.
    pub skip: Option<&'static str>,
}

/// The worn slots, row by row: what the hands use, then clothes.
pub const WORN: [usize; 12] = [
    MAIN, OFF, AMMO, RING, RING2, NECKLACE, HEAD, CHEST, HANDS, LEGS, FEET, CAPE,
];
const COLUMNS: usize = 7;
pub const PACK_PLACES: usize = PACK_SLOTS;
/// Every slot of the bar is this wide and high.
const SLOT: f32 = 40.;
const PAD: f32 = 6.;
/// Space between groups of slots.
const GROUP: f32 = 10.;
const CONSOLE: Vec2 = Vec2::new(9. * SLOT + 6. + 2. * GROUP + 2. * PAD, 80.);
/// Where the status effects start, over the rings. The level tag has the rest.
const STATUS: f32 = PAD + 5. * SLOT + 4. + GROUP;
const SIDE: f32 = 266.;
const TABS: f32 = 28.;
/// Height of the title line of a panel.
pub const TITLE: f32 = 22.;
/// Height of the map setting on the Help tab.
pub const ROW: f32 = 23.;
/// Radius of the map without its rim, and width of the rim.
pub const MAP: f32 = 86.;
pub const RIM: f32 = 2.5;

/// The bar of a player without hands: health alone.
pub fn bare(size: Vec2) -> Rect {
    Rect::new(((size.x - 212.) * 0.5).round(), size.y - 25., 212., 25.)
}
pub fn console(size: Vec2) -> Rect {
    let (w, h) = CONSOLE.into();
    Rect::new(((size.x - w) * 0.5).round(), size.y - h, w, h)
}
/// The side panel above its tabs.
pub fn panel(size: Vec2, screen: Screen) -> Rect {
    let (w, h) = match screen {
        Screen::Pack => (SIDE, TITLE + (PACK_PLACES / COLUMNS) as f32 * 37. + 7.),
        Screen::Worn => (SIDE, 236.),
        Screen::Skills => (SIDE, 342.),
        Screen::Elements => (SIDE, 236.),
        Screen::Keys => (410., TITLE + 480.),
        Screen::Help => (410., 451. + 2. * ROW),
    };
    Rect::new(size.x - w, size.y - TABS - h + 1., w, h)
}
/// Where the tool belt starts, below the clothes.
pub const BELT_ROW: f32 = 114.;
/// Height of a line of skills, and of the name over a group.
pub const SKILL: Vec2 = Vec2::new(17., 24.);
/// The groups of the Skills tab. `Skill::ALL` has the same order.
pub const GROUPS: [(&str, usize); 4] = [
    ("Fighting", 6),
    ("Gathering", 3),
    ("Making", 6),
    ("Island", 3),
];
/// The heading of each group, and each skill.
pub fn skills(b: Rect) -> (Vec<(&'static str, f32)>, Vec<(Skill, Rect)>) {
    let (mut heads, mut all) = (vec![], vec![]);
    let (mut y, mut rest) = (b.y + TITLE + 1., &Skill::ALL[..]);
    for (name, count) in GROUPS {
        heads.push((name, y + 13.));
        y += SKILL.x;
        let (group, others) = rest.split_at(count);
        for (i, &skill) in group.iter().enumerate() {
            let (x, row) = ((i % 2) as f32 * 130., (i / 2) as f32 * SKILL.y);
            all.push((skill, Rect::new(b.x + 4. + x, y + row, 129., SKILL.y - 1.)));
        }
        y += count.div_ceil(2) as f32 * SKILL.y + 1.;
        rest = others;
    }
    (heads, all)
}
/// Height of a line of the tab Keys, and of the name over a group.
const BIND: Vec2 = Vec2::new(18., 18.);
/// Where the second column of the tab Keys begins.
pub const BINDS: f32 = 210.;
/// The heading of each group on the tab Keys, and the line of each act. Two groups are on the left.
pub fn binds(b: Rect) -> (Vec<(&'static str, Vec2)>, Vec<(Act, Rect)>) {
    let (mut heads, mut all) = (vec![], vec![]);
    let (mut at, mut rest) = (Vec2::ZERO, &ACTS[..]);
    for (i, (name, count)) in keys::GROUPS.into_iter().enumerate() {
        match i {
            0 => at = Vec2::new(b.x + 7., b.y + TITLE + 1.),
            2 => at = Vec2::new(b.x + BINDS, b.y + TITLE + 1.),
            _ => {}
        }
        heads.push((name, at + Vec2::Y * 13.));
        at.y += BIND.y;
        let (group, others) = rest.split_at(count);
        for row in group {
            all.push((row.act, Rect::new(at.x, at.y, 194., BIND.x - 1.)));
            at.y += BIND.x;
        }
        rest = others;
    }
    (heads, all)
}
/// One of the two cells at the end of a line.
pub fn bind(line: Rect, place: usize) -> Rect {
    let x = line.x + line.w - if place == 0 { 101. } else { 50. };
    Rect::new(x, line.y, 50., line.h)
}
/// The most teams that the Skills tab has room for.
pub const TEAMS: usize = 8;
/// The panel over the Skills tab, and the height of its lines.
pub fn race(size: Vec2, teams: usize) -> Rect {
    let b = panel(size, Screen::Skills);
    let h = TITLE + 3. + teams.min(TEAMS) as f32 * TEAM;
    Rect::new(b.x, b.y - h + 1., b.w, h)
}
pub const TEAM: f32 = 19.;
/// The panels over the pack from the lowest up: the held book, then what is open.
pub fn cases(v: &View) -> Vec<(Case, Rect)> {
    let mut all = vec![];
    if v.screen != Some(Screen::Pack) {
        return all;
    }
    let mut low = panel(v.size, Screen::Pack).y + 1.;
    let mut add = |case, h: f32| {
        low -= h;
        all.push((case, Rect::new(v.size.x - SIDE, low, SIDE, h)));
        low += 1.;
    };
    if let Some(board) = &v.bench {
        add(Case::Station, board.height());
        return all;
    }
    let rows = |pages: usize| TITLE + pages.div_ceil(LEAVES) as f32 * 37. + 7.;
    if v.leaves > 0 {
        add(Case::Book(Shelf::Held), rows(v.leaves));
    }
    match v.open {
        Some((_, 0)) => add(Case::Bag, TITLE + 37. + 7. + 14.),
        Some((i, pages)) => add(Case::Book(Shelf::Packed(i)), rows(pages) + 17.),
        None => {}
    }
    all
}
/// Pages in one row of a book.
const LEAVES: usize = 6;
/// Elements in the order of the rune bag: the five first keys, then the rest.
pub const BAG_ORDER: [usize; 7] = [0, 1, 6, 4, 5, 2, 3];
/// A stone in the rune bag, by its place there.
pub fn rune(case: Rect, i: usize) -> Rect {
    place(case, i)
}
pub fn leaf(case: Rect, i: usize) -> Rect {
    place(case, i / LEAVES * COLUMNS + i % LEAVES)
}
/// Closes an open book or bag.
pub fn shut(case: Rect) -> Rect {
    Rect::new(case.x + case.w - TITLE, case.y + 1., TITLE - 1., TITLE - 3.)
}
/// Brings back what a tab had at first.
fn defaults(panel: Rect) -> Rect {
    Rect::new(panel.x + panel.w - 66., panel.y, 66., TITLE)
}
pub fn strip(size: Vec2) -> Rect {
    Rect::new(size.x - SIDE, size.y - TABS, SIDE, TABS)
}
/// A place in the pack grid.
pub fn place(panel: Rect, i: usize) -> Rect {
    let (x, y) = ((i % COLUMNS) as f32, (i / COLUMNS) as f32);
    Rect::new(
        panel.x + 4. + x * 37.,
        panel.y + TITLE + 3. + y * 37.,
        36.,
        36.,
    )
}
/// Middle of the map.
pub fn map(size: Vec2) -> (Vec2, f32) {
    let out = MAP + RIM + 8.;
    (Vec2::new(size.x - out, out), MAP)
}
/// The N, just inside the rim.
pub fn north(size: Vec2, dir: Vec2) -> Rect {
    let (c, r) = map(size);
    let q = c + dir * (r - 9.);
    Rect::new(q.x, q.y, 0., 0.).grow(9.)
}
/// The two choices for the map.
pub fn bearing(panel: Rect, turning: bool) -> Rect {
    let (x, w) = if turning { (146., 122.) } else { (71., 74.) };
    Rect::new(panel.x + x, panel.y + TITLE + 1., w, ROW - 3.)
}
/// The two choices for roofs, below those for the map.
pub fn roofs(panel: Rect, off: bool) -> Rect {
    let (x, w) = if off { (238., 84.) } else { (71., 166.) };
    Rect::new(panel.x + x, panel.y + TITLE + ROW + 1., w, ROW - 3.)
}
/// The level of the queued element, over its slot.
pub fn tag(size: Vec2, slot: Rect, w: f32) -> Rect {
    let c = console(size);
    let x = (slot.x + (slot.w - w) * 0.5).min(c.x + STATUS - w - 3.);
    Rect::new(x.max(c.x).round(), c.y - 21., w, 19.)
}
pub fn zoom_button(size: Vec2, closer: bool) -> Rect {
    let (c, r) = map(size);
    let turn = if closer { 2.61 } else { 2.40 };
    let q = c + Vec2::from_angle(turn) * (r + RIM + 12.);
    Rect::new(q.x.round(), q.y.round(), 0., 0.).grow(8.)
}
pub fn tip(size: Vec2) -> Rect {
    let w = 748.;
    Rect::new(((size.x - w) * 0.5).round(), 0., w, 28.)
}
/// The right-click list, kept on the page.
pub fn menu(size: Vec2, menu: &Menu) -> Rect {
    let lines = (0..menu.deeds.len()).map(|i| Page::width(&menu.line(i), SMALL));
    let (w, h) = (
        lines.fold(80., f32::max) + 18.,
        menu.deeds.len() as f32 * 21. + 6.,
    );
    let at = menu.at.min(size - Vec2::new(w, h));
    Rect::new(at.x, at.y, w, h)
}

/// Under the lessons of First Bell: at first, and once it asks whether that is meant. The first
/// character of a player has soul runes to lose.
pub const SKIP: [&str; 3] = [
    "Skip the school",
    "Click again: you get no soul runes",
    "Click again to skip",
];
/// Every part, the topmost first.
pub fn spots(v: &View) -> Vec<(Spot, Rect)> {
    let mut all = vec![];
    if v.animal {
        let c = bare(v.size);
        all.push((
            Spot::Health,
            Rect::new(c.x + PAD, c.y + 6., c.w - 2. * PAD, 13.),
        ));
        all.push((Spot::Console, c));
        all.extend(charts(v));
        return all;
    }
    if let Some(list) = v.menu {
        let r = menu(v.size, list);
        for i in 0..list.deeds.len() {
            let line = Rect::new(r.x + 3., r.y + 3. + i as f32 * 21., r.w - 6., 21.);
            all.push((Spot::Deed(i), line));
        }
        all.push((Spot::Menu, r));
    }
    if let Some(screen) = v.screen {
        let b = panel(v.size, screen);
        let (x, y) = (b.x + 4., b.y + TITLE + 4.);
        match screen {
            Screen::Pack => {
                all.extend((0..v.pack.min(PACK_PLACES)).map(|i| (Spot::Packed(i), place(b, i))));
                for (case, r) in cases(v) {
                    match case {
                        Case::Station => {
                            all.extend(v.bench.iter().flat_map(|board| station(r, board)))
                        }
                        Case::Bag => all.extend(
                            (BAG_ORDER.iter().enumerate())
                                .map(|(i, &e)| (Spot::Rune(e), rune(r, i))),
                        ),
                        Case::Book(shelf) => {
                            let pages = match (shelf, v.open) {
                                (Shelf::Packed(_), Some((_, pages))) => pages,
                                _ => v.leaves,
                            };
                            all.extend((0..pages).map(|i| (Spot::Leaf(shelf, i), leaf(r, i))));
                        }
                    }
                    if !matches!(case, Case::Book(Shelf::Held) | Case::Station) {
                        all.push((Spot::Shut, shut(r)));
                    }
                    all.push((Spot::Case(case), r));
                }
            }
            Screen::Worn => {
                for (i, slot) in WORN.into_iter().enumerate() {
                    let at = Vec2::new((i % 6) as f32, (i / 6) as f32) * 43.;
                    all.push((Spot::Worn(slot), Rect::new(x + at.x, y + at.y, 42., 42.)));
                }
                for i in 0..BELT.len() {
                    let r = Rect::new(x + i as f32 * 37., b.y + BELT_ROW + 23., 36., 36.);
                    all.push((Spot::Belt(i), r));
                }
            }
            Screen::Skills => {
                let (_, each) = skills(b);
                all.extend(each.into_iter().map(|(s, r)| (Spot::Skill(s), r)));
                if v.teams > 0 {
                    all.push((Spot::Race, race(v.size, v.teams)));
                }
            }
            Screen::Elements => {
                for i in 0..5 {
                    let r = Rect::new(x + i as f32 * 41., y, SLOT, SLOT);
                    all.push((Spot::Key(i), r));
                }
                for i in 0..BASES.len() {
                    let r = Rect::new(b.x + 1., y + 61. + i as f32 * 21., b.w - 2., 21.);
                    all.push((Spot::Base(i), r));
                }
                all.push((Spot::Defaults, defaults(b)));
            }
            Screen::Keys => {
                for (act, line) in binds(b).1 {
                    all.extend([0, 1].map(|place| (Spot::Cell(act, place), bind(line, place))));
                }
                all.push((Spot::Defaults, defaults(b)));
            }
            Screen::Help => {
                all.extend([false, true].map(|t| (Spot::Bearing(t), bearing(b, t))));
                all.extend([false, true].map(|t| (Spot::Roofs(t), roofs(b, t))));
            }
        }
        all.push((Spot::Panel, b));
    }
    let s = strip(v.size);
    for (i, (to, ..)) in SCREENS.into_iter().enumerate() {
        let w = s.w / SCREENS.len() as f32;
        let r = Rect::new(s.x + i as f32 * w, s.y, w, s.h);
        all.push((Spot::Tab(to), r));
    }
    let c = console(v.size);
    let mut x = c.x + STATUS;
    for i in 0..v.chips.0 {
        let w = if i + v.chips.1 < v.chips.0 { 24. } else { 53. };
        all.push((Spot::Chip(i), Rect::new(x, c.y - 27., w, 24.)));
        x += w + 1.;
    }
    let bar = Rect::new(c.x + PAD, c.y + 6., c.w - 2. * PAD, 24.);
    all.push((Spot::Health, bar));
    let mut x = bar.x;
    for (i, spot) in (0..5)
        .map(Spot::Element)
        .chain([Spot::Ring(0), Spot::Ring(1), Spot::Potion, Spot::Ammo])
        .enumerate()
    {
        all.push((spot, Rect::new(x, c.y + 33., SLOT, SLOT)));
        x += SLOT + if i == 4 || i == 6 { GROUP } else { 1. };
    }
    all.push((Spot::Console, c));
    all.extend(charts(v));
    if v.tip {
        all.push((Spot::Tip, tip(v.size)));
    }
    if let Some(word) = v.skip {
        let w = Page::width(word, SMALL) + 16.;
        all.push((Spot::Skip, Rect::new(10., 180., w, 24.)));
    }
    all
}
/// What can be pressed on the panel of a station.
fn station(b: Rect, v: &Board) -> Vec<(Spot, Rect)> {
    let parts = Parts::new(b, v);
    let mut all = vec![];
    if v.tabs > 1 {
        let w = (b.w - 2.) / v.tabs as f32;
        let tab = |i| Rect::new(b.x + 1. + i as f32 * w, parts.tabs, w, 27.);
        all.extend((0..v.tabs).map(|i| (Spot::Sort(i), tab(i))));
    }
    let (columns, pitch) = v.pitch();
    all.extend((0..v.things).map(|i| {
        let at = Vec2::new((i % columns) as f32, (i / columns) as f32) * pitch;
        let side = pitch - 1.;
        let r = Rect::new(b.x + 4. + at.x, parts.things + at.y, side, side);
        (Spot::Piece(i), r)
    }));
    let many = |i| Rect::new(b.x + 7. + i as f32 * 35., parts.buttons, 34., 24.);
    all.extend((0..3).map(|i| (Spot::Many(i), many(i))));
    let go = Rect::new(b.x + b.w - 7. - 118., parts.buttons, 118., 24.);
    all.push((Spot::Make, go));
    all
}
/// The map and what is on it.
fn charts(v: &View) -> [(Spot, Rect); 4] {
    let (m, r) = map(v.size);
    [
        (Spot::North, north(v.size, v.north)),
        (Spot::ZoomIn, zoom_button(v.size, true)),
        (Spot::ZoomOut, zoom_button(v.size, false)),
        (Spot::Map, Rect::new(m.x, m.y, 0., 0.).grow(r + RIM)),
    ]
}
#[track_caller]
pub fn find(all: &[(Spot, Rect)], spot: Spot) -> Rect {
    all.iter().find(|(s, _)| *s == spot).unwrap().1
}
/// The part under a point. The map is round.
pub fn hit(v: &View, at: Vec2) -> Option<Spot> {
    let inside = |(spot, r): &(Spot, Rect)| {
        r.holds(at) && (*spot != Spot::Map || at.distance(r.middle()) < r.w * 0.5)
    };
    spots(v).into_iter().find(inside).map(|(s, _)| s)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn view(ratio: f32, screen: Option<Screen>) -> View<'static> {
        View {
            size: Page::size(ratio),
            screen,
            pack: PACK_PLACES,
            leaves: 8,
            open: Some((0, 24)),
            bench: None,
            chips: (5, 2),
            menu: None,
            tip: true,
            north: Vec2::NEG_Y,
            animal: false,
            teams: TEAMS,
            skip: Some(SKIP[1]),
        }
    }
    #[test]
    fn spots_fit_the_page_and_never_overlap() {
        for ratio in [4. / 3., 1.6, 16. / 9., 21. / 9.] {
            for screen in [
                None,
                Some(Screen::Pack),
                Some(Screen::Worn),
                Some(Screen::Skills),
                Some(Screen::Elements),
                Some(Screen::Keys),
                Some(Screen::Help),
            ] {
                for bench in [None, Some(BOARD)] {
                    let mut v = view(ratio, screen);
                    v.bench = bench;
                    fits(&v);
                }
            }
        }
        let mut worn = WORN.to_vec();
        worn.sort();
        assert!(worn.into_iter().eq(0..Gear::default().worn.len()));
    }
    /// More than any station has today.
    const BOARD: Board = Board {
        tabs: 5,
        things: 27,
        needs: 3,
        risk: true,
    };
    fn fits(v: &View) {
        let frame = |s: &Spot| {
            matches!(
                s,
                Spot::Panel | Spot::Race | Spot::Console | Spot::Map | Spot::Case(_)
            )
        };
        let all = spots(v);
        for (i, (spot, r)) in all.iter().enumerate() {
            let end = Vec2::new(r.x + r.w, r.y + r.h);
            assert!(r.x >= 0. && r.y >= 0., "{spot:?}");
            assert!(
                end.x <= v.size.x + 0.01 && end.y <= v.size.y + 0.01,
                "{spot:?}"
            );
            if frame(spot) {
                continue;
            }
            assert_eq!(hit(v, r.middle()), Some(*spot));
            for (other, q) in all[..i].iter().filter(|(s, _)| !frame(s)) {
                let apart = r.x >= q.x + q.w - 0.01
                    || q.x >= r.x + r.w - 0.01
                    || r.y >= q.y + q.h - 0.01
                    || q.y >= r.y + r.h - 0.01;
                let zoom = [Spot::ZoomIn, Spot::ZoomOut];
                assert!(
                    apart || zoom.contains(spot) && zoom.contains(other),
                    "{spot:?} {other:?}"
                );
            }
        }
    }
    #[test]
    fn open_books_leave_the_character_and_the_map_alone() {
        for ratio in [4. / 3., 1.6, 16. / 9., 21. / 9.] {
            let books = [None, Some((3, 0)), Some((3, 6)), Some((3, 24))].map(|open| (open, None));
            let many = Board {
                things: 28,
                risk: false,
                ..BOARD
            };
            let benches = [BOARD, many].map(|board| (None, Some(board)));
            for (open, bench) in books.into_iter().chain(benches) {
                let mut v = view(ratio, Some(Screen::Pack));
                (v.open, v.bench) = (open, bench);
                let all = cases(&v);
                assert_eq!(all.len(), 1 + usize::from(open.is_some()));
                let minus = zoom_button(v.size, false);
                let mut low = panel(v.size, Screen::Pack).y;
                for (case, r) in all {
                    assert!((r.y + r.h - low - 1.).abs() < 0.01, "{case:?}");
                    low = r.y;
                }
                assert!(low > minus.y + minus.h && low > map(v.size).0.y + MAP + RIM);
                assert!(panel(v.size, Screen::Pack).x > v.size.x * 0.5 + 130.);
            }
        }
    }
    #[test]
    fn the_tab_keys_has_every_act_and_leaves_the_map_alone() {
        for ratio in [4. / 3., 1.6, 16. / 9., 21. / 9.] {
            let size = Page::size(ratio);
            let b = panel(size, Screen::Keys);
            assert!(b.y > map(size).0.y + MAP + RIM && b.x > console(size).x + CONSOLE.x);
            let (heads, lines) = binds(b);
            assert_eq!((heads.len(), lines.len()), (keys::GROUPS.len(), ACTS.len()));
            for (act, line) in lines {
                let name = ACTS[act as usize].name;
                let room = bind(line, 0).x - line.x;
                assert!(Page::width(name, SMALL) < room - 4., "{name}");
                assert!(line.y + line.h < b.y + b.h - 4., "{name}");
            }
        }
    }
    /// The limits of the brief at 1280x720.
    #[test]
    fn the_closed_ui_is_small() {
        let size = Vec2::new(1280., 720.);
        let c = console(size);
        assert!(c.w <= 660. && c.h <= 80.);
        let s = strip(size);
        let round = std::f32::consts::PI * (MAP + RIM).powi(2);
        let share = (c.w * c.h + s.w * s.h + round) / (size.x * size.y);
        assert!(share < 0.12, "{share}");
        println!("closed UI covers {:.1}%", share * 100.);
    }
    #[test]
    fn the_list_stays_on_the_page_and_covers_what_is_under_it() {
        let mut v = view(16. / 9., Some(Screen::Pack));
        let list = Menu {
            at: v.size,
            deeds: ["Drink", "Drop"]
                .map(|verb| (verb, "Potion".into(), Plan::Do(vec![])))
                .to_vec(),
        };
        v.menu = Some(&list);
        for (i, (spot, r)) in spots(&v)[..2].iter().enumerate() {
            assert_eq!(*spot, Spot::Deed(i));
            assert!(r.x + r.w <= v.size.x && r.y + r.h <= v.size.y);
            assert_eq!(hit(&v, r.middle()), Some(*spot));
        }
    }
}
