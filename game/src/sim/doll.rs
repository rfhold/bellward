use super::{Actor, Body, DT, Fighter, land};
use glam::{Quat, Vec2, Vec3, Vec3Swizzles, vec3};
use rapier3d::prelude::*;

const PART: [usize; 17] = [0, 0, 1, 1, 2, 0, 3, 4, 1, 5, 6, 0, 7, 8, 1, 9, 10];
const MASS: [f32; 11] = [13., 22., 6., 7.5, 5., 2.5, 2., 7.5, 5., 2.5, 2.];

#[derive(Clone, Debug)]
pub struct Doll {
    pub joints: [Vec3; 17],
    pub head: Quat,
    asleep: bool,
}

impl Doll {
    pub fn resting(&self) -> bool {
        self.asleep
    }
}

struct Rig {
    handles: [RigidBodyHandle; 11],
    markers: [Vec3; 17],
    head: Quat,
    /// Steps in which new contacts may not wake it.
    settled: u8,
}

pub(super) struct Physics {
    world: PhysicsWorld,
    rigs: Vec<Option<Rig>>,
    terrain: Vec<(usize, RigidBodyHandle)>,
}

fn root(world: &mut PhysicsWorld, id: usize, actor: &Actor) -> Option<(usize, RigidBodyHandle)> {
    let h = match actor.kind {
        Body::Post if actor.hp > 0. => 1.6,
        Body::Rock if actor.hp > 0. => 0.61,
        _ => return None,
    };
    let (handle, _) = world.insert(
        RigidBodyBuilder::fixed().translation(vec3(actor.at.x, h, actor.at.y)),
        ColliderBuilder::cylinder(h, actor.radius()).friction(0.62),
    );
    Some((id, handle))
}

/// Up, to the side and forward of a body, from its chest.
fn facing(p: &[Vec3; 17]) -> (Vec3, Vec3, Vec3) {
    let up = (p[3] - p[2]).normalize_or(Vec3::Y);
    let side = (p[14] - p[8]).normalize_or(Vec3::X);
    (up, side, side.cross(up).normalize_or(Vec3::Z))
}

impl Physics {
    pub fn new(actors: &[Actor]) -> Self {
        let mut world = PhysicsWorld::new();
        world.integration_parameters.dt = DT;
        world.integration_parameters.num_solver_iterations = 9;
        world.integration_parameters.normalized_allowed_linear_error = 0.001;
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
        let mut terrain = Vec::new();
        for (id, actor) in actors.iter().enumerate() {
            terrain.extend(root(&mut world, id, actor));
        }
        Self {
            world,
            terrain,
            rigs: vec![],
        }
    }

    /// A tree or rock that stands again.
    pub fn stand(&mut self, id: usize, actor: &Actor) {
        self.terrain.extend(root(&mut self.world, id, actor));
    }

    pub fn fall(&mut self, id: usize, p: [Vec3; 17], velocity: Vec3) -> Doll {
        let (up, side, forward) = facing(&p);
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
        self.build(id, p, head, speeds, false)
    }

    /// Put somebody back who lay there before. `still`: it had come to rest.
    pub fn lay(&mut self, id: usize, p: [Vec3; 17], head: Quat, still: bool) -> Doll {
        self.build(id, p, head, [Vec3::ZERO; 11], still)
    }

    fn build(
        &mut self,
        id: usize,
        p: [Vec3; 17],
        head: Quat,
        speeds: [Vec3; 11],
        still: bool,
    ) -> Doll {
        let (up, side, _) = facing(&p);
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
        let centers = segments.map(|(a, b, _)| (a + b) * 0.5);
        let handles = std::array::from_fn(|i| {
            let (a, b, r) = segments[i];
            let c = centers[i];
            self.world
                .insert(
                    RigidBodyBuilder::dynamic()
                        .translation(c)
                        .linvel(speeds[i])
                        .sleeping(still)
                        .angular_damping(1.83)
                        .linear_damping(0.14)
                        .ccd_enabled(true),
                    ColliderBuilder::capsule_from_endpoints(a - c, b - c, r)
                        .mass(MASS[i])
                        .friction(0.82),
                )
                .0
        });
        let mut connect =
            |i: usize, j: usize, at: Vec3, axis: Vec3, limits: [f32; 2], cone: f32| {
                let mask = if cone == 0. {
                    JointAxesMask::LOCKED_REVOLUTE_AXES
                } else {
                    JointAxesMask::LOCKED_SPHERICAL_AXES
                };
                let q = Quat::from_rotation_arc(Vec3::X, axis.normalize_or(side));
                let mut joint = GenericJointBuilder::new(mask)
                    .local_frame1(Pose::from_parts(at - centers[i], q))
                    .local_frame2(Pose::from_parts(at - centers[j], q))
                    .contacts_enabled(false)
                    .limits(JointAxis::AngX, limits);
                if cone > 0. {
                    joint = joint
                        .coupled_axes(JointAxesMask::ANG_Y | JointAxesMask::ANG_Z)
                        .limits(JointAxis::AngY, [0., cone]);
                }
                self.world
                    .insert_impulse_joint(handles[i], handles[j], joint);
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
        if self.rigs.len() <= id {
            self.rigs.resize_with(id + 1, || None);
        }
        self.rigs[id] = Some(Rig {
            handles,
            markers: std::array::from_fn(|i| p[i] - centers[PART[i]]),
            head,
            settled: if still { 3 } else { 0 },
        });
        Doll {
            joints: p,
            head,
            asleep: still,
        }
    }

    pub fn remove(&mut self, id: usize) {
        if let Some(rig) = self.rigs.get_mut(id).and_then(Option::take) {
            for h in rig.handles {
                self.world.remove_body(h);
            }
        }
    }

    fn kick(&mut self, id: usize, d: &Doll, mut impulse: Vec3) {
        if d.joints[0].y < 0.32 && d.joints[2].y < 0.35 && land::depth(d.joints[0].xz()) < 0.3 {
            impulse.x *= 0.49;
            impulse.z *= 0.49;
            impulse.y = (impulse.y - 110.).max(0.) * 0.39;
        }
        let rig = self.rigs[id].as_mut().unwrap();
        rig.settled = 0;
        let origin = d.joints[2];
        let weights = std::array::from_fn::<_, 11, _>(|i| {
            let dist = self.world.bodies[rig.handles[i]]
                .translation()
                .distance_squared(origin);
            MASS[i] * (0.65 + 0.35 / (1. + dist * 6.))
        });
        let total = weights.iter().sum::<f32>();
        for (i, h) in rig.handles.into_iter().enumerate() {
            self.world.bodies[h].apply_impulse(impulse * (weights[i] / total), true);
        }
    }

    pub fn step(&mut self, actors: &[Actor], fighters: &mut [Fighter]) {
        self.terrain.retain(|&(i, h)| {
            if actors[i].hp > 0. {
                return true;
            }
            self.world.remove_body(h);
            false
        });
        for (i, f) in fighters.iter_mut().enumerate() {
            let Some(doll) = &f.doll else { continue };
            if f.impulse != Vec3::ZERO {
                self.kick(i, doll, std::mem::take(&mut f.impulse));
                f.down_ticks = 0;
            }
            let rig = self.rigs[i].as_ref().unwrap();
            for h in rig.handles {
                let b = &mut self.world.bodies[h];
                let p = b.translation();
                let submerged = if land::depth(p.xz()) > 0. {
                    (0.5 - p.y * 3.8).clamp(0., 1.)
                } else {
                    0.
                };
                b.set_gravity_scale(1. - 1.22 * submerged, false);
                b.set_linear_damping(0.14 + 4.7 * submerged);
                b.set_angular_damping(1.83 + 4. * submerged);
            }
        }
        self.world.step();
        for rig in self.rigs.iter_mut().flatten().filter(|r| r.settled > 0) {
            rig.settled -= 1;
            for h in rig.handles {
                self.world.bodies[h].sleep();
            }
        }
        for (i, f) in fighters.iter_mut().enumerate() {
            let Some(doll) = &mut f.doll else { continue };
            let rig = self.rigs[i].as_ref().unwrap();
            let bodies = rig.handles.map(|h| &self.world.bodies[h]);
            doll.asleep = bodies.iter().all(|b| b.is_sleeping());
            doll.joints =
                std::array::from_fn(|k| bodies[PART[k]].position().transform_point(rig.markers[k]));
            doll.head = *bodies[2].rotation() * rig.head;
        }
    }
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
        let mut world = Physics::new(&[]);
        f.doll = Some(world.fall(0, pose, Vec3::ZERO));
        (world, [f], pose)
    }

    fn fallen() -> (Physics, [Fighter; 1]) {
        let (mut w, mut f, pose) = scene(Vec2::ZERO);
        assert_eq!(w.world.impulse_joints.len(), 10);
        let mass: f32 = w
            .world
            .rigid_bodies()
            .filter(|(_, b)| b.is_dynamic())
            .map(|(_, b)| b.mass())
            .sum();
        assert!((mass - 75.).abs() < 0.01, "{mass}");
        f[0].impulse = Vec3::X * 100.;
        for _ in 0..480 {
            w.step(&[], &mut f)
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
        w.step(&[], &mut f);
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
            let mut w = Physics::new(&[]);
            let push = Vec2::from_angle(k as f32 * 2.1) * (k % 4) as f32;
            f[0].doll = Some(w.fall(0, pose, vec3(push.x, 0., push.y)));
            for _ in 0..240 {
                w.step(&[], &mut f)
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
        assert_eq!(w.world.impulse_joints.len(), 0);
        assert_eq!(w.world.bodies.len(), 5);
    }
    #[test]
    fn floats_in_deep_water() {
        let (mut w, mut f, _) = scene(land::POND);
        for _ in 0..240 {
            w.step(&[], &mut f)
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
                w.step(&[], &mut f)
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
