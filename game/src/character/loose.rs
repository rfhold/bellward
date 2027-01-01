//! Items on the ground, and arrows in the air or stuck where they hit.
use crate::{
    draw::*,
    dress::NOBODY,
    models::{models, skin},
    sim::{
        Actor, Arrow, Body, Item, Play,
        items::{ITEMS, Kind},
    },
};
use glam::{EulerRot, Mat4, Quat, Vec3, vec3, vec4};
use std::{f32::consts::FRAC_PI_2, sync::OnceLock};

fn rune(item: &Item) -> u32 {
    [
        0xff96dc, 0xff995f, 0x87efff, 0x78f3b4, 0xe3ebc8, 0x9fb0ff, 0xf2cf74,
    ][usize::from(item.id.as_bytes()[2] - b'1') % 7]
}
/// The twinkle of a ring, from its gem or metal.
fn ring_tint(item: &Item) -> Vec3 {
    match item.id {
        "P01" => vec3(1.7, 1.02, 0.22), // sun gold
        "P02" => vec3(0.80, 1.02, 1.5), // iron
        "P03" => vec3(0.62, 1.5, 0.40), // leaf green
        "P04" => vec3(1.7, 0.66, 0.26), // copper straw
        "P05" => vec3(1.6, 1.5, 0.80),  // pale gold
        "P06" => vec3(1.6, 1.15, 1.35), // pearl
        "P07" => vec3(0.42, 1.4, 1.05), // green bronze
        _ => vec3(1.15, 0.46, 1.7),     // amethyst
    }
}
/// Small things lie larger than life, so that they read from above. Everything else is true to size.
pub fn ground_scale(item: &Item) -> f32 {
    match item.kind {
        Kind::Ring | Kind::Gem | Kind::Rune | Kind::Needle => 1.6,
        Kind::Necklace | Kind::Potion | Kind::Bar => 1.5,
        Kind::Chisel | Kind::Ore | Kind::Fletching => 1.5,
        // Leaves, heartleaf, quickroot, moss and berries would be lost in the grass.
        Kind::Material if matches!(item.id, "Z04" | "Z05" | "Z07" | "Z08" | "Z09") => 1.5,
        Kind::Wand | Kind::Knife | Kind::Gloves | Kind::Sickle | Kind::Hammer | Kind::Tablet => {
            1.25
        }
        _ => 1.,
    }
}
/// Matrices of each copy of an item at rest on the ground at the origin.
pub fn lying(item: usize) -> &'static Vec<Vec<[Mat4; 2]>> {
    static ALL: OnceLock<Vec<Vec<Vec<[Mat4; 2]>>>> = OnceLock::new();
    &ALL.get_or_init(|| (0..ITEMS.len()).map(settle).collect())[item]
}
fn settle(item: usize) -> Vec<Vec<[Mat4; 2]>> {
    let Item { id, kind, .. } = ITEMS[item];
    // Laid on its back: the top points away from the camera and the front faces the sky.
    let back = Quat::from_rotation_x(-FRAC_PI_2);
    let turn = match kind {
        Kind::Helm | Kind::Boots | Kind::Potion | Kind::Bar | Kind::Gem | Kind::Bag => {
            Quat::IDENTITY
        }
        Kind::Material if !matches!(id, "U03" | "U04") => Quat::IDENTITY,
        Kind::Ore | Kind::Fletching | Kind::Coin | Kind::Soul => Quat::IDENTITY,
        // The outside of a cape faces up, and so do the backs of the gloves.
        Kind::Cape => Quat::from_euler(EulerRot::YXZ, std::f32::consts::PI, FRAC_PI_2, 0.),
        Kind::Gloves => Quat::from_rotation_y(std::f32::consts::PI) * back,
        // Level the sloping cord.
        Kind::Necklace => Quat::from_rotation_x(-0.54),
        _ => back,
    };
    // Cloth and empty legs sink together.
    let sag = match kind {
        Kind::Cape => vec3(1., 1., 0.32),
        Kind::Greaves => vec3(1., 1., 0.8),
        _ => Vec3::ONE,
    };
    let scatter = |k: usize| rand(item * 13 + k) - 0.5;
    let yaw = match kind {
        Kind::Gem | Kind::Potion | Kind::Material | Kind::Ore | Kind::Fletching => 0.6,
        _ => 0.14,
    } * scatter(1);
    let base = Mat4::from_scale(Vec3::splat(ground_scale(&ITEMS[item])))
        * Mat4::from_quat(turn)
        * Mat4::from_scale(sag);
    let model = &models().items[item];
    let place = |m: Mat4| {
        let mut mats: Vec<_> = model.slots.iter().map(|s| [m * s.own, s.own]).collect();
        mats.resize(model.width, [Mat4::ZERO; 2]);
        if let Some([end, middle]) = model.string {
            mats[middle] = mats[end];
        }
        mats
    };
    let mats = place(base);
    let (mut low, mut high) = (Vec3::MAX, Vec3::MIN);
    for c in &model.mesh(0).corners {
        let p = skin(c, &mats);
        (low, high) = (low.min(p), high.max(p));
    }
    let middle = (low + high) * 0.5;
    let set = Mat4::from_rotation_y(yaw)
        * Mat4::from_translation(vec3(-middle.x, 0.004 - low.y, -middle.z))
        * base;
    if kind != Kind::Arrow {
        return vec![place(set)];
    }
    // Ammunition comes as a loose handful.
    [-1., 0., 1.]
        .map(|k: f32| {
            let shift = vec3(0.085 * k, 0.0, 0.03 * k.abs());
            place(Mat4::from_translation(shift) * Mat4::from_rotation_y(-0.10 * k) * set)
        })
        .to_vec()
}
/// The matrix of an arrow whose point is at `tip`.
pub fn arrow_place(tip: Vec3, dir: Vec3) -> Mat4 {
    let x = dir.cross(UP).normalize_or(Vec3::X);
    Mat4::from_cols(
        x.extend(0.),
        dir.extend(0.),
        x.cross(dir).extend(0.),
        (tip - dir * 0.88).extend(1.),
    )
}

/// So many shadows are kept, more than ever lie in one picture.
const SHADOWS: usize = 1000;

impl Frame {
    pub(crate) fn loose_items(&mut self, play: &Play, me: &Actor) {
        let near = (play.fighters.first()).filter(|f| f.doll.is_none() && f.ghost.is_none());
        let target = near.and_then(|_| play.reachable(me.at, me.lift));
        // An animal takes nothing.
        let target = target.filter(|_| me.kind == Body::Person);
        if let Some(find) = target {
            let at = play.found(find).1;
            self.level(at.y);
            let at = pos(flat(at), 0.);
            let beat = 0.75 + 0.25 * (self.time * 5.).sin();
            self.ring(at + UP * 0.03, 0.36, 0.022, vec4(1.5, 1.1, 0.45, beat), 2.);
            self.halo(at + UP * 0.1, 0.5, vec4(1., 0.7, 0.25, 0.25 * beat));
        }
        if self.world.items.len() > SHADOWS {
            self.world.items.clear();
        }
        for l in &play.items {
            self.level(l.lift);
            if !self.shows(l.at, 1.1, 0.6) || self.covered(l.at, l.lift) {
                continue;
            }
            let at = pos(l.at, 0.);
            let index = usize::from(l.item);
            let item = &ITEMS[index];
            let copies = lying(index);
            let shift = Mat4::from_translation(at);
            for mats in copies {
                let mats: Vec<_> = mats.iter().map(|m| [shift * m[0], m[1]]).collect();
                self.figures.item(l.item, 0, NOBODY, true, &mats);
            }
            // Things never move, so a shadow stays the same.
            let key = (l.item, [l.at.x, l.at.y, l.lift].map(f32::to_bits));
            match self.world.items.get(&key) {
                Some(solid) => self.solid.extend_from_slice(solid),
                None => {
                    let first = self.solid.len();
                    for mats in copies {
                        let mats: Vec<_> = mats.iter().map(|m| [shift * m[0], m[1]]).collect();
                        for shape in &models().items[index].shapes {
                            self.shade(shape, &mats);
                        }
                    }
                    let solid = self.solid[first..].to_vec();
                    self.world.items.insert(key, solid);
                }
            }
            match item.kind {
                Kind::Rune => self.clear_halo(at + UP * 0.05, 0.2, rgb(rune(item)).extend(0.32)),
                // A ring is a few pixels wide. A slow twinkle leads the eye to it.
                Kind::Ring | Kind::Gem | Kind::Necklace => {
                    let beat = (self.time * 1.3 + rand(index) * 6.3).sin().max(0.).powi(6);
                    let size = if item.kind == Kind::Ring { 0.11 } else { 0.08 };
                    let ring = item.kind == Kind::Ring;
                    let tint = if ring {
                        ring_tint(item)
                    } else {
                        vec3(1.5, 1.35, 1.05)
                    };
                    if ring {
                        self.halo(at + self.cam.eye * 0.16, 0.15, tint.extend(0.34));
                    }
                    let c = tint.extend(0.30 + 0.6 * beat);
                    self.glint(at + UP * 0.05, size * (0.45 + 0.55 * beat), c);
                }
                _ => {}
            }
        }
    }
    pub(crate) fn arrows(&mut self, play: &Play) {
        for a in &play.arrows {
            let Arrow { mut at, dir, .. } = *a;
            let low = play.land.solid.map_or(0., |s| {
                use crate::terrain::cave;
                let y = if a.below {
                    at.y.clamp(cave::FLOOR - cave::DROP, cave::FLOOR + cave::SHELF)
                } else {
                    at.y.max(0.)
                };
                s.floor(flat(at), y)
            });
            if self.covered(flat(at), low) {
                continue;
            }
            self.level(low);
            at.y -= low;
            if !self.shows(flat(at), 1.1, at.y.max(0.) + 0.5) {
                continue;
            }
            // Whatever stopped the arrow holds the first bit of its head.
            let bite = if a.rest.is_some() { 0.05 } else { 0. };
            let m = arrow_place(at + dir * bite, dir);
            let model = &models().items[usize::from(a.item)];
            let mats: Vec<_> = model.slots.iter().map(|s| [m * s.own, s.own]).collect();
            self.figures.item(a.item, 0, NOBODY, false, &mats);
            for shape in &model.shapes {
                self.shade(shape, &mats);
            }
            if a.rest.is_none() && !a.spent {
                let reach = a.velocity.length() * 0.035;
                self.flare(at - dir * 0.6, -dir * reach, 0.02, color(0xf2f7e9, 0.5));
            }
        }
    }
}
