//! The window at a shopkeeper: the pack on the left, their goods on the right, and below what each
//! side gives. It is an ordinary trade, only with clicks. See `sim::trade`.
use super::{
    page::*,
    panel::{contents, item_note, thing},
    trade::nearby,
};
use crate::{grounds::Session, keys::Act};
use bellward_effects::{
    Range,
    link::folk::{self, Folk, Price, Role},
    sim::{
        Snapshot,
        items::{self, ItemIndex, PACK_SLOTS, Thing},
        trade::{Command, Deal, Op},
    },
};
use bevy::math::Vec2;
use std::collections::VecDeque;

const CELL: f32 = 46.;
const ACROSS: usize = 7;
const SIDE: f32 = CELL * ACROSS as f32;
const GAP: f32 = 34.;
/// Metres to a shopkeeper for the key, nearer than a trade reaches.
const REACH: f32 = 3.;
/// Frames between two tries to begin.
const AGAIN: u32 = 40;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cell {
    Pack(usize),
    Goods(usize),
    Give(usize),
    Get(usize),
    Button,
}
pub struct Window {
    pub who: usize,
    life: u32,
    over: Option<Cell>,
    /// Asked for and not yet part of the deal. The other side changes it too, and a change of an
    /// older revision is lost.
    wishes: VecDeque<Op>,
    sent: Option<u32>,
    rest: u32,
    /// Something changed hands here.
    pub traded: bool,
}

/// The shopkeeper within reach, the nearest one.
pub fn keeper(s: &Snapshot) -> Option<usize> {
    if s.local != s.you() {
        return None;
    }
    let at = s.actors[s.you()].at;
    let far = |i: usize| s.actors[i].at.distance(at);
    (s.play.as_ref()?.fighters.iter().enumerate())
        .filter(|(i, f)| shop(&f.name).is_some() && far(*i) < REACH && nearby(s, *i))
        .map(|(i, _)| i)
        .min_by(|a, b| far(*a).total_cmp(&far(*b)))
}
fn shop(name: &str) -> Option<&'static Folk> {
    folk::find(name).filter(|f| f.role == Role::Shop)
}
fn deal(s: &Snapshot, who: usize) -> Option<&Deal> {
    let d = s.controlled().trade.deal.as_ref();
    d.filter(|d| d.who == who)
}
/// What they show, one entry for each kind, in the order of the list of the shop.
fn goods(s: &Snapshot, who: usize) -> Vec<Thing> {
    let Some(folk) = shop(&s.play.as_ref().unwrap().fighters[who].name) else {
        return vec![];
    };
    let shown = deal(s, who).and_then(|d| d.theirs.revealed.as_deref());
    let mut all: Vec<Thing> = vec![];
    for p in &folk.sell {
        let mut same = shown.unwrap_or(&[]).iter().filter(|t| t.item == p.item);
        if let Some(first) = same.next() {
            let mut thing = first.clone();
            thing.count += same.map(|t| t.count).sum::<u16>();
            all.push(thing);
        }
    }
    all
}
fn sells(folk: &Folk, item: ItemIndex) -> Option<&Price> {
    folk.sell.iter().find(|p| p.item == item)
}
fn buys(folk: &Folk, item: ItemIndex) -> Option<&Price> {
    folk.buy.iter().find(|p| p.item == item)
}
fn coins(n: u16) -> String {
    format!("{n} coin{}", if n == 1 { "" } else { "s" })
}
fn price(p: &Price) -> String {
    match p.pieces {
        1 => coins(p.coins),
        n => format!("{} for {n}", coins(p.coins)),
    }
}
fn wanted(all: &[(ItemIndex, u16)], item: ItemIndex) -> u16 {
    all.iter().find(|w| w.0 == item).map_or(0, |w| w.1)
}
fn given(all: &[(usize, Thing)], item: ItemIndex) -> u16 {
    let same = all.iter().filter(|(_, t)| t.item == item);
    same.map(|(_, t)| t.count).sum()
}
fn coin() -> ItemIndex {
    items::index(folk::COIN).unwrap()
}

/// What the button says, whether it is good news, and what it does.
fn step(s: &Snapshot, who: usize) -> (String, Option<Op>) {
    let f = s.controlled();
    let name = &s.play.as_ref().unwrap().fighters[who].name;
    let Some(d) = deal(s, who) else {
        return (format!("Waiting for {name}"), None);
    };
    if !d.active {
        return (format!("Waiting for {name}"), None);
    }
    let (asks, gives) = (
        wanted(&d.theirs.wants, coin()),
        given(&d.mine.offer, coin()),
    );
    if asks > gives {
        let purse = f.gear.pack.iter().enumerate();
        let purse = purse
            .filter(|(_, t)| t.item == coin())
            .max_by_key(|p| p.1.count);
        let has = purse.as_ref().map_or(0, |p| p.1.count);
        return match purse {
            Some((slot, _)) if has >= asks => {
                let pay = Op::Offer { slot, count: asks };
                (format!("Pay {}", coins(asks)), Some(pay))
            }
            _ => (format!("Costs {}, you have {has}", coins(asks)), None),
        };
    }
    if d.mine.confirmed {
        return (format!("Waiting for {name}"), None);
    }
    let unmet = |w: &(ItemIndex, u16)| given(&d.theirs.offer, w.0) < w.1;
    if d.mine.offer.is_empty() && d.mine.wants.is_empty() {
        return ("Choose something".into(), None);
    }
    if d.mine.wants.iter().any(unmet) || d.theirs.offer.is_empty() {
        return (format!("Waiting for {name}"), None);
    }
    ("Agree".into(), Some(Op::Confirm))
}

fn frame(size: Vec2) -> Rect {
    let (w, h) = (SIDE * 2. + GAP + 32., CELL * 5. + 210.);
    Rect::new(
        ((size.x - w) * 0.5).round(),
        ((size.y - h) * 0.42).round(),
        w,
        h,
    )
}
/// Where the second row begins, with what each side gives.
fn table(b: Rect) -> f32 {
    b.y + 48. + CELL * 4. + 34.
}
pub fn cell(size: Vec2, at: Cell) -> Rect {
    let b = frame(size);
    let (side, i, y) = match at {
        Cell::Pack(i) => (0., i, b.y + 48.),
        Cell::Goods(i) => (SIDE + GAP, i, b.y + 48.),
        Cell::Give(i) => (0., i, table(b)),
        Cell::Get(i) => (SIDE + GAP, i, table(b)),
        Cell::Button => {
            let w = 220.;
            return Rect::new(b.x + b.w - 16. - w, b.y + b.h - 46., w, 32.);
        }
    };
    let x = b.x + 16. + side + CELL * (i % ACROSS) as f32;
    Rect::new(x, y + CELL * (i / ACROSS) as f32, CELL - 4., CELL - 4.)
}

impl Window {
    pub fn new(s: &Snapshot, who: usize) -> Self {
        Self {
            who,
            life: s.play.as_ref().unwrap().fighters[who].life,
            over: None,
            wishes: VecDeque::new(),
            sent: None,
            rest: 0,
            traded: false,
        }
    }
    /// Whoever walks away or falls has no window open, nor whoever trades with somebody else.
    pub fn open(&self, s: &Snapshot) -> bool {
        let there = (s.play.as_ref()).and_then(|p| p.fighters.get(self.who));
        s.local == s.you()
            && there.is_some_and(|f| f.life == self.life)
            && nearby(s, self.who)
            && (s.controlled().trade.deal.as_ref()).is_none_or(|d| d.who == self.who)
    }
    pub fn point(&mut self, size: Vec2, at: Vec2) {
        let grids = (0..PACK_SLOTS).flat_map(|i| [Cell::Pack(i), Cell::Goods(i)]);
        let rows = (0..ACROSS).flat_map(|i| [Cell::Give(i), Cell::Get(i)]);
        let mut all = grids.chain(rows).chain([Cell::Button]);
        self.over = all.find(|c| cell(size, *c).holds(at));
    }
    /// The left button takes more, the other one less.
    pub fn click(&mut self, s: &Snapshot, less: bool) {
        let (Some(over), Some(d)) = (self.over, deal(s, self.who)) else {
            return;
        };
        if !d.active {
            return;
        }
        let f = s.controlled();
        let op = match over {
            Cell::Pack(slot) => {
                let Some(t) = f.gear.pack.get(slot) else {
                    return;
                };
                let now = (d.mine.offer.iter().find(|o| o.0 == slot)).map_or(0, |o| o.1.count);
                let count = if less { now.saturating_sub(1) } else { t.count };
                (count != now).then_some(Op::Offer { slot, count })
            }
            Cell::Goods(i) => {
                let all = goods(s, self.who);
                let Some(t) = all.get(i) else { return };
                let folk = shop(&d.name);
                let lot = folk.and_then(|f| sells(f, t.item)).map_or(1, |p| p.pieces);
                // Clicks that are still on their way count too.
                let asked = self.wishes.iter().rev().find_map(|w| match w {
                    Op::Request { item, count } if *item == t.item => Some(*count),
                    _ => None,
                });
                let now = asked.unwrap_or(wanted(&d.mine.wants, t.item));
                let count = if less {
                    now.saturating_sub(lot)
                } else {
                    (now + lot).min(t.count)
                };
                let item = t.item;
                (count != now).then_some(Op::Request { item, count })
            }
            Cell::Give(i) => (d.mine.offer.get(i)).map(|&(slot, _)| Op::Offer { slot, count: 0 }),
            Cell::Get(i) => (asked(d).get(i)).map(|&(item, ..)| Op::Request { item, count: 0 }),
            Cell::Button if self.wishes.is_empty() => step(s, self.who).1,
            Cell::Button => None,
        };
        self.wishes.extend(op);
    }
    /// Every frame: the next command, if there is one to send.
    pub fn tick(&mut self, s: &Snapshot) -> Option<Command> {
        let trade = &s.controlled().trade;
        let revision = trade.revision;
        self.rest = self.rest.saturating_sub(1);
        let Some(d) = deal(s, self.who) else {
            self.traded |= trade.note == "Trade completed";
            self.wishes.clear();
            if self.rest > 0 {
                return None;
            }
            self.rest = AGAIN;
            let (who, life) = (self.who, self.life);
            let op = Op::Invite { who, life };
            return Some(Command { revision, op });
        };
        // An agreement holds only for the terms it was given to.
        let there = |op: &Op, sent: Option<u32>| match *op {
            Op::Offer { slot, count } => {
                let now = d.mine.offer.iter().find(|o| o.0 == slot);
                now.map_or(0, |o| o.1.count) == count
            }
            Op::Request { item, count } => wanted(&d.mine.wants, item) == count,
            Op::Confirm => d.mine.confirmed || sent.is_some_and(|r| r != revision),
            _ => true,
        };
        while (self.wishes.front()).is_some_and(|op| there(op, self.sent)) {
            self.wishes.pop_front();
            self.sent = None;
        }
        let op = *self.wishes.front()?;
        if self.sent == Some(revision) && self.rest > 0 {
            return None;
        }
        self.sent = Some(revision);
        self.rest = AGAIN;
        Some(Command { revision, op })
    }
    /// The last word when it closes.
    pub fn close(&self, s: &Snapshot) -> Option<Command> {
        let revision = s.controlled().trade.revision;
        let op = Op::Cancel;
        deal(s, self.who).map(|_| Command { revision, op })
    }
}
/// What I get or have asked for: the item, how many, and how many of them they have put down.
fn asked(d: &Deal) -> Vec<(ItemIndex, u16, u16)> {
    let mut all: Vec<_> = (d.mine.wants.iter())
        .map(|&(item, n)| (item, n, given(&d.theirs.offer, item)))
        .collect();
    for (_, t) in &d.theirs.offer {
        if all.iter().all(|a| a.0 != t.item) {
            let n = given(&d.theirs.offer, t.item);
            all.push((t.item, n, n));
        }
    }
    all
}
fn pieces(item: ItemIndex, count: u16) -> Thing {
    Thing {
        count,
        ..Thing::new(item)
    }
}

/// Over the head of a shopkeeper within reach.
pub fn label(o: &mut Page, p: &Session, g: &Range) -> bool {
    let s = super::state(g);
    if p.shop.is_some() || p.store.is_some() || p.trade.is_some() {
        return false;
    }
    let Some(who) = keeper(s) else { return false };
    let (a, f) = (&s.actors[who], &s.play.as_ref().unwrap().fighters[who]);
    let head = bevy::math::Vec3::new(a.at.x, a.lift + 2.35, a.at.y);
    let at = project(&g.frame.uniforms, Vec2::new(o.w, o.h), head);
    let key = p.keys.name(Act::Use).unwrap_or_else(|| "Use".into());
    let text = format!("{key}: trade with {}", f.name);
    o.rimmed(at.x, at.y, &text, SMALL, CREAM);
    true
}

pub fn paint(o: &mut Page, p: &Session, g: &Range) {
    let Some(window) = &p.shop else { return };
    let s = g.server.snapshot();
    if !window.open(s) {
        return;
    }
    let f = s.controlled();
    let name = &s.play.as_ref().unwrap().fighters[window.who].name;
    let Some(folk) = shop(name) else { return };
    let d = deal(s, window.who);
    let size = Vec2::new(o.w, o.h);
    let b = frame(size);
    o.sheet(b);
    let x = [b.x + 16., b.x + 16. + SIDE + GAP];
    o.text(x[0], b.y + 29., "Your pack", SMALL, CREAM);
    let purse: u16 = (f.gear.pack.iter())
        .filter(|t| t.item == coin())
        .map(|t| t.count)
        .sum();
    o.right(x[0] + SIDE - 4., b.y + 29., &coins(purse), SMALL, BRASS);
    o.text(x[1], b.y + 29., &format!("{name} sells"), SMALL, CREAM);
    let shown = goods(s, window.who);
    let over = |at| window.over == Some(at);
    for i in 0..PACK_SLOTS {
        let at = Cell::Pack(i);
        let there = f.gear.pack.get(i);
        o.cell(cell(size, at), there.is_some() && over(at));
        if let Some(t) = there {
            let useful = t.item == coin() || buys(folk, t.item).is_some();
            thing(o, cell(size, at), t, if useful { 1. } else { 0.3 });
        }
        let at = Cell::Goods(i);
        let r = cell(size, at);
        o.cell(r, shown.get(i).is_some() && over(at));
        if let Some(t) = shown.get(i) {
            thing(o, r, t, 1.);
            if let Some(p) = sells(folk, t.item) {
                o.rim_text(r.x + 3., r.y + 12., &p.coins.to_string(), TINY, BRASS);
            }
        }
    }
    let y = table(b);
    o.rule(x[0], y - 26., b.w - 32.);
    o.text(x[0], y - 8., "You give", SMALL, MUTED);
    o.text(x[1], y - 8., "You get", SMALL, MUTED);
    let nothing = Deal::default();
    let d = d.unwrap_or(&nothing);
    let gets = asked(d);
    for i in 0..ACROSS {
        let r = cell(size, Cell::Give(i));
        o.cell(r, d.mine.offer.get(i).is_some() && over(Cell::Give(i)));
        if let Some((_, t)) = d.mine.offer.get(i) {
            thing(o, r, t, 1.);
        }
        let r = cell(size, Cell::Get(i));
        o.cell(r, gets.get(i).is_some() && over(Cell::Get(i)));
        if let Some(&(item, count, there)) = gets.get(i) {
            thing(
                o,
                r,
                &pieces(item, count),
                if there < count { 0.4 } else { 1. },
            );
        }
    }
    let y = y + CELL + 14.;
    let about = match window.over {
        Some(Cell::Pack(i)) => f.gear.pack.get(i).cloned(),
        Some(Cell::Goods(i)) => shown.get(i).cloned(),
        Some(Cell::Give(i)) => d.mine.offer.get(i).map(|t| t.1.clone()),
        Some(Cell::Get(i)) => gets.get(i).map(|g| pieces(g.0, g.1)),
        _ => None,
    };
    if let Some(t) = about {
        let end = o.text(x[0], y, t.info().name, SMALL, CREAM);
        let worth = match (window.over, sells(folk, t.item), buys(folk, t.item)) {
            (Some(Cell::Goods(_) | Cell::Get(_)), Some(p), _) => price(p),
            (_, _, Some(p)) => format!("{name} pays {}", price(p)),
            _ if t.item == coin() => String::new(),
            _ => format!("{name} has no use for it"),
        };
        o.text(end + 10., y, &worth, SMALL, BRASS);
        let way = match window.over {
            Some(Cell::Goods(_)) => "Left click: one more    Right click: one less",
            Some(Cell::Pack(_)) => "Left click: give it    Right click: one less",
            _ => "Click: take it back",
        };
        o.right(b.x + b.w - 16., y, way, SMALL, MUTED);
        let note = contents(item_note(&f.gear, t.item), &t);
        let text: Vec<_> = note.lines.into_iter().map(|l| l.0).collect();
        let lines = Page::lines(b.w - 270., &text.join("  "), SMALL);
        for (i, line) in lines.iter().take(3).enumerate() {
            o.text(x[0], y + 19. + 16. * i as f32, line, SMALL, MUTED);
        }
    } else {
        let hint = "Click goods to ask for them. Pay with coins or with things they buy.";
        o.text(x[0], y, hint, SMALL, MUTED);
        let said = match f.trade.note.as_str() {
            _ if window.traded && d.life == 0 => ("Done.", GOOD),
            "" | "Trade updated" | "Trade invitation" | "Trade completed" => ("", MUTED),
            note => (note, BAD),
        };
        o.text(x[0], y + 19., said.0, SMALL, said.1);
        let key = p.keys.name(Act::Use).unwrap_or_else(|| "Esc".into());
        let close = format!("{key} or Esc: close");
        o.text(x[0], b.y + b.h - 24., &close, SMALL, MUTED);
    }
    let (text, op) = step(s, window.who);
    let r = cell(size, Cell::Button);
    o.cell(r, op.is_some() && over(Cell::Button));
    if op.is_some() {
        o.chosen(r);
    }
    let tone = if op.is_some() { CREAM } else { MUTED };
    o.mid(r.x + r.w * 0.5, r.y + 21., &text, SMALL, tone);
}

#[cfg(test)]
mod tests;
