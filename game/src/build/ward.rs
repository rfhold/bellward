//! What only the castle has: the sides of its wide stairs, its hall, its tree, its colors, and one large
//! thing for each of its other rooms.
use super::{STOREY, crafts::*, joinery::*, manor::candle, material::*, props::*, shape::*};
use glam::{Affine3A, Vec2, Vec3, vec2, vec3};
use std::f32::consts::TAU;

/// Walls of the terrace, and the pale stone that dresses them.
const WALL: u32 = 0x7b7368;
const PALE: u32 = 0xab9d82;
const CREAM: u32 = 0xcdbf9d;
const OCHRE: u32 = 0xa8792f;
const BARK: u32 = 0x5a473a;

fn flat(m: &mut Mason, outline: &[Vec2], y: f32, color: Vec3) {
    let points: Vec<Vec3> = outline.iter().map(|p| vec3(p.x, y, p.y)).collect();
    m.face(&points, Vec3::NEG_Y * 9., color, 0.);
}
/// The sign of the castle, a bell: outlines in a square of about one metre round the middle.
fn bell(r: f32, at: Vec2, mut draw: impl FnMut(&[Vec2])) {
    let half = [
        (0., 0.5),
        (0.13, 0.46),
        (0.22, 0.3),
        (0.26, -0.05),
        (0.42, -0.3),
        (0.42, -0.38),
    ];
    let right = half.iter().map(|p| vec2(p.0, p.1));
    let left = half.iter().rev().map(|p| vec2(-p.0, p.1));
    // Both halves of its body, so that each piece is convex.
    let all: Vec<Vec2> = right.chain(left).map(|p| at + p * r).collect();
    let n = all.len();
    for i in 0..half.len() - 1 {
        draw(&[all[i], all[i + 1], all[n - 2 - i], all[n - 1 - i]]);
    }
    let knob = |p: (f32, f32)| at + vec2(p.0, p.1) * r;
    draw(&[(-0.1, -0.41), (0.1, -0.41), (0.06, -0.54), (-0.06, -0.54)].map(knob));
}
/// One metre of the wall beside the wide stairs, which climb along x. As high as a rail over the steps.
pub(super) fn cheek(m: &mut Mason, part: u8) {
    let rise = STAIR_RISE;
    let low = f32::from(part - 1) * rise + 0.72;
    let high = low + rise;
    let half = 0.2;
    let wall = |y: f32, z: f32| {
        [
            vec3(0., 0., z),
            vec3(1., 0., z),
            vec3(1., y + rise, z),
            vec3(0., y, z),
        ]
    };
    let (a, b) = (wall(low, -half), wall(low, half));
    m.solid(&a, &b, tone(WALL), 0.);
    // Joints of large blocks on both faces.
    for z in [-half, half] {
        let mut y = 0.5;
        while y < low {
            let out = z.signum() * 0.006;
            m.face(
                &[(0., y), (1., y), (1., y + 0.03), (0., y + 0.03)]
                    .map(|p| vec3(p.0, p.1, z + out)),
                Vec3::Y * y,
                tone(WALL) * 0.6,
                0.,
            );
            y += 0.5;
        }
    }
    // A pale coping stone lies on it.
    let top = |by: f32, half: f32| {
        [
            vec3(0.005, low + by, -half),
            vec3(0.995, high + by, -half),
            vec3(0.995, high + by, half),
            vec3(0.005, low + by, half),
        ]
    };
    let color = m.tint(tone(PALE), 0.05);
    m.solid(&top(-0.02, 0.27), &top(0.1, 0.27), color, 0.);
    m.solid(&top(0.1, 0.27), &top(0.15, 0.2), color * 1.08, 0.);
}
const STAIR_RISE: f32 = super::STOREY / 4.;

/// Four metres of a stable that leans on a wall: one slope of shakes on posts, open in front.
pub(super) fn leanto(m: &mut Mason) {
    let (back, front, deep) = (2.42, 1.95, 2.7);
    for x in [-1.9, 0., 1.9] {
        leg(
            m,
            vec3(x, 0., 2.45),
            vec3(x, front, 2.45),
            (0.2, 0.18),
            tone(WOOD),
        );
        beam(
            m,
            vec3(x, back - 0.1, 0.05),
            vec3(x, front, 2.6),
            0.14,
            DARK,
        );
    }
    beam(m, vec3(-2., front, 2.45), vec3(2., front, 2.45), 0.2, WOOD);
    let shake = tone(0x816d5a);
    let rows = 5;
    for row in 0..rows {
        let at = |v: f32| {
            let v = v / rows as f32;
            (back + 0.12 + (front - back) * v, deep * v)
        };
        let mut x = -2.;
        while x < 1.98 {
            let mut end = (x + m.random(0.3, 0.52)).min(2.);
            if 2. - end < 0.2 {
                end = 2.;
            }
            let long = m.random(1.08, 1.24);
            let ((y, z), (low, far)) = (at(row as f32), at(row as f32 + long));
            let ring = |by: f32| {
                [
                    vec3(x + 0.008, y + by - 0.03, z),
                    vec3(end - 0.008, y + by - 0.03, z),
                    vec3(end - 0.008, low + by + 0.03, far),
                    vec3(x + 0.008, low + by + 0.03, far),
                ]
            };
            let color = m.tint(shake, 0.09);
            m.solid(&ring(0.), &ring(0.07), color, 0.);
            x = end;
        }
    }
    // A ledge of stone in the wall keeps the rain out of the joint.
    slab(m, (-2., back + 0.14, 0.), (4., 0.1, 0.16), PALE, 0.04);
}
/// The great hearth of the hall: a wide fire under a hood of pale stone that bears the bell.
pub(super) fn greathearth(m: &mut Mason) {
    let stone = tone(PALE);
    let block = |m: &mut Mason, (a, b): (f32, f32), y: (f32, f32), deep: f32, by: f32| {
        let color = m.tint(stone * by, 0.06);
        m.drumstone(&rectangle(vec2(a, 0.), vec2(b, deep)), y, color, 0.05);
    };
    for (a, b) in [(-2.1, -1.05), (-1.04, 0.0), (0.01, 1.04), (1.05, 2.1)] {
        block(m, (a, b), (0., 0.14), 1.75, 0.82);
    }
    // Stone behind, for whoever looks over the low wall from outside.
    m.block(vec3(-1.4, 0.1, 0.), vec3(1.4, 1.84, 0.05), stone * 0.8);
    m.block(vec3(-1.4, 0.1, 0.05), vec3(1.4, 1.75, 0.14), tone(0x1a1414));
    for side in [-1f32, 1.] {
        for (i, tall) in [0.5, 0.5, 0.55].into_iter().enumerate() {
            let y = 0.13 + 0.5 * i as f32;
            let (a, b) = (1.34, if i % 2 == 0 { 1.94 } else { 1.88 });
            let x = ((side * a).min(side * b), (side * a).max(side * b));
            block(m, x, (y, y + tall), 1.12, 1.);
        }
    }
    // The lintel is one arch of seven stones.
    for i in 0..7 {
        let x = |k: f32| -1.44 + 2.88 * k / 7.;
        let lift = |k: f32| 0.16 * (1. - (2. * k / 7. - 1.).powi(2));
        let (a, b) = (i as f32, i as f32 + 1.);
        let shape = [
            vec2(x(a), 1.42 + lift(a)),
            vec2(x(b), 1.42 + lift(b)),
            vec2(x(b), 1.86),
            vec2(x(a), 1.86),
        ];
        let color = m.tint(stone * if i == 3 { 1.2 } else { 1.06 }, 0.06);
        m.boss(&shape, (0.1, if i == 3 { 1.2 } else { 1.14 }), color, 0.03);
    }
    slab(m, (-2.08, 1.84, 0.), (4.16, 0.17, 1.32), EDGE, 0.04);
    let round = |x: f32, z: f32| rectangle(vec2(-x, 0.), vec2(x, z));
    m.drumstone(&round(1.6, 1.12), (2., 2.12), stone * 1.12, 0.035);
    taper(m, (2.12, 2.94), ((1.5, 1.04), (0.8, 0.66)), 3, 0.5, stone);
    // The hood leans, and so does the sign on it.
    let lean = Affine3A::from_translation(vec3(0., 2.5, 0.89)) * Affine3A::from_rotation_x(-0.44);
    turned(m, lean, |m| {
        bell(0.62, Vec2::ZERO, |p| {
            m.panel(p, (0., 0.07), tone(GILT) * 1.15, 0.)
        });
    });
    for x in [-1.8, 1.8] {
        candle(m, vec3(x, 2.01, 0.9), 0.24);
        candle(m, vec3(x * 0.92, 2.01, 1.1), 0.15);
    }
    for (a, b, r) in [
        (vec3(-0.75, 0.24, 0.42), vec3(0.7, 0.26, 0.5), 0.13),
        (vec3(-0.6, 0.25, 0.78), vec3(0.78, 0.23, 0.68), 0.12),
        (vec3(-0.5, 0.45, 0.52), vec3(0.52, 0.47, 0.7), 0.11),
    ] {
        m.log(a, b, r, tone(BARK) * 0.7, tone(0xd9773a));
    }
    for (x, z) in [(-0.42, 0.55), (0.08, 0.62), (0.5, 0.52)] {
        fire(m, vec3(x, 0.16, z));
    }
}
/// One table laid for ten, six metres along x, with its benches.
pub(super) fn longtable(m: &mut Mason) {
    let oak = tone(0x8c623c);
    for x in [-2.3, 0., 2.3] {
        slab(m, (x - 0.1, 0., -0.34), (0.2, 0.74, 0.68), DARK, 0.04);
        slab(m, (x - 0.13, 0., -0.44), (0.26, 0.1, 0.88), DARK, 0.04);
    }
    for i in 0..3 {
        let z = -0.5 + i as f32 / 3.;
        let color = m.tint(oak * 1.05, 0.05);
        m.drumstone(
            &rectangle(vec2(-3., z + 0.004), vec2(3., z + 0.33)),
            (0.72, 0.82),
            color,
            0.03,
        );
    }
    // A cloth in the castle's colors along its middle.
    let run = |half: f32| rectangle(vec2(-2.85, -half), vec2(2.85, half));
    flat(m, &run(0.2), 0.826, tone(CREAM) * 0.85);
    flat(m, &run(0.15), 0.830, tone(OCHRE));
    for i in 0..5 {
        let x = -2.4 + 1.2 * i as f32;
        for side in [-1f32, 1.] {
            let p = vec3(x + 0.1 * side, 0.825, side * 0.35);
            drum(m, p, (0.10, 0.14, 0.03), tone(0x9b9a92), 8);
            drum(
                m,
                p + vec3(0.24, 0., 0.02),
                (0.05, 0.045, 0.13),
                tone(WOOD) * 1.2,
                6,
            );
        }
    }
    // Bread, a roast, apples and light, in groups with room between them.
    let crust = tone(0xa9743f);
    for (x, z) in [(-2.05, 0.02), (-1.72, -0.06), (1.05, 0.04)] {
        cushion(
            m,
            vec3(x - 0.17, 0.83, z - 0.08),
            vec3(x + 0.17, 0.97, z + 0.08),
            0.05,
            crust,
        );
    }
    pot(
        m,
        vec3(0.02, 0.83, 0.),
        12,
        &[(0.2, 0.), (0.36, 0.05), (0.36, 0.065)],
        tone(0x7f8a92),
    );
    cushion(
        m,
        vec3(-0.2, 0.86, -0.14),
        vec3(0.24, 1.1, 0.14),
        0.1,
        tone(0x8a4f2e),
    );
    pot(
        m,
        vec3(2.0, 0.83, 0.),
        9,
        &[(0.1, 0.), (0.2, 0.08), (0.2, 0.1)],
        tone(WOOD),
    );
    for (i, (x, z)) in [(1.93, 0.05), (2.08, 0.04), (2.0, -0.08)]
        .into_iter()
        .enumerate()
    {
        ball(m, vec3(x, 0.96, z), 0.07, &|_, _, _| {
            tone([0xa2452f, 0xb5872f, 0x8f3b2c][i])
        });
    }
    let jug = [
        (0.08, 0.),
        (0.12, 0.1),
        (0.08, 0.21),
        (0.06, 0.25),
        (0.08, 0.31),
    ];
    pot(m, vec3(-1.0, 0.83, 0.03), 9, &jug, tone(TEAL) * 1.2);
    pot(m, vec3(1.5, 0.83, -0.05), 9, &jug, tone(0x8a5a3c));
    for x in [-1.38, 0.62] {
        pot(
            m,
            vec3(x, 0.83, 0.),
            8,
            &[(0.09, 0.), (0.05, 0.03), (0.03, 0.2)],
            tone(GILT),
        );
        candle(m, vec3(x, 1.03, 0.), 0.2);
    }
    for z in [-0.95, 0.95] {
        for x in [-1.5, 1.5] {
            let at = Affine3A::from_translation(vec3(x, 0., z))
                * Affine3A::from_scale(vec3(1.55, 1., 1.1));
            turned(m, at, |m| Kind::Bench.build(m));
        }
    }
}
/// Cloth in the castle's colors with its bell, from a pole at y 0. The long one hangs outside.
pub(super) fn colors(m: &mut Mason, wide: f32, long: f32) {
    let half = wide / 2.;
    m.log(
        vec3(-half - 0.14, 0.05, 0.1),
        vec3(half + 0.14, 0.05, 0.1),
        0.055,
        tone(DARK),
        tone(GILT),
    );
    let fold = |x: f32, v: f32| 0.11 + 0.035 * (x * 9. / wide + 0.6).sin() * (0.3 + 0.7 * v);
    let at = |u: f32, v: f32| {
        let x = (u - 0.5) * wide;
        // It ends in two tails.
        let end = long - 0.5 * wide * (1. - (2. * u - 1.).abs());
        vec3(x, 0.03 - v * end, fold(x, v))
    };
    let paint = |u: f32, v: f32| {
        let shade = 1. + 0.10 * (u * 9. - 4.).cos();
        if !(0.13..0.87).contains(&u) || v > 0.93 {
            tone(CREAM) * 0.92 * shade
        } else {
            tone(OCHRE) * shade
        }
    };
    cloth(m, (8, 10), Vec3::Z, &at, &paint);
    let y = -(long * 0.36).max(wide * 0.62);
    bell(wide * 0.66, vec2(0., y), |p| {
        m.panel(p, (0.14, 0.165), tone(CREAM) * 1.05, 0.)
    });
}
/// Pale stones round a gate, three metres wide and high, with the bell over it.
pub(super) fn gatearch(m: &mut Mason) {
    let stone = tone(PALE);
    for side in [-1f32, 1.] {
        for i in 0..6 {
            let y = 0.52 * i as f32;
            let wide = if i % 2 == 0 { 0.62 } else { 0.44 };
            let (a, b) = (side * 1.5, side * (1.5 + wide));
            let color = m.tint(stone, 0.06);
            let shape = rectangle(vec2(a.min(b), y), vec2(a.max(b), y + 0.52));
            m.boss(&shape, (0., 0.26), color, 0.035);
        }
        // A corbel with a lamp's iron over each side.
        slab(
            m,
            ((side * 1.72) - 0.2, 3.12, 0.),
            (0.4, 0.2, 0.4),
            PALE,
            0.04,
        );
    }
    for i in 0..9 {
        let edge = |k: f32, out: f32| {
            let a = TAU / 2. * (0.86 - 0.72 * k / 9.);
            vec2(a.cos() * (1.78 + out), 2.36 + a.sin() * (0.78 + out))
        };
        let (a, b) = (i as f32, i as f32 + 1.);
        let shape = [edge(a, 0.), edge(b, 0.), edge(b, 0.42), edge(a, 0.42)];
        let color = m.tint(stone * if i == 4 { 1.15 } else { 1.03 }, 0.05);
        m.boss(&shape, (0., if i == 4 { 0.36 } else { 0.28 }), color, 0.035);
    }
    let shield = [
        (-0.5, 4.75),
        (0.5, 4.75),
        (0.5, 4.1),
        (0., 3.62),
        (-0.5, 4.1),
    ]
    .map(Vec2::from);
    m.panel(&shield, (0., 0.3), stone * 1.12, 0.);
    m.panel(&inset(&shield, 0.07), (0.3, 0.33), tone(OCHRE), 0.);
    bell(0.56, vec2(0., 4.36), |p| {
        m.panel(p, (0.33, 0.36), tone(CREAM), 0.)
    });
}
/// The old tree of the terrace in a ring of stone, up to where its crown begins.
pub(super) fn oldtree(m: &mut Mason) {
    let n = 14;
    let edge = |r: f32, i: usize| Vec2::from_angle(TAU * i as f32 / n as f32) * r;
    for i in 0..n {
        let shape = [
            edge(1.22, i),
            edge(1.22, i + 1),
            edge(1.72, i + 1),
            edge(1.72, i),
        ];
        let color = m.tint(tone(PALE), 0.07);
        m.drumstone(&inset(&shape, 0.008), (0., 0.46), color, 0.05);
    }
    let soil: Vec<Vec2> = (0..n).map(|i| edge(1.26, i)).collect();
    flat(m, &soil, 0.34, tone(0x4d4030));
    let rows = [
        (vec3(0., 0.3, 0.), 0.62),
        (vec3(0.02, 0.7, 0.), 0.46),
        (vec3(0.1, 1.5, 0.05), 0.38),
        (vec3(0.02, 2.4, 0.02), 0.36),
        (vec3(-0.08, 3.1, -0.04), 0.33),
        (vec3(-0.03, 3.8, 0.), 0.1),
    ];
    bark(m, &rows, 11);
    // Its lowest boughs stay when the storey over them is opened, or it would be a stump.
    for (to, r) in CROWN {
        let end = vec3(to.x * 0.86, to.y - 0.8, to.z * 0.86);
        let from = vec3(-0.03, 2.5, 0.);
        bough(
            m,
            (from, from.lerp(end, 0.55) - Vec3::Y * 0.12, end),
            (0.17, 0.07),
        );
        leaves(m, end, r * 0.6, GOLD);
        let side = vec3(-to.z, 0.5, to.x) * 0.36;
        leaves(m, end + side, r * 0.42, GOLD);
        leaves(m, end - side * vec3(0.9, 0.5, 0.9), r * 0.36, GOLD);
    }
    for i in 0..5 {
        let d = Vec2::from_angle(i as f32 * TAU / 5. + m.random(0., 0.5));
        let p = |r: f32, y: f32| vec3(d.x * r, y, d.y * r);
        bough(m, (p(0.3, 0.8), p(0.62, 0.44), p(1.02, 0.3)), (0.15, 0.06));
    }
    // Leaves have fallen round it.
    for _ in 0..70 {
        let (a, r) = (m.random(0., TAU), m.random(0.5, 3.4));
        let p = Vec2::from_angle(a) * r;
        let y = if r < 1.2 {
            0.36
        } else if r < 1.75 {
            0.475
        } else {
            0.012
        };
        let color = m.tint(
            tone([0xc08a35, 0xb06f2c, 0xd0a04a][(r * 9.) as usize % 3]),
            0.1,
        );
        let turn = Vec2::from_angle(m.random(0., TAU)) * 0.09;
        let leaf = [
            p + turn,
            p + turn.perp() * 0.6,
            p - turn,
            p - turn.perp() * 0.6,
        ];
        flat(m, &leaf, y, color);
    }
}
const GOLD: [u32; 4] = [0x6b4a2a, 0x96672c, 0xb8832f, 0xd0a246];
/// Where the leaves of the old tree are, and how far they reach.
const CROWN: [(Vec3, f32); 5] = [
    (vec3(-1.5, 4.5, 0.5), 1.15),
    (vec3(1.45, 4.7, 0.35), 1.2),
    (vec3(0.1, 4.4, 1.5), 1.05),
    (vec3(0.2, 4.7, -1.5), 1.15),
    (vec3(-0.1, 5.8, 0.), 1.45),
];
/// Pale stone round the flue that goes up from the kitchen through a room.
pub(super) fn casing(m: &mut Mason) {
    let round = |half: f32| rectangle(Vec2::splat(-half), Vec2::splat(half));
    m.drumstone(&round(0.6), (0., 0.36), tone(PALE) * 0.86, 0.06);
    for i in 0..4 {
        let y = 0.36 + 0.58 * i as f32;
        let color = m.tint(tone(PALE), 0.06);
        m.drumstone(&round(0.5), (y, y + 0.574), color, 0.04);
    }
    m.drumstone(&round(0.58), (2.68, 2.92), tone(PALE) * 1.08, 0.06);
    // The bell on the sides that look into the room.
    for turn in [-std::f32::consts::FRAC_PI_2, std::f32::consts::PI] {
        turned(m, Affine3A::from_rotation_y(turn), |m| {
            bell(0.6, vec2(0., 1.75), |p| {
                m.panel(p, (0.49, 0.525), tone(OCHRE) * 1.1, 0.)
            });
        });
    }
}
/// Its crown, from the same foot.
pub(super) fn goldcrown(m: &mut Mason) {
    let from = vec3(-0.08, 3., -0.04);
    bark(m, &[(from, 0.36), (vec3(-0.02, 3.9, 0.), 0.27)], 9);
    for (to, r) in CROWN {
        let low = vec3(-0.03, 3.5, 0.);
        bough(
            m,
            (low, low.lerp(to, 0.55) - Vec3::Y * 0.2, to),
            (0.17, 0.06),
        );
        leaves(m, to, r, GOLD);
        for k in 0..3 {
            let d = Vec2::from_angle(TAU * k as f32 / 3. + to.x) * r * 0.85;
            let at = to + vec3(d.x, m.random(-0.3, 0.35) * r, d.y);
            let small = m.random(0.45, 0.62) * r;
            leaves(m, at, small, GOLD);
        }
    }
}

const OAK: u32 = 0x8c623c;
const STEEL: u32 = 0x8d97a1;

/// The table where the cook works: a thick block with what is for supper on it.
pub(super) fn kitchenboard(m: &mut Mason) {
    for x in [-1.25, 1.25] {
        for z in [-0.42, 0.42] {
            m.block(
                vec3(x - 0.11, 0., z - 0.11),
                vec3(x + 0.11, 0.72, z + 0.11),
                tone(DARK),
            );
        }
        beam(m, vec3(x, 0.2, -0.42), vec3(x, 0.2, 0.42), 0.12, DARK);
    }
    beam(m, vec3(-1.25, 0.2, 0.), vec3(1.25, 0.2, 0.), 0.12, DARK);
    for i in 0..3 {
        let z = -0.63 + 0.42 * i as f32;
        let color = m.tint(tone(OAK) * 1.12, 0.06);
        m.drumstone(
            &rectangle(vec2(-1.55, z + 0.004), vec2(1.55, z + 0.416)),
            (0.7, 0.86),
            color,
            0.035,
        );
    }
    // A ham with its bone, on a board.
    slab(m, (-1.35, 0.86, -0.3), (0.95, 0.05, 0.58), WOOD, 0.05);
    cushion(
        m,
        vec3(-1.25, 0.91, -0.2),
        vec3(-0.72, 1.24, 0.2),
        0.14,
        tone(0x9a4f38),
    );
    m.log(
        vec3(-0.76, 1.06, 0.),
        vec3(-0.48, 1.08, 0.02),
        0.045,
        tone(LINEN),
        tone(LINEN),
    );
    // Dough and loaves in flour.
    let flour: Vec<Vec2> = (0..9)
        .map(|i| {
            vec2(0.35, 0.05)
                + Vec2::from_angle(TAU * i as f32 / 9.) * vec2(0.62, m.random(0.4, 0.5))
        })
        .collect();
    flat(m, &flour, 0.865, tone(0xcfc3a8));
    for (x, z, by) in [(0.1, 0.22, 1.), (0.42, 0.26, 0.92), (0.72, 0.18, 1.06)] {
        cushion(
            m,
            vec3(x - 0.13, 0.865, z - 0.2),
            vec3(x + 0.13, 1.03, z + 0.12),
            0.06,
            tone(0xb27b42) * by,
        );
    }
    cushion(
        m,
        vec3(0.12, 0.865, -0.32),
        vec3(0.55, 1.0, -0.02),
        0.08,
        tone(0xd8cba8),
    );
    // A copper pot with a ladle, and three cabbages.
    pot(
        m,
        vec3(1.18, 0.86, -0.2),
        10,
        &[(0.2, 0.), (0.25, 0.08), (0.25, 0.32), (0.28, 0.34)],
        tone(0xb0683c),
    );
    beam(
        m,
        vec3(1.18, 0.95, -0.2),
        vec3(1.36, 1.42, -0.34),
        0.035,
        IRON,
    );
    for (x, z) in [(1.05, 0.38), (1.34, 0.3), (1.2, 0.5)] {
        ball(m, vec3(x, 0.98, z), 0.13, &|_, _, _| tone(0x6f8a55));
    }
}
/// A cask as high as the cellar, with a small one for a sense of its size.
pub(super) fn greattun(m: &mut Mason) {
    let by = Affine3A::from_scale(vec3(1.62, 1.62, 1.9));
    turned(m, by, |m| super::rooms::tun(m));
    // The castle's bell is burnt into its head.
    turned(m, Affine3A::from_translation(vec3(0., 2.02, 1.6)), |m| {
        bell(0.7, Vec2::ZERO, |p| m.panel(p, (0., 0.05), tone(OCHRE), 0.))
    });
}
/// A loom, and on it one of the castle's long banners, half done.
pub(super) fn loom(m: &mut Mason) {
    for x in [-1.1f32, 1.1] {
        for z in [-0.45, 0.35] {
            m.block(
                vec3(x - 0.08, 0., z - 0.08),
                vec3(x + 0.08, if z < 0. { 2.3 } else { 0.95 }, z + 0.08),
                tone(DARK),
            );
        }
        beam(m, vec3(x, 0.9, 0.35), vec3(x, 1.35, -0.45), 0.11, WOOD);
        beam(m, vec3(x, 0.16, 0.35), vec3(x, 0.16, -0.45), 0.13, DARK);
    }
    for (y, z, r) in [(2.2, -0.45, 0.11), (0.86, 0.35, 0.13)] {
        m.log(
            vec3(-1.25, y, z),
            vec3(1.25, y, z),
            r,
            tone(OAK),
            tone(EDGE),
        );
    }
    // Cloth rises from the front bar, threads go on to the bar on top.
    let on = |x: f32, v: f32| vec3(x, 0.95 + 1.25 * v, 0.32 - 0.72 * v);
    let sheet = |m: &mut Mason, (a, b): (f32, f32), (v, w): (f32, f32), color: Vec3| {
        let points = [on(a, v), on(b, v), on(b, w), on(a, w)];
        m.face(&points, vec3(0., 0., -9.), color, 0.);
        m.face(&points, vec3(0., 0., 9.), color * 0.8, 0.);
    };
    sheet(m, (-0.78, 0.78), (0., 0.56), tone(OCHRE) * 1.12);
    for side in [-1f32, 1.] {
        let (a, b) = (side * 0.78, side * 0.95);
        sheet(m, (a.min(b), a.max(b)), (0., 0.56), tone(CREAM));
    }
    for i in 0..15 {
        let x = -0.93 + 1.86 * i as f32 / 14.;
        sheet(m, (x - 0.014, x + 0.014), (0.56, 0.98), tone(LINEN));
    }
    let lie = Affine3A::from_translation(vec3(0., 1.28, 0.17)) * Affine3A::from_rotation_x(-0.52);
    turned(m, lie, |m| {
        bell(0.62, Vec2::ZERO, |p| {
            m.panel(p, (0., 0.02), tone(CREAM) * 1.05, 0.)
        })
    });
    // The comb and the shuttle.
    beam(m, on(-1.05, 0.62), on(1.05, 0.62), 0.09, EDGE);
    slab(m, (-0.2, 1.72, -0.06), (0.4, 0.05, 0.1), WOOD, 0.05);
    // Whoever weaves sits here, with a basket of wool.
    slab(m, (-0.55, 0.42, 0.78), (1.1, 0.07, 0.3), OAK, 0.05);
    for x in [-0.42, 0.42] {
        m.block(
            vec3(x - 0.05, 0., 0.82),
            vec3(x + 0.05, 0.42, 1.04),
            tone(DARK),
        );
    }
    pot(
        m,
        vec3(0.95, 0., 0.85),
        9,
        &[(0.2, 0.), (0.27, 0.3)],
        tone(EDGE),
    );
    for (x, z, c) in [(0.88, 0.8, OCHRE), (1.05, 0.86, CREAM), (0.94, 0.97, OCHRE)] {
        ball(m, vec3(x, 0.33, z), 0.12, &|_, _, _| tone(c) * 1.1);
    }
}
/// A table with the whole land on it, cut from wood: hills, woods, the river, and the castle's flag.
pub(super) fn landtable(m: &mut Mason) {
    for x in [-1.05, 1.05] {
        for z in [-0.72, 0.72] {
            leg(m, vec3(x, 0., z), vec3(x, 0.72, z), (0.2, 0.15), tone(DARK));
        }
    }
    slab(m, (-1.3, 0.62, -0.95), (2.6, 0.12, 1.9), WOOD, 0.03);
    let sea = rectangle(vec2(-1.26, -0.91), vec2(1.26, 0.91));
    flat(m, &sea, 0.765, tone(0x3e5f74));
    for (low, size) in [
        ((-1.35, 0.7, -1.), (2.7, 0.16, 0.09)),
        ((-1.35, 0.7, 0.91), (2.7, 0.16, 0.09)),
        ((-1.35, 0.7, -0.91), (0.09, 0.16, 1.82)),
        ((1.26, 0.7, -0.91), (0.09, 0.16, 1.82)),
    ] {
        slab(m, low, size, OAK, 0.05);
    }
    let coast = |by: f32, at: Vec2, n: usize, salt: f32| -> Vec<Vec2> {
        (0..n)
            .map(|i| {
                let a = TAU * i as f32 / n as f32;
                let r = 1. + 0.16 * (a * 3. + salt).sin() + 0.1 * (a * 5. + salt * 2.).sin();
                at + Vec2::from_angle(a) * vec2(1.02, 0.7) * r * by
            })
            .collect()
    };
    let land = hull(coast(0.98, Vec2::ZERO, 18, 0.6));
    m.column(&land, (0.75, 0.79), tone(0xa9976a), 0.);
    m.column(&inset(&land, 0.06), (0.78, 0.83), tone(0x66784a), 0.);
    for (x, z, r, c) in [(-0.5, 0.2, 0.34, 0x4f6645), (0.38, -0.3, 0.3, 0x8a8356)] {
        let some: Vec<Vec2> = coast(r, vec2(x, z), 10, x);
        m.column(&hull(some), (0.82, 0.86), tone(c), 0.);
    }
    let peak = |m: &mut Mason, x: f32, z: f32, r: f32, tall: f32, c: u32| {
        let foot = ring(vec3(x, 0.82, z), r, 6);
        for i in 0..6 {
            let tip = vec3(x, 0.82 + tall, z);
            m.face(
                &[foot[i], foot[(i + 1) % 6], tip],
                vec3(x, 0.8, z),
                tone(c),
                0.,
            );
        }
    };
    for (x, z, r, tall) in [
        (-0.72, -0.22, 0.17, 0.3),
        (-0.56, -0.36, 0.14, 0.22),
        (-0.88, -0.06, 0.12, 0.17),
        (0.62, -0.38, 0.15, 0.2),
    ] {
        peak(m, x, z, r, tall, 0x8a8a88);
    }
    for (x, z) in [
        (-0.62, 0.14),
        (-0.5, 0.26),
        (-0.36, 0.16),
        (-0.42, 0.36),
        (0.02, 0.44),
        (0.12, 0.36),
        (0.72, 0.12),
    ] {
        peak(m, x, z, 0.06, 0.14, 0x35563f);
    }
    let river = [
        vec2(-0.62, -0.18),
        vec2(-0.2, -0.05),
        vec2(0.02, 0.16),
        vec2(0.32, 0.22),
        vec2(0.5, 0.56),
    ];
    for w in river.windows(2) {
        let side = (w[1] - w[0]).normalize().perp() * 0.025;
        let line = [w[0] - side, w[1] - side, w[1] + side, w[0] + side];
        flat(m, &line, 0.866, tone(0x4f7c94));
    }
    // The castle, larger than it is, and its flag.
    m.block(vec3(0.3, 0.82, -0.08), vec3(0.5, 0.95, 0.08), tone(PALE));
    m.block(vec3(0.44, 0.9, -0.08), vec3(0.52, 1.08, 0.), tone(CREAM));
    beam(
        m,
        vec3(0.48, 1.05, -0.04),
        vec3(0.48, 1.36, -0.04),
        0.02,
        DARK,
    );
    m.panel(
        &[vec2(0.49, 1.35), vec2(0.72, 1.29), vec2(0.49, 1.22)],
        (-0.045, -0.035),
        tone(OCHRE) * 1.2,
        0.,
    );
    for (x, z, dye) in [(-0.1, -0.35, Dye::Red), (-0.3, 0.02, Dye::Blue)] {
        beam(m, vec3(x, 0.82, z), vec3(x, 1.05, z), 0.02, DARK);
        ball(m, vec3(x, 1.06, z), 0.04, &|_, _, _| dye.color() * 1.3);
    }
}
/// A bed with a roof, its long side at the wall, with curtains tied back.
pub(super) fn boxbed(m: &mut Mason) {
    for (x, z) in [(-1.1, 0.08), (1.1, 0.08), (-1.1, 1.06), (1.1, 1.06)] {
        m.block(
            vec3(x - 0.07, 0., z - 0.07),
            vec3(x + 0.07, 2.2, z + 0.07),
            tone(DARK),
        );
    }
    slab(m, (-1.05, 0.2, 0.03), (2.1, 0.24, 1.08), OAK, 0.05);
    cushion(
        m,
        vec3(-1.02, 0.42, 0.06),
        vec3(1.02, 0.62, 1.05),
        0.08,
        tone(LINEN),
    );
    cushion(
        m,
        vec3(-0.45, 0.46, 0.05),
        vec3(1.04, 0.71, 1.1),
        0.1,
        tone(OCHRE) * 1.05,
    );
    slab(m, (-0.46, 0.68, 0.06), (0.16, 0.045, 1.04), CREAM, 0.03);
    cushion(
        m,
        vec3(-0.98, 0.58, 0.2),
        vec3(-0.6, 0.78, 0.92),
        0.09,
        tone(LINEN) * 1.12,
    );
    for x in [-1.12f32, 1.02] {
        slab(m, (x, 0.44, 0.1), (0.1, 0.62, 0.92), OAK, 0.05);
    }
    // The roof of the bed is a frame with cloth over it, narrow enough to look under.
    slab(m, (-1.2, 2.14, 0.), (2.4, 0.12, 0.12), OAK, 0.04);
    slab(m, (-1.2, 2.14, 1.02), (2.4, 0.12, 0.12), OAK, 0.04);
    let top = [
        vec3(-1.15, 2.2, 0.06),
        vec3(1.15, 2.2, 0.06),
        vec3(1.15, 2.2, 0.42),
        vec3(-1.15, 2.2, 0.42),
    ];
    m.face(&top, Vec3::ZERO, tone(OCHRE) * 0.9, 0.);
    for side in [-1f32, 1.] {
        for (y, tall, wide) in [(1.2, 0.96, 0.17), (0.5, 0.72, 0.13)] {
            let x = side * 1.0;
            m.block(
                vec3(x - wide, y, 1.0),
                vec3(x + wide, y + tall, 1.15),
                tone(OCHRE) * if y > 1. { 1. } else { 0.86 },
            );
        }
        slab(m, (side - 0.16, 1.16, 0.97), (0.32, 0.07, 0.2), CREAM, 0.03);
    }
}
/// The great horn of the watch on its trestle. It is blown when something comes up the road.
pub(super) fn horn(m: &mut Mason) {
    for x in [-0.6f32, 0.45] {
        for z in [0.12, 0.72] {
            beam(m, vec3(x, 0., z), vec3(x, 0.95, 0.42), 0.09, DARK);
        }
        beam(m, vec3(x, 0.3, 0.2), vec3(x, 0.3, 0.64), 0.07, WOOD);
        beam(m, vec3(x, 0.9, 0.36), vec3(x, 1.12, 0.3), 0.08, DARK);
        beam(m, vec3(x, 0.9, 0.48), vec3(x, 1.12, 0.54), 0.08, DARK);
    }
    beam(m, vec3(-0.6, 0.5, 0.42), vec3(0.45, 0.5, 0.42), 0.08, WOOD);
    // It bends up and grows to its mouth.
    let row = |i: usize| {
        let t = i as f32 / 8.;
        let at = vec3(-1.05 + 2.0 * t, 1.0 + 0.62 * t * t, 0.42);
        let along = vec3(2.0, 1.24 * t, 0.).normalize();
        let up = vec3(-along.y, along.x, 0.);
        let r = 0.05 + 0.05 * t + 0.2 * t.powi(3);
        let points: Vec<Vec3> = (0..9)
            .map(|k| {
                let a = Vec2::from_angle(TAU * k as f32 / 9.);
                at + up * a.x * r + Vec3::Z * a.y * r
            })
            .collect();
        (points, at)
    };
    for i in 0..8 {
        let ((a, p), (b, q)) = (row(i), row(i + 1));
        let gilt = matches!(i, 0 | 3 | 7);
        let color = tone(if gilt { GILT } else { 0xb9a27c }) * (0.78 + 0.05 * i as f32);
        for k in 0..9 {
            let n = (k + 1) % 9;
            m.face(&[a[k], a[n], b[n], b[k]], (p + q) / 2., color, 0.);
        }
    }
    let (mouth, at) = row(8);
    m.face(&mouth, at - Vec3::X, tone(0x2a211c), 0.);
}
/// Arms of the watch against a wall: spears, shields in the castle's colors, two swords.
pub(super) fn armrack(m: &mut Mason) {
    for x in [-1.18, 1.18] {
        beam(m, vec3(x, 0., 0.42), vec3(x, 1.75, 0.08), 0.12, DARK);
    }
    slab(m, (-1.25, 0., 0.2), (2.5, 0.12, 0.34), DARK, 0.04);
    slab(m, (-1.25, 0.86, 0.12), (2.5, 0.11, 0.12), WOOD, 0.04);
    slab(m, (-1.25, 1.6, 0.03), (2.5, 0.11, 0.12), WOOD, 0.04);
    for x in [-1.02f32, -0.82, 0.82, 1.02] {
        let (a, b) = (vec3(x, 0.1, 0.44), vec3(x, 2.3, 0.08));
        beam(m, a, b, 0.045, EDGE);
        let lean = Affine3A::from_translation(b);
        turned(m, lean, |m| {
            let tip = [
                vec2(-0.07, 0.),
                vec2(0., -0.05),
                vec2(0.07, 0.),
                vec2(0., 0.32),
            ];
            m.panel(&tip, (-0.015, 0.02), tone(STEEL) * 1.15, 0.);
        });
    }
    let lean = Affine3A::from_rotation_x(-0.2);
    for (x, first) in [(-0.4f32, true), (0.4, false)] {
        let at = Affine3A::from_translation(vec3(x, 0.52, 0.42)) * lean;
        turned(m, at, |m| {
            let round = |r: f32| -> Vec<Vec2> {
                (0..12)
                    .map(|i| Vec2::from_angle(TAU * i as f32 / 12.) * r)
                    .collect()
            };
            m.panel(&round(0.37), (0., 0.05), tone(STEEL) * 0.7, 0.);
            let (field, sign) = if first {
                (OCHRE, CREAM)
            } else {
                (CREAM, OCHRE)
            };
            m.panel(&round(0.31), (0.05, 0.065), tone(field) * 1.1, 0.);
            bell(0.4, Vec2::ZERO, |p| {
                m.panel(p, (0.065, 0.085), tone(sign) * 1.1, 0.)
            });
        });
    }
    for x in [-0.22f32, 0.22] {
        let at = Affine3A::from_translation(vec3(x, 1.1, 0.22)) * Affine3A::from_rotation_x(-0.2);
        turned(m, at, |m| {
            let blade = [
                vec2(-0.045, 0.),
                vec2(0., -0.13),
                vec2(0.045, 0.),
                vec2(0.045, 0.62),
                vec2(-0.045, 0.62),
            ];
            m.panel(&blade, (0., 0.03), tone(STEEL) * 1.2, 0.);
            m.panel(
                &rectangle(vec2(-0.15, 0.62), vec2(0.15, 0.68)),
                (-0.01, 0.045),
                tone(GILT),
                0.,
            );
            m.panel(
                &rectangle(vec2(-0.03, 0.68), vec2(0.03, 0.88)),
                (0., 0.035),
                tone(DARK),
                0.,
            );
        });
    }
}
/// Two beds one over the other, for whoever has the night watch.
pub(super) fn bunks(m: &mut Mason) {
    for (x, z) in [(-1.05, 0.07), (1.05, 0.07), (-1.05, 0.93), (1.05, 0.93)] {
        m.block(
            vec3(x - 0.07, 0., z - 0.07),
            vec3(x + 0.07, 1.95, z + 0.07),
            tone(DARK),
        );
    }
    for (y, dye) in [(0.36, OCHRE), (1.3, 0x5d6c79)] {
        slab(m, (-1.05, y, 0.04), (2.1, 0.14, 0.92), OAK, 0.05);
        cushion(
            m,
            vec3(-1., y + 0.13, 0.08),
            vec3(1., y + 0.27, 0.9),
            0.06,
            tone(LINEN) * 0.95,
        );
        cushion(
            m,
            vec3(-0.45, y + 0.15, 0.06),
            vec3(1.01, y + 0.33, 0.95),
            0.07,
            tone(dye),
        );
        cushion(
            m,
            vec3(-0.96, y + 0.24, 0.2),
            vec3(-0.62, y + 0.39, 0.78),
            0.06,
            tone(LINEN) * 1.1,
        );
    }
    for x in [0.5, 0.85] {
        beam(m, vec3(x, 0., 1.2), vec3(x, 1.6, 0.98), 0.06, EDGE);
    }
    for i in 1..5 {
        let t = i as f32 / 5.;
        let p = vec3(0.5, 1.6 * t, 1.2 - 0.22 * t);
        beam(m, p, p + Vec3::X * 0.35, 0.05, EDGE);
    }
}
/// A great crossbow on a frame, its bolt toward +z.
pub(super) fn ballista(m: &mut Mason) {
    for x in [-0.55f32, 0.55] {
        slab(m, (x - 0.09, 0., -0.8), (0.18, 0.16, 1.5), DARK, 0.04);
        beam(m, vec3(x, 0.1, -0.55), vec3(x * 0.3, 0.9, 0.05), 0.12, WOOD);
        beam(m, vec3(x, 0.1, 0.5), vec3(x * 0.3, 0.9, 0.05), 0.12, WOOD);
    }
    slab(m, (-0.6, 0.02, -0.12), (1.2, 0.14, 0.24), DARK, 0.04);
    // The stock rises to the front.
    let tilt = Affine3A::from_translation(vec3(0., 0.98, 0.)) * Affine3A::from_rotation_x(-0.1);
    turned(m, tilt, |m| {
        slab(m, (-0.13, 0., -1.2), (0.26, 0.17, 2.2), OAK, 0.04);
        slab(m, (-0.18, 0.02, 0.62), (0.36, 0.24, 0.2), IRON, 0.04);
        // Two bent arms and the string that is drawn back.
        let arm = [
            vec3(0., 0.16, 0.74),
            vec3(0.55, 0.16, 0.62),
            vec3(1.0, 0.16, 0.3),
        ];
        for side in [-1f32, 1.] {
            let p = arm.map(|p| p * vec3(side, 1., 1.));
            beam(m, p[0], p[1], 0.13, WOOD);
            beam(m, p[1], p[2], 0.1, WOOD);
            beam(m, p[1] * 0.99, p[1] * 1.04, 0.16, IRON);
            beam(m, p[2], vec3(0., 0.2, -0.62), 0.022, LINEN);
        }
        beam(m, vec3(0., 0.22, -0.62), vec3(0., 0.22, 1.05), 0.055, EDGE);
        let tip = [vec2(-0.07, 0.), vec2(0.07, 0.), vec2(0., 0.24)];
        let lie = Affine3A::from_translation(vec3(0., 0.23, 1.03))
            * Affine3A::from_rotation_x(std::f32::consts::FRAC_PI_2);
        turned(m, lie, |m| {
            m.panel(&tip, (-0.02, 0.02), tone(STEEL) * 1.2, 0.)
        });
        // A windlass draws the string.
        m.log(
            vec3(-0.36, 0.1, -1.02),
            vec3(0.36, 0.1, -1.02),
            0.08,
            tone(WOOD),
            tone(EDGE),
        );
        for side in [-1f32, 1.] {
            let x = side * 0.38;
            beam(m, vec3(x, -0.22, -1.02), vec3(x, 0.42, -1.02), 0.05, DARK);
            beam(m, vec3(x, 0.1, -1.34), vec3(x, 0.1, -0.7), 0.05, DARK);
        }
    });
}
/// The winch over the gate: a drum with two wheels, and chains that go down through the floor.
pub(super) fn winch(m: &mut Mason) {
    let y = 1.02;
    for x in [-0.95f32, 0.95] {
        for z in [-0.5, 0.5] {
            beam(m, vec3(x, 0., z), vec3(x, y + 0.08, z * 0.12), 0.15, DARK);
        }
        slab(m, (x - 0.1, 0., -0.6), (0.2, 0.12, 1.2), DARK, 0.04);
        slab(
            m,
            (x - 0.13, y - 0.02, -0.16),
            (0.26, 0.2, 0.32),
            IRON,
            0.04,
        );
    }
    m.log(
        vec3(-1.5, y, 0.),
        vec3(1.5, y, 0.),
        0.09,
        tone(IRON) * 1.2,
        tone(IRON),
    );
    m.log(
        vec3(-0.82, y, 0.),
        vec3(0.82, y, 0.),
        0.24,
        tone(OAK),
        tone(EDGE),
    );
    // Wheels with eight handles.
    for x in [-1.32f32, 1.32] {
        for i in 0..4 {
            let d = Vec2::from_angle(TAU * i as f32 / 8. + 0.2) * 0.82;
            let d = vec3(0., d.y, d.x);
            let hub = vec3(x, y, 0.);
            beam(m, hub - d, hub + d, 0.07, WOOD);
        }
        let rim = |i: usize| {
            let d = Vec2::from_angle(TAU * i as f32 / 8. + 0.2) * 0.6;
            vec3(x, y + d.y, d.x)
        };
        for i in 0..8 {
            beam(m, rim(i), rim(i + 1), 0.08, EDGE);
        }
    }
    // Turns of chain on the drum, and both ends down to the gate.
    for x in [-0.45f32, 0.45] {
        for i in 0..4 {
            let at = x + (i as f32 - 1.5) * 0.09;
            m.log(
                vec3(at - 0.035, y, 0.),
                vec3(at + 0.035, y, 0.),
                0.29,
                tone(IRON) * 1.35,
                tone(IRON),
            );
        }
        beam(m, vec3(x, y - 0.1, 0.27), vec3(x, 0.03, 0.55), 0.06, IRON);
        slab(m, (x - 0.16, 0., 0.42), (0.32, 0.035, 0.26), IRON, 0.03);
    }
}
/// Signs in a ring on the floor round a rune table.
pub(super) fn runering(m: &mut Mason) {
    let n = 24;
    let edge = |r: f32, i: usize| Vec2::from_angle(TAU * i as f32 / n as f32) * r;
    let band = |m: &mut Mason, (a, b): (f32, f32), y: f32, color: Vec3| {
        for i in 0..n {
            let shape = [edge(a, i), edge(a, i + 1), edge(b, i + 1), edge(b, i)];
            flat(m, &shape, y, color);
        }
    };
    band(m, (0.92, 1.62), 0.010, tone(PALE) * 0.82);
    band(m, (0.92, 0.98), 0.013, tone(OCHRE));
    band(m, (1.56, 1.62), 0.013, tone(OCHRE));
    // Eight signs of three strokes each.
    for i in 0..8 {
        let out = Vec2::from_angle(TAU * (i as f32 + 0.5) / 8.);
        let mut stroke = |a: Vec2, b: Vec2| {
            let turn = |p: Vec2| out * (1.27 + p.y) + out.perp() * p.x;
            let (a, b) = (turn(a), turn(b));
            let side = (b - a).normalize().perp() * 0.024;
            flat(
                m,
                &[a - side, b - side, b + side, a + side],
                0.014,
                tone(0x4a4560),
            );
        };
        stroke(vec2(0., -0.2), vec2(0., 0.2));
        let k = [0.12, -0.1, 0.02][i % 3];
        stroke(vec2(0., k), vec2(0.13, k + 0.1));
        let side = if i % 2 == 0 { -0.13 } else { 0.13 };
        stroke(vec2(0., -k), vec2(side, -k - 0.1));
    }
}
/// A cloth in the castle's color that lies on the middle of the wide stairs and climbs along x.
pub(super) fn stairrunner(m: &mut Mason) {
    let n = 8;
    let (tread, rise) = (4. / n as f32, STOREY / n as f32);
    // Just over the steps of `props::stairs`, which begin at the height of a floor.
    let foot = 0.1;
    let mut way = vec![];
    for i in 0..n {
        let (x, top) = (i as f32 * tread, (i + 1) as f32 * rise);
        way.extend([
            vec2(x + 0.036, top - rise + 0.014),
            vec2(x + 0.036, top - 0.132),
            vec2(x - 0.044, top - 0.114),
            vec2(x - 0.032, top - 0.035),
            vec2(x + 0.045, top + 0.012),
        ]);
    }
    way.push(vec2(4.6, STOREY + 0.012));
    let field = tone(OCHRE) * 0.85;
    let rim = tone(CREAM) * 0.8;
    for w in way.windows(2) {
        let (a, b) = (w[0], w[1]);
        let up = (b - a).perp().normalize();
        // Trodden pale on the steps, darker where it hangs.
        let shade = if up.y > 0.9 { 1.1 } else { 0.8 };
        for (from, to, color) in [
            (-0.78, -0.66, field),
            (-0.66, -0.58, rim),
            (-0.58, 0.58, field),
            (0.58, 0.66, rim),
            (0.66, 0.78, field),
        ] {
            let at = |p: Vec2, z: f32| vec3(p.x, p.y + foot, z);
            let points = [at(a, from), at(a, to), at(b, to), at(b, from)];
            let inside = ((a + b) / 2. - up).extend((from + to) / 2.);
            m.face(&points, inside, color * shade, 0.);
        }
    }
}
