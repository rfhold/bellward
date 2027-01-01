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
        beasts::{Animal, BAT, BAT_FILE, Clip, Glb, Limb, Model, yaw},
    },
};
#[cfg(feature = "native")]
use glam::{Mat4, Quat, Vec2, Vec3};
#[cfg(feature = "native")]
use std::{collections::BTreeMap, sync::LazyLock};

#[cfg(feature = "native")]
mod carriage;
#[cfg(feature = "native")]
mod kin;
#[cfg(feature = "native")]
mod pile;
mod tread;
#[cfg(feature = "native")]
pub use carriage::Bearings;

/// Shoulder height at which effects made for a person have the right size.
const LIKE_US: f32 = 1.3;

#[cfg(feature = "native")]
pub struct Look {
    pub mesh: Mesh,
    /// Corners that stick out: of the skin of each joint, and of pieces of horns.
    shapes: Vec<Vec<Corner>>,
}
/// Parts that only one of the two skeletons has.
#[cfg(feature = "native")]
const BOWMAN: [&str; 3] = ["Hood", "Bow", "Quiver"];
/// What only a dead soldier or a drowned one wears.
#[cfg(feature = "native")]
const GRAVES: [&str; 4] = ["Mail", "Plate", "Helm", "Weed"];
#[cfg(feature = "native")]
const SWORDSMAN: [&str; 4] = ["Helmet", "Crest", "Sword", "Shield"];
/// Clips in which it swings its sword.
#[cfg(feature = "native")]
const SWINGS: [Clip; 2] = [Clip::Striking, Clip::Stomp];
#[cfg(feature = "native")]
static LOOKS: LazyLock<Vec<Look>> = LazyLock::new(|| {
    Beast::ALL
        .iter()
        .map(|b| {
            look(
                b.file(),
                b.model(),
                |part| match b {
                    Beast::Skeleton => !BOWMAN.contains(&part),
                    Beast::Zombie => !GRAVES.contains(&part),
                    _ => true,
                },
                same,
            )
        })
        .collect()
});

#[cfg(feature = "native")]
fn mesh(
    file: &[u8],
    keep: impl Fn(&str) -> bool,
    tint: impl Fn(&str, [f32; 3]) -> [f32; 3],
) -> Mesh {
    let glb = Glb::open(file);
    let mut mesh = Mesh::default();
    let pieces = glb.json["meshes"]
        .list()
        .iter()
        .filter(|m| keep(m["name"].text()))
        .flat_map(|m| {
            m["primitives"]
                .list()
                .iter()
                .map(move |p| (m["name"].text(), p))
        });
    for (part, piece) in pieces {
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
            let [r, g, b] = tint(part, [r, g, b]);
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
fn same(_: &str, color: [f32; 3]) -> [f32; 3] {
    color
}
#[cfg(feature = "native")]
fn look(
    file: &[u8],
    model: &Model,
    keep: impl Fn(&str) -> bool,
    tint: impl Fn(&str, [f32; 3]) -> [f32; 3],
) -> Look {
    let mesh = mesh(file, keep, tint);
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
        static LOOK: LazyLock<Look> =
            LazyLock::new(|| look(SPIDERLING_FILE, &SPIDERLING, |_| true, same));
        &LOOK
    }
    pub fn egg_look(broken: bool) -> &'static Look {
        static EGGS: LazyLock<[Look; 2]> = LazyLock::new(|| {
            let file = include_bytes!("../../assets/animals/egg.glb");
            ["Egg", "Broken"].map(|name| {
                let mesh = mesh(file, |part| part == name, same);
                Look {
                    shapes: vec![outline(&mesh.corners)],
                    mesh,
                }
            })
        });
        &EGGS[usize::from(broken)]
    }
    pub fn bat_look() -> &'static Look {
        static LOOK: LazyLock<Look> = LazyLock::new(|| look(BAT_FILE, &BAT, |_| true, same));
        &LOOK
    }
    pub fn bare_goblin() -> &'static Look {
        static LOOK: LazyLock<Look> = LazyLock::new(|| {
            look(
                Beast::Goblin.file(),
                Beast::Goblin.model(),
                |p| p != "Knife",
                same,
            )
        });
        &LOOK
    }
    /// The skeleton with a bow. The file has the parts of both.
    pub fn bowman() -> &'static Look {
        static LOOK: LazyLock<Look> = LazyLock::new(|| {
            let kind = Beast::Skeleton;
            look(kind.file(), kind.model(), |p| !SWORDSMAN.contains(&p), same)
        });
        &LOOK
    }
    pub fn look(self) -> &'static Look {
        &LOOKS[self as usize]
    }
    pub fn tack(self) -> Option<&'static Mesh> {
        static TACK: LazyLock<Vec<Option<Mesh>>> = LazyLock::new(|| {
            Beast::ALL
                .iter()
                .map(|b| b.tack_file().map(|file| mesh(file, |_| true, same)))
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
    /// The joints of a mob that stands like people, as it carries them. Those of people stay.
    pub(super) fn carried(
        &mut self,
        i: usize,
        joints: &[Vec3; 17],
        f: &Fighter,
        a: &Actor,
    ) -> [Vec3; 17] {
        #[cfg(feature = "native")]
        if f.beast.as_ref().is_some_and(|b| b.kind.upright()) {
            return self.bearings.bones(i, f, a, self.time, joints);
        }
        let _ = (i, f, a);
        *joints
    }
    #[cfg(feature = "native")]
    pub(crate) fn egg(&mut self, at: Vec2, broken: bool, size: f32) {
        self.stirring_egg(at, broken, size, 0.);
    }
    /// `stir`: how far what is inside pushes the sac over, in radians.
    #[cfg(feature = "native")]
    pub(crate) fn stirring_egg(&mut self, at: Vec2, broken: bool, size: f32, stir: f32) {
        let swell = Vec3::new(
            1. + stir.abs() * 0.5,
            1. - stir.abs() * 0.3,
            1. + stir * 0.4,
        );
        let place = Mat4::from_translation(pos(at, 0.))
            * Mat4::from_rotation_z(stir)
            * Mat4::from_rotation_x(stir * 0.6)
            * Mat4::from_scale(swell * size);
        self.draw_skin(
            NOBODY,
            [Shape::Egg { broken }],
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
            [Shape::Bat],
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
            [Shape::Spiderling],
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
            let wolf = Animal::new(Beast::Wolf, i);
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
        } else {
            let mut limbs = limbs;
            self.bearings.carry(i, f, a, self.time, &mut limbs);
            if b.kind == Beast::Skeleton {
                self.sword_smear(i, b, a, &limbs);
                self.bearings.scatter(i, f, a, self.time, &mut limbs);
            }
            if b.kind == Beast::Imp {
                self.stoked(b, a, &limbs);
            }
            if matches!(
                b.kind,
                Beast::Spider
                    | Beast::Bear
                    | Beast::Goblin
                    | Beast::Scorpion
                    | Beast::Zombie
                    | Beast::Crocodile
                    | Beast::Imp
                    | Beast::Ogre
                    | Beast::Wolf
                    | Beast::Ghost
                    | Beast::Vampire
                    | Beast::Werewolf
                    | Beast::Horse
                    | Beast::Donkey
                    | Beast::Camel
                    | Beast::Ibex
                    | Beast::Unicorn
                    | Beast::Bull
                    | Beast::Cow
                    | Beast::Stag
                    | Beast::Sheep
                    | Beast::Goat
                    | Beast::Chicken
                    | Beast::Owl
                    | Beast::Parrot
                    | Beast::Pigeon
                    | Beast::Raven
                    | Beast::Crab
                    | Beast::Troll
                    | Beast::SpiderQueen
                    | Beast::Dracula
                    | Beast::Dragon
            ) {
                self.bearings.drop_dead(i, f, a, &mut limbs);
            }
            let bow = b.kind == Beast::Skeleton
                && f.hand_for(crate::sim::play::Action::Bow, false).is_some();
            let bow = bow || b.knife_away();
            let which = kin::of(i);
            if let Some(look) = kin::other(b.kind, bow, which) {
                let mats = sized(
                    b.model(),
                    &limbs,
                    pos(a.at, a.lift),
                    kin::size(b.kind, which),
                );
                if let Some(owner) = self.figures.owner(i) {
                    let tack = f.mount.is_some().then_some(Shape::Tack(b.kind));
                    let coat = Shape::Kin(b.kind, bow, which);
                    self.draw_skin(owner, [coat].into_iter().chain(tack), look, &mats);
                }
                return;
            }
            if bow {
                let mats = matrices(b.model(), &limbs);
                let (shape, look) = match b.kind {
                    Beast::Goblin => (Shape::BareGoblin, Beast::bare_goblin()),
                    _ => (Shape::Bowman, Beast::bowman()),
                };
                self.other_skin(i, shape, look, &mats);
                return;
            }
            self.hide(i, b.kind, b.left, &limbs, f.mount.is_some());
        }
    }
    /// The air behind a rusty blade, torn like the one behind the weapons of people, and only for as long as
    /// the blow is quick.
    #[cfg(feature = "native")]
    fn sword_smear(&mut self, i: usize, b: &Animal, a: &Actor, limbs: &[Limb]) {
        let Some(act) = b.act.filter(|act| SWINGS.contains(&act.clip) && a.hp > 0.) else {
            return;
        };
        const STEPS: usize = 8;
        let m = b.model();
        let near = (m.hits(act.clip).iter())
            .map(|h| (h - 0.10, h + 0.07))
            .find(|(from, to)| (*from..to + 0.10).contains(&act.time));
        let Some((from, to)) = near else { return };
        let (hand, edge) = m.by(act.clip);
        // The blade lies in the fist at this slant.
        let along = Vec3::new(0., -0.571, 0.821);
        let blade = [edge - along * 0.22, edge + along * 0.32];
        let at = |time: f32| {
            let limb = m.limbs(&m.sample(act.clip, time), pos(a.at, 0.), yaw(a.dir))[hand];
            blade.map(|p| limb.point(p))
        };
        // As far as the body is carried otherwise than its clip.
        let off = limbs[hand].point(blade[1]) - at(act.time)[1];
        let head = act.time.min(to);
        let tail = from.max(head - 0.08);
        let path: Vec<_> = (0..=STEPS)
            .map(|i| at(tail + (head - tail) * i as f32 / STEPS as f32).map(|p| p + off))
            .collect();
        let over = ((act.time - (to - 0.05)) / 0.15).clamp(0., 1.);
        // It begins thin, or the first picture of a blow shows a blot.
        let long = path[0][1].distance(path[STEPS][1]);
        self.torn_air(
            &path,
            0.095 * (long / 0.3).min(1.),
            over,
            i * 211 + act.clip as usize * 31,
        );
    }
    /// The fire in an imp flares up while it winds up, the most in what will strike, and is out
    /// soon after the hit.
    #[cfg(feature = "native")]
    fn stoked(&mut self, b: &Animal, a: &Actor, limbs: &[Limb]) {
        let blows = |c: Clip| matches!(c, Clip::Striking | Clip::Burst) && a.hp > 0.;
        let Some(act) = b.act.filter(|act| blows(act.clip)) else {
            return;
        };
        let m = b.model();
        let hit = m.hits(act.clip)[0];
        let rise = (act.time / hit).min(1.);
        let power = rise * rise.sqrt() * (1. - ((act.time - hit) / 0.16).clamp(0., 1.));
        if power < 0.02 {
            return;
        }
        let flicker = 1. + 0.12 * (self.time * 41. + a.at.x * 7.).sin();
        let gold = Vec3::new(2.3, 1.15, 0.3);
        self.glow(a.at, a.at, gold * 0.42 * power * flicker, 1.25);
        let point = |(joint, local): (usize, Vec3)| limbs[joint].point(local);
        for (at, r) in [
            (point(m.by(act.clip)), 0.105),
            (point(m.by(Clip::Burst)), 0.075),
            (point(m.mouth), 0.05),
        ] {
            let r = r * (0.45 + 0.55 * power) * flicker;
            self.halo(at, r * 3.2, gold.extend(0.55 * power));
            self.halo(at, r * 1.2, Vec3::new(3., 2.3, 1.3).extend(0.9 * power));
        }
    }
    #[cfg(feature = "native")]
    fn hide(&mut self, i: usize, kind: Beast, left: f32, limbs: &[Limb], tame: bool) {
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
        self.draw_skin(owner, [shape], look, mats);
    }
    #[cfg(feature = "native")]
    fn draw_skin(
        &mut self,
        owner: u8,
        shapes: impl IntoIterator<Item = Shape>,
        look: &Look,
        mats: &[[Mat4; 2]],
    ) {
        self.figures.add(shapes, owner, mats);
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
fn matrices(m: &Model, limbs: &[Limb]) -> Vec<[Mat4; 2]> {
    // Wet, frost and glow know the heights of a person.
    let rest = Mat4::from_scale(Vec3::splat(LIKE_US / m.shoulder));
    (limbs.iter().zip(&m.joints))
        .map(|(l, j)| {
            let place = Mat4::from_rotation_translation(l.turn, l.at);
            [place * Mat4::from_translation(-j.rest), rest]
        })
        .collect()
}
/// The same for a body that is a little larger or smaller, from the ground up.
#[cfg(feature = "native")]
fn sized(m: &Model, limbs: &[Limb], foot: Vec3, size: f32) -> Vec<[Mat4; 2]> {
    let grow = Mat4::from_translation(foot)
        * Mat4::from_scale(Vec3::splat(size))
        * Mat4::from_translation(-foot);
    let mut all = matrices(m, limbs);
    all.iter_mut().for_each(|[place, _]| *place = grow * *place);
    all
}
