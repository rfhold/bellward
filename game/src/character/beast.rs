//! Draws an animal: one mesh that its joints move, and its shadow.
use crate::{
    draw::*,
    sim::{Actor, Fighter},
};
#[cfg(feature = "native")]
use crate::{
    dress::Shape,
    models::{Corner, Mesh, outline},
    sim::{Beast, beasts::Glb},
};
#[cfg(feature = "native")]
use glam::{Mat4, Vec3};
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
static LOOKS: LazyLock<Vec<Look>> = LazyLock::new(|| Beast::ALL.iter().map(|b| look(*b)).collect());

#[cfg(feature = "native")]
fn look(kind: Beast) -> Look {
    skin_of(kind.file(), kind.model())
}
#[cfg(feature = "native")]
fn skin_of(file: &[u8], model: &crate::sim::beasts::Model) -> Look {
    let glb = Glb::open(file);
    let mut mesh = Mesh::default();
    for piece in glb.pieces() {
        let from = &piece["attributes"];
        let first = mesh.corners.len() as u32;
        let shape = glb.floats::<3>(&from["POSITION"]).into_iter();
        let normals = glb.floats::<3>(&from["NORMAL"]);
        let colors = glb.floats::<4>(&from["COLOR_0"]);
        let slots = glb.slots(&from["JOINTS_0"]);
        let weights = glb.floats::<4>(&from["WEIGHTS_0"]);
        mesh.corners.extend(shape.enumerate().map(|(i, position)| {
            let [r, g, b, _] = colors[i];
            Corner {
                position,
                normal: normals[i],
                color: [r, g, b, 0.],
                uv: [0.; 2],
                slots: slots[i],
                weights: weights[i],
            }
        }));
        let faces = glb.indices(&piece["indices"]).into_iter();
        mesh.indices.extend(faces.map(|i| i + first));
    }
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
impl Beast {
    pub fn bat_mesh() -> &'static Mesh {
        use crate::sim::beasts::Model;
        static BAT: LazyLock<Look> = LazyLock::new(|| skin_of(Model::BAT, Model::bat()));
        &BAT.mesh
    }
    pub fn look(self) -> &'static Look {
        &LOOKS[self as usize]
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
    pub(crate) fn bats(&mut self, i: usize, f: &Fighter, a: &Actor) {
        use crate::sim::beasts::{Clip, Model};
        let Some(owner) = self.figures.owner(i) else {
            return;
        };
        let m = Model::bat();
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
        self.hide(i, b.kind, b.left, &limbs);
    }
    #[cfg(feature = "native")]
    fn hide(&mut self, i: usize, kind: Beast, left: f32, limbs: &[crate::sim::beasts::Limb]) {
        let Some(owner) = self.figures.owner(i) else {
            return;
        };
        let m = kind.model();
        // Wet, frost and glow know the heights of a person.
        let rest = Mat4::from_scale(Vec3::splat(LIKE_US / m.shoulder));
        let mats: Vec<_> = (limbs.iter().zip(&m.joints))
            .map(|(l, j)| {
                let place = Mat4::from_rotation_translation(l.turn, l.at);
                [place * Mat4::from_translation(-j.rest), rest]
            })
            .collect();
        self.skin(owner, kind, left, &mats);
    }
    /// The mesh of a mob, and its shadow until it begins to go.
    #[cfg(feature = "native")]
    pub(crate) fn skin(&mut self, owner: u8, kind: Beast, left: f32, mats: &[[Mat4; 2]]) {
        self.figures.add([Shape::Beast(kind)], owner, mats);
        if left == 1. && !self.moon_shadows {
            for shape in &kind.look().shapes {
                self.shade(shape, mats);
            }
        }
    }
}
