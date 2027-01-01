//! What a skeleton leaves: each bone falls for itself. Only the picture knows of it, so that the
//! server has no work with it. The same start gives the same heap.
use crate::sim::{
    beasts::{Limb, Model},
    play::Fighter,
};
use glam::{Quat, Vec2, Vec3, vec3};

const TICK: f32 = 1. / 60.;
const WEIGHT: f32 = 15.;
/// Ticks after which nothing moves any more.
const LONG: u32 = 150;

/// A bone as a stick between two points.
struct Bone {
    joint: usize,
    start: Limb,
    /// From the joint to the other end, in the place of rest.
    axis: Vec3,
    /// The side that comes to lie up, in the place of rest.
    face: Option<Vec3>,
    thick: f32,
    waits: u32,
    ends: [Vec3; 2],
    speeds: [Vec3; 2],
    /// Share in which it lies.
    lies: f32,
}
pub struct Pile {
    life: u32,
    time: f32,
    ticks: u32,
    bones: Vec<Bone>,
    /// Joints that stay on a bone, with their place from it.
    kept: Vec<(usize, usize, Vec3, Quat)>,
}

fn chance(seed: usize) -> f32 {
    let mut x = (seed as u32).wrapping_mul(0x9e37_79b9) ^ 0x5bd1_e995;
    x = (x ^ x >> 15).wrapping_mul(0x85eb_ca6b);
    x = (x ^ x >> 13).wrapping_mul(0xc2b2_ae35);
    (x ^ x >> 16) as f32 / u32::MAX as f32
}

impl Pile {
    pub(super) fn is_of(&self, life: u32, time: f32) -> bool {
        self.life == life && time >= self.time - 0.001
    }
    pub(super) fn new(
        m: &Model,
        f: &Fighter,
        id: usize,
        time: f32,
        push: Vec2,
        limbs: &[Limb],
    ) -> Self {
        let find = |name: &str| m.joints.iter().position(|j| j.name == name);
        let rest = |name: &str| m.joints[find(name).unwrap()].rest;
        let (mut bones, mut kept) = (vec![], vec![]);
        for (k, j) in m.joints.iter().enumerate() {
            let left = j.name.ends_with(".L");
            let (kind, side) = j.name.split_once('.').unwrap_or((&j.name, ""));
            let next = |name: &str| rest(&format!("{name}.{side}")) - j.rest;
            // The other end, half of its thickness, the side that comes up, ticks until it lets go.
            let (axis, thick, face, waits) = match kind {
                "Hips" => (Vec3::Y * 0.16, 0.09, Some(Vec3::Z), 4),
                "Spine" => (Vec3::Y * 0.12, 0.05, None, 5),
                "Chest" => (Vec3::Y * 0.30, 0.13, Some(Vec3::Z), 7),
                "Neck" => (Vec3::Y * 0.08, 0.04, None, 9),
                "Head" => (Vec3::Y * 0.22, 0.12, Some(Vec3::X), 11),
                "Jaw" => (Vec3::Z * 0.10, 0.03, None, 8),
                "Thigh" => (next("Shin"), 0.05, None, 1),
                "Shin" => (next("Foot"), 0.045, None, 0),
                "Foot" => (Vec3::Z * 0.16, 0.03, Some(Vec3::Y), 0),
                "UpperArm" => (next("Forearm"), 0.05, None, 6),
                // The shield is on it.
                "Forearm" => (next("Hand"), 0.05, left.then_some(Vec3::X), 5),
                // And in the other hand the sword.
                "Hand" if left => (Vec3::NEG_Y * 0.10, 0.03, None, 4),
                "Hand" => (vec3(0., -0.55, 0.78), 0.035, Some(Vec3::X), 4),
                "Plate" => (vec3(0.10, -0.02, 0.), 0.06, Some(Vec3::Y), 3),
                _ => {
                    let root = j.parent.unwrap();
                    let (l, r) = (limbs[k], limbs[root]);
                    let back = r.turn.inverse();
                    kept.push((k, root, back * (l.at - r.at), back * l.turn));
                    continue;
                }
            };
            let start = limbs[k];
            let seed = id * 977 + f.life as usize * 131 + k * 7;
            let any = |n: usize| chance(seed + n * 7919) * 2. - 1.;
            let ends = [start.at, start.at + start.turn * axis];
            let out = (ends[0] + ends[1]) * 0.5 - limbs[0].at;
            let out = vec3(out.x, 0., out.z).normalize_or_zero();
            let push = vec3(push.x, 0., push.y);
            let rise = if kind == "Head" { 2.4 } else { 0.5 };
            let speed = push * (1.2 + 0.7 * any(1))
                + out * (0.9 + 0.5 * any(2))
                + vec3(any(3) * 0.5, rise + 0.6 * any(4), any(5) * 0.5);
            let spin = vec3(any(6), any(7), any(8)) * 1.6;
            bones.push(Bone {
                joint: k,
                start,
                axis,
                face,
                thick,
                waits,
                ends,
                speeds: [speed - spin, speed + spin],
                lies: 0.,
            });
        }
        // One that comes into view later lies there already.
        let ticks = f.down_ticks.min(LONG);
        Self {
            life: f.life,
            time: time - ticks as f32 * TICK,
            ticks: 0,
            bones,
            kept,
        }
    }
    pub(super) fn run(&mut self, time: f32, ground: impl Fn(Vec2) -> f32) {
        let goal = (((time - self.time) / TICK).round().max(0.) as u32).min(LONG);
        while self.ticks < goal {
            self.ticks += 1;
            for b in &mut self.bones {
                if self.ticks > b.waits {
                    b.step(&ground);
                }
            }
        }
    }
    /// The limbs as they lie.
    pub(super) fn lay(&self, limbs: &mut [Limb]) {
        for b in &self.bones {
            limbs[b.joint] = b.limb();
        }
        for &(k, root, off, turn) in &self.kept {
            let r = limbs[root];
            limbs[k] = Limb {
                at: r.at + r.turn * off,
                turn: r.turn * turn,
            };
        }
    }
    /// They fly back to the living body, the feet first. `share` of the way of getting up.
    pub(super) fn gather(&self, share: f32, limbs: &mut [Limb]) {
        let mut heap = limbs.to_vec();
        self.lay(&mut heap);
        for (k, (l, h)) in limbs.iter_mut().zip(&heap).enumerate() {
            let root = self.kept.iter().find(|q| q.0 == k).map_or(k, |q| q.1);
            let late = (l.at.y * 0.16 + chance(root) * 0.12).max(0.);
            let t = ((share - late) / 0.34).clamp(0., 1.);
            // Slow to leave, and it snaps into its place.
            let u = t * t * (2.4 - 1.4 * t);
            let arch = (t * std::f32::consts::PI).sin() * 0.25;
            l.at = h.at.lerp(l.at, u) + Vec3::Y * arch;
            l.turn = h.turn.slerp(l.turn, u);
        }
    }
}
impl Bone {
    fn step(&mut self, ground: &impl Fn(Vec2) -> f32) {
        let was = self.ends;
        let mut hit = [None; 2];
        for ((p, v), hit) in self.ends.iter_mut().zip(&mut self.speeds).zip(&mut hit) {
            v.y -= WEIGHT * TICK;
            *p += *v * TICK;
            let floor = ground(Vec2::new(p.x, p.z)) + self.thick;
            if p.y < floor {
                p.y = floor;
                *hit = Some(v.y);
            }
        }
        // It keeps its length.
        let way = self.ends[1] - self.ends[0];
        let more = way.normalize_or(Vec3::X) * (way.length() - self.axis.length()) * 0.5;
        self.ends[0] += more;
        self.ends[1] -= more;
        for k in 0..2 {
            let mut v = (self.ends[k] - was[k]) / TICK;
            if let Some(fell) = hit[k] {
                v.y = if fell < -1.2 { -fell * 0.34 } else { 0. };
                (v.x, v.z) = (v.x * 0.80, v.z * 0.80);
            }
            self.speeds[k] = v;
        }
        let on = hit.iter().flatten().count() as f32 * 0.5;
        self.lies += (on - self.lies) * 0.12;
    }
    fn limb(&self) -> Limb {
        let old = self.start.turn * self.axis;
        let way = (self.ends[1] - self.ends[0]).normalize_or(old.normalize());
        let mut turn = Quat::from_rotation_arc(old.normalize(), way) * self.start.turn;
        if let Some(face) = self.face {
            // It rolls about its length until this side is up.
            let up = (Vec3::Y - way * way.y).normalize_or_zero();
            let now = turn * face;
            let now = (now - way * now.dot(way)).normalize_or_zero();
            if up != Vec3::ZERO && now != Vec3::ZERO {
                let angle = now.cross(up).dot(way).atan2(now.dot(up));
                turn = Quat::from_axis_angle(way, angle * self.lies) * turn;
            }
        }
        Limb {
            at: self.ends[0],
            turn,
        }
    }
}
