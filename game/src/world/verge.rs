//! What makes the woods and the borders between two areas differ from place to place: plants that
//! grow only on a border, young trees, bushes and fallen boughs. All of it is soft: one walks
//! through it, and routes do not know it.
use crate::{
    draw::*,
    terrain::{Area, TERRAIN},
    world::{
        ground::{PALETTE, Sprig, noise},
        water::Lot,
    },
};
use glam::{Vec2, Vec3, vec2};
use std::f32::consts::TAU;

impl Frame {
    /// The undergrowth of one square metre.
    pub(crate) fn verge(&mut self, cell: Vec2, lot: &Lot) -> Vec<Sprig> {
        let mut out = vec![];
        let middle = cell + 0.5;
        let here = TERRAIN.flora(middle);
        let key = ((cell.x as i32 + 700) * 433 + cell.y as i32 + 700).unsigned_abs() as usize * 13;
        let at = |n: usize| cell + vec2(rand(key + n), rand(key + n + 1));
        let free = |p: Vec2, room: f32| {
            lot.open(p) > 0.45
                && TERRAIN.trail(p) > room
                && TERRAIN.shore(p) < -0.6
                && TERRAIN.soil(p).height < 0.001
        };
        if let Some(other) = TERRAIN.neighbor(middle) {
            let patch = noise(cell * 0.21 + 63.);
            for n in 0..2 {
                let k = key + n * 37;
                let p = at(n * 37);
                if rand(k + 2) > (patch - 0.36) * 1.5 || !free(p, 0.4) {
                    continue;
                }
                // The colder, wetter or darker of the two decides what grows there.
                let pair = [here, other];
                let size = 0.8 + 0.45 * rand(k + 3);
                out.push(if pair.contains(&Area::Tundra) {
                    self.sprig(p, 0.4, 0.6, |f| f.heather(p, size, k))
                } else if pair.contains(&Area::Haunted) {
                    self.sprig(p, 0.5, 0.4, |f| f.bramble(p, size, k))
                } else if pair.contains(&Area::Swamp) {
                    self.sprig(p, 0.35, 0.8, |f| f.rushes(p, size, k))
                } else if rand(k + 4) < 0.45 {
                    self.sprig(p, 0.35, 0.8, |f| f.foxglove(p, size, k))
                } else {
                    self.sprig(p, 0.5, 0.8, |f| f.bracken(p, size * 0.75, k))
                });
            }
        }
        // Thickets stand in patches, so that the wood is open in one place and dense in the next.
        let thicket = noise(cell * 0.083 + 91.);
        let wood = matches!(
            here,
            Area::Hills | Area::Haunted | Area::Swamp | Area::Meadows | Area::Tundra
        );
        let thin = match here {
            Area::Meadows => 0.35,
            Area::Tundra => 0.4,
            _ => 1.,
        };
        let p = at(200);
        if wood && rand(key + 202) < (thicket - 0.52) * 1.1 * thin && free(p, 0.9) {
            let size = 0.75 + 0.6 * rand(key + 203);
            out.push(if here == Area::Tundra || rand(key + 204) < 0.45 {
                self.sprig(p, 0.4, 0.5, |f| f.sapling(p, size, here, key + 205))
            } else {
                self.sprig(p, 0.6, 0.4, |f| f.bush(p, size, here, key + 205))
            });
        }
        let p = at(300);
        if wood && here != Area::Meadows && rand(key + 302) < 0.011 && free(p, 1.4) {
            out.push(self.sprig(p, 1., 0., |f| f.fallen(p, here, key + 303)));
        }
        out
    }
    fn heather(&mut self, at: Vec2, size: f32, key: usize) {
        let bloom = rgb([0x9a5f8c, 0x84578f, 0xb07a9c][key / 7 % 3]);
        for j in 0..13 {
            let k = key + j * 17;
            let out = (j as f32 / 13.).sqrt();
            let d = pos(circle(j as f32 * 2.4 + rand(key) * 6.), 0.);
            let root = pos(at, 0.) + d * out * 0.26 * size;
            let long = size * (0.30 - 0.10 * out) * (0.8 + 0.4 * rand(k));
            let tip = root + (UP + d * 0.55 * out) * long;
            let low = root.lerp(tip, 0.45);
            let w = d.cross(UP).normalize_or(Vec3::X) * 0.030 * size;
            let green = rgb(0x5a6a4c) * (0.7 + 0.4 * rand(k + 1));
            let tone = bloom * (0.75 + 0.5 * rand(k + 2));
            self.sheet([root - w, root + w, low], [green * 0.4; 3], [0., 0., 0.1]);
            for side in [-1., 1.] {
                let edge = low.lerp(tip, 0.35) + w * 1.5 * side;
                let c = tone * if side > 0. { 1. } else { 0.66 };
                self.sheet(
                    [low, edge, tip],
                    [green * 0.8, c, c * 1.15],
                    [0.1, 0.16, 0.2],
                );
            }
        }
    }
    /// Canes that arch over and root again, with thorns and dark leaves. It bears no berries: those
    /// that can be picked stand at their own places.
    fn bramble(&mut self, at: Vec2, size: f32, key: usize) {
        for j in 0..5 {
            let k = key + j * 53;
            let d = pos(circle(j as f32 * TAU / 5. + rand(k)), 0.);
            let long = size * (0.5 + 0.35 * rand(k + 1));
            let high = size * (0.30 + 0.25 * rand(k + 2));
            let on = |t: f32| pos(at, 0.) + d * long * t + UP * high * 4. * t * (1. - t);
            let cane = rgb(0x5b3a44) * (0.8 + 0.4 * rand(k + 3));
            let side = d.cross(UP);
            for s in 0..5 {
                let (a, b) = (on(s as f32 / 5.), on((s + 1) as f32 / 5.));
                let w = side * 0.014 + UP * 0.012;
                self.sheet([a - w, a + w, b], [cane * 0.7, cane, cane], [0.05; 3]);
                for sign in [-1., 1.] {
                    if s == 0 || rand(k + s * 2 + 9 + sign as usize) < 0.2 {
                        continue;
                    }
                    let leaf = rgb([0x4d5a55, 0x6a3f4c, 0x3f5250][(k + s) % 3]);
                    let tip = b + side * sign * 0.13 * size + UP * 0.03 - d * 0.02;
                    let mid = b.lerp(tip, 0.5);
                    self.sheet(
                        [b, mid + d * 0.045, tip],
                        [leaf * 0.7, leaf, leaf * 1.2],
                        [0.06; 3],
                    );
                    self.sheet([b, mid - d * 0.045, tip], [leaf * 0.45; 3], [0.06; 3]);
                }
            }
        }
    }
    /// Tall rushes with brown heads.
    fn rushes(&mut self, at: Vec2, size: f32, key: usize) {
        let green = rgb(0x66743f).lerp(rgb(0x97904c), rand(key + 1));
        self.blades(at, size * 0.62, 7, key, green);
        for j in 0..5 {
            let k = key + j * 29;
            let d = pos(circle(j as f32 * 2.4 + rand(k)), 0.);
            let root = pos(at, 0.) + d * 0.17 * size;
            let tip = root + (UP + d * 0.13) * size * (0.72 + 0.35 * rand(k + 1));
            let w = Vec3::X * 0.012;
            self.sheet([root - w, root + w, tip], [green * 0.6; 3], [0., 0., 0.4]);
            let brown = rgb(0x6d4429) * (0.8 + 0.4 * rand(k + 2));
            let (low, high) = (tip - UP * 0.13 * size, tip);
            for side in [-1., 1.] {
                let mid = low.lerp(high, 0.5) + Vec3::X * 0.030 * side;
                let c = brown * if side > 0. { 1.2 } else { 0.7 };
                self.sheet([low, mid, high], [c; 3], [0.34, 0.37, 0.4]);
            }
        }
    }
    /// Bells down one side of a tall stalk.
    fn foxglove(&mut self, at: Vec2, size: f32, key: usize) {
        self.fern(at, 0.20 * size, key);
        let bloom = rgb([0xc4639a, 0xa978c4, 0xe6c9d6][key / 11 % 3]);
        for j in 0..3 {
            let k = key + j * 61;
            let d = pos(circle(j as f32 * 2.1 + rand(k)), 0.);
            let root = pos(at, 0.) + d * 0.12;
            let tall = size * (0.62 + 0.28 * rand(k + 1));
            let on = |t: f32| root + UP * tall * t + d * 0.10 * t * t;
            let w = Vec3::X * 0.013;
            let stalk = rgb(PALETTE.grass[1]) * 0.9;
            self.sheet([on(0.) - w, on(0.) + w, on(1.)], [stalk; 3], [0., 0., 0.4]);
            for b in 0..7 {
                let t = 0.36 + 0.09 * b as f32;
                let hang = 0.082 * (1.25 - t) * size.max(0.9) + 0.02;
                let out = pos(circle(k as f32 + b as f32 * 2.2), 0.) * 0.6 + Vec3::Z * 0.6;
                let top = on(t);
                let lip = top + out * hang - UP * hang * 0.9;
                let side = out.cross(UP).normalize_or(Vec3::X) * hang * 0.5;
                let c = bloom * (0.8 + 0.4 * rand(k + b));
                self.sheet(
                    [top, lip - side, lip + side],
                    [c * 0.7, c, c * 1.2],
                    [0.4 * t; 3],
                );
            }
        }
    }
    /// Big ferns that have begun to turn.
    fn bracken(&mut self, at: Vec2, size: f32, key: usize) {
        for j in 0..6 {
            let k = key + j * 31;
            let d = pos(circle(j as f32 * TAU / 6. + rand(k) * 0.6), 0.);
            let side = d.cross(UP);
            let long = size * (0.8 + 0.4 * rand(k + 1));
            let c = rgb(0x6f7d3c).lerp(rgb(0xb0702f), rand(k + 2));
            let on = |t: f32| pos(at, 0.) + d * long * t + UP * long * (1.25 * t - 1.02 * t * t);
            for s in 0..5 {
                let t = 0.24 + s as f32 * 0.16;
                let w = long * 0.30 * (1.08 - t);
                for sign in [-1., 1.] {
                    let tip = on(t + 0.12) + side * w * sign - UP * w * 0.22;
                    let c = c * if sign > 0. { 1. } else { 0.6 } * (0.55 + 0.55 * t);
                    let bend = [t - 0.09, t + 0.09, t + 0.12].map(|t| t * long * 0.5);
                    self.sheet(
                        [on(t - 0.09), on(t + 0.09), tip],
                        [c * 0.8, c, c * 1.1],
                        bend,
                    );
                }
            }
        }
    }
    /// A tree of a few years, no higher than a person.
    fn sapling(&mut self, at: Vec2, size: f32, area: Area, key: usize) {
        let tall = 1.15 * size;
        let root = pos(at, 0.);
        let top = root + UP * tall + pos(circle(key as f32), 0.) * 0.08;
        let bark = rgb(0x6d5846);
        self.stick(root, root.lerp(top, 0.8), 0.024, 0.010, bark);
        let needles = matches!(area, Area::Tundra) || rand(key + 1) < 0.6;
        let leaf = shade(area, if needles { 0x42664d } else { 0x647a3c });
        for tier in 0..4 {
            let h = 0.22 + tier as f32 * 0.21;
            let wide = tall
                * if needles {
                    0.34 * (1.1 - h)
                } else {
                    0.20 + 0.06 * h
                };
            for j in 0..5 {
                let k = key + tier * 41 + j * 7;
                let d = pos(
                    circle(tier as f32 * 0.7 + j as f32 * TAU / 5. + rand(k)),
                    0.,
                );
                let side = d.cross(UP) * wide * if needles { 0.36 } else { 0.42 };
                let from = root.lerp(top, h + if needles { 0.16 } else { 0. });
                let tip = root.lerp(top, h)
                    + d * wide * (0.8 + 0.5 * rand(k + 1))
                    + UP * if needles { -0.03 } else { 0.14 * tall };
                let mid = from.lerp(tip, 0.62);
                let c = leaf * (0.65 + 0.3 * h + 0.35 * rand(k + 2));
                let bend = [0.25 * h, 0.4 * h, 0.5 * h];
                self.sheet([from, mid - side, tip], [c * 0.5, c * 0.7, c * 0.8], bend);
                self.sheet([from, mid + side, tip], [c * 0.6, c, c * 1.2], bend);
            }
        }
    }
    /// A rounded bush.
    fn bush(&mut self, at: Vec2, size: f32, area: Area, key: usize) {
        let leaf = shade(area, [0x58703a, 0x6d7436, 0x4a6644][key / 5 % 3]);
        let on = |d: Vec2, high: f32, r: f32| {
            let level = (1. - high * high).max(0.).sqrt();
            pos(
                at + d * level * r * 0.52 * size,
                (0.04 + high.max(0.) * 0.62) * r * size,
            )
        };
        for (row, (high, count)) in [(0.12, 9), (0.48, 8), (0.80, 5), (0.97, 3)]
            .into_iter()
            .enumerate()
        {
            for j in 0..count {
                let k = key + row * 47 + j * 11;
                let a = (j as f32 + 0.5 * (row % 2) as f32 + 0.5 * rand(k)) * TAU / count as f32;
                let half = 0.74 * TAU / count as f32;
                let far = 1. + 0.28 * rand(k + 1);
                let root = on(circle(a), (high + 0.30_f32).min(1.), 0.80);
                let tip = on(circle(a), (high - 0.22).max(0.), far);
                let [left, right] = [-half, half].map(|h| on(circle(a + h), high, 0.94));
                let c = leaf * (0.42 + 0.62 * high + 0.3 * rand(k + 2));
                let bend = [0.1, 0.12, 0.16];
                self.sheet([root, left, tip], [c * 0.55, c * 0.7, c * 0.8], bend);
                self.sheet([root, right, tip], [c * 0.75, c, c * 1.15], bend);
            }
        }
    }
    /// A bough that the wind broke off, with moss on its back.
    fn fallen(&mut self, at: Vec2, area: Area, key: usize) {
        let d = pos(circle(key as f32), 0.);
        let long = 0.9 + 0.9 * rand(key + 1);
        let bark = shade(area, 0x6a5644);
        let on =
            |t: f32| pos(at, 0.055) + d * long * (t - 0.5) + d.cross(UP) * 0.12 * (t * 5.).sin();
        for s in 0..4 {
            let (t, u) = (s as f32 / 4., (s + 1) as f32 / 4.);
            self.stick(on(t), on(u), 0.075 - 0.045 * t, 0.075 - 0.045 * u, bark);
        }
        for j in 0..4 {
            let k = key + j * 13;
            let from = on(0.3 + 0.18 * j as f32);
            let side = d.cross(UP) * if j % 2 == 0 { 1. } else { -1. };
            let tip = from + (side + d * 0.8) * (0.22 + 0.25 * rand(k)) + UP * 0.12 * rand(k + 1);
            self.stick(from, tip, 0.024, 0.008, bark * 0.9);
        }
        let moss = shade(area, 0x66803d);
        for j in 0..5 {
            let p = on(0.06 + 0.13 * j as f32) + UP * 0.05;
            let w = d.cross(UP) * 0.06;
            self.sheet(
                [p - w, p + d * 0.12, p + w],
                [moss, moss * 1.15, moss * 0.8],
                [0.; 3],
            );
        }
    }
}
/// The green of a plant in the light of its area.
fn shade(area: Area, color: u32) -> Vec3 {
    let c = rgb(color);
    match area {
        Area::Haunted => c * Vec3::new(0.50, 0.52, 0.78),
        Area::Tundra => c.lerp(rgb(0xbfd3da), 0.42),
        Area::Swamp => c.lerp(rgb(0x5a6230), 0.35),
        _ => c,
    }
}

#[test]
fn the_undergrowth_leaves_trails_and_the_old_grove_alone() {
    let mut f = Frame::default();
    f.world.wide = true;
    let (mut many, mut kinds) = (0, 0);
    for x in (-440..200).step_by(3) {
        for z in (-420..160).step_by(3) {
            let cell = vec2(x as f32, z as f32);
            let all = f.verge(cell, &Lot::new(cell + 0.5));
            let old = cell.cmpge(TERRAIN.grove[0]).all() && cell.cmple(TERRAIN.grove[1] - 1.).all();
            assert!(!old || all.is_empty(), "{cell}");
            kinds += usize::from(TERRAIN.neighbor(cell + 0.5).is_some());
            for s in all {
                many += 1;
                assert!(TERRAIN.trail(s.at) > 0.39 && TERRAIN.shore(s.at) < 0.);
                assert!(
                    s.solid
                        .iter()
                        .all(|v| v.position.iter().all(|p| p.is_finite()))
                );
            }
        }
    }
    println!("{many} plants, {kinds} places on a border");
    assert!(many > 300 && kinds > 1000);
}
