//! What one sees at a station besides the thing itself: a lit furnace, metal on its way into the
//! mold, a glowing piece on the anvil, a brew, a shining ring, and what has gone wrong.
use crate::{
    build::crafts::Craft,
    character::{crafting::HIT, strokes::ease},
    draw::*,
    dress::NOBODY,
    loose::lying,
    sim::{BENCHES, Bench, MESS, Making, Mess, Mishap, Snapshot, Station, items, play::Play},
};
use glam::{Mat4, Vec2, Vec3, Vec3Swizzles, Vec4, vec2, vec3};
use std::f32::consts::TAU;

const IRON: u32 = 0x3b3a3a;
const WOOD: u32 = 0x6b5138;
/// Metal as it comes out of the furnace, and as it sets.
const MOLTEN: u32 = 0xffa43c;
const SETTING: u32 = 0xc2481c;
const CRUST: u32 = 0x2c2523;

/// Molten metal at this share of its heat.
fn metal(heat: f32) -> Vec3 {
    let (low, high) = if heat < 0.5 {
        (rgb(CRUST), rgb(SETTING))
    } else {
        (rgb(SETTING), rgb(MOLTEN) * 1.4)
    };
    low.lerp(high, (heat * 2.).fract().max(f32::from(heat >= 1.)))
}
/// The color of what is brewed.
fn brew(item: items::ItemIndex) -> u32 {
    match items::ITEMS[usize::from(item)].id {
        "T01" => 0xb8433a,
        "T02" => 0x7fa84a,
        "T03" => 0xc98a32,
        "T04" => 0x53a97b,
        _ => 0x7fd0a0,
    }
}
/// The color of a stone.
fn stone(item: items::ItemIndex) -> u32 {
    let name = items::ITEMS[usize::from(item)].name.to_lowercase();
    [
        ("ruby", 0xb53a42),
        ("emerald", 0x3f9a5c),
        ("sapphire", 0x3f68b0),
        ("amethyst", 0x8a5bb0),
        ("pearl", 0xd9d2c4),
        ("sunstone", 0xd99a3c),
    ]
    .into_iter()
    .find(|(word, _)| name.contains(word))
    .map_or(0xc9d6da, |(_, tone)| tone)
}

impl Frame {
    pub(crate) fn stations(&mut self, state: &Snapshot, play: &Play) {
        if state.solid().is_none() {
            return;
        }
        for (i, b) in BENCHES.iter().enumerate() {
            let at = b.at.xz();
            if self.covered(at, b.at.y) {
                continue;
            }
            self.level(b.at.y);
            if !self.shows(at, 4., 2.) {
                continue;
            }
            let first = self.solid.len();
            if b.station == Station::Furnace && play.heat(i) > 0 {
                self.mouth(b);
            }
            let here = |m: &&Making| m.bench == i;
            let all = play.fighters.iter().enumerate();
            let mut n = 0;
            for (id, f) in all {
                if !self.posed(id) {
                    continue;
                }
                let Some(m) = f.crafts().filter(here) else {
                    continue;
                };
                match b.station {
                    Station::Furnace => self.pouring(b, m, id, n),
                    Station::Anvil => self.forging(b, m, id),
                    Station::Cauldron => self.brewing(b, m, id, n),
                    Station::Stove
                    | Station::LogFire
                    | Station::Millstones
                    | Station::Workbench => self.workpiece(b, play, m),
                    Station::RuneTable => {
                        if n == 0 {
                            self.shining(b, m);
                        }
                        self.workpiece(b, play, m)
                    }
                }
                n += 1;
            }
            for m in play.messes.iter().filter(|m| m.bench == i) {
                self.mess(b, m);
            }
            self.settle(first);
        }
        self.level(0.);
    }
    /// A stick or a handle from one point to another.
    fn rod(&mut self, a: Vec3, b: Vec3, r: f32, tone: Vec3) {
        let way = (b - a).normalize_or(UP);
        let x = way.any_orthonormal_vector();
        let y = way.cross(x);
        let around = |i: usize| {
            let c = circle(TAU * i as f32 / 5.) * r;
            x * c.x + y * c.y
        };
        for i in 0..5 {
            let (p, q) = (around(i), around(i + 1));
            self.face([a + p, b + p, b + q], tone, 1.);
            self.face([a + p, b + q, a + q], tone, 1.);
            self.face([b, b + q, b + p], tone, 1.);
        }
    }
    /// A small block, `x`, `y` and `z` from its middle to its sides.
    fn lump(&mut self, at: Vec3, [x, y, z]: [Vec3; 3], tone: Vec4) {
        for (a, b, c) in [(x, y, z), (y, z, x), (z, x, y)] {
            for s in [1., -1.] {
                let [p, q, r, t] = [(1., 1.), (-1., 1.), (-1., -1.), (1., -1.)]
                    .map(|(u, v)| at + a * s + b * u + c * v);
                // Planes that face up are the lightest.
                let light = 0.8 + 0.25 * (a * s).normalize_or_zero().y;
                let tone = (tone.truncate() * light).extend(tone.w);
                self.tri([p, q, r], tone);
                self.tri([p, r, t], tone);
            }
        }
    }
    /// Flat and uneven, on the floor or on a table.
    fn puddle(&mut self, at: Vec3, r: f32, tone: Vec4, seed: usize) {
        let rim = |i: usize| {
            let far = r * (0.68 + 0.5 * rand(seed + i % 11));
            at + pos(
                circle(TAU * (i % 11) as f32 / 11.) * vec2(1.25, 0.85) * far,
                0.,
            )
        };
        for i in 0..11 {
            let shade = 0.86 + 0.2 * rand(seed + 40 + i);
            let tone = (tone.truncate() * shade).extend(tone.w);
            self.tri([at, rim(i), rim(i + 1)], tone);
        }
    }
    /// Bits that fly up and fall down again. `t` in seconds.
    fn flying(&mut self, at: Vec3, count: usize, t: f32, force: f32, tone: Vec4, seed: usize) {
        for i in 0..count {
            let k = |n: usize| rand(seed * 31 + i * 7 + n);
            let way = circle(TAU * k(0)) * force * (0.5 + 0.9 * k(1));
            let rise = force * (0.7 + 0.9 * k(2));
            let p = at + pos(way * t, rise * t - 3.2 * t * t);
            if p.y < 0.01 {
                continue;
            }
            let speed = pos(way, rise - 6.4 * t) * 0.045;
            self.flare(p, speed, 0.011, tone);
        }
    }
    /// Fire in the mouth of a furnace.
    fn mouth(&mut self, b: &Bench) {
        let to = |x: f32, y: f32, z: f32| b.to_world(vec3(x, y, z)) - UP * b.at.y;
        let beat = 0.92 + 0.08 * (self.time * 7. + b.at.x).sin();
        // Embers below, dark heat above.
        let rows = [
            (0.2, 0xffa642),
            (0.36, 0xf07a26),
            (0.62, 0xa83a14),
            (1.04, 0x3a1510),
        ];
        for (k, two) in rows.windows(2).enumerate() {
            for i in 0..5 {
                let x = |i: usize, y: f32| (i as f32 * 0.4 - 1.) * if y > 0.9 { 0.3 } else { 0.4 };
                let bump = |i: usize, k: usize| {
                    let calm = if k == 0 || k == 3 { 0. } else { 0.05 };
                    calm * (self.time * 2.3 + (i * 3 + k) as f32 * 1.7).sin()
                };
                let (low, high) = (two[0].0, two[1].0);
                let p = to(x(i, low), low + bump(i, k), 1.64);
                let q = to(x(i + 1, low), low + bump(i + 1, k), 1.64);
                let r = to(x(i + 1, high), high + bump(i + 1, k + 1), 1.64);
                let s = to(x(i, high), high + bump(i, k + 1), 1.64);
                let tone = |h: u32| (rgb(h) * beat * (0.9 + 0.2 * rand(i * 5 + k))).extend(1.);
                self.tri([p, q, r], tone(two[0].1) * vec3(1.1, 1.1, 1.1).extend(1.));
                self.tri([p, r, s], tone(two[0].1).lerp(tone(two[1].1), 0.35));
            }
        }
        for i in 0..3 {
            let t = (self.time * 0.9 + i as f32 * 0.37).fract();
            let x = (rand(i + (self.time * 0.9 + i as f32 * 0.37) as usize * 5) - 0.5) * 0.6;
            let c = (rgb(0xffb04a) * 1.3).extend(0.8 * (1. - t));
            self.flare(to(x, 0.3 + 0.5 * t, 1.68), UP * 0.16, 0.045 * (1. - t), c);
        }
        self.halo(
            to(0., 0.6, 1.75),
            0.8,
            (rgb(0xff7a2a) * 0.8).extend(0.3 * beat),
        );
        let ground = to(0., 0., 2.2).xz();
        self.glow(ground, ground, rgb(0xff8a3a) * 0.5 * beat, 1.3);
    }
    /// Metal runs down the gutter, and a ladle takes it to the mold.
    fn pouring(&mut self, b: &Bench, m: &Making, id: usize, n: usize) {
        let to = |x: f32, y: f32, z: f32| b.to_world(vec3(x, y, z)) - UP * b.at.y;
        let u = m.done();
        let runs = ease(0.02, 0.35, u);
        if n == 0 && u < 0.86 {
            let fade = 1. - ease(0.68, 0.86, u);
            let end = 1.72 + 0.76 * runs;
            let start = 1.72 + 0.76 * (1. - fade);
            // It flows: brighter and darker parts wander down.
            for i in 0..8 {
                let z = |i: usize| 1.72 + 0.095 * i as f32;
                let (from, to_) = (z(i).max(start), z(i + 1).min(end));
                if to_ <= from {
                    continue;
                }
                let wave = (self.time * 5. - i as f32 * 1.3).sin();
                let side = |z: f32| 0.085 - 0.012 * (z * 40.).sin().abs();
                let q = [(-1., from), (1., from), (1., to_), (-1., to_)]
                    .map(|(s, z)| to(s * side(z), 0.172, z));
                let c = metal(0.86 + 0.1 * wave).extend(1.);
                self.tri([q[0], q[1], q[2]], c);
                self.tri([q[0], q[2], q[3]], c * vec3(0.92, 0.84, 0.75).extend(1.));
            }
        }
        // What is in the mold sets before the piece is done.
        let full = ease(0.5, 0.82, u);
        let heat = 1. - 0.75 * ease(0.84, 1., u);
        if n == 0 && full > 0. {
            let (x, z) = (0.24 * full.sqrt(), 0.14 * full.sqrt());
            let q = [(-x, -z), (x, -z), (x, z), (-x, z)]
                .map(|(x, z)| to(x, 0.164 + 0.012 * full, 2.72 + z));
            self.tri([q[0], q[1], q[2]], metal(heat).extend(1.));
            self.tri([q[0], q[2], q[3]], (metal(heat) * 0.88).extend(1.));
            self.halo(to(0., 0.25, 2.72), 0.4, metal(heat).extend(0.22 * heat));
        }
        // The ladle hangs from both hands.
        let [front, back] = self.hands[id];
        let mold = to(0., 0.42, 2.66);
        let way = (mold - front).normalize_or(UP);
        let cup = front + way * mold.distance(front).min(0.62);
        let tone = rgb(IRON);
        self.rod(back - way * 0.12, cup, 0.014, tone);
        let tilt = crate::character::crafting::pour(u);
        let side = UP.cross(way).normalize_or(Vec3::X);
        let up = (UP + side * tilt * 1.1).normalize();
        let out = up.cross(way).normalize_or(side);
        let along = out.cross(up);
        let ring = |r: f32, h: f32, i: usize| {
            let c = circle(TAU * i as f32 / 7.) * r;
            cup + out * c.x + along * c.y + up * h
        };
        for i in 0..7 {
            let [p, q] = [ring(0.05, -0.07, i), ring(0.05, -0.07, i + 1)];
            let [r, s] = [ring(0.085, 0.03, i + 1), ring(0.085, 0.03, i)];
            self.face([p, r, q], tone, 1.);
            self.face([p, s, r], tone, 1.);
            if u > 0.3 && u < 0.84 {
                let c = metal(1.).extend(1.);
                self.tri(
                    [
                        cup + up * 0.022,
                        ring(0.076, 0.022, i),
                        ring(0.076, 0.022, i + 1),
                    ],
                    c,
                );
            }
        }
        if tilt > 0.5 && u < 0.8 {
            let lip = cup + side * 0.085 + up * 0.02;
            let c = metal(1.).extend(1.);
            self.line(lip, lip.with_y(0.17) + side * 0.015, 0.017, c);
            let t = (self.time * 2.6).fract() * 0.4;
            self.flying(lip.with_y(0.2), 4, t, 0.8, c, (self.time * 2.6) as usize);
        }
    }
    fn forging(&mut self, b: &Bench, m: &Making, id: usize) {
        let (u, stroke) = (m.done(), m.stroke());
        let at = m.piece() - UP * (b.at.y - 0.02);
        let way = pos(Vec2::from_angle(-b.turn), 0.);
        let toward = pos((m.stand - m.piece().xz()).normalize_or(Vec2::Y), 0.);
        // Across the face of the anvil, away from the body.
        let along = if way.dot(toward).abs() > 0.7 {
            toward.cross(UP)
        } else {
            way
        };
        let since = (stroke - HIT).rem_euclid(1.);
        let heat = 0.72 + 0.28 * (1. - since) - 0.3 * u;
        let long = 0.1 + 0.07 * u;
        let sides = [
            along * long,
            UP * (0.024 - 0.01 * u),
            along.cross(UP) * 0.034,
        ];
        self.lump(at, sides, metal(heat).extend(1.));
        self.halo(at + UP * 0.04, 0.3, metal(heat).extend(0.25));
        // Tongs in the hand that helps.
        let hand = self.hands[id][usize::from(m.left)];
        let near = if (hand - at).dot(along) > 0. {
            along
        } else {
            -along
        };
        let end = at + near * (long - 0.02);
        let side = near.cross(UP) * 0.02;
        for s in [side, -side] {
            self.rod(hand + s * 0.8, end + s + UP * 0.012, 0.008, rgb(IRON));
        }
        // Ticks after the hammer came down.
        let t = since * 0.7;
        if u > 0.02 && t < 0.32 {
            let c = (rgb(0xffc266) * 1.5).extend(1. - t / 0.32);
            // Every stroke has its own sparks.
            let seed = m.past.len() * 97 + (m.age + 12) as usize / 42 + id;
            self.flying(at + UP * 0.03, 11, t, 1.5, c, seed);
            if t < 0.08 {
                self.glint(at + UP * 0.05, 0.16, c);
            }
        }
    }
    fn brewing(&mut self, b: &Bench, m: &Making, id: usize, n: usize) {
        // Clear of the still brew below it, or that shows through in the troughs.
        let at = b.work.with_y(0.815);
        let warm = if m.past.is_empty() {
            ease(0., 40., m.age as f32)
        } else {
            1.
        };
        let tone = rgb(brew(m.item));
        if n == 0 {
            // Two rings of planes that turn slowly after the stick.
            let time = self.time;
            let turn = time * 0.25;
            let p = |i: usize, r: f32| {
                let wave = 0.005 * (time * 4. + i as f32 * 1.9 + r * 20.).sin() - 0.03 * r;
                let shift = if r < 0.3 { 0.5 } else { 0. };
                at + pos(circle(turn + TAU * (i as f32 + shift) / 9.) * r, wave)
            };
            let c = |k: usize| (tone * (0.93 + 0.14 * rand(k + 5))).extend(0.96 * warm);
            for i in 0..9 {
                self.tri([at, p(i, 0.2), p(i + 1, 0.2)], c(i));
                self.tri([p(i, 0.2), p(i, 0.41), p(i + 1, 0.41)], c(i + 20));
                self.tri([p(i, 0.2), p(i + 1, 0.41), p(i + 1, 0.2)], c(i + 40));
            }
            // Bubbles come up, stand for a moment and burst.
            for i in 0..9 {
                let t = self.time * (0.9 + 0.5 * rand(i)) + rand(i + 50);
                let (round, t) = (t as usize, t.fract());
                let place =
                    circle(TAU * rand(i * 9 + round)) * 0.34 * rand(i * 5 + round * 3).sqrt();
                let r = 0.05 * ease(0., 0.7, t) * (0.6 + 0.7 * rand(i + round));
                if t < 0.86 {
                    self.dome(at + pos(place, 0.), r, tone * 1.35, warm);
                }
            }
            for i in 0..4 {
                let t = (self.time * 0.32 + i as f32 * 0.25).fract();
                let drift = pos(circle(i as f32 * 2.1 + self.time * 0.2) * 0.16, 0.);
                let c = Vec3::splat(0.62).lerp(tone, 0.2);
                let a = 0.15 * warm * ease(0., 0.2, t) * (1. - t);
                let r = 0.16 + 0.26 * t;
                self.halo(at + drift + UP * (0.1 + 0.9 * t), r, c.extend(a));
            }
        }
        // The stick goes round with the hands.
        let [low, high] = self.hands[id];
        let way = (low - high).normalize_or(-UP);
        let deep = ((high.y - 0.7) / (-way.y).max(0.3)).clamp(0.3, 1.1);
        let mut end = high + way * deep;
        let off = (end - at).xz().clamp_length_max(0.3);
        end = pos(at.xz() + off, end.y);
        self.rod(
            high + (high - end).normalize_or(UP) * 0.14,
            end,
            0.016,
            rgb(WOOD),
        );
    }
    /// Half a bubble.
    fn dome(&mut self, at: Vec3, r: f32, tone: Vec3, a: f32) {
        for i in 0..6 {
            let rim = |i: usize| at + pos(circle(TAU * i as f32 / 6.) * r, 0.);
            let light = if i % 6 < 3 { 1.05 } else { 0.8 };
            let top = at + UP * r * 0.8;
            self.tri([rim(i), rim(i + 1), top], (tone * light).extend(a));
        }
    }
    /// What lies on a table: the material first, then what it becomes.
    fn workpiece(&mut self, b: &Bench, play: &Play, m: &Making) {
        let from = play.balance.recipe(m.item).and_then(|r| r.needs.first());
        let item = match from {
            Some((item, _)) if m.done() < 0.55 => *item,
            _ => m.item,
        };
        let at = m.piece() - UP * (b.at.y - 0.012);
        let toward = m.stand - m.piece().xz();
        // It lies with its long side across, seen from whoever works it.
        let turn = Mat4::from_rotation_y(toward.x.atan2(toward.y));
        let shift = Mat4::from_translation(at) * turn;
        for mats in lying(usize::from(item)).iter().take(1) {
            let mats: Vec<_> = mats.iter().map(|m| [shift * m[0], m[1]]).collect();
            self.figures.item(item, 0, NOBODY, true, &mats);
        }
        let stroke = m.stroke();
        let c = if b.station == Station::RuneTable {
            (rgb(0xc9b6ff) * 1.2).extend(0.8)
        } else {
            color(0xc4a878, 0.9)
        };
        if m.tool != Some(items::NEEDLE) && (0.2..0.6).contains(&stroke) {
            let seed = m.past.len() * 50 + (m.age / 46) as usize;
            self.flying(at + UP * 0.04, 3, (stroke - 0.2) * 0.8, 0.6, c, seed);
        }
    }
    /// The ring of the rune table.
    fn shining(&mut self, b: &Bench, m: &Making) {
        let warm = if m.past.is_empty() {
            ease(0., 50., m.age as f32)
        } else {
            1.
        };
        let beat = 0.85 + 0.15 * (self.time * 2.2).sin();
        for f in Craft::RuneTable.model().iter().filter(|f| f.glow) {
            let p = f.corners.map(|c| b.to_world(c + UP * 0.006) - UP * b.at.y);
            self.tri(p, (rgb(0xb79cff) * 1.35 * beat).extend(warm));
        }
        let at = b.work - UP * b.at.y;
        self.halo(
            at + UP * 0.08,
            0.75,
            (rgb(0x9a78ff) * 0.8).extend(0.22 * warm * beat),
        );
        self.glow(at.xz(), at.xz(), rgb(0x8f74e8) * 0.4 * warm, 1.1);
    }
    /// What went wrong. It lies there for a few seconds.
    fn mess(&mut self, b: &Bench, m: &Mess) {
        let age = self.ticks(m.age);
        let gone = 1. - ease(MESS as f32 - 50., MESS as f32, age);
        let t = age / 60.;
        let to = |p: Vec3| b.to_world(p) - UP * b.at.y;
        let seed = m.bench * 17 + usize::from(m.item);
        match m.kind {
            Mishap::Spills => {
                // Over the cobbles, not between them.
                let at = to(vec3(0.46, 0.08, 2.86));
                let heat = 1. - 0.98 * ease(20., 210., age);
                let r = 0.4 * ease(0., 26., age);
                self.puddle(at, r * 1.12, rgb(CRUST).extend(0.9 * gone), seed);
                self.puddle(at + UP * 0.006, r, metal(heat).extend(gone), seed);
                self.halo(at + UP * 0.1, 0.6, metal(heat).extend(0.35 * heat * gone));
                if t < 0.6 {
                    let c = metal(1.).extend(1. - t / 0.6);
                    self.flying(at + UP * 0.1, 16, t, 1.7, c, seed);
                }
                self.smoke(at, t, gone);
            }
            Mishap::BoilsOver => {
                let tone = rgb(brew(m.item));
                let at = to(vec3(0., 0.8, 0.));
                let foam = 1. - ease(70., 130., age);
                for i in 0..16 {
                    let way = circle(TAU * (i as f32 + 0.6 * rand(seed + i)) / 16.);
                    let t = ease(4. * rand(i), 60. + 30. * rand(i + 9), age);
                    let r = (0.09 + 0.05 * rand(i + 3)) * foam;
                    let p = at + pos(way * (0.4 + 0.14 * ease(0., 0.4, t)), 0.04 - 0.5 * t * t);
                    if r > 0.004 {
                        self.dome(p, r, tone * 1.5, 0.95);
                    }
                }
                let r = 0.6 * ease(20., 100., age);
                let floor = at.with_y(0.012);
                self.puddle(floor, r, (tone * 0.75).extend(0.85 * gone), seed);
                self.smoke(at, t, gone);
            }
            Mishap::Shatters => {
                let at = b.work - UP * b.at.y;
                let tone = rgb(stone(m.lost));
                if t < 0.5 {
                    let c = (tone * 1.7).extend(1. - t);
                    self.flying(at + UP * 0.05, 18, t, 1.9, c, seed);
                }
                if t < 0.1 {
                    self.glint(at + UP * 0.06, 0.24, (tone * 1.8).extend(1. - t * 8.));
                }
                for i in 0..11 {
                    let far = 0.05 + 0.24 * rand(seed + i) * ease(0., 14., age);
                    let way = circle(TAU * rand(seed + i * 3)) * vec2(1.3, 0.7) * far;
                    let r = 0.016 + 0.018 * rand(i + seed);
                    let x = pos(circle(TAU * rand(i * 5)), 0.) * r;
                    let z = UP.cross(x) * 0.6;
                    let p = at + pos(way, r * 0.4);
                    let tone = tone * (0.75 + 0.6 * rand(i * 2 + seed));
                    self.lump(p, [x, UP * r * 0.45, z], tone.extend(gone));
                }
            }
            Mishap::Burns => {}
            Mishap::Snaps => {
                let at = b.work - UP * b.at.y + UP * 0.02;
                let wood = rgb(if items::ITEMS[usize::from(m.lost)].name == "Antler" {
                    0xb9a583
                } else {
                    0x7a5a3a
                });
                if t < 0.45 {
                    let c = (wood * 1.4).extend(1. - t * 2.);
                    self.flying(at + UP * 0.04, 14, t, 1.8, c, seed);
                }
                let across = to(vec3(1., 0., 0.)) - to(Vec3::ZERO);
                let front = to(Vec3::Z) - to(Vec3::ZERO);
                let apart = 0.05 + 0.07 * ease(0., 10., age);
                if gone > 0.5 {
                    for s in [1., -1.] {
                        let a = at + across * s * apart + front * 0.05 * s;
                        let b = a + across * s * 0.26 + front * 0.09;
                        let c = b + across * s * 0.2 - front * 0.06;
                        self.rod(a, b, 0.02, wood);
                        self.rod(b, c, 0.015, wood);
                        // The broken end is lighter and splintered.
                        for k in 0..3 {
                            let way = -across * s * (0.05 + 0.03 * k as f32)
                                + front * (k as f32 - 1.) * 0.03
                                + UP * 0.012;
                            self.flare(a, way, 0.012, (wood * 1.7).extend(1.));
                        }
                    }
                }
            }
        }
    }
    fn smoke(&mut self, at: Vec3, t: f32, gone: f32) {
        for i in 0..5 {
            let u = t * 0.5 - i as f32 * 0.16;
            if (0. ..1.).contains(&u) {
                let drift = pos(circle(i as f32 * 2.4) * 0.2, 0.);
                let a = 0.2 * ease(0., 0.15, u) * (1. - u) * gone;
                let up = UP * (0.15 + 1.1 * u);
                self.halo(at + drift + up, 0.2 + 0.3 * u, Vec3::splat(0.42).extend(a));
            }
        }
    }
}
