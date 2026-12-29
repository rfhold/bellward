//! The panel of a station: what can be made there, from what, and what can go wrong.
//! Everything in it comes from the balance.
use super::{atlas::Icon, layout::*, page::*};
use crate::grounds::Session;
use bellward_effects::sim::items::ItemIndex;
use bellward_effects::{
    Range,
    sim::{
        Balance, Fighter, Make, Mishap, Recipe, Skill, Station,
        craft::{MOST, a_tool},
        items::{self, ITEMS, Kind, several},
        play::Play,
        stations::BENCHES,
    },
};
use bevy::math::{Vec2, vec2};

const HOT: u32 = 0xf0a24a;
const COLD: u32 = 0xcfe3ee;

/// What is picked on the panel.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Counter {
    pub station: Option<Station>,
    pub tab: usize,
    pub item: Option<ItemIndex>,
    /// 1, 5 or all, as a place in `MANY`.
    pub many: usize,
}
pub const MANY: [&str; 3] = ["1", "5", "All"];

/// The things of one tab, with a word or the picture of a metal on it.
pub struct Sort {
    pub word: &'static str,
    pub metal: Option<ItemIndex>,
    pub items: Vec<ItemIndex>,
}
/// The tabs of a station, in the order in which they open.
pub fn sorts(n: &Balance, at: Station) -> Vec<Sort> {
    let mut all: Vec<Sort> = vec![];
    for r in n.recipes.iter().filter(|r| r.station == at.recipes()) {
        let (word, metal) = match at {
            Station::Furnace if r.skill == Skill::Smithing => ("Bars", None),
            Station::Furnace => ("Jewelry", None),
            Station::Stove | Station::LogFire => (
                match ITEMS[usize::from(r.item)].id {
                    "T30" | "T31" | "T32" | "T33" | "T34" => "Meat",
                    "T35" | "T36" | "T37" | "T38" | "T39" => "Fish",
                    "T40" | "T41" | "T42" => "Baking",
                    _ => "Soups",
                },
                None,
            ),
            Station::Millstones => ("", None),
            Station::Anvil => ("", Some(r.needs[0].0)),
            Station::Cauldron => ("", None),
            Station::Workbench => (r.skill.name(), None),
            Station::RuneTable => match ITEMS[usize::from(r.item)].kind {
                Kind::Rune => ("Runes", None),
                Kind::Page => ("Pages", None),
                _ => ("Tablets", None),
            },
        };
        match all.iter_mut().find(|s| (s.word, s.metal) == (word, metal)) {
            Some(sort) => sort.items.push(r.item),
            None => all.push(Sort {
                word,
                metal,
                items: vec![r.item],
            }),
        }
    }
    all
}
fn verb(r: &Recipe) -> &'static str {
    match (r.station, r.skill) {
        (Station::Furnace, Skill::Smithing) => "Smelt",
        (Station::Furnace, _) => "Cast",
        (Station::Millstones, _) => "Grind",
        (Station::LogFire | Station::Stove, _) => "Cook",
        (Station::Anvil, _) => "Forge",
        (Station::Cauldron, _) => "Brew",
        (Station::RuneTable, _) => "Carve",
        (Station::Workbench, Skill::Fletching) => "Fletch",
        (Station::Workbench, Skill::Tailoring) => "Sew",
        (Station::Workbench, _) => match r.risk {
            Some((Mishap::Shatters, _)) => "Cut",
            _ => "Make",
        },
    }
}

/// One material: what, how much for all pieces, and how much there is.
pub struct Need {
    pub item: ItemIndex,
    pub count: u32,
    pub have: u32,
    pub fuel: bool,
}
impl Need {
    fn name(&self) -> String {
        let name = ITEMS[usize::from(self.item)].name;
        if self.fuel {
            format!("{name}, as fuel")
        } else {
            name.into()
        }
    }
    fn amount(&self) -> String {
        format!("{}, have {}", self.count, self.have)
    }
    fn tone(&self) -> u32 {
        if self.have >= self.count { CREAM } else { BAD }
    }
}
/// What the picked thing takes.
pub struct Sheet<'a> {
    pub recipe: &'a Recipe,
    /// Pieces that the button makes. 0 if not even one is possible.
    pub pieces: u16,
    /// Pieces that the needs and the experience are for.
    pub want: u32,
    pub needs: Vec<Need>,
    /// It can go wrong at this level.
    pub risky: bool,
}
fn sheet<'a>(c: &Counter, n: &'a Balance, play: &Play, f: &Fighter, bench: usize) -> Sheet<'a> {
    let sorts = sorts(n, BENCHES[bench].station);
    let tab = &sorts[c.tab.min(sorts.len() - 1)];
    let item = c.item.filter(|i| tab.items.contains(i));
    let recipe = n.recipe(item.unwrap_or(tab.items[0])).unwrap();
    let have = |item: ItemIndex| u32::from(f.gear.count(item));
    let mut most = (recipe.needs.iter())
        .map(|(item, count)| have(*item) / u32::from(*count))
        .min()
        .unwrap_or(0);
    let log = items::named("Log").unwrap();
    let hot = u32::from(play.heat(bench));
    if recipe.station == Station::Furnace {
        most = most.min(hot + have(log) * u32::from(n.fuel));
    }
    let fire = BENCHES[bench].station == Station::LogFire;
    if fire {
        most = most.min(have(log));
    }
    let most = most.min(u32::from(MOST));
    let want = [1, 5, most.max(1)][c.many];
    let mut needs: Vec<Need> = (recipe.needs.iter())
        .map(|(item, count)| Need {
            item: *item,
            count: u32::from(*count) * want,
            have: have(*item),
            fuel: false,
        })
        .collect();
    let logs = want.saturating_sub(hot).div_ceil(u32::from(n.fuel));
    let logs = if fire { want } else { logs };
    if (fire || recipe.station == Station::Furnace) && logs > 0 {
        needs.push(Need {
            item: log,
            count: logs,
            have: have(log),
            fuel: true,
        });
    }
    let able = play.can_make(f, recipe.item, bench).is_ok();
    Sheet {
        recipe,
        pieces: if able { want.min(most) as u16 } else { 0 },
        want,
        needs,
        risky: n.can_fail(recipe, f.level(recipe.skill, n)),
    }
}
/// What the layout has to know about the open station.
pub fn board(p: &Session, g: &Range) -> Option<Board> {
    let s = super::state(g);
    let play = s.play.as_ref()?;
    let (f, n) = (&play.fighters[s.you()], s.balance());
    let bench = p.bench?;
    let sorts = sorts(&n, BENCHES[bench].station);
    let tab = sorts.get(p.counter.tab.min(sorts.len().max(1) - 1))?;
    let sheet = sheet(&p.counter, &n, play, f, bench);
    Some(Board {
        tabs: sorts.len(),
        things: tab.items.len(),
        needs: sheet.needs.len(),
        risk: sheet.risky,
    })
}

impl Session {
    /// Open the panel of a station over the pack. The same kind of station still shows what was
    /// picked last, a new one what can be made now.
    pub fn visit(&mut self, g: &Range, bench: usize) {
        let s = super::state(g);
        let play = s.play.as_ref().unwrap();
        let (f, n) = (&play.fighters[s.you()], s.balance());
        let station = BENCHES[bench].station;
        let sorts = sorts(&n, station);
        if sorts.is_empty() {
            return self.tell("Nobody knows what to make here");
        }
        if self.counter.station != Some(station) {
            let can = |item: &ItemIndex| play.can_make(f, *item, bench).is_ok();
            let last = |s: &Sort| s.items.iter().copied().rfind(can);
            let ready = sorts
                .iter()
                .enumerate()
                .find_map(|(i, s)| Some((i, last(s)?)));
            let (tab, item) = ready.unwrap_or((0, sorts[0].items[0]));
            self.counter = Counter {
                station: Some(station),
                tab,
                item: Some(item),
                many: 0,
            };
        }
        self.menu = None;
        self.drag = None;
        self.open = None;
        self.hud = true;
        self.screen = Some(Screen::Pack);
        self.bench = Some(bench);
    }
    /// Close the panel of the station. That ends the work there.
    pub fn leave(&mut self) {
        if self.bench.take().is_some() {
            self.order(Make::Stop);
            if self.screen == Some(Screen::Pack) {
                self.screen = None;
            }
        }
    }
    /// A click on a part of the panel. Says whether it was one.
    pub fn choose(&mut self, g: &Range, spot: Spot) -> bool {
        let Some(bench) = self.bench else {
            return false;
        };
        let s = super::state(g);
        let play = s.play.as_ref().unwrap();
        let (f, n) = (&play.fighters[s.you()], s.balance());
        match spot {
            Spot::Sort(i) => {
                let all = sorts(&n, BENCHES[bench].station);
                let level = |item: &&ItemIndex| n.recipe(**item).map_or(0, |r| r.level);
                let known =
                    |item: &&ItemIndex| level(item) <= f.level(n.recipe(**item).unwrap().skill, &n);
                let items = &all[i].items;
                let best = items.iter().rfind(known).unwrap_or(&items[0]);
                (self.counter.tab, self.counter.item) = (i, Some(*best));
            }
            Spot::Piece(i) => {
                let all = sorts(&n, BENCHES[bench].station);
                self.counter.item = all[self.counter.tab.min(all.len() - 1)]
                    .items
                    .get(i)
                    .copied();
            }
            Spot::Many(i) => self.counter.many = i,
            Spot::Make if f.making.is_some() => self.order(Make::Stop),
            Spot::Make => {
                let sheet = sheet(&self.counter, &n, play, f, bench);
                let item = sheet.recipe.item;
                match play.can_make(f, item, bench) {
                    Ok(()) => self.order(Make::Begin {
                        item,
                        count: sheet.pieces.max(1),
                        at: vec2(BENCHES[bench].at.x, BENCHES[bench].at.z),
                    }),
                    Err(why) => {
                        let why = bellward_effects::sim::Refusal::Lacks(why);
                        self.tell(&crate::grounds::reason(why));
                    }
                }
            }
            _ => return false,
        }
        true
    }
}

/// A spark for what is hot, a crack for what is brittle.
fn mark(o: &mut Page, at: Vec2, how: Mishap) {
    if matches!(how, Mishap::Spills | Mishap::BoilsOver | Mishap::Burns) {
        for (turn, long) in [(0f32, 11.), (1.05, 8.), (2.09, 8.)] {
            let way = Vec2::from_angle(turn + 1.571) * long * 0.5;
            o.line(at - way, at + way, 1.6, HOT);
        }
    } else {
        let way = [(-3., -6.), (1.5, -1.5), (-1.5, 1.), (3., 6.)].map(|(x, y)| at + vec2(x, y));
        for pair in way.windows(2) {
            o.line(pair[0], pair[1], 1.6, COLD);
        }
    }
}
pub fn button(o: &mut Page, r: Rect, word: &str, live: bool, over: bool) {
    let r = o.crisp(r);
    o.fill(r, 0., if live { BRASS } else { LIFT }, 1.);
    if over {
        o.edge(r, 0., 1., CREAM, 1.);
    }
    let tone = if live { INK } else { CREAM };
    o.mid(r.middle().x, r.y + 16.5, word, SMALL, tone);
}

pub fn paint(o: &mut Page, p: &Session, g: &Range, all: &[(Spot, Rect)]) {
    let view = p.view(g, Vec2::new(o.w, o.h));
    let (Some(bench), Some(board)) = (p.bench, view.bench) else {
        return;
    };
    let Some(&(_, b)) = cases(&view).iter().find(|c| c.0 == Case::Station) else {
        return;
    };
    let s = super::state(g);
    let play = s.play.as_ref().unwrap();
    let (f, n) = (&play.fighters[s.you()], s.balance());
    let station = BENCHES[bench].station;
    let sorts = sorts(&n, station);
    let tab = p.counter.tab.min(sorts.len() - 1);
    let sheet = sheet(&p.counter, &n, play, f, bench);
    let r = sheet.recipe;
    let level = f.level(r.skill, &n);
    o.panel(b);
    o.title(b, station.name());
    let end = b.x + b.w - 7.;
    o.right(
        end,
        b.y + 15.5,
        &format!("{} {level}", r.skill.name()),
        SMALL,
        MUTED,
    );
    if board.tabs > 1 {
        for (i, sort) in sorts.iter().enumerate() {
            let r = find(all, Spot::Sort(i));
            let over = p.hover == Some(Spot::Sort(i));
            if i == tab {
                o.fill(r, 0., CELL_TONE, 1.);
                o.fill(Rect::new(r.x, r.y + r.h - 2., r.w, 2.), 0., BRASS, 1.);
            }
            let tone = if i == tab || over { CREAM } else { MUTED };
            let Some(bar) = sort.metal else {
                o.mid(r.middle().x, r.y + 17.5, sort.word, SMALL, tone);
                continue;
            };
            let first = sort.items.iter().filter_map(|i| n.recipe(*i));
            let first = first.map(|r| r.level).min().unwrap_or(0);
            let (shut, middle) = (first > level, r.middle());
            let aside = if shut { 9. } else { 0. };
            let at = vec2(middle.x - aside, r.y + 13.);
            o.icon(Icon::item(bar), at, 22., if shut { 0.4 } else { 1. });
            if shut {
                o.text(
                    middle.x + 4.,
                    r.y + 17.5,
                    &first.to_string(),
                    SMALL,
                    0x82796e,
                );
            }
        }
    }
    for (i, &item) in sorts[tab].items.iter().enumerate() {
        let cell = find(all, Spot::Piece(i));
        let need = n.recipe(item).unwrap().level;
        let chosen = item == r.item;
        o.cell(cell, chosen || p.hover == Some(Spot::Piece(i)));
        let dim = if need > level { 0.33 } else { 1. };
        o.icon(Icon::item(item), cell.middle(), cell.w * 0.89, dim);
        if need > level {
            let text = need.to_string();
            let x = cell.x + cell.w - 4. - Page::width(&text, SMALL);
            o.rim_text(x, cell.y + cell.h - 4., &text, SMALL, MUTED);
        }
        if chosen {
            o.chosen(cell);
        }
    }
    let parts = Parts::new(b, &board);
    let y = parts.needs;
    o.rule(b.x + 1., y - 1., b.w - 2.);
    let name = several(r.item, r.count);
    let used = o.text(b.x + 7., y + 16., &name, SMALL, CREAM);
    let gain = (n.gain(r) * f64::from(sheet.want)).round();
    let mut text = format!("+{gain} {}", r.skill.name());
    if used + 8. + Page::width(&text, SMALL) > end {
        text = format!("+{gain}");
    }
    let locked = r.level > level;
    if locked {
        text = format!("Needs {} {}", r.skill.name(), r.level);
        if used + 8. + Page::width(&text, SMALL) > end {
            text = format!("Needs level {}", r.level);
        }
    }
    o.right(end, y + 16., &text, SMALL, if locked { BAD } else { MUTED });
    let wide = |need: &Need| Page::width(&need.name(), SMALL) > 82.;
    if sheet.needs.len() > 2 || sheet.needs.len() == 2 && sheet.needs.iter().any(wide) {
        for (i, need) in sheet.needs.iter().enumerate() {
            let y = y + 20. + i as f32 * 16.5;
            o.icon(Icon::item(need.item), vec2(b.x + 16., y + 8.), 17., 1.);
            o.text(b.x + 29., y + 12.5, &need.name(), SMALL, MUTED);
            o.right(end, y + 12.5, &need.amount(), SMALL, need.tone());
        }
    } else {
        for (i, need) in sheet.needs.iter().enumerate() {
            let cell = Rect::new(b.x + 7. + i as f32 * 126., y + 24., 36., 36.);
            o.cell(cell, false);
            o.icon(Icon::item(need.item), cell.middle(), 32., 1.);
            o.text(cell.x + 42., y + 39., &need.name(), SMALL, MUTED);
            o.text(cell.x + 42., y + 54., &need.amount(), SMALL, need.tone());
        }
    }
    if let Some((how, lost)) = r.risk.as_ref().filter(|_| sheet.risky) {
        let y = parts.risk;
        let hot = matches!(how, Mishap::Spills | Mishap::BoilsOver | Mishap::Burns);
        let (ground, tone) = if hot {
            (0x30241a, HOT)
        } else {
            (0x232a2e, COLD)
        };
        o.fill(Rect::new(b.x + 1., y - 1., b.w - 2., 20.), 0., ground, 1.);
        mark(o, vec2(b.x + 16., y + 9.), *how);
        let word = match how {
            Mishap::Spills => "Can spill",
            Mishap::BoilsOver => "Can boil over",
            Mishap::Shatters => "Can shatter",
            Mishap::Burns => "Can burn",
            Mishap::Snaps => "Can snap",
        };
        o.text(b.x + 29., y + 13.5, word, SMALL, tone);
        let lost: Vec<_> = lost.iter().map(|i| ITEMS[usize::from(*i)].name).collect();
        o.right(
            end,
            y + 13.5,
            &format!("lose 1 {}", lost.join(" or ")),
            SMALL,
            MUTED,
        );
    }
    let y = parts.tool;
    match n.trade(r.station, r.skill).and_then(|t| t.tool) {
        Some(place) => match f.at_hand(place) {
            Some((tool, on_belt)) => {
                let item = items::index(tool.id).unwrap();
                o.icon(Icon::item(item), vec2(b.x + 16., y + 8.), 19., 1.);
                let how = if on_belt {
                    "on your belt"
                } else {
                    "in your hand"
                };
                let end = o.text(
                    b.x + 29.,
                    y + 12.5,
                    &format!("{}, {how}", tool.name),
                    SMALL,
                    MUTED,
                );
                let at = vec2(end + 11., y + 8.);
                o.line(at + vec2(-4., 0.), at + vec2(-1., 3.5), 1.7, GOOD);
                o.line(at + vec2(-1., 3.5), at + vec2(5., -4.), 1.7, GOOD);
            }
            None => {
                o.shade(Icon::tool(place), vec2(b.x + 16., y + 8.), 19., GHOST, 1.);
                let text = format!("Needs {}, in hand or on belt", a_tool(place));
                o.text(b.x + 29., y + 12.5, &text, SMALL, BAD);
            }
        },
        None => {
            let log = items::named("Log").unwrap();
            let text = match (station, play.heat(bench)) {
                (Station::Furnace, 0) if f.gear.count(log) == 0 => {
                    "Or cast Fire into it instead of a log".into()
                }
                (Station::Furnace, 0) => match n.fuel {
                    1 => "1 log heats it for 1 piece".into(),
                    many => format!("1 log heats it for {many} pieces"),
                },
                (Station::Furnace, 1) => "Hot for 1 more piece".into(),
                (Station::Furnace, hot) => format!("Hot for {hot} more pieces"),
                (Station::Stove | Station::LogFire, _) => {
                    format!("+{} health, half healing for 4 min", n.meals[&r.item])
                }
                _ => "Needs no tool".to_string(),
            };
            o.text(b.x + 7., y + 12.5, &text, SMALL, MUTED);
        }
    }
    for (i, word) in MANY.iter().enumerate() {
        let r = find(all, Spot::Many(i));
        let on = p.counter.many == i;
        let over = p.hover == Some(Spot::Many(i));
        o.cell(r, over);
        if on {
            o.chosen(r);
        }
        let tone = if on || over { CREAM } else { MUTED };
        o.mid(r.middle().x, r.y + 16.5, word, SMALL, tone);
    }
    let go = find(all, Spot::Make);
    let over = p.hover == Some(Spot::Make);
    if f.making.is_some() {
        button(o, go, "Stop", false, over);
    } else {
        let word = match sheet.pieces {
            0 | 1 => verb(r).to_string(),
            many => format!("{} {many}", verb(r)),
        };
        button(o, go, &word, sheet.pieces > 0, over);
    }
}
/// The thing on a cell of the panel.
pub fn piece(p: &Session, n: &Balance, i: usize) -> Option<ItemIndex> {
    let sorts = sorts(n, BENCHES[p.bench?].station);
    let tab = sorts.get(p.counter.tab.min(sorts.len() - 1))?;
    tab.items.get(i).copied()
}
