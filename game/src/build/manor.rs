//! What makes the mansion his: the floor, the throne and the lights of the great hall, and the drive
//! before its door.
use super::{crafts::*, joinery::*, material::*, props::*, shape::*};
use glam::{Affine3A, Quat, Vec2, Vec3, vec2, vec3};
use std::f32::consts::{FRAC_PI_2, PI, SQRT_2, TAU};

const PALE: u32 = 0x8b8880;
const NIGHT: u32 = 0x3f3f4b;
const BLOOD: u32 = 0x5c1d27;
const BONE: u32 = 0x9a9282;

/// Only the upper side, a few millimetres over what is below it.
fn flat(m: &mut Mason, outline: &[Vec2], y: f32, color: Vec3, glow: f32) {
    let points: Vec<Vec3> = outline.iter().map(|p| vec3(p.x, y, p.y)).collect();
    let below = points.iter().sum::<Vec3>() / points.len() as f32 - Vec3::Y;
    m.face(&points, below, color, glow);
}
fn at(r: f32, a: f32) -> Vec2 {
    Vec2::from_angle(a) * r
}
/// A ring of cut stones. Some have been lost.
fn inlay(m: &mut Mason, (from, to): (f32, f32), n: usize, y: f32, color: Vec3, lost: f32) {
    for i in 0..n {
        let [a, b] = [i, i + 1].map(|k| TAU * k as f32 / n as f32);
        let color = m.tint(color, 0.07);
        if m.random(0., 1.) < lost {
            continue;
        }
        let gap = 0.006 / to;
        let ring = [
            at(from, a + gap),
            at(to, a + gap),
            at(to, b - gap),
            at(from, b - gap),
        ];
        let ring = if from < 0.01 { &ring[1..] } else { &ring[..] };
        let mut shape = ring.to_vec();
        if from < 0.01 {
            shape.push(Vec2::ZERO);
        }
        flat(m, &shape, y, color, 0.);
    }
}
/// A bat with spread wings from above, three metres from its middle to the tip of a wing.
fn bat(mut draw: impl FnMut(&[Vec2])) {
    for side in [-1., 1.] {
        let wrist = vec2(1.15, -1.05);
        let edge = [
            vec2(3.05, -0.50),
            vec2(2.45, 0.02),
            vec2(2.25, 0.72),
            vec2(1.62, 0.32),
            vec2(1.20, 1.05),
            vec2(0.75, 0.55),
            vec2(0.22, -0.35),
        ];
        let turn = |p: Vec2| vec2(p.x * side, p.y);
        for w in edge.windows(2) {
            draw(&[turn(wrist), turn(w[0]), turn(w[1])]);
        }
        draw(
            &[
                vec2(0., -0.45),
                vec2(0.22, -0.35),
                vec2(0.75, 0.55),
                vec2(0., 1.75),
            ]
            .map(turn),
        );
        // An ear.
        draw(
            &[
                vec2(0., -0.45),
                vec2(0., -0.72),
                vec2(0.30, -1.10),
                vec2(0.24, -0.35),
            ]
            .map(turn),
        );
    }
}
/// The floor in the middle of the hall, nine metres across.
pub(super) fn medallion(m: &mut Mason) {
    let (pale, night, blood) = (tone(PALE) * 0.72, tone(NIGHT) * 0.92, tone(BLOOD));
    // He is dark: the field is light enough that his legs stand off from it.
    let field = tone(0x666a84);
    // Mortar below all of it, so that no floor shows between the rings or where a stone is lost.
    let bed: Vec<Vec2> = (0..40).map(|i| at(4.53, TAU * i as f32 / 40.)).collect();
    flat(m, &bed, 0.030, tone(NIGHT) * 0.62, 0.);
    inlay(m, (4.18, 4.55), 40, 0.034, night, 0.);
    inlay(m, (3.45, 4.17), 32, 0.034, pale, 0.02);
    inlay(m, (3.22, 3.44), 32, 0.034, blood, 0.05);
    inlay(m, (1.65, 3.21), 32, 0.034, field, 0.);
    inlay(m, (0., 1.64), 16, 0.034, field, 0.);
    // Rays in the pale ring, long at the four sides.
    for i in 0..16 {
        let a = TAU * i as f32 / 16.;
        let (reach, wide) = if i % 4 == 0 {
            (4.50, 0.13)
        } else {
            (4.05, 0.085)
        };
        let shape = [at(3.50, a - wide), at(reach, a), at(3.50, a + wide)];
        let color = m.tint(if i % 2 == 0 { blood } else { night }, 0.06);
        flat(m, &shape, 0.039, color, 0.);
    }
    // Dark stone, worn unevenly by feet: seen from near, and quiet from far.
    bat(|shape| {
        let color = m.tint(tone(0x474a61), 0.13);
        flat(m, shape, 0.039, color, 0.);
    });
}
/// Two metres of carpet along z, dark red between pale borders and worn along its middle.
pub(super) fn runner(m: &mut Mason) {
    let strip = |a: f32, b: f32| rectangle(vec2(a, -1.), vec2(b, 1.));
    let red = tone(BLOOD);
    flat(m, &strip(-1.12, 1.12), 0.020, tone(NIGHT) * 0.8, 0.);
    flat(m, &strip(-1.06, 1.06), 0.024, tone(BONE) * 0.80, 0.);
    flat(m, &strip(-0.88, 0.88), 0.028, red, 0.);
    for side in [-1f32, 1.] {
        let (a, b) = (side * 0.76, side * 0.70);
        flat(m, &strip(a.min(b), a.max(b)), 0.032, tone(GILT) * 0.72, 0.);
    }
    for i in 0..4 {
        let z = -0.75 + 0.5 * i as f32;
        let wide = m.random(0.28, 0.46);
        let x = m.random(-0.12, 0.12);
        let worn = [
            vec2(x - wide, z),
            vec2(x - wide * 0.5, z - 0.25),
            vec2(x + wide * 0.6, z - 0.25),
            vec2(x + wide, z),
            vec2(x + wide * 0.5, z + 0.25),
            vec2(x - wide * 0.6, z + 0.25),
        ];
        let color = m.tint(red * 1.18, 0.05);
        flat(m, &worn, 0.032, color, 0.);
    }
}
/// What the moon throws through a tall window: it begins at z 0 and reaches back, `slant` to the side.
pub(super) fn moonlight(m: &mut Mason, slant: f32) {
    let place = |x: f32, d: f32| vec2(x + slant * d, -d);
    let cold = tone(0x7f92c4);
    let halo = [
        place(-0.78, 0.1),
        place(0.78, 0.1),
        place(0.78, 4.3),
        place(0., 5.5),
        place(-0.78, 4.3),
    ];
    flat(m, &halo, 0.012, tone(0x5a6284), 0.02);
    for side in [-1f32, 1.] {
        for row in 0..5 {
            let (a, b) = (0.35 + 0.78 * row as f32, 1.07 + 0.78 * row as f32);
            let (x, y) = (side * 0.045, side * 0.60);
            let glow = 0.13 - 0.016 * row as f32;
            let pane = [place(x, a), place(y, a), place(y, b), place(x, b)];
            flat(m, &pane, 0.016, cold, glow);
        }
        let tip = [
            place(side * 0.045, 4.25),
            place(side * 0.60, 4.25),
            place(side * 0.045, 5.15),
        ];
        flat(m, &tip, 0.016, cold, 0.05);
    }
}
/// Stout, on a square foot, with a capital that spreads.
pub(super) fn greatpillar(m: &mut Mason) {
    let stone = tone(PALE);
    let square = |r: f32| rectangle(Vec2::splat(-r), Vec2::splat(r));
    m.drumstone(&square(0.62), (0., 0.20), stone * 0.78, 0.04);
    let foot = [(0.60, 0.20), (0.61, 0.30), (0.52, 0.40), (0.46, 0.46)];
    pot(m, Vec3::ZERO, 12, &foot, stone * 0.92);
    // Eight shafts bound together.
    for i in 0..8 {
        let p = at(0.36, TAU * (i as f32 + 0.5) / 8.);
        let mut low = 0.44;
        for k in 0..3 {
            let high = low + 0.62;
            let color = m.tint(stone * (0.72 + 0.05 * k as f32), 0.05);
            let ring = (0..6).map(|j| p + at(0.15, TAU * j as f32 / 6.));
            let ring: Vec<Vec2> = ring.collect();
            m.column(&ring, (low, high - 0.012), color, 0.);
            low = high;
        }
    }
    m.column(&eight(0.36), (0.4, 2.35), tone(NIGHT), 0.);
    pot(
        m,
        Vec3::Y * 1.32,
        12,
        &[(0.50, 0.), (0.55, 0.05), (0.50, 0.12)],
        stone * 0.95,
    );
    let head = [(0.48, 2.28), (0.52, 2.36), (0.50, 2.42), (0.64, 2.66)];
    pot(m, Vec3::ZERO, 12, &head, stone);
    m.drumstone(&square(0.68), (2.66, 2.88), stone * 1.1, 0.05);
}
fn eight(r: f32) -> Vec<Vec2> {
    (0..8).map(|i| at(r, TAU * (i as f32 + 0.5) / 8.)).collect()
}
pub(super) fn candle(m: &mut Mason, foot: Vec3, tall: f32) {
    let wax = tone(LINEN) * 1.1;
    m.block(
        foot - vec3(0.04, 0., 0.04),
        foot + vec3(0.04, tall, 0.04),
        wax,
    );
    let low = ring(foot + Vec3::Y * (tall + 0.01), 0.045, 5);
    let tip = foot + Vec3::Y * (tall + 0.17);
    spike(m, &low, tip, tone(FIRE), 0.75);
}
/// A small ball with six sides.
fn bead(m: &mut Mason, at: Vec3, r: f32, color: Vec3) {
    let wide = ring(at, r, 6);
    for (y, by) in [(-0.9, 0.2), (1., 0.3)] {
        let tip = ring(at + Vec3::Y * y * r, by * r, 6);
        for k in 0..6 {
            let n = (k + 1) % 6;
            m.face(&[wide[k], wide[n], tip[n], tip[k]], at, color, 0.);
        }
    }
}
/// Seven candles on black iron, as tall as a man.
pub(super) fn candelabra(m: &mut Mason) {
    let iron = tone(IRON) * 1.15;
    for i in 0..3 {
        let d = at(0.34, TAU * i as f32 / 3. + 0.5);
        leg(
            m,
            vec3(d.x, 0., d.y),
            vec3(0., 0.42, 0.),
            (0.07, 0.06),
            iron,
        );
    }
    drum(m, Vec3::Y * 0.3, (0.045, 0.035, 1.35), iron, 6);
    bead(m, Vec3::Y * 0.95, 0.09, tone(GILT));
    for i in 0..7 {
        let x = (i as f32 - 3.) * 0.19;
        let y = 1.42 + 0.055 * (3. - (i as f32 - 3.).abs());
        if i != 3 {
            beam(m, vec3(0., 1.18, 0.), vec3(x, y, 0.), 0.035, IRON);
        }
        drum(
            m,
            vec3(x, y, 0.) + Vec3::Y * if i == 3 { 0.08 } else { 0. },
            (0.03, 0.07, 0.04),
            tone(GILT),
            6,
        );
        let tall = m.random(0.14, 0.24);
        candle(m, vec3(x, y + if i == 3 { 0.12 } else { 0.04 }, 0.), tall);
    }
}
/// A bowl of fire on a stone post.
pub(super) fn brazier(m: &mut Mason) {
    let stone = tone(PALE);
    let square = |r: f32| rectangle(Vec2::splat(-r), Vec2::splat(r));
    m.drumstone(&square(0.40), (-0.1, 0.24), stone * 0.8, 0.05);
    m.drumstone(&square(0.28), (0.24, 1.08), stone * 0.9, 0.05);
    m.drumstone(&square(0.36), (1.08, 1.24), stone * 1.05, 0.04);
    let bowl = [(0.16, 1.24), (0.38, 1.40), (0.46, 1.62), (0.40, 1.62)];
    pot(m, Vec3::ZERO, 10, &bowl, tone(IRON) * 1.2);
    for i in 0..6 {
        let d = at(if i == 0 { 0. } else { 0.21 }, TAU * i as f32 / 5.);
        let high = if i == 0 { 0.72 } else { m.random(0.3, 0.52) };
        let low = ring(vec3(d.x, 1.58, d.y), 0.15, 6);
        let tip = ring(vec3(d.x * 0.6, 1.62 + high, d.y * 0.6), 0.01, 6);
        let color = if i == 0 { 0xffc764 } else { 0xf08a35 };
        m.solid(&low, &tip, tone(color), 0.75);
    }
}
/// His seat on two steps, its back a pair of folded wings. It stands at a wall.
pub(super) fn throne(m: &mut Mason) {
    let (stone, night, blood) = (tone(PALE), tone(0x34343f), tone(BLOOD) * 1.25);
    m.drumstone(
        &rectangle(vec2(-1.75, 0.02), vec2(1.75, 2.2)),
        (0., 0.17),
        stone * 0.80,
        0.05,
    );
    m.drumstone(
        &rectangle(vec2(-1.35, 0.02), vec2(1.35, 1.75)),
        (0.17, 0.34),
        stone * 0.94,
        0.05,
    );
    m.block(
        vec3(-0.44, 0.33, 0.35),
        vec3(0.44, 0.350, 1.76),
        tone(BLOOD),
    );
    // Wings of iron on both sides of the back.
    for side in [-1f32, 1.] {
        let turn = |p: (f32, f32)| vec2(p.0 * side, p.1);
        let parts = [
            [(0.50, 0.9), (1.62, 1.35), (1.42, 2.95)],
            [(0.50, 0.9), (1.42, 2.95), (0.98, 2.35)],
            [(0.50, 0.9), (0.98, 2.35), (0.62, 2.85)],
            [(0.50, 0.9), (0.62, 2.85), (0.44, 2.3)],
            [(0.50, 0.5), (1.18, 0.95), (1.62, 1.35)],
        ];
        for part in parts {
            let color = m.tint(night * 1.15, 0.08);
            m.panel(&part.map(turn), (0.14, 0.26), color, 0.);
        }
        for end in [(1.42, 2.95), (0.62, 2.85), (1.62, 1.35)] {
            let (a, b) = (turn((0.50, 0.9)), turn(end));
            beam(m, a.extend(0.28), b.extend(0.28), 0.07, 0x8a6d3e);
        }
        // Arms end in paws.
        let x = side * 0.60;
        m.block(vec3(x - 0.11, 0.34, 0.3), vec3(x + 0.11, 1.12, 1.18), night);
        m.block(
            vec3(x - 0.14, 1.12, 0.3),
            vec3(x + 0.14, 1.24, 1.28),
            tone(GILT) * 0.9,
        );
    }
    let back = [
        vec2(-0.52, 0.4),
        vec2(0.52, 0.4),
        vec2(0.52, 2.35),
        vec2(0., 2.93),
        vec2(-0.52, 2.35),
    ];
    m.panel(&back, (0.12, 0.36), night, 0.);
    let cloth = [
        vec2(-0.38, 0.9),
        vec2(0.38, 0.9),
        vec2(0.38, 2.22),
        vec2(0., 2.68),
        vec2(-0.38, 2.22),
    ];
    m.panel(&cloth, (0.3, 0.43), blood, 0.);
    m.block(vec3(-0.5, 0.34, 0.3), vec3(0.5, 0.80, 1.12), night);
    m.block(vec3(-0.46, 0.78, 0.36), vec3(0.46, 0.92, 1.10), blood);
}
/// Black in the light of a tall window: shoulders, a high collar, a head.
pub(super) fn master(m: &mut Mason) {
    let black = tone(0x15151d);
    let mut part = |shape: &[(f32, f32)]| {
        let shape: Vec<Vec2> = shape.iter().map(|p| vec2(p.0, p.1)).collect();
        m.panel(&shape, (0.05, 0.12), black, 0.);
    };
    part(&[
        (-0.46, 0.5),
        (0.46, 0.5),
        (0.40, 1.45),
        (0.20, 1.72),
        (-0.20, 1.72),
        (-0.40, 1.45),
    ]);
    part(&[(-0.22, 1.60), (0., 1.62), (-0.17, 1.80), (-0.36, 2.02)]);
    part(&[(0.22, 1.60), (0., 1.62), (0.17, 1.80), (0.36, 2.02)]);
    part(&[
        (-0.10, 1.68),
        (0.10, 1.68),
        (0.14, 1.92),
        (0.08, 2.10),
        (-0.08, 2.10),
        (-0.14, 1.92),
    ]);
}
/// Stone round a gate three metres wide, with a bat over it. Its back is at z 0.
pub(super) fn gateway(m: &mut Mason) {
    let stone = tone(PALE);
    for side in [-1f32, 1.] {
        for (x, deep, wide, high) in [(1.72, 0.42, 0.17, 3.02), (2.10, 0.62, 0.22, 3.35)] {
            let x = side * x;
            let mut y = -0.1;
            while y < high - 0.05 {
                let to = (y + m.random(0.5, 0.72)).min(high);
                let to = if high - to < 0.25 { high } else { to };
                let color = m.tint(stone, 0.07);
                let block = rectangle(vec2(x - wide, 0.), vec2(x + wide, deep));
                m.drumstone(&block, (y, to - 0.01), color, 0.04);
                y = to;
            }
        }
        turned(
            m,
            Affine3A::from_translation(vec3(side * 2.10, 3.3, 0.34)),
            |m| {
                let square = |r: f32, y: f32| {
                    rectangle(Vec2::splat(-r), Vec2::splat(r))
                        .iter()
                        .map(|p| vec3(p.x, y, p.y))
                        .collect::<Vec<_>>()
                };
                m.solid(&square(0.34, 0.), &square(0.34, 0.16), stone * 1.1, 0.);
                m.solid(&square(0.22, 0.16), &square(0.03, 1.5), stone, 0.);
            },
        );
    }
    let beam = rectangle(vec2(-1.9, 3.02), vec2(1.9, 3.34));
    m.boss(&beam, (0., 0.48), stone * 1.02, 0.05);
    m.boss(
        &rectangle(vec2(-1.75, 3.34), vec2(1.75, 3.46)),
        (0., 0.58),
        stone * 1.14,
        0.03,
    );
    bat(|shape| {
        let shape: Vec<Vec2> = shape
            .iter()
            .map(|p| vec2(p.x, -p.y) * 0.46 + Vec2::Y * 3.12)
            .collect();
        m.panel(&shape, (0.4, 0.66), tone(0x34343f), 0.);
    });
}
/// Two tall leaves of iron that stand open under an arch, over a drive of four metres.
pub(super) fn wicket(m: &mut Mason) {
    let iron = tone(IRON);
    for side in [-1f32, 1.] {
        // One leaf hangs lower than the other.
        let lean = if side > 0. { 0.05 } else { 0. };
        let place = Affine3A::from_translation(vec3(side * 1.78, 0., 0.))
            * Affine3A::from_rotation_y(side * 1.92)
            * Affine3A::from_rotation_z(-lean);
        turned(m, place, |m| {
            for i in 0..8 {
                let x = -side * 0.23 * i as f32;
                let high = 1.7 + 0.09 * i as f32;
                m.block(
                    vec3(x - 0.028, 0.12, -0.028),
                    vec3(x + 0.028, high, 0.028),
                    iron,
                );
                let low = [(-0.06, 0.), (0., -0.05), (0.06, 0.), (0., 0.05)]
                    .map(|(u, v)| vec3(x + u, high, v));
                m.solid(
                    &low,
                    &low.map(|p| vec3(x, high + 0.22, p.z * 0.1)),
                    iron,
                    0.,
                );
            }
            for y in [0.25, 1.35] {
                let (a, b) = (0f32.min(-side * 1.62), 0f32.max(-side * 1.62));
                m.block(vec3(a, y, -0.035), vec3(b, y + 0.07, 0.035), iron);
            }
        });
    }
    let arch = |t: f32, by: f32| {
        let a = PI * (1. - t);
        vec3(1.95 * a.cos(), 2.1 + (1.25 + by) * a.sin(), 0.)
    };
    for i in 0..10 {
        let (t, next) = (i as f32 / 10., (i + 1) as f32 / 10.);
        beam(m, arch(t, 0.), arch(next, 0.), 0.07, IRON);
        beam(m, arch(t, 0.34), arch(next, 0.34), 0.05, IRON);
        beam(m, arch(t, 0.), arch(next, 0.34), 0.035, IRON);
    }
    bat(|shape| {
        let shape: Vec<Vec2> = shape
            .iter()
            .map(|p| vec2(p.x, -p.y) * 0.34 + Vec2::Y * 3.75)
            .collect();
        m.panel(&shape, (-0.05, 0.05), iron * 1.1, 0.);
    });
}
/// A dry basin with leaves in it, and a hooded figure whose wings are half open.
pub(super) fn fountain(m: &mut Mason) {
    let stone = tone(PALE);
    m.column(&eight(2.0), (-0.1, 0.16), tone(0x37353a), 0.);
    for i in 0..8 {
        let [a, b] = [i, i + 1].map(|k| TAU * (k as f32 + 0.5) / 8.);
        let (a, b) = (a + 0.008, b - 0.008);
        let color = m.tint(stone, 0.07);
        let block = [at(1.78, a), at(2.15, a), at(2.15, b), at(1.78, b)];
        m.drumstone(&block, (-0.1, 0.52), color * 0.86, 0.05);
        let lid = [at(1.72, a), at(2.24, a), at(2.24, b), at(1.72, b)];
        m.drumstone(&lid, (0.52, 0.66), color * 1.06, 0.05);
    }
    for _ in 0..14 {
        let (r, a) = (m.random(0.8, 1.6), m.random(0., TAU));
        let p = at(r, a);
        let turn = at(0.12, m.random(0., TAU));
        let leaf = [
            p + turn,
            p + turn.perp() * 0.6,
            p - turn,
            p - turn.perp() * 0.6,
        ];
        let color = m.tint(tone(0x7a4a2c), 0.2);
        flat(m, &leaf, 0.18, color, 0.);
    }
    m.drumstone(&eight(0.78), (0.1, 0.62), stone * 0.82, 0.06);
    m.drumstone(&eight(0.58), (0.62, 1.42), stone * 0.92, 0.06);
    m.drumstone(&eight(0.74), (1.42, 1.60), stone * 1.05, 0.05);
    let robe = [
        (0.52, 1.60),
        (0.50, 1.85),
        (0.36, 2.55),
        (0.30, 3.05),
        (0.34, 3.30),
        (0.14, 3.46),
    ];
    lathe(m, Vec3::ZERO, 10, &robe, 0.02, &|_, k| {
        stone * if k % 2 == 0 { 0.98 } else { 0.78 }
    });
    ball(m, vec3(0., 3.62, 0.07), 0.24, &|_, _, _| stone * 0.98);
    m.solid(
        &ring(vec3(0., 3.62, -0.04), 0.29, 8),
        &ring(vec3(0., 4.02, -0.10), 0.05, 8),
        stone * 0.86,
        0.,
    );
    for side in [-1f32, 1.] {
        let place = Affine3A::from_rotation_translation(
            Quat::from_rotation_y(side * 0.16),
            vec3(side * 0.18, 0., -0.2),
        );
        turned(m, place, |m| {
            let parts = [
                [(0., 2.9), (0.95, 4.45), (0.45, 3.25)],
                [(0.45, 3.25), (0.95, 4.45), (0.75, 2.45)],
                [(0.75, 2.45), (0.95, 4.45), (1.20, 2.95)],
                [(1.20, 2.95), (0.95, 4.45), (1.60, 2.35)],
                [(1.60, 2.35), (0.95, 4.45), (1.80, 3.05)],
                [(1.80, 3.05), (0.95, 4.45), (2.25, 3.10)],
                [(0., 2.9), (0.45, 3.25), (0., 2.0)],
                [(0., 2.0), (0.45, 3.25), (0.75, 2.45)],
            ];
            for part in parts {
                let color = m.tint(stone * 0.9, 0.07);
                m.panel(
                    &part.map(|(x, y)| vec2(x * side, y)),
                    (-0.07, 0.07),
                    color,
                    0.,
                );
            }
        });
    }
}
/// A piece of wood with so many sides. Its ends are in others or too thin to see.
fn limb(m: &mut Mason, foot: Vec3, head: Vec3, (a, b): (f32, f32), color: Vec3, sides: usize) {
    let part = |i: usize| TAU * (i as f32 + 0.5) / sides as f32;
    let ring = |p: Vec3, wide: f32| -> Vec<Vec3> {
        let r = wide / 2. * if sides == 4 { SQRT_2 } else { 1.3 };
        (0..sides)
            .map(|i| p + vec3(part(i).cos() * r, 0., part(i).sin() * r))
            .collect()
    };
    sleeve(m, &ring(foot, a), &ring(head, b), color);
}
/// A tree of the old avenue, long dead.
pub(super) fn deadtree(m: &mut Mason) {
    let bark = tone(0x4a434a);
    let mut foot = vec3(0., -0.2, 0.);
    let mut wide = 0.40;
    for i in 0..5 {
        let head = vec3(
            0.16 * (i as f32 * 1.9).sin(),
            0.75 + 0.85 * i as f32,
            0.14 * (i as f32 * 2.7).cos() - 0.14,
        );
        let next = wide * 0.76;
        let color = m.tint(bark, 0.07);
        limb(m, foot, head, (wide, next), color, 4);
        if i > 0 {
            for k in 0..2 {
                let a = i as f32 * 2.1 + k as f32 * PI + 0.4;
                let long = 1.55 - 0.22 * i as f32;
                let d = at(long, a);
                let elbow = head + vec3(d.x * 0.6, 0.32, d.y * 0.6);
                let tip = head + vec3(d.x, 1.05, d.y);
                limb(m, head, elbow, (next * 0.6, next * 0.42), bark, 4);
                limb(m, elbow, tip, (next * 0.42, 0.02), bark * 1.1, 4);
                let twig = at(long * 0.5, a + 0.9);
                limb(
                    m,
                    elbow,
                    elbow + vec3(twig.x, 0.35, twig.y),
                    (next * 0.32, 0.015),
                    bark * 1.1,
                    4,
                );
            }
        }
        (foot, wide) = (head, next);
    }
    for i in 0..4 {
        let d = at(0.55, FRAC_PI_2 * i as f32 + 0.5);
        limb(
            m,
            vec3(d.x, -0.1, d.y),
            vec3(0., 0.4, 0.),
            (0.10, 0.22),
            bark * 0.9,
            4,
        );
    }
}
/// What is left of a rose bed: thorns, and a few blooms that will not die.
pub(super) fn briar(m: &mut Mason) {
    let wood = tone(0x4d4048);
    for i in 0..9 {
        let a = TAU * i as f32 / 9. + m.random(-0.3, 0.3);
        let long = m.random(0.45, 0.85);
        let (d, high) = (at(long, a), m.random(0.35, 0.8));
        let elbow = vec3(d.x * 0.5, high, d.y * 0.5);
        let tip = vec3(d.x, high * m.random(0.5, 1.0), d.y);
        limb(
            m,
            vec3(d.x * 0.1, -0.05, d.y * 0.1),
            elbow,
            (0.065, 0.045),
            wood,
            3,
        );
        limb(m, elbow, tip, (0.045, 0.015), wood * 1.15, 3);
        if i % 3 == 0 {
            let bloom = elbow + Vec3::Y * 0.05;
            bead(m, bloom, 0.10, tone(0x7d1f2c));
        }
    }
}
