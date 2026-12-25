//! The ice lance. Every piece is a card that the shader fills with traced ice, kinds 160 to 165.
use crate::{
    draw::*,
    sim::{Body, DT, Effect, Kind, Snapshot, Spell, land::depth},
    spells::beam::smooth,
    spells::magic::FROST,
};
use glam::{Vec3, Vec4, vec4};
use std::f32::consts::TAU;

/// Length of a power 1 spear. The shader holds its width.
pub(crate) const LENGTH: f32 = 1.95;
/// Speed of the lance in the simulation, for the age of its wake.
const SPEED: f32 = 24.;

/// Seed and crack share a channel. Cracks run from 0 to 1.
pub(crate) fn marks(seed: usize, crack: f32) -> f32 {
    (seed % 61) as f32 + 0.01 + 0.98 * crack.clamp(0., 1.)
}

impl Frame {
    /// A card whose shader coordinates are metres at power 1: `along` from the origin, `half` across.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn ice_card(
        &mut self,
        kind: f32,
        origin: Vec3,
        axis: Vec3,
        side: Vec3,
        along: [f32; 2],
        half: f32,
        scale: f32,
        c: Vec4,
        phase: f32,
    ) {
        let point = |x: f32, y: f32| {
            let p = origin + (axis * x + side * y) * scale;
            Vertex::new(p, c, kind, x, y, phase)
        };
        let [from, to] = along;
        let (a, b, c, d) = (
            point(from, -half),
            point(from, half),
            point(to, half),
            point(to, -half),
        );
        self.fx.extend([a, b, c, a, c, d]);
    }
    /// A splinter of ice. `turn` rolls it round its own length.
    pub(crate) fn ice_chip(
        &mut self,
        p: Vec3,
        axis: Vec3,
        size: f32,
        turn: f32,
        seed: usize,
        a: f32,
    ) {
        if a > 0.01 && size > 0.002 {
            let side = self.cam.eye.cross(axis).normalize_or(self.cam.right);
            let c = vec4(1., turn, marks(seed, 0.), a);
            self.ice_card(162., p, axis, side, [-1.45, 1.45], 0.62, size, c, 0.);
        }
    }

    pub(crate) fn lance(&mut self, v: Effect) {
        let hit = matches!(v.kind, Kind::Hit(Spell::Lance));
        let age = if hit { v.age } else { 0. };
        let height = if hit && v.height > 0. { v.height } else { 1.12 };
        let tip = pos(v.a, height);
        let dir = pos(v.b, 0.).normalize_or(Vec3::Z);
        let side = self.cam.eye.cross(dir).normalize_or(self.cam.right);
        let seed = v.born as usize + v.owner * 193 + v.hand * 47;
        // In the training grounds the spear has grown in the hand and leaves whole.
        let s = if self.grounds {
            v.size()
        } else {
            1. + (v.size() - 1.) * (v.flight / 0.9).min(1.)
        };
        let extra = usize::from(v.stack.clamp(1, 3)) - 1;
        let struck = v.direct.is_some() || v.struck.is_some();

        // The wake keeps its place in the world and outlives the lance.
        let head = v.flight + age * SPEED;
        let back = (v.flight - 6.6).max(0.);
        if age < 0.27 && v.flight > 0.3 {
            let start = tip - dir * v.flight;
            let c = vec4(head, s, marks(seed, 0.), 1.);
            let fall = side.y;
            self.ice_card(
                161.,
                start,
                dir,
                side,
                [back, v.flight - 0.25 * s],
                0.40 * s,
                1.,
                c,
                fall,
            );
        }
        // Chips flake off behind it.
        let step = 0.62;
        let last = (v.flight / step) as usize;
        for i in last.saturating_sub(12)..last {
            for j in 0..=extra {
                let k = seed + i * 37 + j * 1009;
                let behind = v.flight - (i as f32 + rand(k) * 0.8) * step;
                let t = age + behind / SPEED;
                let fade = smooth((behind - 2.1 * s) * 2.) * smooth((0.30 - t) / 0.12);
                if rand(k + 11) < 0.62 || fade <= 0. {
                    continue;
                }
                let spoke = side * (rand(k + 9) - 0.5) + UP * (rand(k + 5) - 0.4);
                let p = tip - dir * (behind - 2.2 * t) + spoke * (0.30 + 2.2 * t) * s
                    - UP * (4.5 * t * t);
                let axis = (dir + spoke * (1.2 + 5. * t)).normalize();
                let size = 0.026 + 0.034 * rand(k + 3).powi(2);
                self.ice_chip(p, axis, size, t * 21. + rand(k) * TAU, k, 0.95 * fade);
            }
        }

        // The shaft. After contact cracks run back through it and it lets go.
        let contact = v.direct.is_some();
        let hold = if hit { age / 0.135 } else { 0. };
        if hold < 1. {
            let bite = if contact && hit {
                0.16 * smooth(age / 0.03)
            } else {
                0.
            };
            let tip = tip + dir * bite;
            let full = LENGTH * s;
            let length = if self.grounds {
                full
            } else {
                (v.flight + 0.62 + 0.3 * (s - 1.) + bite).min(full)
            };
            let glow = 1. - smooth(hold);
            self.glow(
                flat(tip - dir * length),
                flat(tip),
                FROST * 0.10 * glow,
                0.8 * s,
            );
            let roll = v.flight * 1.15 + seed as f32;
            self.spear(tip, dir, length, s, roll, marks(seed, hold));
        }
        if hit {
            let normal = v.ward_normal.map_or(-dir, |n| pos(n, 0.));
            let outward = if struck { normal } else { dir };
            self.lance_break(v, tip, dir, outward, seed);
        }
    }

    /// The spear itself, `length` of it behind the tip. Short of its length it is thin in proportion.
    pub(crate) fn spear(
        &mut self,
        tip: Vec3,
        dir: Vec3,
        length: f32,
        s: f32,
        roll: f32,
        mark: f32,
    ) {
        let side = self.cam.eye.cross(dir).normalize_or(self.cam.right);
        let near = smooth(length / (0.8 * s));
        let scale = s * (0.72 + 0.28 * near);
        let slim = 0.80 + 0.20 * (length / (LENGTH * s)).min(1.);
        let c = vec4(length / scale, roll, mark, 1.);
        let along = [-0.16, c.x + 0.34];
        self.ice_card(160., tip, -dir, side, along, 0.29, scale, c, slim);
    }

    fn lance_break(&mut self, v: Effect, tip: Vec3, dir: Vec3, outward: Vec3, seed: usize) {
        let (t, s) = (v.age, v.size());
        let person = v.direct.is_some() && v.height != crate::sim::land::ROCK_CONTACT;
        let struck = v.direct.is_some() || v.struck.is_some();
        let tangent = outward.cross(UP);
        let fade = smooth((0.48 - t) / 0.20);
        let flash = smooth(1. - t / 0.12);
        // A body takes the whole burst. Stone and wards get a tight spray, thin air only a breath of frost.
        let (count, spread, powder) = match (person, struck) {
            (true, _) => (11, 1., 1.15),
            (_, true) => (6, 0.62, 0.6),
            _ => (4, 0.25, 0.4),
        };
        if struck && flash > 0. {
            self.glow(flat(tip), flat(tip), FROST * 0.13 * flash, 1.2 * s);
        }
        let grow = s.powf(0.8);
        // The puff rolls out below the point, wider than tall.
        let low = if person { 0.55 } else { 0.15 };
        let at = tip + self.cam.eye * 0.35 + outward * (0.15 + 0.5 * t) - UP * (low + 0.5 * t);
        let c = vec4(t, 0., marks(seed, 0.), if struck { 1. } else { 0.7 });
        let (right, up) = (self.cam.right, self.cam.up);
        self.ice_card(
            163.,
            at,
            right,
            up,
            [-1., 1.],
            0.8,
            powder * 1.15 * grow,
            c,
            0.,
        );
        let extra = usize::from(v.stack.clamp(1, 3)) - 1;
        for i in 0..count + extra * 5 {
            let k = seed + i * 83;
            let angle = rand(k) * TAU;
            let spoke = tangent * angle.cos() + UP * angle.sin();
            // Every third piece breaks out of the shaft instead of the point.
            let shaft = i % 3 == 1;
            let from = if shaft {
                rand(k + 15) * 0.75 * LENGTH
            } else {
                0.
            };
            let start = tip - dir * (from * s) + spoke * (0.12 * rand(k + 23) * s);
            let kick = if shaft {
                dir * (0.4 + 1.1 * rand(k + 2)) + spoke * (0.7 + 1.5 * rand(k + 5))
            } else {
                outward * (0.9 + 3.4 * rand(k + 2)) + spoke * (1.8 + 4.2 * rand(k + 5)) * spread
            };
            let chip_age = (t - 0.03 - 0.07 * rand(k + 21) - from * 0.022).max(0.);
            let travel = chip_age / (1. + 1.9 * chip_age);
            let p = start + kick * (travel * grow) - UP * (6.8 * chip_age * chip_age);
            if p.y < -0.05 || chip_age <= 0. {
                continue;
            }
            // Pieces of the shaft start along it. All of them tumble, none point back at the middle.
            let lay = (rand(k + 25) - 0.5) * 5. + chip_age * 5.;
            let across = tangent * lay.cos() + UP * lay.sin();
            let turned = if shaft { smooth(chip_age * 3.) } else { 1. };
            let long = (across * turned + dir * (1. - turned + 0.4 * (rand(k + 27) - 0.5)))
                .normalize_or(UP);
            let size = (0.075 + 0.17 * rand(k + 6).powi(2)) * if struck { 1. } else { 0.7 };
            let a = fade * smooth(0.9 + p.y * 12.) * smooth(chip_age * 40.);
            let turn = angle + chip_age * (4. + rand(k + 12) * 7.);
            self.ice_chip(p, long, size * s.sqrt(), turn, k, a);
        }
    }

    /// Ice on the lower legs of a human hit by a lance, for as long as they are slowed.
    pub(crate) fn lance_grip(&mut self, state: &Snapshot, id: usize, j: &[Vec3; 17]) {
        let a = &state.actors[id];
        let frozen = state
            .play
            .as_ref()
            .is_some_and(|p| p.fighters[id].frozen > 0.);
        if a.grip == 0 || a.chill <= 0. || a.kind != Body::Person || frozen {
            return;
        }
        let t = self.ticks(state.tick.saturating_sub(a.grip_start)) * DT;
        let melt = smooth(self.left(a.chill) / 0.45);
        let grown = (1. - (1. - (t / 0.22).min(1.)).powi(3)) * (0.35 + 0.65 * melt);
        let bulk = 1. + 0.14 * f32::from(a.grip.clamp(1, 3) - 1);
        let eye = self.cam.eye;
        if depth(a.at) <= 0. {
            let mid = flat(j[7]).lerp(flat(j[13]), 0.5);
            let c = vec4(grown, 0., marks(id * 17 + 5, 0.), 0.9 * melt);
            let r = 0.78 * bulk;
            self.ice_card(
                165.,
                pos(mid, 0.03),
                Vec3::X,
                Vec3::Z,
                [-1.05, 1.05],
                1.05,
                r,
                c,
                0.,
            );
        }
        // The leg further from the camera goes first.
        let mut legs = [(6, 7), (12, 13)];
        legs.sort_by(|a, b| j[a.1].dot(eye).total_cmp(&j[b.1].dot(eye)));
        for (knee, foot) in legs {
            let bone = j[knee] - j[foot];
            let lean = flat(bone) / bone.y.max(0.15);
            let crack = 0.45 * smooth(1. - self.left(a.chill) / 0.5);
            let c = vec4(
                0.46 * grown,
                lean.x.clamp(-1.2, 1.2),
                marks(id * 29 + foot * 7, crack),
                melt * smooth(t * 20.),
            );
            // The card faces the camera and stands clear of the leg. The shader traces the lumps
            // in world directions from the ground under the boot.
            let root = pos(flat(j[foot]), (j[foot].y - 0.10).max(0.)) + eye * 0.3;
            self.ice_card(
                164.,
                root,
                self.cam.right,
                self.cam.up,
                [-0.62, 0.62],
                0.62,
                bulk,
                c,
                lean.y.clamp(-1.2, 1.2),
            );
        }
    }
}
