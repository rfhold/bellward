use super::{
    Actor, Beast, Body, DT, Fighter,
    beasts::{Limb, rigged},
    land::{self, Land},
    solid::Solid,
};
use crate::terrain::cave;
use glam::{IVec2, Quat, Vec2, Vec3, Vec3Swizzles, vec3};
use rapier3d::prelude::*;
use std::collections::{BTreeMap, BTreeSet};

const PART: [usize; 17] = [0, 0, 1, 1, 2, 0, 3, 4, 1, 5, 6, 0, 7, 8, 1, 9, 10];
const MASS: [f32; 11] = [13., 22., 6., 7.5, 5., 2.5, 2., 7.5, 5., 2.5, 2.];

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Doll {
    pub joints: [Vec3; 17],
    pub head: Quat,
    /// Every joint of an animal. Empty for people.
    pub(crate) limbs: Vec<Limb>,
    asleep: bool,
}

impl Doll {
    pub fn resting(&self) -> bool {
        self.asleep
    }
}

/// A stiff part of a fallen body: capsules from end to end with their radius.
pub(crate) struct Piece {
    pub segments: Vec<(Vec3, Vec3, f32)>,
    pub mass: f32,
    pub speed: Vec3,
}
/// What holds two parts together.
pub(crate) struct Bond {
    pub parts: [usize; 2],
    pub at: Vec3,
    pub axis: Vec3,
    /// How far it turns around the axis, and how far the axis may lean. 0 makes a hinge.
    pub limits: [f32; 2],
    pub cone: f32,
}
/// How the joints follow the parts: each has its part and its place there.
enum Follow {
    Person([Vec3; 17], Quat),
    Beast(Beast, Vec<(usize, Limb)>),
}
struct Rig {
    handles: Vec<RigidBodyHandle>,
    masses: Vec<f32>,
    follow: Follow,
    /// Share of a blast that this body takes, against a person.
    force: f32,
    /// Heights of hips and chest below which it lies.
    flat: [f32; 2],
    /// Steps in which new contacts may not wake it.
    settled: u8,
}

/// Something of the world near a fallen body: a column of `Solid`, or a tile of the ground.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Near {
    Column(u32),
    Ground([i32; 2]),
    Cave([i32; 2]),
    Ceiling([i32; 2]),
}
/// How far around a fallen body the world is solid, how far it moves before that is looked up
/// again, and the side of a tile of the ground.
const NEAR: f32 = 4.;
const MOVED: f32 = 1.;
const TILE: f32 = 2.;
/// What lies closer than this is there at once. Of the rest a few pieces follow each tick, so that
/// a blast that throws down everyone does not cost all of it in one step.
const TOUCH: f32 = 0.6;
const PIECES: usize = 10;

/// While no more than this lie, one physics world holds them all. Whoever falls after them goes
/// into the share of the place, squares with this side, and the shares are worked out side by side.
/// Bodies of two shares go through each other, but only where many lie at once.
const FEW: usize = 24;
const SHARES: usize = 8;
const SQUARE: f32 = 12.;

pub(super) struct Physics {
    shares: Vec<Share>,
    /// The share of each fallen body.
    of: Vec<Option<usize>>,
    /// Corners of the world. None for the small field, which has one share.
    ends: Option<(Vec2, Vec2)>,
}
struct Share {
    world: PhysicsWorld,
    rigs: Vec<Option<Rig>>,
    /// Pushes of this tick.
    kicks: Vec<(usize, Vec3)>,
    /// Trees and rocks by number, and pieces of the world. In order, or two equal worlds would take
    /// different courses.
    terrain: BTreeMap<usize, RigidBodyHandle>,
    near: BTreeMap<Near, RigidBodyHandle>,
    /// Where each fallen body was when its surroundings were looked up.
    seen: BTreeMap<usize, Vec3>,
    /// Whether some of that is still to come.
    more: bool,
}

/// Up, to the side and forward of a body, from its chest.
fn facing(p: &[Vec3; 17]) -> (Vec3, Vec3, Vec3) {
    let up = (p[3] - p[2]).normalize_or(Vec3::Y);
    let side = (p[14] - p[8]).normalize_or(Vec3::X);
    (up, side, side.cross(up).normalize_or(Vec3::Z))
}

impl Piece {
    pub fn center(&self) -> Vec3 {
        let (a, b, _) = self.segments[0];
        (a + b) * 0.5
    }
}
/// The parts of a person, from its joints.
fn person(p: &[Vec3; 17], speeds: &[Vec3; 11]) -> (Vec<Piece>, Vec<Bond>) {
    let (up, side, _) = facing(p);
    let mut segments = [(p[0], p[1], 0.145); 11];
    segments[0] = (p[5], p[11], 0.143);
    segments[1] = (p[2] - up * 0.05, p[3] - up * 0.09, 0.153);
    segments[2] = (p[4] + up * 0.07, p[4] + up * 0.156, 0.128);
    for (i, j) in [
        (3, 5),
        (4, 6),
        (5, 8),
        (6, 9),
        (7, 11),
        (8, 12),
        (9, 14),
        (10, 15),
    ] {
        let r = [0.099, 0.082, 0.072, 0.063][(i - 3) % 4];
        let d = (p[j + 1] - p[j]).normalize_or(-up);
        segments[i] = (p[j] + d * r * 0.75, p[j + 1] - d * r * 0.32, r);
    }
    let pieces = (0..11).map(|i| Piece {
        segments: vec![segments[i]],
        mass: MASS[i],
        speed: speeds[i],
    });
    let mut bonds = vec![];
    let mut connect = |i, j, at, axis: Vec3, limits, cone| {
        bonds.push(Bond {
            parts: [i, j],
            at,
            axis: axis.normalize_or(side),
            limits,
            cone,
        });
    };
    connect(0, 1, p[1].lerp(p[2], 0.46), up, [-0.35, 0.35], 0.34);
    connect(1, 2, p[3], up, [-0.6, 0.6], 0.5);
    for (part, j) in [(3, 5), (5, 8), (7, 11), (9, 14)] {
        let leg = j == 5 || j == 11;
        let a = (p[j + 1] - p[j]).normalize_or(-up);
        let b = (p[j + 2] - p[j + 1]).normalize_or(-up);
        let twist = if leg { 0.53 } else { 0.98 };
        connect(
            usize::from(!leg),
            part,
            p[j],
            a,
            [-twist, twist],
            if leg { 0.9 } else { 1.7 },
        );
        let angle = a.angle_between(b);
        let axis = a.cross(b).normalize_or(if leg { side } else { -side });
        connect(
            part,
            part + 1,
            p[j + 1],
            axis,
            [-angle, ((if leg { 1.95 } else { 2.1 }) - angle).max(0.)],
            0.,
        );
    }
    (pieces.collect(), bonds)
}

impl Physics {
    pub fn of(land: &Land, actors: &[Actor]) -> Self {
        let ends = land.solid.map(|solid| (solid.low, solid.high));
        Self {
            shares: vec![ends.map_or_else(|| Share::field(actors), Share::world)],
            of: vec![],
            ends,
        }
    }
    /// A tree or rock that stands here, also again.
    pub fn stand(&mut self, id: usize, actor: &Actor) {
        self.shares.iter_mut().for_each(|s| s.stand(id, actor));
    }
    /// Where somebody who falls here goes.
    fn share(&mut self, id: usize, at: Vec2) -> &mut Share {
        let lie = self.of.iter().flatten().count();
        let mut share = 0;
        if let Some(ends) = self.ends.filter(|_| lie >= FEW) {
            // No two squares that touch have the same.
            let square = (at / SQUARE).floor().as_ivec2();
            share = (square.x + 3 * square.y).rem_euclid(SHARES as i32) as usize;
            while self.shares.len() <= share {
                self.shares.push(Share::world(ends));
            }
        }
        if self.of.len() <= id {
            self.of.resize(id + 1, None);
        }
        self.of[id] = Some(share);
        &mut self.shares[share]
    }
    /// `low` is a pose above the floor at `lift`. The physics knows only heights in the world.
    pub fn fall(&mut self, id: usize, low: [Vec3; 17], lift: f32, velocity: Vec3) -> Doll {
        self.share(id, low[0].xz()).fall(id, low, lift, velocity)
    }
    /// Put somebody back who lay there before. `still`: it had come to rest.
    pub fn lay(&mut self, id: usize, low: [Vec3; 17], lift: f32, head: Quat, still: bool) -> Doll {
        let speeds = [Vec3::ZERO; 11];
        self.share(id, low[0].xz())
            .person(id, low, lift, head, speeds, still)
    }
    /// The same for an animal, from every joint of it.
    pub fn topple(
        &mut self,
        id: usize,
        kind: Beast,
        limbs: Vec<Limb>,
        lift: f32,
        velocity: Vec3,
    ) -> Doll {
        self.share(id, limbs[0].at.xz())
            .topple(id, kind, limbs, lift, velocity)
    }
    pub fn remove(&mut self, id: usize) {
        if let Some(share) = self.of.get_mut(id).and_then(Option::take) {
            self.shares[share].remove(id);
        }
    }
    /// One tick for all who lie, and the floors, walls, trees and ground around them.
    pub fn step(&mut self, land: &Land, actors: &[Actor], fighters: &mut [Fighter]) {
        for (id, f) in fighters.iter_mut().enumerate() {
            if f.doll.is_some() && f.impulse != Vec3::ZERO {
                let share = self.of[id].unwrap();
                let bones = f.beast.as_ref().map(|b| b.bones);
                if bones == Some(super::beasts::Bones::Scattered) {
                    self.shares[share].scatter(id);
                }
                (self.shares[share].kicks).push((id, std::mem::take(&mut f.impulse)));
                f.down_ticks = 0;
            }
        }
        let all: &[Fighter] = fighters;
        let mut busy: Vec<_> = (self.shares.iter_mut().enumerate())
            .filter(|(k, s)| *k == 0 || s.busy())
            .map(|(_, s)| s)
            .collect();
        let dolls: Vec<(usize, Doll)> = if let [one] = &mut busy[..] {
            one.step(land, actors, all)
        } else {
            std::thread::scope(|scope| {
                let work = |s| scope.spawn(move || Share::step(s, land, actors, all));
                let hands: Vec<_> = busy.into_iter().map(work).collect();
                (hands.into_iter())
                    .flat_map(|hand| hand.join().unwrap())
                    .collect()
            })
        };
        for (id, doll) in dolls {
            fighters[id].doll = Some(doll);
        }
    }
}

impl Share {
    fn empty() -> Self {
        let mut world = PhysicsWorld::new();
        world.integration_parameters.dt = DT;
        world.integration_parameters.num_solver_iterations = 9;
        world.integration_parameters.normalized_allowed_linear_error = 0.001;
        Self {
            world,
            terrain: BTreeMap::new(),
            rigs: vec![],
            kicks: vec![],
            near: BTreeMap::new(),
            seen: BTreeMap::new(),
            more: false,
        }
    }
    /// Only the ends of the world. The rest comes with each fall.
    fn world((low, high): (Vec2, Vec2)) -> Self {
        let mut physics = Self::empty();
        for (at, out) in [
            (low, Vec3::X),
            (low, Vec3::Z),
            (high, Vec3::NEG_X),
            (high, Vec3::NEG_Z),
        ] {
            physics.world.insert(
                RigidBodyBuilder::fixed().translation(vec3(at.x, 0., at.y)),
                ColliderBuilder::halfspace(rapier3d::na::Unit::new_unchecked(out)),
            );
        }
        physics
    }
    /// Somebody lies here, or something is left from the last one who did.
    fn busy(&self) -> bool {
        !self.near.is_empty() || self.rigs.iter().any(Option::is_some)
    }
    /// Keeps the floors, walls, trees and ground around every fallen body.
    fn surround(&mut self, land: &Land, actors: &[Actor], dolls: &[(usize, Doll)]) {
        let Some(solid) = land.solid else { return };
        let count = self.seen.len();
        (self.seen).retain(|i, _| self.rigs.get(*i).is_some_and(Option::is_some));
        let mut moved = self.seen.len() < count;
        for (i, doll) in dolls {
            let hips = doll.joints[0] + Vec3::Y * actors[*i].lift;
            if (self.seen.get(i)).is_none_or(|b| hips.distance(*b) >= MOVED) {
                self.seen.insert(*i, hips);
                moved = true;
            }
        }
        if !moved && !self.more {
            return;
        }
        // Each piece with the way to the closest body.
        let mut wanted: BTreeMap<Near, f32> = BTreeMap::new();
        let mut want = |key: Near, away: f32| {
            let least = wanted.entry(key).or_insert(away);
            *least = least.min(away);
        };
        let mut trees = BTreeSet::new();
        for (&id, hips) in &self.seen {
            let at = hips.xz();
            let below = cave::below(actors[id].at, actors[id].lift);
            for i in solid.near(at, NEAR, hips.y) {
                want(Near::Column(i), solid.away(i, at));
            }
            let (a, b) = [at - NEAR, at + NEAR]
                .map(|p| (p / TILE).floor().as_ivec2())
                .into();
            for z in a.y..=b.y {
                for tile in (a.x..=b.x).map(|x| IVec2::new(x, z)) {
                    let low = tile.as_vec2() * TILE;
                    let away = at.distance(at.clamp(low, low + TILE));
                    want(Near::Ground(tile.into()), away);
                    if below || hips.y < 1. && cave::PLAN.under(at) {
                        want(Near::Cave(tile.into()), away);
                    }
                    if below {
                        want(Near::Ceiling(tile.into()), away);
                    }
                }
            }
            let ids = land::around(Some(land), actors.len(), at, at, NEAR);
            trees.extend(ids.into_iter().filter(|&j| {
                let a = &actors[j];
                a.kind.rooted() && a.hp > 0. && a.at.distance(at) < NEAR + 1.
            }));
        }
        let world = &mut self.world;
        self.near.retain(|key, handle| {
            let keep = wanted.contains_key(key);
            if !keep {
                world.remove_body(*handle);
            }
            keep
        });
        let mut wanted: Vec<(Near, f32)> = wanted.into_iter().collect();
        wanted.retain(|w| !self.near.contains_key(&w.0));
        wanted.sort_by(|a, b| a.1.total_cmp(&b.1));
        let count = wanted.partition_point(|w| w.1 < TOUCH) + PIECES;
        self.more = wanted.len() > count;
        for (key, _) in wanted.into_iter().take(count) {
            let shape = match key {
                Near::Column(i) => column(solid, i),
                Near::Ground(tile) => ground(solid, tile.into(), false),
                Near::Cave(tile) => ground(solid, tile.into(), true),
                Near::Ceiling(tile) => {
                    let Some(shape) = ceiling(tile.into()) else {
                        continue;
                    };
                    shape
                }
            };
            let handle = world.insert(RigidBodyBuilder::fixed(), shape).0;
            self.near.insert(key, handle);
        }
        self.terrain.retain(|j, handle| {
            let keep = trees.contains(j);
            if !keep {
                world.remove_body(*handle);
            }
            keep
        });
        for j in trees {
            (self.terrain.entry(j)).or_insert_with(|| tree(world, &actors[j]));
        }
    }
    /// The small field.
    fn field(actors: &[Actor]) -> Self {
        let mut physics = Self::empty();
        let world = &mut physics.world;
        // Most of the ground is flat. Refine only the pond and its banks.
        let mut verts = vec![];
        let mut indices = vec![];
        let line = |n: i32, center: f32| match n {
            0 => -22.,
            50 => 22.,
            _ => center + (n - 25) as f32 * 0.25,
        };
        for z in 0..=50 {
            for x in 0..=50 {
                let at = Vec2::new(line(x, land::POND.x), line(z, land::POND.y));
                verts.push(vec3(at.x, -land::depth(at), at.y));
                if x < 50 && z < 50 {
                    let i = (z * 51 + x) as u32;
                    indices.extend([[i, i + 51, i + 1], [i + 1, i + 51, i + 52]]);
                }
            }
        }
        world.insert(
            RigidBodyBuilder::fixed(),
            ColliderBuilder::trimesh_with_flags(verts, indices, TriMeshFlags::FIX_INTERNAL_EDGES)
                .unwrap()
                .friction(0.84),
        );
        for dir in [Vec3::X, -Vec3::X, Vec3::Z, -Vec3::Z] {
            let e = Vec3::splat(22.) - dir.abs() * 21.;
            world.insert(
                RigidBodyBuilder::fixed().translation(dir * 22.),
                ColliderBuilder::cuboid(e.x, e.y, e.z),
            );
        }
        for (id, actor) in actors.iter().enumerate() {
            physics.stand(id, actor);
        }
        physics
    }

    fn stand(&mut self, id: usize, actor: &Actor) {
        if actor.kind.rooted() && actor.hp > 0. {
            let world = &mut self.world;
            (self.terrain.entry(id)).or_insert_with(|| tree(world, actor));
        }
    }

    fn fall(&mut self, id: usize, low: [Vec3; 17], lift: f32, velocity: Vec3) -> Doll {
        let (up, side, forward) = facing(&low);
        // Over backwards if thrown that way, else forwards, and a little to one side.
        let back = velocity.dot(forward) < -0.4;
        let topple = if back { -forward } else { forward } + side * 0.35;
        // The head goes over and the feet slip away, so that nobody just sits down.
        // Together this turns the body and hardly moves it.
        let speeds = std::array::from_fn(|i| {
            velocity
                + topple
                    * match i {
                        1 => 1.1,
                        2 => 1.8,
                        0 => -0.1,
                        3 | 7 => -1.4,
                        4 | 8 => -2.8,
                        _ => 0.4,
                    }
        });
        let head =
            Quat::from_mat3(&glam::Mat3::from_cols(up.cross(forward), up, forward)).normalize();
        self.person(id, low, lift, head, speeds, false)
    }

    fn person(
        &mut self,
        id: usize,
        low: [Vec3; 17],
        lift: f32,
        head: Quat,
        speeds: [Vec3; 11],
        still: bool,
    ) -> Doll {
        let p = low.map(|q| q + Vec3::Y * lift);
        let (pieces, bonds) = person(&p, &speeds);
        let centers: Vec<_> = pieces.iter().map(Piece::center).collect();
        let markers = std::array::from_fn(|i| p[i] - centers[PART[i]]);
        let handles = self.build(&pieces, &bonds, still);
        self.keep(
            id,
            Rig {
                handles,
                masses: MASS.to_vec(),
                follow: Follow::Person(markers, head),
                force: 1.,
                flat: [0.32, 0.35],
                // Until all of the land around has come, which would wake it.
                settled: if still { 60 } else { 0 },
            },
        );
        Doll {
            joints: low,
            head,
            limbs: vec![],
            asleep: still,
        }
    }

    fn topple(
        &mut self,
        id: usize,
        kind: Beast,
        limbs: Vec<Limb>,
        lift: f32,
        velocity: Vec3,
    ) -> Doll {
        let raise = |l: &Limb| Limb {
            at: l.at + Vec3::Y * lift,
            ..*l
        };
        let high: Vec<_> = limbs.iter().map(raise).collect();
        let rigged = rigged(kind, &high, velocity);
        let markers = (high.iter().zip(&rigged.part)).map(|(l, &part)| {
            let at = l.at - rigged.pieces[part].center();
            (part, Limb { at, ..*l })
        });
        let handles = self.build(&rigged.pieces, &rigged.bonds, false);
        self.keep(
            id,
            Rig {
                handles,
                masses: rigged.pieces.iter().map(|p| p.mass).collect(),
                follow: Follow::Beast(kind, markers.collect()),
                force: rigged.force,
                flat: rigged.flat,
                settled: 0,
            },
        );
        Doll {
            joints: kind.model().usual(&limbs),
            head: Quat::IDENTITY,
            limbs,
            asleep: false,
        }
    }

    fn keep(&mut self, id: usize, rig: Rig) {
        if self.rigs.len() <= id {
            self.rigs.resize_with(id + 1, || None);
        }
        self.rigs[id] = Some(rig);
    }

    fn build(&mut self, pieces: &[Piece], bonds: &[Bond], still: bool) -> Vec<RigidBodyHandle> {
        let centers: Vec<_> = pieces.iter().map(Piece::center).collect();
        let mut handles = vec![];
        for (piece, &c) in pieces.iter().zip(&centers) {
            let share = piece.mass / piece.segments.len() as f32;
            let mut shapes = (piece.segments.iter()).map(|&(a, b, r)| {
                ColliderBuilder::capsule_from_endpoints(a - c, b - c, r)
                    .mass(share)
                    .friction(0.82)
            });
            let body = RigidBodyBuilder::dynamic()
                .translation(c)
                .linvel(piece.speed)
                .sleeping(still)
                .angular_damping(1.83)
                .linear_damping(0.14)
                .ccd_enabled(true);
            let handle = self.world.insert(body, shapes.next().unwrap()).0;
            for shape in shapes {
                self.world.insert_collider(shape, Some(handle));
            }
            handles.push(handle);
        }
        for bond in bonds {
            let mask = if bond.cone == 0. {
                JointAxesMask::LOCKED_REVOLUTE_AXES
            } else {
                JointAxesMask::LOCKED_SPHERICAL_AXES
            };
            let [i, j] = bond.parts;
            let q = Quat::from_rotation_arc(Vec3::X, bond.axis);
            let mut joint = GenericJointBuilder::new(mask)
                .local_frame1(Pose::from_parts(bond.at - centers[i], q))
                .local_frame2(Pose::from_parts(bond.at - centers[j], q))
                .contacts_enabled(false)
                .limits(JointAxis::AngX, bond.limits);
            if bond.cone > 0. {
                joint = joint
                    .coupled_axes(JointAxesMask::ANG_Y | JointAxesMask::ANG_Z)
                    .limits(JointAxis::AngY, [0., bond.cone]);
            }
            self.world
                .insert_impulse_joint(handles[i], handles[j], joint);
        }
        handles
    }

    fn remove(&mut self, id: usize) {
        if let Some(rig) = self.rigs.get_mut(id).and_then(Option::take) {
            for h in rig.handles {
                self.world.remove_body(h);
            }
        }
    }

    /// Nothing holds the parts of this one together any more, and each flies off on its own.
    fn scatter(&mut self, id: usize) {
        let rig = self.rigs[id].as_ref().unwrap();
        let (bonds, bodies) = (&mut self.world.impulse_joints, &mut self.world.bodies);
        let middle = bodies[rig.handles[0]].translation();
        for (k, h) in rig.handles.iter().enumerate() {
            let all: Vec<_> = bonds.attached_joints(*h).map(|bond| bond.2).collect();
            for bond in all {
                bonds.remove(bond, true);
            }
            let b = &mut bodies[*h];
            let away = (b.translation() - middle).with_y(0.).normalize_or(Vec3::X);
            let own = [1.1, 1.9, 1.5][k % 3];
            b.set_linvel(b.linvel() + away * own + Vec3::Y * (own + 0.8), true);
            b.set_angvel(b.angvel() + away.cross(Vec3::Y) * own * 3., true);
        }
    }
    fn kick(&mut self, id: usize, d: &Doll, lift: f32, mut impulse: Vec3) {
        let deep = land::depth_at(d.joints[0].xz(), lift);
        let rig = self.rigs[id].as_mut().unwrap();
        if d.joints[0].y < rig.flat[0] && d.joints[2].y < rig.flat[1] && deep < 0.3 {
            impulse.x *= 0.49;
            impulse.z *= 0.49;
            impulse.y = (impulse.y - 110.).max(0.) * 0.39;
        }
        impulse *= rig.force;
        rig.settled = 0;
        let origin = d.joints[2] + Vec3::Y * lift;
        let bodies = &mut self.world.bodies;
        let weights: Vec<f32> = (rig.handles.iter().zip(&rig.masses))
            .map(|(h, mass)| {
                let dist = bodies[*h].translation().distance_squared(origin);
                mass * (0.65 + 0.35 / (1. + dist * 6.))
            })
            .collect();
        let total = weights.iter().sum::<f32>();
        for (h, weight) in rig.handles.iter().zip(weights) {
            bodies[*h].apply_impulse(impulse * (weight / total), true);
        }
    }

    fn step(&mut self, land: &Land, actors: &[Actor], fighters: &[Fighter]) -> Vec<(usize, Doll)> {
        self.terrain.retain(|&i, h| {
            let stands = actors[i].hp > 0.;
            if !stands {
                self.world.remove_body(*h);
            }
            stands
        });
        let lift = |i: usize| actors.get(i).map_or(0., |a| a.lift);
        for (i, impulse) in std::mem::take(&mut self.kicks) {
            self.kick(i, fighters[i].doll.as_ref().unwrap(), lift(i), impulse);
        }
        for (i, rig) in self.rigs.iter().enumerate() {
            let Some(rig) = rig else { continue };
            let water = if lift(i) < cave::FLOOR - 1. {
                cave::FLOOR - cave::DROP
            } else if lift(i) < -1.75 {
                cave::FLOOR
            } else {
                0.
            };
            for &h in &rig.handles {
                let b = &mut self.world.bodies[h];
                let p = b.translation();
                let submerged = if land::depth_at(p.xz(), water) > 0. {
                    (0.5 - (p.y - water) * 3.8).clamp(0., 1.)
                } else {
                    0.
                };
                // One step of falling at each restart would add up.
                let held = rig.settled > 0;
                let pull = if held { 0. } else { 1. - 1.22 * submerged };
                b.set_gravity_scale(pull, false);
                b.set_linear_damping(0.14 + 4.7 * submerged);
                b.set_angular_damping(1.83 + 4. * submerged);
            }
        }
        self.world.step();
        for rig in self.rigs.iter_mut().flatten().filter(|r| r.settled > 0) {
            rig.settled -= 1;
            for &h in &rig.handles {
                self.world.bodies[h].sleep();
            }
        }
        let mut dolls = vec![];
        for (i, rig) in self.rigs.iter().enumerate() {
            let Some(rig) = rig else { continue };
            let mut doll = fighters[i].doll.clone().unwrap();
            let lift = lift(i);
            let bodies: Vec<_> = (rig.handles.iter())
                .map(|h| &self.world.bodies[*h])
                .collect();
            doll.asleep = bodies.iter().all(|b| b.is_sleeping());
            match &rig.follow {
                Follow::Person(markers, head) => {
                    doll.joints = std::array::from_fn(|k| {
                        bodies[PART[k]].position().transform_point(markers[k])
                    });
                    for q in &mut doll.joints {
                        q.y -= lift;
                    }
                    doll.head = *bodies[2].rotation() * *head;
                }
                Follow::Beast(kind, markers) => {
                    let limbs = markers.iter().map(|(part, marker)| Limb {
                        at: bodies[*part].position().transform_point(marker.at) - Vec3::Y * lift,
                        turn: *bodies[*part].rotation() * marker.turn,
                    });
                    doll.limbs = limbs.collect();
                    doll.joints = kind.model().usual(&doll.limbs);
                }
            }
            // At a cave wall the hip marker can lean past the edge of the cut.
            // Keep the whole rig on the same side, including its next physics step.
            let hips = doll.joints[0].xz();
            if let Some(solid) = land.solid
                && lift < -0.2
                && !cave::PLAN.under(hips)
                && cave::PLAN.under(actors[i].at)
            {
                let from = actors[i].at;
                let at = solid.slide(from, hips, lift).0;
                let at = if cave::PLAN.under(at) { at } else { from };
                let shift = vec3(at.x - hips.x, 0., at.y - hips.y);
                for &h in &rig.handles {
                    let body = &mut self.world.bodies[h];
                    body.set_translation(body.translation() + shift, false);
                }
                for joint in &mut doll.joints {
                    *joint += shift;
                }
                for limb in &mut doll.limbs {
                    limb.at += shift;
                }
            }
            dolls.push((i, doll));
        }
        self.surround(land, actors, &dolls);
        dolls
    }
}

fn tree(world: &mut PhysicsWorld, actor: &Actor) -> RigidBodyHandle {
    let h = if actor.kind == Body::Rock { 0.61 } else { 1.6 };
    let body = RigidBodyBuilder::fixed().translation(vec3(actor.at.x, actor.lift + h, actor.at.y));
    let shape = ColliderBuilder::cylinder(h, actor.radius()).friction(0.62);
    world.insert(body, shape).0
}
fn column(solid: &Solid, i: u32) -> ColliderBuilder {
    let (outline, round, low, high) = solid.block(i);
    let shape = if let [at] = outline[..] {
        ColliderBuilder::cylinder((high - low) / 2., round).translation(vec3(
            at.x,
            (low + high) / 2.,
            at.y,
        ))
    } else {
        let points: Vec<_> = outline
            .iter()
            .flat_map(|p| [low, high].map(|y| vec3(p.x, y, p.y)))
            .collect();
        ColliderBuilder::convex_hull(&points).unwrap_or(ColliderBuilder::ball(0.01))
    };
    shape.friction(0.74)
}
/// The ground mesh stops a fall from above. A solid ceiling also stops a throw from below.
fn ceiling(tile: IVec2) -> Option<ColliderBuilder> {
    let a = tile.as_vec2() * TILE;
    let b = a + TILE;
    let slab = |lo: Vec2, hi: Vec2| {
        let size = (hi - lo) / 2.;
        let middle = (lo + hi) / 2.;
        (size.min_element() > 0.).then(|| {
            (
                Pose::translation(middle.x, cave::CEILING + 0.12, middle.y),
                SharedShape::cuboid(size.x, 0.12, size.y),
            )
        })
    };
    for door in cave::mouths() {
        let side = Vec2::X * cave::HALF;
        let low = (cave::foot(door) - side).max(a);
        let high = (cave::top(door) + side).min(b);
        if low.cmplt(high).all() {
            let parts: Vec<_> = [
                slab(a, b.with_x(low.x)),
                slab(a.with_x(high.x), b),
                slab(low.with_y(a.y), high.with_y(low.y)),
                slab(low.with_y(high.y), high.with_y(b.y)),
            ]
            .into_iter()
            .flatten()
            .collect();
            return (!parts.is_empty()).then(|| ColliderBuilder::compound(parts));
        }
    }
    let (pose, shape) = slab(a, b).unwrap();
    Some(ColliderBuilder::new(shape).position(pose))
}
/// A tile of the ground, with the bottom of the water in it.
fn ground(solid: &Solid, tile: IVec2, underground: bool) -> ColliderBuilder {
    const N: u32 = 4;
    let middle = (tile.as_vec2() + 0.5) * TILE;
    if if underground {
        middle.distance(cave::POOL) > 9. && middle.distance(cave::GATE) > 24.
    } else {
        solid.plain(middle, TILE)
    } {
        let top = if underground { cave::FLOOR } else { 0. };
        let half = if !underground && cave::PLAN.under(middle) {
            0.13
        } else {
            0.5
        };
        return ColliderBuilder::cuboid(TILE / 2., half, TILE / 2.)
            .translation(vec3(middle.x, top - half, middle.y))
            .friction(0.84);
    }
    let mut verts = vec![];
    let mut indices = vec![];
    for z in 0..=N {
        for x in 0..=N {
            let at = (tile.as_vec2() + Vec2::new(x as f32, z as f32) / N as f32) * TILE;
            let height = if underground {
                // Whoever falls on the bridge goes on lying there.
                let floor = cave::ground(at, cave::FLOOR);
                floor - cave::depth_at(at, floor)
            } else {
                solid.floor(at, 0.06) - land::depth(at)
            };
            verts.push(vec3(at.x, height, at.y));
            if x < N && z < N {
                let (i, row) = (z * (N + 1) + x, N + 1);
                // Follow the diagonal of the ground mesh on dunes and hills.
                let soil = crate::terrain::TERRAIN.soil(at);
                if soil.sand > 0. || soil.height > 0. {
                    indices.extend([[i, i + row, i + row + 1], [i, i + row + 1, i + 1]]);
                } else {
                    indices.extend([[i, i + row, i + 1], [i + 1, i + row, i + row + 1]]);
                }
            }
        }
    }
    ColliderBuilder::trimesh_with_flags(verts, indices, TriMeshFlags::FIX_INTERNAL_EDGES)
        .unwrap()
        .friction(0.84)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{sim::Server, stance};

    fn scene(at: Vec2) -> (Physics, [Fighter; 1], [Vec3; 17]) {
        let s = Server::sandbox(35);
        let mut a = s.snapshot().actors[0];
        a.at = at;
        let mut f = Fighter {
            depth: land::depth(at),
            ..Default::default()
        };
        let pose = stance::pose(&a, &f, 0);
        let mut world = Physics::of(&Land::default(), &[]);
        f.doll = Some(world.fall(0, pose, 0., Vec3::ZERO));
        (world, [f], pose)
    }

    fn fallen() -> (Physics, [Fighter; 1]) {
        let (mut w, mut f, pose) = scene(Vec2::ZERO);
        assert_eq!(w.shares[0].world.impulse_joints.len(), 10);
        let mass: f32 = w.shares[0]
            .world
            .rigid_bodies()
            .filter(|(_, b)| b.is_dynamic())
            .map(|(_, b)| b.mass())
            .sum();
        assert!((mass - 75.).abs() < 0.01, "{mass}");
        f[0].impulse = Vec3::X * 100.;
        for _ in 0..480 {
            w.step(&Land::default(), &[], &mut f)
        }
        let d = f[0].doll.as_ref().unwrap();
        assert!(d.resting(), "{:?}", d.joints);
        let points = d.joints;
        for (i, parent) in [0, 0, 1, 2, 3, 0, 5, 6, 2, 8, 9, 0, 11, 12, 2, 14, 15]
            .into_iter()
            .enumerate()
            .skip(1)
        {
            let error = points[i].distance(points[parent]) - pose[i].distance(pose[parent]);
            assert!(error.abs() < 0.01, "joint {i}: {error}");
            assert!(points[i].y >= -0.015, "joint {i} below ground");
        }
        w.step(&Land::default(), &[], &mut f);
        assert_eq!(points, f[0].doll.as_ref().unwrap().joints);
        (w, f)
    }

    /// Nobody stays propped up on head and feet or folded over the knees.
    #[test]
    fn falls_come_to_rest_lying_open() {
        for k in 0..12 {
            let s = Server::sandbox(35);
            let mut a = s.snapshot().actors[0];
            a.at = Vec2::new(0., 9.);
            a.stride = k as f32;
            a.dir = Vec2::from_angle(k as f32 * 0.9);
            let mut f = [Fighter::default()];
            let pose = stance::pose(&a, &f[0], k * 7);
            let mut w = Physics::of(&Land::default(), &[]);
            let push = Vec2::from_angle(k as f32 * 2.1) * (k % 4) as f32;
            f[0].doll = Some(w.fall(0, pose, 0., vec3(push.x, 0., push.y)));
            for _ in 0..240 {
                w.step(&Land::default(), &[], &mut f)
            }
            let p = f[0].doll.as_ref().unwrap().joints;
            let long = p[4].distance((p[7] + p[13]) * 0.5);
            println!(
                "fall {k}: hips {:.2} chest {:.2} long {long:.2}",
                p[0].y, p[3].y
            );
            assert!(p[0].y < 0.36, "fall {k}: hips at {}", p[0].y);
            assert!(long > 0.95, "fall {k}: folded to {long}");
        }
    }

    #[test]
    fn settles_and_preserves_bones() {
        let (mut w, _) = fallen();
        w.remove(0);
        assert_eq!(w.shares[0].world.impulse_joints.len(), 0);
        assert_eq!(w.shares[0].world.bodies.len(), 5);
    }
    #[test]
    fn floats_in_deep_water() {
        let (mut w, mut f, _) = scene(land::POND);
        for _ in 0..240 {
            w.step(&Land::default(), &[], &mut f)
        }
        let pelvis = f[0].doll.as_ref().unwrap().joints[0];
        assert!((-0.5..0.).contains(&pelvis.y), "{pelvis:?}");
    }
    #[test]
    fn prone_body_resists_wind_but_a_blast_can_launch_it() {
        for strength in [40., 900.] {
            let (mut w, mut f) = fallen();
            let origin = f[0].doll.as_ref().unwrap().joints[0];
            f[0].impulse = vec3(strength, strength, 0.);
            for _ in 0..15 {
                w.step(&Land::default(), &[], &mut f)
            }
            let hips = f[0].doll.as_ref().unwrap().joints[0];
            if strength < 100. {
                assert!(
                    hips.y < 0.32 && hips.distance(origin) < 0.2,
                    "weak: {origin:?} {hips:?}"
                );
            } else {
                assert!(
                    hips.y > 0.55 && hips.x > origin.x + 0.7,
                    "strong: {origin:?} {hips:?}"
                );
            }
        }
    }
}
