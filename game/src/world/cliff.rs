//! Rock walls. A wall stands on the rim that `terrain.rs` gives and leans back from it, in blocks
//! and broken ledges; turf, pines and boulders lie on top, and fallen stones at the foot.
use crate::{
    draw::*,
    sim::{Body, land::Damage, start::untouched},
    terrain::{TERRAIN, to_rim, within},
    world::{
        features::{Place, What},
        ground::{PALETTE, Sprig, noise, shadow_slope},
        wild::Sway,
    },
};
use glam::{Vec2, Vec3, vec2};
use std::sync::LazyLock;

/// Columns of a wall drawn and kept together.
const RUN: usize = 5;
/// How far back from the rim the turf on top begins.
const LEDGE: f32 = 2.9;
/// Where the mine goes into the rock.
const MINE: Vec2 = vec2(-124.5, -14.5);

/// The foot of a wall, a corner about every metre, with the way into the rock.
struct Wall {
    feet: Vec<(Vec2, Vec2)>,
}
static WALLS: LazyLock<Vec<Wall>> = LazyLock::new(|| {
    TERRAIN
        .cliffs
        .iter()
        .enumerate()
        .map(|(c, cliff)| {
            let rim = &cliff.rim;
            let n = rim.len();
            // Which side is the rock? The same all the way round.
            let (a, b) = (rim[n / 2], rim[(n / 2 + 1) % n]);
            let side = (b - a).normalize_or(Vec2::X).perp();
            let sign = if within(rim, a.lerp(b, 0.5) + side * 0.05) {
                1.
            } else {
                -1.
            };
            let long: f32 = (0..n).map(|i| rim[i].distance(rim[(i + 1) % n])).sum();
            let place = |along: f32| {
                let mut left = along.rem_euclid(long);
                for i in 0..n {
                    let (a, b) = (rim[i], rim[(i + 1) % n]);
                    let step = a.distance(b);
                    if left <= step {
                        return a.lerp(b, left / step.max(1e-4));
                    }
                    left -= step;
                }
                rim[0]
            };
            let mut feet = vec![];
            let mut at = 0.;
            let mut k = 0;
            while at < long - 0.8 {
                let way = (place(at + 1.3) - place(at - 1.3)).normalize_or(Vec2::X);
                feet.push((place(at), way.perp() * sign));
                at += 0.75 + 1.05 * rand(c * 977 + k * 31);
                k += 1;
            }
            Wall { feet }
        })
        .collect()
});

pub(crate) fn places() -> Vec<Place> {
    let mut out = vec![];
    let room = 16.;
    let seen = |p: Vec2| p.cmpge(TERRAIN.low - room).all() && p.cmple(TERRAIN.high + room).all();
    for (i, (cliff, wall)) in TERRAIN.cliffs.iter().zip(WALLS.iter()).enumerate() {
        for from in (0..wall.feet.len()).step_by(RUN) {
            let (p, into) = wall.feet[(from + RUN / 2) % wall.feet.len()];
            if seen(p) {
                out.push(Place {
                    what: What::Wall(i, from),
                    at: p + into * 1.2,
                    reach: 7.5,
                    tall: cliff.height + 1.,
                });
            }
        }
        let low = cliff.rim.iter().copied().reduce(Vec2::min).unwrap();
        let high = cliff.rim.iter().copied().reduce(Vec2::max).unwrap();
        let (from, to) = ((low / 4.).floor().as_ivec2(), (high / 4.).ceil().as_ivec2());
        for x in from.x..to.x {
            for z in from.y..to.y {
                let at = vec2(x as f32, z as f32) * 4.;
                if seen(at + 2.) && to_rim(&cliff.rim, at + 2.) > -1. {
                    out.push(Place {
                        what: What::Top(i, at),
                        at: at + 2.,
                        reach: 5.,
                        tall: cliff.height + 6.,
                    });
                }
            }
        }
        // The rock face at the mine.
        let near = wall
            .feet
            .iter()
            .min_by(|a, b| a.0.distance(MINE).total_cmp(&b.0.distance(MINE)))
            .unwrap();
        if near.0.distance(MINE) < 12. {
            out.push(Place {
                what: What::Adit(near.0, -near.1),
                at: near.0,
                reach: 4.,
                tall: 3.4,
            });
        }
    }
    out
}

/// Bands of darker, paler and browner stone run level through the whole wall.
fn rock_at(p: Vec3, warm: f32, i: usize) -> Vec3 {
    let base = rgb(0x605e63).lerp(rgb(0x75695d), 0.15 + 0.75 * warm);
    let layer = noise(vec2(p.y * 1.15 + 3., i as f32 * 0.09));
    base * (0.58 + 0.66 * layer)
}
/// Corners of one column from foot to top: a steep face, then a ledge, and so on.
fn column(cliff: usize, i: usize) -> Vec<Vec3> {
    let (wall, high) = (&WALLS[cliff], TERRAIN.cliffs[cliff].height);
    let n = wall.feet.len();
    let (p, into) = wall.feet[i % n];
    let i = i % n;
    let key = cliff * 7919 + i * 101;
    // Neighbours stand together in blocks, so the wall breaks at some corners and not at others.
    let block = |salt: usize, row: usize| {
        let wide = 1 + (cliff + salt + row) % 3;
        rand(cliff * 131 + (i + row * 2) / (wide + 1) * 57 + row * 701 + salt)
    };
    let along = into.perp();
    let mut out = vec![pos(p + into * (0.34 + 0.18 * rand(key)), -0.35)];
    let mut depth = 0.42 + 0.40 * block(0, 0);
    let mut y = 0.;
    let rows = (high / 1.75).round() as usize;
    for row in 0..rows {
        let step = high / rows as f32;
        let last = row + 1 == rows;
        let shift = along * 0.30 * (rand(key + row * 7) - 0.5);
        let top = if last {
            high - 0.42 + 0.16 * rand(key + 3)
        } else {
            (row + 1) as f32 * step + 0.95 * (block(5, row) - 0.5) + 0.22 * (rand(key + row) - 0.5)
        };
        y = top.max(y + 0.35);
        // A steep face, then a ledge that may be nothing but a crack.
        out.push(pos(
            p + into * (depth + 0.10 + 0.16 * rand(key + row * 3)) + shift,
            y,
        ));
        let ledge = (block(9, row) - 0.30).max(0.04) * 1.05;
        let room = LEDGE - 0.55 - depth;
        depth += ledge.min(room.max(0.06)) + 0.10;
        out.push(pos(p + into * depth + shift, y + 0.05 + 0.10 * ledge));
    }
    out
}

impl Frame {
    /// A piece of rock face with the light mat of stone.
    fn crag(&mut self, points: [Vec3; 3], c: Vec3) {
        for p in points {
            self.solid
                .push(Vertex::new(p, c.extend(1.), 152., 1., 0., 0.));
        }
    }
    pub(crate) fn cliff_wall(&mut self, cliff: usize, from: usize) {
        let n = WALLS[cliff].feet.len();
        let high = TERRAIN.cliffs[cliff].height;
        let slope = shadow_slope();
        for i in from..(from + RUN).min(n) {
            let (a, b) = (column(cliff, i), column(cliff, i + 1));
            let key = cliff * 5003 + i * 211;
            let warm = noise(WALLS[cliff].feet[i].0 * 0.13 + 7.);
            for row in 0..a.len() - 1 {
                let k = key + row * 17;
                let shelf = row % 2 == 1;
                let base = rock_at(a[row], warm, i);
                let quad = [a[row], b[row], a[row + 1], b[row + 1]];
                let faces = if rand(k) < 0.5 {
                    [[quad[0], quad[2], quad[1]], [quad[1], quad[2], quad[3]]]
                } else {
                    [[quad[0], quad[3], quad[1]], [quad[0], quad[2], quad[3]]]
                };
                for (m, f) in faces.into_iter().enumerate() {
                    // What lies back between the blocks is dark.
                    let mut c = base * (0.56 + 0.16 * rand(k + m + 1));
                    if shelf {
                        let green = rgb(0x3e4c38).lerp(rgb(0x565c42), rand(k + 5));
                        c = c.lerp(green, 0.35 + 0.55 * rand(k + 3 + m));
                    }
                    self.crag(f, c);
                }
                // Blocks have split off the face along its cracks and stand before it.
                if !shelf && row + 2 < a.len() {
                    self.blocks(quad, WALLS[cliff].feet[i].1, warm, i, k + 9);
                }
            }
            // The turf begins on the last ledge and swells to the flat top.
            let (foot, into) = WALLS[cliff].feet[i];
            let (foot2, into2) = WALLS[cliff].feet[(i + 1) % n];
            let (p, q) = (*a.last().unwrap(), *b.last().unwrap());
            let edge = |top: Vec3, foot: Vec2, into: Vec2, t: f32| {
                let back = pos(foot + into * (LEDGE + 1.1), high);
                top.lerp(back, t) + UP * 0.22 * (t * std::f32::consts::PI).sin()
            };
            let rows = [0., 0.22, 0.6, 1.];
            for w in rows.windows(2) {
                let [a0, a1] = [w[0], w[1]].map(|t| edge(p, foot, into, t) - UP * 0.02);
                let [b0, b1] = [w[0], w[1]].map(|t| edge(q, foot2, into2, t) - UP * 0.02);
                let bare = |t: f32| 0.75 * (1. - t / 0.22).max(0.);
                for f in [
                    [(a0, w[0]), (a1, w[1]), (b0, w[0])],
                    [(b0, w[0]), (a1, w[1]), (b1, w[1])],
                ] {
                    for (v, t) in f {
                        let v = self.high_soil(v, bare(t));
                        self.solid.push(v);
                    }
                }
            }
            // A frayed fringe hangs over the edge.
            for m in 0..2 {
                let k = key + 90 + m * 7;
                let t = rand(k);
                let root = p.lerp(q, t) + pos(into, 0.) * 0.05 + UP * 0.02;
                let out = pos(-into, 0.);
                let long = 0.18 + 0.30 * rand(k + 1);
                let w = pos(into.perp(), 0.) * (0.07 + 0.08 * rand(k + 2));
                let c = rgb(PALETTE.grass[1]) * (0.5 + 0.4 * rand(k + 3));
                self.face([root - w, root + w, root + out * 0.14 - UP * long], c, 1.);
            }
            // The wall throws its shadow over the land behind it. Short pieces follow banks.
            let rock = &TERRAIN.cliffs[cliff].rim;
            for s in 0..7 {
                let [t, u] = [s, s + 1].map(|s| s as f32 / 7.);
                let [lo, hi] =
                    [t, u].map(|t| [pos(foot, 0.).lerp(p, t), pos(foot2, 0.).lerp(q, t)]);
                let away = |v: Vec3| to_rim(rock, flat(v) + slope * v.y);
                if hi.iter().all(|v| away(*v) > 1.) {
                    continue;
                }
                self.shadow([lo[0], hi[0], lo[1]]);
                self.shadow([lo[1], hi[0], hi[1]]);
            }
            // What fell from it lies at the foot in heaps, the large pieces half in the wall.
            let heap = noise(foot * 0.33 + 19.);
            for m in 0..7 {
                let k = key + 120 + m * 19;
                if rand(k) > (heap - 0.30) * 2.4 * [0.8, 1., 1., 1., 0.9, 0.8, 0.7][m] {
                    continue;
                }
                let size =
                    [0.66, 0.40, 0.24, 0.14, 0.10, 0.17, 0.08][m] * (0.6 + 0.7 * rand(k + 1));
                let out =
                    [0.45, 0.20, -0.05, -0.40, -0.70, 0.05, -1.0][m] + 0.35 * (rand(k + 2) - 0.5);
                let at = foot.lerp(foot2, rand(k + 3)) + into * out;
                let y = -crate::sim::land::depth(at);
                if at.distance(MINE) < 3. && m != 1 {
                    continue;
                }
                let c = rock_at(pos(at, 0.3), warm, i) * (0.72 + 0.3 * rand(k + 5));
                self.cobble(
                    pos(at, y - 0.05 * size),
                    size,
                    size * (0.42 + 0.4 * rand(k + 6)),
                    k,
                    c,
                );
            }
        }
    }
    /// One or two broken blocks before a piece of the face: a bent front, two cheeks and a top.
    fn blocks(&mut self, [a, b, c, d]: [Vec3; 4], into: Vec2, warm: f32, i: usize, key: usize) {
        if rand(key) < 0.14 {
            return;
        }
        let at = |s: f32, t: f32| a.lerp(b, s).lerp(c.lerp(d, s), t);
        let split = 0.36 + 0.3 * rand(key + 1);
        let parts: &[(f32, f32)] = match rand(key + 2) {
            r if r < 0.45 => &[(-0.04, 1.03)],
            _ => &[(-0.03, split), (split + 0.03, 1.03)],
        };
        for (n, &(from, to)) in parts.iter().enumerate() {
            let k = key + n * 37 + 3;
            let out = pos(-into, 0.) * (0.10 + 0.34 * rand(k));
            let low = if rand(k + 1) < 0.3 {
                0.10 + 0.35 * rand(k + 2)
            } else {
                -0.06
            };
            let high = 1.02 - 0.34 * rand(k + 3).powi(2);
            let bump = |m: usize| (rand(k + m) - 0.5) * 0.16;
            let foot = [
                at(from, low) + out * 1.05,
                at(to, low + 0.5 * bump(4)) + out * (1.05 + bump(5)),
            ];
            let top = [
                at(from + 0.03, high + bump(6)) + out * (0.72 + bump(7)),
                at(to - 0.03, high + bump(8)) + out * (0.72 + bump(9)),
            ];
            let nose = at(
                from + (to - from) * (0.30 + 0.4 * rand(k + 10)),
                low + (high - low) * (0.35 + 0.4 * rand(k + 11)),
            ) + out * (1.12 + 0.35 * rand(k + 12));
            let back = pos(into, 0.) * 0.55;
            let base = rock_at(nose, warm, i) * (0.86 + 0.30 * rand(k + 13));
            let [p, q] = foot;
            let [r, s] = top;
            for (m, f) in [[p, r, nose], [r, s, nose], [s, q, nose], [q, p, nose]]
                .into_iter()
                .enumerate()
            {
                self.crag(f, base * (0.90 + 0.18 * rand(k + m + 20)));
            }
            for (low, high) in [(p, r), (q, s)] {
                self.crag([low, high, high + back], base * 0.74);
                self.crag([low, high + back, low + back], base * 0.70);
            }
            let green = rgb(0x46553e).lerp(rgb(0x5e6547), rand(k + 30));
            let cap = (base * 1.10).lerp(green, if rand(k + 31) < 0.45 { 0.7 } else { 0.12 });
            let slope = UP * 0.12 * rand(k + 32);
            self.crag([r, s, r + back + slope], cap);
            self.crag([s, s + back + slope, r + back + slope], cap);
            self.crag([p, q, q + back], base * 0.4);
            self.crag([p, q + back, p + back], base * 0.4);
        }
    }
    /// Ground high up: never wet, sandy or dug.
    fn high_soil(&mut self, p: Vec3, dirt: f32) -> Vertex {
        let mut v = self.soil(p, 151., dirt);
        v.color[0] = -12.;
        v.color[1] = 0.;
        v.color[3] = 4.;
        v
    }
    /// Turf on top, with the trees and boulders that stand there.
    pub(crate) fn cliff_top(&mut self, cliff: usize, at: Vec2) -> Vec<Sprig> {
        let c = &TERRAIN.cliffs[cliff];
        let inside = |p: Vec2| to_rim(&c.rim, p);
        let height =
            |p: Vec2| c.height + 0.40 * (noise(p * 0.16 + 5.) - 0.5) * smooth_in(inside(p));
        for i in 0..4 {
            for j in 0..4 {
                let from = at + vec2(i as f32, j as f32);
                let quad =
                    [vec2(0., 0.), vec2(1., 0.), vec2(1., 1.), vec2(0., 1.)].map(|d| from + d);
                if quad.iter().any(|p| inside(*p) < LEDGE + 0.1) {
                    continue;
                }
                let quad = quad.map(|p| self.high_soil(pos(p, height(p)), 0.));
                for k in [0, 1, 2, 0, 2, 3] {
                    self.solid.push(quad[k]);
                }
            }
        }
        let key = ((at.x as i32 + 400) * 83 + at.y as i32 + 400) as usize;
        let mut out = vec![];
        let lift = |f: &mut Self, first: usize, y: f32| {
            let mut kept = f.solid.split_off(first);
            // Shadows were cast on the land below.
            kept.retain(|v| v.ink[2] != 14.);
            for v in &mut kept {
                v.position[1] += y;
                if v.ink[2] == 1. {
                    // It opens before the player with the rock it stands on.
                    v.ink[2] = 152.;
                }
            }
            f.solid.extend(kept);
        };
        let p = at + 0.8 + 2.4 * vec2(rand(key), rand(key + 1));
        let deep = inside(p);
        if deep > 3.4 && rand(key + 2) < 0.62 {
            let some = self.solid.len();
            if rand(key + 3) < 0.72 {
                let a = untouched(p, Body::Post);
                self.pine(a, key * 37, Sway::default(), Damage::default());
            } else {
                let size = 0.5 + 0.5 * rand(key + 4);
                self.cobble(pos(p, 0.), size, size * 0.8, key, rgb(0x747078));
            }
            lift(self, some, height(p) - 0.03);
        }
        for n in 0..7 {
            let k = key + n * 29 + 50;
            let p = at + 4. * vec2(rand(k), rand(k + 1));
            if inside(p) < 3.2 {
                continue;
            }
            let y = height(p);
            let size = 0.20 + 0.24 * rand(k + 2);
            let mut s = self.sprig(p, size, 1., |f| {
                if n % 3 == 0 {
                    f.fern(p, size, k)
                } else {
                    f.tuft(p, size, 7, k)
                }
            });
            for v in &mut s.solid {
                v.position[1] += y;
            }
            out.push(s);
        }
        out
    }

    /// The way into the mine: a timbered porch against the rock with the dark behind it.
    pub(crate) fn adit(&mut self, at: Vec2, out: Vec2) {
        let side = out.perp();
        let place = |s: f32, y: f32, o: f32| pos(at + side * s + out * o, y);
        let wood = rgb(0x66523f);
        let dark = rgb(0x120f10);
        // Rock closes up to the frame on both sides and over it.
        let stone =
            |k: usize| rgb(0x605e63).lerp(rgb(0x75695d), rand(k)) * (0.75 + 0.3 * rand(k + 1));
        for (k, (s, y, size, high)) in [
            (-1.95, -0.1, 0.95, 1.05),
            (2.0, -0.1, 1.00, 0.95),
            (-1.75, 0.8, 0.80, 0.9),
            (1.80, 0.7, 0.85, 1.0),
            (-0.8, 2.15, 0.95, 0.50),
            (0.75, 2.2, 1.00, 0.55),
            (-2.9, 0., 0.50, 0.34),
            (3.0, 0., 0.45, 0.30),
        ]
        .into_iter()
        .enumerate()
        {
            self.cobble(place(s, y, 0.25), size, high, k * 71 + 5, stone(k * 13));
        }
        let quad =
            [(-1.05, 0.), (1.05, 0.), (1.05, 2.1), (-1.05, 2.1)].map(|(s, y)| place(s, y, 0.42));
        self.face([quad[0], quad[1], quad[2]], dark, 1.);
        self.face([quad[0], quad[2], quad[3]], dark, 1.);
        for (n, o) in [1.35, 0.62].into_iter().enumerate() {
            for s in [-1., 1.] {
                let lean = 0.10 * s;
                let (low, high) = (place(s * 0.98, -0.1, o), place(s * 0.98 - lean, 2.02, o));
                self.beam_of(
                    low,
                    high,
                    pos(out, 0.),
                    0.20,
                    0.20,
                    wood * (0.9 + 0.1 * n as f32),
                );
            }
            let tone = wood * (1.05 - 0.08 * n as f32);
            self.beam_of(
                place(-1.22, 2.10, o),
                place(1.26, 2.13, o),
                UP,
                0.22,
                0.24,
                tone,
            );
        }
        for k in 0..7 {
            let s = -1.08 + 0.36 * k as f32;
            let c = wood * (0.72 + 0.35 * rand(k + 33));
            let end = 1.50 + 0.14 * rand(k + 40);
            self.beam_of(place(s, 2.28, 0.1), place(s, 2.24, end), UP, 0.33, 0.07, c);
        }
        for s in [-1., 1.] {
            for k in 0..3 {
                let y = 0.35 + 0.55 * k as f32;
                let c = wood * (0.6 + 0.25 * rand(k + 60));
                self.beam_of(
                    place(s * 1.10, y, 0.4),
                    place(s * 1.12, y + 0.03, 1.36),
                    UP,
                    0.05,
                    0.42,
                    c,
                );
            }
        }
        // Rails and sleepers run out, with ore that fell off a cart.
        for k in 0..7 {
            let o = 0.7 + 0.55 * k as f32;
            let c = wood * (0.65 + 0.3 * rand(k + 80));
            let s = 0.05 * (rand(k + 81) - 0.5);
            self.beam_of(
                place(-0.52 + s, 0.02, o),
                place(0.52 + s, 0.02, o + s),
                UP,
                0.15,
                0.06,
                c,
            );
        }
        for s in [-0.30, 0.30] {
            self.beam_of(
                place(s, 0.075, 0.45),
                place(s, 0.075, 4.4),
                UP,
                0.045,
                0.055,
                rgb(0x4c4a4c),
            );
        }
        for k in 0..9 {
            let p = at
                + out * (1.2 + 3.2 * rand(k + 90))
                + side * (0.9 * (rand(k + 91) - 0.5) + if k % 2 == 0 { 0.95 } else { -0.95 });
            let size = 0.06 + 0.12 * rand(k + 92);
            self.cobble(
                pos(p, 0.),
                size,
                size * 0.8,
                k * 7 + 3,
                stone(k + 200) * 0.9,
            );
        }
    }
}
fn smooth_in(d: f32) -> f32 {
    ((d - LEDGE - 1.) / 2.).clamp(0., 1.)
}
