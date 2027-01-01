//! Meshes for walls: straight runs, the pieces where runs meet, and gables.
//!
//! Along a run, x goes from its first point to its last, y up, and z out of the building.
use super::{
    COURSE,
    material::*,
    plan::{Hole, Light, way},
    shape::*,
    yard::chance,
};
use glam::{Vec2, Vec3, vec2, vec3};
use std::f32::consts::FRAC_PI_4;

/// Courses `low..high` of one material.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Band {
    pub material: u8,
    pub low: u8,
    pub high: u8,
}
impl Band {
    pub fn of(&self) -> &'static Material {
        &MATERIALS[usize::from(self.material)]
    }
}
/// What marks the place where one material stands on another.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Sill {
    None,
    /// A timber beam, wherever wood is on either side.
    Beam,
    /// A flat course of this stone.
    Ledge(u8),
}
/// The rule for `above` on `below`. It looks at families only.
pub fn sill(above: u8, below: Option<u8>) -> Sill {
    let of = |m: u8| &MATERIALS[usize::from(m)];
    match below {
        Some(b) if b == above => Sill::None,
        Some(b) => match (of(above).family, of(b).family) {
            (Family::Framed, _) | (_, Family::Framed) => Sill::Beam,
            (Family::Hard, _) => Sill::Ledge(above),
            (_, Family::Hard) => Sill::Ledge(b),
            _ => Sill::None,
        },
        None if of(above).family == Family::Framed => Sill::Beam,
        None => Sill::None,
    }
}
impl Sill {
    /// Color, and how far it stands out from the thicker wall.
    fn look(self) -> Option<(Vec3, f32)> {
        match self {
            Sill::None => None,
            Sill::Beam => Some((tone(DARK), 0.09)),
            Sill::Ledge(m) => Some((tone(MATERIALS[usize::from(m)].color) * 1.06, 0.06)),
        }
    }
}
const SILL: f32 = 0.24;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Run {
    pub bands: Vec<Band>,
    /// What the run stands on.
    pub sill: Sill,
    /// In centimetres.
    pub length: i32,
    /// Place along the run in centimetres.
    pub holes: Vec<(i32, Hole)>,
    /// Gaps in the top course.
    pub crenels: bool,
    /// Only this many courses are left standing.
    pub cut: Option<u8>,
    /// Of a broken wall: the courses left at both ends of every stretch of equal length.
    pub worn: Vec<u8>,
    pub seed: u8,
}

/// How far lapped boards stand out at their lower edge.
const LAP: f32 = 0.05;
/// Lays one course, `low` to `high`, between a and b.
struct Course<'a> {
    of: &'a Material,
    number: u8,
    a: f32,
    b: f32,
    low: f32,
    high: f32,
    /// The top of the wall, or of what is left of it.
    last: bool,
    /// Whether the course below and the one above fill the same stretch.
    joined: (bool, bool),
    /// A convex outline in x and y that the course must stay in.
    within: Option<&'a [Vec2]>,
}
impl Course<'_> {
    fn piece(
        &self,
        m: &mut Mason,
        (x0, x1): (f32, f32),
        (y0, y1): (f32, f32),
        proud: f32,
        uneven: f32,
    ) {
        let mut outline = rectangle(vec2(x0, y0), vec2(x1, y1));
        if let Some(within) = self.within {
            outline = within_of(outline, within);
        }
        let half = self.of.thick / 2. + proud;
        let color = m.tint(tone(self.of.color), self.of.tone);
        // What is between the parts fills the joints, so sides in there are left out.
        let hidden = |p: Vec2, q: Vec2| {
            let both = |a: f32, b: f32, at: f32| (a - at).abs() < 1e-4 && (b - at).abs() < 1e-4;
            (x0 > self.a && both(p.x, q.x, x0))
                || (x1 < self.b && both(p.x, q.x, x1))
                || (self.joined.0 && both(p.y, q.y, y0))
                || (self.joined.1 && both(p.y, q.y, y1))
        };
        match self.of.lay {
            Lay::Blocks(..) => {
                let cut = match uneven {
                    u if u > 0.02 => 0.085,
                    0. => 0.075,
                    _ => 0.055,
                };
                m.boss_in(&outline, (-half, half), color, cut, &hidden);
            }
            Lay::Beams(..) => m.boss_in(&outline, (-half, half), color, 0.045, &hidden),
            Lay::Boards(..) => {
                // Lapped: the lower edge of each board stands out over the one below.
                let ring = |side: f32| -> Vec<Vec3> {
                    let out = |p: &Vec2| half + LAP * ((y1 - p.y) / (y1 - y0)).clamp(0., 1.);
                    outline.iter().map(|p| p.extend(side * out(p))).collect()
                };
                m.solid(&ring(-1.), &ring(1.), color, 0.);
                // The shade under the lap of the next board.
                let shade = clip(&outline, Vec2::NEG_Y, 0.055 - y1);
                if shade.len() > 2 {
                    let out = half + 0.055 / (y1 - y0) * LAP + 0.004;
                    m.panel(&shade, (-out, out), color * 0.5, 0.);
                }
            }
            _ => m.panel(&outline, (-half, half), color, uneven),
        }
    }
    fn lay(&self, m: &mut Mason) {
        // Bricks lie in lime that shows.
        let joint = if matches!(self.of.lay, Lay::Bricks(..)) {
            0.016
        } else {
            0.008
        };
        let &Course {
            of,
            number,
            a,
            b,
            low,
            high,
            last,
            ..
        } = self;
        let row = |m: &mut Mason,
                   (y0, y1): (f32, f32),
                   (short, long): (f32, f32),
                   odd: bool,
                   proud: f32,
                   uneven: f32| {
            let mut x = if odd { a - short * 0.5 } else { a };
            while x < b - 0.02 {
                let mut end = x + m.random(short, long);
                if b - end < short * 0.45 {
                    end = b;
                }
                let proud = m.random(0., proud);
                let start = x.max(a);
                // Parts at the ends run into the corner without a joint.
                let left = if start == a { 0. } else { joint };
                let right = if end == b { 0. } else { joint };
                self.piece(
                    m,
                    (start + left, end - right),
                    (y0 + joint * 0.6, y1 - if last { 0. } else { joint * 0.6 }),
                    proud,
                    uneven,
                );
                x = end;
            }
        };
        match of.lay {
            Lay::Blocks(short, long, uneven) => {
                let proud = if uneven > 0. { 0.03 } else { 0.01 };
                // Now and then a course of long stones, so that the eye finds rest.
                let calm = uneven > 0. && m.random(0., 1.) < 0.35;
                let size = if calm { 1.35 } else { 1. };
                row(
                    m,
                    (low, high),
                    (short * size, long * size),
                    number % 2 == 1,
                    proud,
                    uneven,
                );
            }
            Lay::Bricks(rows, short, long) | Lay::Boards(rows, short, long) => {
                let h = COURSE / f32::from(rows);
                for r in 0..rows {
                    let y = low + h * f32::from(r);
                    if y < high - 0.02 {
                        row(
                            m,
                            (y, (y + h).min(high)),
                            (short, long),
                            r % 2 == 1,
                            0.012,
                            0.,
                        );
                    }
                }
            }
            Lay::Beams(short, long) => {
                row(m, (low, high), (short, long), number % 2 == 1, 0.03, 0.)
            }
            Lay::Mass { lifts } => {
                // Lifts differ in tone alone: ledges would catch the light as thin lines.
                let proud = if lifts { m.random(-0.002, 0.002) } else { 0. };
                self.piece(m, (a, b), (low, high), proud, 0.);
                // Pebbles in every second joint.
                if lifts && m.random(0., 1.) < 0.6 {
                    let mut x = a + m.random(0.15, 2.);
                    while x < b - 0.3 {
                        let (wide, tall) = (m.random(0.10, 0.22), m.random(0.07, 0.11));
                        let inside = self.within.is_none_or(|w| {
                            across(w, low + 0.2).is_some_and(|s| s.0 + 0.1 < x && x + wide < s.1)
                        });
                        if inside {
                            let out = of.thick / 2. + 0.025;
                            let low = vec2(x, low + m.random(-0.03, 0.03));
                            let shape = [
                                low + vec2(0.03, 0.),
                                low + vec2(wide - 0.03, 0.),
                                low + vec2(wide, tall * 0.5),
                                low + vec2(wide - 0.04, tall),
                                low + vec2(0.04, tall),
                                low + vec2(0., tall * 0.5),
                            ];
                            let color = m.tint(tone(0x86755f), 0.10);
                            m.panel(&shape, (-out, out), color, 0.);
                        }
                        // In small groups.
                        x += wide
                            + if m.random(0., 1.) < 0.6 {
                                m.random(0.02, 0.12)
                            } else {
                                m.random(0.8, 2.6)
                            };
                    }
                }
            }
            Lay::Rounds => {
                let y = low + COURSE / 2.;
                let (mut a, mut b) = (a, b);
                if let Some(within) = self.within {
                    let Some(span) = across(within, y + 0.3) else {
                        return;
                    };
                    (a, b) = (a.max(span.0), b.min(span.1));
                }
                if b - a > 0.1 && high - low > 0.3 {
                    let color = m.tint(tone(of.color), of.tone);
                    let end = m.tint(tone(PALE), 0.06);
                    m.log(vec3(a, y, 0.), vec3(b, y, 0.), 0.27, color, end);
                    self.clay(m, (a, b), low);
                }
            }
            Lay::Uprights | Lay::Panels(_) | Lay::Panes => {}
        }
    }
    /// Clay in the joint under a log: dabs of uneven length and depth, now and then none.
    fn clay(&self, m: &mut Mason, (a, b): (f32, f32), y: f32) {
        let half = self.of.thick / 2.;
        let mut x = a;
        while x < b - 0.05 {
            let end = (x + m.random(0.35, 1.1)).min(b);
            let deep = half - m.random(0.082, 0.102);
            let color = m.tint(tone(CLAY), 0.12);
            if m.random(0., 1.) < 0.8 {
                for side in [-1., 1.] {
                    let z = side * deep;
                    let dab = [(x, -0.06), (end, -0.06), (end, 0.06), (x, 0.06)]
                        .map(|(x, by)| vec3(x, y + by, z));
                    m.face(&dab, vec3((x + end) / 2., y, 0.), color, 0.);
                }
            }
            x = end;
        }
    }
}
/// Where a level line crosses a convex outline.
fn across(outline: &[Vec2], y: f32) -> Option<(f32, f32)> {
    let mut out: Option<(f32, f32)> = None;
    for (i, a) in outline.iter().enumerate() {
        let b = outline[(i + 1) % outline.len()];
        if (a.y > y) != (b.y > y) {
            let x = a.x + (b.x - a.x) * (y - a.y) / (b.y - a.y);
            out = Some(out.map_or((x, x), |(l, r)| (l.min(x), r.max(x))));
        }
    }
    out
}
/// Both outlines at once. `within` is convex.
fn within_of(mut outline: Vec<Vec2>, within: &[Vec2]) -> Vec<Vec2> {
    let middle = within.iter().sum::<Vec2>() / within.len() as f32;
    for (i, a) in within.iter().enumerate() {
        let b = within[(i + 1) % within.len()];
        let mut normal = (b - a).perp();
        if normal.dot(middle - a) > 0. {
            normal = -normal;
        }
        outline = clip(
            &outline,
            normal.normalize_or_zero(),
            normal.normalize_or_zero().dot(*a),
        );
    }
    outline
}
/// Fills an outline or a stretch of wall with one band of material.
fn lay(
    m: &mut Mason,
    band: Band,
    length: f32,
    top: f32,
    cuts: &dyn Fn(f32) -> Vec<(f32, f32)>,
    within: Option<&[Vec2]>,
) {
    let of = band.of();
    let base = f32::from(band.low) * COURSE;
    let end = (f32::from(band.high) * COURSE).min(top);
    if of.lay == Lay::Uprights {
        let n = (length / 0.5).round().max(1.);
        let w = length / n;
        for i in 0..n as usize {
            let x = (i as f32 + 0.5) * w;
            if let Some(within) = within {
                // Cut along the roof.
                let color = m.tint(tone(of.color), of.tone);
                let ring = round(vec2(x, 0.), w * 0.53);
                let foot: Vec<Vec3> = ring.iter().map(|p| vec3(p.x, base, p.y)).collect();
                let tops = ring.iter().map(|p| {
                    let y = height_at(within, p.x.clamp(0.02, length - 0.02)) - 0.03;
                    vec3(p.x, y.max(base + 0.01), p.y)
                });
                m.solid(&foot, &tops.collect::<Vec<_>>(), color, 0.);
                continue;
            }
            let high = end;
            // Openings cut the trunk into pieces.
            let mut from = base;
            let mut y = base;
            while from < high - 0.05 {
                let blocked = |y: f32| cuts(y + 0.25).iter().any(|c| c.0 < x && x < c.1);
                while y < high && !blocked(y) {
                    y += COURSE;
                }
                if y > from {
                    let color = m.tint(tone(of.color), of.tone);
                    trunk(m, vec2(x, 0.), w * 0.53, (from, y.min(high)), color);
                }
                while y < high && blocked(y) {
                    y += COURSE;
                }
                from = y;
            }
        }
        if within.is_none() {
            for y in [base + 0.35, f32::from(band.high) * COURSE - 0.4] {
                for (a, b) in spans(0., length, &cuts(y)) {
                    if y + 0.25 < top && end - base > 1.5 {
                        let color = m.tint(tone(DARK), 0.05);
                        let z = of.thick / 2.;
                        m.block(vec3(a, y, z - 0.06), vec3(b, y + 0.25, z + 0.1), color);
                        m.block(vec3(a, y, -z - 0.1), vec3(b, y + 0.25, 0.06 - z), color);
                    }
                }
            }
        }
        return;
    }
    if of.lay == Lay::Panes {
        glaze(m, of, (base, end), length, cuts);
        return;
    }
    let joints = matches!(
        of.lay,
        Lay::Blocks(..) | Lay::Bricks(..) | Lay::Beams(..) | Lay::Boards(..) | Lay::Rounds
    );
    let mut open: Vec<((f32, f32), f32)> = vec![];
    let close = |m: &mut Mason, (a, b): (f32, f32), from: f32, to: f32| {
        let mut outline = rectangle(vec2(a, from), vec2(b, to));
        if let Some(within) = within {
            outline = within_of(outline, within);
        }
        if joints {
            // What shows between the parts.
            let half = of.thick / 2.
                - match of.lay {
                    Lay::Bricks(..) => 0.012,
                    Lay::Rounds => 0.11,
                    _ => 0.03,
                };
            let outline = clip(&outline, Vec2::Y, end - 0.05);
            m.panel(
                &outline,
                (-half, half),
                match of.lay {
                    Lay::Bricks(..) => tone(MORTAR),
                    Lay::Rounds => tone(of.color) * 0.42,
                    _ if of.family == Family::Hard => tone(of.color) * 0.66,
                    _ => tone(of.color) * 0.55,
                },
                0.,
            );
        } else if let Lay::Panels(plaster) = of.lay {
            let half = of.thick / 2. - 0.05;
            let color = m.tint(tone(plaster), 0.02);
            m.panel(&outline, (-half, half), color, 0.);
        } else {
            let half = of.thick / 2.;
            let color = m.tint(tone(of.color), of.tone);
            m.panel(&outline, (-half, half), color, 0.);
        }
    };
    let plain = matches!(of.lay, Lay::Mass { lifts: false } | Lay::Panels(_));
    let whole = joints || plain;
    // Courses of rough stone differ in height, but not where an opening, an end or another material
    // needs the line.
    let shift = |k: u8| -> f32 {
        let y = f32::from(k) * COURSE;
        let rough = matches!(of.lay, Lay::Blocks(_, _, uneven) if uneven > 0.);
        let bound = k <= band.low || k >= band.high || y > end - 0.3;
        if !rough || bound || cuts(y - 0.25) != cuts(y + 0.25) {
            return 0.;
        }
        0.13 * (2. * chance(i32::from(k), (length * 100.) as i32, 57) - 1.)
    };
    // Two courses of rough stone often make one of large blocks.
    let double = |k: u8| {
        let y = f32::from(k) * COURSE;
        matches!(of.lay, Lay::Blocks(_, _, uneven) if uneven > 0.)
            && k + 2 <= band.high
            && y + 2. * COURSE < end + 0.01
            && cuts(y + 0.25) == cuts(y + 0.75)
            && chance(i32::from(k), (length * 100.) as i32, 91) < 0.5
    };
    let mut skip = false;
    for number in band.low..band.high {
        let low = f32::from(number) * COURSE;
        if low >= end - 0.01 {
            break;
        }
        let big = !skip && double(number);
        let rows = if big { 2 } else { 1 };
        let high = (low + f32::from(rows) * COURSE).min(end);
        let parts = spans(0., length, &cuts(low + 0.25));
        let last = high >= end - 0.01;
        if whole {
            open.retain(|&(span, from)| {
                let on = parts.contains(&span);
                if !on {
                    // Where the wall ends here, its parts hide what is between them.
                    close(m, span, from, if joints { low - 0.04 } else { low });
                }
                on
            });
            for &span in &parts {
                if !open.iter().any(|o| o.0 == span) {
                    open.push((span, low));
                }
            }
        }
        if skip {
            skip = false;
            continue;
        }
        skip = big;
        if !plain {
            let same = |y: f32, on: bool, span: (f32, f32)| {
                on && spans(0., length, &cuts(y)).contains(&span)
            };
            for (a, b) in parts {
                let joined = (
                    same(low - 0.25, number > band.low, (a, b)),
                    same(high + 0.25, !last, (a, b)),
                );
                Course {
                    of,
                    number,
                    a,
                    b,
                    low: low + shift(number),
                    high: if last {
                        high
                    } else {
                        high + shift(number + rows)
                    },
                    last,
                    joined,
                    within,
                }
                .lay(m);
            }
        }
    }
    for (span, from) in open {
        close(m, span, from, end);
    }
    if within.is_none() && matches!(of.lay, Lay::Blocks(_, _, uneven) if uneven > 0.02) {
        boulders(m, of, (band.low, band.high), length, top, cuts);
    }
    if let Lay::Panels(_) = of.lay {
        timbers(m, of, (base, end), length, cuts, within);
    }
}
/// A few stones as high as two courses, most of them at the foot.
fn boulders(
    m: &mut Mason,
    of: &Material,
    (first, last): (u8, u8),
    length: f32,
    top: f32,
    cuts: &dyn Fn(f32) -> Vec<(f32, f32)>,
) {
    let mut number = first;
    while number + 2 <= last {
        let low = f32::from(number) * COURSE;
        let foot = number == first;
        let mut x = m.random(0.1, 0.7);
        while x < length - 0.6 {
            let wide = m.random(0.75, 1.25);
            let (a, b) = (x, (x + wide).min(length - 0.02));
            let high = low + 2. * COURSE + m.random(-0.1, 0.);
            let free = [low + 0.25, low + 0.75]
                .iter()
                .all(|y| (cuts(*y).iter()).all(|c| c.1 + 0.08 < a || b < c.0 - 0.08));
            if free && b - a > 0.5 && high < top + 0.02 {
                let out = of.thick / 2. + m.random(0.05, 0.075);
                // Chipped more on one side than on the other.
                let chip = [0; 4].map(|_| m.random(0.04, 0.22));
                let chop = |c: f32| vec2(c * 1.5, c);
                let (s, t) = (vec2(a, low + 0.02), vec2(b, high));
                let shape = [
                    s + chop(chip[0]) * Vec2::X,
                    vec2(b - chop(chip[1]).x, s.y),
                    vec2(b, s.y + chip[1]),
                    vec2(b, high - chip[2]),
                    t - chop(chip[2]) * Vec2::X,
                    vec2(a + chop(chip[3]).x, high),
                    vec2(a, high - chip[3]),
                    s + chop(chip[0]) * Vec2::Y,
                ];
                let color = m.tint(tone(of.color) * 1.05, of.tone);
                m.boss(&shape, (-out, out), color, 0.10);
            }
            x += wide
                + if foot {
                    m.random(0.5, 1.7)
                } else {
                    m.random(4., 9.)
                };
        }
        number += 2;
    }
}
/// The posts, rails and braces of a timber frame.
fn timbers(
    m: &mut Mason,
    of: &Material,
    (base, end): (f32, f32),
    length: f32,
    cuts: &dyn Fn(f32) -> Vec<(f32, f32)>,
    within: Option<&[Vec2]>,
) {
    let half = of.thick / 2. + 0.03;
    let mut bar = |outline: Vec<Vec2>, half: f32| {
        let outline = within.map_or(outline.clone(), |w| within_of(outline, w));
        let color = m.tint(tone(of.color), of.tone);
        m.boss(&outline, (-half, half), color, 0.03);
    };
    let n = (length / 1.5).round().max(1.);
    let wide = length / n;
    for i in 1..n as usize {
        let x = i as f32 * wide;
        let mut from = base;
        let mut y = base;
        while y < end - 0.01 {
            if cuts(y + 0.25)
                .iter()
                .any(|c| c.0 - 0.22 < x && x < c.1 + 0.22)
            {
                if y > from {
                    bar(rectangle(vec2(x - 0.12, from), vec2(x + 0.12, y)), half);
                }
                from = y + COURSE;
            }
            y += COURSE;
        }
        if end > from + 0.05 {
            bar(rectangle(vec2(x - 0.12, from), vec2(x + 0.12, end)), half);
        }
    }
    for y in [base + 0.78, end - 0.23] {
        if y + 0.22 > end + 0.01 {
            continue;
        }
        for (a, b) in spans(0., length, &cuts(y + 0.05)) {
            bar(rectangle(vec2(a, y), vec2(b, y + 0.22)), half - 0.015);
        }
    }
    // The first and the last field lean on the corner posts.
    if within.is_none() && end - base > 2.4 && n >= 3. {
        for (x, to) in [(wide, 0.14), (length - wide, length - 0.14)] {
            let clash = (0..6).any(|k| {
                let holes = cuts(base + 0.5 * k as f32 + 0.25);
                holes.iter().any(|c| c.0 < x.max(to) && c.1 > x.min(to))
            });
            if !clash {
                let (a, b) = (vec2(x, base + 0.98), vec2(to, end - 0.16));
                let side = (b - a).perp().normalize() * 0.11;
                bar(vec![a - side, a + side, b + side, b - side], half - 0.03);
            }
        }
    }
}
/// Bars, with cool panes between them that a light inside warms here and there.
fn glaze(
    m: &mut Mason,
    of: &Material,
    (base, end): (f32, f32),
    length: f32,
    cuts: &dyn Fn(f32) -> Vec<(f32, f32)>,
) {
    let half = of.thick / 2.;
    let n = (length / 1.1).round().max(1.);
    let wide = length / n;
    let bar = |m: &mut Mason, low: Vec2, high: Vec2| {
        let color = m.tint(tone(of.color), of.tone);
        m.block(low.extend(-half), high.extend(half), color);
    };
    let free = |x: f32| {
        cuts(base + 0.6)
            .iter()
            .all(|c| x < c.0 - 0.1 || c.1 + 0.1 < x)
    };
    for i in 0..=n as usize {
        let x = i as f32 * wide;
        if free(x) {
            bar(m, vec2(x - 0.05, base), vec2(x + 0.05, end));
        }
    }
    if end - base < 1. {
        return;
    }
    let third = (end - base) / 3.;
    for y in [base + 0.02, base + third, base + 2. * third, end - 0.12] {
        for (a, b) in spans(0., length, &cuts(y)) {
            bar(m, vec2(a, y), vec2(b, y + 0.09));
        }
    }
    for i in 0..n as usize {
        for k in 0..3 {
            let low = vec2(i as f32 * wide + 0.03, base + third * k as f32 + 0.04);
            let high = low + vec2(wide - 0.06, third - 0.02);
            if !free(low.x) || !free(high.x) || !free((low.x + high.x) / 2.) {
                continue;
            }
            let ring = |z: f32| {
                rectangle(low, high.min(vec2(length, end)))
                    .into_iter()
                    .map(move |p| p.extend(z))
            };
            let luck = m.random(0., 1.);
            let (color, glow) = if luck < 0.22 {
                (tone(FIRE) * 0.8, DIM)
            } else {
                (tone(0x5d7688) * (0.72 + 0.5 * luck), 0.)
            };
            let (a, b): (Vec<Vec3>, Vec<Vec3>) = (ring(-0.012).collect(), ring(0.012).collect());
            m.solid(&a, &b, color, glow);
        }
    }
    for i in 0..n as usize {
        let x = (i as f32 + 0.28 + 0.2 * (i % 2) as f32) * wide;
        if !free(x + 0.2) {
            continue;
        }
        for (off, w) in [(0., 0.10), (0.2, 0.04)] {
            let low = vec2(x + off, base + 0.75 * third);
            let lean = vec2(0.34, 1.1 * third);
            let shape = [low, low + Vec2::X * w, low + lean + Vec2::X * w, low + lean];
            for z in [-0.024, 0.024] {
                let ring = |y: f32| shape.map(|p| p.extend(y)).to_vec();
                m.solid(&ring(z - 0.004), &ring(z + 0.004), tone(0xc8d6dc), 0.06);
            }
        }
    }
}
fn height_at(outline: &[Vec2], x: f32) -> f32 {
    let mut high = 0f32;
    for (i, a) in outline.iter().enumerate() {
        let b = outline[(i + 1) % outline.len()];
        if (a.x > x) != (b.x > x) {
            high = high.max(a.y + (b.y - a.y) * (x - a.x) / (b.x - a.x));
        }
    }
    high
}
fn round(at: Vec2, radius: f32) -> Vec<Vec2> {
    (0..8)
        .map(|i| at + Vec2::from_angle(std::f32::consts::TAU * (i as f32 + 0.5) / 8.) * radius)
        .collect()
}
fn trunk(m: &mut Mason, at: Vec2, radius: f32, (low, high): (f32, f32), color: Vec3) {
    m.column(&round(at, radius), (low, high), color, 0.);
}

/// Where bands of different material meet inside a wall, with the sill between them.
fn seams(bands: &[Band]) -> impl Iterator<Item = (f32, Sill)> {
    bands.windows(2).map(|w| {
        (
            f32::from(w[1].low) * COURSE,
            sill(w[1].material, Some(w[0].material)),
        )
    })
}
/// Two steps under the top of a wall: from, to, and how far they stand out. Low enough to stay
/// under a steep roof.
const CORNICE: [(f32, f32, f32); 2] = [(-0.36, -0.23, 0.07), (-0.23, -0.12, 0.15)];
/// The color of the moulding, if the uppermost material has one.
fn moulding(bands: &[Band]) -> Option<Vec3> {
    let of = bands.last()?.of();
    of.cornice
        .then(|| of.dress.map_or(tone(of.color) * 1.22, tone))
}
/// Half of a pointed arch, as shares of half its width and of its rise.
const CURVE: [(f32, f32); 4] = [(1., 0.), (0.87, 0.44), (0.56, 0.78), (0., 1.)];
impl Hole {
    /// Where the arch starts and how far it rises.
    fn arch(self) -> (f32, f32) {
        let (_, _, high) = self.size();
        let rise = if matches!(self, Hole::Lancet(_) | Hole::Hollow) {
            0.75
        } else {
            0.9
        };
        (high - rise, rise)
    }
    /// Half the width that is left out of the courses at this height.
    fn half(self, y: f32) -> f32 {
        let pointed = matches!(
            self,
            Hole::Arch | Hole::Lancet(_) | Hole::Tall(_) | Hole::Hollow
        );
        let narrow = pointed && y > self.size().2 - COURSE;
        self.size().0 * if narrow { 0.87 } else { 1. }
    }
}
impl Run {
    pub fn height(&self) -> f32 {
        f32::from(self.bands.last().map_or(0, |b| b.high)) * COURSE
    }
    fn thick(&self) -> f32 {
        self.bands.iter().map(|b| b.of().thick).fold(0., f32::max)
    }
    pub fn build(&self, m: &mut Mason) {
        m.reseed(u32::from(self.seed) + 11);
        let length = self.length as f32 / 100.;
        let top = self.cut.map_or(self.height(), |c| f32::from(c) * COURSE);
        let last = self.height() - COURSE;
        let cuts = |y: f32| -> Vec<(f32, f32)> {
            let mut out: Vec<_> = self
                .holes
                .iter()
                .map(|&(x, h)| (x as f32 / 100., h))
                .filter(|(_, h)| h.size().1 <= y && y < h.size().2)
                .map(|(x, h)| (x - h.half(y), x + h.half(y)))
                .collect();
            out.extend(self.gone(length, y));
            if self.crenels && y > last {
                let n = (length / 1.).round().max(1.);
                out.extend((0..n as usize).map(|i| {
                    let x = (i as f32 + 0.5) * length / n;
                    (x - 0.24, x + 0.24)
                }));
            }
            out
        };
        for &band in &self.bands {
            lay(m, band, length, top, &cuts, None);
        }
        let mut strip = |y: f32, sill: Sill| {
            let Some((color, out)) = sill.look() else {
                return;
            };
            if y + SILL > top {
                return;
            }
            let half = self.thick() / 2. + out;
            for (a, b) in spans(0., length, &cuts(y + 0.01)) {
                let color = m.tint(color, 0.04);
                m.block(vec3(a, y - 0.02, -half), vec3(b, y + SILL, half), color);
            }
        };
        strip(0., self.sill);
        for (y, sill) in seams(&self.bands) {
            strip(y, sill);
        }
        if self.crenels && self.cut.is_none() {
            // Each merlon wears a paler slab.
            let color = tone(self.bands[self.bands.len() - 1].of().color) * 1.16;
            let half = self.thick() / 2. + 0.06;
            for (a, b) in spans(0., length, &cuts(last + 0.1)) {
                let color = m.tint(color, 0.04);
                let (a, b) = ((a - 0.04).max(0.), (b + 0.04).min(length));
                m.block(vec3(a, top - 0.03, -half), vec3(b, top + 0.10, half), color);
            }
        }
        if let Some(color) = self.cornice() {
            for (low, high, out) in CORNICE {
                let half = self.thick() / 2. + out;
                let y = self.height();
                // Openings do not reach up here, but a wall that has come down does.
                if y <= top {
                    let color = m.tint(color, 0.03);
                    m.block(
                        vec3(0., y + low, -half),
                        vec3(length, y + high, half),
                        color,
                    );
                }
            }
        }
        for &(x, hole) in &self.holes {
            self.opening(m, x as f32 / 100., hole, top, true);
        }
        self.patches(m, length, top);
    }
    fn cornice(&self) -> Option<Vec3> {
        if self.crenels || !self.worn.is_empty() || self.height() < 2.9 {
            return None;
        }
        moulding(&self.bands)
    }
    /// What is left of a broken wall: stretches from one end to the other with their height.
    pub fn left(&self, length: f32) -> Vec<(f32, f32, f32)> {
        let parts = self.worn.len() / 2;
        if parts == 0 {
            return vec![];
        }
        let n = (length / 0.7).round().max(1.);
        (0..n as usize)
            .map(|i| {
                let at = (i as f32 + 0.5) / n * parts as f32;
                let k = (at as usize).min(parts - 1);
                let [a, b] = [2 * k, 2 * k + 1].map(|k| f32::from(self.worn[k]));
                let left = a + (b - a) * (at - k as f32);
                let luck = chance(i as i32, i32::from(self.seed), 77 + self.length);
                let left = if left > 5.9 {
                    left
                } else {
                    left + luck * 1.9 - 1.1
                };
                let end = |i: usize| length * i as f32 / n;
                (end(i), end(i + 1), left * COURSE)
            })
            .collect()
    }
    /// What has come down from a broken wall at this height.
    fn gone(&self, length: f32, y: f32) -> Vec<(f32, f32)> {
        (self.left(length).into_iter())
            .filter_map(|(a, b, top)| (y > top).then_some((a - 0.001, b + 0.001)))
            .collect()
    }
    /// Bricks that show through the coat, clear of openings.
    fn patches(&self, m: &mut Mason, length: f32, top: f32) {
        for band in &self.bands {
            let Some(brick) = band.of().patch else {
                continue;
            };
            let base = f32::from(band.low) * COURSE;
            for _ in 0..(length / 4. + 0.5) as usize {
                let x = m.random(0.4, (length - 1.4).max(0.5));
                let y = base + [0.05, 0.05, 1.6][m.random(0., 2.99) as usize];
                let clash = self.holes.iter().any(|&(at, hole)| {
                    let (w, low, high) = hole.size();
                    let at = at as f32 / 100.;
                    at - w - 1.2 < x && x < at + w + 0.35 && y < high + 0.2 && low < y + 0.9
                });
                if clash || y + 0.8 > top || length < 2.4 {
                    continue;
                }
                let z = band.of().thick / 2.;
                for i in 0..3 {
                    for k in 0..2 + i % 2 {
                        let p = vec3(
                            x + 0.45 * k as f32 - 0.2 * (i % 2) as f32,
                            y + 0.25 * i as f32,
                            z - 0.02,
                        );
                        let color = m.tint(tone(brick), 0.10);
                        m.block(p, p + vec3(0.42, 0.23, 0.045), color);
                    }
                }
            }
        }
    }
    /// Whether a shutter fits on this side of a window. Of two close windows the one on the right
    /// has it.
    fn room(&self, x: f32, side: f32) -> bool {
        let own = Hole::Window(Light::Any).size().0;
        let mut room = f32::MAX;
        for &(at, hole) in &self.holes {
            let gap = (at as f32 / 100. - x) * side;
            if gap > 0.01 {
                let window = side > 0. && matches!(hole, Hole::Window(_));
                room = room.min(gap - own - hole.size().0 - if window { 0.5 } else { 0. });
            }
        }
        let end = if side > 0. {
            self.length as f32 / 100. - x
        } else {
            x
        };
        room > 0.62 && end - own > 0.55
    }
    fn paint(&self, y: f32) -> Option<u32> {
        let mut all = self.bands.iter();
        all.find(|b| f32::from(b.high) * COURSE > y)?.of().paint
    }
    /// The timber round an opening, and what closes it. Every material uses the same one.
    fn opening(&self, m: &mut Mason, x: f32, hole: Hole, top: f32, bars: bool) {
        let (w, low, high) = hole.size();
        let half = self.thick() / 2.;
        let z = half + 0.06;
        let frame = |m: &mut Mason, a: f32, b: f32, c: f32, d: f32| {
            if b < top - 0.05 {
                let color = m.tint(tone(DARK), 0.05);
                m.block(
                    vec3(x + a, b, -z),
                    vec3(x + a + c, (b + d).min(top), z),
                    color,
                );
            }
        };
        match hole {
            Hole::Slit => {}
            Hole::Arch | Hole::Lancet(_) | Hole::Tall(_) | Hole::Hollow => {
                let stone = |m: &mut Mason| m.tint(tone(TRIM), 0.06);
                let deep = half + 0.05;
                let (spring, rise) = hole.arch();
                let mut y = low;
                while y < spring.min(top) - 0.05 {
                    let to = (y + 0.55).min(spring).min(top + 0.01);
                    let to = if spring - to < 0.2 {
                        spring.min(top + 0.01)
                    } else {
                        to
                    };
                    for x in [x - w - 0.1, x + w - 0.08] {
                        let color = stone(m);
                        m.block(vec3(x, y, -deep), vec3(x + 0.18, to - 0.012, deep), color);
                    }
                    y = to;
                }
                if low > 0. && top > low {
                    let color = stone(m);
                    let out = deep + 0.05;
                    m.block(
                        vec3(x - w - 0.14, low - 0.1, -out),
                        vec3(x + w + 0.14, low + 0.05, out),
                        color,
                    );
                }
                if top < high {
                    return;
                }
                let inner = CURVE.map(|(u, v)| vec2(u * (w - 0.08), v * rise));
                let outer = [
                    vec2(w + 0.1, 0.),
                    vec2(w + 0.14, 0.56 * rise),
                    vec2(0.62 * w + 0.17, rise),
                    // A tall one ends just under the ceiling.
                    vec2(
                        0.,
                        rise + if matches!(hole, Hole::Tall(_)) {
                            0.09
                        } else {
                            0.24
                        },
                    ),
                ];
                for side in [-1., 1.] {
                    let place = |p: Vec2| vec2(x + side * p.x, spring + p.y);
                    for i in 0..3 {
                        let shape = [inner[i], outer[i], outer[i + 1], inner[i + 1]];
                        let color = stone(m);
                        m.panel(&shape.map(place), (-deep, deep), color, 0.004);
                    }
                }
                let Some(light) = hole.light() else {
                    return;
                };
                let mut pane = vec![vec2(x - w, low), vec2(x + w, low)];
                pane.extend(inner.map(|p| vec2(x + p.x, spring + p.y)));
                pane.extend(inner[..3].iter().rev().map(|p| vec2(x - p.x, spring + p.y)));
                let ring = |z: f32| -> Vec<Vec3> { pane.iter().map(|p| p.extend(z)).collect() };
                let (color, glow) = pane_of(light);
                // A noble house has so many bars that they go without the edges nobody sees.
                let fine = self.bands.iter().any(|b| b.of().dress.is_some());
                let plate = |m: &mut Mason, a: &[Vec3], b: &[Vec3], color: Vec3, glow: f32| {
                    if fine {
                        let inside = (a[0] + b[0]) / 2.;
                        m.face(a, inside, color, glow);
                        m.face(b, inside, color, glow);
                    } else {
                        m.solid(a, b, color, glow);
                    }
                };
                plate(m, &ring(-0.03), &ring(0.03), color, glow);
                let lead = tone(DARK) * 0.8;
                let tall = vec3(x + 0.03, spring + rise - 0.05, 0.07);
                m.block(vec3(x - 0.03, low, -0.07), tall, lead);
                // Lozenges of lead.
                let ring = |a: Vec2, b: Vec2, z: f32| {
                    // Wider without edges, so that the bars look the same from the side.
                    let side = (b - a).perp().normalize() * if fine { 0.028 } else { 0.02 };
                    [a - side, b - side, b + side, a + side].map(|p| p.extend(z))
                };
                let step = 0.52;
                let rows = ((high - low) / step).ceil() as i32 + 2;
                for k in -2..rows {
                    for side in [-1., 1.] {
                        let foot = low + k as f32 * step;
                        let line = [
                            vec2(x - side * w, foot),
                            vec2(x + side * w, foot + 2. * step),
                        ];
                        // Only the part over the pane.
                        let mut span = (0f32, 1f32);
                        let middle = vec2(x, (low + high) / 2.);
                        for (i, a) in pane.iter().enumerate() {
                            let b = pane[(i + 1) % pane.len()];
                            let mut n = (b - *a).perp();
                            if n.dot(middle - *a) > 0. {
                                n = -n;
                            }
                            let (u, v) = (n.dot(line[0] - *a), n.dot(line[1] - *a));
                            if u > 0. && v > 0. {
                                span.1 = -1.;
                            } else if u > 0. {
                                span.0 = span.0.max(u / (u - v));
                            } else if v > 0. {
                                span.1 = span.1.min(u / (u - v));
                            }
                        }
                        if span.1 - span.0 > 0.05 {
                            let [a, b] = [span.0, span.1].map(|t| line[0].lerp(line[1], t));
                            let out = 0.045 + 0.004 * side;
                            plate(m, &ring(a, b, -out), &ring(a, b, out), lead, 0.);
                        }
                    }
                }
            }
            Hole::Window(light) => {
                frame(m, -w - 0.03, low, 0.17, high - low);
                frame(m, w - 0.14, low, 0.17, high - low);
                // Sill and lintel stand proud of the posts. In one plane with them they would leave a
                // hair of a gap, through which the lit pane shows as a row of dots.
                for (side, y, tall) in [(0.12, low - 0.05, 0.17), (0.14, high - 0.13, 0.21)] {
                    if y < top - 0.05 {
                        let color = m.tint(tone(DARK), 0.05);
                        let (a, z) = (w + side, z + 0.025);
                        let to = vec3(x + a, (y + tall).min(top), z);
                        m.block(vec3(x - a, y, -z), to, color);
                    }
                }
                if light == Light::Shut && top >= high {
                    let color = self.paint(low).map_or(tone(PLANK), tone);
                    for side in [-1., 1.] {
                        // Hung in the frame, a little open on one side.
                        let hinge = vec3(x + side * (w - 0.13), low + 0.12, half - 0.02);
                        let turn = if side > 0. { 0.10 } else { 0.02 };
                        shutter(
                            m,
                            hinge,
                            (-side, turn),
                            (w - 0.15, high - low - 0.27),
                            color,
                        );
                    }
                } else if let Some(paint) = self.paint(low)
                    && bars
                    && top >= high
                {
                    for (side, turn) in [(-1., -0.5), (1., 0.62)] {
                        if !self.room(x, side) {
                            continue;
                        }
                        let hinge = vec3(x + side * (w + 0.04), low + 0.03, z + 0.02);
                        shutter(
                            m,
                            hinge,
                            (side, turn),
                            (0.44, high - low - 0.08),
                            tone(paint),
                        );
                    }
                }
                if top > low + 0.2 {
                    // Ends behind the crossbar: what is above it, the lintel hides.
                    let end = (high - 0.3).min(top - 0.1);
                    let (color, glow) = pane_of(light);
                    let a = vec3(x - w + 0.1, low + 0.1, -0.04);
                    let b = vec3(x + w - 0.1, end, 0.04);
                    let ring = |y: f32| {
                        [(a.x, a.z), (b.x, a.z), (b.x, b.z), (a.x, b.z)].map(|(x, z)| vec3(x, y, z))
                    };
                    m.solid(&ring(a.y), &ring(b.y), color, glow);
                    if light == Light::Dim && end > low + 0.6 {
                        // A cloth hangs over the lower half.
                        let shape = rectangle(vec2(a.x, a.y), vec2(b.x, a.y + 0.40));
                        let ring = |z: f32| shape.iter().map(|p| p.extend(z)).collect::<Vec<_>>();
                        m.solid(&ring(-0.055), &ring(0.055), tone(0x8c5038), DIM);
                    }
                }
                if bars && top >= high && light != Light::Shut {
                    let mid = high - 0.3;
                    let c = tone(DARK);
                    m.block(
                        vec3(x - 0.04, low + 0.1, -0.1),
                        vec3(x + 0.04, high - 0.1, 0.1),
                        c,
                    );
                    m.block(
                        vec3(x - w + 0.1, mid - 0.04, -0.1),
                        vec3(x + w - 0.1, mid + 0.04, 0.1),
                        c,
                    );
                }
            }
            _ => {
                let side = if hole == Hole::Gate { 0.24 } else { 0.15 };
                frame(m, -w, 0., side, high);
                frame(m, w - side, 0., side, high);
                frame(
                    m,
                    -w - 0.12,
                    high - 0.22,
                    2. * w + 0.24,
                    if hole == Hole::Gate { 0.22 } else { 0.24 },
                );
                if top < high || !matches!(hole, Hole::Door | Hole::Open | Hole::Gate) {
                    return;
                }
                let inner = 2. * w - 2. * side;
                // One leaf from its hinge: flat in the wall, or swung out of the way.
                let leaf = |m: &mut Mason, hinge: Vec3, turn: f32, wide: f32| {
                    let old = m.place;
                    m.place *= glam::Affine3A::from_translation(hinge)
                        * glam::Affine3A::from_rotation_y(turn);
                    let n = (wide / 0.24).round();
                    for i in 0..n as usize {
                        let u = i as f32 * wide / n;
                        let color = m.tint(tone(self.paint(0.).unwrap_or(WOOD)), 0.08);
                        m.block(
                            vec3(u, 0.1, -0.06),
                            vec3(u + wide / n - 0.015, high - 0.23, 0.06),
                            color,
                        );
                    }
                    // Straps of iron that narrow to a point, and a ring to pull.
                    for y in [0.45, 1.62] {
                        let ring = |z: f32| {
                            let far = wide * 0.86;
                            [
                                vec2(0.02, y),
                                vec2(far, y + 0.05),
                                vec2(far, y + 0.11),
                                vec2(0.02, y + 0.17),
                            ]
                            .map(|p| p.extend(z))
                        };
                        m.solid(&ring(-0.09), &ring(0.09), tone(IRON) * 1.25, 0.);
                    }
                    let grip = vec3(wide - 0.17, 1.12, -0.11);
                    m.block(grip, grip + vec3(0.09, 0.13, 0.22), tone(0x9c7c45));
                    m.place = old;
                };
                let left = x - w + side;
                match hole {
                    Hole::Door => leaf(m, vec3(left, 0., half - 0.12), 0., inner),
                    Hole::Open => leaf(m, vec3(left, 0., half - 0.02), -1.75, inner),
                    _ => {
                        leaf(m, vec3(left, 0., half - 0.02), -1.6, inner / 2.);
                        leaf(
                            m,
                            vec3(left + inner, 0., half - 0.02),
                            1.6 + std::f32::consts::PI,
                            inner / 2.,
                        );
                    }
                }
            }
        }
    }
}

/// How strongly a dim and a cold window shine. house.wesl knows these and the 0.55 of a lit one.
const DIM: f32 = 0.30;
const COLD: f32 = 0.20;
fn pane_of(light: Light) -> (Vec3, f32) {
    match light {
        Light::Lit => (tone(FIRE), 0.55),
        Light::Dim => (tone(0xe08a3c), DIM),
        Light::Cold => (tone(0x7fa3c8), COLD),
        Light::Any | Light::Dark | Light::Shut => (tone(0x2b3650), 0.),
    }
}
/// Boards and two bars on a hinge at the wall.
fn shutter(
    m: &mut Mason,
    hinge: Vec3,
    (side, turn): (f32, f32),
    (wide, tall): (f32, f32),
    color: Vec3,
) {
    let old = m.place;
    m.place *= glam::Affine3A::from_translation(hinge)
        * glam::Affine3A::from_rotation_y(-turn.abs() * side);
    for i in 0..2 {
        let [a, b] = [i, i + 1].map(|k| side * wide * k as f32 / 2.);
        let color = m.tint(color, 0.06);
        let drop = m.random(0., 0.04);
        let shape = rectangle(vec2(a.min(b) + 0.006, drop), vec2(a.max(b) - 0.006, tall));
        m.boss(&shape, (0., 0.07), color, 0.02);
    }
    let (a, b) = (side * 0.04, side * (wide - 0.04));
    for y in [0.16, tall - 0.26] {
        let (low, high) = (vec3(a.min(b), y, 0.05), vec3(a.max(b), y + 0.1, 0.1));
        m.block(low, high, color * 0.72);
    }
    m.place = old;
}

/// The one piece where walls meet, whatever their number, angle or material.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Corner {
    /// Which of the eight ways have a wall, as bits, turned so that equal corners are equal.
    pub ways: u8,
    /// Those of them with an opening close by, where its stones must be short.
    pub near: u8,
    pub bands: Vec<Band>,
    pub sill: Sill,
    /// Thickness of the thickest wall in centimetres.
    pub thick: i32,
    pub crenels: bool,
    pub cut: Option<u8>,
}
impl Corner {
    /// The outline that takes in every wall end. `arms` is the reach along each way.
    fn outline(&self, half: f32, arms: impl Fn(usize) -> f32) -> Vec<Vec2> {
        let ways: Vec<usize> = (0..8).filter(|w| self.ways & 1 << w != 0).collect();
        let along = |w: usize| way(w).as_vec2().normalize();
        let mut points = vec![];
        for (i, &w) in ways.iter().enumerate() {
            let d = along(w);
            let side = d.perp() * half;
            points.extend([d * arms(i) + side, d * arms(i) - side]);
            if ways.len() == 1 {
                points.extend([-d * half + side, -d * half - side]);
            }
            // Where the outer faces of two neighbours meet.
            let next = ways[(i + 1) % ways.len()];
            let gap = ((next + 8 - w - 1) % 8 + 1) as f32 * std::f32::consts::FRAC_PI_4;
            if ways.len() > 1 && (gap - std::f32::consts::PI).abs() > 0.1 {
                let bisector = Vec2::from_angle(gap / 2.).rotate(d);
                let reach = (half / (gap / 2.).sin()).min(half * 1.6);
                points.push(bisector * reach);
            } else if ways.len() > 1 {
                points.extend([side, -side]);
            }
        }
        hull(points)
    }
    pub fn build(&self, m: &mut Mason) {
        m.reseed(u32::from(self.ways) + 3);
        let height = f32::from(self.bands.last().map_or(0, |b| b.high)) * COURSE;
        let top = self.cut.map_or(height, |c| f32::from(c) * COURSE);
        let half = self.thick as f32 / 200. + 0.02;
        for band in &self.bands {
            let of = band.of();
            let low = f32::from(band.low) * COURSE;
            let high = (f32::from(band.high) * COURSE).min(top);
            if high <= low {
                continue;
            }
            // It stands a little higher than the walls, so no two tops lie in one plane.
            let cap = if high == top { 0.025 } else { 0. };
            match of.lay {
                Lay::Blocks(..) | Lay::Bricks(..) => {
                    // Fat stones hold the corners of a rough wall.
                    let fat =
                        if self.near == 0 && matches!(of.lay, Lay::Blocks(_, _, u) if u > 0.02) {
                            0.09
                        } else {
                            0.
                        };
                    for n in 0..((high - low) / COURSE).round() as usize {
                        let y = low + n as f32 * COURSE;
                        let odd = (usize::from(band.low) + n) % 2;
                        // Long and short arms take turns: this is what interlocks with any wall.
                        let outline = self.outline(half + fat, |i| {
                            let w = (0..8).filter(|w| self.ways & 1 << w != 0).nth(i);
                            let short = w.is_some_and(|w| self.near & 1 << w != 0);
                            let long = i % 2 == odd && !short;
                            half + fat + if long { 0.13 + fat } else { 0.02 }
                        });
                        let square = self.ways.count_ones() == 2
                            && (self.ways & self.ways.rotate_left(2)) != 0;
                        let stone = of.dress.filter(|_| square).unwrap_or(of.color);
                        let color = m.tint(tone(stone), of.tone * 0.7);
                        let over = if y + COURSE >= top - 0.01 {
                            cap
                        } else {
                            -0.006
                        };
                        let span = (y + 0.006, y + COURSE + over);
                        if matches!(of.lay, Lay::Blocks(..)) {
                            m.drumstone(&outline, span, color, 0.07);
                        } else {
                            m.column(&outline, span, color, 0.);
                        }
                    }
                }
                Lay::Panes => {
                    let color = m.tint(tone(of.color), 0.03);
                    let ring: Vec<Vec2> = (0..8)
                        .map(|i| Vec2::from_angle((i as f32 + 0.5) * FRAC_PI_4) * 0.15)
                        .collect();
                    m.column(&ring, (low, high + cap), color, 0.);
                }
                Lay::Boards(..) | Lay::Panels(_) => {
                    let lapped = matches!(of.lay, Lay::Boards(..));
                    let half = half + if lapped { LAP + 0.01 } else { 0. };
                    let color = m.tint(tone(of.color) * 0.9, 0.03);
                    m.column(&self.outline(half, |_| half), (low, high + cap), color, 0.);
                }
                Lay::Beams(..) => {
                    let half = half.max(0.25);
                    let color = m.tint(tone(WOOD) * 0.94, 0.03);
                    m.column(&self.outline(half, |_| half), (low, high + cap), color, 0.);
                }
                Lay::Uprights => {
                    let color = m.tint(tone(of.color), of.tone);
                    trunk(
                        m,
                        Vec2::ZERO,
                        half.max(0.3) + 0.03,
                        (low, high + cap),
                        color,
                    );
                }
                Lay::Rounds => {
                    for n in 0..((high - low) / COURSE).round() as usize {
                        let y = low + (n as f32 + 0.5) * COURSE;
                        for w in (0..8).filter(|w| self.ways & 1 << w != 0) {
                            let d = way(w).as_vec2().normalize();
                            let on = self.ways & 1 << ((w + 4) % 8) != 0;
                            let reach = if on { 0. } else { 0.42 };
                            let color = m.tint(tone(of.color), of.tone);
                            let end = m.tint(tone(PALE), 0.06);
                            let [a, b] = [d * 0.3, -d * reach].map(|p| vec3(p.x, y, p.y));
                            m.log(a, b, 0.272, color, end);
                        }
                    }
                }
                Lay::Mass { .. } => {
                    let color = m.tint(tone(of.color), 0.015);
                    m.column(&self.outline(half, |_| half), (low, high + cap), color, 0.);
                }
            }
        }
        if self.crenels && self.cut.is_none() {
            let color = tone(self.bands[self.bands.len() - 1].of().color) * 1.2;
            let outline = self.outline(half + 0.08, |_| half + 0.12);
            m.drumstone(&outline, (top - 0.02, top + 0.14), color, 0.05);
        }
        if let Some(color) =
            moulding(&self.bands).filter(|_| !self.crenels && top == height && height > 2.9)
        {
            for (low, high, out) in CORNICE {
                // A hair more than the walls, so no two faces share a plane.
                let half = half + out + 0.012;
                let outline = self.outline(half, |_| half);
                m.column(&outline, (top + low - 0.008, top + high + 0.006), color, 0.);
            }
        }
        let mut strip = |y: f32, sill: Sill| {
            if let Some((color, out)) = sill.look()
                && y + SILL <= top
            {
                let half = half + out;
                let outline = self.outline(half, |_| half);
                m.column(&outline, (y - 0.025, y + SILL + 0.01), color, 0.);
            }
        };
        strip(0., self.sill);
        for (y, sill) in seams(&self.bands) {
            strip(y, sill);
        }
    }
}

/// The wall under the end of a pitched roof.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Gable {
    pub material: u8,
    /// Convex, in centimetres, along the wall and up.
    pub outline: Vec<(i32, i32)>,
    pub sill: Sill,
}
impl Gable {
    pub fn build(&self, m: &mut Mason) {
        let outline: Vec<Vec2> = self
            .outline
            .iter()
            .map(|&(x, y)| vec2(x as f32, y as f32) / 100.)
            .collect();
        let high = outline.iter().map(|p| p.y).fold(0., f32::max);
        let length = outline.iter().map(|p| p.x).fold(0., f32::max);
        m.reseed(self.outline.len() as u32 + self.material as u32);
        let band = Band {
            material: self.material,
            low: 0,
            high: (high / COURSE).ceil() as u8,
        };
        lay(m, band, length, high, &|_| vec![], Some(&outline));
        if let Some((color, out)) = self.sill.look() {
            let half = band.of().thick / 2. + out;
            m.block(vec3(0., -0.02, -half), vec3(length, SILL, half), color);
        }
    }
}
