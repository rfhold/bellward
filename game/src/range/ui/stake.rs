//! The window at the steward's table by the Oath Ring: what both put up for a duel, what the other
//! would fight in, and the rules. It is an ordinary trade until somebody asks for the duel. See
//! `sim::duel`. The words of the herald over a running duel are here too.
use super::{
    page::*,
    panel::{contents, item_note, thing},
    trade::nearby,
};
use crate::{grounds::Session, keys::Act};
use bellward_effects::{
    Range,
    link::folk,
    sim::{
        Snapshot,
        duel::{self, Rules},
        items::{ITEMS, PACK_SLOTS, Thing},
        trade::{Command, Deal, Op},
    },
};
use bevy::math::{Vec2, Vec3};
use std::collections::VecDeque;

const CELL: f32 = 46.;
const ACROSS: usize = 7;
const SIDE: f32 = CELL * ACROSS as f32;
const GAP: f32 = 34.;
const WORN: usize = 12;
/// Frames between two tries of the same command, and how often it is tried.
const AGAIN: u32 = 40;
const TRIES: u32 = 3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cell {
    Pack(usize),
    Worn(usize),
    /// Weapons, magic, food, minutes.
    Rule(usize),
    Mine(usize),
    Theirs(usize),
    Button,
}
pub struct Window {
    pub who: usize,
    life: u32,
    over: Option<Cell>,
    /// Asked for and not yet part of the deal.
    wishes: VecDeque<Op>,
    sent: Option<u32>,
    tries: u32,
    rest: u32,
}

/// Who would be the other one, for somebody at the table: whoever a trade is open with, else the
/// nearest person. People of the game do not fight for goods.
pub fn rival(s: &Snapshot) -> Option<usize> {
    let me = &s.actors[s.you()];
    if s.local != s.you() || !duel::at_table(me.at, me.lift) {
        return None;
    }
    let play = s.play.as_ref()?;
    if let Some(d) = &s.controlled().trade.deal {
        return nearby(s, d.who).then_some(d.who);
    }
    let far = |i: usize| s.actors[i].at.distance(me.at);
    (play.fighters.iter().enumerate())
        .filter(|(i, f)| folk::find(&f.name).is_none() && nearby(s, *i))
        .map(|(i, _)| i)
        .min_by(|a, b| far(*a).total_cmp(&far(*b)))
}
fn name(s: &Snapshot, who: usize) -> &str {
    let f = &s.play.as_ref().unwrap().fighters[who];
    match f.name.as_str() {
        "" => crate::grounds::HUMANS[f.human],
        name => name,
    }
}
fn deal(s: &Snapshot, who: usize) -> Option<&Deal> {
    let d = s.controlled().trade.deal.as_ref();
    d.filter(|d| d.who == who)
}

/// What the button says and does.
fn step(s: &Snapshot, who: usize) -> (String, Option<Op>) {
    let name = name(s, who);
    let waiting = (format!("Waiting for {name}"), None);
    let Some(d) = deal(s, who) else {
        let life = s.play.as_ref().unwrap().fighters[who].life;
        return (format!("Ask {name}"), Some(Op::Invite { who, life }));
    };
    if !d.active {
        return match d.incoming {
            true => (format!("Answer {name}"), Some(Op::Accept)),
            false => waiting,
        };
    }
    if d.terms.is_none() {
        let rules = Some(Rules::default());
        return ("Duel for it".into(), Some(Op::Terms { rules }));
    }
    if d.mine.agreed {
        return waiting;
    }
    if s.tick < d.ready {
        let left = (d.ready - s.tick).div_ceil(60);
        return (format!("Read it first: {left}"), None);
    }
    ("Agree to fight".into(), Some(Op::Duel))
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
/// Where the row with the stakes begins.
fn table(b: Rect) -> f32 {
    b.y + 48. + CELL * 4. + 34.
}
pub fn cell(size: Vec2, at: Cell) -> Rect {
    let b = frame(size);
    let right = SIDE + GAP;
    let (side, i, y) = match at {
        Cell::Pack(i) => (0., i, b.y + 48.),
        Cell::Worn(i) => (right, i, b.y + 48.),
        Cell::Mine(i) => (0., i, table(b)),
        Cell::Theirs(i) => (right, i, table(b)),
        Cell::Rule(i) => {
            let (w, h) = (SIDE * 0.5, 32.);
            let x = b.x + 16. + right + w * (i % 2) as f32;
            let y = b.y + 48. + CELL * 2. + 22. + (h + 4.) * (i / 2) as f32;
            return Rect::new(x, y, w - 4., h);
        }
        Cell::Button => {
            let w = 220.;
            return Rect::new(b.x + b.w - 16. - w, b.y + b.h - 46., w, 32.);
        }
    };
    let x = b.x + 16. + side + CELL * (i % ACROSS) as f32;
    Rect::new(x, y + CELL * (i / ACROSS) as f32, CELL - 4., CELL - 4.)
}
fn rule(r: Rules, i: usize) -> String {
    let says = |what: &str, yes| format!("{what}: {}", if yes { "yes" } else { "no" });
    match i {
        0 => says("Weapons", r.weapons),
        1 => says("Magic", r.magic),
        2 => says("Food and drink", r.food),
        _ => format!("Time: {}", duel::minutes(r.minutes)),
    }
}
fn turned(mut r: Rules, i: usize, less: bool) -> Rules {
    match i {
        0 => r.weapons ^= true,
        1 => r.magic ^= true,
        2 => r.food ^= true,
        _ if less => r.minutes = r.minutes.saturating_sub(1).max(1),
        _ => r.minutes = (r.minutes + 1).min(Rules::MOST),
    }
    r
}

impl Window {
    pub fn new(s: &Snapshot, who: usize) -> Self {
        Self {
            who,
            life: s.play.as_ref().unwrap().fighters[who].life,
            over: None,
            wishes: VecDeque::new(),
            sent: None,
            tries: 0,
            rest: 0,
        }
    }
    /// It closes when the duel begins, too.
    pub fn open(&self, s: &Snapshot) -> bool {
        let me = &s.actors[s.you()];
        let Some(play) = &s.play else { return false };
        s.local == s.you()
            && !play.duels(s.you())
            && (play.fighters.get(self.who)).is_some_and(|f| f.life == self.life)
            && duel::at_table(me.at, me.lift)
            && nearby(s, self.who)
            && (s.controlled().trade.deal.as_ref()).is_none_or(|d| d.who == self.who)
    }
    pub fn point(&mut self, size: Vec2, at: Vec2) {
        let mut all = (0..PACK_SLOTS)
            .map(Cell::Pack)
            .chain((0..WORN).map(Cell::Worn))
            .chain((0..4).map(Cell::Rule))
            .chain((0..ACROSS).flat_map(|i| [Cell::Mine(i), Cell::Theirs(i)]))
            .chain([Cell::Button]);
        self.over = all.find(|c| cell(size, *c).holds(at));
    }
    /// The left button gives more, the other one less.
    pub fn click(&mut self, s: &Snapshot, less: bool) {
        let Some(over) = self.over else { return };
        if over == Cell::Button {
            if self.wishes.is_empty() {
                self.wishes.extend(step(s, self.who).1);
            }
            return;
        }
        let Some(d) = deal(s, self.who).filter(|d| d.active) else {
            return;
        };
        let pack = &s.controlled().gear.pack;
        let op = match over {
            Cell::Pack(slot) => pack.get(slot).and_then(|t| {
                let now = (d.mine.offer.iter().find(|o| o.0 == slot)).map_or(0, |o| o.1.count);
                let count = if less { now.saturating_sub(1) } else { t.count };
                (count != now).then_some(Op::Offer { slot, count })
            }),
            Cell::Mine(i) => (d.mine.offer.get(i)).map(|&(slot, _)| Op::Offer { slot, count: 0 }),
            Cell::Rule(i) => {
                // Clicks that are still on their way count too.
                let asked = self.wishes.iter().rev().find_map(|w| match w {
                    Op::Terms { rules } => Some(*rules),
                    _ => None,
                });
                let rules = asked.unwrap_or(d.terms).map(|r| turned(r, i, less));
                rules.is_some().then_some(Op::Terms { rules })
            }
            _ => None,
        };
        self.wishes.extend(op);
    }
    /// Every frame: the next command, if there is one to send.
    pub fn tick(&mut self, s: &Snapshot) -> Option<Command> {
        let revision = s.controlled().trade.revision;
        let d = deal(s, self.who);
        self.rest = self.rest.saturating_sub(1);
        while let Some(op) = self.wishes.front() {
            let answered = self.sent.is_some_and(|r| r != revision);
            let there = match (*op, d) {
                (Op::Invite { .. }, d) => d.is_some(),
                (_, None) => true,
                (Op::Accept, Some(d)) => d.active,
                (Op::Terms { rules }, Some(d)) => d.terms == rules,
                (Op::Offer { slot, count }, Some(d)) => {
                    let now = d.mine.offer.iter().find(|o| o.0 == slot);
                    now.map_or(0, |o| o.1.count) == count
                }
                // Somebody agrees to what they read, so this is never said twice.
                (_, Some(d)) => d.mine.agreed || answered,
            };
            if !there && self.tries < TRIES {
                break;
            }
            self.wishes.pop_front();
            (self.sent, self.tries, self.rest) = (None, 0, 0);
        }
        let op = *self.wishes.front()?;
        if self.sent == Some(revision) && self.rest > 0 {
            return None;
        }
        self.sent = Some(revision);
        self.tries += 1;
        self.rest = AGAIN;
        Some(Command { revision, op })
    }
    /// The last word when it closes. An invitation that nobody answered stays open.
    pub fn close(&self, s: &Snapshot) -> Option<Command> {
        let revision = s.controlled().trade.revision;
        let op = Op::Cancel;
        (deal(s, self.who).filter(|d| d.active || !d.incoming)).map(|_| Command { revision, op })
    }
}

/// Over the head of whoever could be the other one, or over the table.
pub fn label(o: &mut Page, p: &Session, g: &Range) -> bool {
    let s = super::state(g);
    let me = &s.actors[s.you()];
    if p.stake.is_some() || p.shop.is_some() || p.store.is_some() || p.trade.is_some() {
        return false;
    }
    let near = me.at.distance(duel::TABLE) < 3.5 && duel::at_table(me.at, me.lift);
    let (head, text) = if let Some(who) = rival(s) {
        let a = &s.actors[who];
        let key = p.keys.name(Act::Use).unwrap_or_else(|| "Use".into());
        let answers = deal(s, who).is_some_and(|d| d.incoming && !d.active);
        let verb = if answers { "answer" } else { "challenge" };
        (
            Vec3::new(a.at.x, a.lift + 2.35, a.at.y),
            format!("{key}: {verb} {}", name(s, who)),
        )
    } else if near && s.local == s.you() {
        (
            Vec3::new(duel::TABLE.x, 2.9, duel::TABLE.y),
            "Bring somebody here to fight for a trade".into(),
        )
    } else {
        return false;
    };
    let at = project(&g.frame.uniforms, Vec2::new(o.w, o.h), head);
    o.rimmed(at.x, at.y, &text, SMALL, CREAM);
    true
}

/// `3 x Coal, Oak bow`, or `nothing`.
fn goods<'a>(all: impl Iterator<Item = &'a Thing>) -> String {
    let all: Vec<_> = all
        .map(|t| match t.count {
            0 | 1 => t.info().name.to_string(),
            n => format!("{n} x {}", t.info().name),
        })
        .collect();
    if all.is_empty() {
        return "nothing".into();
    }
    all.join(", ")
}
/// What the herald calls, for the two in the ring and all who watch.
pub fn herald(o: &mut Page, g: &Range) {
    let s = super::state(g);
    let Some(play) = &s.play else { return };
    if s.actors[s.you()].at.distance(duel::MIDDLE) > duel::HEARD {
        return;
    }
    let x = o.w * 0.5;
    let Some(duel) = &play.duel else {
        if let Some(v) = &play.verdict {
            let text = (v.winner).map_or("A draw. Both keep their stake".into(), |w| {
                format!("{} wins both stakes", v.names[w])
            });
            o.rimmed(x, 60., &text, SMALL, BRASS);
        }
        return;
    };
    let [red, blue] = duel.who.map(|id| name(s, id));
    o.rimmed(x, 60., &format!("{red} against {blue}"), SMALL, BRASS);
    let (clock, tone) = match duel.count {
        0 => {
            let left = duel.left.div_ceil(60);
            let tone = if left <= 10 { BAD } else { CREAM };
            (format!("{}:{:02}", left / 60, left % 60), tone)
        }
        n => (n.div_ceil(60).to_string(), CREAM),
    };
    o.rimmed(x, 86., &clock, Type(24., false), tone);
    let stake = format!("For {}", goods(duel.stake.iter().flatten()));
    o.rimmed(x, 106., &stake, Page::fit(&stake, o.w * 0.5), CREAM);
    o.rimmed(x, 123., &duel.rules.text(), TINY, MUTED);
}

pub fn paint(o: &mut Page, p: &Session, g: &Range) {
    let Some(window) = &p.stake else { return };
    let s = g.server.snapshot();
    if !window.open(s) {
        return;
    }
    let f = s.controlled();
    let name = name(s, window.who);
    let nothing = Deal::default();
    let d = deal(s, window.who).unwrap_or(&nothing);
    let size = Vec2::new(o.w, o.h);
    let b = frame(size);
    o.sheet(b);
    let x = [b.x + 16., b.x + 16. + SIDE + GAP];
    let over = |at| window.over == Some(at);
    o.text(x[0], b.y + 29., "Your pack", SMALL, CREAM);
    o.text(x[1], b.y + 29., &format!("{name} wears"), SMALL, CREAM);
    for i in 0..PACK_SLOTS {
        let there = f.gear.pack.get(i);
        let r = cell(size, Cell::Pack(i));
        o.cell(r, there.is_some() && over(Cell::Pack(i)));
        if let Some(t) = there {
            let given = d.mine.offer.iter().any(|g| g.0 == i);
            thing(o, r, t, if given { 0.3 } else { 1. });
        }
    }
    let worn: Vec<_> = (d.theirs.worn.iter().flatten().flatten())
        .map(|i| Thing::new(*i))
        .collect();
    for i in 0..WORN {
        let r = cell(size, Cell::Worn(i));
        o.cell(r, worn.get(i).is_some() && over(Cell::Worn(i)));
        if let Some(t) = worn.get(i) {
            thing(o, r, t, 1.);
        }
    }
    let y = cell(size, Cell::Rule(0)).y;
    let heading = match d.terms {
        Some(_) => "Rules of the duel: click to change",
        None => "Rules and what they wear show once it is a duel",
    };
    o.text(x[1], y - 7., heading, SMALL, MUTED);
    if let Some(rules) = d.terms {
        for i in 0..4 {
            let r = cell(size, Cell::Rule(i));
            o.cell(r, over(Cell::Rule(i)));
            o.mid(r.x + r.w * 0.5, r.y + 21., &rule(rules, i), SMALL, CREAM);
        }
    }

    let y = table(b);
    o.rule(x[0], y - 26., b.w - 32.);
    let state = |agreed| {
        if agreed {
            ("agrees", GOOD)
        } else {
            ("", MUTED)
        }
    };
    for (x, who, side) in [(x[0], "You", &d.mine), (x[1], name, &d.theirs)] {
        let verb = if who == "You" { "put up" } else { "puts up" };
        let end = o.text(x, y - 8., &format!("{who} {verb}"), SMALL, MUTED);
        let (word, tone) = state(side.agreed);
        let word = if who == "You" && side.agreed {
            "agreed"
        } else {
            word
        };
        o.text(end + 10., y - 8., word, SMALL, tone);
    }
    for i in 0..ACROSS {
        for (at, side) in [(Cell::Mine(i), &d.mine), (Cell::Theirs(i), &d.theirs)] {
            let r = cell(size, at);
            o.cell(r, side.offer.get(i).is_some() && over(at));
            if let Some((_, t)) = side.offer.get(i) {
                thing(o, r, t, 1.);
            }
        }
    }
    // Seven places show; the rest is still said.
    for (x, side) in [(x[0], &d.mine), (x[1], &d.theirs)] {
        if side.offer.len() > ACROSS {
            let more = format!("and {} more", side.offer.len() - ACROSS);
            o.right(x + SIDE - 4., y - 8., &more, SMALL, BRASS);
        }
    }

    let y = y + CELL + 14.;
    let about = match window.over {
        Some(Cell::Pack(i)) => f.gear.pack.get(i).cloned(),
        Some(Cell::Worn(i)) => worn.get(i).cloned(),
        Some(Cell::Mine(i)) => d.mine.offer.get(i).map(|t| t.1.clone()),
        Some(Cell::Theirs(i)) => d.theirs.offer.get(i).map(|t| t.1.clone()),
        _ => None,
    };
    if let Some(t) = about {
        o.text(x[0], y, t.info().name, SMALL, CREAM);
        let way = match window.over {
            Some(Cell::Pack(_)) => "Left click: put it up    Right click: one less",
            Some(Cell::Mine(_)) => "Click: take it back",
            _ => "",
        };
        o.right(b.x + b.w - 16., y, way, SMALL, MUTED);
        let note = contents(item_note(&f.gear, t.item), &t);
        let text: Vec<_> = note.lines.into_iter().map(|l| l.0).collect();
        let lines = Page::lines(b.w - 270., &text.join("  "), SMALL);
        for (i, line) in lines.iter().take(3).enumerate() {
            o.text(x[0], y + 19. + 16. * i as f32, line, SMALL, MUTED);
        }
    } else {
        let hint = "The winner gets both sides. The loser loses only this, and nobody dies.";
        o.text(x[0], y, hint, SMALL, MUTED);
        let wants: Vec<_> = (d.theirs.wants.iter())
            .map(|(item, n)| format!("{n} x {}", ITEMS[usize::from(*item)].name))
            .collect();
        let quiet = ["", "Trade updated", "Trade invitation", "Trade completed"];
        let (said, tone) = if !wants.is_empty() {
            (
                format!("{name} asks you to put up {}", wants.join(", ")),
                BRASS,
            )
        } else if quiet.contains(&f.trade.note.as_str()) {
            (String::new(), MUTED)
        } else {
            (f.trade.note.clone(), BAD)
        };
        o.text(x[0], y + 19., &said, SMALL, tone);
        let key = p.keys.name(Act::Use).unwrap_or_else(|| "Esc".into());
        let close = format!("{key} or Esc: close and call it off");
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
