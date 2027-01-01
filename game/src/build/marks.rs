//! What a building is known by from afar: things that stand on a roof or hang high on a wall.
//!
//! What stands on a roof has y 0 where it meets the roof. Nothing here is in anybody's way.
use super::{crafts::*, joinery::*, material::*, props::*, shape::*};
use glam::{Affine3A, Quat, Vec2, Vec3, vec2, vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const BASALT: u32 = 0x565766;
const BRASS_TIP: u32 = 0x9c7c45;
const COPPER: u32 = 0x5a7d74;

/// Rows of shingles over a field from `a` along `u` and up along `v`.
fn pitch(m: &mut Mason, (a, u, v): (Vec3, Vec3, Vec3), (n, rows): (usize, usize), color: Vec3) {
    let mut out = u.cross(v).normalize();
    if out.y < 0. {
        out = -out;
    }
    let at = |s: f32, t: f32, by: f32| a + u * s + v * t + out * by;
    let thick = 0.06;
    let sheet = |by: f32| {
        [
            at(0., 0., by),
            at(1., 0., by),
            at(1., 1., by),
            at(0., 1., by),
        ]
    };
    m.solid(&sheet(-0.07), &sheet(-0.01), color * 0.5, 0.);
    for row in 0..rows {
        let (t, next) = (row as f32 / rows as f32, (row as f32 + 1.16) / rows as f32);
        let shift = if row % 2 == 0 { 0. } else { 0.5 / n as f32 };
        let mut from = 0.;
        for i in 0..=n {
            let to = ((i as f32 + 1.) / n as f32 - shift).min(1.);
            if to - from < 0.01 {
                continue;
            }
            let color = m.tint(color, 0.05) * if row == 0 { 1.10 } else { 1. };
            let (l, r) = (from + 0.006, to - 0.006);
            let (t, next) = (t - m.random(0., 0.03), next.min(1.));
            let ring = |by: f32, up: f32| {
                [
                    at(l, t, by + up),
                    at(r, t, by + up),
                    at(r, next, by),
                    at(l, next, by),
                ]
            };
            m.solid(&ring(-0.005, 0.), &ring(thick * 0.4, thick), color, 0.);
            from = to;
        }
    }
}
/// A plate that shines, or could.
fn pane(m: &mut Mason, shape: &[Vec2], (back, front): (f32, f32), color: Vec3, glow: f32) {
    let ring = |z: f32| shape.iter().map(|p| p.extend(z)).collect::<Vec<_>>();
    m.solid(&ring(back), &ring(front), color, glow);
}
/// A small roof with its ridge along z.
fn tent(
    m: &mut Mason,
    (half, eave, ridge): Triple,
    (back, front): (f32, f32),
    (n, rows): (usize, usize),
    color: Vec3,
) {
    for side in [-1., 1.] {
        let a = vec3(side * half, eave, back);
        let up = vec3(-side * half, ridge - eave, 0.);
        pitch(m, (a, Vec3::Z * (front - back), up), (n, rows), color);
    }
    let cap = [(-0.13, -0.05), (0.13, -0.05), (0.07, 0.10), (-0.07, 0.10)];
    let cap = cap.map(|(x, y)| vec2(x, ridge + y));
    m.panel(&cap, (back - 0.02, front + 0.04), color * 1.16, 0.);
    // Boards along the front gable.
    for side in [-1., 1.] {
        let edge = [
            vec2(side * (half + 0.02), eave - 0.13),
            vec2(side * (half + 0.02), eave + 0.02),
            vec2(0., ridge + 0.02),
            vec2(0., ridge - 0.13),
        ];
        m.panel(&edge, (front - 0.05, front + 0.05), tone(EDGE), 0.);
    }
}
/// A window that stands out of a roof. Its back runs into the slope.
pub(super) fn dormer(m: &mut Mason, cover: Vec3, noble: Option<Vec3>) {
    let (wide, high, top) = (0.66, 1.18, 1.86);
    let depth = 2.7;
    let wall = noble.map_or(tone(0x8d8272), |_| tone(BASALT) * 0.8);
    let [edge, dark] = [EDGE, DARK].map(|c| noble.unwrap_or(tone(c)));
    let gable = [
        vec2(-wide, -0.35),
        vec2(wide, -0.35),
        vec2(wide, high),
        vec2(0., top),
        vec2(-wide, high),
    ];
    m.panel(&gable, (-depth, 0.), wall, 0.);
    for side in [-1., 1.] {
        let x = side * (wide - 0.05);
        m.block(
            vec3(x - 0.09, -0.35, -0.10),
            vec3(x + 0.09, high + 0.02, 0.06),
            dark,
        );
    }
    m.block(
        vec3(-wide - 0.06, 0.10, -0.1),
        vec3(wide + 0.06, 0.24, 0.13),
        edge,
    );
    m.block(
        vec3(-wide, high - 0.08, -0.1),
        vec3(wide, high + 0.07, 0.07),
        dark,
    );
    // Dark glass: the light of a house is in its rooms.
    let pane = rectangle(vec2(-0.40, 0.24), vec2(0.40, high - 0.08));
    let (glass, glow) = noble.map_or((0x2b3650, 0.), |_| (FIRE, 0.25));
    m.panel(
        &pane,
        (-0.1, if noble.is_some() { 0. } else { 0.02 }),
        tone(glass),
        0.,
    );
    if noble.is_some() {
        self::pane(m, &pane, (-0.05, 0.02), tone(glass), glow);
    }
    for (low, high) in [
        (vec2(-0.03, 0.24), vec2(0.03, high - 0.08)),
        (vec2(-0.40, 0.63), vec2(0.40, 0.69)),
    ] {
        m.panel(&rectangle(low, high), (-0.1, 0.045), edge, 0.);
    }
    tent(
        m,
        (wide + 0.24, high - 0.18, top + 0.10),
        (-depth, 0.24),
        (6, 4),
        cover,
    );
}
/// A wide dormer with its doors open and more hay than fits, under a beam with a rope.
pub(super) fn haydormer(m: &mut Mason) {
    let (wide, high, top) = (1.16, 1.75, 2.62);
    let depth = 3.0;
    let wood = tone(0x76583f);
    let gable = [
        vec2(-wide, -0.7),
        vec2(wide, -0.7),
        vec2(wide, high),
        vec2(0., top),
        vec2(-wide, high),
    ];
    m.panel(&gable, (-depth, -0.40), wood * 0.9, 0.);
    m.panel(&gable, (-0.41, -0.12), tone(0x2c2320), 0.);
    // Boards at both sides and over the opening.
    for i in 0..10 {
        let (a, b) = (i as f32 / 5. - 1., (i + 1) as f32 / 5. - 1.);
        let roof = |x: f32| high + (top - high) * (1. - (x * wide).abs() / wide) - 0.02;
        let low = if a.abs().max(b.abs()) > 0.81 {
            -0.7
        } else {
            1.62
        };
        let (l, r) = (a * wide + 0.008, b * wide - 0.008);
        let board = [
            vec2(l, low),
            vec2(r, low),
            vec2(r, roof(b)),
            vec2(l, roof(a)),
        ];
        let color = m.tint(wood, 0.08);
        m.panel(&board, (-0.13, 0.), color, 0.);
    }
    m.block(vec3(-0.98, 1.54, -0.12), vec3(0.98, 1.70, 0.07), tone(DARK));
    m.block(
        vec3(-1.22, -0.10, -0.12),
        vec3(1.22, 0.05, 0.16),
        tone(EDGE),
    );
    // The leaves of the door lie open against the wind.
    for side in [-1., 1.] {
        let place = Affine3A::from_rotation_translation(
            Quat::from_rotation_y(-side * 1.05),
            vec3(side * 1.02, 0.05, 0.03),
        );
        turned(m, place, |m| {
            for i in 0..3 {
                let x = side * (0.14 + 0.27 * i as f32);
                let color = m.tint(wood * 1.1, 0.07);
                m.block(
                    vec3(x - 0.128, 0., -0.03),
                    vec3(x + 0.128, 1.46, 0.03),
                    color,
                );
            }
            for y in [0.22, 1.12] {
                let (a, b) = (side * 0.02, side * 0.8);
                m.block(
                    vec3(a.min(b), y, -0.05),
                    vec3(a.max(b), y + 0.12, 0.05),
                    tone(DARK),
                );
            }
        });
    }
    bales(m);
    let beam_y = top - 0.28;
    beam(
        m,
        vec3(0., beam_y, -0.6),
        vec3(0., beam_y, 1.25),
        0.17,
        DARK,
    );
    drum(
        m,
        vec3(0., beam_y - 0.30, 1.08),
        (0.12, 0.12, 0.16),
        tone(IRON),
        8,
    );
    beam(
        m,
        vec3(0., beam_y - 0.2, 1.08),
        vec3(0.05, 0.75, 1.10),
        0.045,
        ROPE,
    );
    beam(
        m,
        vec3(0.05, 0.78, 1.10),
        vec3(0.17, 0.64, 1.10),
        0.06,
        IRON,
    );
    tent(
        m,
        (wide + 0.34, high - 0.24, top + 0.13),
        (-depth, 0.52),
        (8, 5),
        tone(0x816d5a),
    );
}
/// Hay that swells out of the opening and hangs over its sill.
fn bales(m: &mut Mason) {
    for (at, size) in [
        (vec3(0., -0.05, 0.10), vec3(0.88, 0.95, 0.80)),
        (vec3(0.05, 0.50, -0.12), vec3(0.72, 0.80, 0.62)),
    ] {
        let place = Affine3A::from_scale_rotation_translation(size, Quat::IDENTITY, at);
        turned(m, place, hay);
    }
    // Loose stalks that hang down.
    for i in 0..16 {
        let x = -0.85 + 1.7 * (i as f32 + m.random(0.1, 0.9)) / 16.;
        let y = m.random(0.10, 0.75);
        let z = 0.52 + 0.1 * (0.5 - (y - 0.4).abs());
        let end = vec3(
            x + m.random(-0.12, 0.12),
            y - m.random(0.30, 0.52),
            z + 0.10,
        );
        beam(
            m,
            vec3(x, y, z - 0.1),
            end,
            0.05,
            if i % 3 == 0 { 0xb79d62 } else { 0x94794a },
        );
    }
}
/// A small house of slats on the ridge, which lets the damp of the hay out.
pub(super) fn louvre(m: &mut Mason) {
    let (x, z, high) = (0.74, 0.60, 1.05);
    m.block(vec3(-x, -1.2, -z), vec3(x, high, z), tone(0x33281f));
    for (sx, sz) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
        let at = vec3(sx * x, 0., sz * z);
        m.block(
            at - vec3(0.08, 1.2, 0.08),
            at + vec3(0.08, high, 0.08),
            tone(DARK),
        );
    }
    for i in 0..4 {
        let y = 0.12 + 0.24 * i as f32;
        let color = m.tint(tone(0x8a6d4e), 0.06);
        for side in [-1., 1.] {
            // Boards that lean outward.
            let slat = |a: Vec3, b: Vec3, out: Vec3| [a, b, b + out, a + out];
            let out = Vec3::Z * side;
            let a = vec3(-x, y, side * z);
            let b = vec3(x, y, side * z);
            let low = slat(a, b, out * 0.13);
            let high = slat(a + Vec3::Y * 0.17, b + Vec3::Y * 0.17, out * 0.03);
            m.solid(&low, &high, color, 0.);
            let out = Vec3::X * side;
            let a = vec3(side * x, y, -z);
            let b = vec3(side * x, y, z);
            let low = slat(a, b, out * 0.13);
            let high = slat(a + Vec3::Y * 0.17, b + Vec3::Y * 0.17, out * 0.03);
            m.solid(&low, &high, color, 0.);
        }
    }
    let quarter = Affine3A::from_rotation_y(FRAC_PI_2);
    turned(m, quarter, |m| {
        let gable = [vec2(-z, high), vec2(z, high), vec2(0., high + 0.62)];
        m.panel(&gable, (-x, x), tone(0x76583f), 0.);
        tent(
            m,
            (z + 0.30, high - 0.22, high + 0.70),
            (-x - 0.24, x + 0.24),
            (5, 3),
            tone(0x816d5a),
        );
    });
}
/// Four sides of a tower that narrows from row to row of half width and height.
fn sides(m: &mut Mason, rows: &[(f32, f32)], n: usize, color: Vec3) {
    // Square towers show their flat sides to the front.
    let grow = if n == 4 { 2f32.sqrt() } else { 1. };
    for w in rows.windows(2) {
        let low = ring(Vec3::Y * w[0].1, w[0].0 * grow, n);
        let high = ring(Vec3::Y * w[1].1, w[1].0.max(0.015) * grow, n);
        for k in 0..n {
            let i = (k + 1) % n;
            let color = m.tint(color, 0.05);
            let inside = Vec3::Y * w[0].1;
            m.face(&[low[k], low[i], high[i], high[k]], inside, color, 0.);
            // A seam on each corner.
            let part = |p: Vec3, by: f32| p + vec3(p.x, 0., p.z).normalize_or_zero() * by;
            let (a, b) = (part(low[k], 0.02), part(high[k], 0.02));
            if a.distance(b) > 0.1 {
                leg(m, a, b, (0.09, 0.05), color * 1.2);
            }
        }
    }
}
/// The tower of a guild: four clocks, an open floor with a bell and a tall roof of copper.
pub(super) fn clocktower(m: &mut Mason) {
    let half = 1.12;
    let square = |half: f32| rectangle(Vec2::splat(-half), Vec2::splat(half));
    m.column(&square(half), (-2.4, 2.1), tone(0xa09684), 0.);
    for (x, z) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
        let at = vec3(x * half, 0., z * half);
        m.block(
            at - vec3(0.13, 2.4, 0.13),
            at + vec3(0.13, 2.1, 0.13),
            tone(DARK),
        );
    }
    for i in 0..4 {
        let turn = Affine3A::from_rotation_y(FRAC_PI_2 * i as f32);
        turned(m, turn, |m| {
            for y in [-0.2, 1.94] {
                let rail = rectangle(vec2(-half + 0.13, y), vec2(half - 0.13, y + 0.16));
                m.panel(&rail, (half - 0.1, half + 0.07), tone(DARK), 0.);
            }
            clock(m, vec3(0., 0.96, half));
        });
    }
    m.drumstone(&square(half + 0.18), (2.1, 2.26), tone(TRIM) * 1.05, 0.04);
    m.drumstone(&square(half + 0.32), (2.26, 2.44), tone(TRIM) * 1.2, 0.05);
    // The floor of the bell.
    for (x, z) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
        let at = vec3(x * 0.92, 0., z * 0.92);
        m.block(
            at + vec3(-0.13, 2.44, -0.13),
            at + vec3(0.13, 3.72, 0.13),
            tone(DARK),
        );
    }
    for i in 0..4 {
        turned(m, Affine3A::from_rotation_y(FRAC_PI_2 * i as f32), |m| {
            m.block(vec3(-0.8, 2.74, 0.88), vec3(0.8, 2.85, 0.98), tone(EDGE));
            for x in [-0.5, 0., 0.5] {
                m.block(
                    vec3(x - 0.05, 2.44, 0.89),
                    vec3(x + 0.05, 2.74, 0.97),
                    tone(EDGE),
                );
            }
            // Curved braces under the roof.
            for side in [-1., 1.] {
                let brace = [
                    vec2(side * 0.80, 3.2),
                    vec2(side * 0.80, 3.62),
                    vec2(side * 0.32, 3.62),
                ];
                m.panel(&brace, (0.87, 0.97), tone(DARK), 0.);
            }
        });
    }
    let rows: [(f32, f32); 5] = [
        (0.46, 2.78),
        (0.40, 2.86),
        (0.30, 3.10),
        (0.22, 3.34),
        (0.07, 3.44),
    ];
    lathe(m, Vec3::ZERO, 10, &rows, 0., &|_, _| tone(GILT));
    m.drumstone(&square(1.12), (3.62, 3.76), tone(DARK), 0.03);
    let rows = [(1.46, 3.70), (1.02, 4.12), (0.72, 4.75), (0.02, 6.6)];
    sides(m, &rows, 4, tone(COPPER));
    ball(m, Vec3::Y * 6.62, 0.15, &|_, _, _| tone(GILT) * 1.15);
    drum(m, Vec3::Y * 6.7, (0.035, 0.02, 0.6), tone(GILT), 6);
}
fn clock(m: &mut Mason, at: Vec3) {
    let round = |r: f32, n: usize| -> Vec<Vec2> {
        (0..n)
            .map(|i| Vec2::from_angle(TAU * (i as f32 + 0.5) / n as f32) * r)
            .collect()
    };
    turned(m, Affine3A::from_translation(at), |m| {
        m.panel(&round(0.80, 16), (-0.05, 0.08), tone(GILT), 0.);
        m.panel(&round(0.68, 16), (-0.05, 0.10), tone(0xbdb49c), 0.);
        for i in 0..12 {
            let d = Vec2::from_angle(TAU * i as f32 / 12.);
            let (a, b) = (d * if i % 3 == 0 { 0.44 } else { 0.52 }, d * 0.63);
            let side = d.perp() * if i % 3 == 0 { 0.045 } else { 0.028 };
            m.panel(
                &[a - side, b - side, b + side, a + side],
                (0.05, 0.115),
                tone(0x2f2b33),
                0.,
            );
        }
        // Ten past nine or so. It has been that for years.
        for (angle, long, wide) in [(2.45f32, 0.36, 0.055), (0.62, 0.56, 0.04)] {
            let d = Vec2::from_angle(angle);
            let side = d.perp() * wide;
            let hand = [
                -d * 0.1 - side * 0.6,
                d * long * 0.7 - side,
                d * long,
                d * long * 0.7 + side,
                -d * 0.1 + side * 0.6,
            ];
            m.panel(&hand, (0.05, 0.13 + wide * 0.2), tone(0x2f2b33), 0.);
        }
    });
}
/// A tall roof with eight sides for a round tower or the corner of a dark house.
pub(super) fn spire(m: &mut Mason) {
    let dark = tone(0x43465a);
    let wall = tone(BASALT);
    m.column(&eight(0.94), (-3.2, 1.1), wall, 0.);
    for i in 0..8 {
        turned(m, Affine3A::from_rotation_y(TAU * i as f32 / 8.), |m| {
            let slit = [
                vec2(-0.15, -0.1),
                vec2(0.15, -0.1),
                vec2(0.15, 0.5),
                vec2(0., 0.82),
                vec2(-0.15, 0.5),
            ];
            let glow = i % 4 == 1;
            let color = tone(if glow { FIRE } else { 0x232a3f });
            pane(m, &slit, (0.6, 0.885), color, if glow { 0.30 } else { 0. });
            m.block(vec3(-0.24, -0.24, 0.8), vec3(0.24, -0.1, 0.98), wall * 1.25);
        });
    }
    m.drumstone(&eight(1.08), (1.02, 1.2), wall * 1.25, 0.05);
    let rows: [(f32, f32); 5] = [
        (1.24, 1.16),
        (0.98, 1.62),
        (0.74, 2.5),
        (0.45, 3.9),
        (0.03, 6.1),
    ];
    let mut from = rows[0];
    // Bands of scales, each a little over the one below.
    for w in rows.windows(2) {
        let n = ((w[1].1 - w[0].1) / 0.42_f32).round().max(1.) as usize;
        for i in 0..n {
            let k = (i + 1) as f32 / n as f32;
            let to = (
                w[0].0 + (w[1].0 - w[0].0) * k,
                w[0].1 + (w[1].1 - w[0].1) * k,
            );
            let (low, high) = (
                ring(Vec3::Y * from.1, from.0 + 0.05, 8),
                ring(Vec3::Y * to.1, to.0, 8),
            );
            for k in 0..8 {
                let j = (k + 1) % 8;
                let color = m.tint(dark, 0.09);
                m.face(
                    &[low[k], low[j], high[j], high[k]],
                    Vec3::Y * from.1,
                    color,
                    0.,
                );
            }
            from = to;
        }
    }
    drum(m, Vec3::Y * 6.02, (0.05, 0.03, 0.9), tone(IRON), 6);
    ball(m, Vec3::Y * 6.35, 0.12, &|_, _, _| tone(IRON) * 1.5);
}
/// An eight-sided shaft that widens into a lit lantern room under a needle of scales, with four
/// pinnacles on its rim.
pub(super) fn needle(m: &mut Mason) {
    let (wall, stone, roof) = (tone(0x3f3f4b), tone(0x8b8880), tone(0x4c516a));
    let shaft = 10.4_f32;
    let mut y = -6.5_f32;
    while y < shaft - 0.01 {
        let to = (y + 0.86).min(shaft);
        let color = m.tint(wall, 0.06);
        m.column(&eight(2.12), (y, to), color, 0.);
        y = to;
    }
    // Pale edges draw it long.
    for p in eight(2.10) {
        let mut y = 0_f32;
        while y < shaft - 0.1 {
            let high = m.random(0.7, 1.1);
            let half = 0.13 + m.random(0., 0.05);
            let color = m.tint(stone, 0.05) * 0.86;
            let (low, to) = (vec3(p.x - half, y, p.y - half), (y + high).min(shaft));
            m.block(low, vec3(p.x + half, to - 0.02, p.y + half), color);
            y += high;
        }
    }
    turned(m, Affine3A::from_translation(Vec3::Y * 4.), |m| {
        crown(m, wall, stone, roof)
    });
}
/// The lantern room of that tower and its point.
fn crown(m: &mut Mason, wall: Vec3, stone: Vec3, roof: Vec3) {
    for (r, low, high) in [(2.34, 6.1, 6.45), (2.56, 6.45, 6.75), (2.78, 6.75, 7.05)] {
        m.drumstone(&eight(r), (low, high), stone * (0.8 + 0.08 * r), 0.06);
    }
    m.column(&eight(2.22), (7., 10.3), wall * 1.08, 0.);
    m.drumstone(&eight(2.62), (10.2, 10.5), stone, 0.06);
    for i in 0..8 {
        turned(m, Affine3A::from_rotation_y(TAU * i as f32 / 8.), |m| {
            // The flat side of an eight lies nearer than its corners.
            let z = 2.22 * (PI / 8.).cos();
            let arch = |w: f32, low: f32, high: f32| {
                [
                    vec2(-w, low),
                    vec2(w, low),
                    vec2(w, high - w * 1.5),
                    vec2(0., high),
                    vec2(-w, high - w * 1.5),
                ]
            };
            m.panel(&arch(0.60, 7.3, 10.15), (z - 0.2, z + 0.10), stone, 0.);
            pane(m, &arch(0.42, 7.5, 9.85), (z, z + 0.13), tone(FIRE), 0.34);
            m.block(vec3(-0.04, 7.5, z), vec3(0.04, 9.7, z + 0.17), stone * 0.7);
            m.block(
                vec3(-0.42, 8.55, z),
                vec3(0.42, 8.63, z + 0.17),
                stone * 0.7,
            );
            if i % 2 == 0 {
                let slit = arch(0.13, 1.2 + 1.3 * (i / 2) as f32, 2.5 + 1.3 * (i / 2) as f32);
                pane(m, &slit, (z - 0.2, z - 0.08), tone(0x232a3f), 0.);
            }
        });
    }
    for i in 0..4 {
        let at = Vec2::from_angle(TAU * (i as f32 + 0.5) / 4.) * 2.5;
        let place = Affine3A::from_translation(vec3(at.x, 9.9, at.y));
        turned(m, place, |m| pinnacle(m));
    }
    let rows: [(f32, f32); 6] = [
        (2.72, 10.45),
        (2.16, 11.2),
        (1.62, 13.0),
        (1.06, 15.8),
        (0.52, 19.0),
        (0.05, 22.4),
    ];
    let mut from = rows[0];
    for w in rows.windows(2) {
        let n = ((w[1].1 - w[0].1) / 0.62_f32).round().max(1.) as usize;
        for i in 0..n {
            let k = (i + 1) as f32 / n as f32;
            let to = (
                w[0].0 + (w[1].0 - w[0].0) * k,
                w[0].1 + (w[1].1 - w[0].1) * k,
            );
            let low = ring(Vec3::Y * from.1, from.0 + 0.07, 8);
            let high = ring(Vec3::Y * to.1, to.0, 8);
            for a in 0..8 {
                let b = (a + 1) % 8;
                // Two scales side by side, as long as there is room.
                let parts = if from.0 > 0.9 { 2 } else { 1 };
                for c in 0..parts {
                    let [s, t] = [c, c + 1].map(|c| c as f32 / parts as f32);
                    let quad = [
                        low[a].lerp(low[b], s),
                        low[a].lerp(low[b], t),
                        high[a].lerp(high[b], t),
                        high[a].lerp(high[b], s),
                    ];
                    let color = m.tint(roof, 0.09);
                    m.face(&quad, Vec3::Y * from.1, color, 0.);
                }
            }
            from = to;
        }
    }
    // Pale lead on the edges, so that the point stands off from the roofs behind it.
    for w in rows.windows(2) {
        let (low, high) = (
            ring(Vec3::Y * w[0].1, w[0].0 + 0.05, 8),
            ring(Vec3::Y * w[1].1, w[1].0 + 0.03, 8),
        );
        for i in 0..8 {
            leg(m, low[i], high[i], (0.16, 0.13), stone * 0.72);
        }
    }
    drum(m, Vec3::Y * 22.2, (0.07, 0.04, 1.6), tone(IRON), 6);
    ball(m, Vec3::Y * 22.7, 0.2, &|_, _, _| tone(BRASS_TIP));
}
/// A square post of stone with a steep point, for the ends of a ridge.
pub(super) fn pinnacle(m: &mut Mason) {
    let stone = tone(0x8b8880);
    let square = |r: f32| rectangle(Vec2::splat(-r), Vec2::splat(r)).to_vec();
    m.column(&square(0.30), (-1.6, 0.85), stone * 0.9, 0.);
    m.drumstone(&square(0.42), (0.78, 0.98), stone * 1.08, 0.05);
    m.solid(
        &square(0.32)
            .iter()
            .map(|p| vec3(p.x, 0.96, p.y))
            .collect::<Vec<_>>(),
        &square(0.04)
            .iter()
            .map(|p| vec3(p.x, 2.75, p.y))
            .collect::<Vec<_>>(),
        stone,
        0.,
    );
    ball(m, Vec3::Y * 2.8, 0.13, &|_, _, _| stone * 1.05);
}
/// Eight petals of old glass round a boss, in a ring of pale stone.
pub(super) fn rose(m: &mut Mason) {
    let stone = tone(0x8b8880);
    let at = |r: f32, a: f32| Vec2::from_angle(a) * r;
    let n = 16;
    for i in 0..n {
        let [a, b] = [i, i + 1].map(|k| TAU * k as f32 / n as f32);
        let ring = [at(1.36, a), at(1.36, b), at(1.72, b), at(1.72, a)];
        let color = m.tint(stone, 0.06);
        m.panel(&ring, (-0.2, 0.2), color, 0.);
    }
    for i in 0..8 {
        let a = TAU * i as f32 / 8.;
        let glass = [
            at(0.3, a),
            at(1.38, a),
            at(1.40, a + 0.39),
            at(1.38, a + 0.785),
        ];
        let glass: Vec<_> = glass.into_iter().chain([at(0.3, a + 0.785)]).collect();
        let color = tone([0xd9813a, 0xb8432e][i % 2]);
        pane(m, &glass, (-0.05, 0.05), color, 0.30);
        let side = at(1., a).perp() * 0.06;
        let bar = [
            at(0.2, a) - side,
            at(1.4, a) - side,
            at(1.4, a) + side,
            at(0.2, a) + side,
        ];
        m.panel(&bar, (-0.1, 0.13), stone * 0.9, 0.);
    }
    m.panel(&eight(0.36), (-0.12, 0.17), stone, 0.);
}
fn eight(r: f32) -> Vec<Vec2> {
    (0..8)
        .map(|i| Vec2::from_angle(TAU * (i as f32 + 0.5) / 8.) * r)
        .collect()
}
/// What a weather vane shows. It turns above the ridge on a rod.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Vane {
    Cock,
    Ship,
    Fish,
}
pub(super) fn vane(m: &mut Mason, of: Vane) {
    let iron = tone(IRON) * 1.15;
    drum(m, Vec3::Y * -0.3, (0.16, 0.08, 0.5), iron, 8);
    let foot = if of == Vane::Fish { 0.9 } else { 1.5 };
    drum(m, Vec3::Y * 0.1, (0.045, 0.035, foot - 0.1), iron, 6);
    let half = 0.045;
    let mut plate = |points: &[(f32, f32)], color: Vec3, by: f32| {
        let shape: Vec<Vec2> = points.iter().map(|&(x, y)| vec2(x, y + foot)).collect();
        m.panel(&shape, (-half - by, half + by), color, 0.);
    };
    let gilt = tone(GILT);
    match of {
        Vane::Cock => {
            plate(
                &[(-0.85, -0.03), (0.75, -0.03), (0.75, 0.03), (-0.85, 0.03)],
                iron,
                0.,
            );
            plate(&[(0.70, -0.14), (0.98, 0.), (0.70, 0.14)], iron, 0.005);
            plate(
                &[(-0.95, -0.14), (-0.72, -0.04), (-0.72, 0.04), (-0.95, 0.14)],
                iron,
                0.005,
            );
            // Body, breast, neck, head, comb, beak and three feathers.
            plate(
                &[(-0.06, 0.02), (0.06, 0.02), (0.08, 0.26), (-0.08, 0.26)],
                iron,
                0.,
            );
            plate(
                &[
                    (-0.30, 0.42),
                    (-0.10, 0.22),
                    (0.16, 0.24),
                    (0.32, 0.42),
                    (0.26, 0.62),
                    (-0.20, 0.58),
                ],
                gilt,
                0.01,
            );
            plate(
                &[(0.08, 0.52), (0.32, 0.44), (0.36, 0.82), (0.20, 0.88)],
                gilt * 1.1,
                0.02,
            );
            plate(
                &[
                    (0.18, 0.80),
                    (0.38, 0.80),
                    (0.40, 0.96),
                    (0.28, 1.02),
                    (0.18, 0.96),
                ],
                gilt * 1.1,
                0.03,
            );
            plate(
                &[(0.38, 0.84), (0.54, 0.86), (0.39, 0.94)],
                tone(0x8a6a34),
                0.,
            );
            plate(
                &[(0.16, 0.98), (0.40, 0.98), (0.36, 1.14), (0.18, 1.12)],
                tone(0x8f3b30),
                0.,
            );
            for (x, y) in [(-0.62, 0.98), (-0.74, 0.76), (-0.70, 0.52)] {
                plate(
                    &[(-0.14, 0.38), (-0.12, 0.58), (x, y), (x - 0.06, y - 0.16)],
                    gilt * 0.86,
                    y * 0.01,
                );
            }
        }
        Vane::Ship => {
            plate(
                &[(-0.95, 0.24), (-0.60, 0.), (0.55, 0.), (0.95, 0.30)],
                tone(0x6b4a35),
                0.05,
            );
            plate(
                &[(-0.98, 0.23), (-0.52, 0.16), (-0.52, 0.42), (-0.98, 0.46)],
                tone(0x7d5a40),
                0.06,
            );
            for (x, tall, wide) in [(-0.34, 1.34, 0.24), (0.24, 1.60, 0.32)] {
                plate(
                    &[
                        (x - 0.03, 0.1),
                        (x + 0.03, 0.1),
                        (x + 0.02, tall),
                        (x - 0.02, tall),
                    ],
                    iron,
                    0.,
                );
                let (low, mid, high) = (0.42, 0.42 + (tall - 0.5) * 0.55, tall - 0.08);
                plate(
                    &[
                        (x - wide, low),
                        (x + wide, low),
                        (x + wide * 1.1, low + 0.12),
                        (x + wide * 0.86, mid),
                        (x - wide * 0.86, mid),
                    ],
                    tone(0xaba08a),
                    0.012,
                );
                plate(
                    &[
                        (x - wide * 0.80, mid + 0.05),
                        (x + wide * 0.86, mid + 0.05),
                        (x + wide * 0.6, high),
                        (x - wide * 0.6, high),
                    ],
                    tone(0xaba08a) * 0.92,
                    0.012,
                );
            }
            plate(
                &[(0.85, 0.28), (1.34, 0.56), (1.32, 0.61), (0.85, 0.36)],
                iron,
                0.,
            );
            plate(
                &[(0.26, 1.60), (0.62, 1.70), (0.26, 1.80)],
                tone(0x8f3b30),
                0.,
            );
        }
        Vane::Fish => {
            // Carved of boards and as long as a man, belly pale, back dark.
            let grey = tone(0x5d7078);
            plate(
                &[
                    (-0.78, 0.40),
                    (-0.30, 0.06),
                    (0.46, 0.04),
                    (0.98, 0.36),
                    (0.98, 0.42),
                    (-0.78, 0.50),
                ],
                tone(0xa39c8c),
                0.07,
            );
            plate(
                &[
                    (-0.78, 0.46),
                    (0.98, 0.40),
                    (0.66, 0.70),
                    (0.10, 0.88),
                    (-0.42, 0.72),
                ],
                grey,
                0.08,
            );
            plate(
                &[(0.62, 0.20), (0.98, 0.34), (0.98, 0.44), (0.62, 0.68)],
                grey * 0.8,
                0.10,
            );
            plate(
                &[(-0.66, 0.42), (-0.66, 0.54), (-1.30, 0.98), (-1.18, 0.52)],
                grey * 0.82,
                0.03,
            );
            plate(
                &[(-0.66, 0.40), (-0.66, 0.50), (-1.18, 0.46), (-1.26, 0.02)],
                grey * 0.82,
                0.02,
            );
            plate(
                &[(-0.24, 0.76), (0.34, 0.82), (0.10, 1.12), (-0.30, 1.04)],
                grey * 0.82,
                0.02,
            );
            plate(
                &[(-0.02, 0.10), (0.26, 0.08), (0.02, -0.14), (-0.14, -0.10)],
                grey * 0.82,
                0.05,
            );
            plate(
                &[
                    (0.70, 0.46),
                    (0.78, 0.44),
                    (0.82, 0.51),
                    (0.75, 0.57),
                    (0.68, 0.53),
                ],
                tone(0xc9bfa2),
                0.12,
            );
        }
    }
}
/// Feet of iron and a frame that hold a large sign over the slope of a roof.
fn frame(m: &mut Mason, wide: f32, high: f32) {
    for side in [-1., 1.] {
        let x = side * wide;
        beam(m, vec3(x, -0.6, -0.05), vec3(x, high, -0.05), 0.12, DARK);
        beam(
            m,
            vec3(x, high * 0.7, -0.08),
            vec3(x, 0.55, -1.2),
            0.09,
            DARK,
        );
    }
    beam(
        m,
        vec3(-wide - 0.25, high * 0.55, -0.05),
        vec3(wide + 0.25, high * 0.55, -0.05),
        0.12,
        DARK,
    );
}
/// A smith's hammer, taller than the smith, leaning over an anvil.
pub(super) fn hammer(m: &mut Mason) {
    frame(m, 0.62, 1.5);
    let iron = tone(0x6a7078);
    // The anvil.
    let mut plate = |points: &[(f32, f32)], (back, front): (f32, f32), color: Vec3| {
        m.boss(
            &points.iter().map(|p| Vec2::from(*p)).collect::<Vec<_>>(),
            (back, front),
            color,
            0.03,
        );
    };
    plate(
        &[(-0.52, 0.02), (0.52, 0.02), (0.40, 0.22), (-0.40, 0.22)],
        (0.02, 0.42),
        iron * 0.75,
    );
    plate(
        &[(-0.24, 0.18), (0.24, 0.18), (0.24, 0.48), (-0.24, 0.48)],
        (0.06, 0.38),
        iron * 0.7,
    );
    plate(
        &[
            (-0.46, 0.44),
            (0.62, 0.44),
            (0.62, 0.74),
            (-0.50, 0.74),
            (-1.02, 0.70),
        ],
        (0.02, 0.42),
        iron * 0.95,
    );
    turned(
        m,
        Affine3A::from_rotation_translation(Quat::from_rotation_z(-0.42), vec3(-0.10, 0.80, 0.20)),
        |m| {
            // Its head stands on the anvil, the handle points up.
            let head = [
                vec2(-0.50, 0.12),
                vec2(0.50, 0.02),
                vec2(0.50, 0.56),
                vec2(-0.50, 0.50),
            ];
            m.boss(&head, (-0.24, 0.24), iron * 1.15, 0.07);
            for x in [-0.34, 0.34] {
                let band = rectangle(vec2(x - 0.06, 0.04), vec2(x + 0.06, 0.56));
                m.panel(&band, (-0.255, 0.255), tone(GILT), 0.);
            }
            let wood = tone(0x8a6644);
            leg(
                m,
                vec3(0., 0.45, 0.),
                vec3(0., 2.05, 0.),
                (0.19, 0.15),
                wood,
            );
            for y in [1.45, 1.62, 1.79] {
                m.block(vec3(-0.1, y, -0.1), vec3(0.1, y + 0.1, 0.1), tone(0x5a3f33));
            }
        },
    );
}
/// The blade of a saw, high over the roof of the mill.
pub(super) fn sawblade(m: &mut Mason) {
    frame(m, 0.66, 1.6);
    let at = vec3(0., 1.35, 0.12);
    let steel = tone(0x7f878d);
    turned(m, Affine3A::from_translation(at), |m| {
        let n = 20;
        let on = |i: f32, r: f32| Vec2::from_angle(-TAU * i / n as f32) * r;
        for i in 0..n {
            let i = i as f32;
            let tooth = [on(i, 1.02), on(i + 0.12, 1.28), on(i + 1., 1.02)];
            m.panel(&tooth, (-0.04, 0.04), steel * 1.2, 0.);
        }
        let round = |r: f32| (0..n).map(|i| on(i as f32, r)).collect::<Vec<_>>();
        m.panel(&round(1.03), (-0.05, 0.05), steel, 0.);
        m.panel(&round(0.80), (-0.06, 0.06), steel * 0.88, 0.);
        m.panel(&round(0.34), (-0.10, 0.10), tone(0x8f3b30), 0.);
        m.panel(&round(0.12), (-0.16, 0.16), tone(IRON), 0.);
    });
}
/// A horseshoe as high as a door, points up, so that the luck stays in.
pub(super) fn horseshoe(m: &mut Mason) {
    frame(m, 0.58, 1.3);
    let iron = tone(0x74777c);
    let n = 12;
    let at = |i: usize, r: f32| {
        let a = -FRAC_PI_2 - 2.55 + 5.1 * i as f32 / n as f32;
        let squeeze = vec2(0.86, 1.);
        Vec2::from_angle(a) * r * squeeze + vec2(0., 1.02)
    };
    for i in 0..n {
        let part = [at(i, 0.52), at(i, 0.92), at(i + 1, 0.92), at(i + 1, 0.52)];
        m.panel(&part, (0.04, 0.24), iron, 0.);
        if i % 2 == 1 && i != 5 {
            let p = (at(i, 0.73) + at(i + 1, 0.73)) / 2.;
            m.panel(
                &rectangle(p - 0.06, p + 0.06),
                (0.1, 0.275),
                tone(0x2f2b33),
                0.,
            );
        }
    }
    for i in [0, n] {
        let p = at(i, 0.72);
        m.panel(
            &rectangle(p - vec2(0.24, 0.1), p + vec2(0.24, 0.1)),
            (0.03, 0.28),
            iron * 1.2,
            0.,
        );
    }
}
/// Gable boards that cross over the end of the ridge, with the antlers of an old stag.
pub(super) fn antlers(m: &mut Mason) {
    for side in [-1., 1.] {
        let board = [
            vec2(-side * 0.62, -0.62),
            vec2(-side * 0.36, -0.72),
            vec2(side * 0.72, 0.62),
            vec2(side * 0.50, 0.78),
        ];
        m.panel(
            &board,
            (-0.02 + 0.07 * side, 0.08 + 0.07 * side),
            tone(EDGE) * 1.1,
            0.,
        );
    }
    let skull = [
        vec2(-0.13, 0.02),
        vec2(0., -0.40),
        vec2(0.13, 0.02),
        vec2(0.17, 0.26),
        vec2(-0.17, 0.26),
    ];
    m.boss(&skull, (0.12, 0.40), tone(0xb3a78e), 0.05);
    let bone = 0xb8aa8c;
    for side in [-1., 1.] {
        let p = |x: f32, y: f32, z: f32| vec3(side * x, y, 0.26 + z);
        let main = [
            p(0.12, 0.22, 0.),
            p(0.45, 0.46, 0.05),
            p(0.80, 0.86, 0.1),
            p(0.86, 1.36, 0.06),
            p(0.68, 1.78, 0.),
        ];
        for (i, w) in main.windows(2).enumerate() {
            beam(m, w[0], w[1], 0.19 - 0.025 * i as f32, bone);
        }
        for (i, tip) in [
            (1, p(0.36, 0.92, 0.22)),
            (2, p(1.18, 1.12, 0.2)),
            (3, p(1.24, 1.66, 0.12)),
            (3, p(0.50, 1.50, 0.2)),
        ] {
            leg(m, main[i], tip, (0.14, 0.04), tone(bone) * 1.08);
        }
    }
}
/// A long narrow flag of two points on a rod.
pub(super) fn pennant(m: &mut Mason, color: Vec3) {
    drum(m, Vec3::Y * -0.3, (0.10, 0.06, 0.4), tone(IRON), 6);
    drum(m, Vec3::ZERO, (0.045, 0.03, 2.3), tone(DARK), 6);
    ball(m, Vec3::Y * 2.34, 0.09, &|_, _, _| tone(GILT));
    let wave = |u: f32| 0.13 * (u * 6.5).sin() * u.sqrt();
    for (up, gilt, out) in [(1., false), (-1., false), (1., true)]
        .into_iter()
        .flat_map(|(u, g)| [(u, g, 1.), (u, g, -1.)])
    {
        let color = if gilt { tone(GILT) } else { color };
        cloth(
            m,
            (7, 1),
            Vec3::Z * out,
            &|u, v| {
                // Two tails with a cut between them, and a gilt band at the rod.
                let long = if gilt { 0.16 } else { 1.75 };
                let from = 1.92;
                let edge = 0.30 * (1. - 0.55 * u);
                let slit = 0.20 * ((u - 0.55) / 0.45).max(0.);
                let y = if gilt {
                    0.30 * (1. - 2. * v)
                } else {
                    up * (slit * (1. - v) * 0.6 + edge * v)
                };
                let x = 0.04 + long * u;
                let z = wave(x / 1.79) + out * if gilt { 0.02 } else { 0.006 };
                vec3(x, from + y - 0.10 * (x / 1.79).powi(2), z)
            },
            &|_, _| color,
        );
    }
}
/// The great lantern on the ridge that calls the ferry over at night.
pub(super) fn ferrylight(m: &mut Mason) {
    for (x, z) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
        beam(
            m,
            vec3(x * 0.62, -0.75, z * 0.62),
            vec3(x * 0.30, 0.95, z * 0.30),
            0.12,
            DARK,
        );
    }
    let square = |half: f32| rectangle(Vec2::splat(-half), Vec2::splat(half));
    m.drumstone(&square(0.52), (0.90, 1.02), tone(EDGE), 0.03);
    m.column(&square(0.27), (1.02, 1.78), tone(FIRE), 0.);
    for i in 0..4 {
        turned(m, Affine3A::from_rotation_y(FRAC_PI_2 * i as f32), |m| {
            let glass = rectangle(vec2(-0.30, 1.06), vec2(0.30, 1.74));
            pane(m, &glass, (0.2, 0.345), tone(FIRE), 0.55);
            m.block(vec3(0.30, 1.02, 0.30), vec3(0.40, 1.80, 0.40), tone(IRON));
            m.block(vec3(-0.30, 1.37, 0.33), vec3(0.30, 1.42, 0.37), tone(IRON));
        });
    }
    let rows = [(0.58, 1.78), (0.34, 2.06), (0.10, 2.34)];
    sides(m, &rows, 4, tone(COPPER));
    m.drumstone(&square(0.10), (2.30, 2.44), tone(IRON), 0.02);
}
/// A copper kettle for a whole yard, with its lid and a curl for a spout.
pub(super) fn kettle(m: &mut Mason) {
    for a in [0.4f32, 2.5, 4.6] {
        let d = Vec2::from_angle(a);
        beam(
            m,
            vec3(d.x * 0.75, -0.7, d.y * 0.75),
            vec3(d.x * 0.42, 0.28, d.y * 0.42),
            0.12,
            IRON,
        );
    }
    let copper = tone(0x9a6242);
    let rows = [
        (0.30, 0.14),
        (0.62, 0.28),
        (0.80, 0.58),
        (0.76, 0.88),
        (0.52, 1.10),
        (0.46, 1.16),
        (0.50, 1.20),
        (0.30, 1.34),
        (0.08, 1.40),
    ];
    lathe(m, Vec3::ZERO, 14, &rows, 0., &|row, _| {
        if row == 5 { copper * 0.7 } else { copper }
    });
    ball(m, Vec3::Y * 1.46, 0.10, &|_, _, _| tone(GILT));
    let spout = [
        vec3(0.70, 0.50, 0.),
        vec3(1.05, 0.66, 0.),
        vec3(1.14, 1.00, 0.),
        vec3(1.34, 1.14, 0.),
    ];
    for (i, w) in spout.windows(2).enumerate() {
        leg(
            m,
            w[0],
            w[1],
            (0.30 - 0.06 * i as f32, 0.24 - 0.06 * i as f32),
            copper * 0.92,
        );
    }
    let mut last = vec3(-0.62, 1.0, 0.);
    for i in 1..=7 {
        let a = PI - PI * i as f32 / 7.;
        let next = vec3(0.62 * a.cos(), 1.0 + 0.86 * a.sin(), 0.);
        beam(m, last, next, 0.09, IRON);
        last = next;
    }
}
/// A hide laced into a frame of poles. Its back is at z 0 and its middle at y 0.
pub(super) fn pelt(m: &mut Mason) {
    let pole = 0x6b4f3a;
    for side in [-1., 1.] {
        beam(
            m,
            vec3(side * 0.62, -0.92, 0.08),
            vec3(side * 0.56, 0.95, 0.08),
            0.08,
            pole,
        );
        beam(
            m,
            vec3(-0.78, side * 0.76, 0.12),
            vec3(0.78, side * 0.80, 0.12),
            0.08,
            pole,
        );
    }
    let hide = tone(0xa58a68);
    let shape = [
        (-0.20, -0.62),
        (0.20, -0.62),
        (0.44, -0.30),
        (0.40, 0.34),
        (0.16, 0.60),
        (-0.16, 0.60),
        (-0.40, 0.34),
        (-0.44, -0.30),
    ]
    .map(Vec2::from);
    m.boss(&shape, (0.05, 0.14), hide, 0.03);
    let back = inset(&shape, 0.16);
    m.boss(&back, (0.05, 0.155), tone(0x7b5a40), 0.01);
    for (x, y) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
        // The legs, drawn to the corners.
        let leg = [
            vec2(x * 0.30, y * 0.42),
            vec2(x * 0.40, y * 0.24),
            vec2(x * 0.60, y * 0.60),
            vec2(x * 0.48, y * 0.70),
        ];
        m.panel(&leg, (0.06, 0.135), hide * 0.94, 0.);
        beam(
            m,
            vec3(x * 0.52, y * 0.64, 0.1),
            vec3(x * 0.61, y * 0.78, 0.1),
            0.03,
            ROPE,
        );
    }
}
/// Bundles of herbs on a pole, two metres along x, their heads down.
pub(super) fn herbs(m: &mut Mason) {
    beam(
        m,
        vec3(-0.98, 0., 0.20),
        vec3(0.98, 0., 0.20),
        0.07,
        0x6b4f3a,
    );
    for x in [-0.86, 0.86] {
        beam(m, vec3(x, 0.02, 0.), vec3(x, 0.02, 0.24), 0.07, DARK);
    }
    let colors = [0x6f7f4a, 0x8a7a9c, 0x7d8a4a, 0xa08a4e, 0x5f7650, 0x93604f];
    for i in 0..7 {
        let x = -0.75 + 0.25 * i as f32;
        let color = m.tint(tone(colors[(i * 5 + 2) % 6]), 0.08);
        let long = m.random(0.50, 0.78);
        let lean = m.random(-0.04, 0.04);
        beam(m, vec3(x, 0.02, 0.2), vec3(x, -0.14, 0.2), 0.05, ROPE);
        let at = |y: f32| vec3(x + lean * y, -0.12 - y * long, 0.2);
        let row = |y: f32, r: f32, shift: f32| -> Vec<Vec3> {
            (0..6)
                .map(|k| at(y) + (Quat::from_rotation_y(shift + TAU * k as f32 / 6.) * Vec3::X) * r)
                .collect()
        };
        m.solid(&row(0.45, 0.095, 0.), &row(0., 0.04, 0.), color * 0.8, 0.);
        m.solid(&row(1., 0.05, 0.3), &row(0.42, 0.135, 0.3), color, 0.);
        for k in 0..4 {
            let d = Quat::from_rotation_y(TAU * k as f32 / 4. + 0.5) * Vec3::X;
            let end = m.random(0.95, 1.12);
            leg(
                m,
                at(0.6) + d * 0.08,
                at(end) + d * 0.11,
                (0.08, 0.02),
                color * 1.16,
            );
        }
    }
}
/// What is left of the great window of the abbey: tall, pointed, and with some of its glass.
/// Its middle is at x 0 and it is seen from both sides.
pub(super) fn tracery(m: &mut Mason) {
    let stone = tone(0x8f8c84);
    let half = 1.14;
    let spring = 3.2;
    // Two arcs that meet in a point.
    let arc = |t: f32, side: f32, out: f32| {
        let r = 2. * half;
        let a = t * PI / 3.;
        vec2(
            side * (half - r + (r + out) * a.cos()),
            spring + (r + out) * a.sin(),
        )
    };
    let n = 6;
    for side in [-1., 1.] {
        for i in 0..5 {
            let (a, b) = (-0.1 + 0.66 * i as f32, 0.545 + 0.66 * i as f32);
            let x = [half, half + 0.40 + if i % 2 == 0 { 0.09 } else { 0. }].map(|x| side * x);
            let stone = m.tint(stone, 0.06);
            let block = rectangle(vec2(x[0].min(x[1]), a), vec2(x[0].max(x[1]), b.min(spring)));
            m.boss(&block, (-0.36, 0.36), stone, 0.05);
        }
        // The left shoulder has fallen.
        for i in 0..if side < 0. { 3 } else { n } {
            let (a, b) = (i as f32 / n as f32, (i as f32 + 0.96) / n as f32);
            let part = [
                arc(a, side, 0.),
                arc(b, side, 0.),
                arc(b, side, 0.42),
                arc(a, side, 0.42),
            ];
            let stone = m.tint(stone, 0.06);
            m.boss(&part, (-0.33, 0.33), stone, 0.05);
        }
    }
    // Three narrow lights between two posts.
    let post = 0.36;
    m.block(
        vec3(-post - 0.06, 0., -0.12),
        vec3(-post + 0.06, 3.0, 0.12),
        stone * 1.08,
    );
    m.block(
        vec3(post - 0.06, 0., -0.12),
        vec3(post + 0.06, 4.6, 0.12),
        stone * 1.08,
    );
    m.block(
        vec3(-half, -0.1, -0.31),
        vec3(half, 0.75, 0.31),
        stone * 0.94,
    );
    m.block(
        vec3(-half, 0.75, -0.40),
        vec3(half, 0.90, 0.40),
        stone * 1.12,
    );
    m.block(
        vec3(post, 3.42, -0.11),
        vec3(half, 3.55, 0.11),
        stone * 1.08,
    );
    // The glass that nobody could reach, a hair of evening in it.
    let glass = [0x3f6f9e, 0x8f3f4c, 0xb08a3e, 0x4d7f6a, 0x6a4f8f];
    for (x, rows) in [(-0.76, 4), (0., 5), (0.76, 7)] {
        for row in 0..rows {
            for side in [-1., 1.] {
                if row + 1 == rows && side < 0. || m.random(0., 1.) < 0.10 {
                    continue;
                }
                let color = tone(glass[m.random(0., 4.99) as usize]);
                let low = vec2(x + side * 0.16 - 0.15, 0.92 + 0.36 * row as f32);
                let mut part = rectangle(low, low + vec2(0.30, 0.34));
                if row + 2 >= rows && x < 0.7 {
                    part.remove(if side > 0. { 2 } else { 3 });
                }
                pane(m, &part, (-0.03, 0.03), color, 0.12);
            }
        }
    }
}
/// The frame of a grand door: shafts, a pointed arch in two steps and a lamp at each side.
/// Its back is at z 0, the door is 1.3 m wide.
pub(super) fn portal(m: &mut Mason) {
    let stone = tone(BASALT) * 1.12;
    for (inner, out, front) in [(0.78f32, 0.26, 0.34), (1.04, 0.24, 0.20)] {
        for side in [-1f32, 1.] {
            let (a, b) = (side * inner, side * (inner + out));
            let shaft = rectangle(vec2(a.min(b), 0.32), vec2(a.max(b), 1.86));
            let color = m.tint(stone, 0.05);
            m.boss(&shaft, (0., front), color, 0.05);
            let foot = rectangle(vec2(a.min(b) - 0.03, -0.1), vec2(a.max(b) + 0.03, 0.34));
            m.boss(&foot, (0., front + 0.05), color * 0.86, 0.04);
            let head = rectangle(vec2(a.min(b) - 0.03, 1.84), vec2(a.max(b) + 0.03, 2.0));
            m.boss(&head, (0., front + 0.05), color * 1.2, 0.03);
            // The arch rises to one point.
            let r = 2. * inner;
            let at = |t: f32, by: f32| {
                let a = t * (inner / (r + by)).acos();
                vec2(
                    side * (inner - r + (r + by) * a.cos()).max(0.),
                    2.0 + (r + by) * a.sin() * 0.62,
                )
            };
            for i in 0..5 {
                let (t, next) = (i as f32 / 5., (i as f32 + 0.96) / 5.);
                let color = m.tint(stone, 0.06);
                m.boss(
                    &[at(t, 0.), at(next, 0.), at(next, out), at(t, out)],
                    (0., front),
                    color,
                    0.035,
                );
            }
        }
    }
    let field = [
        vec2(-0.78, 2.0),
        vec2(0.78, 2.0),
        vec2(0.42, 2.62),
        vec2(0., 2.86),
        vec2(-0.42, 2.62),
    ];
    m.panel(&field, (0., 0.08), stone * 0.72, 0.);
    m.block(vec3(-0.80, 1.98, 0.), vec3(0.80, 2.12, 0.16), stone * 1.2);
}
/// A shield as tall as a child over two crossed lances.
pub(super) fn crest(m: &mut Mason) {
    for side in [-1., 1.] {
        let (a, b) = (
            vec3(-side * 0.95, -0.80, 0.07 + 0.03 * side),
            vec3(side * 0.95, 0.92, 0.07 + 0.03 * side),
        );
        beam(m, a, b, 0.07, 0x6b4f3a);
        let d = (b - a).normalize();
        leg(m, b, b + d * 0.36, (0.13, 0.01), tone(0x8f969c));
    }
    let shield = [
        vec2(-0.56, 0.62),
        vec2(-0.56, -0.02),
        vec2(-0.36, -0.44),
        vec2(0., -0.76),
        vec2(0.36, -0.44),
        vec2(0.56, -0.02),
        vec2(0.56, 0.62),
    ];
    m.boss(&shield, (0.05, 0.24), tone(GILT), 0.05);
    let field = inset(&shield, 0.09);
    m.boss(&field, (0.05, 0.27), tone(0x7a2f35), 0.02);
    let left: Vec<Vec2> = clip(&field, Vec2::X, 0.);
    m.boss(&left, (0.05, 0.28), tone(0x33334a), 0.02);
    // A tower in pale metal over both halves.
    let pale = tone(0xb5ae9a);
    for part in [
        rectangle(vec2(-0.17, -0.28), vec2(0.17, 0.24)),
        rectangle(vec2(-0.24, 0.22), vec2(0.24, 0.32)),
        rectangle(vec2(-0.24, 0.31), vec2(-0.11, 0.44)),
        rectangle(vec2(-0.065, 0.31), vec2(0.065, 0.44)),
        rectangle(vec2(0.11, 0.31), vec2(0.24, 0.44)),
    ] {
        m.panel(&part, (0.1, 0.31), pale, 0.);
    }
    m.panel(
        &[
            vec2(-0.07, -0.28),
            vec2(0.07, -0.28),
            vec2(0.07, -0.02),
            vec2(0., 0.08),
            vec2(-0.07, -0.02),
        ],
        (0.1, 0.32),
        tone(0x33334a),
        0.,
    );
}
