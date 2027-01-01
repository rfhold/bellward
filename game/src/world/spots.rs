//! What can be worked: the rocks, the ancient trees and the plants. Their models come from
//! `art/world`, reeds and bushes are drawn like those of the land. Common trees and boulders are in
//! `landscape.rs`.
use crate::{
    draw::*,
    models::{Facet, facets},
    sim::{
        Actor, Plant, Snapshot, Sort, Spot,
        land::{BREAKUP, Damage, LANDING},
        play::Play,
    },
    terrain::Tree,
    world::wild::{Crown, PLANTS, Sway},
};
use glam::{Mat3, Quat, Vec2, Vec3};
use std::{collections::HashMap, f32::consts::TAU, sync::OnceLock};

type Model = HashMap<String, Vec<Facet>>;

/// The facets of a model by state.
fn model(sort: Sort) -> Option<&'static Model> {
    macro_rules! file {
        ($name:literal) => {
            include_bytes!(concat!("../../assets/world/", $name, ".glb"))
        };
    }
    static ALL: [OnceLock<Model>; Sort::ALL.len()] = [const { OnceLock::new() }; Sort::ALL.len()];
    let data: &'static [u8] = match sort {
        Sort::Ancient => file!("ancient-tree"),
        Sort::Sandstone => file!("sandstone"),
        Sort::Slate => file!("slate"),
        Sort::Quartz => file!("quartz"),
        Sort::Greenstone => file!("greenstone"),
        Sort::Basalt => file!("basalt"),
        Sort::Hemp => file!("hemp"),
        Sort::Flax => file!("flax"),
        Sort::Heartleaf => file!("heartleaf"),
        Sort::Quickroot => file!("quickroot"),
        Sort::Berries => file!("berry-bush"),
        Sort::DatePalm => file!("date-palm"),
        Sort::Cactus => file!("cactus"),
        Sort::Moss => file!("mossy-stone"),
        Sort::Mussels | Sort::SeaMussels => file!("mussels"),
        Sort::CoconutPalm => file!("coconut-palm"),
        Sort::Shell => file!("shell"),
        Sort::Wheat => file!("wheat"),
        Sort::Hive => file!("hive"),
        Sort::Mushrooms => file!("mushrooms"),
        Sort::SwampHerbs => file!("swamp-herbs"),
        Sort::Lichen => file!("lichen"),
        Sort::Nightshade => file!("nightshade"),
        Sort::Tree | Sort::Boulder | Sort::Reeds | Sort::Bush => return None,
    };
    Some(ALL[sort as usize].get_or_init(|| {
        let mut out = Model::new();
        for f in facets(data) {
            let state = f.part.split('/').next().unwrap_or_default().to_string();
            out.entry(state).or_default().push(f);
        }
        out
    }))
}
#[test]
fn harvested_plants_have_distinct_full_and_picked_meshes() {
    for sort in [
        Sort::DatePalm,
        Sort::Cactus,
        Sort::CoconutPalm,
        Sort::Shell,
        Sort::SeaMussels,
        Sort::Wheat,
        Sort::Hive,
        Sort::Mushrooms,
        Sort::SwampHerbs,
        Sort::Lichen,
        Sort::Nightshade,
    ] {
        let mesh = model(sort).unwrap();
        assert!(!mesh["picked"].is_empty());
        assert!(mesh["full"].len() > mesh["picked"].len());
    }
}
/// Where the trunk of an ancient tree is cut.
const CUT: f32 = 0.62;
/// Height of cut reeds.
const CUT_REEDS: f32 = 0.16;

/// How a model is put down.
struct Put<'a> {
    at: Vec2,
    turn: f32,
    size: f32,
    /// Every rock is wider, higher and more slanted than its model in its own way.
    shape: Mat3,
    sway: Sway,
    /// Below ground rocks get the light of the caves.
    kind: f32,
    tint: &'a dyn Fn(Vec3) -> Vec3,
}

/// The shape of one rock among its kind. Its foot keeps nearly the size of the model, for walls of
/// rock stay where they are.
fn grown(key: usize) -> Mat3 {
    let of = |n: usize, low: f32, high: f32| low + (high - low) * rand(key + n);
    Mat3::from_cols(
        Vec3::X * of(13, 0.86, 1.14),
        glam::vec3(of(15, -0.2, 0.2), of(17, 0.72, 1.36), of(19, -0.2, 0.2)),
        Vec3::Z * of(23, 0.86, 1.14),
    )
}

impl Frame {
    fn put(&mut self, facets: &[Facet], how: &Put, bend: &dyn Fn(Vec3) -> Vec3) {
        let turn = Quat::from_rotation_y(how.turn);
        for f in facets {
            let p = f.corners.map(|c| {
                let mut v = bend(turn * (how.shape * c * how.size));
                if f.leaf {
                    // The higher, the farther. Leaves of a tree do not follow it that far.
                    let high = v.y.clamp(0., 3.);
                    v += pos(how.sway.breeze, how.sway.gust * 0.5) * high * 0.55;
                }
                pos(how.at, 0.) + v
            });
            self.face(p, (how.tint)(f.color), how.kind);
            if p.iter().any(|v| v.y > 0.) && self.faces_light(p) {
                self.shadow(p.map(|v| v.with_y(v.y.max(0.))));
            }
        }
    }
    /// A rock or an ancient tree. `false`: it has no model, `landscape.rs` draws it.
    pub(crate) fn special(
        &mut self,
        sort: Sort,
        key: usize,
        a: Actor,
        damage: Damage,
        sway: Sway,
    ) -> bool {
        let Some(model) = model(sort).filter(|_| !sort.plant()) else {
            return false;
        };
        let hot = a.heat.clamp(0., 1.);
        let below = a.lift < -1.75;
        let shake = 0.4 * a.flinch * (a.flinch * 45.).sin();
        let shade = if sort.rock() {
            0.86 + 0.24 * rand(key + 11)
        } else {
            1.
        };
        let put = Put {
            at: a.at,
            turn: rand(key + 3) * TAU,
            size: 0.94 + 0.14 * rand(key + 5),
            shape: if sort.rock() {
                grown(key)
            } else {
                Mat3::IDENTITY
            },
            sway,
            kind: if below { 180. } else { 1. },
            tint: &|c| {
                let grey = Vec3::splat(c.dot(glam::vec3(0.3, 0.55, 0.15)));
                let c = if below { c.lerp(grey, 0.35) * 0.62 } else { c };
                (c * shade)
                    .lerp(rgb(0xa7d9dc), a.chill.clamp(0., 1.) * 0.4)
                    .lerp(rgb(0xff5a1c), hot * 0.45)
            },
        };
        let still = |v: Vec3| v;
        if sort.rock() {
            if !below {
                self.skirt(a.at, 1.2, 0.12, key);
            }
            let lump = model["full"][key % model["full"].len()].color * shade;
            for n in 0..key % 4 {
                let angle = put.turn + (n as f32 + rand(key + n + 21)) * 2.1;
                let size = 0.09 + 0.17 * rand(key + n + 25);
                let p = a.at + Vec2::from_angle(angle) * (1.02 + 0.4 * rand(key + n + 29));
                self.cobble(pos(p, 0.), size, size * 0.8, key + n, lump);
            }
            if a.hp <= 0. {
                self.put(&model["rubble"], &put, &still);
            } else if damage.pieces == 0 {
                let nudge = pos(a.dir * shake * 0.12, 0.);
                self.put(&model["full"], &put, &|v| v + nudge * v.y);
            } else {
                // The highest number comes off first, or upper pieces would float.
                for piece in 1..=4_usize.saturating_sub(damage.pieces.into()) {
                    self.put(&model[&format!("piece{piece}")], &put, &still);
                }
            }
            return true;
        }
        self.skirt(a.at, 1.7, 0.14, key);
        if a.hp > 0. {
            let lean = pos(a.dir * shake, 0.);
            self.put(&model["full"], &put, &|v| v + lean * (v.y * 0.12).powi(2));
            return true;
        }
        self.put(&model["stump"], &put, &still);
        if damage.fall == 0 || damage.fall >= BREAKUP {
            return true;
        }
        let fall = self.ticks(damage.fall.into());
        let t = (fall / LANDING as f32).min(1.);
        let bounce = (fall - LANDING as f32).max(0.);
        let angle = 1.5 * t * t * (0.61 + 0.39 * t)
            - 0.05 * (bounce * 0.43).sin().abs() * (-0.14 * bounce).exp();
        let axis = UP.cross(pos(a.dir, 0.)).normalize_or(Vec3::Z);
        let (over, cut) = (Quat::from_axis_angle(axis, angle), UP * CUT);
        let tip = |v: Vec3| cut + over * (v - cut);
        self.put(&model["trunk"], &put, &tip);
        // The crown goes down with it.
        let crown: Vec<Facet> = (model["full"].iter())
            .filter(|f| f.corners.iter().all(|c| c.y > 1.6))
            .cloned()
            .collect();
        self.put(&crown, &put, &tip);
        true
    }
    pub(crate) fn plant_shows(&self, sort: Sort, at: Vec2, more: f32) -> bool {
        let (radius, height) = match sort {
            Sort::DatePalm => (3., 5.4),
            Sort::CoconutPalm => (3.6, 6.),
            _ => (1.6, 1.8),
        };
        self.shows(at, radius + more, height)
    }
    pub(crate) fn plants(&mut self, state: &Snapshot, play: &Play) {
        for (i, p) in play.plants.iter().enumerate() {
            if !self.covered(p.at, p.lift) && self.plant_shows(p.sort, p.at, 0.) {
                self.crop(state, play, i);
            }
        }
    }
    pub(crate) fn crop(&mut self, state: &Snapshot, play: &Play, i: usize) {
        let plant = play.plants[i];
        let worked = (play.fighters.iter()).any(|f| {
            f.toil
                .is_some_and(|t| t.spot == Spot::Plant(i) && t.age > 8)
        });
        let id = PLANTS + i;
        let mut sway = self.sway(state, plant.at, id);
        if worked {
            sway.breeze += Vec2::new(
                (self.time * 19.).sin() * 0.09,
                (self.time * 23.).cos() * 0.06,
            );
        }
        let mut key = [0.; 18];
        (key[0], key[1]) = (plant.at.x, plant.at.y);
        key[2] = 1. + f32::from(u8::from(plant.gone.is_some()));
        key[3] = plant.lift;
        self.piece(id, key, sway, true, &|f, sway| {
            let first = f.solid.len();
            f.plant_of(&plant, id, sway);
            if plant.lift > 0. {
                f.raise(first, plant.lift);
            }
            if plant.lift < 0. {
                for v in &mut f.solid[first..] {
                    v.position[1] += plant.lift;
                    if v.ink[2] == 1. && v.position[1] > plant.lift + 0.12 {
                        v.ink[2] = 182.;
                    }
                }
            }
        });
    }
    fn plant_of(&mut self, p: &Plant, key: usize, sway: Sway) {
        let picked = p.gone.is_some();
        let turn = rand(key * 7) * TAU;
        if let Some(model) = model(p.sort) {
            let put = Put {
                at: p.at,
                turn,
                kind: 1.,
                size: if p.sort.foot().is_some() {
                    1.
                } else {
                    0.92 + 0.2 * rand(key * 7 + 1)
                },
                shape: Mat3::IDENTITY,
                sway,
                tint: &|c| c,
            };
            self.put(&model[if picked { "picked" } else { "full" }], &put, &|v| v);
            return;
        }
        if p.sort == Sort::Reeds {
            for k in 0..5 {
                let d = circle(k as f32 * 2.4 + turn) * 0.13 * k as f32;
                self.stand_of_reeds(p.at + d, key % 97 + k, picked, sway);
            }
            return;
        }
        // Low boughs from one root, a clump of leaves on each.
        let bark = rgb(0x5d4334);
        let count = 5;
        for k in 0..count {
            let n = key * 5 + k * 31;
            let d = circle(turn + k as f32 * TAU / count as f32 + rand(n) * 0.5);
            let out = if k == 0 {
                0.08
            } else {
                0.36 + 0.1 * rand(n + 1)
            };
            let high = if k == 0 {
                0.82
            } else {
                0.42 + 0.2 * rand(n + 2)
            };
            let root = pos(p.at + d * 0.06, 0.);
            let tip = pos(p.at + d * out + sway.breeze * high, high);
            self.stick(root, tip, 0.026, 0.014, bark);
            if picked {
                let side = circle(turn + k as f32 * 1.9);
                self.stick(
                    root.lerp(tip, 0.6),
                    tip + pos(side * 0.12, 0.08),
                    0.013,
                    0.007,
                    bark,
                );
                if k > 0 {
                    continue;
                }
            }
            let still = |_: f32| Vec3::ZERO;
            let crown = Crown {
                key: n,
                stem: &still,
                trunk: &still,
                turn: Quat::IDENTITY,
                scale: 1.,
                spread: 1.,
                habit: 0.,
                bounce: 0.,
                charred: 0.,
                chill: 0.,
                bark,
                gust: sway.gust,
            };
            let leaf = rgb([0x5a6b3a, 0x64713b, 0x4f6440][n % 3]).lerp(rgb(0x4f6a5c), 0.14);
            let r = if picked {
                0.17
            } else {
                0.31 + 0.07 * rand(n + 4)
            };
            let middle = if picked {
                tip * Vec3::new(1., 0.5, 1.)
            } else {
                tip
            };
            self.clump(&crown, Tree::Oak, middle, pos(d, 0.), r, leaf, n);
        }
    }
    fn stand_of_reeds(&mut self, at: Vec2, key: usize, picked: bool, sway: Sway) {
        let first = self.solid.len();
        self.reeds(at, key);
        if picked {
            // The sickle leaves stubble: what reaches higher is gone.
            let blades = self.solid.split_off(first);
            let low = |t: &&[Vertex]| t.iter().any(|v| v.position[1] < CUT_REEDS);
            for v in blades.chunks_exact(3).filter(low).flatten() {
                let mut v = *v;
                v.position[1] = v.position[1].min(CUT_REEDS);
                self.solid.push(v);
            }
        }
        for v in &mut self.solid[first..] {
            let high = v.position[1].max(0.);
            let shift = sway.breeze * high * high;
            v.position[0] += shift.x;
            v.position[2] += shift.y;
            if v.ink[2] == 146. {
                // It sways as a whole, not blade by blade.
                v.ink = [0., 0., 1., 0.];
            }
        }
    }
}
