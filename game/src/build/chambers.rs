//! One large thing for each room of the mansion, and what stands in its grounds.
use super::{crafts::*, joinery::*, manor::candle, material::*, props::*, shape::*};
use glam::{Affine3A, Vec2, Vec3, vec2, vec3};
use std::f32::consts::{PI, TAU};

const PALE: u32 = 0x8b8880;
const NIGHT: u32 = 0x34343f;
const BLOOD: u32 = 0x5c1d27;
const SHEET: u32 = 0x85827f;
const EBONY: u32 = 0x3b2a28;
const GLASS: u32 = 0x7f92c4;

fn at(r: f32, a: f32) -> Vec2 {
    Vec2::from_angle(a) * r
}
fn lay(m: &mut Mason, outline: &[Vec2], y: f32, color: Vec3) {
    let points: Vec<Vec3> = outline.iter().map(|p| vec3(p.x, y, p.y)).collect();
    let below = points.iter().sum::<Vec3>() / points.len() as f32 - Vec3::Y;
    m.face(&points, below, color, 0.);
}
fn step(m: &mut Mason, low: Vec2, high: Vec2, y: (f32, f32), color: Vec3) {
    m.drumstone(&rectangle(low, high), y, color, 0.05);
}
/// His coffin on two steps at the wall. The lid lies across its foot, the head is open.
pub(super) fn coffin(m: &mut Mason) {
    let (stone, wood) = (tone(PALE), tone(0x472a2a));
    step(m, vec2(-1.7, 0.02), vec2(1.7, 2.1), (0., 0.2), stone * 0.78);
    step(
        m,
        vec2(-1.45, 0.1),
        vec2(1.45, 1.8),
        (0.2, 0.4),
        stone * 0.9,
    );
    let shape = [
        vec2(-1.2, -0.28),
        vec2(-0.6, -0.52),
        vec2(1.2, -0.27),
        vec2(1.2, 0.27),
        vec2(-0.6, 0.52),
        vec2(-1.2, 0.28),
    ];
    turned(m, Affine3A::from_translation(vec3(0., 0., 0.95)), |m| {
        for i in 0..6 {
            let (a, b) = (shape[i], shape[(i + 1) % 6]);
            let side = [a, b, b * 0.85, a * 0.85];
            m.column(&side, (0.4, 0.98), wood, 0.);
            let rim = [a * 1.04, b * 1.04, b * 0.84, a * 0.84];
            m.column(&rim, (0.98, 1.04), tone(GILT) * 0.85, 0.);
        }
        lay(m, &shape.map(|p| p * 0.86), 0.62, tone(BLOOD) * 1.35);
        let low = vec3(-1.0, 0.62, -0.24);
        cushion(m, low, vec3(-0.62, 0.80, 0.24), 0.05, tone(SHEET));
    });
    let lid = Affine3A::from_translation(vec3(0.72, 1.04, 1.12)) * Affine3A::from_rotation_y(0.55);
    turned(m, lid, |m| {
        m.drumstone(&shape.map(|p| p * 1.05), (0., 0.12), wood * 1.25, 0.05);
        step(
            m,
            vec2(-0.95, -0.05),
            vec2(0.95, 0.05),
            (0.12, 0.145),
            tone(GILT),
        );
        let rhomb = [
            vec2(-0.75, 0.),
            vec2(-0.45, -0.3),
            vec2(-0.15, 0.),
            vec2(-0.45, 0.3),
        ];
        m.drumstone(&rhomb, (0.12, 0.17), tone(GILT), 0.03);
        m.drumstone(
            &rhomb.map(|p| (p + Vec2::X * 0.45) * 0.55 - Vec2::X * 0.45),
            (0.17, 0.2),
            tone(BLOOD) * 1.4,
            0.02,
        );
    });
    for (x, z) in [(-1.55, 1.92), (-1.32, 1.98), (1.55, 1.95)] {
        let tall = m.random(0.12, 0.34);
        candle(m, vec3(x, 0.2, z), tall);
    }
}
/// Books from the floor to the ceiling, 3.6 metres wide.
pub(super) fn bookwall(m: &mut Mason, ladder: bool) {
    let wood = tone(EBONY) * 1.25;
    m.block(vec3(-1.8, 0., 0.), vec3(1.8, 2.8, 0.06), wood * 0.6);
    for x in [-1.8, -0.62, 0.56, 1.72] {
        m.block(vec3(x, 0., 0.), vec3(x + 0.09, 2.72, 0.48), wood);
    }
    m.block(vec3(-1.88, 2.68, 0.), vec3(1.88, 2.84, 0.56), wood * 1.25);
    m.block(vec3(-1.85, 0., 0.), vec3(1.85, 0.16, 0.52), wood * 1.1);
    let covers = [0x6e2f33, 0x44526a, 0x4b5a45, 0x57466c, 0x86703f, 0x6a5040];
    for row in 0..6 {
        let y = 0.16 + 0.42 * row as f32;
        if row > 0 {
            m.block(vec3(-1.74, y - 0.05, 0.), vec3(1.74, y, 0.44), wood * 1.15);
        }
        for bay in 0..3 {
            let (mut x, end) = (-1.70 + 1.18 * bay as f32, -0.64 + 1.18 * bay as f32);
            while x < end - 0.08 {
                let wide = m.random(0.16, 0.42).min(end - x);
                let kind = m.random(0., 7.4) as usize;
                if kind < 6 {
                    let (tall, deep) = (m.random(0.25, 0.35), m.random(0.33, 0.40));
                    let color = m.tint(tone(covers[kind]), 0.08);
                    let low = vec3(x, y, 0.05);
                    m.block(low, low + vec3(wide - 0.02, tall, deep), color);
                    if tall > 0.3 {
                        let band = low + vec3(0., tall * 0.65, deep);
                        let gilt = tone(GILT) * 0.8;
                        m.block(band, band + vec3(wide - 0.02, 0.035, 0.012), gilt);
                    }
                }
                x += wide;
            }
        }
    }
    if ladder {
        for x in [0.75, 1.25] {
            beam(m, vec3(x, 0., 0.95), vec3(x, 2.66, 0.55), 0.075, 0x8a6a48);
        }
        for i in 1..8 {
            let t = i as f32 / 8.;
            let p = vec3(0.75, 2.66 * t, 0.95 - 0.40 * t);
            beam(m, p, p + Vec3::X * 0.5, 0.055, 0x8a6a48);
        }
    }
}
/// A globe as tall as a man in a ring of brass.
pub(super) fn greatglobe(m: &mut Mason) {
    let wood = tone(EBONY) * 1.3;
    for i in 0..4 {
        let d = at(0.62, TAU * (i as f32 + 0.5) / 4.);
        leg(
            m,
            vec3(d.x, 0., d.y),
            vec3(d.x, 1., d.y),
            (0.12, 0.09),
            wood,
        );
    }
    for i in 0..12 {
        let [a, b] = [i, i + 1].map(|k| TAU * k as f32 / 12.);
        let rim = [at(0.60, a), at(0.78, a), at(0.78, b), at(0.60, b)];
        m.column(&rim, (0.98, 1.06), tone(GILT), 0.);
    }
    let (sea, land) = (tone(0x40566c), tone(0x8a7a55));
    ball(m, vec3(0., 1.08, 0.), 0.62, &|_, b, c| {
        let lump = (b as f32 * 2.3).cos() + (c as f32 * 1.7).sin() + (b as f32 * c as f32).sin();
        if lump > 0.6 { land } else { sea }
    });
    let hoop = |t: f32| vec3(0.70 * (PI * t).cos(), 1.08 + 0.70 * (PI * t).sin(), 0.);
    for i in 0..8 {
        let t = i as f32 / 8.;
        beam(m, hoop(t), hoop(t + 0.125), 0.05, GILT);
    }
}
fn chair(m: &mut Mason, high: f32) {
    let (wood, red) = (tone(EBONY), tone(BLOOD) * 1.15);
    for (x, z) in [(-0.22, -0.2), (0.22, -0.2), (-0.22, 0.2), (0.22, 0.2)] {
        m.block(
            vec3(x - 0.04, 0., z - 0.04),
            vec3(x + 0.04, 0.44, z + 0.04),
            wood,
        );
    }
    m.block(vec3(-0.27, 0.44, -0.25), vec3(0.27, 0.54, 0.25), red);
    let back = [
        vec2(-0.27, 0.44),
        vec2(0.27, 0.44),
        vec2(0.29, high - 0.2),
        vec2(0., high),
        vec2(-0.29, high - 0.2),
    ];
    m.panel(&back, (0.20, 0.29), wood * 1.15, 0.);
    let cloth = [
        vec2(-0.18, 0.7),
        vec2(0.18, 0.7),
        vec2(0.18, high - 0.28),
        vec2(-0.18, high - 0.28),
    ];
    m.panel(&cloth, (0.16, 0.30), red, 0.);
}
/// Laid for nine. Only the chair at its head has been used.
pub(super) fn banquet(m: &mut Mason) {
    let linen = tone(SHEET);
    let (from, to) = (-2.75_f32, 1.75_f32);
    for z in [from + 0.5, to - 0.5] {
        m.block(
            vec3(-0.4, 0., z - 0.12),
            vec3(0.4, 0.74, z + 0.12),
            tone(EBONY),
        );
    }
    m.block(vec3(-0.66, 0.72, from), vec3(0.66, 0.82, to), linen * 0.94);
    // The cloth hangs down in points.
    for side in [-1f32, 1.] {
        for i in 0..9 {
            let [a, b] = [i, i + 1].map(|k| from + (to - from) * k as f32 / 9.);
            let low = if i % 2 == 0 { 0.36 } else { 0.46 };
            let x = side * 0.67;
            let shape = [
                vec3(x, 0.80, a),
                vec3(x, 0.80, b),
                vec3(x + side * 0.03, low, b),
                vec3(x + side * 0.03, 0.82 - low, a),
            ];
            let color = m.tint(linen * 0.76, 0.05);
            m.face(&shape, Vec3::Y * 0.6, color, 0.);
        }
    }
    let run = rectangle(vec2(-0.24, from), vec2(0.24, to));
    lay(m, &run, 0.828, tone(BLOOD));
    for i in 0..4 {
        let z = from + 0.62 + 1.08 * i as f32;
        for side in [-1f32, 1.] {
            let place = Affine3A::from_translation(vec3(side * 0.80, 0., z))
                * Affine3A::from_rotation_y(side * PI / 2. + m.random(-0.06, 0.06));
            turned(m, place, |m| chair(m, 1.32));
            let p = vec3(side * 0.44, 0.83, z);
            drum(m, p, (0.13, 0.17, 0.03), tone(0x77757a), 8);
            drum(
                m,
                p + vec3(0., 0., 0.26),
                (0.035, 0.06, 0.16),
                tone(GILT) * 0.7,
                6,
            );
        }
    }
    // The master's place: his plate and a cup of something red, the chair pushed back.
    drum(
        m,
        vec3(0., 0.83, to - 0.24),
        (0.15, 0.20, 0.035),
        tone(0xa7a29a),
        8,
    );
    drum(
        m,
        vec3(0.3, 0.83, to - 0.3),
        (0.04, 0.08, 0.24),
        tone(GILT) * 1.15,
        6,
    );
    drum(
        m,
        vec3(0.3, 1.07, to - 0.3),
        (0.06, 0.06, 0.01),
        tone(0x8a1c28),
        6,
    );
    let place =
        Affine3A::from_translation(vec3(0.16, 0., to + 0.55)) * Affine3A::from_rotation_y(0.5);
    turned(m, place, |m| chair(m, 1.85));
    // Lights on the table, one arm for each side.
    drum(m, vec3(0., 0.82, -0.5), (0.13, 0.04, 0.42), tone(GILT), 6);
    for z in [-0.42, -0.21, 0., 0.21, 0.42] {
        beam(
            m,
            vec3(0., 1.18, -0.5),
            vec3(0., 1.28, -0.5 + z),
            0.035,
            GILT,
        );
        let tall = m.random(0.10, 0.22);
        candle(m, vec3(0., 1.28, -0.5 + z), tall);
    }
}
/// A clock as wide as a bed. It stopped at midnight.
pub(super) fn clock(m: &mut Mason) {
    let wood = tone(EBONY) * 1.2;
    m.block(vec3(-1.15, 0., 0.), vec3(1.15, 0.30, 0.78), wood * 0.85);
    m.block(vec3(-0.92, 0.30, 0.), vec3(0.92, 2.1, 0.58), wood);
    for side in [-1f32, 1.] {
        let x = side * 0.92;
        m.block(
            vec3(x - 0.13, 0.30, 0.),
            vec3(x + 0.13, 2.25, 0.70),
            wood * 1.3,
        );
        let low = rectangle(vec2(x - 0.15, 0.40), vec2(x + 0.15, 0.72)).map_y(2.25);
        let tip = [vec3(x, 2.88, 0.55); 4];
        m.solid(&low, &tip, wood * 1.4, 0.);
    }
    let head = [
        vec2(-0.95, 1.55),
        vec2(0.95, 1.55),
        vec2(0.80, 2.45),
        vec2(0., 2.92),
        vec2(-0.80, 2.45),
    ];
    m.panel(&head, (0., 0.66), wood * 1.15, 0.);
    // A dark box with the pendulum hanging still in it.
    let door = [
        vec2(-0.42, 0.42),
        vec2(0.42, 0.42),
        vec2(0.42, 1.45),
        vec2(-0.42, 1.45),
    ];
    m.panel(&door, (0.5, 0.61), tone(0x1f1c26), 0.);
    m.block(vec3(-0.025, 0.72, 0.6), vec3(0.025, 1.45, 0.64), tone(GILT));
    let round = |r: f32, y: f32| -> Vec<Vec2> {
        (0..16)
            .map(|i| at(r, TAU * i as f32 / 16.) + Vec2::Y * y)
            .collect()
    };
    m.panel(&round(0.17, 0.72), (0.6, 0.67), tone(GILT) * 1.15, 0.);
    m.panel(&round(0.62, 2.05), (0.6, 0.70), tone(GILT) * 0.9, 0.);
    m.panel(&round(0.52, 2.05), (0.6, 0.72), tone(0xa39d8f), 0.);
    for i in 0..12 {
        let d = at(0.44, TAU * i as f32 / 12.);
        let size = if i % 3 == 0 { 0.05 } else { 0.03 };
        let p = vec3(d.x, 2.05 + d.y, 0.72);
        m.block(
            p - vec3(size, size, 0.02),
            p + vec3(size, size, 0.015),
            tone(NIGHT),
        );
    }
    m.block(vec3(-0.03, 2.0, 0.7), vec3(0.03, 2.42, 0.75), tone(NIGHT));
    m.block(vec3(-0.045, 2.0, 0.7), vec3(0.045, 2.30, 0.76), tone(NIGHT));
}
/// The last rose of the house in an iron cage that has lost most of its glass.
pub(super) fn rosecage(m: &mut Mason) {
    let iron = tone(IRON) * 1.2;
    let n = 8;
    for i in 0..n {
        let [a, b] = [i, i + 1].map(|k| TAU * k as f32 / n as f32 + 0.39);
        let block = [at(0.84, a), at(1.05, a), at(1.05, b), at(0.84, b)];
        let color = m.tint(tone(PALE), 0.06);
        m.drumstone(&block, (0., 0.46), color * 0.95, 0.05);
        let rows = [(0.94, 0.46), (0.94, 1.75), (0.72, 2.35), (0.10, 2.84)];
        let p = |r: f32, y: f32, a: f32| {
            let d = at(r, a);
            vec3(d.x, y, d.y)
        };
        for w in rows.windows(2) {
            let (low, high) = (p(w[0].0, w[0].1, a), p(w[1].0, w[1].1, a));
            leg(m, low, high, (0.055, 0.05), iron);
        }
        let ends = (p(0.94, 1.75, a), p(0.94, 1.75, b));
        leg(m, ends.0, ends.1, (0.045, 0.045), iron);
        // Broken panes: colder and paler than all else in the room.
        if i % 3 != 1 {
            let (l, r) = (p(0.93, 1.78, a), p(0.93, 1.78, b));
            let (tl, tr) = (p(0.72, 2.33, a), p(0.72, 2.33, b));
            let cut = l.lerp(r, m.random(0.35, 0.8));
            let pane = if i % 2 == 0 {
                vec![l, cut, tr, tl]
            } else {
                vec![l, r, tl]
            };
            m.face(&pane, Vec3::Y * 1.6, tone(GLASS), 0.10);
        }
    }
    let soil: Vec<Vec2> = (0..n)
        .map(|i| at(0.86, TAU * i as f32 / n as f32 + 0.39))
        .collect();
    lay(m, &soil, 0.38, tone(0x3a3134));
    let (stem, green) = (tone(0x4d4a3c), tone(0x3f5c42));
    let fork = vec3(0.05, 1.05, 0.02);
    leg(m, vec3(0., 0.35, 0.), fork, (0.11, 0.075), stem);
    for i in 0..7 {
        let a = TAU * i as f32 / 7. + m.random(-0.2, 0.2);
        let (d, y) = (at(m.random(0.34, 0.60), a), m.random(1.25, 1.85));
        let tip = vec3(d.x, y, d.y);
        leg(m, fork, tip, (0.05, 0.025), stem);
        let under = tip - Vec3::Y * 0.13;
        ball(m, under, 0.19, &|_, _, _| green);
        ball(m, tip + Vec3::Y * 0.05, 0.16, &|_, k, _| {
            tone(0xa3223a) * if k % 2 == 0 { 1. } else { 0.8 }
        });
    }
    ball(m, vec3(0.05, 2.05, 0.02), 0.19, &|_, k, _| {
        tone(0xb02840) * if k % 2 == 0 { 1. } else { 0.8 }
    });
    for _ in 0..6 {
        let p = at(m.random(1.15, 1.6), m.random(0., TAU));
        let leaf = [
            vec2(-0.07, 0.),
            vec2(0., -0.05),
            vec2(0.07, 0.),
            vec2(0., 0.05),
        ];
        lay(m, &leaf.map(|q| p + q), 0.02, tone(0x8a1f33));
    }
}
/// A long bed at the wall in which everything has died.
pub(super) fn deadbed(m: &mut Mason) {
    let stone = tone(PALE);
    m.block(vec3(-2.2, 0., 0.05), vec3(2.2, 0.42, 1.0), tone(0x3a3134));
    let mut x = -2.3;
    while x < 2.25 {
        let to = (x + m.random(0.6, 0.95)).min(2.3);
        let to = if 2.3 - to < 0.3 { 2.3 } else { to };
        let color = m.tint(stone * 0.92, 0.07);
        step(m, vec2(x, 0.92), vec2(to - 0.015, 1.12), (0., 0.52), color);
        x = to;
    }
    let wood = tone(0x5b4c46);
    for i in 0..5 {
        let foot = vec3(-1.8 + 0.9 * i as f32, 0.4, 0.5);
        let tall = [1.5, 0.9, 1.9, 1.1, 1.6][i];
        for k in 0..4 {
            let a = TAU * k as f32 / 4. + i as f32;
            let d = at(0.42, a);
            let bend = foot + vec3(d.x * 0.5, tall * 0.7, d.y * 0.4);
            let tip = foot + vec3(d.x, tall * m.random(0.6, 0.95), d.y * 0.9);
            leg(m, foot, bend, (0.055, 0.04), wood);
            leg(m, bend, tip, (0.04, 0.015), wood * 1.1);
            // Leaves that hang and never fell.
            let color = m.tint(tone(0x7a5a3c), 0.15);
            let e = vec3(0.10, 0., 0.05);
            m.solid(
                &[tip - e, tip + e, tip + vec3(0.05, 0., -0.10)],
                &[tip - Vec3::Y * 0.34; 3],
                color,
                0.,
            );
        }
    }
}
/// Somebody of the family, in gilt. The third has been slashed.
pub(super) fn portrait(m: &mut Mason, who: u8) {
    let frame = tone(GILT) * 0.85;
    let (w, low, high) = (0.68, 0.72, 2.66);
    for (a, b) in [
        ((-w, low), (w, low + 0.14)),
        ((-w, high - 0.14), (w, high)),
        ((-w, low), (-w + 0.14, high)),
        ((w - 0.14, low), (w, high)),
    ] {
        m.block(vec3(a.0, a.1, 0.), vec3(b.0, b.1, 0.15), frame);
    }
    m.block(
        vec3(-w, low, 0.),
        vec3(w, high, 0.05),
        tone([0x3a2f3a, 0x2c343c, 0x3a3230][usize::from(who)]),
    );
    let mut part = |shape: &[(f32, f32)], z: f32, color: Vec3| {
        let shape: Vec<Vec2> = shape.iter().map(|p| vec2(p.0, p.1)).collect();
        m.panel(&shape, (0.02, z), color, 0.);
    };
    let coat = tone([0x6b2430, 0x202028, 0x3c4a44][usize::from(who)]);
    let skin = tone(0xa39488);
    part(
        &[
            (-0.50, 0.86),
            (0.50, 0.86),
            (0.36, 1.55),
            (0.12, 1.76),
            (-0.12, 1.76),
            (-0.36, 1.55),
        ],
        0.07,
        coat,
    );
    part(
        &[(-0.15, 1.52), (0.15, 1.52), (0., 1.18)],
        0.08,
        tone(SHEET),
    );
    let hair = tone([0x241a1c, 0x8f8c88, 0x4a3526][usize::from(who)]);
    part(
        &[
            (-0.24, 1.72),
            (0.24, 1.72),
            (0.25, 2.18),
            (0., 2.34),
            (-0.25, 2.18),
        ],
        0.075,
        hair,
    );
    part(
        &[
            (-0.14, 1.76),
            (0., 1.64),
            (0.14, 1.76),
            (0.16, 2.06),
            (0., 2.16),
            (-0.16, 2.06),
        ],
        0.085,
        skin,
    );
    if who == 2 {
        for i in 0..4 {
            let x = -0.36 + 0.21 * i as f32;
            part(
                &[
                    (x, 1.1),
                    (x + 0.05, 1.1),
                    (x + 0.24, 2.32),
                    (x + 0.16, 2.32),
                ],
                0.10,
                tone(0x15131a),
            );
        }
    }
}
/// A sheet over something `half` wide and as high as this. It hangs in points over the feet.
fn sheet(m: &mut Mason, half: Vec2, (hem, high): (f32, f32), soft: f32) {
    let n = 16;
    let color = tone(0xa8a49c);
    let ring = |grow: f32, y: f32, fold: f32, drop: f32| -> Vec<Vec3> {
        (0..n)
            .map(|i| {
                let d = Vec2::from_angle(TAU * i as f32 / n as f32);
                let square = d / d.x.abs().max(d.y.abs()).max(0.74);
                // Corners hang lowest.
                let corner = i % 4 == 2;
                let out = if i % 2 == 0 { fold } else { -fold };
                let p = square * (half + grow) + d * out;
                vec3(p.x, y - if corner { drop } else { 0. }, p.y)
            })
            .collect()
    };
    let rings = [
        ring(0.07, hem, 0.035, hem * 0.7),
        ring(0.02, high * (1. - soft), 0.01, 0.),
        ring(-0.07, high, 0., 0.),
    ];
    let inside = Vec3::Y * high * 0.5;
    for (row, w) in rings.windows(2).enumerate() {
        for i in 0..n {
            let k = (i + 1) % n;
            let shade = if row == 1 || i % 2 == 0 { 1. } else { 0.86 };
            let color = m.tint(color * shade, 0.03);
            m.face(&[w[0][i], w[0][k], w[1][k], w[1][i]], inside, color, 0.);
        }
    }
    m.face(&rings[2], inside, color * 1.06, 0.);
}
/// Furniture that nobody has used for a hundred years: a chair, a mirror on a stand, a table.
pub(super) fn shroud(m: &mut Mason, what: u8) {
    let wood = tone(EBONY) * 1.2;
    let (x, z) = [(0.36, 0.34), (0.42, 0.24), (0.84, 0.44)][usize::from(what)];
    for (u, v) in [(-x, -z), (x, -z), (-x, z), (x, z)] {
        m.block(
            vec3(u - 0.05, 0., v - 0.05),
            vec3(u + 0.05, 0.5, v + 0.05),
            wood,
        );
    }
    match what {
        0 => {
            sheet(m, vec2(0.42, 0.40), (0.24, 0.62), 0.10);
            let place = Affine3A::from_translation(vec3(0., 0., -0.36));
            turned(m, place, |m| sheet(m, vec2(0.40, 0.11), (0.5, 1.42), 0.08));
        }
        1 => {
            for u in [-x, x] {
                beam(m, vec3(u, 0.05, -0.34), vec3(u, 0.05, 0.34), 0.09, EBONY);
            }
            sheet(m, vec2(0.50, 0.09), (0.42, 2.15), 0.06);
        }
        _ => sheet(m, vec2(0.95, 0.55), (0.40, 0.86), 0.06),
    }
}
/// His bed, its head at the wall, under a dark canopy. The sheet has not been moved for long.
pub(super) fn fourposter(m: &mut Mason) {
    let (wood, red) = (tone(EBONY) * 1.2, tone(BLOOD));
    m.block(vec3(-1.0, 0.12, 0.08), vec3(1.0, 0.5, 2.3), wood);
    let shape = [
        vec2(-1.05, 0.),
        vec2(1.05, 0.),
        vec2(1.05, 1.5),
        vec2(0., 1.95),
        vec2(-1.05, 1.5),
    ];
    m.panel(&shape, (0.02, 0.14), wood * 1.15, 0.);
    cushion(
        m,
        vec3(-0.95, 0.5, 0.15),
        vec3(0.95, 0.80, 2.26),
        0.08,
        tone(SHEET),
    );
    for x in [-0.48, 0.48] {
        let low = vec3(x - 0.36, 0.78, 0.2);
        cushion(
            m,
            low,
            low + vec3(0.72, 0.18, 0.42),
            0.06,
            tone(SHEET) * 1.12,
        );
    }
    m.block(vec3(-0.98, 0.52, 1.45), vec3(0.98, 0.84, 2.31), red * 1.15);
    for (x, z) in [(-1.0, 0.14), (1.0, 0.14), (-1.0, 2.26), (1.0, 2.26)] {
        drum(m, vec3(x, 0., z), (0.085, 0.06, 2.5), wood, 6);
    }
    // Only a narrow canopy at the head, so that the bed is seen from above.
    m.block(vec3(-1.1, 2.48, 0.02), vec3(1.1, 2.62, 0.85), red * 0.85);
    for i in 0..8 {
        let x = -1.1 + 0.275 * i as f32;
        let tip = [vec2(x, 2.5), vec2(x + 0.275, 2.5), vec2(x + 0.137, 2.2)];
        m.panel(&tip, (0.80, 0.86), red, 0.);
    }
    for x in [-1., 1.] {
        beam(m, vec3(x, 2.5, 0.8), vec3(x, 2.5, 2.3), 0.07, EBONY);
    }
    beam(m, vec3(-1., 2.5, 2.27), vec3(1., 2.5, 2.27), 0.07, EBONY);
}
/// Pipes up to the ceiling, and a stool before the keys.
pub(super) fn organ(m: &mut Mason) {
    let wood = tone(EBONY) * 1.2;
    m.block(vec3(-1.5, 0., 0.), vec3(1.5, 0.95, 0.62), wood);
    m.block(vec3(-1.0, 0.72, 0.62), vec3(1.0, 0.86, 1.02), wood * 1.25);
    m.block(
        vec3(-0.88, 0.86, 0.68),
        vec3(0.88, 0.90, 0.98),
        tone(0xa7a29a),
    );
    for i in 0..12 {
        let x = -0.80 + 0.145 * i as f32;
        if i % 4 != 3 {
            m.block(
                vec3(x - 0.03, 0.90, 0.68),
                vec3(x + 0.03, 0.93, 0.86),
                tone(NIGHT),
            );
        }
    }
    for i in 0..15 {
        let k = (i as f32 - 7.).abs();
        // High at both sides and in the middle.
        let tall = 1.15 + 0.72 * (k * 0.72).cos().abs();
        let color = m.tint(tone(0x8c8a92), 0.05);
        let foot = vec3(-1.33 + 0.19 * i as f32, 0.95, 0.34);
        drum(m, foot, (0.03, 0.085, 0.16), color * 0.8, 6);
        drum(
            m,
            foot + Vec3::Y * 0.16,
            (0.085, 0.085, tall - 0.16),
            color,
            6,
        );
        m.block(
            foot + vec3(-0.05, 0.34, 0.06),
            foot + vec3(0.05, 0.42, 0.09),
            tone(NIGHT),
        );
    }
    for x in [-1.5_f32, 1.5] {
        m.block(
            vec3(x - 0.09, 0., 0.),
            vec3(x + 0.09, 2.62, 0.62),
            wood * 1.3,
        );
    }
    m.block(
        vec3(-0.45, 0.42, 1.25),
        vec3(0.45, 0.52, 1.6),
        tone(BLOOD) * 1.2,
    );
    for x in [-0.36, 0.36] {
        m.block(vec3(x - 0.05, 0., 1.3), vec3(x + 0.05, 0.42, 1.55), wood);
    }
}
/// A tall mirror. Black cloth hangs over it, for it shows who is not there.
pub(super) fn mirror(m: &mut Mason) {
    let shape = |w: f32, low: f32, high: f32| {
        [
            vec2(-w, low),
            vec2(w, low),
            vec2(w, high - w * 0.7),
            vec2(w * 0.5, high),
            vec2(-w * 0.5, high),
            vec2(-w, high - w * 0.7),
        ]
    };
    m.panel(&shape(0.82, 0.10, 2.74), (0., 0.13), tone(GILT), 0.);
    m.panel(&shape(0.68, 0.24, 2.60), (0., 0.16), tone(0x55647c), 0.05);
    let cloth = tone(0x23212b);
    for i in 0..7 {
        let x = -0.9 + 0.257 * i as f32;
        let low = [0.35, 0.55, 0.9, 1.2, 1.45, 1.6, 1.5][i];
        let fold = if i % 2 == 0 { 0.24 } else { 0.19 };
        let strip = [
            vec2(x, low + 0.06),
            vec2(x + 0.257, low + 0.12),
            vec2(x + 0.257, 2.8),
            vec2(x, 2.8),
        ];
        let color = m.tint(cloth * if i % 2 == 0 { 1.25 } else { 0.9 }, 0.05);
        m.panel(&strip, (0.02, fold), color, 0.);
    }
}
/// The door of a bedroom, burst off its hinges. It lies with its inner side up, and claws have been
/// at that side for years.
pub(super) fn brokendoor(m: &mut Mason) {
    for i in 0..5 {
        let x = -0.60 + 0.24 * i as f32;
        let color = m.tint(tone(0x6a4a38), 0.10);
        let ends = (m.random(-1.2, -1.08), m.random(1.08, 1.2));
        m.block(vec3(x, 0.02, ends.0), vec3(x + 0.225, 0.12, ends.1), color);
    }
    for z in [-0.78, 0.62] {
        m.block(
            vec3(-0.6, 0.12, z),
            vec3(0.55, 0.15, z + 0.13),
            tone(IRON) * 1.3,
        );
    }
    for (x, z, long) in [(-0.45, 0.48, 1.05), (-0.02, 0.35, 0.9), (0.02, -0.55, 0.5)] {
        for i in 0..4 {
            let x = x + 0.11 * i as f32;
            let end = z - long + m.random(-0.1, 0.1);
            let cut = [
                vec2(x, z),
                vec2(x + 0.05, z - 0.08),
                vec2(x + 0.13, end),
                vec2(x + 0.09, end + 0.05),
            ];
            let color = m.tint(tone(0xc4a474), 0.06);
            lay(m, &cut, 0.127, color);
        }
    }
    for (x, z) in [(0.85, 0.5), (-0.8, -0.9), (0.75, -0.7)] {
        let d = at(0.16, x * 5.);
        beam(
            m,
            vec3(x - d.x, 0.03, z - d.y),
            vec3(x + d.x, 0.05, z + d.y),
            0.05,
            0x6a4a38,
        );
    }
}
/// The same claws on the boards between the bed and the door.
pub(super) fn gouges(m: &mut Mason) {
    for i in 0..4 {
        let x = -0.2 + 0.13 * i as f32;
        let cut = [
            vec2(x, 0.),
            vec2(x + 0.05, 0.),
            vec2(x + 0.22, 1.5 + 0.1 * i as f32),
            vec2(x + 0.19, 1.5),
        ];
        lay(m, &cut, 0.012, tone(0xb39468) * 0.9);
    }
}
/// A length of the fence that has come down. One steps over it.
pub(super) fn fallen(m: &mut Mason) {
    let stone = tone(PALE) * 0.8;
    step(m, vec2(-1., -0.15), vec2(-0.62, 0.15), (-0.1, 0.26), stone);
    step(
        m,
        vec2(0.7, -0.15),
        vec2(1., 0.15),
        (-0.1, 0.24),
        stone * 0.95,
    );
    let place = Affine3A::from_rotation_y(0.24) * Affine3A::from_translation(vec3(0., 0.05, 0.5));
    turned(m, place, |m| {
        for i in 0..7 {
            let x = -0.72 + 0.24 * i as f32;
            let long = m.random(0.55, 0.75);
            beam(m, vec3(x, 0., -0.6), vec3(x + 0.03, 0.03, long), 0.05, IRON);
        }
        for z in [-0.4, 0.4] {
            beam(m, vec3(-0.85, 0.04, z), vec3(0.85, 0.06, z), 0.055, IRON);
        }
    });
}
trait Flat {
    fn map_y(&self, y: f32) -> Vec<Vec3>;
}
impl Flat for Vec<Vec2> {
    fn map_y(&self, y: f32) -> Vec<Vec3> {
        self.iter().map(|p| vec3(p.x, y, p.y)).collect()
    }
}
