//! Draws an animal: one mesh that its joints move, and its shadow.
use crate::{
    draw::*,
    sim::{Actor, Fighter},
};
#[cfg(feature = "native")]
use crate::{
    dress::{NOBODY, Shape},
    models::{Corner, Mesh, outline},
    sim::{
        Beast,
        beasts::{BAT, BAT_FILE, Clip, Glb, Model},
    },
};
#[cfg(feature = "native")]
use glam::{Mat4, Quat, Vec2, Vec3};
#[cfg(feature = "native")]
use std::{collections::BTreeMap, sync::LazyLock};

/// Shoulder height at which effects made for a person have the right size.
const LIKE_US: f32 = 1.3;

#[cfg(feature = "native")]
pub struct Look {
    pub mesh: Mesh,
    /// Corners that stick out: of the skin of each joint, and of pieces of horns.
    shapes: Vec<Vec<Corner>>,
}
#[cfg(feature = "native")]
static LOOKS: LazyLock<Vec<Look>> = LazyLock::new(|| {
    Beast::ALL
        .iter()
        .map(|b| look(b.file(), b.model(), false))
        .collect()
});

#[cfg(feature = "native")]
fn mesh(file: &[u8], keep: impl Fn(&str) -> bool) -> Mesh {
    let glb = Glb::open(file);
    let mut mesh = Mesh::default();
    let pieces = glb.json["meshes"]
        .list()
        .iter()
        .filter(|m| keep(m["name"].text()))
        .flat_map(|m| m["primitives"].list());
    for piece in pieces {
        let from = &piece["attributes"];
        let first = mesh.corners.len() as u32;
        let shape = glb.floats::<3>(&from["POSITION"]).into_iter();
        let normals = glb.floats::<3>(&from["NORMAL"]);
        let colors = glb.floats::<4>(&from["COLOR_0"]);
        let skin = from["JOINTS_0"].count().map(|_| {
            (
                glb.slots(&from["JOINTS_0"]),
                glb.floats::<4>(&from["WEIGHTS_0"]),
            )
        });
        mesh.corners.extend(shape.enumerate().map(|(i, position)| {
            let [r, g, b, _] = colors[i];
            Corner {
                position,
                normal: normals[i],
                color: [r, g, b, 0.],
                uv: [0.; 2],
                slots: skin.as_ref().map_or([0; 4], |(slots, _)| slots[i]),
                weights: skin
                    .as_ref()
                    .map_or([1., 0., 0., 0.], |(_, weights)| weights[i]),
            }
        }));
        let faces = glb.indices(&piece["indices"]).into_iter();
        mesh.indices.extend(faces.map(|i| i + first));
    }
    mesh
}
#[cfg(feature = "native")]
fn look(file: &[u8], model: &Model, bare: bool) -> Look {
    let mesh = mesh(file, |name| !bare || name != "Knife");
    let head = model.top.0;
    let far =
        |c: &Corner| model.joints[head].rest.distance(c.position.into()) > 0.34 * model.shoulder;
    let mut pieces: BTreeMap<usize, Vec<&[Corner]>> = BTreeMap::new();
    for (face, part) in mesh.corners.chunks_exact(3).zip(parts(&mesh.corners)) {
        pieces.entry(part).or_default().push(face);
    }
    let mut skin: BTreeMap<(usize, usize, i32), Vec<Corner>> = BTreeMap::new();
    for (part, faces) in pieces {
        // One shape around a pair of antlers would throw the shadow of a tent.
        let all = || faces.iter().copied().flatten();
        let horn = all().any(far) && all().all(|c| most(c) == head);
        for face in &faces {
            let middle = face.iter().map(|c| c.position[1]).sum::<f32>() / 3.;
            for c in *face {
                let key = if horn {
                    (head, part + 1, (middle / 0.16) as i32)
                } else {
                    (most(c), 0, 0)
                };
                skin.entry(key).or_default().push(*c);
            }
        }
    }
    skin.retain(|_, s| s.len() > 2);
    Look {
        shapes: skin.values().map(|s| outline(s)).collect(),
        mesh,
    }
}
/// The joint that moves a corner most.
#[cfg(feature = "native")]
fn most(c: &Corner) -> usize {
    let most = (0..4).max_by(|&a, &b| c.weights[a].total_cmp(&c.weights[b]));
    usize::from(c.slots[most.unwrap()])
}
/// For each face the first face of the piece it hangs together with.
#[cfg(feature = "native")]
fn parts(corners: &[Corner]) -> Vec<usize> {
    let mut parts: Vec<usize> = (0..corners.len() / 3).collect();
    let root = |parts: &[usize], mut i: usize| {
        while parts[i] != i {
            i = parts[i];
        }
        i
    };
    let mut seen = BTreeMap::new();
    for (i, c) in corners.iter().enumerate() {
        let key = c.position.map(|v| (v * 2000.).round() as i32);
        let other = *seen.entry(key).or_insert(i / 3);
        let (a, b) = (root(&parts, i / 3), root(&parts, other));
        parts[a.max(b)] = a.min(b);
    }
    (0..parts.len()).map(|i| root(&parts, i)).collect()
}
#[cfg(feature = "native")]
const SPIDERLING_FILE: &[u8] = include_bytes!("../../assets/animals/spiderling.glb");
#[cfg(feature = "native")]
static SPIDERLING: LazyLock<Model> = LazyLock::new(|| Model::read(&Glb::open(SPIDERLING_FILE)));

#[cfg(feature = "native")]
impl Beast {
    pub fn spiderling_look() -> &'static Look {
        static LOOK: LazyLock<Look> = LazyLock::new(|| look(SPIDERLING_FILE, &SPIDERLING, false));
        &LOOK
    }
    pub fn egg_look(broken: bool) -> &'static Look {
        static EGGS: LazyLock<[Look; 2]> = LazyLock::new(|| {
            let file = include_bytes!("../../assets/animals/egg.glb");
            ["Egg", "Broken"].map(|name| {
                let mesh = mesh(file, |part| part == name);
                Look {
                    shapes: vec![outline(&mesh.corners)],
                    mesh,
                }
            })
        });
        &EGGS[usize::from(broken)]
    }
    pub fn bat_look() -> &'static Look {
        static LOOK: LazyLock<Look> = LazyLock::new(|| look(BAT_FILE, &BAT, false));
        &LOOK
    }
    pub fn bare_goblin() -> &'static Look {
        static LOOK: LazyLock<Look> =
            LazyLock::new(|| look(Beast::Goblin.file(), Beast::Goblin.model(), true));
        &LOOK
    }
    pub fn look(self) -> &'static Look {
        &LOOKS[self as usize]
    }
    pub fn tack(self) -> Option<&'static Mesh> {
        static TACK: LazyLock<Vec<Option<Mesh>>> = LazyLock::new(|| {
            Beast::ALL
                .iter()
                .map(|b| b.tack_file().map(|file| mesh(file, |_| true)))
                .collect()
        });
        TACK[self as usize].as_ref()
    }
}
impl Actor {
    /// Size of the body for effects that were made for a person.
    pub(crate) fn bulk(&self) -> f32 {
        let model = self.kind.beast().map(|b| b.model());
        model.map_or(1., |m| (m.shoulder / LIKE_US).clamp(0.3, 1.1))
    }
}

impl Frame {
    #[cfg(feature = "native")]
    pub(crate) fn egg(&mut self, at: Vec2, broken: bool, size: f32) {
        let place = Mat4::from_translation(pos(at, 0.)) * Mat4::from_scale(Vec3::splat(size));
        self.draw_skin(
            NOBODY,
            Shape::Egg { broken },
            Beast::egg_look(broken),
            &[[place, Mat4::IDENTITY]],
        );
    }
    #[cfg(feature = "native")]
    pub(crate) fn flying_bat(&mut self, at: Vec3, yaw: f32, time: f32) {
        let pose = BAT.round(Clip::Flying, time);
        let limbs = BAT.limbs(&pose, at, Quat::from_rotation_y(yaw));
        self.draw_skin(
            NOBODY,
            Shape::Bat,
            Beast::bat_look(),
            &matrices(&BAT, &limbs),
        );
    }
    #[cfg(feature = "native")]
    pub(crate) fn spiderling(&mut self, at: Vec2, yaw: f32, time: f32) {
        let pose = SPIDERLING.round(Clip::Running, time);
        let limbs = SPIDERLING.limbs(&pose, pos(at, 0.), Quat::from_rotation_y(yaw));
        self.draw_skin(
            NOBODY,
            Shape::Spiderling,
            Beast::spiderling_look(),
            &matrices(&SPIDERLING, &limbs),
        );
    }
    #[cfg(feature = "native")]
    pub(crate) fn bats(&mut self, i: usize, f: &Fighter, a: &Actor) {
        let Some(owner) = self.figures.owner(i) else {
            return;
        };
        let m = &*BAT;
        let way = f.roll_dir;
        let yaw = glam::Quat::from_rotation_y(way.x.atan2(way.y));
        let u = f.roll as f32 / crate::sim::ROLL_TICKS as f32;
        let rise = (u * std::f32::consts::PI).sin();
        for k in 0..7 {
            let t = k as f32 * 2.4 + u * 5.;
            let place = a.at + way.perp() * (t.cos() * 0.46) - way * (0.11 * k as f32);
            let at = pos(place, 0.7 + 0.65 * rise + 0.39 * t.sin());
            let pose = m.round(Clip::Flying, self.time + k as f32 * 0.13);
            let limbs = m.limbs(&pose, at, yaw);
            let mats: Vec<_> = limbs
                .iter()
                .zip(&m.joints)
                .map(|(l, j)| {
                    let transform = Mat4::from_rotation_translation(l.turn, l.at);
                    [transform * Mat4::from_translation(-j.rest), Mat4::IDENTITY]
                })
                .collect();
            self.figures.add([Shape::Bat], owner, &mats);
        }
    }
    pub(crate) fn beast(&mut self, i: usize, f: &Fighter, a: &Actor) {
        let b = f.beast.as_ref().unwrap();
        let limbs = f.limbs(a);
        self.hands[i] = [limbs[b.model().mouth.0].point(b.model().mouth.1); 2];
        #[cfg(feature = "native")]
        if b.human_shape() && f.doll.is_none() {
            let joints = crate::stance::pose(a, f, (self.time * 60.) as u32);
            let owner = self.figures.owners.len();
            self.dress(i, &joints, f, a);
            if self.figures.owners.get(owner) != Some(&i) {
                return;
            }
            let wolf = crate::sim::beasts::Animal::new(Beast::Wolf, i);
            let mats = matrices(wolf.model(), &wolf.limbs(a, 0.));
            if self.moon_shadows {
                self.figures.add([Shape::WolfShadow], owner as u8, &mats);
            } else {
                for shape in &Beast::Wolf.look().shapes {
                    self.shade(shape, &mats);
                }
            }
        } else if b.bat() {
            self.other_skin(
                i,
                Shape::Bat,
                Beast::bat_look(),
                &matrices(&BAT, &b.bat_limbs(a)),
            );
        } else if b.knife_away() {
            self.other_skin(
                i,
                Shape::BareGoblin,
                Beast::bare_goblin(),
                &matrices(b.model(), &limbs),
            );
        } else {
            self.hide(i, b.kind, b.left, &limbs, f.mount.is_some());
        }
    }
    #[cfg(feature = "native")]
    fn hide(
        &mut self,
        i: usize,
        kind: Beast,
        left: f32,
        limbs: &[crate::sim::beasts::Limb],
        tame: bool,
    ) {
        let Some(owner) = self.figures.owner(i) else {
            return;
        };
        let m = kind.model();
        let mats = matrices(m, limbs);
        self.skinned(owner, kind, left, &mats, tame);
    }
    #[cfg(feature = "native")]
    fn other_skin(&mut self, i: usize, shape: Shape, look: &Look, mats: &[[Mat4; 2]]) {
        let Some(owner) = self.figures.owner(i) else {
            return;
        };
        self.draw_skin(owner, shape, look, mats);
    }
    #[cfg(feature = "native")]
    fn draw_skin(&mut self, owner: u8, shape: Shape, look: &Look, mats: &[[Mat4; 2]]) {
        self.figures.add([shape], owner, mats);
        if !self.moon_shadows {
            for part in &look.shapes {
                self.shade(part, mats);
            }
        }
    }
    /// The mesh of a mob, and its shadow until it begins to go.
    #[cfg(feature = "native")]
    pub(crate) fn skin(&mut self, owner: u8, kind: Beast, left: f32, mats: &[[Mat4; 2]]) {
        self.skinned(owner, kind, left, mats, false);
    }
    #[cfg(feature = "native")]
    fn skinned(&mut self, owner: u8, kind: Beast, left: f32, mats: &[[Mat4; 2]], tame: bool) {
        let parts = std::iter::once(Shape::Beast(kind)).chain(tame.then_some(Shape::Tack(kind)));
        self.figures.add(parts, owner, mats);
        if left == 1. && !self.moon_shadows {
            for shape in &kind.look().shapes {
                self.shade(shape, mats);
            }
        }
    }
}

#[cfg(feature = "native")]
fn matrices(m: &Model, limbs: &[crate::sim::beasts::Limb]) -> Vec<[Mat4; 2]> {
    // Wet, frost and glow know the heights of a person.
    let rest = Mat4::from_scale(Vec3::splat(LIKE_US / m.shoulder));
    (limbs.iter().zip(&m.joints))
        .map(|(l, j)| {
            let place = Mat4::from_rotation_translation(l.turn, l.at);
            [place * Mat4::from_translation(-j.rest), rest]
        })
        .collect()
}
