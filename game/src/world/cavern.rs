//! A cut through the rock at the same places as the underground walls.
use crate::{
    draw::*,
    sim::Snapshot,
    terrain::{
        TERRAIN,
        cave::{self, DROP, FLOOR, GATE, HALF, Look, MINE, PLAN, POOL},
    },
    world::kept::Patch,
};
use glam::{Vec2, Vec3, vec2, vec3};
use rock::{LIGHTS, ROCK, Source, TILE};
use std::f32::consts::TAU;

mod crag;
mod form;
mod ground;
mod rock;
mod silk;
mod slabs;
mod stone;
mod weave;

const STONE: f32 = 180.;
const WATER: f32 = 181.;
const LIGHT: f32 = 182.;
const FALL: f32 = 183.;
/// Shines by itself.
const PLAIN: f32 = 184.;
/// Rock that no light reaches.
const NIGHT: Vec3 = Vec3::new(0.0052, 0.0044, 0.0103);
/// The bottom of the gorge.
const DEEP: f32 = FLOOR - DROP;

/// The dark and the pale tone of a region's stone.
fn paint(look: Look) -> (Vec3, Vec3) {
    let (dark, pale) = match look {
        Look::Burrow => (0x7d5c45, 0xa9835c),
        Look::Cove => (0x4f6468, 0x9a9484),
        Look::Mine => (0x6a4c38, 0x92704f),
        Look::Cinder => (0x383038, 0x6c5f60),
        Look::Ember => (0x4a3034, 0x7a4a42),
        Look::Web => (0x4a4159, 0x5d5c78),
        Look::Pool => (0x3d6168, 0x6f9a98),
        Look::Deep => (0x4c566e, 0x6d8292),
        Look::Ice => (0x5f7a95, 0x88a8bd),
        Look::Snow => (0x7b8393, 0xa3a9b2),
        Look::Yard => (0x74767c, 0xb0aca0),
        Look::Quarry => (0xa39276, 0xe0cea8),
        Look::River => (0x5e4c44, 0xa08a74),
        Look::Fungus => (0x35474c, 0x56705f),
        Look::Camp => (0x5c4a3a, 0x8c7050),
        Look::Sink => (0x4c5650, 0x72785f),
        Look::Tomb => (0x73563a, 0xa07c50),
    };
    (rgb(dark), rgb(pale))
}
/// Lamps that masons left burning in the quarry. Away from them it is dark.
const WORK: [Vec2; 4] = [
    vec2(-500.6, -229.6),
    vec2(-511.2, -230.2),
    vec2(-491., -231.8),
    vec2(-505., -247.),
];
fn worked(p: Vec2) -> f32 {
    let near = WORK.iter().map(|l| p.distance(*l)).fold(f32::MAX, f32::min);
    let t = (1. - (near - 2.) / 9.5).clamp(0., 1.);
    0.26 + 0.52 * t * t * (3. - 2. * t)
}
/// The same where one part goes over into the next.
fn blend(p: Vec2) -> (Vec3, Vec3) {
    cave::looks(p).fold((Vec3::ZERO, Vec3::ZERO), |sum, (look, share)| {
        let one = paint(look);
        let share = match look {
            Look::Quarry => share * worked(p),
            _ => share,
        };
        (sum.0 + one.0 * share, sum.1 + one.1 * share)
    })
}

/// The spring in the unicorn hollow.
const SPRING: Vec2 = vec2(206.6, -188.2);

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
        let gate = me.distance(GATE) < far + 22.;
        let under = if gate { DEEP } else { FLOOR } - 0.14;
        self.cut_stone(
            pos(me - far - 8., under),
            pos(me + far + 8., under),
            NIGHT,
            STONE,
        );
        self.glow(me, me, vec3(0.195, 0.137, 0.097), 5.8);
        self.main_lights(me, far);
        let mut lamps: Vec<Vec2> = TERRAIN.lamps.clone();
        lamps.retain(|p| p.distance(me) < far + 3.);
        lamps.sort_by(|a, b| a.distance_squared(me).total_cmp(&b.distance_squared(me)));
        for p in lamps.into_iter().take(4) {
            self.glow(p, p, vec3(0.80, 0.42, 0.15), 3.9);
        }
        if gate {
            self.gorge();
        }
        self.cave_tiles(state);
        if me.distance(POOL) < far + 7. {
            self.pool_below();
        }
        if me.distance(SPRING) < far + 4. {
            self.spring();
        }
        for (at, size) in super::weather::SANDS.iter() {
            if at.distance(me) < far + 7. {
                self.sand(*at, *size);
            }
        }
        for door in cave::mouths().filter(|m| m.distance(me) < far + 4.) {
            self.steps_below(door);
        }
        if let Some(play) = &state.play {
            let plants = play.plants.iter();
            let near =
                plants.filter(|p| p.lift < 0. && p.gone.is_none() && p.at.distance(me) < far);
            let mut near: Vec<Vec2> = near.map(|p| p.at).collect();
            near.sort_by(|a, b| a.distance_squared(me).total_cmp(&b.distance_squared(me)));
            for p in near.into_iter().take(3) {
                self.glow(p, p, vec3(0.04, 0.20, 0.17), 1.2);
            }
        }
    }
    /// The nearest main lights, with what shines there.
    fn main_lights(&mut self, me: Vec2, far: f32) {
        let mut near: Vec<_> = LIGHTS.iter().enumerate().collect();
        let off = |l: &rock::Light| (l.0.distance(me).min(l.1.distance(me)) - l.3).max(0.);
        near.retain(|(_, l)| off(l) < far);
        near.sort_by(|a, b| off(a.1).total_cmp(&off(b.1)));
        for (i, &(a, b, color, reach, source)) in near.into_iter().take(6) {
            let key = i * 911 + 37;
            let mut light = color;
            for (j, p) in [a, b].into_iter().enumerate().take(1 + usize::from(a != b)) {
                let k = key + j * 53;
                match source {
                    Source::Thing => {}
                    Source::Embers => light = self.embers(p, k) * 1.2,
                    Source::Ice => _ = self.ice_teeth(p, k),
                    Source::Fungi => self.fungi(p, k),
                    Source::Day => self.day(p, k),
                }
            }
            self.glow(a, b, light, reach);
        }
    }
    /// Day that falls through a hole.
    fn day(&mut self, p: Vec2, k: usize) {
        for i in 0..6 {
            let t = i as f32 / 5.;
            let at = p + vec2(0.4, 0.25) * t + circle(rand(k + i) * TAU) * 0.15;
            let c = vec3(0.70, 0.76, 0.74).extend(0.075);
            self.halo(pos(at, FLOOR + 0.4 + 2.6 * t), 1.7 - 0.9 * t, c);
        }
    }
    /// Floor and rock in tiles that are built once.
    fn cave_tiles(&mut self, state: &Snapshot) {
        let low = self.base < FLOOR - 0.6;
        let (side, eye) = rock::side(flat(self.cam.eye).normalize_or(Vec2::Y));
        let here = rock::tile(self.cam.center);
        let far = (self.cam.width / TILE).ceil() as i32 + 1;
        let mut kept = std::mem::take(&mut self.world.cave);
        let mut ahead = None;
        for z in here.1 - far..=here.1 + far {
            for x in here.0 - far..=here.0 + far {
                let middle = (vec2(x as f32, z as f32) + 0.5) * TILE;
                let sees = |more: f32| self.shows(middle, TILE * 0.71 + 5. + more, 3.);
                if !sees(0.) {
                    // One tile a frame is made before it comes into sight.
                    if ahead.is_none() && sees(9.) && !kept.contains_key(&(x, z, side)) {
                        ahead = Some((x, z));
                    }
                    continue;
                }
                for id in [(x, z, -1), (x, z, side)] {
                    let mut patch = (kept.remove(&id)).unwrap_or_else(|| self.cave_tile(id, eye));
                    self.patch(state, &mut patch);
                    kept.insert(id, patch);
                }
            }
        }
        if let Some((x, z)) = ahead {
            for id in [(x, z, -1), (x, z, side)] {
                let patch = (kept.remove(&id)).unwrap_or_else(|| self.cave_tile(id, eye));
                kept.insert(id, patch);
            }
        }
        if kept.len() > 260 {
            let sent = &mut self.kept;
            kept.retain(|id, patch| {
                let near = (id.0 - here.0).abs().max((id.1 - here.1).abs()) <= far;
                let stays = near && (id.2 < 0 || id.2 == side);
                if !stays {
                    sent.drop(patch.sent.take().map(|s| s.0));
                }
                stays
            });
        }
        self.world.cave = kept;
        self.bridge(low);
    }
    /// The floor of a tile with what stands on it, or its rock for one direction of the eye.
    fn cave_tile(&mut self, id: (i32, i32, i32), eye: Vec2) -> Patch {
        let first = self.solid.len();
        if id.2 < 0 {
            let low = vec2(id.0 as f32, id.1 as f32) * TILE;
            self.cave_floor(low);
            self.shelves(id);
            self.benches(id);
            let kinds = ground::kinds(low, TILE);
            if !kinds.is_empty() {
                let ground = slabs::Ground::new(low, TILE);
                for kind in kinds {
                    self.slabs(low, TILE, &ground, kind);
                    self.strewn(low, &ground, kind);
                }
            }
            self.buried(id);
        } else {
            for &i in ROCK.tiles.get(&(id.0, id.1)).into_iter().flatten() {
                self.cave_crag(i, &ROCK.blocks[i].crag, eye);
            }
            self.cave_heart((id.0, id.1), eye);
            self.ropes((id.0, id.1), eye);
            self.caught((id.0, id.1), eye);
        }
        Patch::new(self.solid.split_off(first), vec![])
    }
    /// A face with a color at each corner that looks toward `way`.
    fn plane(&mut self, p: [Vec3; 4], c: [Vec3; 4], way: Vec3, kind: f32) {
        let turned = (p[2] - p[0]).cross(p[3] - p[1]).dot(way) < 0.;
        let order = if turned {
            [0, 2, 1, 0, 3, 2]
        } else {
            [0, 1, 2, 0, 2, 3]
        };
        let v = |i: usize| Vertex::new(p[i], c[i].extend(1.), kind, 0., 0., 0.);
        self.solid.extend(order.map(v));
    }
    /// The floor of the tile that begins at `from`.
    fn cave_floor(&mut self, from: Vec2) {
        let n = TILE as usize / 2;
        let step = cave::PITCH;
        for i in 0..n * n {
            let low = from + vec2((i % n) as f32, (i / n) as f32) * 2.;
            let cells = (0..16).map(|k| low + (vec2((k % 4) as f32, (k / 4) as f32) + 0.5) * step);
            let whole = cells.clone().all(|p| PLAN.under(p));
            let level =
                (0..9).all(|i| cave::drop(low + vec2((i % 3) as f32, (i / 3) as f32)) == 0.);
            if whole && level {
                self.bare_floor(low);
                continue;
            }
            // The floor goes on under the new rock, whose foot is not as square as the plan.
            let beside = |p: Vec2| {
                let mut round = (0..16).map(|i| {
                    let far = step * (1 + i / 8) as f32;
                    p + circle(i as f32 * TAU / 8.) * far
                });
                cave::drop(p) == 0. && round.any(|q| PLAN.under(q))
            };
            for p in cells.filter(|p| PLAN.under(*p) || beside(*p)) {
                self.cave_cell(p);
            }
        }
        let inside = |p: Vec2| rock::tile(p) == rock::tile(from + 1.);
        for &(at, floor) in PLAN.rims.iter().filter(|r| inside(r.0)) {
            self.cave_rim(at, floor);
        }
    }
    /// Half a metre of floor: steps, the bottom of the gorge, or the edge of a shelf.
    fn cave_cell(&mut self, p: Vec2) {
        let half = cave::PITCH / 2.;
        let drop = cave::drop(p);
        if drop > 0. && drop < DROP {
            // Two steps to a cell.
            for i in 0..2 {
                let z = p.y - half + 0.25 * i as f32;
                let h = FLOOR - cave::drop(vec2(p.x, z + 0.125));
                let worn = 0.86 + 0.2 * rand(seed(vec2(0., z)) + i);
                let c = rgb(0x6d7680) * vec3(0.92, 1.12, 1.24) * worn;
                self.cut_stone(
                    pos(vec2(p.x - half, z), DEEP),
                    pos(vec2(p.x + half, z + 0.25), h),
                    c * 0.8,
                    STONE,
                );
                // A pale nose, so that one sees steps from the side too.
                let ahead = cave::drop(vec2(p.x, z + 0.375)) > cave::drop(vec2(p.x, z - 0.125));
                let nose = if ahead { z + 0.16 } else { z };
                let q = [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y].map(|d| {
                    let d = d * vec2(2. * half, 0.09);
                    pos(vec2(p.x - half, nose) + d, h + 0.006)
                });
                self.plane(q, [c * 1.7; 4], UP, STONE);
            }
            return;
        }
        let h = FLOOR - drop;
        let q = [
            vec2(-half, -half),
            vec2(half, -half),
            vec2(half, half),
            vec2(-half, half),
        ];
        let q = q.map(|d| p + d);
        let c = q.map(|p| silk::stone(p) * if drop > 0. { 0.7 } else { 1. });
        self.plane(q.map(|p| pos(p, h)), c, UP, STONE);
    }
    /// The shelf of ice in the hall of the troll: thick plates that broke at their edge.
    fn shelves(&mut self, id: (i32, i32, i32)) {
        for (steps, corners) in cave::shelves() {
            let middle = corners.iter().sum::<Vec2>() / corners.len() as f32;
            if ground::floor(middle) != ground::Floor::Ice || rock::tile(middle) != (id.0, id.1) {
                continue;
            }
            let mut edge = vec![];
            for (i, &a) in corners.iter().enumerate() {
                let b = corners[(i + 1) % corners.len()];
                let n = (a.distance(b) / 1.15).ceil() as usize;
                edge.extend((0..n).map(|k| a.lerp(b, k as f32 / n as f32)));
            }
            let n = edge.len();
            let (_, pale) = blend(middle);
            let (deep, clear, snow) = (
                pale * vec3(0.26, 0.50, 0.66),
                pale * vec3(0.62, 0.92, 1.06),
                pale * vec3(1.42, 1.34, 1.26),
            );
            for step in 0..steps {
                let (low, high) = (
                    FLOOR + 0.35 * step as f32 - 0.02,
                    FLOOR + 0.35 * (step + 1) as f32,
                );
                // Every point has its own way in or out, so no side is straight.
                let at = |i: usize, more: f32| {
                    let i = i % n;
                    let k = seed(edge[i]) + step * 131 + i * 7;
                    let into = (middle - edge[i]).normalize_or_zero();
                    let jag = 0.75 * rand(k + 2).powi(2) - 0.12;
                    let off = 0.95 * step as f32 + jag + 0.42 * rand(k) + more;
                    edge[i] + into * off + into.perp() * 0.5 * (rand(k + 1) - 0.5)
                };
                let up = |i: usize| high + 0.03 * rand(seed(edge[i % n]) + step * 17);
                for i in 0..n {
                    let (a, b) = (at(i, 0.), at(i + 1, 0.));
                    let out = pos((a + b) / 2. - middle, 0.);
                    // Clear ice below, a white rim above.
                    let mid = (low + high) / 2.;
                    let (c, d) = (at(i, -0.07), at(i + 1, -0.07));
                    let q = [pos(a, low), pos(b, low), pos(d, mid), pos(c, mid)];
                    self.plane(q, [deep, deep, clear * 0.7, clear * 0.7], out, STONE);
                    let q = [pos(c, mid), pos(d, mid), pos(b, up(i + 1)), pos(a, up(i))];
                    let tone = 0.8 + 0.4 * rand(seed(a) + 3);
                    self.plane(q, [clear * tone; 4], out, STONE);
                    let (e, f) = (at(i, 0.26), at(i + 1, 0.26));
                    let q = [pos(a, up(i)), pos(b, up(i + 1)), pos(f, high), pos(e, high)];
                    self.plane(q, [snow; 4], UP, STONE);
                    let top = silk::stone(middle) * (1.12 + 0.14 * step as f32);
                    let own = top * (0.86 + 0.28 * rand(seed(b) + i / 2));
                    let q = [
                        pos(e, high),
                        pos(f, high),
                        pos(middle, high),
                        pos(middle, high),
                    ];
                    self.plane(q, [own, own, top, top], UP, STONE);
                    // Cracks run in from the edge, and pieces lie before it.
                    if i % 3 == 0 {
                        let to = e.lerp(middle, 0.35 + 0.4 * rand(seed(e)));
                        let side = (to - e).perp().normalize_or_zero() * 0.03;
                        let h = high + 0.008;
                        let q = [pos(e - side, h), pos(e + side, h), pos(to, h), pos(to, h)];
                        self.plane(q, [clear * 1.25; 4], UP, STONE);
                    }
                    let k = seed(b) + step * 5;
                    let p = b + (b - middle).normalize_or_zero() * (0.2 + 0.4 * rand(k));
                    if step == 0 && rand(k + 1) < 0.55 && PLAN.under(p) && cave::shelf(p) == 0. {
                        self.broken(p, 0.12 + 0.22 * rand(k + 2), (clear * 0.6, clear * 1.5), k);
                    }
                }
            }
        }
    }
    /// The benches of the quarry: sawn blocks that fit their edges.
    fn benches(&mut self, id: (i32, i32, i32)) {
        for (steps, corners) in cave::shelves() {
            let (lo, hi) = corners
                .iter()
                .fold((Vec2::MAX, Vec2::MIN), |(a, b), c| (a.min(*c), b.max(*c)));
            let middle = (lo + hi) / 2.;
            if rock::tile(middle) != (id.0, id.1) || ground::floor(middle) != ground::Floor::Sawn {
                continue;
            }
            for step in 0..steps {
                let (a, b) = (lo + 0.9 * step as f32, hi - 0.9 * step as f32);
                let (low, up) = (FLOOR + 0.35 * step as f32, FLOOR + 0.35 * (step + 1) as f32);
                let n = ((b - a) / vec2(2.3, 1.7))
                    .round()
                    .as_ivec2()
                    .max(glam::IVec2::ONE);
                for i in 0..n.x * n.y {
                    let c = glam::ivec2(i % n.x, i / n.x);
                    let size = (b - a) / n.as_vec2();
                    let p = a + c.as_vec2() * size;
                    let k = seed(p) + step * 77;
                    let tone = silk::stone(p + size / 2.) * (0.98 + 0.42 * rand(k));
                    let off = 0.02 + 0.05 * rand(k + 1);
                    let top = up + 0.004 + 0.02 * rand(k + 2);
                    let corner = |i: usize, off: f32, h: f32| {
                        let d = [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y][i % 4];
                        pos(p + d * size + (0.5 - d) * 2. * off, h)
                    };
                    for i in 0..4 {
                        let q = [
                            corner(i, off, low),
                            corner(i + 1, off, low),
                            corner(i + 1, off, top - 0.05),
                            corner(i, off, top - 0.05),
                        ];
                        let out = (q[0] + q[1]) / 2. - pos(p + size / 2., low);
                        self.plane(q, [tone * 0.72; 4], out, STONE);
                        let rim = [
                            q[3],
                            q[2],
                            corner(i + 1, off + 0.06, top),
                            corner(i, off + 0.06, top),
                        ];
                        self.plane(rim, [tone * 1.28; 4], out + UP, STONE);
                    }
                    let lid = [0, 1, 2, 3].map(|i| corner(i, off + 0.06, top));
                    self.plane(lid, [tone, tone, tone * 0.9, tone * 0.9], UP, STONE);
                }
            }
        }
    }
    /// The edge of the gorge.
    fn cave_rim(&mut self, at: Vec2, floor: f32) {
        let k = seed(at);
        let (dark, pale) = blend(at);
        let tint = dark.lerp(pale, rand(k + 2));
        let half = cave::PITCH / 2.;
        self.cut_stone(
            pos(at - half, DEEP),
            pos(at + half, floor),
            tint * 0.8,
            STONE,
        );
        if cave::on_bridge(at) {
            return;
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
    /// The lake in the gorge and the water that falls into it.
    fn gorge(&mut self) {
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
    /// What stands below in this tile. It is lit like the rock around it.
    #[cfg(feature = "native")]
    fn buried(&mut self, id: (i32, i32, i32)) {
        for m in &TERRAIN.buried {
            if m.at.distance(GATE) < 1. || rock::tile(m.at) != (id.0, id.1) {
                continue;
            }
            self.thing(m, false);
        }
    }
    #[cfg(not(feature = "native"))]
    fn buried(&mut self, _: (i32, i32, i32)) {}
    /// Whoever walks under the bridge must be seen: then only its feet stay.
    #[cfg(feature = "native")]
    fn bridge(&mut self, low: bool) {
        for m in TERRAIN.buried.iter().filter(|m| m.at.distance(GATE) < 1.) {
            if self.shows(m.at, m.radius(), 3.) {
                self.thing(m, low);
            }
        }
    }
    #[cfg(not(feature = "native"))]
    fn bridge(&mut self, _: bool) {}
    #[cfg(feature = "native")]
    fn thing(&mut self, m: &crate::terrain::Landmark, low: bool) {
        let foot = pos(m.at, cave::ground(m.at, FLOOR));
        let turn = glam::Quat::from_rotation_y(m.turn);
        for face in Self::model(*m) {
            if low && face.corners.iter().any(|v| v.y > -0.9) {
                continue;
            }
            let p = face.corners.map(|v| foot + turn * v * m.size);
            self.face(p, face.color, if face.glow { PLAIN } else { STONE });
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
    /// Clear water below the great root.
    fn spring(&mut self) {
        // Metres from the bank, which is as uneven as that of the pool.
        let edge = |p: Vec2| {
            let d = (p - SPRING) / vec2(1.18, 1.);
            let a = d.to_angle();
            2.05 + 0.16 * (3. * a + 1.).sin() + 0.10 * (5. * a).sin() - d.length()
        };
        let point = |p| {
            let h = pos(p, FLOOR + 0.026);
            // The small spring is as deep as the pool.
            Vertex::new(h, Vec3::ONE.extend(1.), WATER, edge(p) * 2.1, -1., 0.)
        };
        const N: i32 = 7;
        for z in -N..N {
            for x in -N..N {
                let a = SPRING + vec2(x as f32, z as f32) * 0.38;
                let q = [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y].map(|d| point(a + d * 0.38));
                if q.iter().any(|v| v.ink[0] > 0.) {
                    self.solid.extend([0, 1, 2, 2, 3, 0].map(|i| q[i]));
                }
            }
        }
        // Wet earth round it, then stones on the bank.
        for i in 0..28 {
            let at = |i: usize, far: f32| {
                let d = circle(i as f32 * TAU / 28.);
                let p = SPRING + d * vec2(1.18, 1.) * 1.9;
                let bank = p + d * edge(p);
                bank + d * far
            };
            let wet = vec3(0.050, 0.046, 0.040);
            let q = [at(i, -0.35), at(i + 1, -0.35), at(i + 1, 0.42), at(i, 0.42)];
            let dry = silk::stone(q[2]) * 0.72;
            self.plane(
                q.map(|p| pos(p, FLOOR + 0.0205)),
                [wet, wet, dry, dry],
                UP,
                STONE,
            );
            let k = i * 127 + 77;
            if rand(k) < 0.72 {
                let size = 0.10 + 0.24 * rand(k + 2).powi(2);
                let c = rgb(0x8c8274) * (0.75 + 0.5 * rand(k + 3));
                self.outcrop(at(i, 0.10 + 0.12 * rand(k + 1)), size * 1.3, size, k, c);
            }
        }
        // It breathes a little, and motes of light rise from it.
        let calm = 0.9 + 0.1 * (self.time * 0.7).sin();
        let shine = vec3(0.16, 0.62, 0.52).extend(0.085 * calm);
        self.halo(pos(SPRING, FLOOR + 0.25), 3.3, shine);
        for i in 0..5 {
            let t = (self.time * 0.09 + rand(i * 7 + 3)).fract();
            let p = SPRING + circle(rand(i * 13) * TAU + t) * (0.4 + 1.3 * rand(i * 5 + 1));
            let glow = (t * 5.).min(1.) * (1. - t);
            self.mote(pos(p, FLOOR + 0.2 + 1.9 * t), 0.035, rgb(0xc4f6d6), glow);
        }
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
            self.outcrop(p, size * 1.36, size, k, rgb(0x7f9c98));
        }
        self.glow(
            POOL - Vec2::X * 2.,
            POOL + Vec2::X * 2.,
            vec3(0.035, 0.26, 0.42),
            6.,
        );
    }
}
