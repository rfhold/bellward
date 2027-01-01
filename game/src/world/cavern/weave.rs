//! Silk on the walls round the queen: torn curtains between ribs that are tied to the floor, like her
//! funnel, ropes with sheets across the ways, and what she caught.
use super::{
    super::super::draw::*,
    PLAIN, STONE,
    crag::{Crag, LAIR, at_lair},
    rock::{Block, ROCK, tile},
    silk::{SILK, stone},
};
use crate::terrain::cave::{self, FLOOR, Look};
use glam::{Vec2, Vec3, vec2, vec3};
use std::f32::consts::TAU;

/// How thick her silk hangs along her ways: a place, metres round it, and the share there.
const WOVEN: &[(Vec2, f32, f32)] = &[
    // From the first skin on it gets denser with each one.
    (vec2(-272., -153.), 6.5, 0.36),
    (vec2(-280.5, -163.), 8., 0.62),
    (vec2(-285., -174.), 9., 0.95),
    (vec2(-279., -181.), 7., 0.90),
    (vec2(-271., -190.), 6., 0.55),
    // None at the well.
    (vec2(-279., -207.), 8., 0.80),
    (vec2(-292., -207.), 9., 1.),
    // From the Larder and from the cold.
    (vec2(-346., -175.), 7., 0.85),
    (vec2(-353., -168.), 8., 1.),
    (vec2(-363., -158.), 10., 0.75),
    (vec2(-317., -221.), 8., 0.90),
    (vec2(-313., -231.), 7., 0.80),
    (vec2(-306., -243.), 7., 0.40),
];
/// How much silk there is here, from 0 to 1.
pub(super) fn silky(p: Vec2) -> f32 {
    let hall = 1. - (p.distance(LAIR[0]) - 5.) / 30.;
    let along = WOVEN.iter().map(|&(at, far, most)| {
        let t = (1.35 - p.distance(at) / far).clamp(0., 1.);
        most * t
    });
    along.fold(hall.clamp(0., 1.) * 0.95, f32::max)
}
/// Silk in the colors of its place: dusty, or frozen.
fn thread(p: Vec2) -> Vec3 {
    let cold: f32 = cave::looks(p)
        .filter(|(look, _)| *look == Look::Ice)
        .map(|(_, share)| share)
        .sum();
    SILK.lerp(vec3(0.42, 0.60, 0.74), cold * 0.8)
}
/// The wall nearest to a place, the point on its edge, and metres to its top.
fn wall(p: Vec2, eye: Vec2) -> (&'static Block, Vec2, f32) {
    let far = |b: &Block| crate::terrain::to_segment(p, b.a, b.b).0;
    let near = |x: &&Block, y: &&Block| far(x).total_cmp(&far(y));
    let wall = ROCK.blocks.iter().min_by(near).unwrap();
    let t = crate::terrain::to_segment(p, wall.a, wall.b).1;
    let high = wall.rise(&wall.crag, eye);
    (wall, wall.a.lerp(wall.b, t), high)
}

/// Ropes from rock to rock: both ends, how thick, and how far the sheets hang down at the walls.
const ROPES: &[(Vec2, Vec2, f32, f32)] = &[
    // The first thread, then more with each skin.
    (vec2(-273., -155.5), vec2(-267.5, -162.5), 0.05, 0.6),
    (vec2(-286., -162.5), vec2(-282., -170.), 0.08, 1.1),
    (vec2(-287.5, -177.), vec2(-280.5, -174.), 0.11, 1.5),
    (vec2(-281.3, -183.), vec2(-277.7, -178.), 0.10, 1.4),
    (vec2(-276.5, -188.), vec2(-266., -186.5), 0.09, 1.2),
    // The way through the gate.
    (vec2(-273.5, -201.5), vec2(-279.5, -211.5), 0.10, 1.3),
    (vec2(-284., -204.5), vec2(-283., -213.), 0.09, 1.2),
    (vec2(-298.5, -209.5), vec2(-296., -200.5), 0.12, 1.6),
    // Beside the funnel.
    (vec2(-320., -215.), vec2(-329., -211.), 0.12, 1.7),
    (vec2(-346., -199.), vec2(-342., -188.), 0.11, 1.6),
    // From the Larder.
    (vec2(-345.5, -180.), vec2(-341., -172.), 0.10, 1.3),
    (vec2(-352.5, -173.), vec2(-349., -166.), 0.12, 1.6),
    // From the cold crack.
    (vec2(-322., -222.), vec2(-312., -219.5), 0.11, 1.5),
    (vec2(-318., -231.), vec2(-310., -229.), 0.09, 1.3),
];
/// What hangs wrapped at the walls: where, and how tall.
const CAUGHT: &[(Vec2, f32)] = &[
    // The narrows: she keeps it on both sides.
    (vec2(-287.6, -173.2), 2.1),
    (vec2(-287.9, -174.4), 1.6),
    (vec2(-287.4, -176.4), 2.3),
    (vec2(-286.2, -179.4), 1.9),
    (vec2(-284.8, -180.2), 2.2),
    (vec2(-281.4, -172.6), 1.7),
    (vec2(-281., -174.), 2.2),
    (vec2(-279.6, -175.8), 1.5),
    (vec2(-281.2, -182.6), 2.1),
    (vec2(-279.4, -183.8), 1.5),
    (vec2(-276.6, -179.2), 2.),
    // One where the silk gets thick, and two at the gate.
    (vec2(-285.6, -163.2), 1.7),
    (vec2(-284.5, -204.6), 1.9),
    (vec2(-285.6, -204.8), 1.4),
    // The way from the Larder.
    (vec2(-349.2, -174.2), 2.2),
    (vec2(-350.4, -173.4), 1.7),
    (vec2(-347.8, -166.8), 2.),
    (vec2(-355.8, -169.8), 2.3),
    (vec2(-356.8, -168.4), 1.6),
    (vec2(-350.6, -163.6), 1.8),
    (vec2(-366., -168.), 2.1),
    (vec2(-370.4, -161.), 1.8),
    (vec2(-358., -149.), 2.),
    // From the cold crack.
    (vec2(-319.8, -222.4), 2.),
    (vec2(-312.6, -224.4), 1.7),
    (vec2(-317.2, -230.8), 2.1),
];
/// Eggs that lie along her ways: where, and how large.
const EGGS: &[(Vec2, f32)] = &[
    (vec2(-287.2, -178.2), 1.),
    (vec2(-278.4, -177.6), 0.7),
    (vec2(-348.6, -173.), 0.9),
    (vec2(-313.2, -222.6), 0.9),
    (vec2(-316.6, -228.6), 0.6),
];

/// One upright line of a curtain, from behind the edge of the rock down to its foot.
struct Fold {
    line: [Vec3; 4],
    much: f32,
    /// It is tied to the floor here.
    tied: bool,
    out: Vec2,
    key: usize,
}

impl Frame {
    /// Old silk that lies over the rock and hangs down before it. Between its ribs it is torn in bows.
    pub(super) fn curtain(&mut self, b: &Block, c: &Crag, eye: Vec2) {
        let much = |p: Vec2| {
            // It hangs in pieces, with bare rock between them and round what she caught.
            let own =
                0.5 + 0.5 * ((p.x * 0.97 + p.y * 0.31).sin() * (p.y * 0.83 - p.x * 0.2).cos());
            let body = CAUGHT.iter().map(|c| c.0.distance(p)).fold(9., f32::min);
            let open = ((body - 0.5) / 1.4).clamp(0.25, 1.);
            // None at all where she does not come.
            let near = (silky(p) * 6.).min(1.);
            ((silky(p) * 0.95 + own * 1.15 - 0.98) * 1.7).clamp(0., 1.) * open * near
        };
        let share = [much(b.a), much(b.b)];
        if share[0] + share[1] < 0.16 || at_lair((b.a + b.b) / 2.) < 3. {
            return;
        }
        let high = b.rise(c, eye);
        let tops = b.next.map(|n| {
            let other = &ROCK.blocks[n];
            let h = other.rise(&other.crag, eye);
            (h + high) / 2.
        });
        // Before the eye the rock is low and the silk stays close to it.
        let open = ((0.45 - b.into.dot(eye)) / 0.7).clamp(0.12, 1.);
        let n = ((b.a.distance(b.b) / 1.35).round() as usize).max(1) * 2;
        let folds: Vec<Fold> = (0..=n)
            .map(|i| {
                let own = 0.62 * (rand(b.key + i * 7 + 3) - 0.5);
                let own = if i == 0 || i == n { 0. } else { own };
                let t = (i as f32 + own) / n as f32;
                let edge = if i == n { b.b } else { b.a.lerp(b.b, t) };
                let into = b.ends[0].lerp(b.ends[1], t).normalize_or(b.into);
                let deep = (b.deep[0] + (b.deep[1] - b.deep[0]) * t).max(0.2);
                let much = share[0] + (share[1] - share[0]) * t;
                let k = super::seed(edge * 2.) * 3 + 77;
                let rib = i % 2 == 0;
                let top = tops[0] + (tops[1] - tops[0]) * t + if rib { 0.20 } else { 0.10 };
                let tied = rib && much * (0.7 + 0.6 * rand(k + 2)) > 0.42;
                let mut far = (0.32 + 0.95 * much * (0.7 + 0.6 * rand(k + 1))) * open;
                let foot = if tied {
                    0.03
                } else if rib {
                    top * (1. - 1.2 * much).max(0.25)
                } else {
                    far *= 0.66;
                    top * (0.24 + 0.42 * rand(k + 3)) * (1.5 - much)
                };
                let foot = foot.min(top * 0.85);
                // It is pulled together to a few points, so the ribs lean to each other.
                let along = into.perp();
                let run = edge.dot(vec2(0.8, 0.6)) + 1.7 * (edge.y * 0.23).sin();
                let pull = along * (1.05 * (run * 1.15).sin() + 0.5 * (rand(k + 6) - 0.5)) * much;
                let line = [
                    pos(
                        edge + into * (2.2 * much * (0.45 + rand(k + 4))).min(deep),
                        FLOOR + top + 0.26,
                    ),
                    pos(edge + into * 0.30_f32.min(deep), FLOOR + top + 0.08),
                    pos(
                        edge - into * (0.24 + 0.20 * far) + pull * 0.34,
                        FLOOR + foot + (top - foot) * 0.46,
                    ),
                    pos(edge - into * (0.24 + far) + pull, FLOOR + foot),
                ];
                Fold {
                    line,
                    much,
                    tied,
                    out: -into,
                    key: k,
                }
            })
            .collect();
        let own = thread((b.a + b.b) / 2.);
        let tone = |f: &Fold, row: usize| {
            // Broad dusty lengths, not one tone for each fold.
            let p = f.line[1];
            let dust = 0.80 + 0.20 * (p.x * 1.3 + p.z * 0.9 + row as f32).sin();
            own * [0.30, 0.95, 0.74, 0.50][row] * dust * (0.55 + 0.45 * f.much)
        };
        for (i, w) in folds.windows(2).enumerate() {
            let [p, q] = w else { continue };
            // One side of each fold lies in shade.
            let side = 0.84 + 0.26 * rand(p.key + 31) - if i % 2 == 0 { 0. } else { 0.07 };
            for r in 0..3 {
                let torn = rand(p.key + i * 3 + r + 21) < 0.34 - 0.24 * p.much;
                if torn && r > 0 {
                    continue;
                }
                let c = [tone(p, r), tone(q, r), tone(q, r + 1), tone(p, r + 1)];
                let face = [p.line[r], q.line[r], q.line[r + 1], p.line[r + 1]];
                let way = pos(p.out, 0.8);
                self.plane(face, c.map(|c| c * side), way, STONE);
            }
        }
        for f in folds.iter().step_by(2) {
            // Some ribs lie under the sheet.
            if f.much < 0.12 || rand(f.key + 35) < 0.38 {
                continue;
            }
            let r = (0.016 + 0.05 * f.much) * (0.45 + 1.25 * rand(f.key + 33).powi(2));
            let end = f.line[3] + pos(f.out, 0.) * if f.tied { 0.45 } else { 0.02 };
            let line = [f.line[1], f.line[2], f.line[3], end];
            self.rope(&line, r, own * 1.12);
        }
        // Where it is tied it goes on over the floor and runs out.
        for i in (0..n).step_by(2) {
            let [a, m, b] = [0, 1, 2].map(|j| &folds[i + j]);
            if !(a.tied && b.tied) {
                continue;
            }
            let on = |p: Vec3| flat(p);
            let mid = on(a.line[3]).lerp(on(b.line[3]), 0.5) - m.out * 0.3;
            let row = [on(a.line[3]), mid, on(b.line[3])];
            let far = [
                a.out * 0.55,
                m.out * (0.5 + 0.7 * rand(m.key + 9)),
                b.out * 0.55,
            ];
            for j in 0..2 {
                let q = [row[j], row[j + 1], row[j + 1] + far[j + 1], row[j] + far[j]];
                let c = [own * 0.62, own * 0.62, stone(q[2]), stone(q[3])];
                self.plane(q.map(|p| pos(p, FLOOR + 0.011)), c, UP, STONE);
            }
        }
    }
    /// The ropes whose first end lies in this tile, with a torn sheet in each corner.
    pub(super) fn ropes(&mut self, id: (i32, i32), eye: Vec2) {
        const N: usize = 14;
        for (n, &(a, b, r, sheet)) in ROPES.iter().enumerate() {
            if tile(a) != id {
                continue;
            }
            // Each end lies on the top of the wall nearest to it.
            let end = |p: Vec2| {
                let (wall, at, high) = wall(p, eye);
                pos(at + wall.into * 0.5, FLOOR + high * 0.92)
            };
            let (from, to) = (end(a), end(b));
            let sag = 0.13 * from.distance(to);
            // It swings to one side too, or it looks like a pole from above.
            let bow = pos(flat(to - from).perp(), 0.) * 0.10 * if n % 2 == 0 { 1. } else { -1. };
            let line: Vec<Vec3> = (0..=N)
                .map(|i| {
                    let t = i as f32 / N as f32;
                    let hang = 4. * t * (1. - t);
                    let p = from.lerp(to, t) - UP * sag * hang + bow * hang;
                    p.with_y(p.y.max(FLOOR + 0.25))
                })
                .collect();
            let c = thread(a) * (0.92 + 0.2 * rand(n + 5));
            self.rope(&line, r, c);
            // The sheet is widest at the wall and spreads along it.
            let side = (to - from).cross(UP).normalize_or(Vec3::Z);
            let side = side * side.dot(pos(eye, 0.)).signum();
            let low = |i: usize| {
                let off = (2. * i as f32 / N as f32 - 1.).abs();
                let share = ((off - 0.22) / 0.78).max(0.);
                let torn = if i % 2 == 0 { 1.15 } else { 0.66 };
                let p = line[i] - UP * sheet * share * torn - side * 0.5 * share;
                p.with_y(p.y.max(FLOOR + 0.05))
            };
            for i in 0..N {
                let fold = if i % 2 == 0 { 0.94 } else { 0.68 };
                let q = [line[i], line[i + 1], low(i + 1), low(i)];
                let (up, down) = (c * fold, c * fold * 0.66);
                self.plane(q, [up, up, down, down], side + UP, STONE);
            }
        }
    }
    /// What hangs at the walls of this tile.
    pub(super) fn caught(&mut self, id: (i32, i32), eye: Vec2) {
        for (n, &(p, tall)) in CAUGHT.iter().enumerate() {
            if tile(p) != id {
                continue;
            }
            let (wall, at, high) = wall(p, eye);
            let k = n * 211 + 5;
            // It leans on the rock, and where that is low it lies on it.
            let tall = tall.min(high + 0.35);
            let r = 0.23 * tall.max(1.5) * (0.92 + 0.2 * rand(k));
            let lean = 0.16 + 0.55 * (1.6 - high).clamp(0., 1.);
            let foot = pos(at - wall.into * (r * 0.72 + 0.16), FLOOR - 0.04);
            let along = (wall.b - wall.a).normalize_or_zero();
            let tilt = along * 0.24 * (rand(k + 1) - 0.5);
            let axis = (pos(wall.into * lean + tilt, 1.)).normalize() * tall;
            self.wrapped(foot, axis, r, thread(p), k);
        }
        for (n, &(p, size)) in EGGS.iter().enumerate() {
            if tile(p) != id {
                continue;
            }
            let (wall, at, _) = wall(p, eye);
            for i in 0..6 {
                let k = n * 97 + i * 13;
                let along = (wall.b - wall.a).normalize_or_zero();
                let step = (i as f32 - 2.5) * 0.24 + 0.1 * rand(k);
                let r = size * (0.13 + 0.15 * rand(k + 1));
                let p = at + along * step - wall.into * (0.12 + 0.34 * rand(k + 2));
                self.egg_below(pos(p, FLOOR + r * 0.8), r, k);
            }
        }
    }
    /// A body in silk that is wound round it, never level.
    fn wrapped(&mut self, foot: Vec3, axis: Vec3, r: f32, c: Vec3, k: usize) {
        const ROWS: [(f32, f32); 10] = [
            (0., 0.62),
            (0.08, 0.86),
            (0.20, 1.04),
            (0.33, 0.96),
            (0.47, 1.05),
            (0.60, 0.86),
            (0.72, 0.80),
            (0.83, 0.62),
            (0.93, 0.44),
            (1., 0.10),
        ];
        const N: usize = 8;
        let up = axis.normalize();
        let x = up.cross(Vec3::Z).normalize_or(Vec3::X);
        let z = x.cross(up);
        let tilt = circle(rand(k + 3) * TAU) * 0.055 * axis.length();
        let at = |row: usize, i: usize| {
            let (t, wide) = ROWS[row];
            let d = circle((i % N) as f32 * TAU / N as f32 + 0.2);
            let lift = if row == 0 || row == 9 {
                0.
            } else {
                d.dot(tilt)
            };
            let bulge = 0.95 + 0.12 * rand(k + row * 11 + i % N + 40);
            foot + axis * t + (x * d.x + z * d.y) * r * wide * bulge + up * lift
        };
        for row in 0..9 {
            for i in 0..N {
                let q = [
                    at(row, i),
                    at(row, i + 1),
                    at(row + 1, i + 1),
                    at(row + 1, i),
                ];
                let middle = foot + axis * (ROWS[row].0 + ROWS[row + 1].0) / 2.;
                let out = (q[0] + q[2]) / 2. - middle;
                // Dark lines between the turns of the thread.
                let turn = if row % 2 == 0 { 0.70 } else { 1.02 };
                let c = c * 1.22 * turn * (0.84 + 0.30 * rand(k + row * 17 + i + 90));
                self.plane(q, [c * 0.86, c * 0.86, c, c], out, STONE);
            }
        }
    }
    /// An egg with a light inside.
    fn egg_below(&mut self, at: Vec3, r: f32, k: usize) {
        const N: usize = 6;
        let ring = |row: usize, i: usize| {
            let (y, wide) = [
                (-0.9, 0.4),
                (-0.3, 0.95),
                (0.4, 0.9),
                (1.05, 0.42),
                (1.25, 0.02),
            ][row];
            let d = circle(((i % N) as f32 + rand(k + 3)) * TAU / N as f32);
            at + pos(d * r * wide, r * y)
        };
        for row in 0..4 {
            for i in 0..N {
                let q = [
                    ring(row, i),
                    ring(row, i + 1),
                    ring(row + 1, i + 1),
                    ring(row + 1, i),
                ];
                let glow = [rgb(0xfac26c), rgb(0xf0a648), rgb(0xd47a2a), rgb(0x96461a)][row];
                let c = glow * (0.82 + 0.3 * rand(k + row * 7 + i));
                self.plane(q, [c; 4], (q[0] + q[2]) / 2. - at, PLAIN);
            }
        }
    }
}
