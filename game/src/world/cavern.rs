//! A cut through the rock at the same places as the underground walls.
use crate::{
    draw::*,
    sim::Snapshot,
    terrain::{
        TERRAIN,
        cave::{self, DROP, FLOOR, GATE, HALF, HALL, Look, MINE, PLAN, POOL},
    },
};
use glam::{Vec2, Vec3, vec2, vec3};
use std::f32::consts::TAU;

const STONE: f32 = 180.;
const WATER: f32 = 181.;
const LIGHT: f32 = 182.;
const FLAT: f32 = 179.;
const FALL: f32 = 183.;
/// Shines by itself.
const PLAIN: f32 = 184.;
/// The bottom of the gorge.
const DEEP: f32 = FLOOR - DROP;

/// The color of the floor, as a factor, and the two colors between which the rock changes.
fn paint(look: Look) -> (Vec3, Vec3, Vec3) {
    let (floor, dark, pale) = match look {
        Look::Burrow => (vec3(1.45, 1.05, 0.72), 0x5f4a40, 0x77604c),
        Look::Mine => (vec3(1.35, 1.12, 0.84), 0x5a4c48, 0x6f6660),
        Look::Ember => (vec3(1.25, 0.66, 0.58), 0x47323a, 0x6a4038),
        Look::Web => (vec3(0.88, 0.84, 1.18), 0x4a4159, 0x5d5c78),
        Look::Deep => (vec3(0.92, 1.12, 1.24), 0x48506a, 0x5c7284),
        Look::Ice => (vec3(1.7, 2.35, 2.7), 0x6e8ba6, 0xa3c4d6),
        Look::Crypt => (vec3(1.02, 1.1, 1.0), 0x4e5458, 0x66706b),
        Look::Fungus => (vec3(0.86, 1.3, 0.98), 0x44564e, 0x56705f),
        Look::Tomb => (vec3(2.5, 1.85, 1.02), 0x7d6549, 0xa08259),
    };
    (floor, rgb(dark), rgb(pale))
}
/// The same where one part goes over into the next.
fn blend(p: Vec2) -> (Vec3, Vec3, Vec3) {
    cave::looks(p).fold(
        (Vec3::ZERO, Vec3::ZERO, Vec3::ZERO),
        |sum, (look, share)| {
            let one = paint(look);
            (
                sum.0 + one.0 * share,
                sum.1 + one.1 * share,
                sum.2 + one.2 * share,
            )
        },
    )
}

fn seed(p: Vec2) -> usize {
    let c = cave::cell(p);
    ((c.x + 2048) * 4096 + c.y + 2048) as usize
}

impl Frame {
    fn cut_stone(&mut self, a: Vec3, b: Vec3, tint: Vec3, kind: f32) {
        let base = [a, a.with_x(b.x), b.with_y(a.y), a.with_z(b.z)];
        let lid = base.map(|v| v.with_y(b.y));
        self.face([lid[0], lid[2], lid[1]], tint, kind);
        self.face([lid[0], lid[3], lid[2]], tint, kind);
        if a.y == b.y {
            return;
        }
        for j in 0..4 {
            let k = (j + 1) % 4;
            self.face([base[j], lid[j], lid[k]], tint * 0.76, kind);
            self.face([base[j], lid[k], base[k]], tint * 0.76, kind);
        }
    }
    fn steps_below(&mut self, door: Vec2) {
        let top = cave::top(door);
        for i in 0..16 {
            let z = 0.25 * i as f32;
            let h = cave::tread(door, z + 0.125);
            let tint = rgb(0x978c85) * (0.86 + 0.24 * rand(i + 752));
            let shade = if self.underground {
                1.
            } else {
                1. - (z / 4.).powi(2) * 0.95
            };
            let split = (rand(173 + i) - 0.5) * 1.38;
            for (x, end, light) in [(-HALF, split, 1.), (split, HALF, 0.86)] {
                self.cut_stone(
                    pos(top + vec2(x, -z - 0.25), FLOOR - 0.03),
                    pos(top + vec2(end, -z), h),
                    tint * (shade * light),
                    STONE,
                );
            }
            self.cut_stone(
                pos(top - vec2(HALF, z + 0.253), h - 0.038),
                pos(top + vec2(HALF, -z - 0.218), h + 0.005),
                tint * (shade * 0.42),
                STONE,
            );
        }
        for sign in [-1., 1.] {
            let side = top + Vec2::X * sign * (HALF + 0.15);
            for i in 0..5 {
                let z = 0.8 * i as f32;
                let a = side - vec2(0.15, z + 0.8);
                let b = side + vec2(0.15, -z);
                self.cut_stone(
                    pos(a, FLOOR),
                    pos(b, cave::tread(door, z) + 0.24),
                    rgb(0x776b69),
                    STONE,
                );
            }
        }
        if self.underground {
            let crest = cave::tread(door, 0.);
            // The masonry is visible from the other side of the stairs.
            let stone = rgb(0x706371);
            for row in 0..8 {
                let low = FLOOR + (crest - FLOOR) * row as f32 / 8.;
                let high = FLOOR + (crest - FLOOR) * (row + 1) as f32 / 8.;
                let mut x = -HALF;
                for i in 0..6 {
                    let k = seed(top) + row * 79 + i * 7;
                    let mut end = x + 0.54 + 0.57 * rand(k);
                    if end > HALF - 0.32 {
                        end = HALF;
                    }
                    self.cut_stone(
                        pos(top + vec2(x, 0.), low + 0.014),
                        pos(top + vec2(end - 0.018, 0.23 + 0.10 * rand(k + 1)), high),
                        stone * (0.76 + 0.42 * rand(k + 2)),
                        STONE,
                    );
                    if end == HALF {
                        break;
                    }
                    x = end;
                }
            }
            for sign in [-1., 1.] {
                let end = top + vec2(sign * (HALF + 0.13), 0.15);
                let key = seed(end);
                self.outcrop(end, 0.52, crest - FLOOR + 0.42, key, stone);
                self.outcrop(
                    end + vec2(-sign * 0.33, 0.16),
                    0.46,
                    1.23,
                    key + 7,
                    stone * 0.84,
                );
                for i in 0..5 {
                    let k = key + i * 113;
                    let a = end - vec2(sign * 1.63 * rand(k), -0.26);
                    self.outcrop(a, 0.09 + 0.26 * rand(k + 4), 0.48 * rand(k + 2), k, stone);
                }
                let toe = end - Vec2::Y * 3.89;
                self.outcrop(toe, 0.35, 1.1, key + 21, stone);
                let lamp = pos(toe, FLOOR + 1.11);
                self.mote(lamp, 0.112, rgb(0xffda72), 1.);
                self.halo(lamp, 0.73, vec3(1., 0.46, 0.12).extend(0.48));
                self.glow(toe, toe, vec3(0.77, 0.34, 0.11), 2.6);
            }
            self.glow(top - Vec2::X, top + Vec2::X, vec3(0.74, 0.44, 0.19), 3.4);
        }
    }
    pub(super) fn mine(&mut self) {
        for door in cave::mouths() {
            if !self.shows(door, 6., 5.) {
                continue;
            }
            self.steps_below(door);
            if door != MINE {
                continue;
            }
            let p = |x, y, z| pos(MINE + vec2(x, z), y);
            self.cut_stone(p(-2., 0., -3.), p(2., 3.2, -2.5), rgb(0x1a171c), 1.);
            self.cut_stone(p(-2., 2.66, -2.5), p(2., 3.2, 1.5), rgb(0x4c433f), 1.);
            for sign in [-1., 1.] {
                let x = sign * 1.78;
                self.cut_stone(
                    p(x - 0.23, 0., -2.5),
                    p(x + 0.23, 2.7, 1.49),
                    rgb(0x655451),
                    1.,
                );
                for i in 0..3 {
                    let z = 1.45 - i as f32 * 1.85;
                    let c = rgb(0x85583c);
                    self.log(p(x, 0., z), p(x, 2.8, z), 0.26, 0.22, c);
                    self.log(p(x, 1.68, z), p(x * 0.50, 2.72, z), 0.14, 0.15, c * 0.85);
                    if sign > 0. {
                        self.log(p(-2.2, 2.84, z), p(2.2, 2.84, z), 0.28, 0.26, c * 1.12);
                    }
                }
                for i in 0..11 {
                    let k = 573 + 19 * i;
                    let a = p(
                        sign * (2. + rand(k) * 0.22),
                        2.5 * rand(k + 1) - 0.4,
                        1.1 - rand(k + 2) * 3.7,
                    );
                    self.cobble(a, 0.72, 1.16, k, rgb(0x72675b));
                }
            }
            for i in 0..5 {
                self.cobble(
                    p(i as f32 - 2., 2.79, -0.7),
                    1.42,
                    0.7 + rand(i) * 0.4,
                    237 + i,
                    rgb(0x686368),
                );
            }
        }
    }

    pub(super) fn cavern(&mut self, state: &Snapshot, extent: f32) {
        let me = state.self_of(state.you()).at;
        let far = extent + 5.;
        let close = |a: Vec2, b: Vec2| me.distance_squared(me.clamp(a, b)) <= far * far;
        let gate = me.distance(GATE) < far + 22.;
        let under = if gate { DEEP } else { FLOOR } - 0.14;
        self.cut_stone(
            pos(me - far, under),
            pos(me + far, under),
            rgb(0x100e1a),
            STONE,
        );
        for &(a, b) in &PLAN.ground {
            if !close(a, b) {
                continue;
            }
            self.cave_floor(a, b, me, far);
        }
        self.glow(me, me, vec3(0.195, 0.137, 0.097), 5.8);
        let mut lamps: Vec<Vec2> = TERRAIN.lamps.clone();
        lamps.retain(|p| p.distance(me) < far + 3.);
        lamps.sort_by(|a, b| a.distance_squared(me).total_cmp(&b.distance_squared(me)));
        for p in lamps.into_iter().take(4) {
            self.glow(p, p, vec3(0.80, 0.42, 0.15), 3.9);
        }
        if gate {
            self.gorge(me, far);
        }
        self.buried(me, far);
        let teal = vec3(0.095, 0.59, 0.51);
        let mut lights = vec![];
        for &(a, b) in &PLAN.walls {
            if !close(a, b) {
                continue;
            }
            let mut p = a + 0.25;
            while p.x < b.x {
                if p.distance_squared(me) <= far * far {
                    let k = seed(p);
                    let height = 0.61 + 1.65 * rand(k);
                    let r = 0.58 + 0.35 * rand(k + 1);
                    let (_, dark, pale) = blend(p);
                    let tint = dark.lerp(pale, rand(k + 2));
                    self.outcrop(p, r, height, k, tint);
                    self.behind(p, k, tint);
                    if rand(k + 3) < 0.14 {
                        let p = p + circle(6.28 * rand(k + 4)) * r * 0.76;
                        self.outcrop(p, 0.3, 0.48, k + 6, tint * 0.64);
                    }
                    if rand(k + 7) < 0.066 {
                        let places = [Vec2::Y, Vec2::X, -Vec2::Y, -Vec2::X];
                        if let Some(foot) = places
                            .into_iter()
                            .map(|d| p + d * r)
                            .find(|&q| PLAN.under(q))
                        {
                            let light = match cave::look(foot) {
                                Look::Ember => self.embers(foot, k),
                                Look::Ice => self.ice_teeth(foot, k),
                                Look::Crypt | Look::Tomb => self.candles(foot, k),
                                _ => {
                                    self.fungi(foot, k);
                                    teal
                                }
                            };
                            lights.push((foot, light));
                        }
                    }
                }
                p.x += 0.5;
            }
        }
        if me.distance(POOL) < far + 7. {
            self.pool_below();
        }
        for door in cave::mouths().filter(|m| m.distance(me) < far + 4.) {
            self.steps_below(door);
        }
        if me.distance(HALL) < far + 32. {
            self.silk(me, far);
        }
        if let Some(play) = &state.play {
            lights.extend(
                play.plants
                    .iter()
                    .filter(|p| p.lift < 0. && p.gone.is_none() && p.at.distance(me) < far)
                    .map(|p| (p.at, teal)),
            );
        }
        let off = |l: &(Vec2, Vec3)| l.0.distance_squared(me);
        lights.sort_by(|a, b| off(a).total_cmp(&off(b)));
        for (p, light) in lights.into_iter().take(6) {
            self.glow(p, p, light, 3.55);
        }
    }
    /// A strip of the floor in pieces, each corner in the color of its place.
    fn cave_floor(&mut self, a: Vec2, b: Vec2, me: Vec2, far: f32) {
        let gorge = (a.y - GATE.y).abs() < 22. && a.x < GATE.x + 22. && b.x > GATE.x - 22.;
        let long = if gorge { cave::PITCH } else { 2. };
        let mut x = a.x;
        while x < b.x {
            let end = (((x / long).floor() + 1.) * long).min(b.x);
            let (low, high) = (vec2(x, a.y), vec2(end, b.y));
            x = end;
            let middle = (low + high) / 2.;
            if middle.distance_squared(me) > (far + 2.).powi(2) {
                continue;
            }
            let drop = if gorge { cave::drop(middle) } else { 0. };
            if drop > 0. && drop < DROP {
                // Two steps to a cell.
                let (tint, ..) = blend(middle);
                for i in 0..2 {
                    let z = low.y + 0.25 * i as f32;
                    let h = FLOOR - cave::drop(vec2(middle.x, z + 0.125));
                    let worn = 0.86 + 0.2 * rand(seed(vec2(0., z)) + i);
                    self.cut_stone(
                        pos(vec2(low.x, z), DEEP),
                        pos(vec2(high.x, z + 0.25), h),
                        rgb(0x6d7680) * tint * worn,
                        STONE,
                    );
                }
                continue;
            }
            let h = FLOOR - drop;
            let q = [low, vec2(high.x, low.y), high, vec2(low.x, high.y)];
            let deep = if drop > 0. {
                vec3(0.5, 0.66, 0.78)
            } else {
                Vec3::ONE
            };
            let tint = |p: Vec2| (blend(p).0 * deep).extend(1.);
            let v = q.map(|p| Vertex::new(pos(p, h), tint(p), FLAT, 0., 0., 0.));
            self.solid.extend([0, 2, 1, 0, 3, 2].map(|i| v[i]));
        }
    }
    /// The walls of the gorge, its lake and the water that falls into it.
    fn gorge(&mut self, me: Vec2, far: f32) {
        for &(at, floor) in &PLAN.rims {
            if at.distance_squared(me) > far * far {
                continue;
            }
            let k = seed(at);
            let (_, dark, pale) = blend(at);
            let tint = dark.lerp(pale, rand(k + 2));
            let half = cave::PITCH / 2.;
            self.cut_stone(
                pos(at - half, DEEP),
                pos(at + half, floor),
                tint * 0.8,
                STONE,
            );
            if cave::on_bridge(at) {
                continue;
            }
            let up = floor - DEEP;
            let low = (0..8).map(|i| circle(i as f32 * TAU / 8.));
            let low = low.filter(|d| cave::drop(at + *d * 0.7) > FLOOR - floor + 0.5);
            let low = low.sum::<Vec2>().normalize_or_zero();
            // Rough rock on the side of the drop, and loose stones along the edge above it.
            let size = 0.34 + 0.2 * rand(k + 1);
            let high = up * (0.55 + 0.42 * rand(k));
            self.outcrop_from(at + low * 0.32, DEEP, size, high, k, tint * 1.15);
            let size = 0.2 + 0.14 * rand(k + 4);
            let high = 0.2 + 0.3 * rand(k + 5);
            self.outcrop_from(at - low * 0.05, floor, size, high, k + 7, pale * 1.1);
        }
        let point = |p: Vec2| {
            let edge = cave::lake(p);
            Vertex::new(
                pos(p, DEEP + 0.018),
                Vec3::ONE.extend(1.),
                WATER,
                edge,
                0.,
                0.,
            )
        };
        for z in -34..-6 {
            for x in -18..18 {
                let a = GATE + vec2(x as f32, z as f32) * 0.5;
                if cave::lake(a + 0.25) < -0.6 {
                    continue;
                }
                let q = [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y].map(|d| point(a + d * 0.5));
                self.solid.extend([0, 1, 2, 2, 3, 0].map(|i| q[i]));
            }
        }
        // The fall comes over the north end, in front of the rock.
        let foot = GATE - Vec2::Y * 13.6;
        for (from, to, z, top) in [
            (-1.6, 1.35, -0.38, 1.42),
            (1.5, 2.8, -0.9, 0.05),
            (-3.1, -1.8, -0.9, 0.05),
        ] {
            let mut last: Option<[Vertex; 2]> = None;
            for i in 0..=7 {
                let t = i as f32 / 7.;
                let h = DEEP + (FLOOR + top - DEEP) * t;
                let bend = z + 0.55 * (1. - t * t);
                let now = [(from, 0.), (to, 1.)].map(|(x, u)| {
                    let at = pos(foot + vec2(x, bend), h);
                    Vertex::new(at, Vec3::ONE.extend(1.), FALL, u, 0., h)
                });
                let now = now.map(|mut v| {
                    v.ink[1] = h;
                    v
                });
                if let Some([a, b]) = last {
                    self.solid.extend([a, b, now[1], now[1], now[0], a]);
                }
                last = Some(now);
            }
            // The brook above it runs out of the rock.
            if let Some([a, b]) = last.filter(|_| top > 1.) {
                let back = [(from - 0.25, 0.), (to + 0.2, 1.)].map(|(x, u)| {
                    let at = pos(foot + vec2(x, z - 2.7), FLOOR + top + 0.2);
                    Vertex::new(at, Vec3::ONE.extend(1.), FALL, u, a.ink[1] + 2.7, 0.)
                });
                self.solid.extend([a, b, back[1], back[1], back[0], a]);
            }
        }
        for i in 0..9 {
            let t = (self.time * 0.36 + rand(i * 7 + 3)).fract();
            let at = foot + vec2(6. * rand(i * 13 + 1) - 3., 0.8 + 0.6 * rand(i + 40));
            let mist = vec3(0.34, 0.66, 0.72).extend(0.15 * (1. - t) * (t * 6.).min(1.));
            self.halo(pos(at, DEEP + 0.2 + 1.1 * t), 0.5 + 1.1 * t, mist);
        }
        let shine = vec3(0.045, 0.36, 0.42);
        self.glow(foot + vec2(-2., 4.), foot + vec2(2., 4.), shine, 6.5);
    }
    /// What stands below. It is lit like the rock around it.
    #[cfg(feature = "native")]
    fn buried(&mut self, me: Vec2, far: f32) {
        // Whoever walks under the bridge must be seen: then only its feet stay.
        let low = self.base < FLOOR - 0.6;
        for m in &TERRAIN.buried {
            if m.at.distance(me) > far + m.radius() {
                continue;
            }
            let over = m.at.distance(GATE) < 1.;
            let foot = pos(m.at, cave::ground(m.at, FLOOR));
            let turn = glam::Quat::from_rotation_y(m.turn);
            for face in Self::model(*m) {
                if over && low && face.corners.iter().any(|v| v.y > -0.9) {
                    continue;
                }
                let p = face.corners.map(|v| foot + turn * v * m.size);
                self.face(p, face.color, if face.glow { PLAIN } else { STONE });
            }
        }
    }
    #[cfg(not(feature = "native"))]
    fn buried(&mut self, _: Vec2, _: f32) {}
    /// Bigger rocks behind the wall, darker with every row, so that it does not end in a line.
    fn behind(&mut self, p: Vec2, k: usize, tint: Vec3) {
        let ways = (0..8).map(|i| circle(i as f32 * TAU / 8.));
        let out: Vec2 = ways.filter(|d| PLAN.under(p + *d)).map(|d| -d).sum();
        let Some(out) = out.try_normalize() else {
            return;
        };
        for (i, (away, size, dim, often)) in [
            (1.15, 0.85, 0.50, 0.42),
            (2.5, 1.25, 0.26, 0.22),
            (4.1, 1.6, 0.12, 0.13),
        ]
        .into_iter()
        .enumerate()
        {
            let k = k + 211 * (i + 1);
            let at = p + out * away + circle(rand(k + 3) * TAU) * 0.3;
            let mut near = (0..8).map(|j| circle(j as f32 * TAU / 8.) * (size + 0.4));
            if rand(k) > often || PLAN.under(at) || near.any(|d| PLAN.under(at + d)) {
                continue;
            }
            // Rock in the south of a passage would hide it.
            let high = if out.y > 0.3 {
                0.7
            } else {
                1.5 + 0.5 * i as f32
            };
            self.outcrop(at, size, high * (0.8 + 0.6 * rand(k + 5)), k, tint * dim);
        }
    }
    /// Cracks in the ground with fire under them.
    fn embers(&mut self, p: Vec2, k: usize) -> Vec3 {
        let heat = 0.8 + 0.2 * (self.time * 1.7 + rand(k) * 9.).sin();
        for i in 0..6 {
            let j = k + i * 17;
            let way = circle(i as f32 * 1.05 + rand(j) * 0.7);
            let (a, b) = (p + way * 0.09, p + way * (0.32 + 0.4 * rand(j + 1)));
            let side = way.perp() * (0.035 + 0.04 * rand(j + 2));
            let h = FLOOR + 0.016;
            let c = rgb(0xff7a2a).lerp(rgb(0xffc252), rand(j + 3)) * heat;
            self.face([pos(a - side, h), pos(a + side, h), pos(b, h)], c, PLAIN);
        }
        self.outcrop(p, 0.13, 0.12, k, rgb(0x33232a));
        self.halo(
            pos(p, FLOOR + 0.12),
            0.8,
            vec3(1., 0.32, 0.08).extend(0.2 * heat),
        );
        vec3(0.78, 0.23, 0.055) * heat
    }
    /// Clear ice that grows out of the rock.
    fn ice_teeth(&mut self, p: Vec2, k: usize) -> Vec3 {
        for i in 0..5 {
            let j = k + i * 19;
            let foot = pos(p + circle(i as f32 * 2.4) * 0.3 * rand(j + 9), FLOOR - 0.03);
            let lean = circle(rand(j + 1) * TAU) * 0.2;
            let (r, h) = (0.06 + 0.07 * rand(j + 2), 0.3 + 0.75 * rand(j + 3));
            let tip = foot + pos(lean, h);
            let ring = |n: usize| foot + pos(circle(n as f32 * TAU / 5. + rand(j)) * r, 0.);
            for n in 0..5 {
                let (a, b) = (ring(n), ring(n + 1));
                let (c, d) = (a + pos(lean, h) * 0.7, b + pos(lean, h) * 0.7);
                let tint = rgb(0x8fd0ec) * (0.38 + 0.13 * ((n * 2) % 5) as f32);
                self.face([a, b, c], tint, PLAIN);
                self.face([c, b, d], tint, PLAIN);
                self.face([c, d, tip], tint * 1.35, PLAIN);
            }
        }
        self.halo(pos(p, FLOOR + 0.3), 0.9, vec3(0.3, 0.68, 1.).extend(0.13));
        vec3(0.17, 0.42, 0.62)
    }
    fn candles(&mut self, p: Vec2, k: usize) -> Vec3 {
        for i in 0..4 {
            let j = k + i * 23;
            let at = p + circle(i as f32 * 1.9 + rand(j)) * (0.08 + 0.16 * rand(j + 1));
            let h = 0.09 + 0.22 * rand(j + 2);
            let wax = rgb(0xcfc3a4);
            self.cut_stone(
                pos(at - 0.035, FLOOR),
                pos(at + 0.035, FLOOR + h),
                wax,
                STONE,
            );
            let sway = 0.8 + 0.2 * (self.time * 6. + rand(j) * 40.).sin();
            self.mote(pos(at, FLOOR + h + 0.06), 0.035 * sway, rgb(0xffcf72), 0.9);
        }
        self.halo(pos(p, FLOOR + 0.3), 0.7, vec3(1., 0.52, 0.16).extend(0.2));
        vec3(0.62, 0.34, 0.12)
    }
    fn outcrop(&mut self, at: Vec2, size: f32, height: f32, k: usize, color: Vec3) {
        self.outcrop_from(at, FLOOR, size, height, k, color);
    }
    fn outcrop_from(&mut self, at: Vec2, foot: f32, size: f32, height: f32, k: usize, color: Vec3) {
        let tilt = circle(rand(k + 89) * TAU) * size * 0.42;
        let top = pos(at + tilt, foot + height);
        let ring = |i: usize| {
            let i = i % 6;
            let turn = (i as f32 + rand(k + 10) * 0.8) * TAU / 6.;
            let d = circle(turn) * size * (0.88 + 0.22 * rand(k + i * 31));
            [
                pos(at + d, foot - 0.2),
                pos(
                    at + 0.78 * d + tilt * 0.4,
                    foot + height * (0.48 + rand(k + 11 + i) * 0.37),
                ),
            ]
        };
        for j in 0..6 {
            let ([a, b], [c, d]) = (ring(j), ring(j + 1));
            self.face([a, b, c], color * 0.59, STONE);
            self.face([c, b, d], color * 0.72, STONE);
            self.face([b, top, d], color, STONE);
        }
    }
    fn fungi(&mut self, p: Vec2, k: usize) {
        for i in 0..5 {
            let j = k + i * 13;
            let root = pos(
                p + circle(i as f32 * 2.4) * (0.36 * rand(j + 9)),
                FLOOR - 0.025,
            );
            let s = 0.07 + 0.117 * rand(j);
            let hat = root + vec3(0.04, s * 2.2, -0.05);
            let rim = |n: usize| hat + pos(circle(n as f32 * TAU / 6.) * s, 0.);
            for n in 0..6 {
                let (a, b) = (rim(n), rim(n + 1));
                self.face(
                    [a, b, hat + UP * s * 0.74],
                    rgb(0x7af2cd) * (0.66 + 0.34 * rand(j + n)),
                    LIGHT,
                );
                self.face([a, b, hat - UP * s * 0.25], rgb(0x2c9680), LIGHT);
                self.face(
                    [root, hat + (a - hat) * 0.27, hat + (b - hat) * 0.27],
                    rgb(0x91b0a9),
                    STONE,
                );
            }
        }
        self.halo(
            pos(p, FLOOR + 0.2),
            0.84,
            vec3(0.1, 0.68, 0.56).extend(0.17),
        );
    }
    fn pool_below(&mut self) {
        let point = |p| {
            Vertex::new(
                pos(p, FLOOR + 0.018),
                Vec3::ONE.extend(1.),
                WATER,
                cave::edge(p),
                0.,
                0.,
            )
        };
        for z in -10..10 {
            for x in -13..13 {
                let a = POOL + vec2(x as f32, z as f32) * 0.5;
                let q = [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y].map(|d| point(a + d * 0.5));
                if q.iter().any(|v| v.ink[0] > 0.) {
                    self.solid.extend([0, 1, 2, 2, 3, 0].map(|i| q[i]));
                }
            }
        }
        for i in 0..54 {
            let k = i * 127 + 236;
            let unit = circle(rand(k) * TAU);
            let p = POOL + unit * vec2(1.3, 1.) * (4.33 + 0.48 * rand(k + 1));
            let size = 0.046 + 0.23 * rand(k + 2).powi(2);
            self.outcrop(p, size * 1.36, size, k, rgb(0x5f747c));
        }
        self.glow(
            POOL - Vec2::X * 2.,
            POOL + Vec2::X * 2.,
            vec3(0.035, 0.26, 0.42),
            6.,
        );
    }
    fn silk(&mut self, me: Vec2, far: f32) {
        for i in 0..25 {
            let d = circle(i as f32 * TAU / 25.);
            let key = i * 91 + 4371;
            let center = HALL + d * (26.7 + rand(key) * 2.23);
            if me.distance(center) > far + 6. {
                continue;
            }
            let up = pos(
                center + d.perp() * (rand(key + 2) - 0.5),
                FLOOR + 0.47 + 0.52 * rand(key + 1),
            );
            let c = vec3(0.46, 0.57, 0.82).extend(0.22 + 0.21 * rand(key + 7));
            let strand = |n: usize| {
                let n = n % 11;
                let v = circle(n as f32 * TAU / 11. + rand(key + n) * 0.17)
                    * (0.71 + 0.43 * rand(key + n * 11));
                pos(
                    center + d.perp() * v.x * 3.7 + d * v.y * 2.6,
                    FLOOR + 0.05 + (0.5 + v.y * 0.5) * 1.9,
                )
            };
            for n in 0..11 {
                let (a, b) = (strand(n), strand(n + 1));
                self.line(up, a, 0.013, c);
                for j in 1..=5 {
                    if j > 2 && rand(key + n * 37 + j) < 0.17 {
                        continue;
                    }
                    let f = j as f32 * 0.15;
                    let mid = up.lerp((a + b) * 0.5, f * 0.91) - UP * f * 0.09;
                    self.line(up.lerp(a, f), mid, 0.008, c);
                    self.line(up.lerp(b, f), mid, 0.008, c);
                }
            }
        }
    }
}
