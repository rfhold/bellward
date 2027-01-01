//! The start screen and the small panel over a fight that is over or stands still.
use super::page::*;
use crate::{
    grounds::Session,
    keys::Act,
    launcher::{Deed, LINE as SHOWN, Launcher, Result},
};
use bellward_effects::bots::fights::Kind;
use bevy::math::Vec2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spot {
    Kind(usize),
    /// A row of the choice, and the cell in it.
    Cell(usize, usize),
    Start,
    Island,
    Quit,
    /// Back to the fight that waits.
    Return,
    Deed(Deed),
}
const WIDTH: f32 = 572.;
const EDGE: f32 = 16.;
/// Where the picture behind the screen is free.
pub const RIGHT: f32 = 16. + WIDTH;
/// The names of the rows stand in front of the cells.
const LABEL: f32 = 104.;
const CELL: f32 = 24.;
const GAP: f32 = 3.;
const ROW: f32 = 9.;
const TAB: Type = Type(15., false);
const BIG: Type = Type(17., false);
const HEAD: f32 = 46.;
const FOOT: f32 = 118.;

/// The cells from the top of the rows, and how high all of them are.
fn cells(l: &Launcher) -> (Vec<(Spot, Rect)>, f32) {
    let mut all = vec![];
    let mut y = 0.;
    for (row, r) in l.rows().iter().enumerate() {
        let mut x = EDGE + LABEL;
        for (i, name) in r.cells.iter().enumerate() {
            let w = (Page::width(name, SMALL) + 16.).max(36.).ceil();
            if x + w > WIDTH - EDGE {
                (x, y) = (EDGE + LABEL, y + CELL + GAP);
            }
            all.push((Spot::Cell(row, i), Rect::new(x, y, w, CELL)));
            x += w + GAP;
        }
        y += CELL + ROW;
    }
    (all, y)
}
const ABOUT: f32 = 78.;
fn screen(size: Vec2, high: f32) -> Rect {
    let h = HEAD + ABOUT + high + FOOT;
    Rect::new(16., ((size.y - h) * 0.5).round().max(4.), WIDTH, h)
}
fn panel(l: &Launcher, paused: bool, size: Vec2) -> Option<Rect> {
    let n = l.deeds(paused).len();
    let h = 74. + n as f32 * 35.;
    let (x, y) = ((size.x - 300.) * 0.5, size.y * 0.24);
    (n > 0).then_some(Rect::new(x.round(), y.round(), 300., h))
}
/// Everything that can be clicked.
pub fn spots(l: &Launcher, paused: bool, size: Vec2) -> Vec<(Spot, Rect)> {
    if let Some(b) = panel(l, paused, size) {
        let cell = |(i, d): (usize, &Deed)| {
            let y = b.y + 64. + i as f32 * 35.;
            (
                Spot::Deed(*d),
                Rect::new(b.x + EDGE, y, b.w - 2. * EDGE, 32.),
            )
        };
        return l.deeds(paused).iter().enumerate().map(cell).collect();
    }
    if !l.open {
        return vec![];
    }
    let (mut all, high) = cells(l);
    let b = screen(size, high);
    for (_, r) in &mut all {
        (r.x, r.y) = (r.x + b.x, r.y + b.y + HEAD + ABOUT);
    }
    let w = (WIDTH - 2. * EDGE + GAP) / 5.;
    all.extend((0..5).map(|i| {
        let x = b.x + EDGE + i as f32 * w;
        (Spot::Kind(i), Rect::new(x, b.y + HEAD, w - GAP, 32.))
    }));
    let y = b.y + b.h - 64.;
    all.push((Spot::Start, Rect::new(b.x + EDGE, y, 168., 34.)));
    let mut x = b.x + b.w - EDGE;
    let mut right = |spot, w: f32| {
        x -= w;
        all.push((spot, Rect::new(x, y, w, 34.)));
        x -= 6.;
    };
    right(Spot::Quit, 64.);
    if l.island.is_some() {
        right(Spot::Island, 118.);
    }
    if l.waits() {
        right(Spot::Return, 132.);
    }
    all
}
fn button(o: &mut Page, r: Rect, s: &str, t: Type, marks: [bool; 2]) {
    let [over, chosen] = marks;
    o.cell(r, over);
    if chosen {
        o.chosen(r);
    }
    let tone = if over || chosen { CREAM } else { MUTED };
    o.mid(r.x + r.w * 0.5, r.y + r.h * 0.5 + t.0 * 0.35, s, t, tone);
}

/// The screen. `false`: somebody plays.
pub fn screen_of(o: &mut Page, p: &Session) -> bool {
    let Some(l) = p.launcher.as_ref().filter(|l| l.open) else {
        return false;
    };
    let b = screen(Vec2::new(o.w, o.h), cells(l).1);
    o.sheet(b);
    o.text(b.x + EDGE, b.y + 30., "Bellward", Type(22., false), CREAM);
    let kind = Kind::ALL[l.kind];
    o.text(b.x + EDGE, b.y + HEAD + 54., kind.about(), SMALL, MUTED);
    let rows = l.rows();
    let all = spots(l, false, Vec2::new(o.w, o.h));
    for &(spot, r) in &all {
        let over = l.over == Some(spot);
        match spot {
            Spot::Kind(i) => {
                button(o, r, Kind::ALL[i].name(), TAB, [over, i == l.kind]);
                if l.row == 0 && i == l.kind {
                    o.fill(Rect::new(r.x, r.y + r.h + 3., r.w, 2.), 0., BRASS, 1.);
                }
            }
            Spot::Cell(row, i) => {
                let all = &rows[row];
                let keys = l.row == row + 1;
                if i == 0 {
                    let tone = if keys { CREAM } else { MUTED };
                    o.text(b.x + EDGE, r.y + 16.5, all.label, SMALL, tone);
                    if keys {
                        o.fill(Rect::new(b.x + 6., r.y + 3., 2., r.h - 6.), 0., BRASS, 1.);
                    }
                }
                let chosen = all.chosen == Some(i);
                button(o, r, &all.cells[i], SMALL, [over, chosen]);
                if all.chosen.is_none() {
                    // A seat is always somebody, and the keys are on one of them.
                    let middle = (r.x + r.w * 0.5, r.y + r.h * 0.5 + SMALL.0 * 0.35);
                    o.mid(middle.0, middle.1, &all.cells[i], SMALL, CREAM);
                    if keys && l.seat == i {
                        o.edge(r, 0., 1., MUTED, 1.);
                    }
                }
            }
            Spot::Start => button(o, r, "Start", BIG, [over, true]),
            Spot::Island => button(o, r, "Whole island", TAB, [over, false]),
            Spot::Quit => button(o, r, "Quit", TAB, [over, false]),
            Spot::Return => button(o, r, "Back to the fight", TAB, [over, false]),
            Spot::Deed(_) => {}
        }
    }
    let y = b.y + b.h - FOOT;
    o.rule(b.x + EDGE, y + 8., WIDTH - 2. * EDGE);
    let (setup, x) = (l.setup(), b.x + EDGE);
    match &l.trouble {
        Some(why) => {
            let why = format!("The island does not open: {why}");
            let line = Page::lines(WIDTH - 2. * EDGE, &why, SMALL).swap_remove(0);
            o.text(x, y + 35., &line, SMALL, BAD);
        }
        None => {
            let x = o.text(x, y + 35., &setup.title(), TAB, CREAM) + 10.;
            o.text(x, y + 35., setup.place(), TAB, MUTED);
        }
    }
    let seats = rows.iter().any(|r| r.chosen.is_none());
    let seats = if seats {
        "   Click a role to change it, or Space"
    } else {
        ""
    };
    let hint = format!("1 to 5: kind   Arrows: choose{seats}   Enter: start");
    o.text(b.x + EDGE, b.y + b.h - 11., &hint, TINY, MUTED);
    true
}
fn time(seconds: f32) -> String {
    let all = seconds as u32;
    match all / 60 {
        0 => format!("{all} seconds"),
        m => format!("{m}:{:02} minutes", all % 60),
    }
}
/// Over a fight: the line at the start, and the panel when it is over or stands still.
pub fn over_fight(o: &mut Page, p: &Session) {
    let Some(l) = p.launcher.as_ref().filter(|l| !l.open) else {
        return;
    };
    if let Some((title, place, age)) = l.line().filter(|_| !p.paused && l.end().is_none()) {
        let first = o.dots.len();
        let w = Page::width(&title, BIG).max(Page::width(place, SMALL)) + 36.;
        // To the left, where it hides nobody.
        let r = Rect::new(16., 16., w.round(), 52.);
        let middle = r.x + r.w * 0.5;
        o.panel(r);
        o.mid(middle, r.y + 24., &title, BIG, CREAM);
        o.mid(middle, r.y + 42., place, SMALL, MUTED);
        o.fade(first, (SHOWN - age).clamp(0., 0.6) / 0.6);
    }
    let Some(b) = panel(l, p.paused, Vec2::new(o.w, o.h)) else {
        return;
    };
    o.sheet(b);
    let (head, tone, line) = match l.end() {
        Some((Result::Won, s)) => ("Won", GOOD, format!("after {}", time(s))),
        Some((Result::Lost, s)) => ("Lost", BAD, format!("after {}", time(s))),
        Some((Result::Draw, s)) => ("Draw", CREAM, format!("Nobody stands after {}", time(s))),
        None => (
            "Paused",
            CREAM,
            format!("{}, {}", l.setup().title(), l.setup().place()),
        ),
    };
    o.mid(b.x + b.w * 0.5, b.y + 28., head, Type(20., false), tone);
    o.mid(
        b.x + b.w * 0.5,
        b.y + 48.,
        &line,
        Page::fit(&line, b.w - 20.),
        MUTED,
    );
    for (i, (spot, r)) in spots(l, p.paused, Vec2::new(o.w, o.h))
        .into_iter()
        .enumerate()
    {
        let Spot::Deed(deed) = spot else { continue };
        let (name, key) = match deed {
            Deed::On => ("Go on", Some("Esc".into())),
            Deed::Again => ("Again", p.keys.name(Act::Again)),
            Deed::Change => ("Change the fight", None),
            Deed::Back => {
                let key = l.end().map(|_| "Esc".to_string());
                ("Back to the launcher", key)
            }
        };
        button(o, r, name, TAB, [l.over == Some(spot), i == l.deed]);
        if let Some(key) = key.filter(|k| Page::key_width(k) < 50.) {
            o.key(
                r.x + r.w - Page::key_width(&key) - 8.,
                r.y + r.h * 0.5,
                &key,
            );
        }
    }
}
