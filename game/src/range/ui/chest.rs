//! The window of a chest: the pack on the left, the chest on the right. A click moves a stack to
//! the other side, the other button one piece of it.
use super::{
    atlas::Icon,
    page::*,
    panel::{contents, item_note, thing},
};
use crate::{grounds::Session, keys::Act};
use bellward_effects::{
    Range,
    sim::{
        Snapshot,
        items::{PACK_SLOTS, Thing},
        trade::{Command, Op, at_chest},
    },
};
use bevy::math::Vec2;

const CELL: f32 = 46.;
const ACROSS: usize = 7;
const SIDE: f32 = CELL * ACROSS as f32;
const GAP: f32 = 34.;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cell {
    Pack(usize),
    Chest(usize),
}

#[derive(Default)]
pub struct Window {
    over: Option<Cell>,
}

fn frame(size: Vec2) -> Rect {
    let (w, h) = (SIDE * 2. + GAP + 32., CELL * 4. + 158.);
    Rect::new(
        ((size.x - w) * 0.5).round(),
        ((size.y - h) * 0.42).round(),
        w,
        h,
    )
}
pub fn cell(size: Vec2, at: Cell) -> Rect {
    let b = frame(size);
    let (side, i) = match at {
        Cell::Pack(i) => (0., i),
        Cell::Chest(i) => (SIDE + GAP, i),
    };
    let x = b.x + 16. + side + CELL * (i % ACROSS) as f32;
    let y = b.y + 66. + CELL * (i / ACROSS) as f32;
    Rect::new(x, y, CELL - 4., CELL - 4.)
}
fn held(s: &Snapshot, at: Cell) -> Option<&Thing> {
    let f = s.controlled();
    match at {
        Cell::Pack(i) => f.gear.pack.get(i),
        Cell::Chest(i) => f.trade.chest.get(i),
    }
}
/// Whoever walks away or falls has no chest open.
pub fn open(s: &Snapshot) -> bool {
    let me = &s.actors[s.you()];
    me.hp > 0. && s.local == s.you() && at_chest(me.at, me.lift)
}

impl Window {
    pub fn point(&mut self, size: Vec2, at: Vec2) {
        let all = (0..PACK_SLOTS).flat_map(|i| [Cell::Pack(i), Cell::Chest(i)]);
        self.over = all.into_iter().find(|c| cell(size, *c).holds(at));
    }
    /// What a click asks for. `one` moves a single piece.
    pub fn click(&self, s: &Snapshot, one: bool) -> Option<Command> {
        let over = self.over?;
        let count = held(s, over)?.count;
        let count = if one { 1 } else { count };
        let op = match over {
            Cell::Pack(slot) => Op::Deposit { slot, count },
            Cell::Chest(slot) => Op::Withdraw { slot, count },
        };
        let revision = s.controlled().trade.revision;
        Some(Command { revision, op })
    }
}

pub fn paint(o: &mut Page, p: &Session, g: &Range) {
    let Some(window) = &p.store else { return };
    let s = g.server.snapshot();
    if !open(s) {
        return;
    }
    let f = s.controlled();
    let size = Vec2::new(o.w, o.h);
    let b = frame(size);
    o.sheet(b);
    let x = [b.x + 16., b.x + 16. + SIDE + GAP];
    o.icon(
        Icon::named("bag"),
        Vec2::new(x[0] + 9., b.y + 24.),
        18.,
        0.9,
    );
    o.text(x[0] + 24., b.y + 29., "Your pack", SMALL, CREAM);
    o.text(x[1], b.y + 29., "Your chest", SMALL, BRASS);
    o.text(
        x[1],
        b.y + 50.,
        "Every chest opens on the same things.",
        SMALL,
        MUTED,
    );
    let places = [f.gear.pack.len(), f.trade.chest.len()];
    for (x, n) in x.into_iter().zip(places) {
        let used = format!("{n} of {PACK_SLOTS}");
        o.right(x + SIDE - 4., b.y + 29., &used, SMALL, MUTED);
    }
    for i in 0..PACK_SLOTS {
        for at in [Cell::Pack(i), Cell::Chest(i)] {
            let r = cell(size, at);
            let there = held(s, at);
            o.cell(r, there.is_some() && window.over == Some(at));
            if let Some(t) = there {
                thing(o, r, t, 1.);
            }
        }
    }
    let y = b.y + 66. + CELL * 4. + 8.;
    o.rule(x[0], y, b.w - 32.);
    let over = window.over.and_then(|at| held(s, at).map(|t| (at, t)));
    if let Some((at, t)) = over {
        let end = o.text(x[0], y + 20., t.info().name, SMALL, CREAM);
        if t.count > 1 {
            o.text(end + 6., y + 20., &format!("x {}", t.count), SMALL, MUTED);
        }
        let note = contents(item_note(&f.gear, t.item), t);
        let text: Vec<_> = note.lines.into_iter().map(|l| l.0).collect();
        let lines = Page::lines(b.w - 32., &text.join("  "), SMALL);
        for (i, line) in lines.iter().take(2).enumerate() {
            o.text(x[0], y + 38. + 16. * i as f32, line, SMALL, MUTED);
        }
        let way = match at {
            Cell::Pack(_) => "Left click: put it in    Right click: put one in",
            Cell::Chest(_) => "Left click: take it    Right click: take one",
        };
        o.right(b.x + b.w - 16., y + 20., way, SMALL, BRASS);
    } else {
        o.text(
            x[0],
            y + 20.,
            "Click something to move it to the other side.",
            SMALL,
            MUTED,
        );
    }
    let key = p.keys.name(Act::Use).unwrap_or_else(|| "Esc".into());
    o.right(
        b.x + b.w - 16.,
        y + 74.,
        &format!("{key} or Esc: close"),
        SMALL,
        MUTED,
    );
    // Only what went wrong is worth a word: what moved is seen.
    if !matches!(f.trade.note.as_str(), "" | "Transferred") {
        o.text(x[0], y + 74., &f.trade.note, SMALL, BAD);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bellward_effects::sim::{Server, items, trade::CHESTS};

    #[test]
    fn a_click_moves_a_stack_and_the_other_button_one_piece() {
        let mut server = Server::sandbox(35);
        let (actors, play) = server.stage();
        actors[0].at = CHESTS[0] + Vec2::Y * 1.5;
        let coins = Thing {
            count: 8,
            ..Thing::new(items::index("Z49").unwrap())
        };
        play.fighters[0].gear.pack = vec![coins.clone()];
        play.fighters[0].trade.chest = vec![coins.clone(), coins];
        let s = server.snapshot();
        assert!(open(s));
        let size = Page::size(1.6);
        let mut w = Window::default();
        let ask = |w: &mut Window, at, one| {
            w.point(size, cell(size, at).middle());
            assert_eq!(w.over, Some(at));
            w.click(s, one).map(|c| c.op)
        };
        let all = Op::Deposit { slot: 0, count: 8 };
        assert_eq!(ask(&mut w, Cell::Pack(0), false), Some(all));
        let one = Op::Withdraw { slot: 1, count: 1 };
        assert_eq!(ask(&mut w, Cell::Chest(1), true), Some(one));
        assert_eq!(ask(&mut w, Cell::Chest(2), false), None);
        w.point(size, Vec2::ZERO);
        assert!(w.over.is_none() && w.click(s, false).is_none());
        server.stage().0[0].at += Vec2::splat(10.);
        assert!(!open(server.snapshot()));
    }
    #[test]
    fn the_window_fits_the_page() {
        for ratio in [1.25, 1.6, 2.4] {
            let size = Page::size(ratio);
            let b = frame(size);
            assert!(b.x >= 0. && b.y >= 0. && b.x + b.w <= size.x && b.y + b.h <= size.y);
            let last = cell(size, Cell::Chest(PACK_SLOTS - 1));
            assert!(last.x + last.w <= b.x + b.w - 12.);
        }
    }
}
