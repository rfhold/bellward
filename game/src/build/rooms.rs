//! What tells from the game camera whose room this is: rugs, and large pieces that lie on tables,
//! stand at a wall or hang from the ceiling.
use super::{joinery::*, material::*, props::*, shape::*};
use glam::{Affine3A, Quat, Vec2, Vec3, vec2, vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Weave {
    Diamonds,
    Stripes,
    Checks,
    Braid,
    Star,
    Frames,
    Zigzag,
    /// The skin of a bear, without a dye.
    Hide,
}
/// A rug is known by its dye and, after one more dash, its weave: `rug-red-star`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Carpet(pub Dye, pub Weave);
impl Carpet {
    pub fn named(name: &str) -> Option<Self> {
        let (dye, weave) = name.split_once('-').unwrap_or((name, "diamonds"));
        let weave = match weave {
            "diamonds" => Weave::Diamonds,
            "stripes" => Weave::Stripes,
            "checks" => Weave::Checks,
            "braid" => Weave::Braid,
            "star" => Weave::Star,
            "frames" => Weave::Frames,
            "zigzag" => Weave::Zigzag,
            "hide" => Weave::Hide,
            _ => return None,
        };
        Some(Self(Dye::named(dye)?, weave))
    }
}

/// Only the upper side: a pattern lies a few millimetres over what is below it.
fn patch(m: &mut Mason, outline: &[Vec2], y: f32, color: Vec3) {
    let points: Vec<Vec3> = outline.iter().map(|p| vec3(p.x, y, p.y)).collect();
    let below = points.iter().sum::<Vec3>() / points.len() as f32 - Vec3::Y;
    m.face(&points, below, color, 0.);
}
fn oval(at: Vec2, half: Vec2, n: usize, turn: f32) -> Vec<Vec2> {
    (0..n)
        .map(|i| at + Vec2::from_angle(turn + TAU * i as f32 / n as f32) * half)
        .collect()
}
fn square(at: Vec2, half: Vec2) -> Vec<Vec2> {
    rectangle(at - half, at + half).into_iter().collect()
}

pub fn rug(m: &mut Mason, Carpet(dye, weave): Carpet) {
    let color = dye.color();
    let (dark, light, linen, gilt) = (color * 0.6, color * 1.25, tone(LINEN), tone(GILT) * 0.95);
    let half = vec2(0.8, 1.26);
    match weave {
        Weave::Braid => {
            // One long braid that winds outward.
            m.column(
                &oval(Vec2::ZERO, vec2(0.92, 1.3), 18, 0.),
                (0., 0.026),
                dark,
                0.,
            );
            let rows = [
                (0.92, color),
                (0.78, linen * 0.82),
                (0.68, color),
                (0.54, light),
                (0.42, dark),
                (0.30, linen * 0.82),
                (0.18, color),
            ];
            for (i, (by, color)) in rows.into_iter().enumerate() {
                let half = vec2(0.92 * by, 1.3 - 0.92 * (1. - by));
                let ring = oval(Vec2::ZERO, half, 18, 0.);
                patch(m, &ring, 0.030 + 0.004 * i as f32, color);
            }
            return;
        }
        Weave::Hide => {
            hide(m);
            return;
        }
        Weave::Stripes => {
            m.column(&square(Vec2::ZERO, half), (0., 0.024), dark, 0.);
            let bands = [
                (0.20, color),
                (0.07, linen),
                (0.16, dark),
                (0.07, gilt),
                (0.24, light),
                (0.07, gilt),
                (0.16, dark),
                (0.30, color),
                (0.09, linen),
                (0.30, color),
                (0.16, dark),
                (0.07, gilt),
                (0.24, light),
                (0.07, linen),
            ];
            let long: f32 = bands.iter().map(|b| b.0).sum();
            let mut z = -half.y;
            for (wide, color) in bands {
                let next = z + wide * 2. * half.y / long;
                let bow = m.random(-0.012, 0.012);
                let band = [
                    vec2(-half.x, z),
                    vec2(half.x, z + bow),
                    vec2(half.x, next + bow * 0.5),
                    vec2(-half.x, next),
                ];
                patch(m, &band, 0.030, color);
                z = next;
            }
        }
        Weave::Checks => {
            m.column(&square(Vec2::ZERO, half), (0., 0.024), dark, 0.);
            // Patches that were sewn together.
            for i in 0..4 {
                for k in 0..6 {
                    let at = vec2(-0.555 + 0.37 * i as f32, -0.975 + 0.39 * k as f32);
                    let of = match (i + k) % 2 {
                        0 => color * 1.08,
                        _ if (i * 2 + k) % 3 == 0 => gilt,
                        _ => linen * 0.9,
                    };
                    let of = m.tint(of, 0.08);
                    patch(m, &square(at, vec2(0.172, 0.182)), 0.030, of);
                }
            }
            return;
        }
        Weave::Diamonds => {
            border(m, half, (dark, gilt, color));
            for (z, r) in [(-0.62, 0.30), (0., 0.44), (0.62, 0.30)] {
                for (by, y, color) in [(1., 0.038, dark), (0.68, 0.043, linen), (0.4, 0.048, light)]
                {
                    patch(m, &oval(vec2(0., z), Vec2::splat(r * by), 4, 0.), y, color);
                }
            }
        }
        Weave::Star => {
            border(m, half, (dark, gilt, color));
            // A great star on a dark oval, and a gilded corner on each side.
            patch(m, &oval(Vec2::ZERO, vec2(0.62, 0.92), 14, 0.), 0.037, dark);
            for turn in 0..4 {
                let d = Vec2::from_angle(PI * turn as f32 / 4.);
                let (long, thin) = (if turn % 2 == 0 { 0.60 } else { 0.40 }, 0.13);
                let size = vec2(1., 1.3);
                let ray = [d * long, d.perp() * thin, -d * long, -d.perp() * thin];
                let color = if turn % 2 == 0 { linen } else { gilt };
                let y = if turn % 2 == 0 { 0.047 } else { 0.042 };
                patch(m, &ray.map(|p| p * size), y, color);
            }
            patch(m, &oval(Vec2::ZERO, Vec2::splat(0.16), 8, 0.), 0.052, light);
            for (x, z) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
                let to = |a: f32, b: f32| vec2(x * a, z * b);
                patch(
                    m,
                    &[to(0.64, 1.08), to(0.30, 1.08), to(0.64, 0.66)],
                    0.037,
                    gilt,
                );
            }
        }
        Weave::Frames => {
            border(m, half, (dark, gilt, dark));
            for (i, (a, b, color)) in [
                (0.60, 1.05, color),
                (0.45, 0.90, linen),
                (0.39, 0.84, color),
                (0.24, 0.69, dark),
                (0.18, 0.63, gilt),
                (0.10, 0.55, color),
            ]
            .into_iter()
            .enumerate()
            {
                patch(
                    m,
                    &square(Vec2::ZERO, vec2(a, b)),
                    0.037 + 0.004 * i as f32,
                    color,
                );
            }
            for (x, z) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
                let at = vec2(x * 0.525, z * 0.975);
                patch(m, &square(at, Vec2::splat(0.075)), 0.042, linen);
            }
        }
        Weave::Zigzag => {
            border(m, half, (dark, linen, color));
            for i in 0..6 {
                let z = -0.92 + 0.34 * i as f32;
                let color = [linen, dark, gilt][i % 3];
                for k in 0..4 {
                    let (a, b) = (-0.66 + 0.33 * k as f32, -0.33 + 0.33 * k as f32);
                    let (p, q) = if k % 2 == 0 { (0.18, 0.) } else { (0., 0.18) };
                    let part = [(a, z + p), (b, z + q), (b, z + q + 0.13), (a, z + p + 0.13)];
                    let part = part.map(|(x, z)| vec2(x, z - 0.08));
                    patch(m, &part, 0.038, color);
                }
            }
        }
    }
    // The ends of the warp.
    for side in [-1., 1.] {
        for i in 0..11 {
            let x = -0.75 + 0.15 * i as f32 + m.random(-0.02, 0.02);
            let (a, b) = (1.25 * side, m.random(1.33, 1.38) * side);
            let low = vec3(x - 0.022, 0., a.min(b));
            m.block(low, vec3(x + 0.022, 0.014, a.max(b)), linen * 0.9);
        }
    }
}
fn border(m: &mut Mason, half: Vec2, (outer, line, field): (Vec3, Vec3, Vec3)) {
    m.column(&square(Vec2::ZERO, half), (0., 0.022), outer, 0.);
    patch(m, &square(Vec2::ZERO, half - 0.08), 0.028, line);
    patch(m, &square(Vec2::ZERO, half - 0.14), 0.033, field);
}
fn hide(m: &mut Mason) {
    let fur = tone(0x4a3a38);
    let part = |m: &mut Mason, points: &[(f32, f32)], top: f32, color: Vec3| {
        let points: Vec<Vec2> = points.iter().map(|p| vec2(p.0, p.1)).collect();
        m.drumstone(&hull(points), (0., top), color, 0.05);
    };
    for side in [-1., 1.] {
        // Fore and hind legs, spread, each with a pale paw.
        for (root, tip, wide) in [
            (vec2(0.42, -0.62), vec2(1.02, -0.98), 0.17),
            (vec2(0.40, 0.72), vec2(0.96, 1.16), 0.19),
        ] {
            let flip = vec2(side, 1.);
            let d = (tip - root).normalize().perp() * wide;
            let at = |p: Vec2| {
                let p = p * flip;
                (p.x, p.y)
            };
            let leg = [root + d, root - d, tip - d * 0.7, tip + d * 0.7].map(at);
            part(m, &leg, 0.05, fur * 0.92);
            let out = tip + (tip - root).normalize() * 0.10;
            let paw = [tip + d * 0.72, tip - d * 0.72, out - d * 0.4, out + d * 0.4].map(at);
            part(m, &paw, 0.06, tone(0xa88a66));
        }
    }
    let body = [
        (-0.30, -0.86),
        (0.30, -0.86),
        (0.60, -0.42),
        (0.54, 0.20),
        (0.62, 0.74),
        (0.26, 1.10),
        (-0.26, 1.10),
        (-0.62, 0.74),
        (-0.54, 0.20),
        (-0.60, -0.42),
    ];
    part(m, &body, 0.065, fur);
    let back = body.map(|(x, z)| (x * 0.5, z * 0.72 + 0.04));
    part(m, &back, 0.080, fur * 1.35);
    // The head, with ears and a muzzle.
    for side in [-1., 1.] {
        let ear = oval(vec2(side * 0.21, -0.98), Vec2::splat(0.085), 7, 0.);
        m.drumstone(&ear, (0., 0.17), fur * 0.7, 0.03);
    }
    let head = oval(vec2(0., -1.08), vec2(0.23, 0.26), 9, 0.2);
    m.drumstone(&head, (0., 0.20), fur * 1.1, 0.07);
    let nose = oval(vec2(0., -1.32), vec2(0.11, 0.12), 7, 0.2);
    m.drumstone(&nose, (0., 0.13), tone(0xa88a66), 0.04);
}

/// A great cask on its side in a cradle, with a tap. As wide as two barrels, its back at z 0.
pub fn tun(m: &mut Mason) {
    for z in [0.10, 0.60] {
        slab(m, (-0.78, 0., z), (1.56, 0.16, 0.16), DARK, 0.05);
        for side in [-1., 1.] {
            let wedge = [
                vec2(side * 0.76, 0.14),
                vec2(side * 0.30, 0.14),
                vec2(side * 0.76, 0.56),
            ];
            m.panel(&wedge, (z + 0.01, z + 0.15), tone(DARK) * 1.12, 0.);
        }
    }
    let lying =
        Affine3A::from_rotation_translation(Quat::from_rotation_x(FRAC_PI_2), vec3(0., 0.90, 0.02));
    turned(m, lying, |m| {
        barrel(m, Vec3::ZERO, (0.66, 0.77, 0.84), tone(WOOD) * 1.14);
    });
    // A bar over its head, a tap and a tin cup that waits below it.
    slab(m, (-0.52, 0.86, 0.85), (1.04, 0.14, 0.05), EDGE, 0.04);
    beam(m, vec3(0., 0.62, 0.84), vec3(0., 0.62, 1.02), 0.09, GILT);
    beam(m, vec3(0., 0.70, 0.98), vec3(0., 0.50, 0.98), 0.07, GILT);
    beam(
        m,
        vec3(-0.10, 0.74, 0.96),
        vec3(0.10, 0.74, 0.96),
        0.05,
        GILT,
    );
}
/// A wheel of candles on chains, its rim at 2.05 m. Hangs over a table.
pub fn chandelier(m: &mut Mason, high: bool) {
    if high {
        // Links in turn, up into the dark under the roof.
        for i in 0..11 {
            let (y, half) = (2.76 + 0.17 * i as f32, 0.045);
            let d = if i % 2 == 0 { Vec3::X } else { Vec3::Z } * half;
            for side in [-1f32, 1.] {
                let foot = d * side + Vec3::Y * y;
                beam(m, foot, foot + Vec3::Y * 0.19, 0.03, IRON);
            }
        }
    }
    const R: f32 = 0.74;
    let y = 2.05;
    let n = 12;
    let rim = |r: f32, y: f32| ring(vec3(0., y, 0.), r, n);
    let (a, b, c, d) = (
        rim(R, y),
        rim(R, y + 0.13),
        rim(R - 0.09, y + 0.13),
        rim(R - 0.09, y),
    );
    for i in 0..n {
        let k = (i + 1) % n;
        let color = m.tint(tone(WOOD) * 1.15, 0.09);
        let core = (a[i] + a[k] + c[i] + c[k]) / 4.;
        for (p, q, by) in [(&a, &b, 1.), (&b, &c, 1.25), (&c, &d, 0.7)] {
            m.face(&[p[i], p[k], q[k], q[i]], core, color * by, 0.);
        }
    }
    for turn in 0..2 {
        let d = Vec2::from_angle(FRAC_PI_2 * turn as f32) * (R - 0.04);
        let (p, q) = (vec3(-d.x, y + 0.05, -d.y), vec3(d.x, y + 0.05, d.y));
        beam(m, p, q, 0.075, DARK);
    }
    for i in 0..4 {
        let d = Vec2::from_angle(FRAC_PI_2 * i as f32) * (R - 0.05);
        beam(
            m,
            vec3(d.x, y + 0.1, d.y),
            vec3(0., y + 0.72, 0.),
            0.028,
            IRON,
        );
    }
    for i in 0..8 {
        let d = Vec2::from_angle(TAU * (i as f32 + 0.5) / 8.) * (R - 0.045);
        let at = vec3(d.x, y + 0.13, d.y);
        pot(m, at, 6, &[(0.05, 0.), (0.085, 0.03)], tone(IRON) * 1.3);
        let tall = m.random(0.10, 0.17);
        m.block(
            at + vec3(-0.032, 0.02, -0.032),
            at + vec3(0.032, tall, 0.032),
            tone(LINEN) * 1.15,
        );
        let foot = at + Vec3::Y * tall;
        m.solid(
            &ring(foot, 0.034, 5),
            &ring(foot + Vec3::Y * 0.12, 0.006, 5),
            tone(FIRE),
            1.,
        );
    }
}
/// A map of the coast that covers most of two tables. It lies on y 0, 2.5 m along x.
pub fn seamap(m: &mut Mason) {
    let page = tone(0xb09a72);
    let land = tone(0x6f7d55);
    m.column(
        &square(Vec2::ZERO, vec2(1.25, 0.41)),
        (0., 0.012),
        page * 0.7,
        0.,
    );
    patch(m, &square(Vec2::ZERO, vec2(1.22, 0.385)), 0.016, page);
    patch(
        m,
        &square(Vec2::ZERO, vec2(1.10, 0.31)),
        0.020,
        tone(0x4e6f80),
    );
    let shape = |m: &mut Mason, points: &[(f32, f32)], y: f32, color: Vec3| {
        let points: Vec<Vec2> = points.iter().map(|p| vec2(p.0, p.1)).collect();
        patch(m, &hull(points), y, color);
    };
    for (grow, y, color) in [(0.03, 0.024, page * 1.12), (0., 0.028, land)] {
        let g = grow;
        shape(
            m,
            &[
                (-1.10, -0.31),
                (-0.35 + g, -0.31),
                (-0.22 + g, -0.12),
                (-0.5 + g, 0.12 + g),
                (-1.10, 0.20 + g),
            ],
            y,
            color,
        );
        shape(
            m,
            &[
                (0.25 - g, 0.31),
                (0.42 - g, 0.02 - g),
                (0.80, -0.10 - g),
                (1.10, -0.02 - g),
                (1.10, 0.31),
            ],
            y,
            color,
        );
        shape(
            m,
            &[
                (0.12 - g, -0.18),
                (0.22, -0.27 - g),
                (0.42 + g, -0.22),
                (0.36, -0.11 + g),
                (0.18, -0.09 + g),
            ],
            y,
            color,
        );
    }
    // Hills, a road of red stitches and pins that mark the towns.
    for (x, z) in [
        (-0.92, -0.18),
        (-0.78, -0.22),
        (-0.72, -0.10),
        (0.86, 0.12),
        (0.98, 0.19),
    ] {
        let hill = [
            vec2(x - 0.07, z + 0.05),
            vec2(x, z - 0.06),
            vec2(x + 0.07, z + 0.05),
        ];
        patch(m, &hill, 0.032, page * 0.62);
    }
    for i in 0..9 {
        let t = i as f32 / 8.;
        let at = vec2(-0.62 + 1.2 * t, 0.02 + 0.14 * (t * 5.).sin());
        patch(m, &square(at, vec2(0.04, 0.012)), 0.033, tone(0x8d4238));
    }
    for (x, z, dye) in [
        (-0.62, 0.02, Dye::Red),
        (0.60, 0.05, Dye::Red),
        (0.29, -0.19, Dye::Gold),
    ] {
        let foot = vec3(x, 0.02, z);
        beam(m, foot, foot + Vec3::Y * 0.2, 0.018, DARK);
        let flag = [vec2(x, 0.12), vec2(x + 0.13, 0.17), vec2(x, 0.22)];
        m.panel(&flag, (z - 0.01, z + 0.01), dye.color() * 1.3, 0.);
    }
    for side in [-1., 1.] {
        m.log(
            vec3(side * 1.25, 0.04, -0.42),
            vec3(side * 1.25, 0.04, 0.42),
            0.045,
            page * 1.1,
            page * 0.6,
        );
    }
}
/// One great fish on a board with a knife beside it. Lies on y 0, 1.5 m along x.
pub fn catch(m: &mut Mason) {
    slab(m, (-0.76, 0., -0.27), (1.52, 0.035, 0.54), EDGE, 0.05);
    let (back, belly) = (tone(0x5b7a88), tone(0xb7bdb4));
    let y = 0.035;
    let body = [
        (-0.66, 0.02),
        (-0.52, -0.11),
        (-0.24, -0.19),
        (0.10, -0.17),
        (0.44, -0.05),
        (0.44, 0.05),
        (0.10, 0.17),
        (-0.24, 0.18),
        (-0.52, 0.12),
    ]
    .map(Vec2::from);
    m.drumstone(&body, (y, y + 0.13), back, 0.05);
    let under = [
        (-0.60, 0.05),
        (0.40, 0.02),
        (0.10, 0.125),
        (-0.24, 0.135),
        (-0.50, 0.09),
    ];
    patch(m, &under.map(Vec2::from), y + 0.134, belly);
    for side in [-1., 1.] {
        let fin = [
            vec2(0.40, side * 0.01),
            vec2(0.70, side * 0.24),
            vec2(0.60, side * 0.03),
        ];
        m.column(&fin, (y, y + 0.07), back * 0.8, 0.);
        let fin = [
            vec2(-0.18, side * 0.16),
            vec2(0.16, side * 0.14),
            vec2(0.12, side * 0.27),
        ];
        m.column(&fin, (y, y + 0.05), back * 0.8, 0.);
    }
    let gill = [
        (-0.42, -0.10),
        (-0.36, 0.),
        (-0.42, 0.10),
        (-0.39, 0.10),
        (-0.32, 0.),
        (-0.39, -0.10),
    ];
    let gill = gill.map(Vec2::from);
    patch(m, &gill[..3], y + 0.138, back * 0.55);
    patch(m, &gill[3..], y + 0.138, back * 0.55);
    patch(
        m,
        &oval(vec2(-0.52, -0.03), Vec2::splat(0.035), 7, 0.),
        y + 0.140,
        tone(0xd0c8a8),
    );
    patch(
        m,
        &oval(vec2(-0.52, -0.03), Vec2::splat(0.017), 5, 0.),
        y + 0.143,
        tone(0x1c2026),
    );
    for i in 0..4 {
        let x = -0.16 + 0.14 * i as f32;
        let scale = [vec2(x, -0.09), vec2(x + 0.05, -0.04), vec2(x, 0.01)];
        patch(m, &scale, y + 0.138, back * 1.25);
    }
}
/// Bolts of cloth for sale, one of them rolled out over the edge of the counter. 1.5 m along x.
pub fn bolts(m: &mut Mason) {
    for (i, (x, y, dye)) in [
        (-0.58, 0., Dye::Blue),
        (-0.24, 0., Dye::Gold),
        (-0.41, 0.27, Dye::Green),
    ]
    .into_iter()
    .enumerate()
    {
        let color = dye.color() * 1.12;
        let shift = 0.04 * i as f32 - 0.03;
        m.log(
            vec3(x, y + 0.155, -0.40 + shift),
            vec3(x, y + 0.155, 0.36 + shift),
            0.165,
            color,
            tone(LINEN),
        );
        // The end of the cloth.
        let low = vec3(x + 0.05, y + 0.29, -0.40 + shift);
        m.block(low, low + vec3(0.07, 0.03, 0.76), color * 0.72);
    }
    let red = Dye::Red.color() * 1.2;
    m.log(
        vec3(0.12, 0.12, -0.32),
        vec3(0.68, 0.12, -0.32),
        0.13,
        red,
        tone(LINEN),
    );
    let way = [
        (-0.32, 0.02),
        (0.10, 0.03),
        (0.45, 0.025),
        (0.50, -0.12),
        (0.50, -0.62),
    ];
    for (i, w) in way.windows(2).enumerate() {
        let ((a, y), (b, z)) = (w[0], w[1]);
        let shade = [1., 0.92, 1.05, 0.9][i];
        let part = [
            vec3(0.13, y, a),
            vec3(0.67, y, a),
            vec3(0.67, z, b),
            vec3(0.13, z, b),
        ];
        m.face(&part, vec3(0.4, -0.5, -0.4), red * shade, 0.);
        for x in [0.17, 0.60] {
            let up = Vec3::Y * 0.004 + Vec3::Z * 0.004;
            let line = [
                vec3(x, y, a),
                vec3(x + 0.03, y, a),
                vec3(x + 0.03, z, b),
                vec3(x, z, b),
            ];
            m.face(&line.map(|p| p + up), vec3(0.4, -0.5, -0.4), tone(GILT), 0.);
        }
    }
}
/// What a smith sells: a round shield, a great sword and an axe, flat. 1.7 m along x.
pub fn arms(m: &mut Mason) {
    let steel = tone(0x8d97a1);
    let rows = [(0.36, 0.), (0.36, 0.04), (0.30, 0.055)];
    pot(m, vec3(-0.50, 0., 0.02), 14, &rows, steel * 0.72);
    for i in 0..4 {
        let at = vec2(-0.50, 0.02);
        let [a, b] = [0., 1.].map(|k| Vec2::from_angle(FRAC_PI_2 * (i as f32 + k)) * 0.29);
        let mid = (a + b).normalize() * 0.29;
        let color = if i % 2 == 0 {
            Dye::Red.color() * 1.2
        } else {
            tone(LINEN)
        };
        patch(m, &[at, at + a, at + mid, at + b], 0.061, color);
    }
    pot(
        m,
        vec3(-0.50, 0.05, 0.02),
        8,
        &[(0.10, 0.), (0.09, 0.05), (0.04, 0.08)],
        steel,
    );
    let flat = |m: &mut Mason, points: &[(f32, f32)], (y, top): (f32, f32), color: Vec3| {
        let points: Vec<Vec2> = points.iter().map(|p| vec2(p.0, p.1)).collect();
        m.drumstone(&points, (y, top), color, 0.012);
    };
    let blade = [
        (0.18, -0.30),
        (0.98, -0.28),
        (1.10, -0.235),
        (0.98, -0.19),
        (0.18, -0.17),
    ];
    flat(m, &blade, (0.01, 0.05), steel * 1.2);
    flat(
        m,
        &[(0.12, -0.41), (0.18, -0.41), (0.18, -0.06), (0.12, -0.06)],
        (0., 0.07),
        tone(GILT),
    );
    flat(
        m,
        &[(-0.12, -0.26), (0.12, -0.26), (0.12, -0.21), (-0.12, -0.21)],
        (0.01, 0.06),
        tone(DARK),
    );
    flat(
        m,
        &[(0.02, 0.16), (0.98, 0.20), (0.98, 0.245), (0.02, 0.205)],
        (0.01, 0.05),
        tone(WOOD) * 1.2,
    );
    let head = [(0.72, 0.20), (0.90, 0.20), (1.00, 0.40), (0.62, 0.40)];
    flat(m, &head, (0., 0.06), steel);
}
/// Supper: bread, a cheese with a piece cut out, a roast and a jug. 0.95 m along x.
pub fn supper(m: &mut Mason) {
    let crust = tone(0xa9743f);
    slab(m, (-0.46, 0., -0.20), (0.44, 0.03, 0.34), EDGE, 0.05);
    for (x, z) in [(-0.44, -0.12), (-0.42, 0.03)] {
        cushion(
            m,
            vec3(x, 0.03, z - 0.06),
            vec3(x + 0.38, 0.15, z + 0.07),
            0.05,
            crust,
        );
        for i in 0..3 {
            let x = x + 0.09 + 0.09 * i as f32;
            let cut = [
                vec2(x, z - 0.025),
                vec2(x + 0.03, z - 0.025),
                vec2(x + 0.05, z + 0.035),
                vec2(x + 0.02, z + 0.035),
            ];
            patch(m, &cut, 0.154, crust * 1.45);
        }
    }
    let dish = [(0.12, 0.), (0.23, 0.035), (0.23, 0.045)];
    pot(m, vec3(0.20, 0., -0.06), 12, &dish, tone(0x7f8a92));
    cushion(
        m,
        vec3(0.05, 0.03, -0.17),
        vec3(0.35, 0.19, 0.05),
        0.08,
        tone(0x8a4f2e),
    );
    beam(
        m,
        vec3(0.33, 0.12, -0.04),
        vec3(0.44, 0.16, 0.),
        0.035,
        LINEN,
    );
    // The cheese has a wedge missing.
    let at = vec2(-0.22, 0.29);
    let mut wheel = vec![at];
    wheel.extend((0..7).map(|i| at + Vec2::from_angle(0.7 + (TAU - 1.1) * i as f32 / 6.) * 0.13));
    for w in wheel[1..].windows(2) {
        m.column(&[at, w[0], w[1]], (0., 0.10), tone(0xb8923f), 0.);
    }
    let jug = [
        (0.07, 0.),
        (0.10, 0.09),
        (0.07, 0.19),
        (0.05, 0.23),
        (0.065, 0.27),
    ];
    pot(m, vec3(0.22, 0., 0.30), 9, &jug, tone(TEAL) * 1.2);
}
/// A hoist under the ceiling with a load of sacks in its slings, higher than any head.
pub fn tackle(m: &mut Mason) {
    let (rope, iron) = (0x9a8660, tone(IRON) * 1.4);
    slab(m, (-0.95, 2.76, -0.08), (1.9, 0.15, 0.16), WOOD, 0.03);
    m.block(vec3(-0.08, 2.60, -0.11), vec3(0.08, 2.78, 0.11), iron);
    for i in 0..5 {
        let x = -0.70 + 0.28 * i as f32;
        slab(m, (x, 1.96, -0.52), (0.26, 0.06, 1.04), PLANK, 0.02);
    }
    for z in [-0.34, 0.34] {
        slab(m, (-0.72, 1.90, z - 0.05), (1.44, 0.06, 0.10), DARK, 0.02);
    }
    for (x, z, size) in [
        (-0.38, -0.24, 0.86),
        (0.36, -0.26, 0.92),
        (-0.34, 0.26, 0.92),
        (0.38, 0.24, 0.84),
    ] {
        let color = tone(SACKING) * m.random(1.02, 1.2);
        bag(m, vec3(x, 2.02, z), size, color);
    }
    for (x, z) in [(-0.68, -0.50), (0.68, -0.50), (0.68, 0.50), (-0.68, 0.50)] {
        beam(m, vec3(0., 2.64, 0.), vec3(x, 2.02, z), 0.04, rope);
    }
}
