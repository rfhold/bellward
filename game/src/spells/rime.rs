use crate::{
    draw::*,
    sim::{DT, Snapshot, play::CueKind},
    spells::beam::smooth,
    spells::lance::marks,
};
use glam::{Vec3, vec4};
use std::f32::consts::TAU;

impl Frame {
    pub(crate) fn rime(&mut self, state: &Snapshot, id: usize, joints: &[Vec3; 17]) {
        let Some(play) = &state.play else { return };
        let fighter = &play.fighters[id];
        let frozen = if fighter.frozen > 0. {
            self.left(fighter.frozen)
        } else {
            0.
        };
        let seed = id * 1103 + fighter.human * 173;
        for cue in play.cues.iter().filter(|c| c.owner == id && c.age < 43) {
            if matches!(cue.kind, CueKind::Thaw) {
                self.shed_ice(
                    pos(cue.at, self.rise(cue.at, cue.lift)),
                    self.ticks(cue.age) * DT,
                    seed,
                    fighter.start_pose.as_ref(),
                    state.actors[id].bulk(),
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
        let eye = self.cam.eye;
        let bulk = state.actors[id].bulk();
        let mut bands = Vec::with_capacity(10);
        // Each band follows one bone. The mantle stops below the chin.
        for (i, (a, b, lower, upper)) in [
            (0, 2, 0.25, 0.21),
            (2, 3, 0.18, 0.21),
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
            // The mantle ends below the chin, so the face stays clear.
            let bone = (joints[b] - origin) * if i == 1 { 0.62 } else { 1. };
            if origin.y.max(joints[b].y) < -0.32 {
                continue;
            }
            let delay = 0.043 * rand(seed + i) + 0.042 * (1. - origin.y).clamp(0., 1.);
            let growth = smooth((age - delay) / 0.118);
            if growth <= 0. {
                continue;
            }
            // Lumps along the bone, in units of its girth. The card faces the camera and stands
            // clear of the body, so the shader alone decides what is in front.
            let r = (lower + upper) * 0.5 * bulk;
            let grown = r * (0.55 + 0.45 * growth);
            let along = bone / grown;
            let reach = 0.5 * along.length() + 1.75;
            let c = along.extend(growth * 0.86);
            let at = origin + bone * 0.5 + eye * (r * 1.5);
            bands.push((at, reach, grown, c, marks(seed + i * 7, 0.62 * crack)));
        }
        // Far ones first.
        bands.sort_by(|a, b| a.0.dot(eye).total_cmp(&b.0.dot(eye)));
        for (at, reach, scale, c, mark) in bands {
            let (right, up) = (self.cam.right, self.cam.up);
            self.ice_card(168., at, right, up, [-reach, reach], reach, scale, c, mark);
        }
        let at = if fighter.clips().is_some() {
            state.actors[id].at
        } else {
            flat(joints[7]).lerp(flat(joints[13]), 0.5)
        };
        if self.depth(at) <= 0. {
            let c = vec4(
                smooth(age / 0.2),
                0.,
                marks(seed, 0.),
                0.9 * (1. - 0.7 * crack),
            );
            let half = [-1.05, 1.05];
            self.ice_card(
                165.,
                pos(at, 0.03),
                Vec3::X,
                Vec3::Z,
                half,
                1.05,
                0.85 * bulk,
                c,
                0.,
            );
        }
    }

    fn shed_ice(&mut self, at: Vec3, t: f32, seed: usize, pose: Option<&[Vec3; 17]>, bulk: f32) {
        // Launch in world space so a departing character leaves the fragments behind.
        let height = (1.36 * bulk - self.depth(flat(at))).max(0.37 * bulk);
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
            let size = (0.048 + rand(k + 8).powi(2) * 0.105) * bulk;
            let launch = at + out * 0.2 + UP * h;
            let origin = if let Some(joints) = pose {
                (joints[bone] + out * 0.12).lerp(launch, smooth(t / 0.27))
            } else {
                launch
            };
            let p = origin + out * elapsed * (0.54 + rand(k + 2) * 1.41) + UP * (fall - h + 0.026);
            let turn = rand(k + 4) * TAU + elapsed * (8. + 11. * rand(k + 7));
            // Pieces lie down flat where they land.
            let long = (out + UP * (turn.sin() * (fall / (3. * size)).min(1.))).normalize();
            self.ice_chip(p, long, size * 1.5, turn, k, fade);
        }
        // One low puff as it lets go.
        let c = vec4(t, 0., marks(seed, 0.), 0.8);
        let (right, up) = (self.cam.right, self.cam.up);
        let p = at + (UP * 0.35 + self.cam.eye * 0.3) * bulk;
        self.ice_card(163., p, right, up, [-1., 1.], 0.8, 0.9 * bulk, c, 0.);
    }
}
