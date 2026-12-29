//! Pines and boulders of the training grounds. `landscape.rs` owns damage, fire and falling.
use crate::{
    draw::*,
    sim::{Actor, Body, Snapshot, Sort, land::Damage},
    world::ground::{PALETTE, Sprig},
    world::kept::Rooted,
    world::landscape::{Facet, split_slab},
};
use glam::{Quat, Vec2, Vec3, vec2};
use std::{collections::HashMap, f32::consts::TAU, sync::Arc};

/// Carved blocks by seed and size.
pub(crate) type Shapes = HashMap<(usize, [u32; 3]), Arc<Vec<Facet>>>;

/// What moves a standing tree: a sideways lean and a lift of the boughs.
#[derive(Clone, Copy, Default)]
pub(crate) struct Sway {
    pub breeze: Vec2,
    pub gust: f32,
}
/// A cached corner and how it follows the sway.
struct Corner {
    rest: Vertex,
    lean: f32,
    lift: Vec3,
}
/// Numbers of plants among all that stands, beyond any actor.
pub(crate) const PLANTS: usize = 1 << 20;
/// A tree or boulder as last drawn. Any change to its state, place or wounds changes the key.
#[derive(Default)]
pub(crate) struct Stand {
    key: [f32; 18],
    corners: Option<Vec<Corner>>,
    footing: Vec<Sprig>,
    /// The piece on the graphics card.
    pub(crate) sent: Option<u64>,
}

/// Rebuild each plane of a convex block as one outward fan. Carving leaves many slivers.
fn merged(faces: Vec<Facet>, inside: Vec3) -> Vec<Facet> {
    let mut seeds: Vec<usize> = faces.iter().map(|f| f.seed).collect();
    seeds.sort_unstable();
    seeds.dedup();
    let mut out = Vec::with_capacity(seeds.len() * 4);
    for seed in seeds {
        let mine = || faces.iter().filter(|f| f.seed == seed);
        let normal = mine()
            .map(|f| (f.points[1] - f.points[0]).cross(f.points[2] - f.points[0]))
            .max_by(|a, b| a.length_squared().total_cmp(&b.length_squared()))
            .unwrap()
            .normalize_or_zero();
        let mut rim: Vec<Vec3> = Vec::new();
        for p in mine().flat_map(|f| f.points) {
            if rim.iter().all(|q| q.distance_squared(p) > 1e-6) {
                rim.push(p);
            }
        }
        if rim.len() < 3 || normal == Vec3::ZERO {
            continue;
        }
        let centre = rim.iter().sum::<Vec3>() / rim.len() as f32;
        let normal = if normal.dot(centre - inside) < 0. {
            -normal
        } else {
            normal
        };
        let u = normal.any_orthonormal_vector();
        let v = normal.cross(u);
        let angle = |p: &Vec3| (*p - centre).dot(v).atan2((*p - centre).dot(u));
        rim.sort_by(|a, b| angle(a).total_cmp(&angle(b)));
        // Keep true corners only; the old cap centre lies inside the rim.
        loop {
            let n = rim.len();
            let flat = (0..n).find(|&i| {
                let (a, b, c) = (rim[(i + n - 1) % n], rim[i], rim[(i + 1) % n]);
                (b - a).cross(c - b).dot(normal) < 1e-5
            });
            match flat {
                Some(i) if n > 3 => drop(rim.remove(i)),
                _ => break,
            }
        }
        for i in 2..rim.len() {
            out.push(Facet {
                points: [rim[0], rim[i - 1], rim[i]],
                cut: false,
                seed,
            });
        }
    }
    out
}

/// The live frame of a pine: everything landscape.rs works out from wind, hits and falling.
pub(crate) struct Crown<'a> {
    pub key: usize,
    pub stem: &'a dyn Fn(f32) -> Vec3,
    pub trunk: &'a dyn Fn(f32) -> Vec3,
    pub turn: Quat,
    pub scale: f32,
    pub spread: f32,
    pub habit: f32,
    pub bounce: f32,
    pub charred: f32,
    pub chill: f32,
    pub bark: Vec3,
    pub gust: f32,
}

impl Frame {
    /// Draw a tree or boulder, from the cache while nothing about it changes.
    pub(crate) fn stand(&mut self, i: usize, a: Actor, damage: Damage, state: &Snapshot) {
        let [c, d, e] = damage.cuts;
        // The dark seams of a damaged boulder face the camera.
        let view = if a.kind == Body::Rock && a.hp < 100. {
            self.cam.yaw
        } else {
            0.
        };
        let key = [
            a.at.x,
            a.at.y,
            a.dir.x,
            a.dir.y,
            a.hp,
            a.chill,
            a.heat,
            a.flinch,
            damage.heat,
            damage.charred + f32::from(damage.pieces),
            if damage.fall > 0 {
                self.ticks(damage.fall.into())
            } else {
                0.
            },
            view,
            c.x,
            c.y,
            d.x,
            d.y,
            e.x,
            e.y,
        ];
        let sway = self.sway(state, a.at, i);
        // Burning, falling and shaking change every tick and may add light.
        let rests = a.heat <= 0. && damage.heat <= 0. && a.flinch <= 0.;
        let old = self.world.stands.get(&i);
        let footing = match old {
            _ if a.lift < 0. => None,
            Some(old) if old.key[..2] == key[..2] && !old.footing.is_empty() => None,
            _ => Some(self.footing(a.at, a.kind, i)),
        };
        let sort = (state.play.as_ref()).and_then(|play| play.land.sort(i, a.kind));
        self.piece(i, key, sway, rests, &|f, sway| {
            let first = f.solid.len();
            f.stand_parts(i, a, damage, sway, sort);
            if a.lift > 0. {
                f.raise(first, a.lift);
            }
            if a.lift < 0. {
                for v in &mut f.solid[first..] {
                    v.position[1] += a.lift;
                    if v.ink[2] == 145. {
                        v.ink[2] = 179.;
                    }
                }
            }
            if f.world.wide && a.kind == Body::Post {
                use crate::terrain::{Area, TERRAIN};
                let district = TERRAIN.flora(a.at);
                if !matches!(district, Area::Haunted | Area::Tundra) {
                    return;
                }
                for v in &mut f.solid[first..] {
                    if v.ink[2] != 1. {
                        continue;
                    }
                    let [r, g, b, _] = v.color;
                    let wood = Vec3::new(r, g, b);
                    let shade = if district == Area::Haunted {
                        wood * Vec3::new(0.22, 0.21, 0.34) + Vec3::new(0.005, 0.006, 0.012)
                    } else if g > r && v.position[1] > 0.95 {
                        let snow = 0.36 + 0.40 * rand(i * 13 + ((v.position[1] * 5.) as usize));
                        wood.lerp(rgb(0xd5e7ed), snow)
                    } else {
                        wood
                    };
                    v.color = shade.extend(1.).to_array();
                }
            }
        });
        let mut kept = self.world.stands.remove(&i).unwrap();
        if let Some(footing) = footing {
            kept.footing = footing;
        }
        if a.kind == Body::Post || a.hp > 0. {
            self.grow(state, &kept.footing);
        }
        self.world.stands.insert(i, kept);
    }
    pub(crate) fn sway(&self, state: &Snapshot, at: Vec2, i: usize) -> Sway {
        Sway {
            breeze: state.airflow(at) * 0.25
                + Vec2::X * (self.time * 1.7 + (i * 37) as f32).sin() * 0.026,
            gust: (self.time * 1.9 + (i * 37) as f32).sin() * 0.018,
        }
    }
    /// Draw one thing that stands, from the cache while its key is the same. `rests`: only the wind
    /// moves it.
    pub(crate) fn piece(
        &mut self,
        id: usize,
        key: [f32; 18],
        sway: Sway,
        rests: bool,
        draw: &dyn Fn(&mut Self, Sway),
    ) {
        let mut kept = self.world.stands.remove(&id).unwrap_or_default();
        if kept.key != key {
            kept.key = key;
            kept.corners = None;
            self.kept.drop(kept.sent.take());
            if rests {
                self.keep(&mut kept, draw);
            }
        }
        let first = self.solid.len();
        if self.kept.on
            && let Some(corners) = &kept.corners
        {
            let id = *kept.sent.get_or_insert_with(|| {
                let corners = corners.iter().map(|c| Rooted {
                    corner: c.rest,
                    bend: c.lift.extend(c.lean).to_array(),
                });
                self.kept.send(corners.collect())
            });
            self.kept.shown.push((id, pos(sway.breeze, sway.gust)));
        } else if let Some(corners) = &kept.corners {
            self.solid.extend(corners.iter().map(|c| {
                let shift = pos(sway.breeze * c.lean, 0.) + c.lift * sway.gust;
                let mut v = c.rest;
                v.position = (Vec3::from_array(v.position) + shift).to_array();
                v
            }));
        } else {
            draw(self, sway);
            self.settle(first);
        }
        self.world.stands.insert(id, kept);
    }
    fn stand_parts(&mut self, i: usize, a: Actor, damage: Damage, sway: Sway, sort: Option<Sort>) {
        #[cfg(feature = "native")]
        if sort.is_some_and(|sort| self.special(sort, i * 41, a, damage, sway)) {
            return;
        }
        let _ = sort;
        if a.kind == Body::Post {
            self.skirt(a.at, 0.86, 0.13, i * 41);
            self.pine(a, i * 37, sway, damage);
            return;
        }
        if a.hp > 0. {
            self.skirt(a.at, 1.3, 0.12, i * 41);
        }
        let stone = self.solid.len();
        self.boulder(a, i * 43, damage);
        for v in &mut self.solid[stone..] {
            if v.ink[2] == 1. && v.ink[0] == 0. {
                v.ink[0] = 1.;
            }
        }
    }
    /// Draw at rest and at two small bends, and remember how every corner follows.
    fn keep(&mut self, kept: &mut Stand, draw: &dyn Fn(&mut Self, Sway)) {
        const STEP: f32 = 0.05;
        let first = self.solid.len();
        let (fx, lights) = self.mark();
        let draw = |f: &mut Self, x: f32, gust: f32| {
            let breeze = Vec2::X * x;
            draw(f, Sway { breeze, gust });
            f.solid.split_off(first)
        };
        let rest = draw(self, 0., 0.);
        let lean = draw(self, STEP, 0.);
        let lift = draw(self, 0., STEP);
        let effects = self.mark() != (fx, lights);
        if effects || rest.len() != lean.len() || rest.len() != lift.len() {
            self.fx.truncate(fx);
            self.rewind(lights);
            return;
        }
        // Only the corners at rest are drawn, so only they need the ground under their shadow.
        self.solid.extend(rest);
        self.settle(first);
        let rest = self.solid.split_off(first);
        let at = |v: &Vertex| Vec3::from_array(v.position);
        kept.corners = Some(
            rest.into_iter()
                .zip(lean)
                .zip(lift)
                .map(|((rest, lean), lift)| Corner {
                    lean: (lean.position[0] - rest.position[0]) / STEP,
                    lift: (at(&lift) - at(&rest)) / STEP,
                    rest,
                })
                .collect(),
        );
    }

    /// Broad buttress roots with a lit back and two dark cheeks.
    pub(crate) fn look_roots(&mut self, at: Vec2, key: usize, bark: Vec3, girth: f32) {
        let base = pos(at, 0.);
        let count = 5 + key % 3;
        for j in 0..count {
            let k = key + j * 7;
            let angle = key as f32 + (j as f32 + 0.5 * rand(k)) * TAU / count as f32;
            let d = pos(circle(angle), 0.);
            let side = d.cross(UP);
            let long = (0.52 + 0.30 * rand(k + 1)) * girth;
            let bend = side * (rand(k + 2) - 0.5) * 0.30;
            let top = base + d * 0.20 * girth + UP * (0.50 + 0.16 * rand(k + 3));
            let knee = base + d * long * 0.56 + UP * 0.15 + bend * 0.4;
            let toe = base + d * long - UP * 0.015 + bend;
            let wide = (0.15 + 0.05 * rand(k + 4)) * girth;
            for sign in [-1., 1.] {
                let w = side * sign;
                let hip = base + d * 0.16 * girth + w * wide - UP * 0.01;
                let foot = base + d * long * 0.62 + w * wide * 0.62 + bend * 0.4 - UP * 0.01;
                let c = bark * if sign > 0. { 0.95 } else { 0.72 };
                self.face([top, hip, knee], c, 1.);
                self.face([hip, foot, knee], c * 0.80, 1.);
                self.face([knee, foot, toe], c * 1.05, 1.);
            }
        }
    }

    pub(crate) fn look_crown(&mut self, t: Crown) {
        let Crown {
            key,
            stem,
            trunk,
            turn,
            scale,
            ..
        } = t;
        let up = turn * UP;
        let look = &PALETTE;
        // Three habits: a narrow spire, a broad fir and an old, gappy pine.
        let shape = key / 37 % 3;
        let needles = rgb([0x2f5a4e, 0x3a5f48, 0x4d6544][shape])
            .lerp(rgb(look.grass[1]), 0.22)
            .lerp(rgb(0x372721), t.charred)
            .lerp(rgb(0xa7d9dc), t.chill.min(1.) * 0.44);
        let tiers = [8, 6, 5][shape];
        let girth = [0.80, 1.12, 1.04][shape] * t.spread;
        let low = [1.55, 1.75, 2.15][shape] + t.habit * 0.2;
        let gust = t.gust;
        for tier in 0..tiers {
            let h = tier as f32 / (tiers - 1) as f32;
            let seed = key + tier * 131;
            let y = low + (3.60 - low) * h;
            let ragged = if shape == 2 {
                0.62 + 0.62 * rand(seed + 98)
            } else {
                0.90 + 0.18 * rand(seed + 98)
            };
            let width = (1.16 - 0.92 * h.powf(0.86)) * girth * ragged;
            let count = [8, 9, 7][shape] - (3. * h) as usize;
            for j in 0..count {
                let k = seed + j * 13;
                let s = rand(k + 31);
                if shape == 2 && s < 0.14 {
                    continue;
                }
                let angle =
                    key as f32 + tier as f32 * 1.13 + (j as f32 + 0.34 * s) * TAU / count as f32;
                let axis = turn * pos(circle(angle), 0.);
                let side = axis.cross(up);
                let reach = width * (0.82 + 0.34 * rand(k + 5));
                let mut start = trunk(y + 0.10 - s * 0.10);
                if t.bounce > 0. {
                    let broken = ((t.bounce - s * 6.) / 6.).clamp(0., 1.);
                    if broken >= 1. {
                        continue;
                    }
                    start += pos(flat(axis) * 0.42, -start.y) * broken.powi(2);
                }
                let droop = [0.52, 0.40, 0.26][shape] * (1. - 0.45 * h) + s * 0.10;
                let lift = gust * (1. + s);
                // A bough arches out, then hangs. Its spine carries two serrated planes.
                let spine = |u: f32| {
                    start
                        + axis * reach * u
                        + up * scale * (0.15 * u - (droop + 0.15) * u * u + lift * u)
                };
                let broad = reach * [0.36, 0.40, 0.46][shape] + 0.05;
                let tone = needles * (0.62 + 0.42 * h + 0.24 * s);
                let teeth = if h > 0.7 { 2 } else { 3 };
                for sign in [-1., 1.] {
                    let mut last = spine(0.06);
                    for n in 0..teeth {
                        let u = (n + 1) as f32 / teeth as f32;
                        let next = spine(u.min(0.97));
                        let flare = broad
                            * (1.02 - 0.68 * u)
                            * (0.88 + 0.3 * rand(k + n * 5 + if sign > 0. { 61 } else { 93 }));
                        let tip = spine((u + 0.10).min(1.04)) + side * sign * flare
                            - up * scale * (0.10 + 0.34 * flare);
                        let c = tone * (0.80 + 0.36 * u);
                        self.face([last, next, tip], c, 1.);
                        // A dark skirt under each tooth gives the tier its depth.
                        let hem = last.lerp(tip, 0.55) - up * scale * (0.13 + 0.05 * s);
                        self.face([last, tip, hem], c * 0.50, 1.);
                        last = next;
                    }
                    let wing = spine(0.45) + side * sign * broad * 0.80;
                    self.shadow([start, spine(1.), wing].map(|p| pos(flat(p), p.y.max(0.))));
                }
            }
        }
        let leader = stem(if shape == 2 { 3.86 } else { 4.06 });
        for j in 0..5 {
            let d = turn * pos(circle(key as f32 + j as f32 * TAU / 5.), 0.) * scale;
            let e = turn * pos(circle(key as f32 + (j as f32 + 1.) * TAU / 5.), 0.) * scale;
            let (a, b) = (stem(3.46) + d * 0.17, stem(3.46) + e * 0.17);
            self.face([leader, a, b], needles * (1.05 + 0.2 * rand(key + j)), 1.);
        }
        if t.bounce > 0. {
            return;
        }
        // Dead snags below the canopy.
        for j in 0..[2, 1, 4][shape] {
            let k = key + j * 71;
            let y = 1.0 + (low - 1.05) * rand(k + 8);
            let d = turn * pos(circle(rand(k + 6) * TAU), 0.);
            let root = trunk(y) + d * 0.12;
            let elbow = root + d * (0.16 + 0.2 * rand(k + 7)) + up * 0.02;
            self.log(root, elbow, 0.034, 0.022, t.bark * 0.8);
            self.log(
                elbow,
                elbow + d * 0.12 + up * 0.13,
                0.021,
                0.006,
                t.bark * 0.8,
            );
        }
    }

    /// A sealed convex block, carved from a box by planes so every face is broad and flat.
    fn carved(&mut self, at: Vec2, size: Vec3, key: usize, turn: Vec2) -> Vec<Facet> {
        // The shape depends only on the seed and size, so keep it at the origin and move it.
        let local = self
            .world
            .shapes
            .entry((key, size.to_array().map(f32::to_bits)))
            .or_insert_with(|| Arc::new(Self::carve(size, key, turn)))
            .clone();
        let shift = pos(at, 0.);
        local
            .iter()
            .map(|f| Facet {
                points: f.points.map(|p| p + shift),
                ..*f
            })
            .collect()
    }

    fn carve(size: Vec3, key: usize, turn: Vec2) -> Vec<Facet> {
        let corner = |i: usize| {
            let sign = |b: usize| if i >> b & 1 == 1 { 1. } else { -1. };
            let taper = if i >> 1 & 1 == 1 { 0.80 } else { 1. };
            pos(
                turn.rotate(vec2(sign(0) * size.x * taper, sign(2) * size.z * taper)),
                if sign(1) > 0. { size.y } else { -0.04 },
            )
        };
        let mut faces: Vec<Facet> = [
            [0, 1, 5, 4],
            [2, 3, 7, 6],
            [0, 1, 3, 2],
            [4, 5, 7, 6],
            [0, 2, 6, 4],
            [1, 3, 7, 5],
        ]
        .into_iter()
        .enumerate()
        .flat_map(|(n, [a, b, c, d])| {
            [[a, b, c], [a, c, d]].map(|f| Facet {
                points: f.map(corner),
                cut: false,
                seed: key + n,
            })
        })
        .collect();
        for n in 0..15 {
            let k = key + n * 23;
            let angle = (n as f32 + 0.7 * rand(k)) * 2.4;
            // Walls first, then shoulders, then one tilted crown.
            let slope = match n {
                0..5 => 0.10 + 0.24 * rand(k + 1),
                5..11 => 0.65 + 0.85 * rand(k + 1),
                _ => 1.7 + 2.2 * rand(k + 1),
            };
            let out = turn.rotate(circle(angle));
            let normal = pos(out, slope).normalize();
            let local = turn.rotate(vec2(1., 0.));
            let support = {
                let u = (out.dot(local) * size.x).hypot(out.dot(local.perp()) * size.z);
                (u + slope * size.y * 0.5) / (1. + slope * slope).sqrt()
            };
            let middle = UP * size.y * 0.5;
            let bite = match n {
                0..5 => 0.86 + 0.12 * rand(k + 2),
                5..11 => 0.70 + 0.18 * rand(k + 2),
                _ => 0.80 + 0.14 * rand(k + 2),
            };
            split_slab(&mut faces, normal, normal.dot(middle) + support * bite);
            for f in faces.iter_mut().filter(|f| f.cut) {
                f.cut = false;
                f.seed = key + 40 + n;
            }
        }
        merged(faces, UP * size.y * 0.4)
    }

    pub(crate) fn look_boulder(&mut self, a: Actor, key: usize, mineral: Vec3, cuts: [Vec2; 3]) {
        let turn = circle(TAU * rand(key + 39));
        let across = turn.perp();
        // Leaning slab, split block or stacked outcrop, inside the old footprint.
        let parts: Vec<(Vec2, Vec3, f32)> = match key / 43 % 3 {
            0 => vec![
                (turn * -0.10, Vec3::new(0.98, 1.42, 0.74), 1.),
                (
                    turn * 0.62 + across * 0.30,
                    Vec3::new(0.46, 0.66, 0.50),
                    0.90,
                ),
                (
                    turn * -0.38 - across * 0.62,
                    Vec3::new(0.44, 0.40, 0.36),
                    0.82,
                ),
            ],
            1 => vec![
                (across * -0.36, Vec3::new(0.94, 1.22, 0.58), 1.),
                (
                    across * 0.46 + turn * 0.12,
                    Vec3::new(0.80, 0.88, 0.48),
                    0.92,
                ),
                (
                    turn * -0.86 + across * 0.12,
                    Vec3::new(0.30, 0.34, 0.40),
                    0.84,
                ),
            ],
            _ => vec![
                (Vec2::ZERO, Vec3::new(1.05, 0.80, 0.96), 0.94),
                (turn * 0.16 - across * 0.12, Vec3::new(0.74, 1.46, 0.62), 1.),
                (
                    turn * -0.74 + across * 0.44,
                    Vec3::new(0.40, 0.46, 0.34),
                    0.84,
                ),
            ],
        };
        for (n, (offset, size, tone)) in parts.into_iter().enumerate() {
            let facets = self.carved(
                a.at + offset,
                size,
                key + n * 211,
                circle(0.5 * n as f32).rotate(turn),
            );
            self.finish_slab(facets, size, mineral * tone, a, cuts);
        }
    }

    /// Loose stone used for mined chunks.
    pub(crate) fn look_stone(&mut self, at: Vec2, r: f32, key: usize, tint: Vec3) {
        for f in self.carved(
            at,
            Vec3::new(r * 1.05, r * 1.15, r * 0.85),
            key * 31,
            circle(key as f32),
        ) {
            self.face(f.points, tint * (0.86 + 0.2 * rand(f.seed)), 1.);
            self.shadow(f.points);
        }
    }
}
