use crate::{
    draw::*,
    sim::{DT, Snapshot, land::depth, play::CueKind},
    spells::beam::smooth,
};
use glam::{Quat, Vec3, vec3};
use std::f32::consts::{PI, TAU};

const GLASS: Vec3 = vec3(0.026, 0.21, 0.31);
const ICE: Vec3 = vec3(0.34, 0.67, 0.78);
const EDGE: Vec3 = vec3(0.76, 1.09, 1.19);

impl Frame {
    pub(crate) fn rime(&mut self, state: &Snapshot, id: usize, joints: &[Vec3; 17]) {
        let Some(play) = &state.play else { return };
        let fighter = &play.fighters[id];
        let frozen = fighter.frozen;
        let seed = id * 1103 + fighter.keeper * 173;
        for cue in play.cues.iter().filter(|c| c.owner == id && c.age < 43) {
            if matches!(cue.kind, CueKind::Thaw) {
                self.shed_ice(
                    pos(cue.at, 0.),
                    self.ticks(cue.age) * DT,
                    seed,
                    fighter.start_pose.as_ref(),
                );
            }
        }
        if frozen <= 0. {
            return;
        }
        let age = play
            .cues
            .iter()
            .rev()
            .find(|c| c.owner == id && matches!(c.kind, CueKind::Freeze))
            .map_or(1.25 - frozen, |c| self.ticks(c.age) * DT);
        let crack = smooth(1. - frozen / 0.27);
        let across = (joints[14] - joints[8]).normalize_or(Vec3::X);
        // Each band follows one bone. The mantle stops below the chin.
        for (i, (a, b, lower, upper)) in [
            (0, 2, 0.25, 0.21),
            (2, 3, 0.22, 0.305),
            (5, 6, 0.165, 0.176),
            (11, 12, 0.171, 0.16),
            (6, 7, 0.132, 0.144),
            (12, 13, 0.134, 0.125),
            (8, 9, 0.159, 0.103),
            (14, 15, 0.146, 0.106),
            (9, 10, 0.115, 0.086),
            (15, 16, 0.107, 0.097),
        ]
        .into_iter()
        .enumerate()
        {
            let origin = joints[a];
            let bone = joints[b] - origin;
            if origin.y.max(joints[b].y) < -0.32 {
                continue;
            }
            let axis = bone.normalize_or(UP);
            let front = across
                .cross(axis)
                .normalize_or(axis.any_orthonormal_vector());
            let side = axis.cross(front);
            let count = if i < 2 { 8 } else { 5 };
            let key = seed + i * 83;
            let corner = |j: usize, end: bool| {
                let k = key + j % count + if end { 11 } else { 0 };
                let phase = j as f32 + rand(k) * 0.37 + if end { 0.19 } else { 0. };
                let (sin, cos) = (phase * TAU / count as f32).sin_cos();
                let radius = if end { upper } else { lower };
                let t = if end { 0.92 } else { -0.07 } + (rand(k + 24) - 0.5) * 0.31;
                let radial = side * cos + front * sin * if i < 2 { 0.83 } else { 1. };
                origin + bone * t + radial * radius * (0.91 + rand(k + 40) * 0.31)
            };
            for j in 0..count {
                let k = key + j;
                let delay = 0.043 * rand(k + 16) + 0.042 * (1. - origin.y).clamp(0., 1.);
                let growth = smooth((age - delay) / 0.118);
                if growth <= 0. || rand(k + 52) < 0.14 {
                    continue;
                }
                let quad = [
                    corner(j, false),
                    corner(j + 1, false),
                    corner(j + 1, true),
                    corner(j, true),
                ];
                let middle = quad[0].lerp(quad[2], 0.5);
                let offset = middle - origin;
                let normal = (offset - axis * offset.dot(axis)).normalize_or(side);
                let visible = smooth((normal.dot(self.cam.eye) + 0.48) * 3.);
                if visible <= 0. {
                    continue;
                }
                let root = middle - normal * 0.062;
                let split = smooth(crack * 1.52 - rand(k + 66) * 0.98);
                let scale = growth * (0.98 - rand(k + 32) * 0.104 - 0.26 * split);
                let shift = (normal * 0.066 - UP * (0.076 * split)) * split;
                let [a, b, c, d] = quad.map(|p| root.lerp(p, scale) + shift);
                let peak = a.lerp(c, 0.27 + rand(k + 55) * 0.44)
                    + normal * (0.037 + rand(k + 46).powi(4) * 0.113) * growth;
                let light = (0.42 + normal.y * 0.38 + rand(k + 19) * 0.26).clamp(0., 1.);
                let tint = GLASS.lerp(ICE, light);
                let alpha = growth * visible * (0.41 + rand(k + 59) * 0.23);
                self.tri([a, b, peak], GLASS.extend(alpha));
                self.tri([b, c, peak], (tint * 0.72).extend(alpha));
                self.tri([c, d, peak], tint.extend(alpha));
                self.tri([d, a, peak], ICE.extend(alpha * 0.64));
                let glint = smooth((0.47 + split * 0.48 - rand(k + 34)) * 6.);
                let edge = EDGE.extend(alpha * glint * (1. + split * 0.51));
                let bevel = c.lerp(d, 0.16 + 0.45 * rand(k + 17));
                self.tri([c, bevel, c.lerp(peak, 0.14)], edge);
                self.line(c, c.lerp(peak, 0.47), 0.006, edge);
            }
        }
        for i in 0..5 {
            let k = seed + i;
            let u = (self.time * 0.82 + rand(k)).fract();
            let at = joints[[6, 12, 9, 15, 2][i]];
            let p = at + pos(circle(rand(k + 8) * TAU) * (0.14 + u * 0.25), -0.31 * u);
            let density = (u * PI).sin() * smooth(age * 8.) * (0.23 + crack * 0.12);
            self.fog(p, 0.18 + u * 0.22, ICE, density, k);
        }
    }

    fn shed_ice(&mut self, at: Vec3, t: f32, seed: usize, pose: Option<&[Vec3; 17]>) {
        // Launch in world space so a departing Keeper leaves the fragments behind.
        let height = (1.36 - depth(flat(at))).max(0.37);
        for i in 0..19 {
            let k = seed + i * 37;
            let age = (t - 0.052 * rand(k + 3)).max(0.);
            let out = pos(circle(i as f32 * 2.4 + rand(k) * 1.86), 0.);
            let (bone, level) = [
                (0, 0.61),
                (2, 0.79),
                (8, 0.96),
                (14, 0.97),
                (9, 0.73),
                (15, 0.74),
                (6, 0.32),
                (12, 0.31),
            ][i % 8];
            let h = height * (level + 0.14 * (rand(k + 6) - 0.5));
            let lift = 0.12 + rand(k + 5) * 0.94;
            let landing = (lift + (lift * lift + 15. * h).sqrt()) / 15.;
            let elapsed = age.min(landing);
            let fall = h + lift * elapsed - 7.5 * elapsed * elapsed;
            let fade = smooth((0.51 + rand(k + 9) * 0.14 - age) / 0.18);
            let size = 0.048 + rand(k + 8).powi(2) * 0.105;
            let launch = at + out * 0.2 + UP * h;
            let origin = if let Some(joints) = pose {
                (joints[bone] + out * 0.12).lerp(launch, smooth(t / 0.27))
            } else {
                launch
            };
            let p = origin + out * elapsed * (0.54 + rand(k + 2) * 1.41) + UP * (fall - h + 0.026);
            let turn = rand(k + 4) * TAU + elapsed * (8. + 11. * rand(k + 7));
            let settle = smooth(1. - fall / size);
            let spin = Quat::from_axis_angle(out, turn)
                .slerp(Quat::from_axis_angle(out, -PI * 0.5), settle);
            let long = out * size;
            let wide = spin * UP * (size * 0.64);
            let ridge = p + spin * out.cross(UP) * (size * 0.48);
            let a = p - long * 0.83 - wide * 0.71;
            let b = p + long - wide * 0.27;
            let c = p + wide * 0.92 + long * 0.37;
            let d = p - long * 0.56 + wide * 0.65;
            self.tri([a, b, ridge], GLASS.extend(fade * 0.87));
            self.tri([b, c, ridge], ICE.extend(fade * 0.72));
            self.tri([c, d, ridge], ICE.extend(fade * 0.49));
            self.tri([d, a, ridge], GLASS.extend(fade * 0.68));
            self.line(ridge, c, 0.007, EDGE.extend(fade * 0.91));
            if i < 7 {
                self.fog(p, 0.18 + age * 0.51, ICE, 0.34 * smooth(1. - age * 2.7), k);
            }
        }
    }
}
