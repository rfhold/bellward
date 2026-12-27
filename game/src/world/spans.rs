//! Bridges, docks and boats. The walking surface lies exactly on `Deck::rise`, which the rules use;
//! all the rest is what a carpenter or a mason would put under and beside it.
use crate::{
    draw::*,
    sim::land::depth,
    terrain::{Deck, Span, TERRAIN},
    world::ground::PALETTE,
};
use glam::{Mat3, Quat, Vec2, Vec3, vec2};
use std::f32::consts::PI;

/// Half width of an arch, and where its middle lies from the middle of the bridge.
const ARCHES: [(f32, f32); 3] = [(-5.85, 2.1), (0., 2.65), (5.85, 2.1)];
/// The arches spring from here, under the water.
const SPRING: f32 = -0.9;
/// Thickness of the ring of an arch.
const RING: f32 = 0.30;
const WALL: f32 = 0.30;

/// The upper corners of every board or flagstone, in a loop.
pub(crate) fn boards(deck: &Deck, salt: usize) -> Vec<[Vec3; 4]> {
    let way = (deck.b - deck.a).normalize_or(Vec2::X);
    let long = deck.length();
    let half = deck.width / 2.;
    let corner = |along: f32, side: f32| {
        let along = along.clamp(0., long);
        pos(deck.a + way * along + way.perp() * side, deck.rise(along))
    };
    let mut out = vec![];
    let mut at = 0.;
    let mut n = salt * 613;
    while at < long - 0.02 {
        let r = |k: usize| rand(n * 7 + k);
        if deck.span == Span::Stone {
            // Rows of large flags with staggered joints.
            let step = (0.46 + 0.22 * r(0)).min(long - at);
            let step = if long - at - step < 0.25 {
                long - at
            } else {
                step
            };
            let count = 4 + (n % 2);
            let mut side = -half;
            for k in 0..count {
                let next = if k + 1 == count {
                    half
                } else {
                    let even = -half + deck.width * (k + 1) as f32 / count as f32;
                    even + 0.26 * (r(k + 1) - 0.5)
                };
                let g = 0.014;
                out.push([
                    corner(at + g, side + g),
                    corner(at + step - g, side + g),
                    corner(at + step - g, next - g),
                    corner(at + g, next - g),
                ]);
                side = next;
            }
            at += step;
        } else {
            let step = (0.19 + 0.08 * r(0)).min(long - at);
            let gap = 0.010 + 0.012 * r(1);
            // No two boards were cut to the same length, and few lie quite square.
            let (p, q) = (half + 0.09 * r(2), half + 0.09 * r(3));
            let skew = 0.016 * (r(4) - 0.5);
            out.push([
                corner(at, -p),
                corner(at + step - gap, -p),
                corner(at + step - gap + skew, q),
                corner(at + skew, q),
            ]);
            at += step;
        }
        n += 1;
    }
    out
}

impl Frame {
    /// A flat piece with its upper face given: `down` is how thick it is.
    fn slab(&mut self, top: [Vec3; 4], down: f32, c: Vec3, mat: f32) {
        let low = top.map(|p| p - UP * down);
        self.facet([top[0], top[1], top[2]], c, mat);
        self.facet([top[0], top[2], top[3]], c, mat);
        for k in 0..4 {
            let j = (k + 1) % 4;
            self.facet([top[k], top[j], low[j]], c * 0.80, mat);
            self.facet([top[k], low[j], low[k]], c * 0.80, mat);
        }
    }
    /// A solid face of wood (0) or stone (1).
    fn facet(&mut self, points: [Vec3; 3], c: Vec3, mat: f32) {
        for p in points {
            self.solid
                .push(Vertex::new(p, c.extend(1.), 1., mat, 0., 0.));
        }
    }

    pub(crate) fn deck(&mut self, deck: &Deck, i: usize) {
        if deck.span == Span::Stone {
            self.arches(deck, i);
        } else {
            self.trestles(deck, i);
        }
        let boards = boards(deck, i);
        for (n, top) in boards.iter().enumerate() {
            let k = i * 911 + n * 5;
            if deck.span == Span::Stone {
                let c = rgb(0x756d66).lerp(rgb(0x857c70), rand(k)) * (0.74 + 0.34 * rand(k + 1));
                // Worn smooth and dark along the middle, pale at the sides.
                let mid = deck.along(flat(top[0].lerp(top[2], 0.5))).y.abs() / deck.width;
                let c = c * (0.66 + 0.50 * mid);
                self.facet([top[0], top[1], top[2]], c, 0.5);
                self.facet([top[0], top[2], top[3]], c, 0.5);
                continue;
            }
            // Grey where feet and weather have been, brown where a board is new.
            let old = rgb(0x6f6052).lerp(rgb(0x7b7067), rand(k));
            let c =
                old.lerp(rgb(0x7d6049), 0.8 * rand(k + 1).powi(3)) * (0.76 + 0.36 * rand(k + 2));
            self.slab(*top, 0.055, c, 0.);
            self.shadow([top[0], top[1], top[2]]);
            self.shadow([top[0], top[2], top[3]]);
        }
    }

    /// Posts, cross beams, long beams and rails of a wooden bridge or a dock.
    fn trestles(&mut self, deck: &Deck, i: usize) {
        let way = (deck.b - deck.a).normalize_or(Vec2::X);
        let (long, half) = (deck.length(), deck.width / 2.);
        let key = i * 173 + 31;
        let at = |along: f32, side: f32, y: f32| pos(deck.a + way * along + way.perp() * side, y);
        let wood = |k: usize| {
            rgb(0x57463a).lerp(rgb(0x6a5a4d), rand(key + k)) * (0.85 + 0.25 * rand(key + k + 9))
        };
        // Long beams follow the deck.
        let parts = (long / 1.4).ceil() as usize;
        for side in [-half + 0.22, 0., half - 0.22] {
            for k in 0..parts {
                let [a, b] = [k, k + 1].map(|k| {
                    let x = long * k as f32 / parts as f32;
                    at(x, side, (deck.rise(x) - 0.145).max(-0.12))
                });
                self.beam_of(a, b, UP, 0.13, 0.17, wood(k / 3 + 40));
            }
        }
        // Pairs of posts stand in the bed, a cross beam on each pair.
        let count = (long / 2.7).round() as usize;
        for k in 0..=count {
            let x = 0.35 + (long - 0.7) * k as f32 / count as f32;
            let top = deck.rise(x) - 0.23;
            let mut deep = 0f32;
            for s in [-1., 1.] {
                let foot = at(x, s * (half - 0.08), 0.);
                let water = depth(flat(foot));
                deep = deep.max(water);
                if water <= 0.05 {
                    continue;
                }
                let spread = 0.10 * s;
                let r = 0.105 + 0.02 * rand(key + k * 3);
                let c = wood(k * 5 + (s as i32 + 1) as usize);
                let low = at(x, s * (half - 0.08) + spread, -water - 0.2);
                let high = at(x, s * (half - 0.08), top + 0.05);
                self.log(low, high, r * 1.1, r, c);
                // The wet part of a post is dark and grown over.
                let line = low.lerp(high, (0.05 - low.y) / (high.y - low.y));
                let down = low.lerp(high, (-0.22 - low.y) / (high.y - low.y));
                self.log(down, line, r * 1.12, r * 1.07, rgb(0x3a4036));
            }
            if deep > 0.05 || top > 0.05 {
                let a = at(x, -half - 0.12, top);
                let b = at(x, half + 0.12, top);
                self.beam_of(a, b, UP, 0.16, 0.18, wood(k + 70));
            }
            // Braces where a pair stands high enough to need them.
            if deep > 1. && top > 0.25 {
                for s in [-1., 1.] {
                    let a = at(x + 0.09, -s * (half - 0.12), top - 0.05);
                    let b = at(x + 0.09, s * (half - 0.04), -0.45);
                    if s > 0. || k % 2 == 0 {
                        self.beam_of(a, b, pos(way, 0.), 0.11, 0.045, wood(k + 90));
                    }
                }
            }
        }
        // Where it leaves the land: a sill, and stones that hold the bank.
        let ends: &[f32] = if deck.span == Span::Dock {
            &[0.]
        } else {
            &[0., 1.]
        };
        for (n, t) in ends.iter().enumerate() {
            let out = if *t == 0. { -1. } else { 1. };
            let x = long * t + out * 0.07;
            self.beam_of(
                at(x, -half - 0.22, -0.02),
                at(x, half + 0.22, -0.02),
                UP,
                0.17,
                0.13,
                wood(120 + n),
            );
            for k in 0..9 {
                let q = key + n * 60 + k * 11;
                let side = if k % 2 == 0 { 1. } else { -1. } * (half + 0.24 + 0.42 * rand(q));
                let p = flat(at(x - out * (2.6 * rand(q + 1) - 0.3), side, 0.));
                let size = 0.13 + 0.20 * rand(q + 2);
                let c = rgb(PALETTE.stone) * (0.62 + 0.3 * rand(q + 3));
                self.cobble(pos(p, -depth(p)), size, size * 0.8 + depth(p) * 0.6, q, c);
            }
        }
        if deck.span == Span::Dock {
            for (n, p) in TERRAIN.moorings().enumerate() {
                let here = deck.along(p);
                if here.x < 0. || here.x > long || here.y.abs() > half {
                    continue;
                }
                let y = deck.rise(here.x);
                let c = wood(n + 140);
                self.log(pos(p, -depth(p) - 0.1), pos(p, y + 0.62), 0.135, 0.115, c);
                self.log(pos(p, y + 0.62), pos(p, y + 0.66), 0.115, 0.07, c * 1.3);
                // Turns of rope.
                for k in 0..3 {
                    let y = y + 0.36 + 0.045 * k as f32;
                    self.log(
                        pos(p, y),
                        pos(p, y + 0.04),
                        0.145,
                        0.142,
                        rgb(0x9a8662) * (1. - 0.08 * k as f32),
                    );
                }
            }
            // A coil of rope and a few fenders at the far end.
            let p = at(long - 1.1, half - 0.38, deck.rise(long) + 0.01);
            for k in 0..3 {
                let r = 0.21 - 0.045 * k as f32;
                let y = UP * (0.045 * k as f32);
                self.log(
                    p + y,
                    p + y + UP * 0.045,
                    r,
                    r * 0.97,
                    rgb(0x94805c) * (0.85 + 0.12 * k as f32),
                );
            }
            return;
        }
        // Rails on both sides: posts, a broad top rail and one below it.
        let count = (long / 1.55).round() as usize;
        for s in [-1., 1.] {
            let x = |k: usize| long * (0.012 + 0.976 * k as f32 / count as f32);
            for k in 0..=count {
                let q = key + 300 + k * 13 + (s as i32 + 1) as usize * 71;
                let y = deck.rise(x(k));
                let end = k == 0 || k == count;
                let wide = if end { 0.17 } else { 0.115 };
                let tall = if end { 1.12 } else { 0.98 } + 0.03 * rand(q);
                let side = s * (half + 0.09);
                self.beam_of(
                    at(x(k), side, y - 0.26),
                    at(x(k), side, y + tall),
                    pos(way, 0.),
                    wide,
                    wide,
                    wood(q),
                );
                if k == count {
                    continue;
                }
                let z = deck.rise(x(k + 1));
                for (h, wide, high) in [(0.90, 0.115, 0.07), (0.50, 0.05, 0.10)] {
                    let slip = 0.022 * (rand(q + (h * 10.) as usize) - 0.5);
                    let a = at(x(k) - 0.03, side - s * 0.01, y + h + slip);
                    let b = at(x(k + 1) + 0.03, side - s * 0.01, z + h - slip);
                    self.beam_of(a, b, UP, wide, high, wood(q + 3) * 1.08);
                }
            }
        }
    }

    /// Three arches on two piers, coursed walls and a low parapet.
    fn arches(&mut self, deck: &Deck, i: usize) {
        let way = (deck.b - deck.a).normalize_or(Vec2::X);
        let (long, half) = (deck.length(), deck.width / 2.);
        let middle = long / 2.;
        let key = i * 173 + 77;
        let at = |along: f32, side: f32, y: f32| pos(deck.a + way * along + way.perp() * side, y);
        let stone = |k: usize| {
            rgb(0x6d6a6a).lerp(rgb(0x827869), rand(key + k)) * (0.74 + 0.36 * rand(key + k + 5))
        };
        let crown = |m: f32| deck.rise(middle + m) - 0.42;
        // Underside of the arch over `along`, if there is one.
        let under = |along: f32, more: f32| {
            ARCHES.iter().find_map(|&(m, r)| {
                let (d, r) = (along - middle - m, r + more);
                let high = crown(m) + more - SPRING;
                (d.abs() < r).then(|| SPRING + high * (1. - (d / r).powi(2)).max(0.).sqrt())
            })
        };
        let face = half + WALL;
        // Mortar behind the stones, so no gap shows through.
        let mortar = rgb(0x3f3c3b);
        let n = (long / 0.25).ceil() as usize;
        for s in [-1., 1.] {
            for k in 0..n {
                let [x, z] = [k, k + 1].map(|k| long * k as f32 / n as f32);
                let low = |x: f32| under(x, 0.02).unwrap_or(-2.1);
                let quad = [
                    at(x, s * (face - 0.03), low(x)),
                    at(z, s * (face - 0.03), low(z)),
                    at(z, s * (face - 0.03), deck.rise(z)),
                    at(x, s * (face - 0.03), deck.rise(x)),
                ];
                self.facet([quad[0], quad[1], quad[2]], mortar, 0.5);
                self.facet([quad[0], quad[2], quad[3]], mortar, 0.5);
                self.shadow([quad[0], quad[1], quad[2]]);
                self.shadow([quad[0], quad[2], quad[3]]);
            }
            // Courses of cut stone, each clipped by the arch below and the road above.
            for row in 0..12 {
                let y = -1.55 + 0.255 * row as f32;
                let mut x = -0.4 * rand(key + row * 3);
                let mut k = 0;
                while x < long {
                    let q = row * 97 + k * 7 + if s > 0. { 3000 } else { 0 };
                    let wide = 0.38 + 0.34 * rand(key + q);
                    // Split where the arch bends, so no stone cuts across it.
                    for part in 0..2 {
                        let from = (x + wide * 0.5 * part as f32).max(0.)
                            + if part == 0 { 0.011 } else { 0. };
                        let to = (x + wide * 0.5 * (part + 1) as f32).min(long)
                            - if part == 1 { 0.011 } else { 0. };
                        if to - from < 0.02 {
                            continue;
                        }
                        let span = |x: f32| {
                            let low = under(x, RING).unwrap_or(-9.).max(y + 0.011);
                            (low, (deck.rise(x) - 0.03).min(y + 0.244))
                        };
                        let ((a, b), (c, d)) = (span(from), span(to));
                        if b - a < 0.015 && d - c < 0.015 {
                            continue;
                        }
                        let (b, d) = (b.max(a), d.max(c));
                        let out = s * (face + 0.020 * rand(key + q + 2));
                        let wet = if y < 0.05 { 0.62 } else { 1. };
                        let tone = stone(q) * wet;
                        let quad = [
                            at(from, out, a),
                            at(to, out, c),
                            at(to, out, d),
                            at(from, out, b),
                        ];
                        self.facet([quad[0], quad[1], quad[2]], tone, 0.5);
                        self.facet([quad[0], quad[2], quad[3]], tone, 0.5);
                    }
                    x += wide;
                    k += 1;
                }
            }
        }
        for (a, &(m, r)) in ARCHES.iter().enumerate() {
            let high = crown(m) - SPRING;
            let curve = |t: f32, more: f32| {
                let d = circle(PI * (1. - t));
                vec2(middle + m + d.x * (r + more), SPRING + d.y * (high + more))
            };
            let count = if r > 2.4 { 15 } else { 13 };
            for k in 0..count {
                let [t, u] = [k, k + 1].map(|k| k as f32 / count as f32);
                let q = 600 + a * 50 + k * 3;
                // The vault, darker inside.
                let [p, z] = [curve(t, 0.), curve(u, 0.)];
                for part in 0..4 {
                    let [g, h] = [part, part + 1].map(|n| -face + 2. * face * n as f32 / 4.);
                    let c = stone(q + part) * 0.62;
                    self.facet([at(p.x, g, p.y), at(z.x, g, z.y), at(z.x, h, z.y)], c, 0.5);
                    self.facet([at(p.x, g, p.y), at(z.x, h, z.y), at(p.x, h, p.y)], c, 0.5);
                }
                // The ring: wedge stones that stand a little proud, the key stone most.
                let proud = if k == count / 2 { 0.09 } else { 0.05 };
                let more = if k == count / 2 {
                    RING + 0.05
                } else {
                    RING - 0.03 * rand(key + q)
                };
                let g = 0.0011;
                let [p0, p1, p2, p3] = [
                    curve(t + g, 0.),
                    curve(u - g, 0.),
                    curve(u - g, more),
                    curve(t + g, more),
                ];
                let c = stone(q + 9).lerp(rgb(0x8a7f70), 0.35)
                    * if p0.y.max(p1.y) < 0.05 { 0.6 } else { 1.05 };
                for s in [-1., 1.] {
                    let front = [p0, p1, p2, p3].map(|p| at(p.x, s * (face + proud), p.y));
                    let back = [p0, p1, p2, p3].map(|p| at(p.x, s * (face - 0.02), p.y));
                    self.facet([front[0], front[1], front[2]], c, 0.5);
                    self.facet([front[0], front[2], front[3]], c, 0.5);
                    for e in 0..4 {
                        let f = (e + 1) % 4;
                        self.facet([front[e], back[e], back[f]], c * 0.75, 0.5);
                        self.facet([front[e], back[f], front[f]], c * 0.75, 0.5);
                    }
                }
            }
        }
        // Piers part the stream.
        for s in [-1., 1.] {
            for m in [-1., 1.] {
                let x = middle + m * 3.2;
                let wide = 0.62;
                let (low, high) = (-2.1, 0.42);
                let nose = s * (face + 0.85);
                let rim = [
                    at(x - wide, s * face, 0.),
                    at(x, nose, 0.),
                    at(x + wide, s * face, 0.),
                ];
                for row in 0..5 {
                    let [y, z] = [row, row + 1].map(|r| low + (high - low) * r as f32 / 5.);
                    for e in 0..2 {
                        let (p, q) = (rim[e], rim[e + 1]);
                        let k = 900 + row * 7 + e + ((s + m * 2.) as i32 + 3) as usize * 40;
                        let mid = p.lerp(q, 0.35 + 0.3 * rand(key + k));
                        for (n, (p, q)) in [(p, mid), (mid, q)].into_iter().enumerate() {
                            let c = stone(k + n * 3) * if z < 0.1 { 0.62 } else { 0.95 };
                            self.facet([p + UP * y, q + UP * y, q + UP * z], c, 0.5);
                            self.facet([p + UP * y, q + UP * z, p + UP * z], c, 0.5);
                        }
                    }
                }
                let peak = at(x, s * (face + 0.02), high + 0.42);
                for e in 0..2 {
                    let c = stone(980 + e) * 1.05;
                    self.facet([rim[e] + UP * high, rim[e + 1] + UP * high, peak], c, 0.5);
                    self.shadow([rim[e] + UP * high, rim[e + 1] + UP * high, peak]);
                }
            }
        }
        // The bed of the road, then the parapet with its caps.
        let n = (long / 0.6).ceil() as usize;
        for k in 0..n {
            let [x, z] = [k, k + 1].map(|k| long * k as f32 / n as f32);
            let quad = [
                at(x, -face, deck.rise(x) - 0.022),
                at(z, -face, deck.rise(z) - 0.022),
                at(z, face, deck.rise(z) - 0.022),
                at(x, face, deck.rise(x) - 0.022),
            ];
            let c = rgb(0x4a443e);
            self.facet([quad[0], quad[1], quad[2]], c, 0.5);
            self.facet([quad[0], quad[2], quad[3]], c, 0.5);
            self.shadow([quad[0], quad[1], quad[2]]);
            self.shadow([quad[0], quad[2], quad[3]]);
        }
        for s in [-1., 1.] {
            let mut x = 0.24;
            let mut k = 0;
            while x < long - 0.26 {
                let q = 1200 + k * 11 + if s > 0. { 500 } else { 0 };
                let to = (x + 0.52 + 0.36 * rand(key + q)).min(long - 0.24);
                let to = if long - 0.24 - to < 0.3 {
                    long - 0.24
                } else {
                    to
                };
                for row in 0..2 {
                    // Two courses with the joints of one over the stones of the other.
                    let (a, b) = if row == 0 {
                        (x, to)
                    } else {
                        (x + 0.02, to + 0.02)
                    };
                    let (low, high) = [(-0.03, 0.23), (0.24, 0.46)][row];
                    let jut = 0.012 * rand(key + q + row);
                    self.block(
                        |along, side, y| at(along, s * (half + side), deck.rise(along) + y),
                        [
                            (a + 0.008, b - 0.008),
                            (0.012 - jut, WALL + jut),
                            (low, high),
                        ],
                        stone(q + row),
                    );
                }
                let c = stone(q + 7).lerp(rgb(0x8f877b), 0.4) * 1.06;
                self.block(
                    |along, side, y| at(along, s * (half + side), deck.rise(along) + y),
                    [
                        (x - 0.03, to - 0.04),
                        (-0.045, WALL + 0.055),
                        (0.462, 0.56 + 0.015 * rand(key + q + 3)),
                    ],
                    c,
                );
                x = to;
                k += 1;
            }
            // Stout pillars end the walls.
            for t in [0.02, long - 0.40] {
                let c = stone(1900 + t as usize) * 1.02;
                for (n, (grow, y, z)) in [(0., -0.3, 0.74), (0.05, 0.74, 0.86), (-0.08, 0.86, 0.97)]
                    .into_iter()
                    .enumerate()
                {
                    self.block(
                        |along, side, y| at(along, s * (half + side), deck.rise(t) + y),
                        [
                            (t - grow, t + 0.38 + grow),
                            (-0.05 - grow, WALL + 0.08 + grow),
                            (y, z),
                        ],
                        c * (1. + 0.05 * n as f32),
                    );
                }
            }
        }
        // Loose stones and rubble where it meets the banks.
        for k in 0..28 {
            let q = 2300 + k * 13;
            let s = if k % 2 == 0 { 1. } else { -1. };
            let x = if k % 4 < 2 {
                0.2 + 3.4 * rand(key + q)
            } else {
                long - 0.2 - 3.4 * rand(key + q)
            };
            let p = flat(at(x, s * (face + 0.12 + 0.55 * rand(key + q + 1)), 0.));
            let size = 0.12 + 0.24 * rand(key + q + 2);
            self.cobble(
                pos(p, -depth(p)),
                size,
                size * 0.8 + depth(p) * 0.5,
                key + q,
                stone(q) * 0.85,
            );
        }
    }
    /// A box in the space of a bridge: along it, to the side and up.
    fn block(&mut self, at: impl Fn(f32, f32, f32) -> Vec3, [x, z, y]: [(f32, f32); 3], c: Vec3) {
        let p = |i: usize| {
            let pick = |v: (f32, f32), b: usize| if i >> b & 1 == 1 { v.1 } else { v.0 };
            at(pick(x, 0), pick(z, 1), pick(y, 2))
        };
        for (n, [a, b, d, e]) in [
            [4, 5, 7, 6],
            [0, 1, 5, 4],
            [2, 3, 7, 6],
            [0, 2, 6, 4],
            [1, 3, 7, 5],
        ]
        .into_iter()
        .enumerate()
        {
            let c = c * [1.08, 0.96, 0.96, 0.9, 0.9][n];
            self.facet([p(a), p(b), p(d)], c, 0.5);
            self.facet([p(a), p(d), p(e)], c, 0.5);
            if n < 2 {
                self.shadow([p(a), p(b), p(d)]);
                self.shadow([p(a), p(d), p(e)]);
            }
        }
    }

    /// Boats rock at their moorings.
    pub(crate) fn boats(&mut self) {
        if self.world.boats.is_empty() {
            let first = self.solid.len();
            for (i, b) in TERRAIN.boats.iter().enumerate() {
                self.boat(i, b.sail);
                let kept = self.solid.split_off(first);
                self.world.boats.push(kept);
            }
        }
        let kept = std::mem::take(&mut self.world.boats);
        for (i, (b, solid)) in TERRAIN.boats.iter().zip(&kept).enumerate() {
            if !self.shows(b.at, 4.5, 5.2) {
                continue;
            }
            let t = self.time + i as f32 * 2.3;
            let size = if b.sail { 0.7 } else { 1. };
            let roll = size * (0.034 * (t * 1.15).sin() + 0.014 * (t * 1.9).sin());
            let pitch = size * 0.018 * (t * 0.83 + 1.).sin();
            let turn = -b.turn.to_radians() + 0.02 * (t * 0.31).sin();
            let spin = Mat3::from_quat(
                Quat::from_rotation_y(turn)
                    * Quat::from_rotation_x(roll)
                    * Quat::from_rotation_z(pitch),
            );
            let base = pos(b.at, 0.016 * (t * 1.05).sin());
            let first = self.solid.len();
            for v in solid {
                let mut v = *v;
                let p = base + spin * Vec3::from_array(v.position);
                if v.ink[2] == 14. {
                    v.position = Self::cast(p).to_array();
                } else {
                    v.position = p.to_array();
                }
                self.solid.push(v);
            }
            // The line to the nearest mooring post hangs in a bow.
            let bow = base + spin * Vec3::new(if b.sail { 2.5 } else { 1.7 }, 0.52, 0.);
            let near = TERRAIN
                .moorings()
                .min_by(|p, q| p.distance(flat(bow)).total_cmp(&q.distance(flat(bow))));
            if let Some(p) = near.filter(|p| p.distance(flat(bow)) < 6.) {
                let post = pos(p, TERRAIN.deck(p).map_or(0.4, |d| d.1) + 0.42);
                let sag = 0.10 * p.distance(flat(bow));
                let line = |t: f32| bow.lerp(post, t) - UP * sag * 4. * t * (1. - t);
                for k in 0..6 {
                    self.stick(
                        line(k as f32 / 6.),
                        line((k + 1) as f32 / 6.),
                        0.014,
                        0.014,
                        rgb(0x8d7c5e),
                    );
                }
            }
            self.settle(first);
        }
        self.world.boats = kept;
    }
    /// A boat round the origin with its bow toward +x. Shadows keep their height for `boats`.
    fn boat(&mut self, i: usize, sail: bool) {
        let first = self.solid.len();
        let key = i * 331 + 17;
        let (long, wide) = if sail { (5.2, 0.92) } else { (3.6, 0.66) };
        let paint = [0x8d7056, 0x77746a, 0x957b5e, 0x746a60][i % 4];
        // Half width and height of the rim at a station from stern (0) to bow (1).
        let beam = |t: f32| {
            wide * (0.74 + 0.26 * (t / 0.45).min(1.)) * (1. - ((t - 0.45).max(0.) / 0.55).powf(2.4))
        };
        let sheer = |t: f32| {
            0.40 + 0.06 * (1. - t).powi(2) + 0.24 * t.powi(3) + if sail { 0.08 } else { 0. }
        };
        let x = |t: f32| long * (t - 0.5);
        // Strakes from the rim down: share of the width and of the height, then the bilge.
        let row: [(f32, f32); 5] = [
            (1., 1.),
            (0.965, 0.58),
            (0.86, 0.16),
            (0.60, -0.28),
            (0.05, -0.50),
        ];
        let skin = |t: f32, s: f32, r: usize| {
            let (w, h) = row[r];
            let lift = 0.20 * t.powi(4) * (1. - h).min(1.);
            Vec3::new(
                x(t) + 0.10 * t.powi(3) * h.max(0.),
                h * sheer(t) + lift,
                s * beam(t) * w,
            )
        };
        let n = 9;
        let hull = |k: usize| rgb(paint) * (0.72 + 0.34 * rand(key + k));
        for s in [-1., 1.] {
            for k in 0..n {
                let [t, u] = [k, k + 1].map(|k| k as f32 / n as f32);
                for r in 0..4 {
                    let quad = [
                        skin(t, s, r),
                        skin(u, s, r),
                        skin(u, s, r + 1),
                        skin(t, s, r + 1),
                    ];
                    let c = hull(r * 7 + k / 4) * [1.06, 0.92, 0.70, 0.55][r];
                    self.facet([quad[0], quad[1], quad[2]], c, 0.);
                    self.facet([quad[0], quad[2], quad[3]], c, 0.);
                }
                // Inside: planks down to a floor that stays above the water.
                let inner = |t: f32, r: usize| {
                    let p = skin(t, s, 0);
                    let w = (beam(t) - 0.055).max(0.) * [1., 0.90, 0.66][r];
                    Vec3::new(x(t), [p.y - 0.01, 0.55 * p.y, 0.075][r], s * w)
                };
                for r in 0..2 {
                    let quad = [inner(t, r), inner(u, r), inner(u, r + 1), inner(t, r + 1)];
                    let c = hull(r * 5 + 40 + k / 3) * [0.66, 0.50][r];
                    self.facet([quad[0], quad[1], quad[2]], c, 0.);
                    self.facet([quad[0], quad[2], quad[3]], c, 0.);
                }
                let (a, b) = (inner(t, 2), inner(u, 2));
                let keel = |t: f32| Vec3::new(x(t), 0.070, 0.);
                let c = hull(k + 60) * 0.55;
                self.facet([a, b, keel(u)], c, 0.);
                self.facet([a, keel(u), keel(t)], c, 0.);
                // The rim, a paler strip.
                let quad = [
                    skin(t, s, 0) + Vec3::Z * s * 0.02,
                    skin(u, s, 0) + Vec3::Z * s * 0.02,
                    inner(u, 0),
                    inner(t, 0),
                ]
                .map(|p| p + UP * 0.022);
                self.facet([quad[0], quad[1], quad[2]], hull(k / 5 + 70) * 1.28, 0.);
                self.facet([quad[0], quad[2], quad[3]], hull(k / 5 + 70) * 1.28, 0.);
                // Only the outline throws a shadow.
                let centre = Vec3::new(x(t.min(0.9)), 0.35, 0.);
                self.solid.extend(
                    [skin(t, s, 0), skin(u, s, 0), centre]
                        .map(|p| Vertex::new(p, rgb(0x323627).extend(1.), 14., 0., 0., 0.)),
                );
                if k % 3 == 1 && k < 8 {
                    let rib = |r: usize| inner(t, r) + Vec3::Z * -s * 0.012;
                    self.stick(rib(0), rib(1), 0.028, 0.028, hull(80) * 0.7);
                    self.stick(rib(1), rib(2), 0.028, 0.028, hull(80) * 0.7);
                }
            }
        }
        // Flat stern and stem post.
        for r in 0..4 {
            let quad = [
                skin(0., -1., r),
                skin(0., 1., r),
                skin(0., 1., r + 1),
                skin(0., -1., r + 1),
            ];
            for shift in [0., 0.05] {
                let quad = quad.map(|p| p + Vec3::X * shift);
                self.facet(
                    [quad[0], quad[1], quad[2]],
                    hull(90 + r) * (1. - 6. * shift),
                    0.,
                );
                self.facet(
                    [quad[0], quad[2], quad[3]],
                    hull(90 + r) * (1. - 6. * shift),
                    0.,
                );
            }
        }
        let bow = skin(1., 1., 0);
        self.beam_of(
            Vec3::new(bow.x - 0.12, -0.12, 0.),
            bow + Vec3::new(0.03, 0.12, 0.),
            Vec3::X,
            0.075,
            0.12,
            hull(95) * 0.95,
        );
        // Seats across, and oars laid along them.
        for (n, t) in if sail {
            [0.13, 0.36, 0.70]
        } else {
            [0.16, 0.44, 0.72]
        }
        .into_iter()
        .enumerate()
        {
            let w = beam(t) - 0.05;
            let y = 0.72 * sheer(t);
            self.beam_of(
                Vec3::new(x(t), y, -w),
                Vec3::new(x(t), y, w),
                UP,
                0.24,
                0.045,
                hull(100 + n) * 1.15,
            );
        }
        let oar = rgb(0x8d7455);
        for s in [-1., 1.] {
            let lie = |t: f32| {
                Vec3::new(
                    x(t),
                    0.78 * sheer(0.4) + 0.03,
                    s * (0.25 - 0.10 * t) * wide / 0.66,
                )
            };
            if sail && s > 0. {
                continue;
            }
            self.stick(lie(0.08), lie(0.66), 0.024, 0.022, oar);
            self.beam_of(lie(0.66), lie(0.80), UP, 0.115, 0.020, oar * 0.95);
        }
        // A basket or a heap of net amidships.
        let heap = Vec3::new(x(0.28), 0.16, if i % 2 == 0 { 0.10 } else { -0.12 });
        let c = [rgb(0x7d6a4a), rgb(0x4c5550)][i % 2];
        self.rough_ball(heap, 0.20, key + 7, c);
        if sail {
            let foot = Vec3::new(x(0.60), 0.08, 0.);
            let wood = rgb(0x7a6651);
            let top = foot + UP * 4.1 - Vec3::X * 0.10;
            self.log(foot, top, 0.062, 0.036, wood);
            let boom = [
                foot + UP * 0.95 - Vec3::X * 0.05,
                Vec3::new(x(0.06), 1.12, 0.12),
            ];
            self.stick(boom[0], boom[1], 0.036, 0.030, wood * 0.9);
            let cloth = rgb(0xa3987f);
            if i % 2 == 0 {
                // Furled: a lumpy roll tied along the boom.
                let n = 7;
                for k in 0..n {
                    let at = |k: usize| {
                        boom[0].lerp(boom[1], 0.05 + 0.90 * k as f32 / n as f32) + UP * 0.085
                    };
                    let r = |k: usize| {
                        0.06 + 0.055 * rand(key + k + 20) + 0.03 * (1. - k as f32 / n as f32)
                    };
                    self.log(
                        at(k),
                        at(k + 1),
                        r(k),
                        r(k + 1),
                        cloth * (0.80 + 0.25 * rand(key + k + 30)),
                    );
                    let tie = at(k) - Vec3::X * 0.02;
                    self.log(
                        tie,
                        tie + Vec3::X * 0.04,
                        r(k) + 0.012,
                        r(k) + 0.012,
                        rgb(0x5a4a38),
                    );
                }
            } else {
                // Slack: brailed up to the mast, its folds hanging.
                let gaff = [foot + UP * 2.75, Vec3::new(x(0.20), 3.35, 0.22)];
                self.stick(gaff[0], gaff[1], 0.032, 0.026, wood * 0.9);
                let n = 6;
                let point = |k: usize, row: usize| {
                    let t = k as f32 / n as f32;
                    let high = gaff[0].lerp(gaff[1], t);
                    let low = boom[0].lerp(boom[1], t * 0.62) + UP * 0.18;
                    let fold = if k % 2 == 0 { 0.10 } else { -0.09 };
                    let s = [0., 0.38, 0.74, 1.][row];
                    let belly = (s * PI).sin();
                    high.lerp(low, s)
                        + Vec3::new(0.16 * belly, 0., fold * (0.3 + belly) + 0.20 * belly)
                };
                for k in 0..n {
                    for row in 0..3 {
                        let [a, b, d, e] = [
                            point(k, row),
                            point(k + 1, row),
                            point(k + 1, row + 1),
                            point(k, row + 1),
                        ];
                        let c =
                            cloth * (0.70 + 0.26 * (k % 2) as f32 + 0.14 * rand(key + k * 3 + row));
                        self.face([a, b, d], c, 1.);
                        self.face([a, d, e], c * 0.95, 1.);
                        self.solid
                            .extend([a, b, d, a, d, e].map(|p| {
                                Vertex::new(p, rgb(0x323627).extend(1.), 14., 0., 0., 0.)
                            }));
                    }
                }
            }
            // Stays from the masthead.
            for p in [bow + UP * 0.1, skin(0.52, 1., 0), skin(0.52, -1., 0)] {
                self.stick(top - UP * 0.15, p, 0.008, 0.008, rgb(0x6b6152));
            }
        }
        // Everything drawn by shared helpers has cast its shadow already. Those lie flat; drop them.
        let kept = self.solid.split_off(first);
        self.solid.extend(
            kept.as_chunks::<3>()
                .0
                .iter()
                .filter(|f| f[0].ink[2] != 14. || f.iter().any(|v| v.position[1] > 0.05))
                .flatten(),
        );
    }
}

#[test]
fn every_board_lies_on_the_rise_of_its_deck() {
    for (i, d) in TERRAIN.decks.iter().enumerate() {
        let all = boards(d, i);
        assert!(all.len() as f32 >= (d.length() - 0.02) / 0.27, "{d:?}");
        let mut end = 0f32;
        for p in all.iter().flatten() {
            let at = d.along(flat(*p));
            assert!((p.y - d.rise(at.x)).abs() < 1e-3, "{d:?} {at}");
            assert!(at.y.abs() < d.width / 2. + 0.1);
            end = end.max(at.x);
        }
        // No hole wide enough for a foot, along the middle and near both sides.
        for side in [-0.45, 0., 0.45] {
            let mut last = 0.;
            for b in &all {
                let s = b.map(|p| d.along(flat(p)));
                let y = side * d.width;
                // The line may run along a joint between two flagstones.
                if s.iter().any(|v| v.y <= y + 0.02) && s.iter().any(|v| v.y >= y - 0.02) {
                    let low = s.iter().map(|v| v.x).fold(f32::MAX, f32::min);
                    assert!(low - last < 0.08, "{d:?} gap at {low}");
                    last = last.max(s.iter().map(|v| v.x).fold(0., f32::max));
                }
            }
            assert!(d.length() - last < 0.08);
        }
    }
}
